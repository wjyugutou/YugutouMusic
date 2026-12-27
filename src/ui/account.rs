//! Account login (QR / Bilibili App deep-link), device layout switcher, offline cache, and updater panel.

use nsh_base::button;
use nsh_core::prelude::*;

use crate::icons::{Icon, icon};
use crate::layout::{DeviceLayout, ResolvedLayout};
use crate::store::AppStore;
use crate::theme_tokens::{
    CHAMFER_SM, FONT_MONO_STACK, MOTION_STATE_MS, RADIUS_DEFAULT, bg_surface, bg_surface_card,
    bg_surface_card_hover, bg_surface_panel, effective_duration, error_hsla, glow_press_ring,
    glow_primary, on_primary, on_surface, on_surface_variant, outline, outline_bright, primary,
    primary_hover, primary_hsla,
};

use super::components::{cyber_primary_btn, cyber_secondary_btn};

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

    let s_sess = store.clone();
    let s_app_start = store.clone();
    let s_qr_start = store.clone();
    let s_qr_show = store.clone();
    let s_qr_body = store.clone();
    let s_logout = store.clone();
    let s_sync_f = store.clone();
    let s_cache_lbl = store.clone();
    let s_cache_clr = store.clone();
    let s_export = store.clone();
    let s_upd_chk = store.clone();
    let s_upd_lbl = store.clone();
    let s_upd_web = store.clone();
    let s_m_auto = store.clone();
    let s_m_desk = store.clone();
    let s_m_mob = store.clone();
    let s_m_car = store;

    scroll().flex_1().bg(bg_surface()).child(
        view()
            .flex_col()
            .p(move || px(r_pad().metrics().settings_padding))
            .gap(px(16.0))
            .child(
                settings_card("B站账号登录")
                    .child(
                        text(move || match s_sess.session.get() {
                            Some(s) if s.is_logged_in() => {
                                format!("当前登录：{} (UID: {})", s.username, s.mid)
                            }
                            _ => "未登录（公开收藏夹无需登录，直接输入 ID 即可播放）".into(),
                        })
                        .font_family(FONT_MONO_STACK)
                        .tabular_nums()
                        .text_size(px(13.5))
                        .text_color(on_surface_variant()),
                    )
                    .child(
                        view()
                            .flex_row()
                            .flex_wrap()
                            .gap_2()
                            .child(
                                when(move || r_login_btn() == ResolvedLayout::Mobile, {
                                    let s_app = s_app_start.clone();
                                    move || {
                                        let s = s_app.clone();
                                        cyber_primary_btn(
                                            "拉起 B站 App 登录",
                                            None,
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
                                            None,
                                            CHAMFER_SM,
                                            move || s.start_qr_login(),
                                        )
                                    }
                                }),
                            )
                            .child(cyber_secondary_btn(
                                move || "同步我的收藏夹".into(),
                                move || s_sync_f.refresh_account_and_folders(),
                            ))
                            .child(cyber_secondary_btn(
                                move || "退出登录".into(),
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
                settings_card("三端显示模式（Windows / Android / 海豹06EV 车机）").child(
                    view()
                        .flex_row()
                        .flex_wrap()
                        .gap_2()
                        .child(mode_select_btn(s_m_auto, DeviceLayout::Auto, "自动适配"))
                        .child(mode_select_btn(
                            s_m_desk,
                            DeviceLayout::Desktop,
                            "Windows 桌面模式",
                        ))
                        .child(mode_select_btn(
                            s_m_mob,
                            DeviceLayout::Mobile,
                            "Android 手机模式",
                        ))
                        .child(mode_select_btn(
                            s_m_car,
                            DeviceLayout::Car,
                            "海豹06EV 车机模式",
                        )),
                ),
            )
            .child(
                settings_card("离线缓存与多端同步")
                    .child(
                        view()
                            .flex_row()
                            .items_center()
                            .gap_2()
                            .child(icon(Icon::CloudDone, 18.0, primary_hsla()))
                            .child(
                                text(move || {
                                    format!("本地音频缓存：{}", s_cache_lbl.cache_summary())
                                })
                                .font_family(FONT_MONO_STACK)
                                .tabular_nums()
                                .text_size(px(13.5))
                                .text_color(on_surface()),
                            ),
                    )
                    .child(
                        view()
                            .flex_row()
                            .flex_wrap()
                            .gap_2()
                            .child(cyber_secondary_btn(
                                move || "清理本地缓存（含歌词）".into(),
                                move || s_cache_clr.clear_cache(),
                            ))
                            .child(cyber_secondary_btn(
                                move || "复制多端同步配置".into(),
                                move || s_export.copy_sync_config(),
                            )),
                    ),
            )
            .child(
                settings_card("应用更新（nsh/updater）")
                    .child(
                        text(format!(
                            "当前版本：v{} · 更新源：GitHub (wjyugutou/YugutouMusic)",
                            env!("CARGO_PKG_VERSION")
                        ))
                        .font_family(FONT_MONO_STACK)
                        .tabular_nums()
                        .text_size(px(13.5))
                        .text_color(on_surface_variant()),
                    )
                    .child(
                        view()
                            .flex_row()
                            .flex_wrap()
                            .gap_2()
                            .child(
                                view()
                                    .flex_shrink_0()
                                    .shadow(glow_primary())
                                    .transition_all()
                                    .duration(move || effective_duration(MOTION_STATE_MS))
                                    .ease_out()
                                    .hover(|s| s.shadow(glow_press_ring()))
                                    .child(
                                        button()
                                            .accessibility_label("检查更新")
                                            .px(px(16.0))
                                            .py(px(8.0))
                                            .clip_path(CHAMFER_SM)
                                            .bg(primary())
                                            .cursor_pointer()
                                            .transition_all()
                                            .duration(move || effective_duration(MOTION_STATE_MS))
                                            .ease_out()
                                            .hover(|s| s.bg(primary_hover()))
                                            .active(|s| s.scale(0.96))
                                            .on_press(move || s_upd_chk.check_for_updates())
                                            .child(
                                                text(move || {
                                                    if s_upd_lbl.checking_update.get() {
                                                        "检查中..."
                                                    } else {
                                                        "检查更新"
                                                    }
                                                })
                                                .text_size(px(13.0))
                                                .font_weight(FontWeight::BOLD)
                                                .text_color(on_primary()),
                                            ),
                                    ),
                            )
                            .child(cyber_secondary_btn(
                                move || "打开发布页".into(),
                                move || s_upd_web.open_releases_page(),
                            )),
                    ),
            ),
    )
}

fn render_mobile_login_card(store: AppStore) -> impl IntoElement {
    let s_st = store.clone();
    let s_has_btns = store.clone();
    let s_open = store.clone();
    let s_copy = store.clone();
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
    let s_c = store;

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
            move || render_qr_code(s_qr_reactive.clone(), 200.0),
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
                .child(when(
                    move || s_c.qr_phase.with(|p| p.session().is_some()),
                    move || {
                        let s_btn = s_c.clone();
                        cyber_primary_btn(
                            "复制登录链接到剪贴板",
                            None,
                            CHAMFER_SM,
                            move || s_btn.copy_qr_login_url(),
                        )
                    },
                )),
        )
}

fn settings_card(title: &'static str) -> View {
    view()
        .flex_col()
        .p(px(18.0))
        .gap_3()
        .rounded(px(RADIUS_DEFAULT))
        .border_1()
        .border_color(outline())
        .bg(bg_surface_panel())
        .child(
            text(title)
                .text_size(px(15.5))
                .font_weight(FontWeight::BOLD)
                .text_color(on_surface()),
        )
}

fn mode_select_btn(store: AppStore, target: DeviceLayout, label: &'static str) -> impl IntoElement {
    let s_bg = store.clone();
    let s_brd = store.clone();
    let s_hov_bg = store.clone();
    let s_hov_brd = store.clone();
    let s_fg = store.clone();
    let s_clk = store;

    button()
        .accessibility_label(label)
        .px(px(14.0))
        .py(px(8.0))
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
                primary()
            } else {
                bg_surface_card()
            }
        })
        .cursor_pointer()
        .transition_all()
        .duration(move || effective_duration(MOTION_STATE_MS))
        .ease_out()
        .hover(|s| {
            s.bg(move || {
                if s_hov_bg.layout_mode.get() == target {
                    primary_hover()
                } else {
                    bg_surface_card_hover()
                }
            })
            .border_color(move || {
                if s_hov_brd.layout_mode.get() == target {
                    primary_hover()
                } else {
                    primary()
                }
            })
        })
        .active(|s| s.scale(0.96))
        .on_press(move || s_clk.set_layout_mode(target))
        .child(
            text(label)
                .text_size(px(13.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(move || {
                    if s_fg.layout_mode.get() == target {
                        on_primary()
                    } else {
                        on_surface()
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
