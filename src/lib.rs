//! APM Rust: cross-platform Bilibili favorites music player built with NSH (Native Shell).
//!
//! Targets Windows desktop, Android phone, and BYD Seal 06 EV (12.8" DiLink 100) car head unit
//! from one pure Rust codebase.

pub mod store;
pub mod ui;

use nsh_core::element::desktop::window as app_window;
use nsh_core::prelude::*;

/// Registers the root component for `nsh run`, `nsh test`, and `nsh package`.
#[native_module("apm-rust/native")]
fn native(registry: &mut Registry) {
    registry.register::<App>();
}

/// Application root component mounted on Windows, Android, macOS, Linux, and Web.
#[component]
pub fn App() -> impl IntoElement {
    let store = store::AppStore::init();
    app_window()
        .id("main")
        .content(move || ui::render_root(store.clone()))
}
