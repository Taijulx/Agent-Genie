//! Tauri v2 entry point for Agent Genie.
//!
//! The CLI in `src/main.rs` and the hand-written WebView2 host in
//! `src/system/windows/` are left untouched. The window's answers now come
//! from the real `src/window/` state machine, not from static boot payloads.

// The library compiles the same modules as the CLI binary, so most of them
// are only partly used here. Keep the build quiet without hiding real errors.
#![allow(dead_code)]

mod act;
mod app;
mod brain;
mod character;
mod control_check;
mod craft;
mod doctor;
mod door;
mod finder;
mod guard;
mod hands;
mod history;
mod input;
mod instant;
mod job;
mod jpeg;
mod keys;
mod live;
mod mcp;
mod measure;
mod memory;
mod notes;
mod risk;
mod routines;
mod screen;
mod setting_words;
mod settings;
mod skills;
mod speed;
mod system;
mod trail;
mod trial;
mod ui;
mod video;
mod voice;
mod web;
mod window;

#[cfg(test)]
mod pretend;
#[cfg(test)]
mod tests;

use std::sync::{
    Arc, Mutex,
    atomic::AtomicBool,
    mpsc::{Sender, channel},
};

use serde_json::{Value, json};
use tauri::{Emitter, Manager, State};

use crate::{
    brain::Showing,
    guard::Guard,
    history::History,
    job::Jobs,
    memory::Memory,
    routines::Routines,
    skills::Skills,
    ui::Panel,
    web::Web,
    window::{Parts, story::Who},
};

/// The real app state behind the Tauri window.
struct Host {
    /// Owns the same settings, history, skills and guard as the old page.
    window: Arc<window::Window>,
    /// A second sender, so the one inside Parts cannot close the line.
    _ask: Sender<String>,
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_process::init());

    // These plugins are desktop-only: their crates compile to nothing on
    // mobile, so their init symbols do not exist there. `desktop` is a cfg
    // alias defined by tauri-build.
    #[cfg(desktop)]
    let builder = builder
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            None,
        ))
        .plugin(tauri_plugin_single_instance::init(|_, _, _| {}));

    builder
        .setup(|app| {
            #[cfg(mobile)]
            {
                // App-private storage: no Windows registry, no %APPDATA%.
                let dir = app.path().app_config_dir().map_err(|e| e.to_string())?;
                std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
                crate::system::set_storage_root(dir);
            }
            app.manage(make_host()?);
            // The old page listens on `message`; the shim maps that to
            // event.listen("host-message", ...).
            app.emit("host-message", json!({"ready": true}))?;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            window_word,
            host_get,
            host_post,
            ping,
            android_status,
            open_android_settings,
        ])
        // The config is not beside Cargo.toml; it is in src-tauri/.
        .run(tauri::generate_context!("src-tauri/tauri.conf.json"))
        .expect("error while running Agent Genie");
}

/// Build the same state `app::run` builds, but leave the old UI loop and the
/// WebView2 host out. `window::Window` keeps serving it through `answer()`.
fn make_host() -> Result<Host, String> {
    let system = system::shared();
    let panel = Panel::new(system.clone());
    let guard = Arc::new(Guard::new(system.clone(), Arc::new(panel.clone())));
    let history: Arc<History> = Arc::new(History::new(&*system));
    let trail = Arc::new(crate::trail::Trail::new(&*system));
    let web: Arc<Web> = Web::new(guard.clone());
    let answer_only = Arc::new(AtomicBool::new(false));
    let showing = Arc::new(Showing::default());
    showing.choose(&answer_only, "do");
    let jobs = Arc::new(Jobs::new(system.clone(), guard.clone(), history.clone(), {
        let panel = panel.clone();
        Arc::new(move |text: &str| panel.story().add(Who::Mikuda, text, None))
    }));
    let routines = Arc::new(Routines::new(&*system));
    let skills = Arc::new(Skills::new(&*system));
    let memory = Arc::new(Memory::new(&*system));
    let (ask, requests) = channel();
    let parts = Parts {
        system,
        guard,
        panel,
        ask: Mutex::new(Some(ask.clone())),
        controls: None,
        brains: true,
        jobs: Some(jobs),
        web,
        history,
        trail,
        routines,
        skills,
        memory,
        answer_only,
        showing,
        quit: Arc::new(AtomicBool::new(false)),
    };
    let (window, _first) = window::Window::open(parts)?;
    // Answer typed requests locally. On mobile this is the instant path: no
    // brain and no screen control are needed for the first-try question.
    let answering = window.clone();
    std::thread::spawn(move || {
        while let Ok(request) = requests.recv() {
            let text = request.trim();
            let answer = if text.contains("what time") || text.contains("time is it") {
                local_time_answer()
            } else {
                "I can answer simple questions here. Acting on the screen is not \
                 built on this device yet."
                    .to_string()
            };
            answering.say(&answer);
        }
    });
    Ok(Host { window, _ask: ask })
}

/// A local clock answer, without any desktop API.
fn local_time_answer() -> String {
    let seconds = system::current().local_time().unwrap_or(0);
    format!("It is {:02}:{:02}.", seconds / 3600, seconds / 60 % 60)
}

/// The four words the old page sent through `window.chrome.webview.postMessage`.
#[tauri::command]
fn window_word(word: String, app: tauri::AppHandle) -> Result<(), String> {
    match word.as_str() {
        "theme dark" => title(&app, "Agent Genie (dark)"),
        "theme light" => title(&app, "Agent Genie"),
        "open" => {
            if let Some(window) = app.get_webview_window("main") {
                window.show().map_err(|e| e.to_string())?;
                window.set_focus().map_err(|e| e.to_string())?;
            }
            Ok(())
        }
        "hide quick" => Ok(()), // no quick/notch window in this scaffold yet
        other => Err(format!("unknown window word: {other}")),
    }
}

fn title(app: &tauri::AppHandle, text: &str) -> Result<(), String> {
    if let Some(window) = app.get_webview_window("main") {
        window.set_title(text).map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// `get("...")` from the page, answered by the real window state machine.
#[tauri::command]
fn host_get(what: String, host: State<'_, Host>) -> Result<Value, String> {
    let answer = host.window.bridge("GET", &what, "");
    if answer.status != 200 {
        return Err(String::from_utf8_lossy(&answer.body).into_owned());
    }
    let mut value: Value = serde_json::from_slice(&answer.body).map_err(|e| e.to_string())?;
    if what == "setup"
        && let Some(object) = value.as_object_mut()
    {
        object.insert("android".into(), android_status());
    }
    Ok(value)
}

/// `post("...")` from the page, answered by the real window state machine.
#[tauri::command]
fn host_post(
    what: String,
    body: String,
    app: tauri::AppHandle,
    host: State<'_, Host>,
) -> Result<(), String> {
    let answer = host.window.bridge("POST", &what, &body);
    if what == "quit" {
        app.exit(0);
        return Ok(());
    }
    if answer.status != 200 {
        return Err(String::from_utf8_lossy(&answer.body).into_owned());
    }
    Ok(())
}

/// A minimal command to prove invoke() works before the page's own calls.
#[tauri::command]
fn ping() -> String {
    "pong".into()
}

/// Status reported by the Kotlin bridge. On desktop there is no bridge.
#[tauri::command]
fn android_status() -> Value {
    #[cfg(mobile)]
    {
        system::bridge::status()
    }
    #[cfg(not(mobile))]
    {
        Value::Null
    }
}

/// Open an Android system settings page: "accessibility", "overlay",
/// "notifications" or "app". Runtime permission *requests* still need an
/// Activity; opening settings is the safe no-Activity path for now.
#[tauri::command]
fn open_android_settings(which: String) -> Result<(), String> {
    #[cfg(mobile)]
    {
        system::bridge::open_settings(&which)
    }
    #[cfg(not(mobile))]
    {
        Err(format!(
            "Android settings are not available here ({which})."
        ))
    }
}
