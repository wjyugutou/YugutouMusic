//! Shared track widgets: toolbar (title cleaning, play all, search) and track list rows.

use apm_core::Track;
use nsh_core::element::input;
use nsh_core::prelude::*;

use crate::format::format_duration;
use crate::icons::{Icon, icon};
use crate::layout::ResolvedLayout;
use crate::store::AppStore;
use crate::theme_tokens::{
    bg_surface_high, bg_surface_high_hover, bg_surface_highest, bg_surface_hover, bg_surface_low,
    cover_art_reactive, on_surface, on_surface_variant, on_surface_variant_hsla, outline_hover,
    outline_variant, placeholder_hsla, primary, primary_hover, primary_hsla, secondary_container,
    secondary_container_hover,
};

use super::components::{icon_btn, primary_pill_btn};

pub(super) fn render_tracks_toolbar(store: AppStore, layout: ResolvedLayout) -> impl IntoElement {
    let s_title = store.clone();
    let s_count = store.clone();
    let s_clean = store.clone();
    let s_clean_lbl = store.clone();
    let s_play_all = store.clone();
    let s_search_v = store.clone();
    let s_search_c = store.clone();

    let m = layout.metrics();

    view()
        .flex_col()
        .gap(px(12.0))
        .child(
            view()
                .flex_row()
                .items_center()
                .justify_between()
                .flex_wrap()
                .gap_3()
                .child(
                    view()
                        .flex_row()
                        .items_baseline()
                        .gap_3()
                        .child(
                            text(move || {
                                s_title
                                    .selected_folder()
                                    .map(|f| f.title)
                                    .unwrap_or_else(|| "歌曲列表".into())
                            })
                            .text_size(px(m.toolbar_title_size))
                            .font_weight(FontWeight::BOLD)
                            .text_color(on_surface()),
                        )
                        .child(
                            text(move || format!("{} 首", s_count.tracks.with(|list| list.len())))
                                .text_size(px(12.5))
                                .tabular_nums()
                                .text_color(on_surface_variant()),
                        ),
                )
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap_2()
                        .child(
                            view()
                                .flex_row()
                                .items_center()
                                .gap(px(6.0))
                                .px(px(14.0))
                                .py(px(8.0))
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
                                .on_press(move || s_clean.toggle_clean_titles())
                                .child(icon(Icon::Sparkles, 15.0, primary_hsla()))
                                .child(
                                    text(move || {
                                        if s_clean_lbl.clean_titles.get() {
                                            "歌名清洗:开"
                                        } else {
                                            "歌名清洗:关"
                                        }
                                    })
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(on_surface()),
                                ),
                        )
                        .child(primary_pill_btn(
                            "播放全部",
                            Some(Icon::PlayArrow),
                            move || s_play_all.play_all_from_start(),
                        )),
                ),
        )
        .child(
            view()
                .flex_row()
                .items_center()
                .gap_2()
                .px_3()
                .rounded(px(10.0))
                .bg(bg_surface_low())
                .border_1()
                .border_color(outline_variant())
                .child(icon(Icon::Search, 18.0, on_surface_variant_hsla()))
                .child(
                    input()
                        .flex_1()
                        .py(px(9.0))
                        .text_color(on_surface())
                        .value(move || s_search_v.ui.search_query.get())
                        .placeholder("搜索歌名 / UP主 / BV号...")
                        .placeholder_color(placeholder_hsla())
                        .on_change(move |v: &str| s_search_c.ui.set_search_query(v.to_owned())),
                ),
        )
}

pub(super) fn render_track_list(store: AppStore, layout: ResolvedLayout) -> impl IntoElement {
    let s_empty = store.clone();
    let s_loading = store.clone();
    let s_items = store.clone();
    let s_row = store.clone();
    let is_driving = layout == ResolvedLayout::Car;
    let is_desktop_d = layout == ResolvedLayout::Desktop;
    let m = layout.metrics();

    view()
        .flex_col()
        .gap(px(m.track_list_outer_gap))
        .child(
            when(
                move || !s_empty.has_filtered_tracks(),
                move || {
                    let s_l = s_loading.clone();
                    view()
                        .p(px(24.0))
                        .rounded(px(12.0))
                        .bg(bg_surface_low())
                        .border_1()
                        .border_color(outline_variant())
                        .child(
                            text(move || {
                                if s_l.loading_folder.get() {
                                    "正在加载收藏夹歌曲..."
                                } else {
                                    "当前列表为空 · 请先选择或导入 B站收藏夹"
                                }
                            })
                            .text_size(px(m.empty_text_size))
                            .text_color(on_surface_variant()),
                        )
                },
            )
            .otherwise(move || {
                let s_i = s_items.clone();
                let s_r = s_row.clone();
                view()
                    .flex_col()
                    .gap(px(m.track_list_gap))
                    .child(each(
                        move || s_i.filtered_tracks(),
                        |t: &Track| t.id.clone(),
                        move |track_sig, _idx_sig| {
                            let s_bg = s_r.clone();
                            let s_hov_bg = s_r.clone();
                            let s_brd = s_r.clone();
                            let s_hov_brd = s_r.clone();
                            let s_eq = s_r.clone();
                            let s_title_col = s_r.clone();
                            let s_clean = s_r.clone();
                            let s_cache = s_r.clone();
                            let s_play = s_r.clone();
                            let s_expand = s_r.clone();
                            let s_lyr = s_r.clone();

                            view()
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .min_h(px(m.row_min_height))
                                .px(px(m.row_px))
                                .py(px(m.row_py))
                                .gap(px(m.row_gap))
                                .rounded(px(m.row_radius))
                                .border_1()
                                .border_color(move || {
                                    let active = s_brd.current_track_id.get().as_deref()
                                        == Some(&track_sig.get().id);
                                    if active && !is_desktop_d {
                                        primary()
                                    } else {
                                        outline_variant()
                                    }
                                })
                                .bg(move || {
                                    let active = s_bg.current_track_id.get().as_deref()
                                        == Some(&track_sig.get().id);
                                    if active {
                                        if is_driving {
                                            secondary_container()
                                        } else {
                                            bg_surface_high()
                                        }
                                    } else {
                                        bg_surface_low()
                                    }
                                })
                                .cursor_pointer()
                                .transition()
                                .hover(|s| {
                                    s.bg(move || {
                                        let active = s_hov_bg.current_track_id.get().as_deref()
                                            == Some(&track_sig.get().id);
                                        if active {
                                            if is_driving {
                                                secondary_container_hover()
                                            } else {
                                                bg_surface_high_hover()
                                            }
                                        } else {
                                            bg_surface_hover()
                                        }
                                    })
                                    .border_color(move || {
                                        let active = s_hov_brd.current_track_id.get().as_deref()
                                            == Some(&track_sig.get().id);
                                        if active && !is_desktop_d {
                                            primary_hover()
                                        } else {
                                            outline_hover()
                                        }
                                    })
                                })
                                .active(|s| s.opacity(0.78))
                                .on_press(move || {
                                    let id = track_sig.get_untracked().id;
                                    s_play.play_track_by_id(&id);
                                })
                                .child(
                                    // Cover + Title + Artist
                                    view()
                                        .flex_1()
                                        .flex_row()
                                        .items_center()
                                        .gap(px(m.cover_gap))
                                        .overflow_hidden()
                                        .child(cover_art_reactive(
                                            move || track_sig.get().cover,
                                            m.cover_thumb_size,
                                            m.cover_radius,
                                            Some(Box::new(move || {
                                                let active = s_eq.current_track_id.get().as_deref()
                                                    == Some(&track_sig.get().id);
                                                (active, s_eq.is_playing.get())
                                            })),
                                        ))
                                        .child(
                                            view()
                                                .flex_1()
                                                .flex_col()
                                                .gap(px(2.0))
                                                .overflow_hidden()
                                                .child(
                                                    text(move || {
                                                        let t = track_sig.get();
                                                        t.display_title(s_clean.clean_titles.get())
                                                            .to_owned()
                                                    })
                                                    .text_size(px(m.title_size))
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .text_color(move || {
                                                        let active = s_title_col
                                                            .current_track_id
                                                            .get()
                                                            .as_deref()
                                                            == Some(&track_sig.get().id);
                                                        if active {
                                                            primary()
                                                        } else {
                                                            on_surface()
                                                        }
                                                    })
                                                    .truncate(),
                                                )
                                                .child(
                                                    text(move || {
                                                        let t = track_sig.get();
                                                        if s_cache.is_track_cached(&t) {
                                                            format!("{} · 已缓存", t.artist)
                                                        } else {
                                                            t.artist
                                                        }
                                                    })
                                                    .text_size(px(m.subtitle_size))
                                                    .text_color(on_surface_variant())
                                                    .truncate(),
                                                ),
                                        ),
                                )
                                .child(if is_desktop_d {
                                    text(move || track_sig.get().bvid)
                                        .w(px(130.0))
                                        .text_size(px(12.5))
                                        .tabular_nums()
                                        .text_color(on_surface_variant())
                                        .truncate()
                                        .into_element()
                                } else {
                                    view().into_element()
                                })
                                .child(
                                    text(move || format_duration(track_sig.get().duration_secs))
                                        .w(px(m.duration_w))
                                        .text_size(px(m.duration_size))
                                        .tabular_nums()
                                        .text_color(on_surface_variant()),
                                )
                                .child(if is_desktop_d {
                                    let s_exp = s_expand.clone();
                                    let s_l = s_lyr.clone();
                                    view()
                                        .w(px(76.0))
                                        .flex_row()
                                        .items_center()
                                        .justify_end()
                                        .gap(px(4.0))
                                        .child(when(
                                            move || track_sig.get().page_count > 1,
                                            move || {
                                                let s_e = s_exp.clone();
                                                view()
                                                    .px(px(6.0))
                                                    .py(px(3.0))
                                                    .rounded(px(6.0))
                                                    .bg(bg_surface_highest())
                                                    .cursor_pointer()
                                                    .transition()
                                                    .hover(|s| s.bg(secondary_container_hover()))
                                                    .active(|s| s.opacity(0.65))
                                                    .on_press(move || {
                                                        let t = track_sig.get_untracked();
                                                        s_e.expand_track_pages(t.bvid, t.folder_id);
                                                    })
                                                    .child(
                                                        text(move || {
                                                            format!(
                                                                "{}P",
                                                                track_sig.get().page_count
                                                            )
                                                        })
                                                        .text_size(px(11.0))
                                                        .tabular_nums()
                                                        .text_color(primary()),
                                                    )
                                            },
                                        ))
                                        .child(icon_btn(
                                            30.0,
                                            false,
                                            move || {
                                                let id = track_sig.get_untracked().id;
                                                s_l.play_track_by_id(&id);
                                                s_l.ui.open_lyrics_drawer();
                                            },
                                            move || {
                                                icon(Icon::Lyrics, 16.0, on_surface_variant_hsla())
                                            },
                                        ))
                                        .into_element()
                                } else {
                                    view().into_element()
                                })
                        },
                    ))
            }),
        )
}
