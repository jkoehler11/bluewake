//! The player's disc: finding it, looking at it, and taking the game's code out of it. The last is done by the importer of the game itself (apple/ios/src/disc_import.c),
//! into the same files the game would make on its first start, so that it finds them ready: DATA/disc-import-*/{main.dol,rels/,prepared.txt}, named in DATA/game.txt.

use serde::Serialize;
use std::ffi::{c_char, c_double, c_int, c_void, CStr, CString};
use std::fs::{self, File};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

extern "C" {
    fn bluewake_disc_check_complete(iso: *const c_char, error: *mut c_char, size: usize) -> c_int;
    fn bluewake_disc_prepare(
        iso: *const c_char,
        out: *const c_char,
        progress: Option<extern "C" fn(*mut c_void, c_double, *const c_char)>,
        context: *mut c_void,
        cancelled: Option<extern "C" fn(*mut c_void) -> c_int>,
        cancel_context: *mut c_void,
        error: *mut c_char,
        size: usize,
    ) -> c_int;
}

/// What a GameCube disc holds, to the byte.
const WHOLE: u64 = 1_459_978_240;
const MAGIC: [u8; 4] = [0xC2, 0x33, 0x9F, 0x3D];
/// A .ciso begins with a list of the blocks it has, this long.
const LIST: usize = 0x8000;
const RELS: usize = 415;

#[derive(Serialize, Clone, Debug)]
pub struct Disc {
    pub path: String,
    pub ok: bool,
    /// A .ciso has to be unpacked first: the game reads its disc while it plays.
    pub packed: bool,
    pub problem: Option<String>,
}

enum Kind {
    Plain,
    Ciso,
}

/// What kind of image it is, when the right game is in it.
fn kind(at: &Path) -> Result<Kind, String> {
    let mut f = File::open(at).map_err(|e| format!("This file could not be opened: {e}"))?;
    let mut head = [0u8; 0x20];
    f.read_exact(&mut head).map_err(|_| "This file is too small to be a GameCube disc.")?;
    let packed = &head[..4] == b"CISO";
    if packed {
        f.seek(SeekFrom::Start(LIST as u64)).and_then(|_| f.read_exact(&mut head)).map_err(|_| "This .ciso ends too early.")?;
    } else if matches!(&head[..4], b"RVZ\x01" | b"WIA\x01" | b"WBFS") || head[..4] == [0x01, 0xC0, 0x0B, 0xB1] {
        return Err("This is a packed Dolphin image, and BlueWake needs a plain one. In Dolphin, right-click the game, choose Convert File and then ISO.".into());
    }
    if head[0x1C..0x20] != MAGIC {
        return Err("This is not the image of a GameCube disc.".into());
    }
    let id = String::from_utf8_lossy(&head[..6]).to_string();
    match (id.as_str(), head[7]) {
        ("GZLE01", 0) => Ok(if packed { Kind::Ciso } else { Kind::Plain }),
        ("GZLE01", _) => Err("This is a later printing of the American disc. BlueWake needs the first one (revision 0).".into()),
        ("GZLP01", _) => Err("This is the European Wind Waker. BlueWake needs the American one (GZLE01).".into()),
        ("GZLJ01", _) => Err("This is the Japanese Wind Waker. BlueWake needs the American one (GZLE01).".into()),
        _ => Err(format!("This is another GameCube game ({id}). BlueWake needs The Wind Waker for the USA (GZLE01).")),
    }
}

pub fn look(at: &Path) -> Disc {
    let found = kind(at).and_then(|k| match k {
        Kind::Plain => whole(at).map(|_| false),
        Kind::Ciso => Ok(true),
    });
    Disc { path: at.to_string_lossy().into(), ok: found.is_ok(), packed: found == Ok(true), problem: found.err() }
}

fn c(path: &Path) -> Result<CString, String> {
    CString::new(path.to_string_lossy().as_bytes()).map_err(|_| "This path cannot be used.".into())
}

fn said(error: &[c_char]) -> String {
    // SAFETY: the importer ends what it writes with a zero, and it was all zeros before.
    unsafe { CStr::from_ptr(error.as_ptr()) }.to_string_lossy().into()
}

/// Whether the image has every file its own table names.
fn whole(at: &Path) -> Result<(), String> {
    let (path, mut error) = (c(at)?, [0 as c_char; 1024]);
    // SAFETY: both live until the call returns, and the size is that of the array.
    match unsafe { bluewake_disc_check_complete(path.as_ptr(), error.as_mut_ptr(), error.len()) } {
        0 => Ok(()),
        _ => Err(said(&error)),
    }
}

/// The best copy of the game in these folders and the ones right below. Plain images come before packed ones.
pub fn find(folders: &[PathBuf]) -> Option<Disc> {
    let mut all = vec![];
    for top in folders {
        let Ok(d) = fs::read_dir(top) else { continue };
        let mut row: Vec<PathBuf> = d.flatten().map(|e| e.path()).take(3000).collect();
        let below: Vec<PathBuf> = row.iter().filter(|p| p.is_dir()).take(200).filter_map(|p| fs::read_dir(p).ok()).flat_map(|d| d.flatten().map(|e| e.path()).take(500)).collect();
        row.extend(below);
        all.extend(row.into_iter().filter_map(|p| {
            let rank = ["iso", "gcm", "ciso"].iter().position(|x| p.extension().is_some_and(|e| e.eq_ignore_ascii_case(x)))?;
            Some((rank, p))
        }));
    }
    all.sort();
    all.into_iter().filter(|(_, p)| p.is_file() && kind(p).is_ok()).map(|(_, p)| look(&p)).find(|d| d.ok)
}

/// Writes the plain image of a .ciso. Blocks the packer left out are empty on the disc too.
pub fn unpack(from: &Path, to: &Path, mut tell: impl FnMut(f64) -> bool) -> io::Result<bool> {
    let mut f = File::open(from)?;
    let mut list = vec![0u8; LIST];
    f.read_exact(&mut list)?;
    let size = u32::from_le_bytes(list[4..8].try_into().unwrap()) as u64;
    if &list[..4] != b"CISO" || size == 0 || size > 64 << 20 {
        return Err(io::Error::other("its list of blocks is damaged"));
    }
    let part = to.with_extension("part");
    let mut out = File::create(&part)?;
    let mut block = vec![0u8; size as usize];
    let count = WHOLE.div_ceil(size);
    for n in 0..count {
        if list.get(8 + n as usize) == Some(&1) {
            let want = size.min(WHOLE - n * size) as usize;
            // The last block may be cut off where the disc ends.
            f.read_exact(&mut block[..want])?;
            out.seek(SeekFrom::Start(n * size))?;
            out.write_all(&block[..want])?;
        }
        if !tell(n as f64 / count as f64) {
            drop(out);
            fs::remove_file(&part)?;
            return Ok(false);
        }
    }
    out.set_len(WHOLE)?;
    out.sync_all()?;
    drop(out);
    fs::rename(part, to)?;
    Ok(true)
}

/// What the game writes beside the files it prepared, to know the disc again (disc_stamp in linux_disc.c and win_disc.c).
fn stamp(disc: &Path) -> io::Result<String> {
    let m = fs::metadata(disc)?;
    #[cfg(unix)]
    let time = { std::os::unix::fs::MetadataExt::mtime(&m) as u64 };
    #[cfg(windows)]
    let time = { std::os::windows::fs::MetadataExt::last_write_time(&m) };
    Ok(format!("{}|{}|{time}", disc.to_string_lossy(), m.len()))
}

fn line(at: &Path) -> Option<String> {
    let text = fs::read_to_string(at).ok()?;
    text.lines().next().map(str::to_string).filter(|l| !l.is_empty())
}

pub fn remembered(data: &Path) -> Option<PathBuf> {
    line(&data.join("disc.txt")).map(PathBuf::from)
}

pub fn remember(data: &Path, disc: &Path) -> io::Result<()> {
    put(&data.join("disc.txt"), &disc.to_string_lossy())
}

/// Written beside and moved into place, so that there is never half a file.
pub fn put(at: &Path, text: &str) -> io::Result<()> {
    let part = at.with_extension("part");
    fs::write(&part, format!("{text}\n"))?;
    fs::rename(part, at)
}

/// Whether the game would find this disc prepared.
pub fn prepared(data: &Path, disc: &Path) -> bool {
    let Some(at) = line(&data.join("game.txt")).map(PathBuf::from) else { return false };
    let rels = fs::read_dir(at.join("rels")).map_or(0, |d| d.flatten().filter(|e| !e.file_name().to_string_lossy().starts_with('.')).count());
    at.join("main.dol").is_file() && rels == RELS && stamp(disc).is_ok_and(|s| line(&at.join("prepared.txt")) == Some(s))
}

type Tell<'a> = &'a mut dyn FnMut(f64) -> bool;
struct Listener<'a> {
    tell: Tell<'a>,
    share: f64,
}

extern "C" fn on_progress(context: *mut c_void, share: c_double, _stage: *const c_char) {
    // SAFETY: prepare() hands in its Listener, which lives until the importer returns, on this same thread.
    let l = unsafe { &mut *context.cast::<Listener>() };
    l.share = share;
}

extern "C" fn on_ask(context: *mut c_void) -> c_int {
    // SAFETY: as above.
    let l = unsafe { &mut *context.cast::<Listener>() };
    c_int::from(!(l.tell)(l.share))
}

/// Takes the game's code from the disc. `tell` hears how far it is and says whether to go on. Answers whether it was finished.
pub fn prepare(data: &Path, disc: &Path, tell: Tell) -> Result<bool, String> {
    if prepared(data, disc) {
        return Ok(true);
    }
    let now = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |t| t.as_secs());
    let to = data.join(format!("disc-import-{}-{now}-0", std::process::id()));
    fs::create_dir_all(&to).map_err(|e| format!("{} could not be made: {e}", to.display()))?;
    let (from, out, mut error) = (c(disc)?, c(&to)?, [0 as c_char; 1024]);
    let mut l = Listener { tell, share: 0.0 };
    let context = (&raw mut l).cast::<c_void>();
    // SAFETY: all of it lives until the call returns; the two functions get the context they expect.
    let done = unsafe { bluewake_disc_prepare(from.as_ptr(), out.as_ptr(), Some(on_progress), context, Some(on_ask), context, error.as_mut_ptr(), error.len()) };
    if done != 0 {
        let _ = fs::remove_dir(&to);
        return if done == 1 { Ok(false) } else { Err(said(&error)) };
    }
    stamp(disc)
        .and_then(|s| put(&to.join("prepared.txt"), &s))
        .and_then(|_| put(&data.join("game.txt"), &to.to_string_lossy()))
        .map(|_| true)
        .map_err(|e| format!("What was read from the disc could not be kept: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("bluewake-disc-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    fn head(id: &[u8; 6], revision: u8) -> Vec<u8> {
        let mut h = vec![0u8; 0x440];
        h[..6].copy_from_slice(id);
        h[7] = revision;
        h[0x1C..0x20].copy_from_slice(&MAGIC);
        h
    }

    #[test]
    fn other_discs_are_named() {
        let d = folder("other");
        let of = |bytes: &[u8]| {
            fs::write(d.join("a.iso"), bytes).unwrap();
            look(&d.join("a.iso")).problem.unwrap()
        };
        assert!(of(&head(b"GZLP01", 0)).contains("European"));
        assert!(of(&head(b"GZLE01", 1)).contains("revision 0"));
        assert!(of(&head(b"GALE01", 0)).contains("GALE01"));
        assert!(of(b"RVZ\x01 and more than thirty-two bytes of it").contains("Convert"));
        assert!(of(b"short").contains("too small"));
        fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn a_ciso_becomes_the_whole_disc() {
        let d = folder("ciso");
        let size = 2u32 << 20;
        let mut file = vec![0u8; LIST];
        file[..4].copy_from_slice(b"CISO");
        file[4..8].copy_from_slice(&size.to_le_bytes());
        (file[8], file[10]) = (1, 1);
        let mut first = head(b"GZLE01", 0);
        first.resize(size as usize, 7);
        file.extend(first);
        file.extend(vec![9u8; size as usize]);
        fs::write(d.join("a.ciso"), file).unwrap();
        assert!(look(&d.join("a.ciso")).packed);
        assert!(unpack(&d.join("a.ciso"), &d.join("a.iso"), |_| true).unwrap());
        let mut f = File::open(d.join("a.iso")).unwrap();
        assert_eq!(f.metadata().unwrap().len(), WHOLE);
        let mut three = vec![0u8; size as usize * 3];
        f.read_exact(&mut three).unwrap();
        let s = size as usize;
        assert!(three[0x440] == 7 && three[s..2 * s].iter().all(|b| *b == 0) && three[2 * s..].iter().all(|b| *b == 9));
        assert!(!unpack(&d.join("a.ciso"), &d.join("b.iso"), |_| false).unwrap());
        assert!(!d.join("b.iso").exists() && !d.join("b.part").exists());
        fs::remove_dir_all(d).unwrap();
    }

    /// With BLUEWAKE_TEST_DISC=FILE, a real disc.
    #[test]
    fn a_real_disc_is_prepared_once() {
        let Some(disc) = std::env::var_os("BLUEWAKE_TEST_DISC").map(PathBuf::from) else { return };
        let d = folder("real");
        assert!(look(&disc).ok && !prepared(&d, &disc));
        assert!(!prepare(&d, &disc, &mut |_| false).unwrap());
        assert_eq!(fs::read_dir(&d).unwrap().count(), 0);
        let mut last = 0.0;
        assert!(prepare(&d, &disc, &mut |s| { last = s; true }).unwrap());
        assert!(last > 0.5 && prepared(&d, &disc));
        fs::remove_dir_all(d).unwrap();
    }
}
