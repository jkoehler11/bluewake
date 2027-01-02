//! Where things lie: the program's folder (the player chooses it), and the data folder with the saves, which BlueWake itself decides.
//! The data folder is found the way the game finds it (linux_entry.c, win_entry.c), so saves from before are simply there.

use serde::{Deserialize, Serialize};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

/// Lies in the program's folder and says that it is ours.
pub const MARK: &str = "bluewake-setup.json";

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct Mark {
    pub version: String,
    /// Where the saves were when it was set up. The shortcuts start the game with it.
    pub data: Option<PathBuf>,
    /// All that was put into the folder, by name.
    pub files: Vec<String>,
}

pub fn mark(home: &Path) -> Option<Mark> {
    serde_json::from_str(&fs::read_to_string(home.join(MARK)).ok()?).ok()
}

fn folder(name: &str) -> Option<PathBuf> {
    env::var_os(name).map(PathBuf::from).filter(|p| p.is_absolute())
}

/// The launcher's folder for the game, when RecompLauncher started us.
pub fn launchers() -> Option<PathBuf> {
    folder("RECOMPLAUNCHER_DATA")
}

fn config() -> Option<PathBuf> {
    if cfg!(windows) {
        folder("APPDATA")
    } else {
        folder("XDG_CONFIG_HOME").or_else(|| folder("HOME").map(|h| h.join(".config")))
    }
    .map(|p| p.join("BlueWake"))
}

pub struct Data {
    pub path: PathBuf,
    /// BlueWake was told to keep its data here, and the folder is gone (or its drive is not there).
    pub lost: Option<PathBuf>,
}

pub fn data() -> Option<Data> {
    if let Some(path) = folder("BLUEWAKE_DATA_DIR").or_else(launchers) {
        return Some(Data { path, lost: None });
    }
    let usual = if cfg!(windows) { folder("APPDATA") } else { folder("XDG_DATA_HOME").or_else(|| folder("HOME").map(|h| h.join(".local/share"))) }?.join("BlueWake");
    // Only the Linux build asks for another place, in its own setup window.
    let told = config().filter(|_| cfg!(unix)).and_then(|c| fs::read_to_string(c.join("install.txt")).ok());
    match told.as_deref().and_then(|t| t.lines().next()).map(PathBuf::from).filter(|p| p.is_absolute()) {
        Some(p) if p.is_dir() => Some(Data { path: p, lost: None }),
        lost => Some(Data { path: usual, lost }),
    }
}

/// The settings file, by the rules of the game.
pub fn settings() -> Option<PathBuf> {
    folder("BLUEWAKE_SETTINGS").or_else(|| launchers().map(|d| d.join("settings.ini"))).or_else(|| config().map(|c| c.join("settings.ini")))
}

#[derive(Serialize)]
pub struct Home {
    pub path: String,
    /// The version that is set up there.
    pub version: Option<String>,
    /// GB free on that disk.
    pub free: f64,
    pub problem: Option<&'static str>,
}

pub fn home(at: &Path) -> Home {
    let mut there = at;
    while !there.exists() {
        match there.parent() {
            Some(p) => there = p,
            None => break,
        }
    }
    let problem = if !at.is_absolute() {
        Some("Please choose a folder.")
    } else if at.is_file() {
        Some("This is a file. Please choose a folder.")
    } else if fs::metadata(there).map_or(true, |m| m.permissions().readonly()) {
        Some("Nothing can be written there. Please choose another folder.")
    } else {
        None
    };
    Home { path: at.to_string_lossy().into(), version: mark(at).map(|m| m.version), free: fs4::available_space(there).unwrap_or(0) as f64 / 1e9, problem }
}

/// A folder the player chose: BlueWake gets one of its own in it, except where it is already or where nothing else lies.
pub fn chosen(at: &Path) -> PathBuf {
    let own = at.file_name().is_some_and(|n| n.eq_ignore_ascii_case("bluewake"));
    let empty = fs::read_dir(at).is_ok_and(|mut d| d.next().is_none());
    if own || empty || mark(at).is_some() {
        at.to_path_buf()
    } else {
        at.join("BlueWake")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_full_folder_gets_one_of_ours_in_it() {
        let d = env::temp_dir().join(format!("bluewake-places-{}", std::process::id()));
        fs::create_dir_all(d.join("games/bluewake")).unwrap();
        fs::create_dir_all(d.join("empty")).unwrap();
        assert_eq!(chosen(&d.join("games")), d.join("games/BlueWake"));
        assert_eq!(chosen(&d.join("games/bluewake")), d.join("games/bluewake"));
        assert_eq!(chosen(&d.join("empty")), d.join("empty"));
        fs::write(d.join("games").join(MARK), r#"{"version":"1","data":null,"files":[]}"#).unwrap();
        assert_eq!(chosen(&d.join("games")), d.join("games"));
        assert_eq!(home(&d.join("games")).version.as_deref(), Some("1"));
        assert!(home(&d.join("not/there/yet")).free > 0.0);
        fs::remove_dir_all(d).unwrap();
    }
}
