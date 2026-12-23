//! Android Mobile shell: narrow single-column layout with horizontal folder pills,
//! 56px touch rows, bottom mini-player, and full-screen now-playing sheet.

use apm_core::format_duration;
use nsh_core::prelude::*;

use crate::icons::{Icon, icon, icon_reactive};
use crate::store::{AppStore, MobileTab};
use crate::theme_tokens::{
    Density, bg_surface, bg_surface_container, bg_surface_high, bg_surface_high_hover,
    bg_surface_low, cover_art_reactive, on_primary_hsla, on_surface, on_surface_hsla,
    on_surface_variant, on_surface_variant_hsla, outline_variant, primary, primary_hsla,
    secondary_container, secondary_container_hover,
};

use super::components::{icon_btn, progress_slider};
use super::folders::{render_folder_import_box, render_folder_list, render_horizontal_folder_pills};
use super::play_mode_icon;
use super::tracks::{render_track_list, render_tracks_toolbar};

pub(super) fn render_mobile_layout(store: AppStore) -> impl IntoElement {
    let s_tab = store.clone();
    let s_tab_tracks = store.clone();
    let s_fav = store.clone();
    let s_trk = store.clone();

    view()
        .flex_1()
        .flex_col()
        .bg(bg_surface())
        .child(
            // Horizontal folder switcher + compact tab pills
            view()
                .flex_col()
                .gap(px(10.0))
                .px(px(14.0))
                .py(px(12.0))
                .bg(bg_surface_low())
                .border_b_1()
                .border_color(outline_variant())
                .child(render_horizontal_folder_pills(store.clone(), false))
                .child(
                    view()
                        .flex_row()
                        .gap_2()
                        .child(mobile_tab_chip(store.clone(), MobileTab::Tracks))
                        .child(mobile_tab_chip(store.clone(), MobileTab::Favorites))
                        .child(mobile_tab_chip(store.clone(), MobileTab::NowPlaying)),
                ),
        )
        .child(
            when(move || s_tab.mobile_tab.get() == MobileTab::Favorites, move || {
                view()
                    .flex_1()
                    .flex_col()
                    .p_4()
                    .gap_4()
                    .child(render_folder_import_box(s_fav.clone()))
                    .child(scroll().flex_1().child(render_folder_list(s_fav.clone())))
            })
            .otherwise(move || {
                let st = s_tab_tracks.clone();
                let s_list = s_trk.clone();
                when(move || st.mobile_tab.get() == MobileTab::NowPlaying, {
                    let s_np = s_list.clone();
                    move || render_mobile_inline_now_playing(s_np.clone())
                })
                .otherwise(move || {
                    view()
                        .flex_1()
                        .flex_col()
                        .p_4()
                        .gap_3()
                        .child(render_tracks_toolbar(s_list.clone(), Density::Touch))
                        .child(
                            scroll()
                                .flex_1()
                                .child(render_track_list(s_list.clone(), Density::Touch)),
                        )
                })
            }),
        )
        .child(render_mobile_mini_player(store))
}

fn mobile_tab_chip(store: AppStore, tab: MobileTab) -> impl IntoElement {
    let s_act = store.clone();
    let s_hov = store.clone();
    let s_fg = store.clone();
    let s_clk = store.clone();
    view()
        .px(px(14.0))
        .py(px(6.0))
        .rounded_full()
        .bg(move || {
            if s_act.mobile_tab.get() == tab {
                secondary_container()
            } else {
                bg_surface_container()
            }
        })
        .cursor_pointer()
        .transition()
        .hover(|s| {
            s.bg(move || {
                if s_hov.mobile_tab.get() == tab {
                    secondary_container_hover()
                } else {
                    bg_surface_high()
                }
            })
        })
        .active(|s| s.opacity(0.75))
        .on_press(move || {
            if tab == MobileTab::NowPlaying {
                s_clk.show_mobile_sheet.set(true);
            } else {
                s_clk.mobile_tab.set(tab);
            }
        })
        .child(
            text(tab.label())
                .text_size(px(13.0))
                .font_weight(FontWeight::MEDIUM)
                .text_color(move || {
                    if s_fg.mobile_tab.get() == tab {
                        primary()
                    } else {
                        on_surface_variant()
                    }
                }),
        )
}

fn render_mobile_mini_player(store: AppStore) -> impl IntoElement {
    let s_open = store.clone();
    let s_cover = store.clone();
    let s_title = store.clone();
    let s_play = store.clone();
    let s_play_ico = store.clone();
    let s_next = store.clone();

    view()
        .px(px(12.0))
        .py(px(10.0))
        .bg(bg_surface_low())
        .border_t_1()
        .border_color(outline_variant())
        .child(
            view()
                .flex_row()
                .items_center()
                .justify_between()
                .gap_3()
                .p(px(8.0))
                .rounded(px(14.0))
                .bg(bg_surface_high())
                .border_1()
                .border_color(outline_variant())
                .child(
                    view()
                        .flex_1()
                        .flex_row()
                        .items_center()
                        .gap_3()
                        .overflow_hidden()
                        .rounded(px(10.0))
                        .cursor_pointer()
                        .transition()
                        .hover(|s| s.bg(bg_surface_high_hover()))
                        .active(|s| s.opacity(0.8))
                        .on_press(move || s_open.show_mobile_sheet.set(true))
                        .child(cover_art_reactive(
                            move || {
                                s_cover
                                    .current_track()
                                    .map(|t| t.cover)
                                    .unwrap_or_default()
                            },
                            44.0,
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
                                            .unwrap_or_else(|| "尚未播放".into())
                                    })
                                    .text_size(px(14.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(on_surface())
                                    .truncate(),
                                )
                                .child(
                                    text("点击展开全屏播放与歌词")
                                        .text_size(px(12.0))
                                        .text_color(primary())
                                        .truncate(),
                                ),
                        ),
                )
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .flex_shrink_0()
                        .gap(px(6.0))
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
                            44.0,
                            false,
                            move || s_next.next_track(false),
                            move || icon(Icon::SkipNext, 24.0, on_surface_hsla()),
                        )),
                ),
        )
}

fn render_mobile_inline_now_playing(store: AppStore) -> impl IntoElement {
    render_mobile_player_content(store, false)
}

pub(super) fn render_mobile_fullscreen_sheet(store: AppStore) -> impl IntoElement {
    view()
        .absolute()
        .top(px(0.0))
        .bottom(px(0.0))
        .left(px(0.0))
        .right(px(0.0))
        .z_index(40)
        .bg(bg_surface())
        .p_safe_area()
        .child(render_mobile_player_content(store, true))
}

fn render_mobile_player_content(store: AppStore, show_collapse: bool) -> impl IntoElement {
    let s_close = store.clone();
    let s_mode_btn = store.clone();
    let s_mode_lbl = store.clone();
    let s_lyr_vis = store.clone();
    let s_cover = store.clone();
    let s_title = store.clone();
    let s_artist = store.clone();
    let s_lt = store.clone();
    let s_pos = store.clone();
    let s_dur = store.clone();
    let s_loop = store.clone();
    let s_loop_ico = store.clone();
    let s_prev = store.clone();
    let s_play = store.clone();
    let s_play_ico = store.clone();
    let s_next = store.clone();
    let s_lyr_btn = store.clone();

    view()
        .flex_1()
        .flex_col()
        .justify_between()
        .p(px(22.0))
        .gap(px(20.0))
        .child(
            // Sheet top bar
            view()
                .flex_row()
                .items_center()
                .justify_between()
                .child(if show_collapse {
                    icon_btn(
                        44.0,
                        false,
                        move || s_close.show_mobile_sheet.set(false),
                        move || icon(Icon::ChevronDown, 26.0, on_surface_hsla()),
                    )
                    .into_element()
                } else {
                    view().w(px(44.0)).into_element()
                })
                .child(
                    text("正在播放")
                        .text_size(px(15.0))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(on_surface_variant()),
                )
                .child(
                    view()
                        .px(px(14.0))
                        .py(px(6.0))
                        .rounded_full()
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
                        .on_press(move || {
                            let cur = s_mode_btn.show_mobile_lyrics.get_untracked();
                            s_mode_btn.show_mobile_lyrics.set(!cur);
                        })
                        .child(
                            text(move || {
                                if s_mode_lbl.show_mobile_lyrics.get() {
                                    "封面"
                                } else {
                                    "歌词"
                                }
                            })
                            .text_size(px(12.0))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(primary()),
                        ),
                ),
        )
        .child(
            when(move || !s_lyr_vis.show_mobile_lyrics.get(), move || {
                let s_c = s_cover.clone();
                let s_t = s_title.clone();
                let s_a = s_artist.clone();
                view()
                    .flex_1()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap(px(20.0))
                    .child(cover_art_reactive(
                        move || s_c.current_track().map(|t| t.cover).unwrap_or_default(),
                        240.0,
                        20.0,
                        None,
                    ))
                    .child(
                        view()
                            .flex_col()
                            .items_center()
                            .gap(px(6.0))
                            .max_w_full()
                            .child(
                                text(move || {
                                    let clean = s_t.clean_titles.get();
                                    s_t.current_track()
                                        .map(|t| t.display_title(clean).to_owned())
                                        .unwrap_or_else(|| "尚未播放".into())
                                })
                                .text_size(px(24.0))
                                .font_weight(FontWeight::BOLD)
                                .text_color(on_surface())
                                .truncate(),
                            )
                            .child(
                                text(move || {
                                    s_a.current_track()
                                        .map(|t| t.artist)
                                        .unwrap_or_else(|| "从歌单中选择歌曲".into())
                                })
                                .text_size(px(14.0))
                                .text_color(on_surface_variant())
                                .truncate(),
                            ),
                    )
            })
            .otherwise(move || {
                let st = s_lt.clone();
                view()
                    .flex_1()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap(px(14.0))
                    .px_4()
                    .child(icon(Icon::Lyrics, 36.0, primary_hsla()))
                    .child(
                        text(move || {
                            let clean = st.clean_titles.get();
                            st.current_track()
                                .map(|t| t.display_title(clean).to_owned())
                                .unwrap_or_else(|| "暂无歌曲".into())
                        })
                        .text_size(px(20.0))
                        .font_weight(FontWeight::BOLD)
                        .text_color(primary())
                        .truncate(),
                    )
                    .child(
                        text("当前曲目暂无同步歌词")
                            .text_size(px(14.0))
                            .text_color(on_surface_variant()),
                    )
            }),
        )
        .child(
            view()
                .flex_col()
                .gap(px(16.0))
                .child(
                    view()
                        .flex_col()
                        .gap(px(6.0))
                        .child(progress_slider(store.clone(), false))
                        .child(
                            view()
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .child(
                                    text(move || format_duration(s_pos.effective_position_secs()))
                                        .text_size(px(13.0))
                                        .tabular_nums()
                                        .text_color(primary()),
                                )
                                .child(
                                    text(move || format_duration(s_dur.duration_secs.get()))
                                        .text_size(px(13.0))
                                        .tabular_nums()
                                        .text_color(on_surface_variant()),
                                ),
                        ),
                )
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .justify_around()
                        .child(icon_btn(
                            46.0,
                            false,
                            move || s_loop.cycle_play_mode(),
                            move || {
                                icon_reactive(
                                    move || play_mode_icon(s_loop_ico.play_mode.get()),
                                    22.0,
                                    on_surface_variant_hsla,
                                )
                            },
                        ))
                        .child(icon_btn(
                            56.0,
                            false,
                            move || s_prev.prev_track(),
                            move || icon(Icon::SkipPrevious, 28.0, on_surface_hsla()),
                        ))
                        .child(icon_btn(
                            64.0,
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
                                    32.0,
                                    on_primary_hsla,
                                )
                            },
                        ))
                        .child(icon_btn(
                            56.0,
                            false,
                            move || s_next.next_track(false),
                            move || icon(Icon::SkipNext, 28.0, on_surface_hsla()),
                        ))
                        .child(icon_btn(
                            46.0,
                            false,
                            move || {
                                let cur = s_lyr_btn.show_mobile_lyrics.get_untracked();
                                s_lyr_btn.show_mobile_lyrics.set(!cur);
                            },
                            move || icon(Icon::Lyrics, 22.0, primary_hsla()),
                        )),
                ),
        )
}
