//! Windows Desktop shell: widescreen dual-column layout with 48px rows,
//! collapsible lyrics drawer, and docked bottom player bar.

use apm_core::format_duration;
use nsh_core::prelude::*;

use crate::icons::{Icon, icon, icon_reactive};
use crate::store::AppStore;
use crate::theme_tokens::{
    Density, bg_surface, bg_surface_container, bg_surface_high, bg_surface_high_hover,
    bg_surface_hover, bg_surface_low, cover_art_reactive, on_primary_hsla, on_surface,
    on_surface_hsla, on_surface_variant, on_surface_variant_hsla, outline_hover, outline_variant,
    primary, primary_hsla, secondary_container, secondary_container_hover, tertiary_hsla,
};

use super::components::{icon_btn, progress_slider, volume_slider};
use super::folders::{render_folder_import_box, render_folder_list};
use super::play_mode_icon;
use super::tracks::{render_track_list, render_tracks_toolbar};

pub(super) fn render_desktop_layout(store: AppStore) -> impl IntoElement {
    let s_drawer = store.clone();
    let s_drawer_body = store.clone();
    let s_cache_size = store.clone();
    let s_cache_count = store.clone();
    let s_folder_count = store.clone();

    view()
        .flex_1()
        .flex_col()
        .child(
            view()
                .flex_1()
                .flex_row()
                .overflow_hidden()
                .child(
                    // Left narrow sidebar (260px)
                    view()
                        .w(px(260.0))
                        .flex_shrink_0()
                        .flex_col()
                        .border_r_1()
                        .border_color(outline_variant())
                        .bg(bg_surface_low())
                        .p_4()
                        .gap_4()
                        .child(render_folder_import_box(store.clone()))
                        .child(
                            view()
                                .flex_1()
                                .flex_col()
                                .gap_2()
                                .overflow_hidden()
                                .child(
                                    view()
                                        .flex_row()
                                        .items_center()
                                        .justify_between()
                                        .child(
                                            text("收藏夹列表")
                                                .text_size(px(13.0))
                                                .font_weight(FontWeight::MEDIUM)
                                                .text_color(on_surface_variant()),
                                        )
                                        .child(
                                            text(move || {
                                                format!("{} 个", s_folder_count.folders.get().len())
                                            })
                                            .text_size(px(12.0))
                                            .tabular_nums()
                                            .text_color(on_surface_variant()),
                                        ),
                                )
                                .child(
                                    scroll()
                                        .flex_1()
                                        .child(render_folder_list(store.clone())),
                                ),
                        )
                        .child(
                            // Pinned offline cache card
                            view()
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .px_3()
                                .py(px(10.0))
                                .rounded(px(10.0))
                                .bg(bg_surface_container())
                                .border_1()
                                .border_color(outline_variant())
                                .child(
                                    view()
                                        .flex_row()
                                        .items_center()
                                        .gap_2()
                                        .child(icon(Icon::CloudDone, 16.0, tertiary_hsla()))
                                        .child(
                                            text(move || {
                                                format!(
                                                    "离线缓存 {}",
                                                    apm_core::format_bytes(
                                                        s_cache_size.cache_stats.get().total_bytes
                                                    )
                                                )
                                            })
                                            .text_size(px(12.0))
                                            .tabular_nums()
                                            .text_color(on_surface_variant()),
                                        ),
                                )
                                .child(
                                    text(move || {
                                        format!("{} 首", s_cache_count.cache_stats.get().file_count)
                                    })
                                    .text_size(px(12.0))
                                    .font_weight(FontWeight::MEDIUM)
                                    .tabular_nums()
                                    .text_color(on_surface()),
                                ),
                        ),
                )
                .child(
                    // Main track list column
                    view()
                        .flex_1()
                        .flex_col()
                        .bg(bg_surface())
                        .px(px(24.0))
                        .py(px(20.0))
                        .gap_4()
                        .overflow_hidden()
                        .child(render_tracks_toolbar(store.clone(), Density::Desktop))
                        .child(render_desktop_table_header())
                        .child(
                            scroll()
                                .flex_1()
                                .child(render_track_list(store.clone(), Density::Desktop)),
                        ),
                )
                .child(when(
                    move || s_drawer.show_lyrics_drawer.get(),
                    move || render_desktop_lyrics_drawer(s_drawer_body.clone()),
                )),
        )
        .child(render_desktop_player_bar(store))
}

fn render_desktop_table_header() -> impl IntoElement {
    view()
        .flex_row()
        .items_center()
        .px_3()
        .pb(px(6.0))
        .border_b_1()
        .border_color(outline_variant())
        .child(
            text("曲目 / UP主")
                .flex_1()
                .text_size(px(12.0))
                .font_weight(FontWeight::MEDIUM)
                .text_color(on_surface_variant()),
        )
        .child(
            text("BV 号")
                .w(px(130.0))
                .text_size(px(12.0))
                .font_weight(FontWeight::MEDIUM)
                .text_color(on_surface_variant()),
        )
        .child(
            text("时长")
                .w(px(64.0))
                .text_size(px(12.0))
                .font_weight(FontWeight::MEDIUM)
                .text_color(on_surface_variant()),
        )
        .child(
            text("操作")
                .w(px(76.0))
                .text_size(px(12.0))
                .font_weight(FontWeight::MEDIUM)
                .text_color(on_surface_variant()),
        )
}

fn render_desktop_lyrics_drawer(store: AppStore) -> impl IntoElement {
    let s_close = store.clone();
    let s_cover = store.clone();
    let s_title = store.clone();
    let s_artist = store.clone();
    let s_bvid = store.clone();
    let s_qual = store.clone();

    view()
        .w(px(290.0))
        .flex_shrink_0()
        .flex_col()
        .bg(bg_surface_low())
        .border_l_1()
        .border_color(outline_variant())
        .p(px(20.0))
        .gap_4()
        .child(
            view()
                .flex_row()
                .items_center()
                .justify_between()
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap_2()
                        .child(icon(Icon::Lyrics, 18.0, primary_hsla()))
                        .child(
                            text("实时歌词")
                                .text_size(px(16.0))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(on_surface()),
                        ),
                )
                .child(
                    view()
                        .w(px(32.0))
                        .h(px(32.0))
                        .rounded_full()
                        .border_1()
                        .border_color(AdaptiveColor::TRANSPARENT)
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .transition()
                        .hover(|s| {
                            s.bg(bg_surface_high_hover())
                                .border_color(outline_hover())
                        })
                        .active(|s| s.opacity(0.6))
                        .on_press(move || s_close.show_lyrics_drawer.set(false))
                        .child(icon(Icon::Close, 18.0, on_surface_variant_hsla())),
                ),
        )
        .child(
            // Mini current track card
            view()
                .flex_row()
                .items_center()
                .gap_3()
                .p_3()
                .rounded(px(10.0))
                .bg(bg_surface_container())
                .border_1()
                .border_color(outline_variant())
                .child(cover_art_reactive(
                    move || {
                        s_cover
                            .current_track()
                            .map(|t| t.cover)
                            .unwrap_or_default()
                    },
                    48.0,
                    8.0,
                    None,
                ))
                .child(
                    view()
                        .flex_1()
                        .flex_col()
                        .gap(px(2.0))
                        .overflow_hidden()
                        .child(
                            text(move || {
                                let clean = s_title.clean_titles.get();
                                s_title
                                    .current_track()
                                    .map(|t| t.display_title(clean).to_owned())
                                    .unwrap_or_else(|| "尚未选择歌曲".into())
                            })
                            .text_size(px(14.0))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(on_surface())
                            .truncate(),
                        )
                        .child(
                            text(move || {
                                let q = s_qual.quality_label.get();
                                match s_artist.current_track() {
                                    Some(t) if !q.is_empty() => format!("{} · {}", t.artist, q),
                                    Some(t) => t.artist,
                                    None => "B站音频收藏夹".into(),
                                }
                            })
                            .text_size(px(12.0))
                            .text_color(on_surface_variant())
                            .truncate(),
                        ),
                ),
        )
        .child(
            // Honest empty lyrics placeholder matching Stitch drawer typography
            view()
                .flex_1()
                .flex_col()
                .justify_center()
                .items_center()
                .gap_3()
                .px_3()
                .py_6()
                .rounded(px(12.0))
                .bg(bg_surface_container())
                .border_1()
                .border_color(outline_variant())
                .child(icon(Icon::Lyrics, 32.0, primary_hsla()))
                .child(
                    text(move || {
                        if let Some(t) = s_bvid.current_track() {
                            format!("{} 暂无同步歌词", t.bvid)
                        } else {
                            "选择歌曲开始播放".into()
                        }
                    })
                    .text_size(px(14.0))
                    .font_weight(FontWeight::SEMIBOLD)
                    .tabular_nums()
                    .text_color(primary()),
                )
                .child(
                    text("当前曲目尚未加载字幕或 LRC 歌词，音频将通过本地缓存低延迟播放。")
                        .text_size(px(12.0))
                        .text_color(on_surface_variant()),
                ),
        )
}

fn render_desktop_player_bar(store: AppStore) -> impl IntoElement {
    let s_pos = store.clone();
    let s_dur = store.clone();
    let s_cover = store.clone();
    let s_title = store.clone();
    let s_meta = store.clone();
    let s_open_lyr = store.clone();
    let s_mode = store.clone();
    let s_mode_ico = store.clone();
    let s_seek_back = store.clone();
    let s_prev = store.clone();
    let s_play = store.clone();
    let s_play_ico = store.clone();
    let s_next = store.clone();
    let s_seek_fwd = store.clone();
    let s_lyr_toggle = store.clone();
    let s_lyr_active = store.clone();
    let s_lyr_hover_bg = store.clone();
    let s_lyr_hover_brd = store.clone();
    let s_mute = store.clone();
    let s_vol_ico = store.clone();
    let s_vol_lbl = store.clone();

    view()
        .flex_col()
        .bg(bg_surface_container())
        .border_t_1()
        .border_color(outline_variant())
        .px(px(24.0))
        .py(px(12.0))
        .gap(px(8.0))
        .child(
            // Full-width draggable progress scrubber
            view()
                .flex_row()
                .items_center()
                .gap_3()
                .child(
                    text(move || format_duration(s_pos.effective_position_secs()))
                        .w(px(46.0))
                        .text_size(px(12.0))
                        .font_weight(FontWeight::MEDIUM)
                        .tabular_nums()
                        .text_color(primary()),
                )
                .child(progress_slider(store.clone(), false))
                .child(
                    text(move || format_duration(s_dur.duration_secs.get()))
                        .w(px(46.0))
                        .text_size(px(12.0))
                        .font_weight(FontWeight::MEDIUM)
                        .tabular_nums()
                        .text_color(on_surface_variant()),
                ),
        )
        .child(
            // Three-zone transport row
            view()
                .flex_row()
                .items_center()
                .justify_between()
                .gap_4()
                .child(
                    // Left: Now Playing trigger (opens lyrics drawer)
                    view()
                        .w(px(290.0))
                        .flex_row()
                        .items_center()
                        .gap_3()
                        .p(px(4.0))
                        .rounded(px(8.0))
                        .cursor_pointer()
                        .transition()
                        .hover(|s| s.bg(bg_surface_hover()))
                        .active(|s| s.opacity(0.75))
                        .on_press(move || s_open_lyr.show_lyrics_drawer.set(true))
                        .child(cover_art_reactive(
                            move || {
                                s_cover
                                    .current_track()
                                    .map(|t| t.cover)
                                    .unwrap_or_default()
                            },
                            44.0,
                            6.0,
                            None,
                        ))
                        .child(
                            view()
                                .flex_1()
                                .flex_col()
                                .gap(px(2.0))
                                .overflow_hidden()
                                .child(
                                    text(move || {
                                        let clean = s_title.clean_titles.get();
                                        s_title
                                            .current_track()
                                            .map(|t| t.display_title(clean).to_owned())
                                            .unwrap_or_else(|| "未选择歌曲".into())
                                    })
                                    .text_size(px(14.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(on_surface())
                                    .truncate(),
                                )
                                .child(
                                    text(move || {
                                        let q = s_meta.quality_label.get();
                                        match s_meta.current_track() {
                                            Some(t) if !q.is_empty() => {
                                                format!("{} · {}", t.artist, q)
                                            }
                                            Some(t) => format!("{} · 点击查看歌词", t.artist),
                                            None => "从收藏夹选择歌曲开始播放".into(),
                                        }
                                    })
                                    .text_size(px(12.0))
                                    .text_color(on_surface_variant())
                                    .truncate(),
                                ),
                        ),
                )
                .child(
                    // Center: Transport buttons
                    view()
                        .flex_row()
                        .items_center()
                        .justify_center()
                        .gap_2()
                        .child(icon_btn(
                            36.0,
                            false,
                            move || s_mode.cycle_play_mode(),
                            move || {
                                icon_reactive(
                                    move || play_mode_icon(s_mode_ico.play_mode.get()),
                                    18.0,
                                    on_surface_variant_hsla,
                                )
                            },
                        ))
                        .child(
                            view()
                                .px(px(8.0))
                                .h(px(34.0))
                                .rounded_full()
                                .items_center()
                                .justify_center()
                                .cursor_pointer()
                                .transition()
                                .hover(|s| s.bg(bg_surface_high_hover()))
                                .active(|s| s.opacity(0.65))
                                .on_press(move || s_seek_back.seek_relative(-15))
                                .child(
                                    text("-15s")
                                        .text_size(px(12.0))
                                        .tabular_nums()
                                        .text_color(on_surface_variant()),
                                ),
                        )
                        .child(icon_btn(
                            40.0,
                            false,
                            move || s_prev.prev_track(),
                            move || icon(Icon::SkipPrevious, 22.0, on_surface_hsla()),
                        ))
                        .child(icon_btn(
                            44.0,
                            true,
                            move || s_play.toggle_play_pause(),
                            move || {
                                icon_reactive(
                                    move || {
                                        if s_play_ico.is_playing.get() {
                                            Icon::Pause
                                        } else {
                                            Icon::PlayArrow
                                        }
                                    },
                                    24.0,
                                    on_primary_hsla,
                                )
                            },
                        ))
                        .child(icon_btn(
                            40.0,
                            false,
                            move || s_next.next_track(false),
                            move || icon(Icon::SkipNext, 22.0, on_surface_hsla()),
                        ))
                        .child(
                            view()
                                .px(px(8.0))
                                .h(px(34.0))
                                .rounded_full()
                                .items_center()
                                .justify_center()
                                .cursor_pointer()
                                .transition()
                                .hover(|s| s.bg(bg_surface_high_hover()))
                                .active(|s| s.opacity(0.65))
                                .on_press(move || s_seek_fwd.seek_relative(15))
                                .child(
                                    text("+15s")
                                        .text_size(px(12.0))
                                        .tabular_nums()
                                        .text_color(on_surface_variant()),
                                ),
                        ),
                )
                .child(
                    // Right: Lyrics toggle + Mute + Draggable Volume Slider
                    view()
                        .w(px(290.0))
                        .flex_row()
                        .items_center()
                        .justify_end()
                        .gap_3()
                        .child(
                            view()
                                .flex_row()
                                .items_center()
                                .gap(px(5.0))
                                .px(px(12.0))
                                .py(px(6.0))
                                .rounded_full()
                                .bg(move || {
                                    if s_lyr_active.show_lyrics_drawer.get() {
                                        secondary_container()
                                    } else {
                                        bg_surface_high()
                                    }
                                })
                                .border_1()
                                .border_color(outline_variant())
                                .cursor_pointer()
                                .transition()
                                .hover(|s| {
                                    s.bg(move || {
                                        if s_lyr_hover_bg.show_lyrics_drawer.get() {
                                            secondary_container_hover()
                                        } else {
                                            bg_surface_high_hover()
                                        }
                                    })
                                    .border_color(move || {
                                        if s_lyr_hover_brd.show_lyrics_drawer.get() {
                                            primary().opacity(0.75)
                                        } else {
                                            primary().opacity(0.6)
                                        }
                                    })
                                })
                                .active(|s| s.opacity(0.75))
                                .on_press(move || {
                                    let cur = s_lyr_toggle.show_lyrics_drawer.get_untracked();
                                    s_lyr_toggle.show_lyrics_drawer.set(!cur);
                                })
                                .child(icon(Icon::Lyrics, 15.0, primary_hsla()))
                                .child(
                                    text("词")
                                        .text_size(px(12.0))
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(primary()),
                                ),
                        )
                        .child(
                            view()
                                .flex_row()
                                .items_center()
                                .gap_2()
                                .w(px(184.0))
                                .child(icon_btn(
                                    30.0,
                                    false,
                                    move || s_mute.toggle_mute(),
                                    move || {
                                        icon_reactive(
                                            move || {
                                                if s_vol_ico.volume.get() <= 0.001 {
                                                    Icon::VolumeOff
                                                } else {
                                                    Icon::VolumeUp
                                                }
                                            },
                                            18.0,
                                            on_surface_variant_hsla,
                                        )
                                    },
                                ))
                                .child(volume_slider(store.clone()))
                                .child(
                                    text(move || {
                                        format!("{}%", (s_vol_lbl.volume.get() * 100.0).round() as u32)
                                    })
                                    .w(px(36.0))
                                    .text_size(px(12.0))
                                    .tabular_nums()
                                    .text_color(on_surface_variant()),
                                ),
                        ),
                ),
        )
}
