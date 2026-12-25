//! Shared interactive UI primitives: draggable sliders, pill buttons, and icon buttons.

use nsh_base::{SliderValue, slider};
use nsh_core::prelude::*;

use crate::format::lyric_source_label;
use crate::icons::{Icon, icon};
use crate::store::{AppStore, LyricsState};
use crate::theme_tokens::{
    EASE_DECEL, MOTION_ENTER_MS, MOTION_STATE_MS, bg_surface_container, bg_surface_high,
    bg_surface_high_hover, bg_surface_hover, cover_art_reactive, effective_duration, on_primary,
    on_primary_hsla, on_surface, on_surface_variant, outline_hover, outline_variant, primary,
    primary_hover, primary_hsla,
};

// ============================================================================
// SLIDERS (Native draggable `nsh_base::slider`)
// ============================================================================

pub(super) fn progress_slider(store: AppStore, thick: bool) -> impl IntoElement {
    let s_val = store.clone();
    let s_max = store.clone();
    let s_chg = store.clone();
    let s_end = store.clone();

    let track_cls = if thick {
        "h-8 justify-center cursor-pointer"
    } else {
        "h-6 justify-center cursor-pointer"
    };
    let indicator_cls = if thick {
        "h-3 rounded-full bg-[#30353A]"
    } else {
        "h-1.5 rounded-full bg-[#30353A]"
    };
    let thumb_cls = if thick {
        "size-6 rounded-full bg-[#89CEFF] cursor-pointer transition duration-[120ms] ease-out hover:scale-110 hover:bg-[#A8DCFF] hover:ring-4 hover:ring-[#89CEFF]/30 group-hover:scale-105 group-hover:bg-[#A8DCFF] active:scale-[1.2]"
    } else {
        "size-3.5 rounded-full bg-[#89CEFF] cursor-pointer transition duration-[120ms] ease-out hover:scale-125 hover:bg-[#A8DCFF] hover:ring-4 hover:ring-[#89CEFF]/35 group-hover:scale-110 group-hover:bg-[#A8DCFF] group-hover:ring-2 group-hover:ring-[#89CEFF]/25 active:scale-125"
    };

    view().flex_1().child(
        slider()
            .min(0.0)
            .max(move || (s_max.duration_secs.get().max(1)) as f64)
            .step(1.0)
            .value(move || Some(SliderValue::Single(s_val.effective_position_secs() as f64)))
            .accessibility_label("播放进度条")
            .track_class(track_cls)
            .indicator_class(indicator_cls)
            .range_class("rounded-full bg-[#89CEFF]")
            .thumb_class(thumb_cls)
            .on_change(move |v: &SliderValue| {
                s_chg
                    .ui
                    .set_scrub_preview_secs(Some(v.end().max(0.0).round() as u64));
            })
            .on_change_end(move |v: &SliderValue| {
                s_end.seek_to(v.end().max(0.0).round() as u64);
            }),
    )
}

pub(super) fn volume_slider(store: AppStore) -> impl IntoElement {
    let s_val = store.clone();
    let s_chg = store.clone();
    let s_end = store;

    view()
        .flex_1()
        .child(
            slider()
                .min(0.0)
                .max(100.0)
                .step(1.0)
                .value(move || {
                    Some(SliderValue::Single((s_val.volume.get() * 100.0).round() as f64))
                })
                .accessibility_label("音量滑块")
                .track_class("h-6 justify-center cursor-pointer")
                .indicator_class("h-1.5 rounded-full bg-[#30353A]")
                .range_class("rounded-full bg-[#89CEFF]")
                .thumb_class("size-3.5 rounded-full bg-[#89CEFF] cursor-pointer transition duration-[120ms] ease-out hover:scale-125 hover:bg-[#A8DCFF] hover:ring-4 hover:ring-[#89CEFF]/35 group-hover:scale-110 group-hover:bg-[#A8DCFF] group-hover:ring-2 group-hover:ring-[#89CEFF]/25 active:scale-125")
                .on_change(move |v: &SliderValue| {
                    s_chg.set_volume_live((v.end() / 100.0) as f32);
                })
                .on_change_end(move |v: &SliderValue| {
                    s_end.set_volume((v.end() / 100.0) as f32);
                }),
        )
}

// ============================================================================
// BUTTON PRIMITIVES
// ============================================================================

pub(super) fn primary_pill_btn(
    label: &'static str,
    leading: Option<Icon>,
    on_click: impl Fn() + 'static,
) -> impl IntoElement {
    view()
        .flex_row()
        .items_center()
        .justify_center()
        .gap(px(5.0))
        .px(px(16.0))
        .py(px(8.0))
        .flex_shrink_0()
        .rounded_full()
        .bg(primary())
        .cursor_pointer()
        .transition_all()
        .duration(move || effective_duration(MOTION_STATE_MS))
        .ease_out()
        .hover(|s| s.bg(primary_hover()))
        .active(|s| s.scale(0.95).opacity(0.82))
        .on_press(on_click)
        .child(match leading {
            Some(ico) => icon(ico, 16.0, on_primary_hsla()).into_element(),
            None => view().into_element(),
        })
        .child(
            text(label)
                .text_size(px(13.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(on_primary()),
        )
}

pub(super) fn secondary_pill_btn(
    label: impl Fn() -> String + 'static,
    on_click: impl Fn() + 'static,
) -> impl IntoElement {
    view()
        .px(px(14.0))
        .py(px(8.0))
        .flex_shrink_0()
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
        .on_press(on_click)
        .child(
            text(label)
                .text_size(px(13.0))
                .font_weight(FontWeight::MEDIUM)
                .text_color(on_surface()),
        )
}

pub(super) fn icon_btn<C: IntoElement>(
    size_pt: f32,
    filled: bool,
    on_click: impl Fn() + 'static,
    content: impl FnOnce() -> C,
) -> impl IntoElement {
    view()
        .w(px(size_pt))
        .h(px(size_pt))
        .flex_shrink_0()
        .rounded_full()
        .bg(if filled { primary() } else { bg_surface_high() })
        .border_1()
        .border_color(AdaptiveColor::TRANSPARENT)
        .items_center()
        .justify_center()
        .cursor_pointer()
        .transition_all()
        .duration(move || effective_duration(MOTION_STATE_MS))
        .ease_out()
        .hover(|s| {
            if filled {
                s.bg(primary_hover()).scale(1.06)
            } else {
                s.bg(bg_surface_high_hover()).border_color(outline_hover())
            }
        })
        .active(|s| s.scale(0.95).opacity(0.82))
        .on_press(on_click)
        .child(content())
}

// ============================================================================
// MEDIA STAGE (Shared Cover ↔ Lyrics crossfade stage for Car & Mobile)
// ============================================================================

#[derive(Debug, Clone, Copy)]
pub(super) struct MediaStageSpec {
    pub cover_size: f32,
    pub cover_radius: f32,
    pub stage_gap: f32,
    pub title_gap: f32,
    pub title_size: f32,
    pub subtitle_size: f32,
    pub stage_duration_ms: f32,
    pub hidden_translate_y: f32,
    pub show_quality: bool,
    pub empty_title: &'static str,
    pub empty_subtitle: &'static str,
    pub lyrics_variant: LyricsVariant,
}

pub(super) fn media_stage(
    store: AppStore,
    show_lyrics: Signal<bool>,
    spec: MediaStageSpec,
) -> impl IntoElement {
    let s_cover = store.clone();
    let s_title = store.clone();
    let s_artist = store.clone();
    let s_play = store.clone();
    let s_lyrics = store;

    view()
        .relative()
        .flex_1()
        .overflow_hidden()
        .child(
            view()
                .absolute()
                .top(px(0.0))
                .bottom(px(0.0))
                .left(px(0.0))
                .right(px(0.0))
                .flex_col()
                .items_center()
                .justify_center()
                .gap(px(spec.stage_gap))
                .origin_center()
                .transition_all()
                .duration(move || effective_duration(spec.stage_duration_ms))
                .ease_bezier(EASE_DECEL.0, EASE_DECEL.1, EASE_DECEL.2, EASE_DECEL.3)
                .opacity(move || if !show_lyrics.get() { 1.0_f32 } else { 0.0_f32 })
                .translate_y(move || {
                    if !show_lyrics.get() {
                        px(0.0)
                    } else {
                        px(spec.hidden_translate_y)
                    }
                })
                .scale(move || if !show_lyrics.get() { 1.0_f32 } else { 0.98_f32 })
                .pointer_events(move || {
                    if !show_lyrics.get() {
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
                        .ease_bezier(EASE_DECEL.0, EASE_DECEL.1, EASE_DECEL.2, EASE_DECEL.3)
                        .scale(move || {
                            if s_play.is_playing.get() {
                                1.0_f32
                            } else {
                                0.94_f32
                            }
                        })
                        .child(cover_art_reactive(
                            move || {
                                s_cover
                                    .current_track()
                                    .map(|t| t.cover.clone())
                                    .unwrap_or_default()
                            },
                            spec.cover_size,
                            spec.cover_radius,
                            None,
                        )),
                )
                .child(
                    view()
                        .flex_col()
                        .items_center()
                        .gap(px(spec.title_gap))
                        .max_w_full()
                        .child(
                            text(move || {
                                let clean = s_title.clean_titles.get();
                                s_title
                                    .current_track()
                                    .map(|t| t.display_title(clean).to_owned())
                                    .unwrap_or_else(|| spec.empty_title.into())
                            })
                            .text_size(px(spec.title_size))
                            .font_weight(FontWeight::BOLD)
                            .text_color(on_surface())
                            .truncate(),
                        )
                        .child(
                            text(move || match s_artist.current_track() {
                                Some(t) if spec.show_quality => {
                                    let q = s_artist.quality_label.get();
                                    if !q.is_empty() {
                                        format!("{}  ·  {}", t.artist, q)
                                    } else {
                                        t.artist.clone()
                                    }
                                }
                                Some(t) => t.artist.clone(),
                                None => spec.empty_subtitle.into(),
                            })
                            .text_size(px(spec.subtitle_size))
                            .text_color(on_surface_variant())
                            .truncate(),
                        ),
                ),
        )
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
                .duration(move || effective_duration(spec.stage_duration_ms))
                .ease_bezier(EASE_DECEL.0, EASE_DECEL.1, EASE_DECEL.2, EASE_DECEL.3)
                .opacity(move || if show_lyrics.get() { 1.0_f32 } else { 0.0_f32 })
                .translate_y(move || {
                    if show_lyrics.get() {
                        px(0.0)
                    } else {
                        px(spec.hidden_translate_y)
                    }
                })
                .scale(move || if show_lyrics.get() { 1.0_f32 } else { 0.98_f32 })
                .pointer_events(move || {
                    if show_lyrics.get() {
                        PointerEvents::Auto
                    } else {
                        PointerEvents::None
                    }
                })
                .child(lyrics_view(s_lyrics, spec.lyrics_variant)),
        )
}

// ============================================================================
// LYRICS VIEW (Shared windowed renderer for Desktop / Driving / Mobile)
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum LyricsVariant {
    /// Windows desktop lyrics drawer (±6 lines, 14/18px).
    Drawer,
    /// BYD Seal 06EV driving stage (±1 line, large high-contrast center line 29px).
    Driving,
    /// Android mobile lyrics page / sheet (±6 lines, 15/20px).
    Mobile,
}

impl LyricsVariant {
    const fn window_radius(self) -> usize {
        match self {
            Self::Drawer | Self::Mobile => 6,
            Self::Driving => 1,
        }
    }

    const fn active_text_size(self) -> f32 {
        match self {
            Self::Drawer => 18.0,
            Self::Driving => 29.0,
            Self::Mobile => 20.0,
        }
    }

    const fn inactive_text_size(self) -> f32 {
        match self {
            Self::Drawer => 14.0,
            Self::Driving => 19.0,
            Self::Mobile => 15.0,
        }
    }

    const fn line_gap(self) -> f32 {
        match self {
            Self::Drawer => 8.0,
            Self::Driving => 14.0,
            Self::Mobile => 10.0,
        }
    }

    const fn show_footer_refresh(self) -> bool {
        !matches!(self, Self::Driving)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct LyricWindowItem {
    index: usize,
    text: String,
    is_active: bool,
}

pub(super) fn lyrics_view(store: AppStore, variant: LyricsVariant) -> impl IntoElement {
    let s_idle = store.clone();
    let s_loading = store.clone();
    let s_not_found = store.clone();
    let s_ready = store.clone();
    let s_err = store.clone();

    let wrap_card = matches!(variant, LyricsVariant::Drawer);
    let root = view()
        .flex_1()
        .flex_col()
        .justify_between()
        .overflow_hidden()
        .gap_2()
        .when(wrap_card, |v| {
            v.px_3()
                .py_4()
                .rounded(px(12.0))
                .bg(bg_surface_container())
                .border_1()
                .border_color(outline_variant())
        })
        .when(!wrap_card, |v| v.px_3().py_2());

    root.child(
        when(
            move || s_idle.lyrics_state.get() == LyricsState::Idle,
            move || render_lyrics_idle(variant),
        )
        .otherwise(move || {
            let sl = s_loading.clone();
            let snf = s_not_found.clone();
            let sr = s_ready.clone();
            let se = s_err.clone();
            when(
                move || sl.lyrics_state.get() == LyricsState::Loading,
                move || render_lyrics_loading(variant),
            )
            .otherwise(move || {
                let sn = snf.clone();
                let sn_body = snf.clone();
                let s_rd = sr.clone();
                let s_rd_body = sr.clone();
                let s_er = se.clone();
                when(
                    move || sn.lyrics_state.get() == LyricsState::NotFound,
                    move || render_lyrics_not_found(sn_body.clone(), variant),
                )
                .otherwise(move || {
                    let sr_check = s_rd.clone();
                    let sr_draw = s_rd_body.clone();
                    let se_draw = s_er.clone();
                    when(
                        move || sr_check.lyrics_state.get() == LyricsState::Ready,
                        move || render_lyrics_ready(sr_draw.clone(), variant),
                    )
                    .otherwise(move || render_lyrics_error(se_draw.clone(), variant))
                })
            })
        }),
    )
}

fn render_lyrics_idle(variant: LyricsVariant) -> impl IntoElement {
    let icon_size = if matches!(variant, LyricsVariant::Driving) {
        42.0
    } else {
        32.0
    };
    let msg = if matches!(variant, LyricsVariant::Driving) {
        "暂无正在播放曲目"
    } else {
        "选择歌曲开始播放"
    };
    view()
        .flex_1()
        .flex_col()
        .items_center()
        .justify_center()
        .gap_3()
        .px_3()
        .child(icon(Icon::Lyrics, icon_size, primary_hsla()))
        .child(
            text(msg)
                .text_size(px(if matches!(variant, LyricsVariant::Driving) {
                    22.0
                } else {
                    14.0
                }))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(primary())
                .text_center(),
        )
}

fn render_lyrics_loading(variant: LyricsVariant) -> impl IntoElement {
    let icon_size = if matches!(variant, LyricsVariant::Driving) {
        42.0
    } else {
        32.0
    };
    view()
        .flex_1()
        .flex_col()
        .items_center()
        .justify_center()
        .gap_3()
        .px_3()
        .child(icon(Icon::Lyrics, icon_size, primary_hsla()))
        .child(
            text("正在获取歌词…")
                .text_size(px(if matches!(variant, LyricsVariant::Driving) {
                    22.0
                } else {
                    15.0
                }))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(primary())
                .text_center(),
        )
}

fn render_lyrics_not_found(store: AppStore, variant: LyricsVariant) -> impl IntoElement {
    let s_title = store.clone();
    let s_retry = store;
    let icon_size = if matches!(variant, LyricsVariant::Driving) {
        42.0
    } else {
        32.0
    };
    let title_size = match variant {
        LyricsVariant::Drawer => 14.0,
        LyricsVariant::Driving => 24.0,
        LyricsVariant::Mobile => 20.0,
    };
    let body_text = match variant {
        LyricsVariant::Drawer => "当前曲目未找到字幕或 LRC 歌词，音频将通过本地缓存低延迟播放。",
        LyricsVariant::Driving => "驾驶安全提示：当前曲目暂无同步歌词",
        LyricsVariant::Mobile => "当前曲目暂无同步歌词",
    };

    view()
        .flex_1()
        .flex_col()
        .items_center()
        .justify_center()
        .gap_3()
        .px_3()
        .child(icon(Icon::Lyrics, icon_size, primary_hsla()))
        .child(
            text(move || match variant {
                LyricsVariant::Drawer => {
                    if let Some(t) = s_title.current_track() {
                        format!("{} 暂无同步歌词", t.bvid)
                    } else {
                        "选择歌曲开始播放".into()
                    }
                }
                LyricsVariant::Driving => {
                    let clean = s_title.clean_titles.get();
                    s_title
                        .current_track()
                        .map(|t| t.display_title(clean).to_owned())
                        .unwrap_or_else(|| "暂无正在播放曲目".into())
                }
                LyricsVariant::Mobile => {
                    let clean = s_title.clean_titles.get();
                    s_title
                        .current_track()
                        .map(|t| t.display_title(clean).to_owned())
                        .unwrap_or_else(|| "暂无歌曲".into())
                }
            })
            .text_size(px(title_size))
            .font_weight(FontWeight::SEMIBOLD)
            .tabular_nums()
            .text_color(primary())
            .text_center()
            .truncate(),
        )
        .child(
            text(body_text)
                .text_size(px(match variant {
                    LyricsVariant::Drawer => 12.0,
                    LyricsVariant::Driving => 17.0,
                    LyricsVariant::Mobile => 14.0,
                }))
                .text_color(on_surface_variant())
                .text_center(),
        )
        .child(secondary_pill_btn(
            move || "重新获取".into(),
            move || s_retry.refresh_lyrics(),
        ))
}

fn render_lyrics_error(store: AppStore, variant: LyricsVariant) -> impl IntoElement {
    let s_msg = store.clone();
    let s_retry = store;
    view()
        .flex_1()
        .flex_col()
        .items_center()
        .justify_center()
        .gap_3()
        .px_3()
        .child(icon(Icon::Lyrics, 32.0, primary_hsla()))
        .child(
            text("获取歌词失败")
                .text_size(px(if matches!(variant, LyricsVariant::Driving) {
                    22.0
                } else {
                    15.0
                }))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(primary())
                .text_center(),
        )
        .child(
            text(move || match s_msg.lyrics_state.get() {
                LyricsState::Error(msg) => msg,
                _ => String::new(),
            })
            .text_size(px(12.0))
            .text_color(on_surface_variant())
            .text_center(),
        )
        .child(secondary_pill_btn(
            move || "重新获取".into(),
            move || s_retry.refresh_lyrics(),
        ))
}

fn render_lyrics_ready(store: AppStore, variant: LyricsVariant) -> impl IntoElement {
    let s_synced = store.clone();
    let s_sync_body = store.clone();
    let s_plain_body = store.clone();
    let s_src = store.clone();
    let s_ref = store;

    view()
        .flex_1()
        .flex_col()
        .justify_between()
        .gap_2()
        .overflow_hidden()
        .child(
            when(
                move || s_synced.lyrics.get().is_some_and(|l| l.synced),
                move || render_synced_lyrics_window(s_sync_body.clone(), variant),
            )
            .otherwise(move || render_plain_lyrics(s_plain_body.clone(), variant)),
        )
        .child(
            // Source attribution footer
            view()
                .flex_row()
                .items_center()
                .justify_between()
                .pt(px(6.0))
                .border_t_1()
                .border_color(outline_variant())
                .child(
                    text(move || match s_src.lyrics.get() {
                        Some(l) if l.synced => format!("来源：{}", lyric_source_label(&l.source)),
                        Some(l) => format!("来源：{} · 纯文本", lyric_source_label(&l.source)),
                        None => String::new(),
                    })
                    .text_size(px(match variant {
                        LyricsVariant::Drawer => 11.0,
                        LyricsVariant::Driving => 13.0,
                        LyricsVariant::Mobile => 12.0,
                    }))
                    .text_color(on_surface_variant()),
                )
                .child(if variant.show_footer_refresh() {
                    let sr = s_ref.clone();
                    view()
                        .px(px(8.0))
                        .py(px(3.0))
                        .rounded_full()
                        .cursor_pointer()
                        .transition()
                        .hover(|s| s.bg(bg_surface_high_hover()))
                        .active(|s| s.opacity(0.65))
                        .on_press(move || sr.refresh_lyrics())
                        .child(
                            text("重新获取")
                                .text_size(px(11.0))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(primary()),
                        )
                        .into_element()
                } else {
                    view().into_element()
                }),
        )
}

fn render_synced_lyrics_window(store: AppStore, variant: LyricsVariant) -> impl IntoElement {
    let s_win = store.clone();
    let s_seek = store;
    let radius = variant.window_radius();
    let is_driving = matches!(variant, LyricsVariant::Driving);

    let items_fn = move || {
        let Some(lyrics) = s_win.lyrics.get() else {
            return Vec::new();
        };
        if lyrics.lines.is_empty() {
            return Vec::new();
        }
        let active_idx = s_win.active_lyric_index.get();
        let (start, end) = match active_idx {
            Some(cur) => (
                cur.saturating_sub(radius),
                (cur + radius + 1).min(lyrics.lines.len()),
            ),
            None => {
                if is_driving {
                    (0, 2.min(lyrics.lines.len()))
                } else {
                    (0, (radius + 1).min(lyrics.lines.len()))
                }
            }
        };

        (start..end)
            .map(|idx| LyricWindowItem {
                index: idx,
                text: lyrics.lines[idx].text.clone(),
                is_active: active_idx == Some(idx),
            })
            .collect::<Vec<_>>()
    };

    let s_intro = s_seek.clone();

    view()
        .flex_1()
        .flex_col()
        .justify_center()
        .gap(px(variant.line_gap()))
        .overflow_hidden()
        .child(when(
            move || is_driving && s_intro.current_lyric_index().is_none(),
            move || {
                text("♪")
                    .text_size(px(variant.active_text_size()))
                    .font_weight(FontWeight::BOLD)
                    .text_color(primary())
                    .text_center()
            },
        ))
        .child(each(
            items_fn,
            |item: &LyricWindowItem| (item.index, item.is_active),
            move |item_sig, _idx_sig| {
                let s_clk = s_seek.clone();
                let is_active = item_sig.get_untracked().is_active;
                let font_size = if is_active {
                    variant.active_text_size()
                } else {
                    variant.inactive_text_size()
                };
                let weight = if is_active {
                    FontWeight::BOLD
                } else {
                    FontWeight::NORMAL
                };
                let color = if is_active {
                    primary()
                } else {
                    on_surface_variant()
                };
                let line_h = (font_size * 1.38).round();

                view()
                    .px(px(if is_driving { 12.0 } else { 8.0 }))
                    .py(px(if is_driving { 8.0 } else { 5.0 }))
                    .rounded(px(8.0))
                    .opacity(if is_active {
                        1.0
                    } else if is_driving {
                        0.68
                    } else {
                        0.82
                    })
                    .cursor_pointer()
                    .transition()
                    .hover(|s| s.bg(bg_surface_hover()))
                    .active(|s| s.opacity(0.6))
                    .on_press(move || {
                        let idx = item_sig.get_untracked().index;
                        s_clk.seek_to_lyric(idx);
                    })
                    .child(
                        text(move || item_sig.get().text)
                            .text_size(px(font_size))
                            .line_height(px(line_h))
                            .font_weight(weight)
                            .text_color(color)
                            .text_center(),
                    )
            },
        ))
}

fn render_plain_lyrics(store: AppStore, variant: LyricsVariant) -> impl IntoElement {
    let s_lines = store;
    let text_size = match variant {
        LyricsVariant::Drawer => 13.5,
        LyricsVariant::Driving => 20.0,
        LyricsVariant::Mobile => 15.0,
    };

    view()
        .flex_1()
        .flex_col()
        .gap_2()
        .overflow_hidden()
        .child(
            text("纯文本歌词 · 暂不支持自动滚动")
                .text_size(px(11.0))
                .text_color(on_surface_variant())
                .text_center(),
        )
        .child(
            scroll().flex_1().child(
                view()
                    .flex_col()
                    .gap(px(if matches!(variant, LyricsVariant::Driving) {
                        10.0
                    } else {
                        6.0
                    }))
                    .px_2()
                    .py_1()
                    .child(each(
                        move || {
                            s_lines
                                .lyrics
                                .get()
                                .map(|l| {
                                    l.lines
                                        .iter()
                                        .enumerate()
                                        .map(|(i, line)| (i, line.text.clone()))
                                        .collect::<Vec<_>>()
                                })
                                .unwrap_or_default()
                        },
                        |(i, _): &(usize, String)| *i,
                        move |item_sig, _idx_sig| {
                            text(move || item_sig.get().1)
                                .text_size(px(text_size))
                                .line_height(px((text_size * 1.45).round()))
                                .text_color(on_surface())
                                .text_center()
                        },
                    )),
            ),
        )
}
