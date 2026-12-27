//! BYD Seal 06EV 12.8" DiLink 100 car driving HUD:
//! 38% / 62% split, persistent 1–2 line lyrics, ≥46px/62px anti-mistouch controls,
//! explicit 32px bottom safe area, zero loop animations, zero text inputs.

use nsh_base::{button, toolbar};
use nsh_core::prelude::*;

use crate::format::{format_duration, play_mode_label};
use crate::icons::{Icon, icon, icon_reactive};
use crate::layout::{CAR_BOTTOM_SAFE_AREA, ResolvedLayout};
use crate::store::AppStore;
use crate::theme_tokens::{
    CHAMFER_LG, CHAMFER_SM, FONT_MONO_STACK, HudBadgeCorner, MOTION_STATE_MS, RADIUS_DEFAULT,
    RADIUS_SM, bg_surface, bg_surface_card, bg_surface_card_hover, bg_surface_panel,
    effective_duration, glow_press_ring, glow_primary, hud_cover_frame, on_primary,
    on_primary_hsla, on_surface, on_surface_hsla, on_surface_hud, on_surface_hud_hsla,
    outline_bright, primary, primary_hover, primary_hsla,
};

use super::components::{
    CyberBadgeTone, ProgressSliderVariant, cyber_badge, cyber_progress_slider,
};
use super::lyrics_panel::{LyricsVariant, lyrics_view};
use super::folders::render_horizontal_folder_pills;
use super::play_mode_icon;
use super::tracks::render_track_list;

pub(super) fn render_car_layout(store: AppStore) -> impl IntoElement {
    let s_back = store.clone();
    on_back_press(move || {
        if s_back.ui.show_driving_lyrics.get_untracked() {
            s_back.ui.close_driving_lyrics();
            true
        } else {
            false
        }
    });

    view()
        .flex_1().flex_row().overflow_hidden().bg(bg_surface())
        .px(px(24.0)).pt(px(18.0)).pb_safe_area_plus(px(CAR_BOTTOM_SAFE_AREA)).gap(px(20.0))
        .child(render_car_hud_panel(store.clone()))
        .child(render_car_right_panel(store))
}

fn render_car_hud_panel(store: AppStore) -> impl IntoElement {
    view()
        .flex_grow(38.0).basis(px(0.0)).flex_col().justify_between().overflow_hidden()
        .px(px(22.0)).pt(px(18.0)).pb(px(CAR_BOTTOM_SAFE_AREA)).gap(px(10.0))
        .rounded(px(RADIUS_DEFAULT)).bg(bg_surface_panel()).border_1().border_color(outline_bright())
        .child(
            view().flex_row().items_center().justify_between()
                .child(text("正在驾驶播放").text_size(px(15.0)).font_weight(FontWeight::BOLD).text_color(primary()))
                .child(cyber_badge(|| "HUD // DRIVE".into(), CyberBadgeTone::Secondary)),
        )
        .child(render_hud_track_stage(store.clone()))
        .child(lyrics_view(store.clone(), LyricsVariant::CarCompact))
        .child(render_hud_aux_toolbar(store.clone()))
        .child(render_hud_progress_block(store.clone()))
        .child(render_hud_transport_toolbar(store))
}

fn render_hud_track_stage(store: AppStore) -> impl IntoElement {
    let (s_cover, s_qual, s_title, s_artist) = (store.clone(), store.clone(), store.clone(), store);

    view()
        .w_full().flex_col().items_center().gap(px(10.0))
        .child(hud_cover_frame(
            move || s_cover.current_track().map(|t| t.cover.clone()).unwrap_or_default(),
            156.0,
            RADIUS_SM,
            outline_bright(),
            Some((HudBadgeCorner::TopRight, Box::new(move || s_qual.quality_label.get()))),
            false,
        ))
        .child(
            view().w_full().flex_col().items_center().gap(px(4.0)).overflow_hidden()
                .child(
                    text(move || {
                        let clean = s_title.clean_titles.get();
                        s_title.current_track().map(|t| t.display_title(clean).to_owned()).unwrap_or_else(|| "尚未开始播放".into())
                    })
                    .max_w_full().text_size(px(26.0)).font_weight(FontWeight::BOLD).text_color(on_surface()).truncate(),
                )
                .child(
                    text(move || s_artist.current_track().map(|t| t.artist.clone()).unwrap_or_else(|| "点击右侧歌单开始播放".into()))
                        .max_w_full().text_size(px(16.0)).text_color(on_surface_hud()).truncate(),
                ),
        )
}

fn render_hud_aux_toolbar(store: AppStore) -> impl IntoElement {
    let (s_rw, s_mode, s_mode_ico, s_mode_lbl, s_ff) =
        (store.clone(), store.clone(), store.clone(), store.clone(), store);

    toolbar()
        .accessibility_label("驾驶辅助控制")
        .w_full().items_center().justify_center().gap(px(10.0))
        .child(car_seek_button("快退 15 秒", Icon::FastRewind, "-15s", move || s_rw.seek_relative(-15)))
        .child(car_aux_button("切换播放模式", 0.0, 16.0, move || s_mode.cycle_play_mode(), move || {
            view()
                .flex_row().items_center().gap(px(8.0))
                .child(icon_reactive(move || play_mode_icon(s_mode_ico.play_mode.get()), 20.0, primary_hsla))
                .child(
                    text(move || play_mode_label(s_mode_lbl.play_mode.get()))
                        .font_family(FONT_MONO_STACK).tabular_nums()
                        .text_size(px(14.0)).font_weight(FontWeight::SEMIBOLD).text_color(on_surface()),
                )
        }))
        .child(car_seek_button("快进 15 秒", Icon::FastForward, "+15s", move || s_ff.seek_relative(15)))
}

fn car_seek_button(
    a11y_label: &'static str,
    ico: Icon,
    label: &'static str,
    on_click: impl Fn() + 'static,
) -> impl IntoElement {
    car_aux_button(a11y_label, 56.0, 12.0, on_click, move || {
        view()
            .flex_row().items_center().gap(px(4.0))
            .child(icon(ico, 20.0, on_surface_hud_hsla()))
            .child(
                text(label).font_family(FONT_MONO_STACK).tabular_nums()
                    .text_size(px(13.5)).font_weight(FontWeight::BOLD).text_color(on_surface_hud()),
            )
    })
}

fn car_aux_button<C: IntoElement>(
    a11y_label: &'static str,
    min_w_pt: f32,
    px_pt: f32,
    on_click: impl Fn() + 'static,
    content: impl FnOnce() -> C,
) -> impl IntoElement {
    button()
        .accessibility_label(a11y_label)
        .when(min_w_pt > 0.0, |b| b.min_w(px(min_w_pt)))
        .h(px(46.0)).px(px(px_pt)).flex_row().items_center().justify_center()
        .rounded(px(RADIUS_DEFAULT)).bg(bg_surface_card()).border_1().border_color(outline_bright())
        .cursor_pointer().transition_all().duration(move || effective_duration(MOTION_STATE_MS)).ease_out()
        .hover(|s| s.bg(bg_surface_card_hover()).border_color(primary()))
        .active(|s| s.scale(0.95).border_color(primary()).shadow(glow_press_ring()))
        .on_press(on_click)
        .child(content())
}

fn render_hud_progress_block(store: AppStore) -> impl IntoElement {
    let (s_pos, s_dur) = (store.clone(), store.clone());

    view()
        .w_full().flex_col().gap(px(4.0))
        .child(cyber_progress_slider(store, ProgressSliderVariant::CarHud))
        .child(
            view().flex_row().items_center().justify_between()
                .child(
                    text(move || format_duration(s_pos.effective_position_secs()))
                        .font_family(FONT_MONO_STACK).tabular_nums()
                        .text_size(px(15.0)).font_weight(FontWeight::SEMIBOLD).text_color(primary()),
                )
                .child(
                    text(move || format_duration(s_dur.duration_secs.get()))
                        .font_family(FONT_MONO_STACK).tabular_nums()
                        .text_size(px(15.0)).font_weight(FontWeight::SEMIBOLD).text_color(on_surface_hud()),
                ),
        )
}

fn render_hud_transport_toolbar(store: AppStore) -> impl IntoElement {
    let (s_prev, s_play, s_play_ico, s_play_lbl, s_next) =
        (store.clone(), store.clone(), store.clone(), store.clone(), store);

    toolbar()
        .accessibility_label("驾驶播控")
        .w_full().items_center().gap(px(12.0)).pb(px(8.0))
        .child(car_skip_button("上一首", Icon::SkipPrevious, move || s_prev.prev_track()))
        .child(
            view()
                .flex_1().shadow(glow_primary())
                .transition_all().duration(move || effective_duration(MOTION_STATE_MS)).ease_out()
                .hover(|s| s.shadow(glow_press_ring()))
                .child(
                    button()
                        .accessibility_label("播放或暂停")
                        .w_full().h(px(62.0)).flex_row().items_center().justify_center().gap(px(10.0))
                        .clip_path(CHAMFER_LG).bg(primary()).cursor_pointer()
                        .transition_all().duration(move || effective_duration(MOTION_STATE_MS)).ease_out()
                        .hover(|s| s.bg(primary_hover()))
                        .active(|s| s.scale(0.95))
                        .on_press(move || s_play.toggle_play_pause())
                        .child(icon_reactive(
                            move || if s_play_ico.is_playing.get() { Icon::Pause } else { Icon::PlayArrow },
                            34.0,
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
                            .text_size(px(20.0)).font_weight(FontWeight::BOLD).text_color(on_primary()),
                        ),
                ),
        )
        .child(car_skip_button("下一首", Icon::SkipNext, move || s_next.next_track(false)))
}

fn car_skip_button(
    a11y_label: &'static str,
    ico: Icon,
    on_click: impl Fn() + 'static,
) -> impl IntoElement {
    button()
        .accessibility_label(a11y_label)
        .w(px(76.0)).h(px(62.0)).clip_path(CHAMFER_SM)
        .bg(bg_surface_card()).border_1().border_color(outline_bright())
        .items_center().justify_center().cursor_pointer()
        .transition_all().duration(move || effective_duration(MOTION_STATE_MS)).ease_out()
        .hover(|s| s.bg(bg_surface_card_hover()).border_color(primary()))
        .active(|s| s.scale(0.95).border_color(primary()).shadow(glow_press_ring()))
        .on_press(on_click)
        .child(icon(ico, 32.0, on_surface_hsla()))
}

fn render_car_right_panel(store: AppStore) -> impl IntoElement {
    let s_chk = store.clone();
    let s_lyr = store.clone();
    let s_list = store;

    view()
        .flex_grow(62.0)
        .basis(px(0.0))
        .flex_col()
        .overflow_hidden()
        .p(px(20.0))
        .gap(px(14.0))
        .rounded(px(RADIUS_DEFAULT))
        .bg(bg_surface_panel())
        .border_1()
        .border_color(outline_bright())
        .child(
            when(
                move || s_chk.ui.show_driving_lyrics.get(),
                move || render_car_driving_lyrics_view(s_lyr.clone()),
            )
            .otherwise(move || {
                view()
                    .flex_1()
                    .flex_col()
                    .overflow_hidden()
                    .gap(px(14.0))
                    .child(render_horizontal_folder_pills(s_list.clone(), true))
                    .child(scroll().flex_1().child(render_track_list(s_list.clone(), ResolvedLayout::Car)))
            }),
        )
}

fn render_car_driving_lyrics_view(store: AppStore) -> impl IntoElement {
    let s_back = store.clone();
    view()
        .flex_1()
        .flex_col()
        .overflow_hidden()
        .gap(px(12.0))
        .child(
            view()
                .w_full()
                .flex_row()
                .flex_wrap()
                .flex_shrink_0()
                .items_center()
                .justify_between()
                .gap(px(12.0))
                .pb(px(10.0))
                .border_b_1()
                .border_color(outline_bright())
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap(px(10.0))
                        .child(cyber_badge(
                            || "LYRICS // 大字驾驶歌词".into(),
                            CyberBadgeTone::Primary,
                        ))
                        .child(
                            text("高对比防眩光")
                                .font_family(FONT_MONO_STACK)
                                .text_size(px(12.0))
                                .text_color(on_surface_hud()),
                        ),
                )
                .child(
                    button()
                        .accessibility_label("返回曲目列表")
                        .flex_row()
                        .flex_shrink_0()
                        .items_center()
                        .gap(px(6.0))
                        .h(px(40.0))
                        .px(px(14.0))
                        .clip_path(CHAMFER_SM)
                        .bg(bg_surface_card())
                        .border_1()
                        .border_color(outline_bright())
                        .cursor_pointer()
                        .transition_all()
                        .duration(move || effective_duration(MOTION_STATE_MS))
                        .ease_out()
                        .hover(|s| s.bg(bg_surface_card_hover()).border_color(primary()))
                        .active(|s| {
                            s.scale(0.95)
                                .border_color(primary())
                                .shadow(glow_press_ring())
                        })
                        .on_press(move || s_back.ui.close_driving_lyrics())
                        .child(icon(Icon::FormatListBulleted, 18.0, on_surface_hsla()))
                        .child(
                            text("返回曲目列表")
                                .text_size(px(13.5))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(on_surface()),
                        ),
                ),
        )
        .child(lyrics_view(store, LyricsVariant::CarDriving))
}
