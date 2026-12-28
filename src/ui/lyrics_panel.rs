//! Shared Tactical Cyber-HUD lyrics renderer across Desktop, Car, and Mobile shells.

use nsh_base::{button, toggle};
use nsh_core::prelude::*;

use crate::format::lyric_source_label;
use crate::icons::{Icon, icon};
use crate::store::{AppStore, LyricsState};
use crate::theme_tokens::{
    FONT_MONO_STACK, MOTION_STATE_MS, RADIUS_DEFAULT, RADIUS_SM, bg_surface_card,
    bg_surface_card_hover, bg_surface_selected, effective_duration, glow_press_ring, on_surface,
    on_surface_hud, on_surface_variant, outline, outline_bright, primary, primary_border_soft,
    primary_hsla, primary_tint_bg,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum LyricsVariant {
    /// Desktop pure lyrics column: top/bottom linear mask fade, cyan active line, click-to-seek.
    Immersive,
    /// Car HUD persistent 1–2 line high-contrast clickable card (zero loop animations).
    CarCompact,
    /// Car right-pane large-type sunlight-legible lyrics view (click line to seek).
    CarDriving,
    /// Mobile fullscreen player 2–3 line preview card with "全屏歌词" expand trigger.
    MobilePreview,
    /// Mobile fullscreen scrollable lyrics view.
    MobileFullscreen,
}

impl LyricsVariant {
    const fn is_preview(self) -> bool {
        matches!(self, Self::MobilePreview)
    }

    const fn is_immersive(self) -> bool {
        matches!(self, Self::Immersive)
    }

    const fn is_car_driving(self) -> bool {
        matches!(self, Self::CarDriving)
    }

    const fn window_radius(self) -> usize {
        match self {
            Self::Immersive => 6,
            Self::CarDriving => 3,
            Self::CarCompact | Self::MobilePreview => 1,
            Self::MobileFullscreen => 64,
        }
    }

    const fn active_text_size(self) -> f32 {
        match self {
            Self::Immersive => 18.0,
            Self::CarCompact => 16.0,
            Self::CarDriving => 28.0,
            Self::MobilePreview => 15.0,
            Self::MobileFullscreen => 20.0,
        }
    }

    const fn inactive_text_size(self) -> f32 {
        match self {
            Self::Immersive | Self::CarCompact => 14.0,
            Self::CarDriving => 18.0,
            Self::MobilePreview => 13.0,
            Self::MobileFullscreen => 15.0,
        }
    }

    const fn line_gap(self) -> f32 {
        match self {
            Self::Immersive => 8.0,
            Self::CarCompact | Self::MobilePreview => 4.0,
            Self::CarDriving => 14.0,
            Self::MobileFullscreen => 10.0,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct LyricWindowItem {
    index: usize,
    text: String,
    is_active: bool,
}

pub(super) fn lyrics_view(store: AppStore, variant: LyricsVariant) -> impl IntoElement {
    if matches!(variant, LyricsVariant::CarCompact) {
        return render_car_compact_card(store).into_element();
    }

    let (s_idle, s_load, s_nf, s_ready, s_err, s_tog) =
        (store.clone(), store.clone(), store.clone(), store.clone(), store.clone(), store);
    let is_preview = variant.is_preview();

    view()
        .flex_col().overflow_hidden().gap_2()
        .when(!is_preview, |v| v.flex_1().justify_between().px_3().py_2())
        .when(is_preview, |v| {
            v.w_full().px(px(14.0)).py(px(10.0)).rounded(px(RADIUS_DEFAULT))
                .bg(bg_surface_card()).border_1().border_color(outline())
        })
        .when(is_preview, move |v| v.child(preview_header(s_tog.clone())))
        .child(
            when(
                move || s_idle.lyrics_state.get() == LyricsState::Idle,
                move || status_box(is_preview, "选择歌曲开始播放", None::<String>, None),
            )
            .otherwise(move || {
                let (sl, snf, sr, se) = (s_load.clone(), s_nf.clone(), s_ready.clone(), s_err.clone());
                when(
                    move || sl.lyrics_state.get() == LyricsState::Loading,
                    move || status_box(is_preview, "正在获取歌词…", None::<String>, None),
                )
                .otherwise(move || {
                    let (sn, sn_b, s_rd, s_rd_b, s_er) =
                        (snf.clone(), snf.clone(), sr.clone(), sr.clone(), se.clone());
                    when(
                        move || sn.lyrics_state.get() == LyricsState::NotFound,
                        move || render_lyrics_not_found(sn_b.clone(), variant),
                    )
                    .otherwise(move || {
                        let (sr_chk, sr_draw, se_draw) = (s_rd.clone(), s_rd_b.clone(), s_er.clone());
                        when(
                            move || sr_chk.lyrics_state.get() == LyricsState::Ready,
                            move || render_lyrics_ready(sr_draw.clone(), variant),
                        )
                        .otherwise(move || render_lyrics_error(se_draw.clone(), is_preview))
                    })
                })
            }),
        )
        .into_element()
}

fn preview_header(store: AppStore) -> impl IntoElement {
    view()
        .flex_row().items_center().justify_between().pb(px(4.0)).border_b_1().border_color(outline())
        .child(
            text("LYRICS // 实时歌词").font_family(FONT_MONO_STACK).tabular_nums()
                .text_size(px(10.5)).font_weight(FontWeight::BOLD).text_color(on_surface_variant()),
        )
        .child(
            button()
                .accessibility_label("全屏歌词")
                .flex_row().items_center().gap(px(4.0)).px(px(8.0)).py(px(3.0))
                .rounded(px(RADIUS_SM)).bg(primary_tint_bg()).border_1().border_color(primary_border_soft())
                .cursor_pointer().transition_all().duration(move || effective_duration(MOTION_STATE_MS)).ease_out()
                .hover(|s| s.border_color(primary())).active(|s| s.scale(0.96))
                .on_press(move || store.ui.toggle_mobile_lyrics())
                .child(icon(Icon::OpenInFull, 12.0, primary_hsla()))
                .child(text("全屏歌词").text_size(px(11.0)).font_weight(FontWeight::SEMIBOLD).text_color(primary())),
        )
}

fn render_car_compact_card(store: AppStore) -> impl IntoElement {
    let (s_state, s_line1, s_line2, s_open, s_tog) = (
        store.clone(),
        store.clone(),
        store.clone(),
        store.clone(),
        store,
    );

    let primary_line = move || match s_state.lyrics_state.get() {
        LyricsState::Idle => "暂无正在播放曲目".to_owned(),
        LyricsState::Loading => "正在同步歌词…".to_owned(),
        LyricsState::NotFound => "当前曲目暂无同步歌词".to_owned(),
        LyricsState::Error(_) => "歌词暂不可用".to_owned(),
        LyricsState::Ready => {
            let Some(lyrics) = s_line1.lyrics.get() else { return "当前曲目暂无同步歌词".to_owned(); };
            if lyrics.lines.is_empty() { return "当前曲目暂无同步歌词".to_owned(); }
            if !lyrics.synced {
                return lyrics.lines.first().map(|l| l.text.clone()).unwrap_or_default();
            }
            match s_line1.active_lyric_index.get() {
                Some(idx) => lyrics.lines.get(idx).map(|l| l.text.clone()).unwrap_or_default(),
                None => lyrics.lines.first().map(|l| format!("♪  {}", l.text)).unwrap_or_else(|| "♪".into()),
            }
        }
    };

    let secondary_line = move || match s_line2.lyrics_state.get() {
        LyricsState::Ready => {
            let Some(lyrics) = s_line2.lyrics.get() else { return String::new(); };
            let next_idx = if lyrics.synced { s_line2.active_lyric_index.get().map_or(1, |i| i + 1) } else { 1 };
            lyrics.lines.get(next_idx).map(|l| l.text.clone()).unwrap_or_default()
        }
        LyricsState::NotFound => "安全驾驶 · 点击切换右侧大字歌词视图".to_owned(),
        _ => String::new(),
    };
    let s_has_sub = secondary_line;

    toggle()
        .pressed(move || s_open.ui.show_driving_lyrics.get())
        .accessibility_label("切换右侧大字歌词视图")
        .relative()
        .w_full()
        .min_h(px(64.0))
        .px(px(14.0))
        .py(px(10.0))
        .rounded(px(RADIUS_DEFAULT))
        .bg(bg_surface_card())
        .border_1()
        .border_color(outline_bright())
        .flex_col()
        .justify_center()
        .gap(px(4.0))
        .cursor_pointer()
        .transition_all()
        .duration(move || effective_duration(MOTION_STATE_MS))
        .ease_out()
        .hover(|s| s.border_color(primary()))
        .aria_pressed(|s| s.bg(bg_surface_selected()).border_color(primary()))
        .active(|s| s.scale(0.95).border_color(primary()).shadow(glow_press_ring()))
        .on_change(move |next: &bool| {
            if *next != s_tog.ui.show_driving_lyrics.get_untracked() {
                s_tog.ui.toggle_driving_lyrics();
            }
        })
        .child(
            view()
                .absolute()
                .top(px(8.0))
                .right(px(10.0))
                .pointer_events(PointerEvents::None)
                .child(icon(Icon::Lyrics, 15.0, primary_hsla())),
        )
        .child(
            text(primary_line)
                .pr(px(22.0))
                .text_size(px(16.0))
                .font_weight(FontWeight::BOLD)
                .text_color(primary())
                .text_center()
                .truncate(),
        )
        .child(when(
            move || !s_has_sub().is_empty(),
            move || {
                text(secondary_line)
                    .pr(px(22.0))
                    .text_size(px(14.0))
                    .text_color(on_surface_hud())
                    .text_center()
                    .truncate()
            },
        ))
}

fn status_box(
    is_preview: bool,
    headline: impl IntoReactive<SharedString> + 'static,
    subline: Option<impl IntoReactive<SharedString> + 'static>,
    retry: Option<AppStore>,
) -> impl IntoElement {
    view()
        .when(!is_preview, |v| v.flex_1())
        .when(is_preview, |v| v.py(px(10.0)))
        .flex_col().items_center().justify_center().gap_2().px_3()
        .when(!is_preview, |v| v.child(icon(Icon::Lyrics, 28.0, primary_hsla())))
        .child(
            text(headline).text_size(px(if is_preview { 13.5 } else { 15.0 })).font_weight(FontWeight::SEMIBOLD)
                .font_family(FONT_MONO_STACK).tabular_nums().text_color(primary()).text_center().truncate(),
        )
        .when_some(subline, |v, sub| {
            v.child(text(sub).text_size(px(12.0)).text_color(on_surface_variant()).text_center())
        })
        .when_some(retry, |v, st| v.child(retry_lyrics_btn(st)))
}

fn render_lyrics_not_found(store: AppStore, variant: LyricsVariant) -> impl IntoElement {
    let is_preview = variant.is_preview();
    let s_title = store.clone();
    let body = if variant.is_immersive() {
        "当前曲目未找到字幕或 LRC 歌词，音频将通过本地缓存低延迟播放。"
    } else {
        "当前曲目暂无同步歌词"
    };
    let headline = move || {
        if variant.is_immersive() {
            s_title.current_track().map(|t| format!("{} 暂无同步歌词", t.bvid)).unwrap_or_else(|| "选择歌曲开始播放".into())
        } else {
            let clean = s_title.clean_titles.get();
            s_title.current_track().map(|t| t.display_title(clean).to_owned()).unwrap_or_else(|| "暂无歌曲".into())
        }
    };
    status_box(is_preview, headline, Some(body), (!is_preview).then_some(store))
}

fn render_lyrics_error(store: AppStore, is_preview: bool) -> impl IntoElement {
    let s_msg = store.clone();
    let sub = (!is_preview).then_some(move || match s_msg.lyrics_state.get() {
        LyricsState::Error(msg) => msg,
        _ => String::new(),
    });
    status_box(is_preview, "获取歌词失败", sub, (!is_preview).then_some(store))
}

fn retry_lyrics_btn(store: AppStore) -> impl IntoElement {
    button()
        .accessibility_label("重新获取歌词")
        .px(px(12.0)).py(px(6.0)).rounded(px(RADIUS_DEFAULT))
        .bg(bg_surface_card()).border_1().border_color(outline())
        .cursor_pointer().transition_all().duration(move || effective_duration(MOTION_STATE_MS)).ease_out()
        .hover(|s| s.bg(bg_surface_card_hover()).border_color(primary())).active(|s| s.scale(0.96))
        .on_press(move || store.refresh_lyrics())
        .child(text("重新获取").text_size(px(12.0)).font_weight(FontWeight::MEDIUM).text_color(on_surface()))
}

fn render_lyrics_ready(store: AppStore, variant: LyricsVariant) -> impl IntoElement {
    let is_preview = variant.is_preview();
    let (s_synced, s_sync_body, s_plain_body, s_src, s_ref) =
        (store.clone(), store.clone(), store.clone(), store.clone(), store);

    view()
        .when(!is_preview, |v| v.flex_1())
        .flex_col().justify_between().gap_2().overflow_hidden()
        .child(
            when(
                move || s_synced.lyrics.with(|l| l.as_ref().is_some_and(|x| x.synced)),
                move || render_synced_lyrics_body(s_sync_body.clone(), variant),
            )
            .otherwise(move || render_plain_lyrics(s_plain_body.clone(), variant)),
        )
        .when(!is_preview, |v| {
            v.child(
                view()
                    .flex_row().items_center().justify_between().pt(px(6.0)).border_t_1().border_color(outline())
                    .child(
                        text(move || {
                            s_src.lyrics.with(|lyrics| match lyrics.as_deref() {
                                Some(l) if l.synced => {
                                    format!("SRC // {}", lyric_source_label(&l.source))
                                }
                                Some(l) => {
                                    format!("SRC // {} · 纯文本", lyric_source_label(&l.source))
                                }
                                None => String::new(),
                            })
                        })
                        .font_family(FONT_MONO_STACK).tabular_nums().text_size(px(11.0)).text_color(on_surface_variant()),
                    )
                    .child(
                        button()
                            .accessibility_label("重新获取歌词")
                            .px(px(8.0)).py(px(3.0)).rounded(px(RADIUS_SM))
                            .bg(bg_surface_card()).border_1().border_color(outline())
                            .cursor_pointer().transition_all().duration(move || effective_duration(MOTION_STATE_MS)).ease_out()
                            .hover(|s| s.border_color(primary())).active(|s| s.scale(0.96))
                            .on_press(move || s_ref.refresh_lyrics())
                            .child(text("重新获取").text_size(px(11.0)).font_weight(FontWeight::MEDIUM).text_color(primary())),
                    ),
            )
        })
}

fn render_synced_lyrics_body(store: AppStore, variant: LyricsVariant) -> impl IntoElement {
    let (s_win, s_seek) = (store.clone(), store);
    let radius = variant.window_radius();
    let is_preview = variant.is_preview();
    let is_fullscreen = matches!(variant, LyricsVariant::MobileFullscreen);

    let items_fn = move || {
        let Some(lyrics) = s_win.lyrics.get() else { return Vec::new(); };
        if lyrics.lines.is_empty() { return Vec::new(); }
        let active_idx = s_win.active_lyric_index.get();
        let (start, end) = if is_fullscreen {
            (0, lyrics.lines.len())
        } else {
            match active_idx {
                Some(cur) => (cur.saturating_sub(radius), (cur + radius + 1).min(lyrics.lines.len())),
                None => (0, if is_preview { 3 } else { radius + 1 }.min(lyrics.lines.len())),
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

    let list_col = view()
        .flex_col()
        .when(!is_fullscreen, |v| v.justify_center())
        .gap(px(variant.line_gap()))
        .child(each(
            items_fn,
            |item: &LyricWindowItem| (item.index, item.is_active),
            move |item_sig, _| {
                let s_clk = s_seek.clone();
                let is_active = item_sig.get_untracked().is_active;
                let is_car = variant.is_car_driving();
                let font_size = if is_active { variant.active_text_size() } else { variant.inactive_text_size() };
                let inactive_color = if is_car { on_surface_hud() } else { on_surface_variant() };
                let pad_x = if is_car { 16.0 } else { 8.0 };
                let pad_y = if is_car { 10.0 } else if is_preview { 2.0 } else { 5.0 };
                view()
                    .px(px(pad_x)).py(px(pad_y)).rounded(px(RADIUS_DEFAULT))
                    .opacity(if is_active { 1.0 } else if is_car { 0.92 } else { 0.82 })
                    .cursor_pointer().transition_all().duration(move || effective_duration(MOTION_STATE_MS)).ease_out()
                    .hover(|s| s.bg(bg_surface_card()))
                    .active(move |s| {
                        if is_car {
                            s.scale(0.98).bg(bg_surface_selected())
                        } else {
                            s.opacity(0.6)
                        }
                    })
                    .on_press(move || s_clk.seek_to_lyric(item_sig.get_untracked().index))
                    .child(
                        text(move || item_sig.get().text)
                            .text_size(px(font_size)).line_height(px((font_size * 1.38).round()))
                            .font_weight(if is_active {
                                FontWeight::BOLD
                            } else if is_car {
                                FontWeight::MEDIUM
                            } else {
                                FontWeight::NORMAL
                            })
                            .text_color(if is_active { primary() } else { inactive_color })
                            .text_center().when(is_preview, |t| t.truncate()),
                    )
            },
        ));

    if is_fullscreen {
        return scroll().flex_1().child(list_col.py(px(8.0))).into_element();
    }

    let container = view().when(!is_preview, |v| v.flex_1()).flex_col().justify_center().overflow_hidden().child(list_col);
    apply_immersive_mask(container, variant.is_immersive()).into_element()
}

fn render_plain_lyrics(store: AppStore, variant: LyricsVariant) -> impl IntoElement {
    let is_preview = variant.is_preview();
    let is_car = variant.is_car_driving();
    let text_size = variant.inactive_text_size();
    let body = view()
        .flex_col()
        .gap(px(if is_car { 12.0 } else { 5.0 }))
        .px_2()
        .py_1()
        .child(each(
            move || {
                store
                    .lyrics
                    .get()
                    .map(|l| {
                        let take_n = if is_preview { 3 } else { l.lines.len() };
                        l.lines.iter().enumerate().take(take_n).map(|(i, line)| (i, line.text.clone())).collect::<Vec<_>>()
                    })
                    .unwrap_or_default()
            },
            |(i, _): &(usize, String)| *i,
            move |item_sig, _| {
                text(move || item_sig.get().1)
                    .text_size(px(text_size)).line_height(px((text_size * 1.45).round()))
                    .text_color(if is_car { on_surface_hud() } else { on_surface() })
                    .text_center().when(is_preview, |t| t.truncate())
            },
        ));

    if is_preview {
        return body.into_element();
    }

    let scroller = scroll().flex_1().child(body);
    view()
        .flex_1().flex_col().gap_2().overflow_hidden()
        .child(
            text("纯文本歌词 · 暂不支持自动滚动")
                .font_family(FONT_MONO_STACK).text_size(px(11.0)).text_color(on_surface_variant()).text_center(),
        )
        .child(apply_immersive_mask(scroller, variant.is_immersive()))
        .into_element()
}

fn apply_immersive_mask<E: Styled + IntoElement>(el: E, enabled: bool) -> AnyElement {
    if enabled {
        el.mask_linear(
            deg(180.0),
            [
                (transparent_black(), percentage(0.0)),
                (black(), percentage(0.18)),
                (black(), percentage(0.82)),
                (transparent_black(), percentage(1.0)),
            ],
        )
        .into_element()
    } else {
        el.into_element()
    }
}
