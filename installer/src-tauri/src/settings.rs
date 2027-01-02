//! What the player chose for the look and the controls, as lines of BlueWake's own settings file. Every other line stays as it is.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::Path;

/// The page may only set these, and only to plain words.
const KNOWN: [&str; 12] = [
    "BLUEWAKE_ASPECT",
    "BLUEWAKE_HD_LOOK",
    "DOL_AURORA_RENDER_SCALE",
    "DOL_AURORA_FRAME_INTERP",
    "DOL_AURORA_FRAME_INTERP_STEPS",
    "DOL_AURORA_EDGE_SMOOTHING",
    "DOL_AURORA_FULLSCREEN",
    "BLUEWAKE_PAD_SWAP_AB",
    "BLUEWAKE_STICK_CAMERA",
    "BLUEWAKE_JUMP_BUTTON",
    "BLUEWAKE_SPRINT_SPEED",
    "BLUEWAKE_MODS",
];

fn merged(old: &str, new: &BTreeMap<String, String>) -> String {
    let fine = |k: &str, v: &str| KNOWN.contains(&k) && v.chars().all(|c| c.is_ascii_alphanumeric() || ":._".contains(c));
    let mut left: BTreeMap<&str, &str> = new.iter().map(|(k, v)| (k.as_str(), v.as_str())).filter(|(k, v)| fine(k, v)).collect();
    let mut out = String::new();
    for l in old.lines() {
        match l.split_once('=').and_then(|(k, _)| left.remove_entry(k.trim())) {
            Some((k, v)) => out += &format!("{k}={v}\n"),
            None => out += &format!("{l}\n"),
        }
    }
    if out.is_empty() {
        out += "# BlueWake settings. Each can be changed in the game with F1 or Esc.\n";
    }
    for (k, v) in left {
        out += &format!("{k}={v}\n");
    }
    out
}

pub fn write(at: &Path, new: &BTreeMap<String, String>) -> io::Result<()> {
    if new.is_empty() {
        return Ok(());
    }
    let old = match fs::read_to_string(at) {
        Ok(t) => t,
        Err(e) if e.kind() == io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(e),
    };
    fs::create_dir_all(at.parent().unwrap_or(Path::new(".")))?;
    if !old.is_empty() {
        // One step back, for a player who liked it better before.
        fs::write(at.with_extension("ini.before-setup"), &old)?;
    }
    let part = at.with_extension("ini.part");
    fs::write(&part, merged(&old, new))?;
    fs::rename(part, at)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_what_was_chosen_changes() {
        let new = |a: &[(&str, &str)]| a.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect::<BTreeMap<_, _>>();
        let old = "# mine\nBLUEWAKE_KEY_MAP=a=b\nBLUEWAKE_ASPECT=4:3\n";
        let chosen = new(&[("BLUEWAKE_ASPECT", "16:9"), ("BLUEWAKE_HD_LOOK", "1"), ("LD_PRELOAD", "x"), ("BLUEWAKE_MODS", "a\nb=c")]);
        assert_eq!(merged(old, &chosen), "# mine\nBLUEWAKE_KEY_MAP=a=b\nBLUEWAKE_ASPECT=16:9\nBLUEWAKE_HD_LOOK=1\n");
        assert!(merged("", &new(&[("BLUEWAKE_MODS", "")])).ends_with("BLUEWAKE_MODS=\n"));
    }
}
