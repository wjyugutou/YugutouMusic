//! BYD Seal 06EV 12.8" DiLink 100 car driving shell:
//! low-glare dark surfaces, ≥60px anti-mistouch controls, zero text inputs.

use nsh_core::prelude::*;

use crate::format::format_duration;
use crate::icons::{Icon, icon, icon_reactive};
use crate::layout::ResolvedLayout;
use crate::store::AppStore;
use crate::theme_tokens::{
    MOTION_STAGE_MS, MOTION_STATE_MS, bg_surface, bg_surface_high, bg_surface_high_hover,
    bg_surface_low, effective_duration, on_primary, on_primary_hsla, on_surface, on_surface_hsla,
    on_surface_variant, outline_variant, primary, primary_hover, primary_hsla,
};

use super::components::{LyricsVariant, MediaStageSpec, media_stage, progress_slider};
use super::folders::render_horizontal_folder_pills;
use super::tracks::render_track_list;

pub(super) fn render_car_layout(store: AppStore) -> impl IntoElement {
    let s_lyr_toggle = store.clone();
    let s_lyr_lbl = store.clone();
    let s_pos = store.clone();
    let s_dur = store.clone();
    let s_prev = store.clone();
    let s_play = store.clone();
    let s_play_ico = store.clone();
    let s_play_lbl = store.clone();
    let s_next = store.clone();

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
                                    s_lyr_toggle.ui.toggle_driving_lyrics();
                                })
                                .child(icon(Icon::Lyrics, 20.0, primary_hsla()))
                                .child(
                                    text(move || {
                                        if s_lyr_lbl.ui.show_driving_lyrics.get() {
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
                .child(media_stage(
                    store.clone(),
                    store.ui.show_driving_lyrics,
                    MediaStageSpec {
                        cover_size: 210.0,
                        cover_radius: 18.0,
                        stage_gap: 16.0,
                        title_gap: 4.0,
                        title_size: 24.0,
                        subtitle_size: 16.0,
                        stage_duration_ms: MOTION_STAGE_MS,
                        hidden_translate_y: 10.0,
                        show_quality: true,
                        empty_title: "尚未开始播放",
                        empty_subtitle: "点击右侧歌单开始播放",
                        lyrics_variant: LyricsVariant::Driving,
                    },
                ))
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
                        .child(render_track_list(store, ResolvedLayout::Car)),
                ),
        )
}
