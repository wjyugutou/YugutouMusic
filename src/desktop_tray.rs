//! PC 端窗口关闭拦截（最小化到系统托盘）与系统托盘右键菜单。
//!
//! 仅在桌面端（Windows / macOS / Linux）启用；移动端与车机端调用为空操作。

use nsh_core::desktop::{CloseReason, QuitMode};
use nsh_core::element::ImageSrc;
use nsh_core::element::desktop::{
    MenuItem, current_window, on_app_quit, on_reopen, quit, set_quit_mode, set_tray, tray,
};
use nsh_core::prelude::*;

use crate::icons::Icon;
use crate::store::AppStore;

/// 透明背景单色镂空鱼骨头播放徽章 SVG（作为系统托盘模板图标，自动随任务栏/菜单栏深浅色着色）。
const TRAY_ICON_SVG: &str = concat!(
    r#"<svg xmlns="http://www.w3.org/2000/svg" width="32" height="32" viewBox="80 64 384 384">"#,
    r#"<path fill="black" fill-rule="evenodd" d="#,
    r#""M 120 112 C 120 92 142 80 160 90 L 414 234 C 432 244 432 268 414 278 L 160 422 C 142 432 120 420 120 400 Z "#,
    r#"M 156 244 H 176 V 198 H 200 V 244 H 222 V 172 H 246 V 244 H 268 V 204 H 292 V 244 H 316 V 268 H 292 V 308 H 268 V 268 H 246 V 340 H 222 V 268 H 200 V 314 H 176 V 268 H 156 Z "#,
    r#"M 364 256 A 16 16 0 1 0 332 256 A 16 16 0 1 0 364 256 Z""#,
    r#"/></svg>"#,
);

fn menu_icon_svg(icon: Icon) -> ImageSrc {
    let markup = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24"><path fill="black" d="{}"/></svg>"#,
        icon.path()
    );
    ImageSrc::svg_markup(&markup)
}

/// 安装 PC 端托盘菜单及主窗口关闭最小化到托盘行为。
///
/// 必须在主窗口 [`nsh_core::element::desktop::window`] 的 `content` 渲染上下文内调用，
/// 以便 `current_window()` 绑定到主窗口。
pub fn setup_desktop_tray(store: AppStore) {
    if !is_desktop() {
        return;
    }

    set_quit_mode(QuitMode::Explicit);

    let win = current_window();

    // 顶部关闭按钮 / Alt+F4 / 任务栏关闭 -> 隐藏到系统托盘；系统注销/关机则正常退出。
    let win_close = win.clone();
    win.on_close_press(move |reason| {
        if reason == CloseReason::System {
            quit();
        } else {
            win_close.hide();
        }
    });

    // 系统请求重新激活应用时（如再次启动或点击 Dock），恢复并聚焦主窗口。
    let win_reopen = win.clone();
    on_reopen(move || {
        win_reopen.focus();
    });

    // 应用真正退出前停止播放器并清理媒体会话。
    let store_quit = store.clone();
    on_app_quit(move || {
        store_quit.stop();
        async {}
    });

    let tray_icon = ImageSrc::svg_markup(TRAY_ICON_SVG);
    let prev_icon = menu_icon_svg(Icon::SkipPrevious);
    let next_icon = menu_icon_svg(Icon::SkipNext);
    let quit_icon = menu_icon_svg(Icon::Close);

    effect(move || {
        let clean = store.clean_titles.get();
        let has_tracks = !store.tracks.get().is_empty();
        let tooltip = match store.current_track() {
            Some(track) => format!("鱼骨头播放器 - {}", track.display_title(clean)),
            None => "鱼骨头播放器".to_owned(),
        };

        let win_click = win.clone();
        let store_prev = store.clone();
        let store_next = store.clone();
        let store_exit = store.clone();

        set_tray(
            tray()
                .icon(tray_icon.clone())
                .tooltip(tooltip)
                .on_click(move |_| {
                    win_click.focus();
                })
                .menu([
                    MenuItem::new("上一首")
                        .icon(prev_icon.clone())
                        .disabled(!has_tracks)
                        .on_select(move || store_prev.prev_track()),
                    MenuItem::new("下一首")
                        .icon(next_icon.clone())
                        .disabled(!has_tracks)
                        .on_select(move || store_next.next_track(false)),
                    MenuItem::separator(),
                    MenuItem::new("退出")
                        .icon(quit_icon.clone())
                        .on_select(move || {
                            store_exit.stop();
                            quit();
                        }),
                ]),
        );
    });
}
