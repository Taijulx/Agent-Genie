//! Android backend.
//!
//! Screen, input and user watching are deliberately absent, so Mikuda must not
//! act on Android. Local settings and API keys are different: they live in the
//! app's private config folder, which needs no dangerous permission.

use std::{
    collections::HashMap,
    fs,
    io::Write,
    path::{Path, PathBuf},
    sync::OnceLock,
    time::{Duration, Instant},
};

use super::{Abilities, Front, OpenWindow, System, WindowAction};
use crate::{
    guard::Inbox,
    input::Input,
    screen::{Monitor, Picture},
};

static ROOT: OnceLock<PathBuf> = OnceLock::new();

/// Called once from Tauri setup with `app.path().app_config_dir()`.
#[allow(dead_code)] // called by the Tauri lib, not by the CLI binary
pub fn set_root(path: PathBuf) {
    let _ = ROOT.set(path);
}

fn root() -> Option<&'static Path> {
    ROOT.get().map(PathBuf::as_path)
}

fn file(name: &str) -> Option<PathBuf> {
    Some(root()?.join(name))
}

/// A small JSON map, written through a temp file so a crash cannot half it.
fn read_map(name: &str) -> HashMap<String, String> {
    file(name)
        .and_then(|path| fs::read_to_string(path).ok())
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

fn write_map(name: &str, map: &HashMap<String, String>) -> Result<(), String> {
    let path = file(name).ok_or("No app config folder yet.")?;
    let tmp = path.with_extension("tmp");
    let mut out = fs::File::create(&tmp).map_err(|e| e.to_string())?;
    out.write_all(
        serde_json::to_string(map)
            .map_err(|e| e.to_string())?
            .as_bytes(),
    )
    .map_err(|e| e.to_string())?;
    out.sync_all().map_err(|e| e.to_string())?;
    drop(out);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&tmp, fs::Permissions::from_mode(0o600)).map_err(|e| e.to_string())?;
    }
    fs::rename(&tmp, &path).map_err(|e| e.to_string())
}

pub struct Android;

impl System for Android {
    fn name(&self) -> &'static str {
        "Android"
    }

    fn abilities(&self) -> Abilities {
        Abilities::NONE
    }

    fn now(&self) -> Duration {
        static START: OnceLock<Instant> = OnceLock::new();
        START.get_or_init(Instant::now).elapsed()
    }

    fn sleep(&self, time: Duration) {
        std::thread::sleep(time);
    }

    fn data_folder(&self) -> Option<PathBuf> {
        root().map(|path| path.to_path_buf())
    }

    fn secret(&self, name: &str) -> Option<String> {
        read_map("secrets.json").remove(name)
    }

    fn keep_secret(&self, name: &str, value: Option<&str>) -> Result<(), String> {
        let mut map = read_map("secrets.json");
        match value {
            Some(value) => {
                map.insert(name.to_string(), value.to_string());
            }
            None => {
                map.remove(name);
            }
        }
        write_map("secrets.json", &map)
    }

    fn local_time(&self) -> Option<u32> {
        #[cfg(mobile)]
        unsafe {
            let now = libc::time(std::ptr::null_mut());
            let mut tm: libc::tm = std::mem::zeroed();
            if libc::localtime_r(&now, &mut tm).is_null() {
                return None;
            }
            Some(tm.tm_hour as u32 * 3600 + tm.tm_min as u32 * 60 + tm.tm_sec as u32)
        }
        #[cfg(not(mobile))]
        None
    }

    fn monitors(&self) -> Result<Vec<Monitor>, String> {
        Ok(Vec::new())
    }

    fn capture(&self, _monitor: &Monitor) -> Result<Picture, String> {
        Err("Seeing the screen is not built on Android yet.".into())
    }

    fn front(&self) -> Option<Front> {
        None
    }

    fn pointer(&self) -> (i32, i32) {
        (0, 0)
    }

    fn send(&self, _input: Input) -> Result<(), String> {
        Err("Mouse and keyboard control is not built on Android yet.".into())
    }

    fn watch(&self, _inbox: Inbox) -> Result<(), String> {
        Err("Watching the user is not built on Android yet.".into())
    }

    fn watching(&self) -> bool {
        false
    }

    fn hands_down(&self) -> bool {
        false
    }

    fn name_at(&self, _x: i32, _y: i32) -> Option<String> {
        None
    }

    fn windows(&self) -> Vec<OpenWindow> {
        Vec::new()
    }

    fn window(&self, _action: WindowAction, _id: &str) -> bool {
        false
    }

    fn open(&self, _launch: &super::Launch) -> Result<(), String> {
        Err("Opening apps is not built on Android yet.".into())
    }
}

/// JNI status helpers for `com.taijul.agentgenie.AgentGenieBridge`.
///
/// `tao::ndk_glue::onCreate` initializes `ndk_context` with the application
/// `Context` before Rust `main` starts, so we can pass that context to the
/// Kotlin static methods without modifying any generated Kotlin file. All
/// calls use `attach_current_thread` + `with_local_frame` so refs are freed.
#[cfg(mobile)]
#[allow(dead_code)] // called by the Tauri lib, not by the CLI binary
pub mod bridge {
    use jni::{JNIEnv, objects::JObject, sys::jobject};
    use ndk_context::android_context;
    use serde_json::{Value, json};

    const CLASS: &str = "com/taijul/agentgenie/AgentGenieBridge";
    const CTX: &str = "Landroid/content/Context;";

    fn with_env<T>(
        call: impl FnOnce(&mut JNIEnv<'_>, jobject) -> jni::errors::Result<T>,
    ) -> Result<T, String> {
        let context = android_context();
        let vm = unsafe { jni::JavaVM::from_raw(context.vm().cast()) }
            .map_err(|e| format!("JNI JavaVM: {e}"))?;
        let mut env = vm
            .attach_current_thread()
            .map_err(|e| format!("JNI attach: {e}"))?;
        env.with_local_frame(16, |env| call(env, context.context() as jobject))
            .map_err(|e| format!("JNI call: {e}"))
    }

    fn string(
        env: &mut JNIEnv<'_>,
        value: jni::objects::JString<'_>,
    ) -> jni::errors::Result<String> {
        Ok(env.get_string(&value)?.into())
    }

    /// The global application Context from ndk_context is alive for the whole
    /// process; borrow it as a JObject only inside `with_env`'s local frame.
    fn context_arg<'local>(ctx: jobject) -> JObject<'local> {
        // SAFETY: `ctx` is the raw GlobalRef pointer stored by tao/ndk-glue
        // and is never freed while the app runs.
        unsafe { JObject::from_raw(ctx) }
    }

    /// The values returned by the `android_status` Tauri command.
    pub fn status() -> Value {
        let api_level = with_env(|env, _| {
            env.call_static_method(CLASS, "getAndroidApiLevel", "()I", &[])?
                .i()
        })
        .ok();
        let accessibility = with_env(|env, ctx| {
            env.call_static_method(
                CLASS,
                "isAccessibilityEnabled",
                format!("({CTX})Z"),
                &[(&context_arg(ctx)).into()],
            )?
            .z()
        })
        .ok();
        let overlay = with_env(|env, ctx| {
            env.call_static_method(
                CLASS,
                "hasOverlayPermission",
                format!("({CTX})Z"),
                &[(&context_arg(ctx)).into()],
            )?
            .z()
        })
        .ok();
        let record_audio = with_env(|env, ctx| {
            env.call_static_method(
                CLASS,
                "hasRecordAudioPermission",
                format!("({CTX})Z"),
                &[(&context_arg(ctx)).into()],
            )?
            .z()
        })
        .ok();
        let notifications = with_env(|env, ctx| {
            env.call_static_method(
                CLASS,
                "hasNotificationPermission",
                format!("({CTX})Z"),
                &[(&context_arg(ctx)).into()],
            )?
            .z()
        })
        .ok();
        let device = with_env(|env, _| {
            let value = env
                .call_static_method(CLASS, "getDeviceInfo", "()Ljava/lang/String;", &[])?
                .l()?;
            string(env, value.into())
        })
        .ok();
        let version = with_env(|env, ctx| {
            let value = env
                .call_static_method(
                    CLASS,
                    "getVersionName",
                    format!("({CTX})Ljava/lang/String;"),
                    &[(&context_arg(ctx)).into()],
                )?
                .l()?;
            string(env, value.into())
        })
        .ok();
        json!({
            "apiLevel": api_level,
            "accessibility": accessibility,
            "overlay": overlay,
            "recordAudio": record_audio,
            "notifications": notifications,
            "device": device,
            "version": version,
        })
    }

    /// Open an Android system settings page. `which` is one of
    /// "accessibility", "overlay", "notifications", "app".
    pub fn open_settings(which: &str) -> Result<(), String> {
        let method = match which {
            "accessibility" => "openAccessibilitySettings",
            "overlay" => "openOverlaySettings",
            "notifications" => "openNotificationSettings",
            "app" => "openAppSettings",
            other => return Err(format!("Unknown Android settings page: {other}")),
        };
        with_env(|env, ctx| {
            env.call_static_method(
                CLASS,
                method,
                format!("({CTX})V"),
                &[(&context_arg(ctx)).into()],
            )?;
            Ok(())
        })
    }
}
