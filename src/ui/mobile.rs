//! Android Mobile Tactical Cyber-HUD shell:
//! horizontal folder pills + drawer trigger, playlist meta bar + collapsible search,
//! 56px track rows, frosted-glass sheet drawer, floating mini-player, and fullscreen player.

use nsh_base::{SheetEvent, button, sheet, toolbar};
use nsh_core::element::input;
use nsh_core::prelude::*;

use crate::format::format_duration;
use crate::icons::{Icon, icon, icon_reactive};
use crate::layout::{MOBILE_MINI_BOTTOM_MARGIN, ResolvedLayout};
use crate::store::AppStore;
use crate::theme_tokens::{
    CHAMFER_SM, EASE_DECEL, FONT_MONO_STACK, HudBadgeCorner, MOTION_SHEET_MS, MOTION_STATE_MS,
    RADIUS_DEFAULT, RADIUS_LG, RADIUS_SM, bg_surface, bg_surface_card, bg_surface_card_hover,
    bg_surface_panel, bg_surface_panel_glass, effective_duration, hud_cover_frame, on_primary,
    on_primary_hsla, on_surface, on_surface_hsla, on_surface_variant, on_surface_variant_hsla,
    outline, outline_bright, placeholder_hsla, primary, primary_border_soft, primary_hsla,
    scrim_dark,
};

use super::components::{
    CyberIconBtnStyle, CyberToggleVariant, ProgressSliderVariant, cyber_icon_btn,
    cyber_linear_progress, cyber_primary_btn, cyber_progress_slider, cyber_toggle_btn,
};
use super::folders::{
    render_folder_import_box, render_horizontal_folder_pills, render_mobile_folder_grid,
};
use super::lyrics_panel::{LyricsVariant, lyrics_view};
use super::play_mode_icon;
use super::tracks::render_track_list;

pub(super) fn render_mobile_layout(store: AppStore) -> impl IntoElement {
    let (s_drawer, s_meta, s_srch_p, s_srch_t, s_srch_i, s_play_all) =
        (store.clone(), store.clone(), store.clone(), store.clone(), store.clone(), store.clone());
    let (s_srch_vis, s_srch_val, s_srch_chg, s_srch_clr) =
        (store.clone(), store.clone(), store.clone(), store.clone());

    view()
        .flex_1().flex_col().overflow_hidden().bg(bg_surface())
        .child(
            view()
                .flex_row().items_center().gap(px(8.0)).px(px(14.0)).py(px(10.0))
                .bg(bg_surface_panel()).border_b_1().border_color(outline())
                .child(view().flex_1().overflow_hidden().child(render_horizontal_folder_pills(store.clone(), false)))
                .child(
                    button()
                        .accessibility_label("展开全部收藏夹")
                        .w(px(36.0)).h(px(36.0)).flex_shrink_0().items_center().justify_center()
                        .rounded(px(RADIUS_DEFAULT)).bg(bg_surface_card()).border_1().border_color(outline_bright())
                        .cursor_pointer().transition_all().duration(move || effective_duration(MOTION_STATE_MS)).ease_out()
                        .hover(|s| s.bg(bg_surface_card_hover()).border_color(primary())).active(|s| s.scale(0.96))
                        .on_press(move || s_drawer.ui.open_mobile_folder_drawer())
                        .child(icon(Icon::MenuOpen, 18.0, primary_hsla())),
                ),
        )
        .child(
            view()
                .flex_1().flex_col().px(px(14.0)).pt(px(12.0)).gap(px(10.0)).overflow_hidden()
                .child(
                    view()
                        .flex_row().items_center().justify_between().gap(px(8.0))
                        .child(
                            text(move || {
                                let total = s_meta.tracks.with(Vec::len);
                                let cached = s_meta.tracks.with(|l| l.iter().filter(|t| s_meta.is_track_cached(t)).count());
                                format!("{total} TRACKS · {cached} 已缓存")
                            })
                            .flex_1().font_family(FONT_MONO_STACK).tabular_nums()
                            .text_size(px(11.5)).font_weight(FontWeight::BOLD).text_color(on_surface_variant()).truncate(),
                        )
                        .child(
                            view()
                                .flex_row().items_center().flex_shrink_0().gap(px(8.0))
                                .child(cyber_toggle_btn(
                                    move || s_srch_p.ui.show_mobile_search.get(),
                                    CyberToggleVariant::Icon(34.0), "搜索歌曲", None,
                                    move |_| s_srch_t.ui.toggle_mobile_search(),
                                    move || icon_reactive(|| Icon::Search, 17.0, move || {
                                        if s_srch_i.ui.show_mobile_search.get() { primary_hsla() } else { on_surface_variant_hsla() }
                                    }),
                                ))
                                .child(cyber_primary_btn("全部播放", Some(Icon::PlayArrow), CHAMFER_SM, move || s_play_all.play_all_from_start())),
                        ),
                )
                .child(when(
                    move || s_srch_vis.ui.show_mobile_search.get(),
                    move || {
                        let (sv, sc, sx) = (s_srch_val.clone(), s_srch_chg.clone(), s_srch_clr.clone());
                        view()
                            .flex_row().items_center().gap(px(8.0)).px(px(10.0))
                            .rounded(px(RADIUS_DEFAULT)).bg(bg_surface()).border_1().border_color(outline())
                            .focus_within(|s| s.border_color(primary()))
                            .child(icon(Icon::Search, 16.0, on_surface_variant_hsla()))
                            .child(
                                input().flex_1().py(px(7.0)).text_size(px(13.0)).text_color(on_surface())
                                    .value(move || sv.ui.search_query.get()).placeholder("搜索歌名 / UP主 / BV号...")
                                    .placeholder_color(placeholder_hsla())
                                    .on_change(move |v: &str| sc.ui.set_search_query(v.to_owned())),
                            )
                            .child(
                                button()
                                    .accessibility_label("关闭搜索")
                                    .w(px(28.0)).h(px(28.0)).flex_shrink_0().items_center().justify_center()
                                    .rounded(px(RADIUS_SM)).cursor_pointer().hover(|s| s.bg(bg_surface_card())).active(|s| s.scale(0.95))
                                    .on_press(move || { sx.ui.set_search_query(String::new()); sx.ui.close_mobile_search(); })
                                    .child(icon(Icon::Close, 15.0, on_surface_variant_hsla())),
                            )
                    },
                ))
                .child(scroll().flex_1().child(render_track_list(store.clone(), ResolvedLayout::Mobile))),
        )
        .child(render_mobile_mini_player(store.clone()))
        .child(render_mobile_folder_drawer(store))
}

fn render_mobile_folder_drawer(store: AppStore) -> impl IntoElement {
    let (s_open, s_chg, s_close, s_pick) = (store.clone(), store.clone(), store.clone(), store.clone());

    sheet()
        .accessibility_label("全部收藏夹")
        .open(move || Some(s_open.ui.show_mobile_folder_drawer.get()))
        .side(Placement::Bottom)
        .close_on_backdrop_press(true)
        .close_on_swipe(true)
        .on_open_change(move |ev: &SheetEvent| {
            if let SheetEvent::OpenChange(open, _) = ev {
                s_chg.ui.show_mobile_folder_drawer.set(*open);
            }
        })
        .backdrop_style(|s| s.bg(scrim_dark()))
        .popup_style(|s| {
            s.max_h(relative(0.84)).bg(bg_surface_panel_glass()).backdrop_blur(px(12.0))
                .border_t_1().border_color(primary_border_soft()).rounded_t(px(RADIUS_LG))
                .p(px(18.0)).pb_safe_area_plus(px(20.0)).flex_col().gap(px(14.0))
        })
        .child(
            view().flex_row().items_center().justify_between()
                .child(text("PLAYLISTS // 全部收藏夹").font_family(FONT_MONO_STACK).text_size(px(12.0)).font_weight(FontWeight::BOLD).text_color(primary()))
                .child(cyber_icon_btn(
                    32.0, CyberIconBtnStyle::Ghost, None, "关闭全部收藏夹",
                    move || s_close.ui.close_mobile_folder_drawer(),
                    || icon(Icon::Close, 18.0, on_surface_variant_hsla()),
                )),
        )
        .child(scroll().flex_1().child(render_mobile_folder_grid(store.clone(), move || s_pick.ui.close_mobile_folder_drawer())))
        .child(render_folder_import_box(store))
}

fn render_mobile_mini_player(store: AppStore) -> impl IntoElement {
    let (s_open, s_cover, s_title, s_play, s_play_ico, s_next, s_prog) =
        (store.clone(), store.clone(), store.clone(), store.clone(), store.clone(), store.clone(), store.clone());
    let (s_ty, s_sc, s_op, s_pe) = (store.clone(), store.clone(), store.clone(), store);

    view()
        .mx(px(16.0)).mt(px(6.0)).mb_safe_area_plus(px(MOBILE_MINI_BOTTOM_MARGIN))
        .origin_center().transition_all().duration(move || effective_duration(MOTION_SHEET_MS))
        .ease_bezier(EASE_DECEL.0, EASE_DECEL.1, EASE_DECEL.2, EASE_DECEL.3)
        .translate_y(move || if s_ty.ui.show_mobile_sheet.get() { px(-24.0) } else { px(0.0) })
        .scale(move || if s_sc.ui.show_mobile_sheet.get() { 1.03_f32 } else { 1.0_f32 })
        .opacity(move || if s_op.ui.show_mobile_sheet.get() { 0.0_f32 } else { 1.0_f32 })
        .pointer_events(move || if s_pe.ui.show_mobile_sheet.get() { PointerEvents::None } else { PointerEvents::Auto })
        .child(
            view()
                .flex_col().rounded(px(RADIUS_DEFAULT)).bg(bg_surface_card()).border_1().border_color(outline_bright()).overflow_hidden()
                .child(
                    view()
                        .flex_row().items_center().justify_between().gap(px(10.0)).p(px(8.0))
                        .child(
                            view()
                                .flex_1().flex_row().items_center().gap(px(10.0)).overflow_hidden().rounded(px(RADIUS_DEFAULT))
                                .cursor_pointer().transition_all().duration(move || effective_duration(MOTION_STATE_MS)).ease_out()
                                .hover(|s| s.bg(bg_surface_card_hover())).active(|s| s.scale(0.97).opacity(0.84))
                                .on_press(move || s_open.ui.open_mobile_sheet())
                                .child(hud_cover_frame(
                                    move || s_cover.current_track().map(|t| t.cover.clone()).unwrap_or_default(),
                                    40.0, RADIUS_SM, outline_bright(), None, false,
                                ))
                                .child(
                                    view()
                                        .flex_1().flex_col().gap(px(2.0)).overflow_hidden()
                                        .child(
                                            text(move || {
                                                let clean = s_title.clean_titles.get();
                                                s_title.current_track().map(|t| t.display_title(clean).to_owned()).unwrap_or_else(|| "尚未播放".into())
                                            })
                                            .text_size(px(14.0)).font_weight(FontWeight::SEMIBOLD).text_color(on_surface()).truncate(),
                                        )
                                        .child(text("点击展开全屏播放与歌词").text_size(px(12.0)).text_color(primary()).truncate()),
                                ),
                        )
                        .child(
                            view()
                                .flex_row().items_center().flex_shrink_0().gap(px(6.0))
                                .child(cyber_icon_btn(
                                    36.0, CyberIconBtnStyle::PrimaryChamfer, None, "播放或暂停",
                                    move || s_play.toggle_play_pause(),
                                    move || icon_reactive(
                                        move || if s_play_ico.is_playing.get() { Icon::Pause } else { Icon::PlayArrow },
                                        20.0, on_primary_hsla,
                                    ),
                                ))
                                .child(cyber_icon_btn(
                                    36.0, CyberIconBtnStyle::Ghost, None, "下一首",
                                    move || s_next.next_track(false),
                                    || icon(Icon::SkipNext, 22.0, on_surface_hsla()),
                                )),
                        ),
                )
                .child(cyber_linear_progress(
                    move || {
                        let dur = s_prog.duration_secs.get().max(1) as f32;
                        let pos = s_prog.effective_position_secs() as f32;
                        ((pos / dur) * 100.0).clamp(0.0, 100.0)
                    },
                    "当前播放进度",
                    3.0,
                )),
        )
}

pub(super) fn render_mobile_fullscreen_sheet(store: AppStore) -> impl IntoElement {
    let (s_ty, s_sc, s_op, s_rd, s_pe, s_back_vis, s_back) =
        (store.clone(), store.clone(), store.clone(), store.clone(), store.clone(), store.clone(), store.clone());
    let (s_close, s_folder, s_lyr_p, s_lyr_t, s_lyr_lbl) =
        (store.clone(), store.clone(), store.clone(), store.clone(), store.clone());
    let (s_stage_vis, s_cover, s_qual, s_prev_box, s_full_box) =
        (store.clone(), store.clone(), store.clone(), store.clone(), store.clone());
    let (s_title, s_sub, s_pos, s_dur, s_loop, s_loop_ico, s_prev, s_play, s_play_ico, s_next) = (
        store.clone(), store.clone(), store.clone(), store.clone(), store.clone(),
        store.clone(), store.clone(), store.clone(), store.clone(), store.clone(),
    );
    let (s_lyr_b_p, s_lyr_b_t, s_lyr_b_i) = (store.clone(), store.clone(), store.clone());

    view()
        .absolute().top(px(0.0)).bottom(px(0.0)).left(px(0.0)).right(px(0.0)).z_index(40)
        .flex_col().justify_between().gap(px(16.0)).bg(bg_surface())
        .px(px(22.0)).pt_safe_area_plus(px(14.0)).pb_safe_area_plus(px(32.0))
        .overflow_hidden().origin_bottom().transition_all()
        .duration(move || effective_duration(MOTION_SHEET_MS))
        .ease_bezier(EASE_DECEL.0, EASE_DECEL.1, EASE_DECEL.2, EASE_DECEL.3)
        .translate_y(move || {
            if s_ty.ui.show_mobile_sheet.get() { px(0.0) } else { px((f32::from(window().height) - 84.0).max(320.0)) }
        })
        .scale(move || if s_sc.ui.show_mobile_sheet.get() { 1.0_f32 } else { 0.94_f32 })
        .opacity(move || if s_op.ui.show_mobile_sheet.get() { 1.0_f32 } else { 0.0_f32 })
        .rounded(move || if s_rd.ui.show_mobile_sheet.get() { px(0.0) } else { px(24.0) })
        .pointer_events(move || if s_pe.ui.show_mobile_sheet.get() { PointerEvents::Auto } else { PointerEvents::None })
        .child(when(
            move || s_back_vis.ui.show_mobile_sheet.get(),
            move || {
                let s = s_back.clone();
                on_back_press(move || { s.ui.close_mobile_sheet(); true });
            },
        ))
        .child(
            view().flex_row().items_center().justify_between().gap(px(12.0))
                .child(cyber_icon_btn(
                    40.0, CyberIconBtnStyle::SecondaryOutline, None, "收起播放页",
                    move || s_close.ui.close_mobile_sheet(),
                    || icon(Icon::ChevronDown, 24.0, on_surface_hsla()),
                ))
                .child(
                    view().flex_1().flex_col().items_center().gap(px(1.0)).overflow_hidden()
                        .child(text("PLAYING FROM").font_family(FONT_MONO_STACK).text_size(px(10.0)).font_weight(FontWeight::BOLD).text_color(on_surface_variant()))
                        .child(
                            text(move || s_folder.selected_folder().map(|f| f.title).unwrap_or_else(|| "当前歌单".into()))
                                .text_size(px(13.0)).font_weight(FontWeight::SEMIBOLD).text_color(on_surface()).truncate(),
                        ),
                )
                .child(cyber_toggle_btn(
                    move || s_lyr_p.ui.show_mobile_lyrics.get(),
                    CyberToggleVariant::Chip, "切换封面与歌词", None,
                    move |_| s_lyr_t.ui.toggle_mobile_lyrics(),
                    move || {
                        let s_col = s_lyr_lbl.clone();
                        text(move || if s_lyr_lbl.ui.show_mobile_lyrics.get() { "封面" } else { "歌词" })
                            .text_size(px(12.0)).font_weight(FontWeight::BOLD)
                            .text_color(move || if s_col.ui.show_mobile_lyrics.get() { on_primary() } else { primary() })
                    },
                )),
        )
        .child(
            view().flex_1().flex_col().justify_center().overflow_hidden().child(
                when(
                    move || !s_stage_vis.ui.show_mobile_lyrics.get(),
                    move || {
                        let (sc, sq, sp) = (s_cover.clone(), s_qual.clone(), s_prev_box.clone());
                        view()
                            .flex_1().flex_col().items_center().justify_center().gap(px(16.0))
                            .child(hud_cover_frame(
                                move || sc.current_track().map(|t| t.cover.clone()).unwrap_or_default(),
                                260.0, RADIUS_DEFAULT, outline_bright(),
                                Some((HudBadgeCorner::BottomRight, Box::new(move || sq.quality_label.get()))),
                                true,
                            ))
                            .child(lyrics_view(sp, LyricsVariant::MobilePreview))
                    },
                )
                .otherwise(move || lyrics_view(s_full_box.clone(), LyricsVariant::MobileFullscreen)),
            ),
        )
        .child(
            view()
                .flex_col().gap(px(14.0))
                .child(
                    view()
                        .flex_col().gap(px(4.0)).overflow_hidden()
                        .child(
                            text(move || {
                                let clean = s_title.clean_titles.get();
                                s_title.current_track().map(|t| t.display_title(clean).to_owned()).unwrap_or_else(|| "尚未播放".into())
                            })
                            .text_size(px(22.0)).font_weight(FontWeight::BOLD).text_color(on_surface()).truncate(),
                        )
                        .child(
                            text(move || match s_sub.current_track() {
                                Some(t) => format!("{} · {}", t.artist, t.bvid),
                                None => "从歌单中选择歌曲".into(),
                            })
                            .font_family(FONT_MONO_STACK).text_size(px(13.5)).text_color(on_surface_variant()).truncate(),
                        ),
                )
                .child(
                    view()
                        .flex_col().gap(px(4.0))
                        .child(cyber_progress_slider(store, ProgressSliderVariant::MobilePlayer))
                        .child(
                            view().flex_row().items_center().justify_between()
                                .child(
                                    text(move || format_duration(s_pos.effective_position_secs()))
                                        .font_family(FONT_MONO_STACK).tabular_nums().text_size(px(12.5))
                                        .font_weight(FontWeight::SEMIBOLD).text_color(primary()),
                                )
                                .child(
                                    text(move || format_duration(s_dur.duration_secs.get()))
                                        .font_family(FONT_MONO_STACK).tabular_nums().text_size(px(12.5)).text_color(on_surface_variant()),
                                ),
                        ),
                )
                .child(
                    toolbar()
                        .accessibility_label("全屏播放控制")
                        .w_full().items_center().justify_around()
                        .child(cyber_icon_btn(
                            44.0, CyberIconBtnStyle::Ghost, None, "切换播放模式",
                            move || s_loop.cycle_play_mode(),
                            move || icon_reactive(move || play_mode_icon(s_loop_ico.play_mode.get()), 22.0, on_surface_variant_hsla),
                        ))
                        .child(cyber_icon_btn(
                            48.0, CyberIconBtnStyle::SecondaryOutline, None, "上一首",
                            move || s_prev.prev_track(),
                            || icon(Icon::SkipPrevious, 24.0, on_surface_hsla()),
                        ))
                        .child(cyber_icon_btn(
                            64.0, CyberIconBtnStyle::PrimaryChamfer, None, "播放或暂停",
                            move || s_play.toggle_play_pause(),
                            move || icon_reactive(
                                move || if s_play_ico.is_playing.get() { Icon::Pause } else { Icon::PlayArrow },
                                30.0, on_primary_hsla,
                            ),
                        ))
                        .child(cyber_icon_btn(
                            48.0, CyberIconBtnStyle::SecondaryOutline, None, "下一首",
                            move || s_next.next_track(false),
                            || icon(Icon::SkipNext, 24.0, on_surface_hsla()),
                        ))
                        .child(cyber_toggle_btn(
                            move || s_lyr_b_p.ui.show_mobile_lyrics.get(),
                            CyberToggleVariant::Icon(44.0), "开关歌词视图", None,
                            move |_| s_lyr_b_t.ui.toggle_mobile_lyrics(),
                            move || icon_reactive(|| Icon::Lyrics, 22.0, move || {
                                if s_lyr_b_i.ui.show_mobile_lyrics.get() { primary_hsla() } else { on_surface_variant_hsla() }
                            }),
                        )),
                ),
        )
}
