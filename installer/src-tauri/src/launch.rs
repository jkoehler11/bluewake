//! What this program was started for. It is the one program of BlueWake's package, and the game lies beside it:
//!   (nothing), --setup [--home=DIR]                 the window
//!   --play [--home=DIR] [MORE]                      the game that was set up in DIR, as the shortcuts say
//!   --prepare --game=FILE --data=DIR                takes the game's code from the disc into DIR, without the window, and prints "progress 0.4 Text" lines (RecompLauncher's setup step)
//!   anything else                                   goes to the game as it is, so --disc FILE, --fullscreen and all others work as always
//! RecompLauncher (RECOMPLAUNCHER=1) never gets to see the window.

use crate::{disc, places, system};
use std::env;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Written when the setup step is done, with the version it was done by.
const READY: &str = "ready.txt";

#[derive(Debug, PartialEq)]
enum Asked {
    Window,
    Play(Vec<OsString>),
    Prepare,
    Game,
}

fn asked(words: &[OsString], launcher: bool) -> Asked {
    let has = |w: &str| words.iter().any(|x| x == w);
    if has("--prepare") {
        Asked::Prepare
    } else if has("--play") {
        Asked::Play(words.iter().filter(|w| *w != "--play" && !w.to_string_lossy().starts_with("--home=")).cloned().collect())
    } else if launcher || words.iter().any(|w| w != "--setup" && !w.to_string_lossy().starts_with("--home=")) {
        Asked::Game
    } else {
        Asked::Window
    }
}

/// "--name=value" and "--name value". The last one counts.
fn value(words: &[OsString], name: &str) -> Option<String> {
    let words: Vec<String> = words.iter().map(|w| w.to_string_lossy().into()).collect();
    let with = format!("{name}=");
    let of = |(n, w): (usize, &String)| if w == name { words.get(n + 1).cloned() } else { w.strip_prefix(&with).map(String::from) };
    words.iter().enumerate().rev().find_map(of).filter(|v| !v.is_empty())
}

fn words() -> Vec<OsString> {
    env::args_os().skip(1).collect()
}

/// The folder the window or the game is for: said in a word, or where this program lies.
pub fn home() -> Option<PathBuf> {
    let beside = || Some(system::program().ok()?.parent()?.to_path_buf()).filter(|p| places::mark(p).is_some());
    value(&words(), "--home").map(PathBuf::from).filter(|p| p.is_absolute()).or_else(beside)
}

/// The exit code, or None when the window is wanted.
pub fn run() -> Option<i32> {
    let words = words();
    let done = match asked(&words, env::var_os("RECOMPLAUNCHER").is_some_and(|v| v == "1")) {
        Asked::Window => return None,
        Asked::Prepare => prepare(&words).map(|_| 0),
        Asked::Play(more) => game(home().as_deref()).and_then(|mut c| {
            c.args(more);
            system::become_(c).map_err(|e| format!("The game could not be started: {e}"))
        }),
        Asked::Game => game(None).and_then(|mut c| {
            c.args(&words);
            system::become_(c).map_err(|e| format!("The game could not be started: {e}"))
        }),
    };
    Some(done.unwrap_or_else(|e| {
        println!("{e}");
        1
    }))
}

/// The game itself: APPDIR/bluewake on Linux, the folder app beside BlueWake.exe on Windows.
fn binary() -> Result<PathBuf, String> {
    let exe = env::current_exe().map_err(|e| e.to_string())?;
    let here = exe.parent().unwrap_or(Path::new("."));
    let at = if cfg!(windows) { here.join(r"app\BlueWake.exe") } else { here.join("../../bluewake/AppRun") };
    let at = env::var_os("BLUEWAKE_SETUP_GAME").map(PathBuf::from).unwrap_or(at);
    at.is_file().then_some(at).ok_or("The game is missing from this package. Download BlueWake again.".into())
}

/// What starts the game, with the saves of that setup.
pub fn game(home: Option<&Path>) -> Result<Command, String> {
    let mut c = system::command(&binary()?);
    let data = home.and_then(places::mark).and_then(|m| m.data);
    if let Some(d) = data.filter(|_| env::var_os("BLUEWAKE_DATA_DIR").is_none() && places::launchers().is_none()) {
        c.env("BLUEWAKE_DATA_DIR", d);
    }
    Ok(c)
}

fn progress(share: f64, text: &str) {
    use std::io::Write;
    println!("progress {share:.3} {text}");
    let _ = std::io::stdout().flush();
}

fn prepare(words: &[OsString]) -> Result<(), String> {
    let data = value(words, "--data").map(PathBuf::from).or_else(places::launchers).filter(|d| d.is_absolute()).ok_or("Say with --data where the game's files go: a whole path.")?;
    let game = value(words, "--game").map(PathBuf::from).ok_or("Say with --game which disc image to use.")?;
    // The number stays where it is until something is made: launchers open their window when it moves.
    progress(0.0, "Checking your disc");
    let (ready, version) = (data.join(READY), env!("CARGO_PKG_VERSION"));
    if std::fs::read_to_string(&ready).is_ok_and(|t| t.trim() == version) && disc::prepared(&data, &game) {
        // Written again: a launcher may look for what this run left.
        disc::put(&ready, version).map_err(|e| e.to_string())?;
        progress(1.0, "Already built");
        return Ok(());
    }
    let found = disc::look(&game);
    // The game reads this very file while it plays, so a packed one is no use here.
    let why = if found.packed { Some("This is a packed image (.ciso). Please use the plain .iso or .gcm of your disc.".into()) } else { found.problem };
    if let Some(why) = why {
        println!("wrong-input game {}", why.replace('\n', " "));
        return Err(why);
    }
    std::fs::create_dir_all(&data).map_err(|e| format!("{} could not be made: {e}", data.display()))?;
    let _ = std::fs::remove_file(&ready);
    let mut last = 0.0;
    let done = disc::prepare(&data, &game, &mut |s| {
        if s > last + 0.01 {
            last = s;
            progress(0.02 + s * 0.96, "Reading the game's code from your disc");
        }
        true
    });
    done.inspect_err(|e| {
        if e.contains("revision") {
            println!("wrong-input game {}", e.replace('\n', " "));
        }
    })?;
    disc::put(&ready, version).map_err(|e| e.to_string())?;
    progress(1.0, "Ready to set sail");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn of(line: &str, launcher: bool) -> Asked {
        asked(&line.split_whitespace().map(OsString::from).collect::<Vec<_>>(), launcher)
    }

    #[test]
    fn words_lead_to_the_right_place() {
        assert_eq!(of("", false), Asked::Window);
        assert_eq!(of("--setup --home=/a", false), Asked::Window);
        assert_eq!(of("", true), Asked::Game);
        assert_eq!(of("--disc /a.iso", false), Asked::Game);
        assert_eq!(of("--disc /a.iso", true), Asked::Game);
        assert_eq!(of("--play --home=/a --fullscreen", false), Asked::Play(vec!["--fullscreen".into()]));
        assert_eq!(of("--prepare --game=/a --data=/b", true), Asked::Prepare);
    }

    #[test]
    fn a_value_may_have_spaces() {
        let w: Vec<OsString> = ["--game=/a b.iso", "--data", "/c d"].map(OsString::from).into();
        assert_eq!(value(&w, "--game").as_deref(), Some("/a b.iso"));
        assert_eq!(value(&w, "--data").as_deref(), Some("/c d"));
        assert_eq!(value(&w, "--home"), None);
    }
}
