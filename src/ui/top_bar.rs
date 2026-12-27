//! Adaptive Tactical Cyber-HUD top navigation bar across Desktop, Car Driving, and Mobile layouts.

use nsh_base::{button, toolbar};
use nsh_core::prelude::*;

use crate::icons::{Icon, brand_logo, icon, icon_reactive};
use crate::layout::ResolvedLayout;
use crate::store::AppStore;
use crate::theme_tokens::{
    FONT_MONO_STACK, MOTION_STATE_MS, RADIUS_DEFAULT, RADIUS_SM, bg_surface_card,
    bg_surface_card_hover, bg_surface_panel, bg_surface_selected, bg_surface_selected_hover,
    effective_duration, glow_track, on_surface, on_surface_variant, outline, primary,
    primary_border_soft, primary_hsla, secondary, secondary_hsla,
};

pub(super) fn render_top_bar(
    store: AppStore,
    resolved: impl Fn() -> ResolvedLayout + Clone + 'static,
) -> impl IntoElement {
    let r_sub = resolved.clone();
    let r_qual = resolved.clone();
    let r_cache = resolved.clone();
    let m = move || resolved().metrics();

    let s_status = store.clone();
    let s_qual_vis = store.clone();
    let s_qual_lbl = store.clone();
    let s_cache_vis = store.clone();
    let s_cache_lbl = store.clone();
    let s_mode = store.clone();
    let s_mode_lbl = store.clone();
    let s_acct = store.clone();
    let s_acct_ico = store.clone();
    let s_acct_dot = store.clone();
    let s_acct_lbl = store;

    view()
        .flex_row()
        .items_center()
        .justify_between()
        .min_h({
            let m = m.clone();
            move || px(m().top_bar_height)
        })
        .px({
            let m = m.clone();
            move || px(m().top_bar_px)
        })
        .py({
            let m = m.clone();
            move || px(m().top_bar_py)
        })
        .gap({
            let m = m.clone();
            move || px(m().top_bar_gap)
        })
        .border_b_1()
        .border_color(outline())
        .bg(bg_surface_panel())
        .child(
            view()
                .flex_1()
                .flex_row()
                .items_center()
                .gap({
                    let m = m.clone();
                    move || px(m().top_bar_left_gap)
                })
                .overflow_hidden()
                .child(brand_logo({
                    let m = m.clone();
                    move || m().brand_logo_size
                }))
                .child(
                    view()
                        .flex_1()
                        .flex_col()
                        .justify_center()
                        .gap(px(1.0))
                        .overflow_hidden()
                        .child(
                            text({
                                let m = m.clone();
                                move || m().brand_title
                            })
                            .text_size({
                                let m = m.clone();
                                move || px(m().brand_title_size)
                            })
                            .font_weight(FontWeight::BOLD)
                            .text_color(on_surface())
                            .truncate(),
                        )
                        .child(when(
                            move || r_sub() == ResolvedLayout::Desktop,
                            move || {
                                text(move || s_status.status_message.get())
                                    .text_size(px(11.5))
                                    .text_color(on_surface_variant())
                                    .truncate()
                            },
                        )),
                ),
        )
        .child(
            toolbar()
                .accessibility_label("顶栏操作")
                .items_center()
                .flex_shrink_0()
                .gap_2()
                .child(when(
                    move || {
                        r_qual() == ResolvedLayout::Desktop
                            && !s_qual_vis.ui.show_account_panel.get()
                            && !s_qual_vis.quality_label.get().is_empty()
                    },
                    move || {
                        let s_q = s_qual_lbl.clone();
                        view()
                            .flex_row()
                            .items_center()
                            .gap(px(6.0))
                            .px(px(8.0))
                            .py(px(4.0))
                            .rounded(px(RADIUS_SM))
                            .bg(bg_surface_card())
                            .border_1()
                            .border_color(primary_border_soft())
                            .child(
                                view()
                                    .w(px(6.0))
                                    .h(px(6.0))
                                    .rounded_full()
                                    .bg(primary())
                                    .shadow(glow_track()),
                            )
                            .child(
                                text(move || s_q.quality_label.get())
                                    .font_family(FONT_MONO_STACK)
                                    .tabular_nums()
                                    .text_size(px(11.0))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(primary()),
                            )
                    },
                ))
                .child(when(
                    move || {
                        r_cache() == ResolvedLayout::Desktop
                            && s_cache_vis.ui.show_account_panel.get()
                    },
                    move || {
                        let s_c = s_cache_lbl.clone();
                        view()
                            .flex_row()
                            .items_center()
                            .gap(px(6.0))
                            .px(px(8.0))
                            .py(px(4.0))
                            .rounded(px(RADIUS_SM))
                            .bg(bg_surface_card())
                            .border_1()
                            .border_color(outline())
                            .child(view().w(px(6.0)).h(px(6.0)).rounded_full().bg(primary()))
                            .child(
                                text(move || {
                                    format!("本地缓存 · {} 首", s_c.cache_stats.get().file_count)
                                })
                                .font_family(FONT_MONO_STACK)
                                .tabular_nums()
                                .text_size(px(11.0))
                                .font_weight(FontWeight::BOLD)
                                .text_color(on_surface()),
                            )
                    },
                ))
                .when(cfg!(debug_assertions), |bar| {
                    bar.child(
                        button()
                            .accessibility_label("切换视图模式")
                            .flex_row()
                            .items_center()
                            .gap(px(5.0))
                            .px({
                                let m = m.clone();
                                move || px(m().mode_btn_px)
                            })
                            .py({
                                let m = m.clone();
                                move || px(m().mode_btn_py)
                            })
                            .rounded({
                                let m = m.clone();
                                move || px(m().mode_btn_radius)
                            })
                            .bg(bg_surface_card())
                            .border_1()
                            .border_color(outline())
                            .cursor_pointer()
                            .transition_all()
                            .duration(move || effective_duration(MOTION_STATE_MS))
                            .ease_out()
                            .hover(|s| s.bg(bg_surface_card_hover()).border_color(secondary()))
                            .active(|s| s.scale(0.96))
                            .on_press(move || s_mode.cycle_layout_mode())
                            .child(icon(Icon::DirectionsCar, 15.0, secondary_hsla()))
                            .child(
                                text(move || {
                                    format!("视图:{}", s_mode_lbl.layout_mode.get().label())
                                })
                                .text_size({
                                    let m = m.clone();
                                    move || px(m().mode_btn_text_size)
                                })
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(on_surface()),
                            ),
                    )
                })
                .child(
                    button()
                        .accessibility_label("账号与设置")
                        .flex_row()
                        .items_center()
                        .gap(px(5.0))
                        .px({
                            let m = m.clone();
                            move || px(m().acct_btn_px)
                        })
                        .py({
                            let m = m.clone();
                            move || px(m().acct_btn_py)
                        })
                        .rounded(px(RADIUS_DEFAULT))
                        .bg(bg_surface_selected())
                        .border_1()
                        .border_color(primary_border_soft())
                        .cursor_pointer()
                        .transition_all()
                        .duration(move || effective_duration(MOTION_STATE_MS))
                        .ease_out()
                        .hover(|s| s.bg(bg_surface_selected_hover()).border_color(primary()))
                        .active(|s| s.scale(0.96))
                        .on_press(move || s_acct.ui.toggle_account_panel())
                        .child(icon_reactive(
                            move || {
                                if s_acct_ico.ui.show_account_panel.get() {
                                    Icon::ArrowBack
                                } else {
                                    Icon::Person
                                }
                            },
                            15.0,
                            primary_hsla,
                        ))
                        .child(
                            text(move || {
                                if s_acct_lbl.ui.show_account_panel.get() {
                                    "返回播放器".into()
                                } else if let Some(sess) = s_acct_lbl.session.get() {
                                    if sess.username.is_empty() {
                                        "已登录".into()
                                    } else {
                                        sess.username
                                    }
                                } else {
                                    "登录/设置".into()
                                }
                            })
                            .max_w(px(120.0))
                            .text_size(move || px(m().acct_btn_text_size))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(on_surface())
                            .truncate(),
                        )
                        .child(when(
                            move || {
                                !s_acct_dot.ui.show_account_panel.get()
                                    && s_acct_dot
                                        .updater_phase
                                        .with(|p| p.has_actionable_update())
                            },
                            || view().w(px(6.0)).h(px(6.0)).rounded_full().bg(secondary()),
                        )),
                ),
        )
}
