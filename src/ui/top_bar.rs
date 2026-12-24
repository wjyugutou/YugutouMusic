//! Adaptive top navigation bar across Desktop, Car Driving, and Mobile layouts.

use apm_core::DeviceLayout;
use nsh_core::prelude::*;

use crate::icons::{Icon, icon, icon_reactive};
use crate::store::AppStore;
use crate::theme_tokens::{
    bg_surface_high, bg_surface_high_hover, bg_surface_low, on_surface, on_surface_variant,
    outline_variant, primary, primary_hsla, secondary_container, secondary_container_hover,
};

pub(super) fn render_top_bar(
    store: AppStore,
    resolved: impl Fn() -> DeviceLayout + Clone + 'static,
) -> impl IntoElement {
    let r_brand = resolved.clone();
    let r_brand_sz = resolved.clone();
    let r_sub = resolved.clone();
    let r_pad_x = resolved.clone();
    let r_pad_y = resolved.clone();
    let r_bar_gap = resolved.clone();
    let r_left_gap = resolved.clone();
    let r_mode_px = resolved.clone();
    let r_mode_py = resolved.clone();
    let r_mode_rad = resolved.clone();
    let r_mode_sz = resolved.clone();
    let r_acct_px = resolved.clone();
    let r_acct_py = resolved.clone();
    let r_acct_sz = resolved.clone();
    let r_icon_w = resolved.clone();
    let r_icon_h = resolved.clone();
    let is_car_icon = resolved;

    let s_status = store.clone();
    let s_mode = store.clone();
    let s_mode_lbl = store.clone();
    let s_acct = store.clone();
    let s_acct_lbl = store.clone();

    view()
        .flex_row()
        .items_center()
        .justify_between()
        .px(move || {
            px(match r_pad_x() {
                DeviceLayout::Car => 24.0,
                DeviceLayout::Desktop => 20.0,
                _ => 12.0,
            })
        })
        .py(move || {
            px(match r_pad_y() {
                DeviceLayout::Car => 14.0,
                DeviceLayout::Desktop => 11.0,
                _ => 10.0,
            })
        })
        .gap(move || {
            px(match r_bar_gap() {
                DeviceLayout::Mobile => 8.0,
                _ => 12.0,
            })
        })
        .border_b_1()
        .border_color(outline_variant())
        .bg(bg_surface_low())
        .child(
            view()
                .flex_1()
                .flex_row()
                .items_center()
                .gap(move || {
                    px(match r_left_gap() {
                        DeviceLayout::Mobile => 8.0,
                        _ => 12.0,
                    })
                })
                .overflow_hidden()
                .child(
                    view()
                        .w(move || {
                            px(match r_icon_w() {
                                DeviceLayout::Car => 46.0,
                                DeviceLayout::Desktop => 36.0,
                                _ => 34.0,
                            })
                        })
                        .h(move || {
                            px(match r_icon_h() {
                                DeviceLayout::Car => 46.0,
                                DeviceLayout::Desktop => 36.0,
                                _ => 34.0,
                            })
                        })
                        .flex_shrink_0()
                        .rounded(px(10.0))
                        .bg(secondary_container())
                        .items_center()
                        .justify_center()
                        .child(icon_reactive(
                            move || {
                                if is_car_icon() == DeviceLayout::Car {
                                    Icon::DirectionsCar
                                } else {
                                    Icon::GraphicEq
                                }
                            },
                            20.0,
                            primary_hsla,
                        )),
                )
                .child(
                    view()
                        .flex_1()
                        .flex_col()
                        .justify_center()
                        .gap(px(2.0))
                        .overflow_hidden()
                        .child(
                            text(move || match r_brand() {
                                DeviceLayout::Car => "海豹06EV 车机",
                                _ => "鱼骨头播放器",
                            })
                            .text_size(move || {
                                px(match r_brand_sz() {
                                    DeviceLayout::Car => 20.0,
                                    DeviceLayout::Desktop => 16.0,
                                    _ => 15.5,
                                })
                            })
                            .font_weight(FontWeight::BOLD)
                            .text_color(on_surface())
                            .truncate(),
                        )
                        .child(when(
                            move || r_sub() == DeviceLayout::Desktop,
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
                            .px(move || {
                                px(match r_mode_px() {
                                    DeviceLayout::Car => 18.0,
                                    DeviceLayout::Desktop => 12.0,
                                    _ => 10.0,
                                })
                            })
                            .py(move || {
                                px(match r_mode_py() {
                                    DeviceLayout::Car => 14.0,
                                    DeviceLayout::Desktop => 8.0,
                                    _ => 7.0,
                                })
                            })
                            .rounded(move || {
                                px(if r_mode_rad() == DeviceLayout::Car {
                                    12.0
                                } else {
                                    10.0
                                })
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
                                .text_size(move || {
                                    px(match r_mode_sz() {
                                        DeviceLayout::Car => 15.0,
                                        DeviceLayout::Desktop => 13.0,
                                        _ => 12.0,
                                    })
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
                        .px(move || {
                            px(match r_acct_px() {
                                DeviceLayout::Car => 18.0,
                                DeviceLayout::Desktop => 12.0,
                                _ => 11.0,
                            })
                        })
                        .py(move || {
                            px(match r_acct_py() {
                                DeviceLayout::Car => 14.0,
                                DeviceLayout::Desktop => 8.0,
                                _ => 7.0,
                            })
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
                            let cur = s_acct.show_account_panel.get_untracked();
                            s_acct.show_account_panel.set(!cur);
                        })
                        .child(icon(Icon::Person, 15.0, primary_hsla()))
                        .child(
                            text(move || {
                                if s_acct_lbl.show_account_panel.get() {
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
                            .text_size(move || {
                                px(match r_acct_sz() {
                                    DeviceLayout::Car => 15.0,
                                    DeviceLayout::Desktop => 13.0,
                                    _ => 12.5,
                                })
                            })
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(on_surface())
                            .truncate(),
                        ),
                ),
        )
}
