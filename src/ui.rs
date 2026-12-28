//! 鱼骨头播放器 — Adaptive cross-platform UI matching Stitch design `9245064771937931982`.
//!
//! Two responsive shells across three layout tiers:
//! 1. Widescreen Dual-Column Shell:
//!    - Windows Desktop (`ResolvedLayout::Desktop`, 48px rows, collapsible lyrics drawer, bottom player bar)
//!    - BYD Seal 06EV 12.8" DiLink 100 (`ResolvedLayout::Car`, low-glare, ≥60px controls, zero text inputs)
//! 2. Narrow Single-Column Shell:
//!    - Android Mobile (`ResolvedLayout::Mobile`, 56px rows, horizontal folder pills, mini-player + full-screen sheet)

mod account;
mod car;
mod components;
mod desktop;
mod folders;
mod lyrics_panel;
mod mobile;
mod top_bar;
mod tracks;
mod updater_card;

use yugutou_music_core::PlayMode;
use nsh_core::prelude::*;

use crate::icons::Icon;
use crate::layout::ResolvedLayout;
use crate::store::AppStore;
use crate::theme_tokens::{
    EASE_DECEL, MOTION_SHEET_MS, bg_surface, effective_duration, on_surface,
};

use self::account::render_account_panel;
use self::car::render_car_layout;
use self::desktop::render_desktop_layout;
use self::mobile::{render_mobile_fullscreen_sheet, render_mobile_layout};
use self::top_bar::render_top_bar;

pub(super) fn play_mode_icon(mode: PlayMode) -> Icon {
    match mode {
        PlayMode::LoopAll => Icon::Repeat,
        PlayMode::LoopOne => Icon::RepeatOne,
        PlayMode::Shuffle => Icon::Shuffle,
        PlayMode::Sequential => Icon::QueueMusic,
    }
}

/// Renders the complete adaptive 3-device application UI.
pub fn render_root(store: AppStore) -> impl IntoElement {
    let resolved_layout = {
        let s = store.clone();
        move || {
            let win = window();
            s.layout_mode
                .get()
                .resolve(win.width.into(), win.height.into(), is_desktop())
        }
    };

    let s_acct = store.clone();
    let s_body = store.clone();
    let s_sheet_vis = store.clone();
    let s_sheet_body = store.clone();
    let r_acct = resolved_layout.clone();
    let r_body = resolved_layout.clone();
    let r_sheet = resolved_layout.clone();

    let sheet_active = {
        let s = store.clone();
        let r = resolved_layout.clone();
        move || {
            !s.ui.show_account_panel.get()
                && s.ui.show_mobile_sheet.get()
                && r() == ResolvedLayout::Mobile
        }
    };

    let sa_sc = sheet_active.clone();
    let sa_op = sheet_active.clone();
    let sa_pe = sheet_active;

    view()
        .relative()
        .flex_1()
        .flex_col()
        .overflow_hidden()
        .bg(bg_surface())
        .text_color(on_surface())
        .child(
            view()
                .flex_1()
                .flex_col()
                .p_safe_area()
                .origin_top()
                .transition_all()
                .duration(move || effective_duration(MOTION_SHEET_MS))
                .ease_bezier(EASE_DECEL.0, EASE_DECEL.1, EASE_DECEL.2, EASE_DECEL.3)
                .scale(move || if sa_sc() { 0.95_f32 } else { 1.0_f32 })
                .opacity(move || if sa_op() { 0.4_f32 } else { 1.0_f32 })
                .pointer_events(move || {
                    if sa_pe() {
                        PointerEvents::None
                    } else {
                        PointerEvents::Auto
                    }
                })
                .child(render_top_bar(store.clone(), resolved_layout))
                .child(
                    when(move || s_acct.ui.show_account_panel.get(), {
                        let s = store.clone();
                        let r = r_acct.clone();
                        move || render_account_panel(s.clone(), r.clone())
                    })
                    .otherwise(move || {
                        let s_car = s_body.clone();
                        let s_desk = s_body.clone();
                        let s_mob = s_body.clone();
                        let r_car = r_body.clone();
                        let r_desk = r_body.clone();
                        when(
                            move || r_car() == ResolvedLayout::Car,
                            move || render_car_layout(s_car.clone()),
                        )
                        .otherwise(move || {
                            let s_d = s_desk.clone();
                            let s_m = s_mob.clone();
                            let r_d = r_desk.clone();
                            when(
                                move || r_d() == ResolvedLayout::Desktop,
                                move || render_desktop_layout(s_d.clone()),
                            )
                            .otherwise(move || render_mobile_layout(s_m.clone()))
                        })
                    }),
                ),
        )
        .child(when(
            move || !s_sheet_vis.ui.show_account_panel.get() && r_sheet() == ResolvedLayout::Mobile,
            move || render_mobile_fullscreen_sheet(s_sheet_body.clone()),
        ))
}
