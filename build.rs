//! Puts the icon into the old Windows host, and builds Tauri's context.
//!
//! Cargo.toml is at the repository root but tauri.conf.json lives in
//! src-tauri/, so both tauri-build and `tauri::generate_context!` are told the
//! path explicitly. See src/lib.rs.
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
};

fn main() {
    println!("cargo:rerun-if-changed=assets/mikuda.rc");
    println!("cargo:rerun-if-changed=assets/mikuda.ico");
    println!("cargo:rerun-if-changed=src-tauri/tauri.conf.json");

    // Old hand-written WebView2 host. Keep it only for Windows targets and
    // only when its feature is on. This is a *target* check: build scripts run
    // on the host, so #[cfg(target_os)] would be wrong here. Cargo passes
    // enabled features to build scripts as CARGO_FEATURE_* environment vars.
    if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows")
        && env::var_os("CARGO_FEATURE_LEGACY_WEBVIEW2").is_some()
    {
        icon();
        loader(&PathBuf::from(env::var_os("OUT_DIR").unwrap_or_default()));
    }

    // Tauri generated context, capabilities and (on Android) Gradle files.
    // The config and capabilities are in src-tauri/, not beside this manifest.
    tauri_build::try_build(
        tauri_build::Attributes::new()
            .config_path("src-tauri/tauri.conf.json")
            .capabilities_path_pattern("src-tauri/capabilities/**/*.json")
            .app_manifest(tauri_build::AppManifest::new().commands(&[
                "window_word",
                "host_get",
                "host_post",
                "ping",
                "android_status",
                "open_android_settings",
            ])),
    )
    .expect("failed to run tauri-build");
}

/// Icon resource for the legacy Windows host.
fn icon() {
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap_or_default());
    let object = out.join("icon.o");
    let made = Command::new("windres")
        .args(["-I", "assets", "assets/mikuda.rc", "-O", "coff", "-o"])
        .arg(&object)
        .status();
    if made.is_ok_and(|status| status.success()) {
        println!("cargo:rustc-link-arg-bins={}", object.display());
    } else {
        // The program works without it.
        println!("cargo:warning=windres was not found, so the program has no icon");
    }
}

/// WebView2Loader.dll comes with the webview2-com-sys library. The legacy host
/// loads it from beside the program; without it that window is Edge.
fn loader(out: &Path) {
    let arch = match env::var("CARGO_CFG_TARGET_ARCH").as_deref() {
        Ok("x86_64") => "x64",
        Ok("aarch64") => "arm64",
        Ok("x86") => "x86",
        _ => return,
    };
    let home = env::var_os("CARGO_HOME")
        .map(PathBuf::from)
        .or_else(|| env::var_os("USERPROFILE").map(|home| PathBuf::from(home).join(".cargo")));
    let found = home
        .map(|home| home.join("registry").join("src"))
        .and_then(|src| fs::read_dir(src).ok())
        .into_iter()
        .flatten()
        .flatten()
        .map(|index| {
            index
                .path()
                .join("webview2-com-sys-0.39.1")
                .join(arch)
                .join("WebView2Loader.dll")
        })
        .find(|file| file.is_file());
    // OUT_DIR is inside target/<profile>/build.
    let program = out
        .ancestors()
        .find(|folder| folder.file_name().is_some_and(|name| name == "build"))
        .and_then(Path::parent);
    match (found, program) {
        (Some(file), Some(program)) => {
            println!("cargo:rerun-if-changed={}", file.display());
            if fs::copy(&file, program.join("WebView2Loader.dll")).is_err() {
                println!("cargo:warning=WebView2Loader.dll could not be copied");
            }
        }
        _ => println!("cargo:warning=WebView2Loader.dll was not found, so the window is Edge"),
    }
}
