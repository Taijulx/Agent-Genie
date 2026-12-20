//! Tauri v2 entry point for Agent Genie.
//!
//! The CLI in `src/main.rs`, the local page in `src/window/` and the hand-written
//! WebView2 host in `src/system/windows/` are left untouched. This library is
//! the new window host: it boots the same HTML page with a small compatibility
//! shim instead of WebView2.

use serde_json::{Value, json};
use tauri::{Emitter, Manager};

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
        .invoke_handler(tauri::generate_handler![
            window_word,
            host_get,
            host_post,
            ping,
        ])
        .setup(|app| {
            // The old page listens on `message`. The shim maps that event to
            // WebView2's addEventListener("message", ...). Send a boot event so
            // the event path is live as soon as the page loads.
            app.emit("host-message", json!({"ready": true}))?;
            Ok(())
        })
        // The config is not beside Cargo.toml; it is in src-tauri/.
        .run(tauri::generate_context!("src-tauri/tauri.conf.json"))
        .expect("error while running Agent Genie");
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

/// The page's `get("...")` calls are redirected to this command by the shim.
/// Only the small boot payloads are answered here; real work stays in the
/// existing `src/window/` server and will be wired in a later phase.
#[tauri::command]
fn host_get(what: String) -> Result<Value, String> {
    Ok(match what.as_str() {
        "setup" => boot_setup(),
        "history" => json!({"tasks": []}),
        "memory" => json!({"folders": [], "apps": [], "taste": []}),
        "skills" => json!({"skills": []}),
        "routines" => json!({"routines": []}),
        "watch" => json!({"lines": []}),
        "video" => json!({"title": "", "summary": ""}),
        _ => Value::Null,
    })
}

/// The page's `post("...")` calls are redirected here by the shim.
#[tauri::command]
fn host_post(what: String, body: String, app: tauri::AppHandle) -> Result<(), String> {
    let _ = body;
    if what == "quit" {
        app.exit(0);
    }
    // Every other setting is accepted so the page can finish its first run;
    // the real state machine is still the one in src/window/.
    Ok(())
}

/// A minimal command to prove invoke() works before the page's own calls.
#[tauri::command]
fn ping() -> String {
    "pong".into()
}

/// The shape `refresh()` expects from get("setup").
fn boot_setup() -> Value {
    json!({
        "done": false,
        "system": "Agent Genie",
        "brains": [],
        "chosen": null,
        "keys": {
            "claude": null,
            "gemini": null,
            "openai": null,
            "openrouter": null,
            "commandcode": null,
            "deepseek": null,
            "sarvam": null
        },
        "hearing": {"chosen": "", "models": []},
        "voiceFiles": {"size": "", "download": null},
        "local": {"engines": [], "models": []},
        "services": [],
        "shared": false,
        "microphone": false,
        "input": false,
        "screen": false,
        "control": false,
        "controlTest": null,
        "acts": false,
        "voice": {
            "ready": false,
            "speaks": false,
            "here": false,
            "key": "ctrl+space",
            "speak": true,
            "boy": false,
            "microphones": [],
            "microphone": ""
        },
        "way": "ask",
        "private": false,
        "startup": false
    })
}
