//! APM Rust：使用NSH（Native Shell）构建的跨平台Bilibili收藏夹音乐播放器。
//!
//! 针对Windows台式机、安卓手机和比亚迪Seal 06 EV（12.8英寸DiLink 100）车载主机
//! 来自一个纯粹的Rust代码库。

pub mod config;
pub mod desktop_tray;
pub mod format;
pub mod icons;
pub mod layout;
pub mod store;
pub mod theme_tokens;
pub mod ui;

use nsh_core::desktop::{TitleBarControls, TitleBarOptions, TitleBarStyle, WindowAttributes};
use nsh_core::element::desktop::window as app_window;
use nsh_core::prelude::*;

/// Registers the root component for `nsh run`, `nsh test`, and `nsh package`.
#[native_module("YugutouMusic/native")]
fn native(registry: &mut Registry) {
    registry.register::<App>();
}

/// Application root component mounted on Windows, Android, macOS, Linux, and Web.
#[component]
pub fn App() -> impl IntoElement {
    let store = store::AppStore::init();
    let mut title_bar = TitleBarOptions::default();
    title_bar.style = TitleBarStyle::Hidden;
    title_bar.controls = TitleBarControls::App;
    title_bar.height = Some(px(layout::ResolvedLayout::Desktop.metrics().top_bar_height));

    let mut window_attrs = WindowAttributes::default();
    window_attrs.close_on_press = Some(false);
    window_attrs.title_bar = Some(title_bar);

    app_window()
        .id("main")
        .title("鱼骨头播放器")
        .default_size(Size::new(
            px(layout::DEFAULT_WINDOW_WIDTH as f32),
            px(layout::DEFAULT_WINDOW_HEIGHT as f32),
        ))
        .attributes(window_attrs)
        .content(move || {
            desktop_tray::setup_desktop_tray(store.clone());
            ui::render_root(store.clone())
        })
}
