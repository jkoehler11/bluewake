//! BlueWake's setup: a window (Vue, ../src) that finds the player's disc, prepares it, asks for the look, puts BlueWake in place and starts it.
//! It is also the one program of the package: launch.rs says what it does when it is started with words, by a shortcut or by RecompLauncher.
#![cfg_attr(windows, windows_subsystem = "windows")]

mod disc;
mod install;
mod launch;
mod page;
mod places;
mod settings;
mod system;

use serde::{Deserialize, Serialize};
use serde_json::json;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use tauri::{AppHandle, Emitter, Manager, RunEvent, State};

type Said<T> = Result<T, String>;

/// The install that runs: its switch to stop it.
#[derive(Default)]
struct Now(Mutex<Option<Arc<AtomicBool>>>);

/// The game that starts when the window is gone.
#[derive(Default)]
struct Next(Mutex<Option<std::process::Command>>);

/// What the setup remembers between two starts.
#[derive(Default, Serialize, Deserialize)]
struct Saved {
    home: Option<PathBuf>,
}

#[derive(Serialize)]
struct Begin {
    version: String,
    windows: bool,
    home: places::Home,
    disc: Option<disc::Disc>,
    data: String,
    /// There is a memory card already.
    saves: bool,
    /// Where BlueWake was told to keep its saves, when that folder is gone.
    lost: Option<PathBuf>,
    /// There are settings already.
    tuned: bool,
    /// Why the game would not run here.
    lacks: Option<String>,
    steps: [&'static str; 5],
}

fn words(e: impl std::fmt::Display) -> String {
    e.to_string()
}

fn book(app: &AppHandle) -> Option<PathBuf> {
    Some(app.path().app_config_dir().ok()?.join("setup.json"))
}

fn saved(app: &AppHandle) -> Saved {
    book(app).and_then(|f| std::fs::read_to_string(f).ok()).and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

fn data() -> Said<places::Data> {
    places::data().ok_or("The folder for saves could not be found.".into())
}

#[tauri::command(async)]
fn begin(app: AppHandle) -> Said<Begin> {
    let user = app.path().home_dir().map_err(words)?;
    let home = launch::home().or(saved(&app).home.filter(|h| places::mark(h).is_some())).unwrap_or_else(|| user.join("Games").join("BlueWake"));
    let data = data()?;
    let known = disc::remembered(&data.path).map(|d| disc::look(&d)).filter(|d| d.ok);
    let folders = [app.path().download_dir().ok(), Some(user.join("Downloads")), Some(user.join("Games")), Some(user.join("ROMs")), app.path().desktop_dir().ok(), app.path().document_dir().ok()];
    let mut folders: Vec<PathBuf> = folders.into_iter().flatten().collect();
    folders.dedup();
    Ok(Begin {
        version: app.package_info().version.to_string(),
        windows: cfg!(windows),
        home: places::home(&home),
        disc: known.or_else(|| disc::find(&folders)),
        saves: data.path.join("GZLE01.card").is_file(),
        data: data.path.to_string_lossy().into(),
        lost: data.lost,
        tuned: places::settings().is_some_and(|s| s.is_file()),
        lacks: system::lacks(),
        steps: install::STEPS,
    })
}

#[tauri::command(async)]
fn look_disc(path: String) -> disc::Disc {
    disc::look(Path::new(&path))
}

#[tauri::command(async)]
fn look_home(path: String) -> places::Home {
    places::home(&places::chosen(Path::new(&path)))
}

fn links(app: &AppHandle) -> (Option<PathBuf>, Option<PathBuf>) {
    let menu = app.path().data_dir().ok().map(|d| if cfg!(windows) { d.join(r"Microsoft\Windows\Start Menu\Programs") } else { d.join("applications") });
    (menu, app.path().desktop_dir().ok())
}

/// Answers whether it was finished. The page hears {"step", "share"} meanwhile.
#[tauri::command(async)]
fn install(app: AppHandle, now: State<Now>, wish: install::Wish) -> Said<bool> {
    let stop = Arc::new(AtomicBool::new(false));
    {
        let mut slot = now.0.lock().unwrap();
        if slot.is_some() {
            return Err("The setup is still at work.".into());
        }
        *slot = Some(stop.clone());
    }
    let (menu, desktop) = links(&app);
    let done = data().and_then(|d| {
        let around = install::Around { version: app.package_info().version.to_string(), data: d.path, settings: places::settings(), menu, desktop };
        let mut last = (String::new(), -1.0);
        install::run(&wish, &around, &stop, |step, share| {
            // A few hundred words are enough for a bar.
            if step != last.0 || share - last.1 > 0.003 {
                last = (step.into(), share);
                let _ = app.emit("said", json!({"step": step, "share": share}));
            }
        })
    });
    *now.0.lock().unwrap() = None;
    if done == Ok(true) {
        // Not worth a word when it fails: the setup then only asks again.
        if let Some(f) = book(&app) {
            let _ = std::fs::create_dir_all(f.parent().unwrap_or(Path::new(".")));
            let _ = std::fs::write(f, serde_json::to_string(&Saved { home: Some(wish.home) }).unwrap_or_default());
        }
    }
    done
}

#[tauri::command]
fn stop(now: State<Now>) {
    if let Some(s) = now.0.lock().unwrap().as_ref() {
        s.store(true, Ordering::Relaxed);
    }
}

/// The window goes, and this program turns into the game (at the end of main).
#[tauri::command(async)]
fn play(app: AppHandle, next: State<Next>, home: String) -> Said<()> {
    *next.0.lock().unwrap() = Some(launch::game(Some(Path::new(&home)))?);
    app.exit(0);
    Ok(())
}

#[tauri::command(async)]
fn weight(home: String) -> f64 {
    install::weight(Path::new(&home))
}

/// Takes BlueWake away, without the saves. Answers whether its folder holds other things and so stays.
#[tauri::command(async)]
fn remove(app: AppHandle, now: State<Now>, home: String) -> Said<bool> {
    if now.0.lock().unwrap().is_some() {
        return Err("The setup is still at work.".into());
    }
    // Windows does not let go of a folder that somebody works in.
    let _ = std::env::set_current_dir(std::env::temp_dir());
    let (menu, desktop) = links(&app);
    let others = install::remove(Path::new(&home), &[menu, desktop].into_iter().flatten().collect::<Vec<_>>())?;
    if let Some(f) = book(&app) {
        let _ = std::fs::remove_file(f);
    }
    Ok(others)
}

/// Shows the folder with the saves, or the program's.
#[tauri::command(async)]
fn show(home: Option<String>) -> Said<()> {
    let at = match home {
        Some(h) => PathBuf::from(h),
        None => data()?.path,
    };
    if !at.is_dir() {
        return Err("This folder is not there yet.".into());
    }
    system::show(&at).map_err(words)
}

/// Windows 10 may lack the part that draws the window. Then there is nothing to say it in but a plain box.
#[cfg(windows)]
fn can_draw() -> bool {
    use windows_sys::Win32::UI::WindowsAndMessaging::*;
    if tauri::webview_version().is_ok() {
        return true;
    }
    let wide = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
    let text = wide("The setup needs Microsoft's WebView2 Runtime, which this computer does not have.\n\nOpen Microsoft's page for it now? Install the Evergreen Runtime, then start BlueWake again.");
    let head = wide("BlueWake Setup");
    // SAFETY: both texts end with a zero and live until the call returns.
    if unsafe { MessageBoxW(std::ptr::null_mut(), text.as_ptr(), head.as_ptr(), MB_YESNO | MB_ICONINFORMATION) } == IDYES {
        let _ = system::show(Path::new("https://developer.microsoft.com/microsoft-edge/webview2/"));
    }
    false
}

fn main() {
    if let Some(code) = launch::run() {
        std::process::exit(code);
    }
    #[cfg(windows)]
    if !can_draw() {
        return;
    }
    #[cfg(target_os = "linux")]
    page::paint_safely();
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            if let Some(w) = app.get_webview_window("main") {
                let _ = w.unminimize();
                let _ = w.set_focus();
            }
        }))
        .plugin(tauri_plugin_dialog::init())
        .manage(Now::default())
        .manage(Next::default())
        .invoke_handler(tauri::generate_handler![begin, look_disc, look_home, install, stop, play, weight, remove, show])
        .setup(|app| {
            if let Some(w) = app.get_webview_window("main") {
                page::come_back(&w);
            }
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("the window could not be opened")
        .run(|app, e| {
            if let RunEvent::Exit = e {
                let Some(c) = app.state::<Next>().0.lock().unwrap().take() else { return };
                #[cfg(unix)]
                let done = system::become_(c).map(|_| ());
                // Windows cannot turn into another program, and nobody waits for this one.
                #[cfg(windows)]
                let done = { let mut c = c; c.spawn().map(|_| ()) };
                if let Err(e) = done {
                    eprintln!("The game could not be started: {e}");
                }
            }
        });
}
