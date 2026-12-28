//! Windows Desktop Tactical Cyber-HUD shell:
//! 3-column flow layout (240px sidebar, flexible track table, 360px pure lyrics column)
//! and docked 84px bottom global player bar with top-edge hover-thickening progress slider.

use nsh_base::toolbar;
use nsh_core::prelude::*;

use crate::format::{format_bytes, format_duration, lyric_source_label};
use crate::icons::{Icon, icon, icon_reactive};
use crate::layout::{
    DESKTOP_LYRICS_WIDTH, DESKTOP_PLAYER_BAR_HEIGHT, DESKTOP_SIDEBAR_WIDTH, ResolvedLayout,
};
use crate::store::AppStore;
use crate::theme_tokens::{
    FONT_MONO_STACK, RADIUS_DEFAULT, RADIUS_SM, bg_surface, bg_surface_card, bg_surface_card_hover,
    bg_surface_panel, hud_cover_frame, on_primary_hsla, on_surface, on_surface_hsla,
    on_surface_variant, on_surface_variant_hsla, outline, outline_bright, primary, primary_hsla,
};

use super::components::{
    CyberBadgeTone, CyberIconBtnStyle, CyberToggleVariant, ProgressSliderVariant, cyber_badge,
    cyber_icon_btn, cyber_linear_progress, cyber_progress_slider, cyber_toggle_btn,
    cyber_volume_slider,
};
use super::folders::{render_folder_import_box, render_folder_list};
use super::lyrics_panel::{LyricsVariant, lyrics_view};
use super::play_mode_icon;
use super::tracks::{render_track_list, render_tracks_toolbar};

pub(super) fn render_desktop_layout(store: AppStore) -> impl IntoElement {
    let s_drawer_vis = store.clone();
    let s_drawer_body = store.clone();

    view()
        .flex_1()
        .flex_col()
        .child(
            view()
                .flex_1()
                .flex_row()
                .overflow_hidden()
                .child(render_desktop_sidebar(store.clone()))
                .child(
                    view()
                        .flex_1()
                        .flex_col()
                        .bg(bg_surface())
                        .px(px(24.0))
                        .py(px(16.0))
                        .gap_3()
                        .overflow_hidden()
                        .child(render_tracks_toolbar(store.clone(), ResolvedLayout::Desktop))
                        .child(render_desktop_table_header())
                        .child(
                            scroll()
                                .flex_1()
                                .child(render_track_list(store.clone(), ResolvedLayout::Desktop)),
                        ),
                )
                .child(when(
                    move || s_drawer_vis.ui.show_lyrics_drawer.get(),
                    move || render_desktop_lyrics_column(s_drawer_body.clone()),
                )),
        )
        .child(render_desktop_player_bar(store))
}

fn render_desktop_sidebar(store: AppStore) -> impl IntoElement {
    let s_folder_count = store.clone();
    let s_cache_pct = store.clone();
    let s_cache_lbl = store.clone();

    view()
        .w(px(DESKTOP_SIDEBAR_WIDTH))
        .flex_shrink_0()
        .flex_col()
        .border_r_1()
        .border_color(outline())
        .bg(bg_surface_panel())
        .p(px(14.0))
        .gap_3()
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
                                .text_size(px(12.5))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(on_surface_variant()),
                        )
                        .child(
                            text(move || format!("{} 个", s_folder_count.folders.with(|f| f.len())))
                                .font_family(FONT_MONO_STACK)
                                .tabular_nums()
                                .text_size(px(11.5))
                                .text_color(on_surface_variant()),
                        ),
                )
                .child(scroll().flex_1().child(render_folder_list(store))),
        )
        .child(
            view()
                .flex_col()
                .gap(px(8.0))
                .p_3()
                .rounded(px(RADIUS_DEFAULT))
                .bg(bg_surface_card())
                .border_1()
                .border_color(outline())
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .child(
                            text("CACHE // 缓存池")
                                .font_family(FONT_MONO_STACK)
                                .text_size(px(10.5))
                                .font_weight(FontWeight::BOLD)
                                .text_color(on_surface_variant()),
                        )
                        .child(icon(Icon::CloudDone, 14.0, primary_hsla())),
                )
                .child(cyber_linear_progress(
                    move || {
                        let st = s_cache_pct.cache_stats.get();
                        const REF_POOL_BYTES: f64 = 1024.0 * 1024.0 * 1024.0;
                        let pct = (st.total_bytes as f64 / REF_POOL_BYTES) * 100.0;
                        let min_vis = if st.file_count > 0 { 6.0 } else { 0.0 };
                        pct.clamp(min_vis, 100.0) as f32
                    },
                    "本地缓存占用",
                    4.0,
                ))
                .child(
                    text(move || {
                        let st = s_cache_lbl.cache_stats.get();
                        format!("已缓存 {} 首 · {}", st.file_count, format_bytes(st.total_bytes))
                    })
                    .font_family(FONT_MONO_STACK)
                    .tabular_nums()
                    .text_size(px(11.0))
                    .text_color(on_surface()),
                ),
        )
}

fn table_header_col(label: &'static str, width: Option<f32>, align_right: bool) -> impl IntoElement {
    text(label)
        .map(|t| match width {
            Some(w) => t.w(px(w)).flex_shrink_0(),
            None => t.flex_1(),
        })
        .font_family(FONT_MONO_STACK)
        .text_size(px(11.0))
        .font_weight(FontWeight::BOLD)
        .text_color(on_surface_variant())
        .map(|t| if width == Some(44.0) { t.text_center() } else if align_right { t.text_right() } else { t })
}

fn render_desktop_table_header() -> impl IntoElement {
    view()
        .flex_row()
        .items_center()
        .px(px(12.0))
        .pb(px(6.0))
        .gap(px(12.0))
        .border_b_1()
        .border_color(outline())
        .child(table_header_col("#", Some(44.0), false))
        .child(table_header_col("曲目 / UP主", None, false))
        .child(table_header_col("标签与来源", Some(190.0), true))
        .child(table_header_col("时长", Some(64.0), true))
}

fn render_desktop_lyrics_column(store: AppStore) -> impl IntoElement {
    let (s_has_src, s_src, s_close) = (store.clone(), store.clone(), store.clone());

    view()
        .w(px(DESKTOP_LYRICS_WIDTH))
        .flex_shrink_0()
        .flex_col()
        .bg(bg_surface_panel())
        .border_l_1()
        .border_color(outline())
        .p(px(18.0))
        .gap_3()
        .overflow_hidden()
        .child(
            view()
                .flex_row()
                .items_center()
                .justify_between()
                .pb(px(10.0))
                .border_b_1()
                .border_color(outline())
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap(px(8.0))
                        .child(
                            text("LYRICS // 实时同步歌词")
                                .font_family(FONT_MONO_STACK)
                                .text_size(px(11.0))
                                .font_weight(FontWeight::BOLD)
                                .text_color(primary()),
                        )
                        .child(when(
                            move || s_has_src.lyrics.with(|l| l.is_some()),
                            move || {
                                let sr = s_src.clone();
                                cyber_badge(
                                    move || {
                                        sr.lyrics.with(|l| {
                                            l.as_ref()
                                                .map(|x| lyric_source_label(&x.source).to_owned())
                                                .unwrap_or_default()
                                        })
                                    },
                                    CyberBadgeTone::Neutral,
                                )
                            },
                        )),
                )
                .child(cyber_icon_btn(
                    28.0,
                    CyberIconBtnStyle::Ghost,
                    Some("收起歌词栏"),
                    "收起歌词栏",
                    move || s_close.ui.close_lyrics_drawer(),
                    || icon(Icon::Close, 16.0, on_surface_variant_hsla()),
                )),
        )
        .child(lyrics_view(store, LyricsVariant::Immersive))
}

fn render_desktop_player_bar(store: AppStore) -> impl IntoElement {
    let (s_cover, s_title, s_meta, s_time, s_open_lyr) = (
        store.clone(),
        store.clone(),
        store.clone(),
        store.clone(),
        store.clone(),
    );
    let (s_mode, s_mode_ico, s_rw, s_prev, s_play, s_play_ico, s_next, s_ff) = (
        store.clone(),
        store.clone(),
        store.clone(),
        store.clone(),
        store.clone(),
        store.clone(),
        store.clone(),
        store.clone(),
    );
    let (s_qual_vis, s_qual_lbl, s_mute, s_vol_ico, s_lyr_act, s_lyr_tog, s_lyr_ico) = (
        store.clone(),
        store.clone(),
        store.clone(),
        store.clone(),
        store.clone(),
        store.clone(),
        store.clone(),
    );

    view()
        .relative()
        .h(px(DESKTOP_PLAYER_BAR_HEIGHT))
        .flex_shrink_0()
        .flex_col()
        .bg(bg_surface_panel())
        .border_t_1()
        .border_color(outline())
        .child(
            view()
                .absolute()
                .top(px(-9.0))
                .left(px(0.0))
                .right(px(0.0))
                .z_index(10)
                .child(cyber_progress_slider(store.clone(), ProgressSliderVariant::DesktopTopBar)),
        )
        .child(
            view()
                .flex_1()
                .flex_row()
                .items_center()
                .justify_between()
                .px(px(20.0))
                .gap_4()
                .child(
                    view()
                        .w(px(300.0))
                        .flex_shrink_0()
                        .flex_row()
                        .items_center()
                        .gap_3()
                        .p(px(4.0))
                        .rounded(px(RADIUS_DEFAULT))
                        .cursor_pointer()
                        .hover(|s| s.bg(bg_surface_card_hover()))
                        .active(|s| s.opacity(0.8))
                        .on_press(move || s_open_lyr.ui.open_lyrics_drawer())
                        .child(hud_cover_frame(
                            move || s_cover.current_track().map(|t| t.cover.clone()).unwrap_or_default(),
                            44.0,
                            RADIUS_SM,
                            outline_bright(),
                            None,
                            false,
                        ))
                        .child(
                            view()
                                .flex_1()
                                .flex_col()
                                .gap(px(3.0))
                                .overflow_hidden()
                                .child(
                                    text(move || {
                                        let clean = s_title.clean_titles.get();
                                        s_title
                                            .current_track()
                                            .map(|t| t.display_title(clean).to_owned())
                                            .unwrap_or_else(|| "未选择歌曲".into())
                                    })
                                    .text_size(px(13.5))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(on_surface())
                                    .truncate(),
                                )
                                .child(
                                    view()
                                        .flex_row()
                                        .items_center()
                                        .gap(px(6.0))
                                        .overflow_hidden()
                                        .child(
                                            text(move || {
                                                s_meta
                                                    .current_track()
                                                    .map(|t| t.artist.clone())
                                                    .unwrap_or_else(|| "选择歌曲开始播放".into())
                                            })
                                            .flex_1()
                                            .text_size(px(11.5))
                                            .text_color(on_surface_variant())
                                            .truncate(),
                                        )
                                        .child(
                                            text(move || {
                                                format!(
                                                    "{} / {}",
                                                    format_duration(s_time.effective_position_secs()),
                                                    format_duration(s_time.duration_secs.get())
                                                )
                                            })
                                            .flex_shrink_0()
                                            .font_family(FONT_MONO_STACK)
                                            .tabular_nums()
                                            .text_size(px(11.0))
                                            .text_color(primary()),
                                        ),
                                ),
                        ),
                )
                .child(
                    toolbar()
                        .accessibility_label("全局播放控制")
                        .items_center()
                        .justify_center()
                        .gap_2()
                        .child(cyber_icon_btn(
                            34.0, CyberIconBtnStyle::Ghost, Some("切换播放模式"), "切换播放模式",
                            move || s_mode.cycle_play_mode(),
                            move || icon_reactive(move || play_mode_icon(s_mode_ico.play_mode.get()), 18.0, on_surface_variant_hsla),
                        ))
                        .child(cyber_icon_btn(
                            34.0, CyberIconBtnStyle::Ghost, Some("快退 15 秒"), "快退 15 秒",
                            move || s_rw.seek_relative(-15),
                            || icon(Icon::FastRewind, 18.0, on_surface_variant_hsla()),
                        ))
                        .child(cyber_icon_btn(
                            38.0, CyberIconBtnStyle::SecondaryOutline, Some("上一首"), "上一首",
                            move || s_prev.prev_track(),
                            || icon(Icon::SkipPrevious, 20.0, on_surface_hsla()),
                        ))
                        .child(cyber_icon_btn(
                            48.0, CyberIconBtnStyle::PrimaryChamfer, Some("播放 / 暂停"), "播放或暂停",
                            move || s_play.toggle_play_pause(),
                            move || {
                                icon_reactive(
                                    move || if s_play_ico.is_playing.get() { Icon::Pause } else { Icon::PlayArrow },
                                    24.0,
                                    on_primary_hsla,
                                )
                            },
                        ))
                        .child(cyber_icon_btn(
                            38.0, CyberIconBtnStyle::SecondaryOutline, Some("下一首"), "下一首",
                            move || s_next.next_track(false),
                            || icon(Icon::SkipNext, 20.0, on_surface_hsla()),
                        ))
                        .child(cyber_icon_btn(
                            34.0, CyberIconBtnStyle::Ghost, Some("快进 15 秒"), "快进 15 秒",
                            move || s_ff.seek_relative(15),
                            || icon(Icon::FastForward, 18.0, on_surface_variant_hsla()),
                        )),
                )
                .child(
                    view()
                        .w(px(260.0))
                        .flex_shrink_0()
                        .flex_row()
                        .items_center()
                        .justify_end()
                        .gap(px(8.0))
                        .child(when(
                            move || s_qual_vis.quality_label.with(|s| !s.is_empty()),
                            move || {
                                let sq = s_qual_lbl.clone();
                                cyber_badge(move || sq.quality_label.get(), CyberBadgeTone::Primary)
                            },
                        ))
                        .child(cyber_icon_btn(
                            32.0, CyberIconBtnStyle::Ghost, Some("静音切换"), "静音切换",
                            move || s_mute.toggle_mute(),
                            move || {
                                icon_reactive(
                                    move || if s_vol_ico.volume.get() <= 0.001 { Icon::VolumeOff } else { Icon::VolumeUp },
                                    17.0,
                                    on_surface_variant_hsla,
                                )
                            },
                        ))
                        .child(view().w(px(92.0)).child(cyber_volume_slider(store)))
                        .child(cyber_toggle_btn(
                            move || s_lyr_act.ui.show_lyrics_drawer.get(),
                            CyberToggleVariant::Icon(34.0),
                            "开关歌词栏",
                            Some("开关歌词栏"),
                            move |_| s_lyr_tog.ui.toggle_lyrics_drawer(),
                            move || {
                                icon_reactive(
                                    || Icon::Lyrics,
                                    17.0,
                                    move || if s_lyr_ico.ui.show_lyrics_drawer.get() { primary_hsla() } else { on_surface_variant_hsla() },
                                )
                            },
                        )),
                ),
        )
}
