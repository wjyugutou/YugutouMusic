//! Account login (QR / Bilibili App deep-link), device layout switcher, offline cache, and updater panel.

use nsh_base::button;
use nsh_core::prelude::*;

use crate::format::format_bytes;
use crate::icons::{Icon, icon, icon_reactive};
use crate::layout::{DeviceLayout, ResolvedLayout};
use crate::store::AppStore;
use crate::theme_tokens::{
    CHAMFER_SM, FONT_MONO_STACK, MOTION_STATE_MS, RADIUS_DEFAULT, RADIUS_SM, bg_surface,
    bg_surface_card, bg_surface_card_hover, bg_surface_panel, bg_surface_selected,
    effective_duration, error_border_soft, error_color, error_hover_bg, error_hsla, error_tint_bg,
    glow_primary, on_surface, on_surface_hud, on_surface_hud_hsla, on_surface_variant, outline,
    outline_bright, primary, primary_border_soft, primary_hsla, primary_tint_bg,
};

use super::components::{CyberBadgeTone, cyber_badge, cyber_primary_btn, cyber_secondary_btn};
use super::updater_card::render_updater_card;

pub(super) fn render_account_panel(
    store: AppStore,
    resolved: impl Fn() -> ResolvedLayout + Clone + 'static,
) -> impl IntoElement {
    let s_back = store.clone();
    on_back_press(move || {
        s_back.ui.close_account_panel();
        true
    });

    let r_pad = resolved.clone();
    let r_login_btn = resolved.clone();
    let r_qr_layout = resolved;

    let s_auth_badge = store.clone();
    let s_sess = store.clone();
    let s_app_start = store.clone();
    let s_qr_start = store.clone();
    let s_qr_show = store.clone();
    let s_qr_body = store.clone();
    let s_logout = store.clone();
    let s_sync_f = store.clone();
    let s_mode_badge = store.clone();
    let s_m_auto = store.clone();
    let s_m_desk = store.clone();
    let s_m_mob = store.clone();
    let s_m_car = store.clone();
    let s_cache_cnt = store.clone();
    let s_cache_sz = store.clone();
    let s_cache_clr = store.clone();
    let s_export = store.clone();
    let s_upd = store;

    scroll().flex_1().bg(bg_surface()).child(
        view()
            .w_full()
            .items_center()
            .p(move || px(r_pad().metrics().settings_padding))
            .child(
                view()
                    .w_full()
                    .max_w(px(900.0))
                    .flex_col()
                    .gap(px(16.0))
                    .child(render_settings_header())
                    .child(
                        settings_card(
                            Icon::QrCodeScanner,
                            "B站账号登录",
                            render_auth_status_badge(s_auth_badge),
                        )
                        .child(
                            text(move || match s_sess.session.get() {
                                Some(s) if s.is_logged_in() => {
                                    format!("当前登录：{}  (UID: {})", s.username, s.mid)
                                }
                                _ => "当前未登录 B站账号（公开收藏夹无需登录，直接输入 ID 即可播放）"
                                    .into(),
                            })
                            .font_family(FONT_MONO_STACK)
                            .tabular_nums()
                            .text_size(px(13.5))
                            .text_color(on_surface_hud()),
                        )
                        .child(
                            view()
                                .flex_row()
                                .flex_wrap()
                                .items_center()
                                .gap_2()
                                .child(
                                    when(move || r_login_btn() == ResolvedLayout::Mobile, {
                                        let s_app = s_app_start.clone();
                                        move || {
                                            let s = s_app.clone();
                                            cyber_primary_btn(
                                                "拉起 B站 App 登录",
                                                Some(Icon::QrCode2),
                                                CHAMFER_SM,
                                                move || s.start_app_login(),
                                            )
                                        }
                                    })
                                    .otherwise({
                                        let s_qr = s_qr_start.clone();
                                        move || {
                                            let s = s_qr.clone();
                                            cyber_primary_btn(
                                                "发起 B站二维码登录",
                                                Some(Icon::QrCode2),
                                                CHAMFER_SM,
                                                move || s.start_qr_login(),
                                            )
                                        }
                                    }),
                                )
                                .child(settings_icon_btn(
                                    "同步我的收藏夹",
                                    Icon::Sync,
                                    primary_hsla(),
                                    move || s_sync_f.refresh_account_and_folders(),
                                ))
                                .child(settings_danger_btn(
                                    "退出登录",
                                    Icon::Logout,
                                    move || s_logout.logout(),
                                )),
                        )
                        .child(when(
                            move || s_qr_show.qr_phase.with(|p| p.is_visible()),
                            move || {
                                let s_m = s_qr_body.clone();
                                let s_d = s_qr_body.clone();
                                let r_m = r_qr_layout.clone();
                                when(
                                    move || r_m() == ResolvedLayout::Mobile,
                                    move || render_mobile_login_card(s_m.clone()),
                                )
                                .otherwise(move || render_desktop_login_card(s_d.clone()))
                            },
                        )),
                    )
                    .child(
                        settings_card(
                            Icon::Devices,
                            "三端显示模式（Windows / Android / 海豹06EV 车机）",
                            cyber_badge(
                                move || layout_mode_tag(s_mode_badge.layout_mode.get()).into(),
                                CyberBadgeTone::Primary,
                            ),
                        )
                        .child(
                            view()
                                .flex_row()
                                .flex_wrap()
                                .gap_2()
                                .child(mode_select_btn(
                                    s_m_auto,
                                    DeviceLayout::Auto,
                                    Icon::Sparkles,
                                    "自动适配",
                                ))
                                .child(mode_select_btn(
                                    s_m_desk,
                                    DeviceLayout::Desktop,
                                    Icon::DesktopWindows,
                                    "Windows 桌面模式",
                                ))
                                .child(mode_select_btn(
                                    s_m_mob,
                                    DeviceLayout::Mobile,
                                    Icon::PhoneAndroid,
                                    "Android 手机模式",
                                ))
                                .child(mode_select_btn(
                                    s_m_car,
                                    DeviceLayout::Car,
                                    Icon::DirectionsCar,
                                    "海豹06EV 车机模式",
                                )),
                        ),
                    )
                    .child(
                        settings_card(
                            Icon::HardDrive,
                            "离线缓存与多端同步",
                            cyber_badge(|| "LOCAL STORAGE".into(), CyberBadgeTone::Neutral),
                        )
                        .child(
                            view()
                                .flex_row()
                                .flex_wrap()
                                .items_center()
                                .gap(px(6.0))
                                .child(
                                    text("本地音频缓存：")
                                        .text_size(px(13.5))
                                        .text_color(on_surface_hud()),
                                )
                                .child(
                                    text(move || format!("{} 首", s_cache_cnt.cache_stats.get().file_count))
                                        .font_family(FONT_MONO_STACK)
                                        .tabular_nums()
                                        .text_size(px(14.0))
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(on_surface()),
                                )
                                .child(
                                    text("·")
                                        .text_size(px(13.5))
                                        .text_color(on_surface_variant()),
                                )
                                .child(
                                    text(move || {
                                        format_bytes(s_cache_sz.cache_stats.get().total_bytes)
                                    })
                                    .font_family(FONT_MONO_STACK)
                                    .tabular_nums()
                                    .text_size(px(14.0))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(primary()),
                                ),
                        )
                        .child(
                            view()
                                .flex_row()
                                .flex_wrap()
                                .items_center()
                                .gap_2()
                                .child(settings_icon_btn(
                                    "清理本地缓存（含歌词）",
                                    Icon::DeleteSweep,
                                    error_hsla(),
                                    move || s_cache_clr.clear_cache(),
                                ))
                                .child(settings_icon_btn(
                                    "复制多端同步配置",
                                    Icon::ContentCopy,
                                    primary_hsla(),
                                    move || s_export.copy_sync_config(),
                                )),
                        ),
                    )
                    .child(render_updater_card(s_upd)),
            ),
    )
}

fn render_settings_header() -> impl IntoElement {
    view()
        .flex_row()
        .flex_wrap()
        .items_end()
        .justify_between()
        .gap_2()
        .pb(px(14.0))
        .border_b_1()
        .border_color(outline())
        .child(
            view()
                .flex_col()
                .gap(px(4.0))
                .child(
                    text("SYSTEM CONFIGURATION & UPDATER")
                        .font_family(FONT_MONO_STACK)
                        .text_size(px(11.5))
                        .font_weight(FontWeight::BOLD)
                        .text_color(primary()),
                )
                .child(
                    text("系统设置与版本管理")
                        .text_size(px(22.0))
                        .font_weight(FontWeight::BOLD)
                        .text_color(on_surface()),
                ),
        )
        .child(cyber_badge(
            || format!("SETTINGS // v{}", env!("CARGO_PKG_VERSION")),
            CyberBadgeTone::Primary,
        ))
}

fn render_auth_status_badge(store: AppStore) -> impl IntoElement {
    let s_bg = store.clone();
    let s_brd = store.clone();
    let s_fg = store.clone();
    let s_txt = store;

    let logged_in = |st: &AppStore| st.session.get().is_some_and(|s| s.is_logged_in());

    view()
        .px(px(8.0))
        .py(px(2.5))
        .rounded(px(RADIUS_SM))
        .border_1()
        .bg(move || {
            if logged_in(&s_bg) {
                primary_tint_bg()
            } else {
                error_tint_bg()
            }
        })
        .border_color(move || {
            if logged_in(&s_brd) {
                primary_border_soft()
            } else {
                error_border_soft()
            }
        })
        .child(
            text(move || {
                if logged_in(&s_txt) {
                    "AUTHORIZED"
                } else {
                    "LOGGED OUT"
                }
            })
            .font_family(FONT_MONO_STACK)
            .text_size(px(11.0))
            .font_weight(FontWeight::BOLD)
            .text_color(move || {
                if logged_in(&s_fg) {
                    primary()
                } else {
                    error_color()
                }
            }),
        )
}

const fn layout_mode_tag(mode: DeviceLayout) -> &'static str {
    match mode {
        DeviceLayout::Auto => "AUTO",
        DeviceLayout::Desktop => "DESKTOP",
        DeviceLayout::Mobile => "MOBILE",
        DeviceLayout::Car => "CAR HUD",
    }
}

fn render_mobile_login_card(store: AppStore) -> impl IntoElement {
    let s_st = store.clone();
    let s_has_btns = store.clone();
    let s_open = store.clone();
    let s_copy = store.clone();
    let s_close = store.clone();
    let s_has_qr = store.clone();
    let s_qr_img = store;

    view()
        .flex_col()
        .items_center()
        .p_4()
        .gap_3()
        .rounded(px(RADIUS_DEFAULT))
        .bg(bg_surface_card())
        .border_1()
        .border_color(outline())
        .child(
            text(move || s_st.qr_phase.with(|p| p.message().to_owned()))
                .text_size(px(13.0))
                .font_weight(FontWeight::MEDIUM)
                .text_color(on_surface())
                .text_center(),
        )
        .child(when(
            move || s_has_btns.qr_phase.with(|p| p.session().is_some()),
            move || {
                let s_reopen = s_open.clone();
                let s_cp = s_copy.clone();
                let s_cl = s_close.clone();
                view()
                    .flex_row()
                    .flex_wrap()
                    .justify_center()
                    .gap_2()
                    .child(cyber_primary_btn(
                        "再次拉起 B站 App",
                        None,
                        CHAMFER_SM,
                        move || s_reopen.open_qr_in_bilibili_app(),
                    ))
                    .child(cyber_secondary_btn(
                        move || "复制登录链接".into(),
                        move || s_cp.copy_qr_login_url(),
                    ))
                    .child(qr_close_btn(move || s_cl.dismiss_qr_login()))
            },
        ))
        .child(when(
            move || s_has_qr.qr_phase.with(|p| p.session().is_some()),
            move || {
                view()
                    .flex_col()
                    .items_center()
                    .gap_2()
                    .pt(px(4.0))
                    .child(render_qr_code(s_qr_img.clone(), 180.0))
                    .child(
                        text("未安装 B站 App 时，也可用其他设备扫码登录")
                            .text_size(px(12.0))
                            .text_color(on_surface_variant())
                            .text_center(),
                    )
            },
        ))
}

fn render_desktop_login_card(store: AppStore) -> impl IntoElement {
    let s_qr_img = store.clone();
    let s_qr_reactive = store.clone();
    let s_st = store.clone();
    let s_c = store.clone();
    let s_close = store;

    view()
        .flex_row()
        .flex_wrap()
        .items_center()
        .p_4()
        .gap_4()
        .rounded(px(RADIUS_DEFAULT))
        .bg(bg_surface_card())
        .border_1()
        .border_color(outline())
        .child(when(
            move || s_qr_img.qr_phase.with(|p| p.session().is_some()),
            move || render_qr_code(s_qr_reactive.clone(), 180.0),
        ))
        .child(
            view()
                .flex_1()
                .min_w(px(200.0))
                .flex_col()
                .items_start()
                .gap_3()
                .child(
                    text(move || s_st.qr_phase.with(|p| p.message().to_owned()))
                        .text_size(px(13.0))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(on_surface()),
                )
                .child(
                    view()
                        .flex_row()
                        .flex_wrap()
                        .items_center()
                        .gap_2()
                        .child(when(
                            move || s_c.qr_phase.with(|p| p.session().is_some()),
                            move || {
                                let s_btn = s_c.clone();
                                cyber_primary_btn(
                                    "复制登录链接到剪贴板",
                                    Some(Icon::ContentCopy),
                                    CHAMFER_SM,
                                    move || s_btn.copy_qr_login_url(),
                                )
                            },
                        ))
                        .child(qr_close_btn(move || s_close.dismiss_qr_login())),
                ),
        )
}

fn qr_close_btn(on_click: impl Fn() + 'static) -> impl IntoElement {
    button()
        .accessibility_label("关闭二维码")
        .px(px(12.0))
        .py(px(7.0))
        .rounded(px(RADIUS_DEFAULT))
        .bg(bg_surface())
        .border_1()
        .border_color(outline())
        .cursor_pointer()
        .transition_all()
        .duration(move || effective_duration(MOTION_STATE_MS))
        .ease_out()
        .hover(|s| s.bg(bg_surface_card_hover()).border_color(outline_bright()))
        .active(|s| s.scale(0.96))
        .on_press(on_click)
        .child(
            text("关闭")
                .text_size(px(12.5))
                .font_weight(FontWeight::MEDIUM)
                .text_color(on_surface_variant()),
        )
}

fn settings_card<B: IntoElement>(
    header_icon: Icon,
    title: &'static str,
    trailing_badge: B,
) -> View {
    view()
        .flex_col()
        .p(px(20.0))
        .gap(px(14.0))
        .rounded(px(RADIUS_DEFAULT))
        .border_1()
        .border_color(outline())
        .bg(bg_surface_panel())
        .child(
            view()
                .flex_row()
                .flex_wrap()
                .items_center()
                .justify_between()
                .gap_2()
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap_2()
                        .child(icon(header_icon, 18.0, primary_hsla()))
                        .child(
                            text(title)
                                .text_size(px(16.0))
                                .font_weight(FontWeight::BOLD)
                                .text_color(on_surface()),
                        ),
                )
                .child(trailing_badge),
        )
}

fn settings_icon_btn(
    label: &'static str,
    ico: Icon,
    icon_color: Hsla,
    on_click: impl Fn() + 'static,
) -> impl IntoElement {
    button()
        .accessibility_label(label)
        .flex_row()
        .items_center()
        .justify_center()
        .gap(px(6.0))
        .px(px(14.0))
        .py(px(8.0))
        .flex_shrink_0()
        .rounded(px(RADIUS_DEFAULT))
        .bg(bg_surface_card())
        .border_1()
        .border_color(outline_bright())
        .cursor_pointer()
        .transition_all()
        .duration(move || effective_duration(MOTION_STATE_MS))
        .ease_out()
        .hover(|s| {
            s.bg(bg_surface_card_hover())
                .border_color(primary())
                .shadow(glow_primary())
        })
        .active(|s| s.scale(0.96))
        .on_press(on_click)
        .child(icon(ico, 15.0, icon_color))
        .child(
            text(label)
                .text_size(px(13.0))
                .font_weight(FontWeight::MEDIUM)
                .text_color(on_surface()),
        )
}

fn settings_danger_btn(
    label: &'static str,
    ico: Icon,
    on_click: impl Fn() + 'static,
) -> impl IntoElement {
    button()
        .accessibility_label(label)
        .flex_row()
        .items_center()
        .justify_center()
        .gap(px(6.0))
        .px(px(14.0))
        .py(px(8.0))
        .flex_shrink_0()
        .rounded(px(RADIUS_DEFAULT))
        .bg(bg_surface_card())
        .border_1()
        .border_color(error_border_soft())
        .cursor_pointer()
        .transition_all()
        .duration(move || effective_duration(MOTION_STATE_MS))
        .ease_out()
        .hover(|s| s.bg(error_hover_bg()).border_color(error_color()))
        .active(|s| s.scale(0.96))
        .on_press(on_click)
        .child(icon(ico, 15.0, error_hsla()))
        .child(
            text(label)
                .text_size(px(13.0))
                .font_weight(FontWeight::MEDIUM)
                .text_color(error_color()),
        )
}

fn mode_select_btn(
    store: AppStore,
    target: DeviceLayout,
    ico: Icon,
    label: &'static str,
) -> impl IntoElement {
    let s_bg = store.clone();
    let s_brd = store.clone();
    let s_ico = store.clone();
    let s_fg = store.clone();
    let s_clk = store;

    button()
        .accessibility_label(label)
        .flex_row()
        .items_center()
        .justify_center()
        .gap(px(6.0))
        .px(px(14.0))
        .py(px(9.0))
        .rounded(px(RADIUS_DEFAULT))
        .border_1()
        .border_color(move || {
            if s_brd.layout_mode.get() == target {
                primary()
            } else {
                outline()
            }
        })
        .bg(move || {
            if s_bg.layout_mode.get() == target {
                bg_surface_selected()
            } else {
                bg_surface_card()
            }
        })
        .cursor_pointer()
        .transition_all()
        .duration(move || effective_duration(MOTION_STATE_MS))
        .ease_out()
        .hover(|s| {
            s.bg(bg_surface_card_hover())
                .border_color(primary())
                .shadow(glow_primary())
        })
        .active(|s| s.scale(0.96))
        .on_press(move || s_clk.set_layout_mode(target))
        .child(icon_reactive(
            move || ico,
            15.0,
            move || {
                if s_ico.layout_mode.get() == target {
                    primary_hsla()
                } else {
                    on_surface_hud_hsla()
                }
            },
        ))
        .child(
            text(label)
                .text_size(px(13.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(move || {
                    if s_fg.layout_mode.get() == target {
                        primary()
                    } else {
                        on_surface_hud()
                    }
                }),
        )
}

fn render_qr_code(store: AppStore, size_pt: f32) -> impl IntoElement {
    view()
        .p_2()
        .rounded(px(RADIUS_DEFAULT))
        .border_1()
        .border_color(outline_bright())
        .bg(white())
        .items_center()
        .justify_center()
        .child(
            canvas(move || {
                let mut painter = Painter::new()
                    .fill_style(white())
                    .fill_rect(0.0, 0.0, size_pt, size_pt);

                if let Some(qr) = store.qr_phase.with(|p| p.matrix()) {
                    const QUIET_MODULES: f32 = 2.0;
                    let total = qr.width as f32 + QUIET_MODULES * 2.0;
                    let cell = size_pt / total;
                    painter = painter.fill_style(black());

                    for y in 0..qr.width {
                        let y0 = (y as f32 + QUIET_MODULES) * cell;
                        let y1 = ((y + 1) as f32 + QUIET_MODULES) * cell;
                        let h = y1 - y0 + 0.15;
                        let mut x = 0;
                        while x < qr.width {
                            if !qr.is_dark(x, y) {
                                x += 1;
                                continue;
                            }
                            let start = x;
                            while x < qr.width && qr.is_dark(x, y) {
                                x += 1;
                            }
                            let x0 = (start as f32 + QUIET_MODULES) * cell;
                            let x1 = (x as f32 + QUIET_MODULES) * cell;
                            painter = painter.fill_rect(x0, y0, x1 - x0, h);
                        }
                    }
                } else {
                    painter = painter
                        .fill_color(error_hsla())
                        .fill_rect(12.0, 12.0, 16.0, 16.0);
                }
                painter
            })
            .w(px(size_pt))
            .h(px(size_pt)),
        )
}
