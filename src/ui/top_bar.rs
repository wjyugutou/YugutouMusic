//! Adaptive top navigation bar across Desktop, Car Driving, and Mobile layouts.

use nsh_core::prelude::*;

use crate::icons::{Icon, brand_logo, icon};
use crate::layout::ResolvedLayout;
use crate::store::AppStore;
use crate::theme_tokens::{
    bg_surface_high, bg_surface_high_hover, bg_surface_low, on_surface, on_surface_variant,
    outline_variant, primary, primary_hsla, secondary_container, secondary_container_hover,
};

pub(super) fn render_top_bar(
    store: AppStore,
    resolved: impl Fn() -> ResolvedLayout + Clone + 'static,
) -> impl IntoElement {
    let r_sub = resolved.clone();
    let m = move || resolved().metrics();
    let s_status = store.clone();
    let s_mode = store.clone();
    let s_mode_lbl = store.clone();
    let s_acct = store.clone();
    let s_acct_lbl = store;

    view()
        .flex_row()
        .items_center()
        .justify_between()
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
        .border_color(outline_variant())
        .bg(bg_surface_low())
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
                        .gap(px(2.0))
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
                                    .text_size(px(12.0))
                                    .text_color(on_surface_variant())
                                    .truncate()
                            },
                        )),
                ),
        )
        .child(
            view()
                .flex_row()
                .items_center()
                .flex_shrink_0()
                .gap_2()
                .when(cfg!(debug_assertions), |bar| {
                    bar.child(
                        view()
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
                            .bg(bg_surface_high())
                            .border_1()
                            .border_color(outline_variant())
                            .cursor_pointer()
                            .transition()
                            .hover(|s| {
                                s.bg(bg_surface_high_hover())
                                    .border_color(primary().opacity(0.6))
                            })
                            .active(|s| s.opacity(0.75))
                            .on_press(move || s_mode.cycle_layout_mode())
                            .child(icon(Icon::DirectionsCar, 15.0, primary_hsla()))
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
                    view()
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
                        .rounded_full()
                        .bg(secondary_container())
                        .border_1()
                        .border_color(outline_variant())
                        .cursor_pointer()
                        .transition()
                        .hover(|s| {
                            s.bg(secondary_container_hover())
                                .border_color(primary().opacity(0.75))
                        })
                        .active(|s| s.opacity(0.75))
                        .on_press(move || {
                            s_acct.ui.toggle_account_panel();
                        })
                        .child(icon(Icon::Person, 15.0, primary_hsla()))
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
                        ),
                ),
        )
}
