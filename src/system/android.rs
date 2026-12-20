//! Android scaffold backend.
//!
//! This is only enough to let the Tauri scaffold compile. It deliberately
//! reports no abilities: screen, input and user watching are not built yet, so
//! Mikuda must not act on Android. See docs/describe/safety.md.

use std::{
    sync::OnceLock,
    time::{Duration, Instant},
};

use super::{Abilities, Front, OpenWindow, System, WindowAction};
use crate::{
    guard::Inbox,
    input::Input,
    screen::{Monitor, Picture},
};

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
