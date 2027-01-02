//! Puts BlueWake in place, step by step, and takes it away again. Saves are never touched: they lie in the data folder, which only the disc's prepared files are added to.

use crate::places::{self, Mark, MARK};
use crate::{disc, settings, system};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Deserialize)]
pub struct Wish {
    pub home: PathBuf,
    pub disc: PathBuf,
    pub settings: BTreeMap<String, String>,
    pub menu: bool,
    pub desktop: bool,
}

pub struct Around {
    pub version: String,
    pub data: PathBuf,
    pub settings: Option<PathBuf>,
    /// The folders for shortcuts: the menu, the desktop.
    pub menu: Option<PathBuf>,
    pub desktop: Option<PathBuf>,
}

/// The steps the page shows, in this order.
pub const STEPS: [&str; 5] = ["disc", "code", "program", "look", "links"];
/// How much of the way each takes.
const PARTS: [f64; 5] = [0.1, 0.3, 0.5, 0.05, 0.05];
/// The image that was made of a .ciso.
const IMAGE: &str = "GZLE01.iso";

/// Answers whether it was finished: the player may stop it.
pub fn run(w: &Wish, a: &Around, stop: &AtomicBool, mut say: impl FnMut(&str, f64)) -> Result<bool, String> {
    let on = || !stop.load(Ordering::Relaxed);
    let mut step = |n: usize, share: f64| say(STEPS[n], PARTS[..n].iter().sum::<f64>() + PARTS[n] * share.clamp(0.0, 1.0));
    let found = places::home(&w.home);
    if let Some(p) = found.problem {
        return Err(p.into());
    }
    let image = disc::look(&w.disc);
    step(0, 0.0);
    if !image.ok {
        return Err(image.problem.unwrap_or_default());
    }
    let load = load()?;
    // Windows cannot overwrite a program that runs, and nothing is copied onto itself.
    let same = load.iter().any(|(from, name)| same(from, &w.home.join(name)));
    let bytes = if same { 0 } else { load.iter().map(|(from, _)| size(from)).sum::<u64>() };
    let need = bytes as f64 / 1e9 + if image.packed { 1.5 } else { 0.0 } + 0.05;
    if found.free < need {
        return Err(format!("There is too little room on this disk: {need:.1} GB have to be free, and {:.1} GB are.", found.free));
    }
    fs::create_dir_all(&w.home).and_then(|_| fs::create_dir_all(&a.data)).map_err(|e| format!("The folder could not be made: {e}"))?;
    let mut files: Vec<String> = places::mark(&w.home).map(|m| m.files).unwrap_or_default();
    let mut plain = w.disc.clone();
    if image.packed {
        plain = w.home.join(IMAGE);
        files.push(IMAGE.into());
        if !(plain.is_file() && disc::look(&plain).ok) && !disc::unpack(&w.disc, &plain, |s| { step(0, s); on() }).map_err(|e| format!("The .ciso could not be unpacked: {e}"))? {
            return Ok(false);
        }
    }

    step(1, 0.0);
    if !disc::prepare(&a.data, &plain, &mut |s| { step(1, s); on() })? {
        return Ok(false);
    }

    step(2, 0.0);
    let bad = |e: io::Error| format!("BlueWake could not be copied. Is it still open? Close it and try again. ({e})");
    if !same {
        let mut gone = 0u64;
        for (from, name) in &load {
            let fine = copy(from, &w.home.join(name), &mut |n| { gone += n; step(2, gone as f64 / bytes.max(1) as f64); on() }).map_err(bad)?;
            if !fine {
                return Ok(false);
            }
        }
    }
    files.extend(load.iter().map(|l| l.1.clone()));
    fs::write(w.home.join("icon.png"), include_bytes!("../icons/128x128@2x.png")).map_err(bad)?;
    files.push("icon.png".into());
    files.sort();
    files.dedup();
    let mark = Mark { version: a.version.clone(), data: Some(a.data.clone()), files };
    disc::put(&w.home.join(MARK), &serde_json::to_string_pretty(&mark).unwrap_or_default()).map_err(bad)?;

    step(3, 0.0);
    disc::remember(&a.data, &plain).map_err(|e| format!("The disc could not be remembered: {e}"))?;
    if let Some(s) = &a.settings {
        settings::write(s, &w.settings).map_err(|e| format!("The settings could not be written: {e}"))?;
    }

    step(4, 0.0);
    let program = match load.first() {
        Some((_, name)) => w.home.join(name),
        None => system::program().map_err(|e| e.to_string())?,
    };
    for (wanted, folder, desk) in [(w.menu, &a.menu, false), (w.desktop, &a.desktop, true)] {
        if let Some(f) = folder.as_ref().filter(|_| wanted) {
            system::shortcut(f, &w.home, &program, desk).map_err(|e| format!("BlueWake is in place, but the shortcut could not be made: {e}"))?;
        }
    }
    step(4, 1.0);
    Ok(true)
}

/// What is copied, the program first, each with its name there. An AppImage is one file; on Windows it is the folder the .zip was unpacked to.
/// Nothing for a build that was unpacked or made here: it is used where it is.
fn load() -> Result<Vec<(PathBuf, String)>, String> {
    if let Some(a) = system::appimage() {
        return Ok(vec![(a, "BlueWake.AppImage".into())]);
    }
    if !cfg!(windows) {
        return Ok(vec![]);
    }
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let here = exe.parent().unwrap_or(Path::new(".")).to_path_buf();
    if !here.join("app").is_dir() {
        return Err("The folder \"app\" is missing beside BlueWake.exe. Unpack the whole .zip, then start it again.".into());
    }
    Ok(vec![(exe, "BlueWake.exe".into()), (here.join("app"), "app".into())])
}

fn same(a: &Path, b: &Path) -> bool {
    matches!((fs::canonicalize(a), fs::canonicalize(b)), (Ok(a), Ok(b)) if a == b)
}

fn size(at: &Path) -> u64 {
    match fs::symlink_metadata(at) {
        Ok(m) if m.is_dir() => fs::read_dir(at).map_or(0, |d| d.flatten().map(|e| size(&e.path())).sum()),
        Ok(m) => m.len(),
        Err(_) => 0,
    }
}

/// A file or folder, each file beside its place first. `tell` hears the bytes and says whether to go on.
fn copy(from: &Path, to: &Path, tell: &mut impl FnMut(u64) -> bool) -> io::Result<bool> {
    if from.is_dir() {
        fs::create_dir_all(to)?;
        for e in fs::read_dir(from)? {
            let e = e?;
            if !copy(&e.path(), &to.join(e.file_name()), tell)? {
                return Ok(false);
            }
        }
        return Ok(true);
    }
    let mut name = to.as_os_str().to_owned();
    name.push(".part");
    let part = PathBuf::from(name);
    let (mut r, mut w) = (File::open(from)?, File::create(&part)?);
    let mut block = vec![0u8; 4 << 20];
    loop {
        let n = r.read(&mut block)?;
        if n == 0 {
            break;
        }
        w.write_all(&block[..n])?;
        if !tell(n as u64) {
            drop(w);
            fs::remove_file(part)?;
            return Ok(false);
        }
    }
    w.sync_all()?;
    drop(w);
    fs::set_permissions(&part, r.metadata()?.permissions())?;
    fs::rename(part, to)?;
    Ok(true)
}

/// GB that come free when it goes.
pub fn weight(home: &Path) -> f64 {
    places::mark(home).map_or(0, |m| m.files.iter().map(|f| size(&home.join(f))).sum::<u64>()) as f64 / 1e9
}

/// Takes away what the mark names, and the shortcuts that lead here. Answers whether the folder holds other things and so stays.
pub fn remove(home: &Path, folders: &[PathBuf]) -> Result<bool, String> {
    let mark = places::mark(home).ok_or("There is no BlueWake in this folder that was set up from here.")?;
    let busy = std::env::current_exe().ok().filter(|p| cfg!(windows) && p.parent() == Some(home));
    let bad = |e: io::Error| format!("Not everything could be removed. Is BlueWake still open? Close it and try again. ({e})");
    for name in mark.files.iter().filter(|n| Path::new(n).components().count() == 1 && *n != "..") {
        let at = home.join(name);
        if busy.as_deref() == Some(at.as_path()) {
            continue;
        }
        let done = match fs::symlink_metadata(&at) {
            Ok(m) if m.is_dir() => fs::remove_dir_all(&at),
            Ok(_) => fs::remove_file(&at),
            Err(_) => Ok(()),
        };
        done.map_err(bad)?;
    }
    for f in folders.iter().map(|f| f.join(system::ENTRY)) {
        if fs::read(&f).is_ok_and(|b| system::leads(&b, home)) {
            let _ = fs::remove_file(f);
        }
    }
    fs::remove_file(home.join(MARK)).map_err(bad)?;
    let others = fs::read_dir(home).is_ok_and(|d| d.flatten().any(|e| busy.as_deref() != Some(e.path().as_path())));
    match busy {
        #[cfg(windows)]
        Some(p) => system::after_us(&p, home).map_err(bad)?,
        #[cfg(unix)]
        Some(_) => {}
        None if !others => fs::remove_dir(home).map_err(bad)?,
        None => {}
    }
    Ok(others)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("bluewake-install-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn a_copy_is_whole_or_not_there() {
        let d = folder("copy");
        fs::create_dir_all(d.join("a/deep")).unwrap();
        fs::write(d.join("a/deep/f"), vec![3u8; 9 << 20]).unwrap();
        let mut bytes = 0;
        assert!(copy(&d.join("a"), &d.join("b"), &mut |n| { bytes += n; true }).unwrap());
        assert_eq!((bytes, size(&d.join("b"))), (9 << 20, 9 << 20));
        assert!(!copy(&d.join("a"), &d.join("c"), &mut |_| false).unwrap());
        assert_eq!(size(&d.join("c")), 0);
        fs::remove_dir_all(d).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn only_what_is_named_goes() {
        let d = folder("remove");
        let (home, links) = (d.join("games $1/BlueWake"), d.join("links"));
        fs::create_dir_all(home.join("app")).unwrap();
        for f in ["app/x", "BlueWake.AppImage", "my notes.txt"] {
            fs::write(home.join(f), "x").unwrap();
        }
        fs::write(d.join("outside"), "x").unwrap();
        assert!(remove(&home, &[]).is_err());
        let mark = Mark { version: "1".into(), data: None, files: ["app", "BlueWake.AppImage", "../outside", ".."].map(String::from).into() };
        fs::write(home.join(MARK), serde_json::to_string(&mark).unwrap()).unwrap();
        system::shortcut(&links, &home, &home.join("BlueWake.AppImage"), false).unwrap();
        assert!(weight(&home) > 0.0);
        assert!(remove(&home, std::slice::from_ref(&links)).unwrap());
        assert!(d.join("outside").exists() && home.join("my notes.txt").exists() && !home.join("app").exists());
        assert!(!links.join(system::ENTRY).exists());
        // A shortcut of another copy stays.
        system::shortcut(&links, &d.join("other"), &d.join("x"), false).unwrap();
        fs::remove_file(home.join("my notes.txt")).unwrap();
        fs::write(home.join(MARK), serde_json::to_string(&mark).unwrap()).unwrap();
        assert!(!remove(&home, std::slice::from_ref(&links)).unwrap());
        assert!(!home.exists() && links.join(system::ENTRY).exists());
        fs::remove_dir_all(d).unwrap();
    }
}
