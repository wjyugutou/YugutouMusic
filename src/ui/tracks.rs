//! Shared Tactical Cyber-HUD track widgets:
//! toolbar (title cleaning, play all, search) and track list rows across Desktop / Car / Mobile.

use yugutou_music_core::Track;
use nsh_base::button;
use nsh_core::element::input;
use nsh_core::prelude::*;

use crate::format::format_duration;
use crate::icons::{Icon, icon, icon_reactive};
use crate::layout::{LayoutMetrics, ResolvedLayout};
use crate::store::AppStore;
use crate::theme_tokens::{
    CHAMFER_SM, FONT_MONO_STACK, MOTION_STATE_MS, RADIUS_DEFAULT, RADIUS_SM, bg_surface,
    bg_surface_card, bg_surface_card_hover, bg_surface_panel, bg_surface_selected,
    bg_surface_selected_hover, cover_art_reactive, effective_duration, eq_indicator, on_primary,
    on_primary_hsla, on_surface, on_surface_hud, on_surface_variant, on_surface_variant_hsla,
    outline, outline_bright, placeholder_hsla, primary, primary_hsla, secondary,
    secondary_border_soft, secondary_tint_bg,
};

use super::components::{
    CyberBadgeTone, CyberToggleVariant, cyber_badge, cyber_primary_btn, cyber_toggle_btn,
};

pub(super) fn render_tracks_toolbar(store: AppStore, layout: ResolvedLayout) -> impl IntoElement {
    let (s_title, s_count, s_clean_p, s_clean_t, s_clean_i, s_clean_f, s_clean_l) = (
        store.clone(),
        store.clone(),
        store.clone(),
        store.clone(),
        store.clone(),
        store.clone(),
        store.clone(),
    );
    let (s_play_all, s_search_v, s_search_c) = (store.clone(), store.clone(), store);
    let m = layout.metrics();

    view()
        .flex_col()
        .gap(px(10.0))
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
                            text(move || format!("{} 首", s_count.tracks.with(|l| l.len())))
                                .font_family(FONT_MONO_STACK)
                                .tabular_nums()
                                .text_size(px(12.0))
                                .text_color(on_surface_variant()),
                        ),
                )
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap_2()
                        .child(cyber_toggle_btn(
                            move || s_clean_p.clean_titles.get(),
                            CyberToggleVariant::Chip,
                            "切换歌名清洗",
                            Some("清洗 B站视频标题修饰词"),
                            move |_| s_clean_t.toggle_clean_titles(),
                            move || {
                                view()
                                    .flex_row()
                                    .items_center()
                                    .gap(px(5.0))
                                    .child(icon_reactive(
                                        || Icon::Sparkles,
                                        14.0,
                                        move || {
                                            if s_clean_i.clean_titles.get() {
                                                on_primary_hsla()
                                            } else {
                                                primary_hsla()
                                            }
                                        },
                                    ))
                                    .child(
                                        text(move || {
                                            if s_clean_l.clean_titles.get() {
                                                "歌名清洗:开"
                                            } else {
                                                "歌名清洗:关"
                                            }
                                        })
                                        .text_size(px(12.5))
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(move || {
                                            if s_clean_f.clean_titles.get() {
                                                on_primary()
                                            } else {
                                                on_surface()
                                            }
                                        }),
                                    )
                            },
                        ))
                        .child(cyber_primary_btn(
                            "播放全部",
                            Some(Icon::PlayArrow),
                            CHAMFER_SM,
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
                .rounded(px(RADIUS_DEFAULT))
                .bg(bg_surface())
                .border_1()
                .border_color(outline())
                .focus_within(|s| s.border_color(primary()))
                .child(icon(Icon::Search, 17.0, on_surface_variant_hsla()))
                .child(
                    input()
                        .flex_1()
                        .py(px(8.0))
                        .text_size(px(13.0))
                        .text_color(on_surface())
                        .value(move || s_search_v.ui.search_query.get())
                        .placeholder("搜索歌名 / UP主 / BV号...")
                        .placeholder_color(placeholder_hsla())
                        .on_change(move |v: &str| s_search_c.ui.set_search_query(v.to_owned())),
                ),
        )
}

pub(super) fn render_track_list(store: AppStore, layout: ResolvedLayout) -> impl IntoElement {
    let (s_empty, s_loading, s_items, s_row) =
        (store.clone(), store.clone(), store.clone(), store);
    let m = layout.metrics();

    view().flex_col().gap(px(m.track_list_outer_gap)).child(
        when(
            move || !s_empty.has_filtered_tracks(),
            move || {
                let s_l = s_loading.clone();
                view()
                    .p(px(24.0))
                    .rounded(px(RADIUS_DEFAULT))
                    .bg(bg_surface_panel())
                    .border_1()
                    .border_color(outline())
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
                .gap(px(if layout == ResolvedLayout::Car {
                    m.track_list_gap
                } else {
                    0.0
                }))
                .child(each(
                    move || s_i.filtered_tracks(),
                    |t: &Track| t.id.clone(),
                    move |track_sig, idx_sig| match layout {
                        ResolvedLayout::Desktop => {
                            render_desktop_track_row(s_r.clone(), track_sig, idx_sig).into_element()
                        }
                        ResolvedLayout::Car => {
                            render_car_track_row(s_r.clone(), track_sig, idx_sig).into_element()
                        }
                        ResolvedLayout::Mobile => {
                            render_mobile_track_row(s_r.clone(), track_sig).into_element()
                        }
                    },
                ))
        }),
    )
}

fn is_active_track(store: &AppStore, track_sig: ReadSignal<Track>) -> bool {
    store.current_track_id.get().as_deref() == Some(&track_sig.get().id)
}

fn track_row_shell(
    store: AppStore,
    track_sig: ReadSignal<Track>,
    m: LayoutMetrics,
    is_car: bool,
) -> View {
    let (s_bg, s_hov, s_brd, s_bar, s_play) =
        (store.clone(), store.clone(), store.clone(), store.clone(), store);
    let inset_y = if is_car { 8.0 } else { 6.0 };

    view()
        .relative()
        .flex_row()
        .items_center()
        .min_h(px(m.row_min_height))
        .px(px(m.row_px))
        .py(px(m.row_py))
        .gap(px(m.row_gap))
        .when(is_car, |v| {
            v.rounded(px(m.row_radius))
                .overflow_hidden()
                .border_1()
                .border_color(move || {
                    if is_active_track(&s_brd, track_sig) {
                        primary()
                    } else {
                        outline_bright()
                    }
                })
        })
        .when(!is_car, |v| v.border_b_1().border_color(outline().opacity(0.6)))
        .bg(move || {
            if is_active_track(&s_bg, track_sig) {
                bg_surface_selected()
            } else if is_car {
                bg_surface_card()
            } else {
                AdaptiveColor::TRANSPARENT
            }
        })
        .cursor_pointer()
        .transition_all()
        .duration(move || effective_duration(MOTION_STATE_MS))
        .ease_out()
        .hover(move |s| {
            let styled = s.bg(move || {
                if is_active_track(&s_hov, track_sig) {
                    bg_surface_selected_hover()
                } else if is_car {
                    bg_surface_card_hover()
                } else {
                    bg_surface_card()
                }
            });
            if is_car {
                styled.border_color(primary())
            } else {
                styled
            }
        })
        .when(is_car, |v| v.active(|s| s.scale(0.98)))
        .when(!is_car, |v| v.active(|s| s.opacity(0.82)))
        .on_press(move || {
            let id = track_sig.get_untracked().id;
            s_play.play_track_by_id(&id);
        })
        .child(
            view()
                .absolute()
                .left(px(0.0))
                .top(px(inset_y))
                .bottom(px(inset_y))
                .w(px(m.accent_bar_width))
                .rounded(px(1.5))
                .pointer_events(PointerEvents::None)
                .bg(move || {
                    if is_active_track(&s_bar, track_sig) {
                        primary()
                    } else {
                        AdaptiveColor::TRANSPARENT
                    }
                }),
        )
}

fn track_title_text(store: AppStore, track_sig: ReadSignal<Track>, size: f32) -> impl IntoElement {
    let s_clean = store.clone();
    text(move || {
        let t = track_sig.get();
        t.display_title(s_clean.clean_titles.get()).to_owned()
    })
    .text_size(px(size))
    .font_weight(FontWeight::SEMIBOLD)
    .text_color(move || {
        if is_active_track(&store, track_sig) {
            primary()
        } else {
            on_surface()
        }
    })
    .truncate()
}

fn track_duration_text(
    store: AppStore,
    track_sig: ReadSignal<Track>,
    m: LayoutMetrics,
    is_car: bool,
) -> impl IntoElement {
    text(move || format_duration(track_sig.get().duration_secs))
        .font_family(FONT_MONO_STACK)
        .tabular_nums()
        .text_size(px(m.duration_size))
        .text_color(move || {
            if is_car {
                on_surface_hud()
            } else if is_active_track(&store, track_sig) {
                primary()
            } else {
                on_surface_variant()
            }
        })
}

fn cached_badge(store: AppStore, track_sig: ReadSignal<Track>) -> impl IntoElement {
    when(
        move || store.is_track_cached(&track_sig.get()),
        move || cyber_badge(|| "已缓存".into(), CyberBadgeTone::Primary),
    )
}

fn multi_page_badge_btn(store: AppStore, track_sig: ReadSignal<Track>) -> impl IntoElement {
    when(
        move || track_sig.get().page_count > 1,
        move || {
            let s_e = store.clone();
            button()
                .accessibility_label("展开分P列表")
                .px(px(5.0))
                .py(px(1.5))
                .flex_shrink_0()
                .rounded(px(RADIUS_SM))
                .bg(secondary_tint_bg())
                .border_1()
                .border_color(secondary_border_soft())
                .cursor_pointer()
                .transition_all()
                .duration(move || effective_duration(MOTION_STATE_MS))
                .ease_out()
                .hover(|s| s.border_color(secondary()))
                .active(|s| s.scale(0.95))
                .on_press(move || {
                    let t = track_sig.get_untracked();
                    s_e.expand_track_pages(t.bvid, t.folder_id);
                })
                .child(
                    text(move || format!("{}P", track_sig.get().page_count))
                        .font_family(FONT_MONO_STACK)
                        .tabular_nums()
                        .text_size(px(10.0))
                        .font_weight(FontWeight::BOLD)
                        .text_color(secondary()),
                )
        },
    )
}

fn render_desktop_track_row(
    store: AppStore,
    track_sig: ReadSignal<Track>,
    idx_sig: ReadSignal<usize>,
) -> impl IntoElement {
    let m = ResolvedLayout::Desktop.metrics();
    let (s_eq_vis, s_eq_play, s_title, s_cache, s_exp, s_dur) = (
        store.clone(),
        store.clone(),
        store.clone(),
        store.clone(),
        store.clone(),
        store.clone(),
    );

    track_row_shell(store, track_sig, m, false)
        .child(
            view().w(px(44.0)).flex_shrink_0().items_center().justify_center().child(
                when(
                    move || is_active_track(&s_eq_vis, track_sig),
                    move || {
                        let sp = s_eq_play.clone();
                        eq_indicator(move || sp.is_playing.get(), true)
                    },
                )
                .otherwise(move || {
                    text(move || format!("{:02}", idx_sig.get() + 1))
                        .font_family(FONT_MONO_STACK)
                        .tabular_nums()
                        .text_size(px(12.0))
                        .text_color(on_surface_variant())
                }),
            ),
        )
        .child(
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
                    None,
                ))
                .child(
                    view()
                        .flex_1()
                        .flex_col()
                        .gap(px(2.0))
                        .overflow_hidden()
                        .child(track_title_text(s_title, track_sig, m.title_size))
                        .child(
                            text(move || track_sig.get().artist)
                                .text_size(px(m.subtitle_size))
                                .text_color(on_surface_variant())
                                .truncate(),
                        ),
                ),
        )
        .child(
            view()
                .w(px(190.0))
                .flex_shrink_0()
                .flex_row()
                .items_center()
                .justify_end()
                .gap(px(6.0))
                .child(cached_badge(s_cache, track_sig))
                .child(multi_page_badge_btn(s_exp, track_sig))
                .child(cyber_badge(
                    move || track_sig.get().bvid,
                    CyberBadgeTone::Neutral,
                )),
        )
        .child(
            view()
                .w(px(64.0))
                .flex_shrink_0()
                .flex_row()
                .justify_end()
                .child(track_duration_text(s_dur, track_sig, m, false)),
        )
}

fn render_car_track_row(
    store: AppStore,
    track_sig: ReadSignal<Track>,
    idx_sig: ReadSignal<usize>,
) -> impl IntoElement {
    let m = ResolvedLayout::Car.metrics();
    let (s_eq_vis, s_title, s_cache, s_exp, s_dur) = (
        store.clone(),
        store.clone(),
        store.clone(),
        store.clone(),
        store.clone(),
    );

    track_row_shell(store, track_sig, m, true)
        .child(
            view().w(px(32.0)).flex_shrink_0().items_center().justify_center().child(
                when(
                    move || is_active_track(&s_eq_vis, track_sig),
                    move || eq_indicator(|| false, false),
                )
                .otherwise(move || {
                    text(move || format!("{:02}", idx_sig.get() + 1))
                        .font_family(FONT_MONO_STACK)
                        .tabular_nums()
                        .text_size(px(14.0))
                        .text_color(on_surface_hud())
                }),
            ),
        )
        .child(cover_art_reactive(
            move || track_sig.get().cover,
            m.cover_thumb_size,
            m.cover_radius,
            None,
        ))
        .child(
            view()
                .flex_1()
                .flex_col()
                .gap(px(2.0))
                .overflow_hidden()
                .child(track_title_text(s_title, track_sig, m.title_size))
                .child(
                    text(move || track_sig.get().artist)
                        .text_size(px(m.subtitle_size))
                        .text_color(on_surface_hud())
                        .truncate(),
                ),
        )
        .child(
            view()
                .flex_row()
                .items_center()
                .gap(px(8.0))
                .flex_shrink_0()
                .child(cached_badge(s_cache, track_sig))
                .child(multi_page_badge_btn(s_exp, track_sig))
                .child(
                    view()
                        .w(px(m.duration_w))
                        .flex_row()
                        .justify_end()
                        .child(track_duration_text(s_dur, track_sig, m, true)),
                ),
        )
}

fn render_mobile_track_row(store: AppStore, track_sig: ReadSignal<Track>) -> impl IntoElement {
    let m = ResolvedLayout::Mobile.metrics();
    let (s_eq, s_title, s_cache, s_exp, s_dur) = (
        store.clone(),
        store.clone(),
        store.clone(),
        store.clone(),
        store.clone(),
    );

    track_row_shell(store, track_sig, m, false)
        .child(cover_art_reactive(
            move || track_sig.get().cover,
            m.cover_thumb_size,
            m.cover_radius,
            Some(Box::new(move || {
                let active = is_active_track(&s_eq, track_sig);
                (active, s_eq.is_playing.get())
            })),
        ))
        .child(
            view()
                .flex_1()
                .flex_col()
                .gap(px(3.0))
                .overflow_hidden()
                .child(track_title_text(s_title, track_sig, m.title_size))
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap(px(6.0))
                        .overflow_hidden()
                        .child(cached_badge(s_cache, track_sig))
                        .child(multi_page_badge_btn(s_exp, track_sig))
                        .child(
                            text(move || track_sig.get().artist)
                                .flex_1()
                                .text_size(px(m.subtitle_size))
                                .text_color(on_surface_variant())
                                .truncate(),
                        ),
                ),
        )
        .child(
            view()
                .w(px(m.duration_w))
                .flex_shrink_0()
                .flex_row()
                .justify_end()
                .child(track_duration_text(s_dur, track_sig, m, false)),
        )
}
