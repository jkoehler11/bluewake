//! What differs between Linux and Windows: starting the game, what the computer can do, entries in the menu.

use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// What an AppImage puts into its own environment for the window. The game would load our libraries instead of its own.
#[cfg(unix)]
const OURS: [&str; 8] = ["GTK_THEME", "LD_LIBRARY_PATH", "LD_PRELOAD", "APPDIR", "ARGV0", "OWD", "GDK_BACKEND", "WEBKIT_SKIA_ENABLE_CPU_RENDERING"];

/// The value without the parts that point into our AppImage; None when nothing is left.
#[cfg(unix)]
fn without(value: &str, bundle: &str) -> Option<String> {
    let rest: Vec<_> = value.split(':').filter(|p| !p.starts_with(bundle)).collect();
    let rest = rest.join(":");
    (!rest.is_empty()).then_some(rest)
}

/// A command with a clean environment.
pub fn command(program: &Path) -> Command {
    #[cfg_attr(not(unix), allow(unused_mut))]
    let mut c = Command::new(program);
    #[cfg(unix)]
    if let Ok(bundle) = std::env::var("APPDIR") {
        for (name, value) in std::env::vars_os() {
            let Some(value) = value.to_str().filter(|v| v.contains(&bundle)) else { continue };
            // RecompLauncher's own words point into the folder too, and the game needs them.
            if name.to_string_lossy().starts_with("RECOMPLAUNCHER") || name.to_string_lossy().starts_with("BLUEWAKE_") || name.to_string_lossy().starts_with("DOL_") || name == "APPIMAGE" {
                continue;
            }
            match without(value, &bundle) {
                Some(rest) => c.env(name, rest),
                None => c.env_remove(name),
            };
        }
        for name in OURS {
            c.env_remove(name);
        }
        // AppRun goes into its own folder before it starts us. Paths the player typed count from where they were.
        let here = std::env::current_dir().unwrap_or_default();
        let before = ["OWD", "PWD"].iter().filter_map(std::env::var_os).map(PathBuf::from).find(|p| p.is_absolute() && p.is_dir() && !p.starts_with(&bundle));
        if let Some(before) = before.filter(|_| here.starts_with(&bundle)) {
            c.current_dir(before);
        }
    }
    c
}

/// Where this program lies. An AppImage runs from a folder that goes away again, so there it is the file itself.
pub fn program() -> io::Result<PathBuf> {
    match appimage() {
        Some(p) => Ok(p),
        None => std::env::current_exe(),
    }
}

pub fn appimage() -> Option<PathBuf> {
    std::env::var_os("APPIMAGE").filter(|_| cfg!(unix) && std::env::var_os("APPDIR").is_some()).map(PathBuf::from).filter(|p| p.is_file())
}

/// Turns into that program, or waits for it: who started us then sees how long it runs and how it ends.
pub fn become_(mut c: Command) -> io::Result<i32> {
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        Err(c.exec())
    }
    #[cfg(windows)]
    Ok(c.status()?.code().unwrap_or(1))
}

/// Why the game would not run on this computer.
pub fn lacks() -> Option<String> {
    #[cfg(target_arch = "x86_64")]
    if !std::arch::is_x86_feature_detected!("avx2") {
        return Some("This computer's processor has no AVX2, which BlueWake needs. Intel has it since 2013, AMD since 2015.".into());
    }
    #[cfg(target_env = "gnu")]
    {
        // SAFETY: answers a fixed text that ends with a zero.
        let have = unsafe { std::ffi::CStr::from_ptr(libc::gnu_get_libc_version()) }.to_string_lossy().to_string();
        if old(&have) {
            return Some(format!("This Linux is too old for BlueWake: it has glibc {have}, and 2.38 is needed."));
        }
    }
    None
}

#[cfg(target_env = "gnu")]
fn old(have: &str) -> bool {
    let n: Vec<u32> = have.split('.').map(|p| p.parse().unwrap_or(0)).collect();
    n < vec![2, 38]
}

/// One word of a .desktop file's Exec line.
#[cfg(unix)]
pub fn quoted(path: &str) -> String {
    let mut s = String::from("\"");
    for c in path.chars() {
        match c {
            // The file's own escapes come first, then those of Exec.
            '\\' => s.push_str("\\\\\\\\"),
            '"' | '`' | '$' => {
                s.push_str("\\\\");
                s.push(c);
            }
            '%' => s.push_str("%%"),
            c => s.push(c),
        }
    }
    s + "\""
}

/// The name BlueWake's own setup window gives its entry, so that there are never two.
pub const ENTRY: &str = if cfg!(windows) { "BlueWake.lnk" } else { "dev.bluewake.BlueWake.desktop" };

/// It starts the game at once. Its second action, on Linux, opens this window.
#[cfg(unix)]
pub fn shortcut(folder: &Path, home: &Path, program: &Path, on_desktop: bool) -> io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    std::fs::create_dir_all(folder)?;
    // AppImageLauncher offers to move an AppImage elsewhere when it is started. This one has to stay, or the shortcut leads nowhere.
    let exec = |what: &str| format!("env APPIMAGELAUNCHER_DISABLE=1 {} {what} {}", quoted(&program.to_string_lossy()), quoted(&format!("--home={}", home.to_string_lossy())));
    let text = format!(
        "[Desktop Entry]\nType=Application\nName=BlueWake\nComment=The Legend of Zelda: The Wind Waker, statically recompiled\nExec={}\nIcon={}\nCategories=Game;\nTerminal=false\nActions=Setup;\n\n[Desktop Action Setup]\nName=Set up BlueWake\nExec={}\n",
        exec("--play"),
        home.join("icon.png").to_string_lossy().replace('\\', "\\\\"),
        exec("--setup"),
    );
    let to = folder.join(ENTRY);
    std::fs::write(&to, text)?;
    // Desktops start one that lies on them only when it may be run.
    std::fs::set_permissions(&to, std::fs::Permissions::from_mode(if on_desktop { 0o755 } else { 0o644 }))
}

#[cfg(windows)]
fn powershell(script: &str) -> Command {
    use std::os::windows::process::CommandExt;
    let mut c = Command::new("powershell");
    c.args(["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-Command", script]).stdin(Stdio::null());
    c.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    c
}

/// It starts the game at once.
#[cfg(windows)]
pub fn shortcut(folder: &Path, home: &Path, program: &Path, _on_desktop: bool) -> io::Result<()> {
    std::fs::create_dir_all(folder)?;
    // The names go through the environment, so that no sign in them means anything to PowerShell.
    let script = "$s = (New-Object -ComObject WScript.Shell).CreateShortcut($env:BW_LINK); $s.TargetPath = $env:BW_PROGRAM; \
        $s.Arguments = '--play --home=\"' + $env:BW_HOME + '\"'; $s.WorkingDirectory = $env:BW_HOME; $s.IconLocation = $env:BW_PROGRAM; $s.Save()";
    let ran = powershell(script).env("BW_LINK", folder.join(ENTRY)).env("BW_PROGRAM", program).env("BW_HOME", home).status()?;
    ran.success().then_some(()).ok_or_else(|| io::Error::other("Windows did not make the shortcut"))
}

/// Whether a shortcut names this folder: a .desktop file as text, a .lnk in two bytes a letter.
pub fn leads(file: &[u8], home: &Path) -> bool {
    #[cfg(unix)]
    let word = quoted(&format!("--home={}", home.to_string_lossy())).into_bytes();
    #[cfg(windows)]
    let word: Vec<u8> = format!("--home=\"{}\"", home.to_string_lossy()).encode_utf16().flat_map(u16::to_le_bytes).collect();
    file.windows(word.len()).any(|p| p == word.as_slice())
}

/// Windows keeps a program that runs. So a small script waits until we have ended and takes it, and its folder when that is empty then.
#[cfg(windows)]
pub fn after_us(program: &Path, home: &Path) -> io::Result<()> {
    let script = "Wait-Process -Id $env:BW_US -ErrorAction SilentlyContinue; Start-Sleep 2; Remove-Item -LiteralPath $env:BW_PROGRAM -Force; \
        if (-not (Get-ChildItem -LiteralPath $env:BW_HOME -Force)) { Remove-Item -LiteralPath $env:BW_HOME }";
    powershell(script)
        .current_dir(std::env::temp_dir())
        .env("BW_US", std::process::id().to_string())
        .env("BW_PROGRAM", program)
        .env("BW_HOME", home)
        .spawn()
        .map(|_| ())
}

/// Shows a folder in the file manager, or a page in the browser.
pub fn show(what: &Path) -> io::Result<()> {
    let with = if cfg!(windows) { "explorer" } else { "xdg-open" };
    command(Path::new(with)).arg(what).stdin(Stdio::null()).spawn().map(|_| ())
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    #[test]
    fn our_own_parts_of_a_path_go() {
        assert_eq!(without("/tmp/.mount_x/usr/bin:/usr/bin", "/tmp/.mount_x").as_deref(), Some("/usr/bin"));
        assert_eq!(without("/tmp/.mount_x/usr", "/tmp/.mount_x"), None);
    }

    #[test]
    fn a_name_in_exec_is_safe() {
        assert_eq!(quoted("/a b/100%"), "\"/a b/100%%\"");
        assert_eq!(quoted("/a$b"), "\"/a\\\\$b\"");
    }

    #[cfg(target_env = "gnu")]
    #[test]
    fn versions_are_compared_as_numbers() {
        assert!(old("2.35") && old("2.4") && !old("2.38") && !old("2.41"));
    }
}
