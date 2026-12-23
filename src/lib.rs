//! APM Rust：使用NSH（Native Shell）构建的跨平台Bilibili收藏夹音乐播放器。
//!
//! 针对Windows台式机、安卓手机和比亚迪Seal 06 EV（12.8英寸DiLink 100）车载主机
//! 来自一个纯粹的Rust代码库。

pub mod icons;
pub mod store;
pub mod theme_tokens;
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
        .title("APM 收藏夹播放器")
        .default_size(Size::new(px(1280.0), px(800.0)))
        .content(move || ui::render_root(store.clone()))
}
