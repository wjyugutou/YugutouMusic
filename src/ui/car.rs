//! BYD Seal 06EV 12.8" DiLink 100 car driving shell:
//! low-glare dark surfaces, ≥60px anti-mistouch controls, zero text inputs.

use apm_core::format_duration;
use nsh_core::prelude::*;

use crate::icons::{Icon, icon, icon_reactive};
use crate::store::AppStore;
use crate::theme_tokens::{
    Density, EASE_DECEL, MOTION_ENTER_MS, MOTION_STAGE_MS, MOTION_STATE_MS, bg_surface,
    bg_surface_high, bg_surface_high_hover, bg_surface_low, cover_art_reactive, effective_duration,
    on_primary, on_primary_hsla, on_surface, on_surface_hsla, on_surface_variant, outline_variant,
    primary, primary_hover, primary_hsla,
};

use super::components::{LyricsVariant, lyrics_view, progress_slider};
use super::folders::render_horizontal_folder_pills;
use super::tracks::render_track_list;

pub(super) fn render_car_layout(store: AppStore) -> impl IntoElement {
    let s_lyr_toggle = store.clone();
    let s_lyr_lbl = store.clone();
    let s_lyr_vis = store.clone();
    let s_cover = store.clone();
    let s_title = store.clone();
    let s_artist = store.clone();
    let s_pos = store.clone();
    let s_dur = store.clone();
    let s_prev = store.clone();
    let s_play = store.clone();
    let s_play_ico = store.clone();
    let s_play_lbl = store.clone();
    let s_next = store.clone();
    let s_lyrics_title = store.clone();

    view()
        .flex_1()
        .flex_row()
        .p(px(20.0))
        .gap(px(20.0))
        .bg(bg_surface())
        .child(
            // Left Column (5/12 feel via flex_grow 5): Large Cover / Lyrics Stage + ≥64px Controls
            view()
                .flex_grow(5.0)
                .basis(px(0.0))
                .flex_col()
                .justify_between()
                .p(px(24.0))
                .gap(px(18.0))
                .rounded(px(18.0))
                .border_1()
                .border_color(outline_variant())
                .bg(bg_surface_low())
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .child(
                            text("正在驾驶播放")
                                .text_size(px(15.0))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(primary()),
                        )
                        .child(
                            view()
                                .flex_row()
                                .items_center()
                                .gap_2()
                                .px(px(18.0))
                                .py(px(10.0))
                                .rounded_full()
                                .bg(bg_surface_high())
                                .border_1()
                                .border_color(outline_variant())
                                .cursor_pointer()
                                .transition_all()
                                .duration(move || effective_duration(MOTION_STATE_MS))
                                .ease_out()
                                .hover(|s| {
                                    s.bg(bg_surface_high_hover())
                                        .border_color(primary().opacity(0.6))
                                })
                                .active(|s| s.scale(0.95).opacity(0.82))
                                .on_press(move || {
                                    let cur = s_lyr_toggle.show_driving_lyrics.get_untracked();
                                    s_lyr_toggle.show_driving_lyrics.set(!cur);
                                })
                                .child(icon(Icon::Lyrics, 20.0, primary_hsla()))
                                .child(
                                    text(move || {
                                        if s_lyr_lbl.show_driving_lyrics.get() {
                                            "看封面"
                                        } else {
                                            "看歌词"
                                        }
                                    })
                                    .text_size(px(15.0))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(on_surface()),
                                ),
                        ),
                )
                .child({
                    let s_cov_op = s_lyr_vis.clone();
                    let s_cov_ty = s_lyr_vis.clone();
                    let s_cov_sc = s_lyr_vis.clone();
                    let s_cov_pe = s_lyr_vis.clone();
                    let s_cov_play = store.clone();
                    let s_lyr_op = s_lyr_vis.clone();
                    let s_lyr_ty = s_lyr_vis.clone();
                    let s_lyr_sc = s_lyr_vis.clone();
                    let s_lyr_pe = s_lyr_vis;

                    view()
                        .relative()
                        .flex_1()
                        .overflow_hidden()
                        .child({
                            let s_c = s_cover;
                            let s_t = s_title;
                            let s_a = s_artist;
                            view()
                                .absolute()
                                .top(px(0.0))
                                .bottom(px(0.0))
                                .left(px(0.0))
                                .right(px(0.0))
                                .flex_col()
                                .items_center()
                                .justify_center()
                                .gap(px(16.0))
                                .origin_center()
                                .transition_all()
                                .duration(move || effective_duration(MOTION_STAGE_MS))
                                .ease_bezier(EASE_DECEL.0, EASE_DECEL.1, EASE_DECEL.2, EASE_DECEL.3)
                                .opacity(move || {
                                    if !s_cov_op.show_driving_lyrics.get() {
                                        1.0_f32
                                    } else {
                                        0.0_f32
                                    }
                                })
                                .translate_y(move || {
                                    if !s_cov_ty.show_driving_lyrics.get() {
                                        px(0.0)
                                    } else {
                                        px(10.0)
                                    }
                                })
                                .scale(move || {
                                    if !s_cov_sc.show_driving_lyrics.get() {
                                        1.0_f32
                                    } else {
                                        0.98_f32
                                    }
                                })
                                .pointer_events(move || {
                                    if !s_cov_pe.show_driving_lyrics.get() {
                                        PointerEvents::Auto
                                    } else {
                                        PointerEvents::None
                                    }
                                })
                                .child(
                                    view()
                                        .origin_center()
                                        .transition_transform()
                                        .duration(move || effective_duration(MOTION_ENTER_MS))
                                        .ease_bezier(
                                            EASE_DECEL.0,
                                            EASE_DECEL.1,
                                            EASE_DECEL.2,
                                            EASE_DECEL.3,
                                        )
                                        .scale(move || {
                                            if s_cov_play.is_playing.get() {
                                                1.0_f32
                                            } else {
                                                0.94_f32
                                            }
                                        })
                                        .child(cover_art_reactive(
                                            move || {
                                                s_c.current_track()
                                                    .map(|t| t.cover.clone())
                                                    .unwrap_or_default()
                                            },
                                            210.0,
                                            18.0,
                                            None,
                                        )),
                                )
                                .child(
                                    view()
                                        .flex_col()
                                        .items_center()
                                        .gap(px(4.0))
                                        .max_w_full()
                                        .child(
                                            text(move || {
                                                let clean = s_t.clean_titles.get();
                                                s_t.current_track()
                                                    .map(|t| t.display_title(clean).to_owned())
                                                    .unwrap_or_else(|| "尚未开始播放".into())
                                            })
                                            .text_size(px(24.0))
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(on_surface())
                                            .truncate(),
                                        )
                                        .child(
                                            text(move || {
                                                let q = s_a.quality_label.get();
                                                match s_a.current_track() {
                                                    Some(t) if !q.is_empty() => {
                                                        format!("{}  ·  {}", t.artist, q)
                                                    }
                                                    Some(t) => t.artist.clone(),
                                                    None => "点击右侧歌单开始播放".into(),
                                                }
                                            })
                                            .text_size(px(16.0))
                                            .text_color(on_surface_variant())
                                            .truncate(),
                                        ),
                                )
                        })
                        .child(
                            view()
                                .absolute()
                                .top(px(0.0))
                                .bottom(px(0.0))
                                .left(px(0.0))
                                .right(px(0.0))
                                .flex_col()
                                .origin_center()
                                .transition_all()
                                .duration(move || effective_duration(MOTION_STAGE_MS))
                                .ease_bezier(EASE_DECEL.0, EASE_DECEL.1, EASE_DECEL.2, EASE_DECEL.3)
                                .opacity(move || {
                                    if s_lyr_op.show_driving_lyrics.get() {
                                        1.0_f32
                                    } else {
                                        0.0_f32
                                    }
                                })
                                .translate_y(move || {
                                    if s_lyr_ty.show_driving_lyrics.get() {
                                        px(0.0)
                                    } else {
                                        px(10.0)
                                    }
                                })
                                .scale(move || {
                                    if s_lyr_sc.show_driving_lyrics.get() {
                                        1.0_f32
                                    } else {
                                        0.98_f32
                                    }
                                })
                                .pointer_events(move || {
                                    if s_lyr_pe.show_driving_lyrics.get() {
                                        PointerEvents::Auto
                                    } else {
                                        PointerEvents::None
                                    }
                                })
                                .child(lyrics_view(s_lyrics_title, LyricsVariant::Driving)),
                        )
                })
                .child(
                    // Thick draggable car scrubber
                    view()
                        .flex_col()
                        .gap(px(6.0))
                        .child(progress_slider(store.clone(), true))
                        .child(
                            view()
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .child(
                                    text(move || format_duration(s_pos.effective_position_secs()))
                                        .text_size(px(16.0))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .tabular_nums()
                                        .text_color(primary()),
                                )
                                .child(
                                    text(move || format_duration(s_dur.duration_secs.get()))
                                        .text_size(px(16.0))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .tabular_nums()
                                        .text_color(on_surface_variant()),
                                ),
                        ),
                )
                .child(
                    // Oversized ≥72px anti-mistouch transport buttons
                    view()
                        .flex_row()
                        .items_center()
                        .gap(px(12.0))
                        .child(
                            view()
                                .w(px(80.0))
                                .h(px(74.0))
                                .rounded(px(16.0))
                                .bg(bg_surface_high())
                                .border_1()
                                .border_color(outline_variant())
                                .items_center()
                                .justify_center()
                                .cursor_pointer()
                                .transition_all()
                                .duration(move || effective_duration(MOTION_STATE_MS))
                                .ease_out()
                                .hover(|s| {
                                    s.bg(bg_surface_high_hover())
                                        .border_color(primary().opacity(0.6))
                                })
                                .active(|s| s.scale(0.95).opacity(0.82))
                                .on_press(move || s_prev.prev_track())
                                .child(icon(Icon::SkipPrevious, 34.0, on_surface_hsla())),
                        )
                        .child(
                            view()
                                .flex_1()
                                .h(px(74.0))
                                .flex_row()
                                .gap(px(10.0))
                                .rounded(px(16.0))
                                .bg(primary())
                                .items_center()
                                .justify_center()
                                .cursor_pointer()
                                .transition_all()
                                .duration(move || effective_duration(MOTION_STATE_MS))
                                .ease_out()
                                .hover(|s| s.bg(primary_hover()))
                                .active(|s| s.scale(0.95).opacity(0.82))
                                .on_press(move || s_play.toggle_play_pause())
                                .child(icon_reactive(
                                    move || {
                                        if s_play_ico.is_playing.get() {
                                            Icon::Pause
                                        } else {
                                            Icon::PlayArrow
                                        }
                                    },
                                    36.0,
                                    on_primary_hsla,
                                ))
                                .child(
                                    text(move || {
                                        if s_play_lbl.is_buffering.get() {
                                            "缓冲中"
                                        } else if s_play_lbl.is_playing.get() {
                                            "暂停"
                                        } else {
                                            "播放"
                                        }
                                    })
                                    .text_size(px(21.0))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(on_primary()),
                                ),
                        )
                        .child(
                            view()
                                .w(px(80.0))
                                .h(px(74.0))
                                .rounded(px(16.0))
                                .bg(bg_surface_high())
                                .border_1()
                                .border_color(outline_variant())
                                .items_center()
                                .justify_center()
                                .cursor_pointer()
                                .transition_all()
                                .duration(move || effective_duration(MOTION_STATE_MS))
                                .ease_out()
                                .hover(|s| {
                                    s.bg(bg_surface_high_hover())
                                        .border_color(primary().opacity(0.6))
                                })
                                .active(|s| s.scale(0.95).opacity(0.82))
                                .on_press(move || s_next.next_track(false))
                                .child(icon(Icon::SkipNext, 34.0, on_surface_hsla())),
                        ),
                ),
        )
        .child(
            // Right Column (7/12 feel via flex_grow 7): Quick Folder Pills + Enlarged Track Rows
            view()
                .flex_grow(7.0)
                .basis(px(0.0))
                .flex_col()
                .gap(px(16.0))
                .overflow_hidden()
                .child(render_horizontal_folder_pills(store.clone(), true))
                .child(
                    scroll()
                        .flex_1()
                        .child(render_track_list(store, Density::Driving)),
                ),
        )
}
