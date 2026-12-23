//! APM 收藏夹播放器 — Adaptive cross-platform UI matching Stitch design `9245064771937931982`.
//!
//! Two responsive shells across three density tiers:
//! 1. Widescreen Dual-Column Shell:
//!    - Windows Desktop (`Density::Desktop`, 48px rows, collapsible lyrics drawer, bottom player bar)
//!    - BYD Seal 06EV 12.8" DiLink 100 (`Density::Driving`, low-glare, ≥60px controls, zero text inputs)
//! 2. Narrow Single-Column Shell:
//!    - Android Mobile (`Density::Touch`, 56px rows, horizontal folder pills, mini-player + full-screen sheet)

use apm_core::{DeviceLayout, FavFolder, PlayMode, Track, encode_qr, format_duration};
use nsh_base::{SliderValue, slider};
use nsh_core::element::input;
use nsh_core::prelude::*;

use crate::icons::{Icon, icon, icon_reactive};
use crate::store::{AppStore, MobileTab};
use crate::theme_tokens::{
    Density, bg_surface, bg_surface_container, bg_surface_high, bg_surface_highest, bg_surface_low,
    cover_art_reactive, error_hsla, on_primary, on_primary_hsla, on_surface, on_surface_hsla,
    on_surface_variant, on_surface_variant_hsla, outline_variant, primary, primary_hsla,
    secondary_container, tertiary, tertiary_hsla,
};

fn play_mode_icon(mode: PlayMode) -> Icon {
    match mode {
        PlayMode::LoopAll => Icon::Repeat,
        PlayMode::LoopOne => Icon::RepeatOne,
        PlayMode::Shuffle => Icon::Shuffle,
        PlayMode::Sequential => Icon::QueueMusic,
    }
}

/// Renders the complete adaptive 3-device application UI.
pub fn render_root(store: AppStore) -> impl IntoElement {
    let resolved_layout = {
        let s = store.clone();
        move || {
            let win = window();
            s.layout_mode
                .get()
                .resolve(win.width.into(), win.height.into(), is_desktop())
        }
    };

    let s_acct = store.clone();
    let s_body = store.clone();
    let s_sheet_vis = store.clone();
    let s_sheet_body = store.clone();
    let r_body = resolved_layout.clone();
    let r_sheet = resolved_layout.clone();

    view()
        .relative()
        .flex_1()
        .flex_col()
        .bg(bg_surface())
        .text_color(on_surface())
        .child(
            view()
                .flex_1()
                .flex_col()
                .p_safe_area()
                .child(render_top_bar(store.clone(), resolved_layout))
                .child(
                    when(move || s_acct.show_account_panel.get(), {
                        let s = store.clone();
                        move || render_account_panel(s.clone())
                    })
                    .otherwise(move || {
                        let s_car = s_body.clone();
                        let s_desk = s_body.clone();
                        let s_mob = s_body.clone();
                        let r_car = r_body.clone();
                        let r_desk = r_body.clone();
                        when(move || r_car() == DeviceLayout::Car, move || {
                            render_car_layout(s_car.clone())
                        })
                        .otherwise(move || {
                            let s_d = s_desk.clone();
                            let s_m = s_mob.clone();
                            let r_d = r_desk.clone();
                            when(move || r_d() == DeviceLayout::Desktop, move || {
                                render_desktop_layout(s_d.clone())
                            })
                            .otherwise(move || render_mobile_layout(s_m.clone()))
                        })
                    }),
                ),
        )
        .child(when(
            move || {
                !s_sheet_vis.show_account_panel.get()
                    && s_sheet_vis.show_mobile_sheet.get()
                    && r_sheet() == DeviceLayout::Mobile
            },
            move || render_mobile_fullscreen_sheet(s_sheet_body.clone()),
        ))
}

// ============================================================================
// TOP BAR (Adapts seamlessly to Desktop, Driving, and Mobile)
// ============================================================================

fn render_top_bar(
    store: AppStore,
    resolved: impl Fn() -> DeviceLayout + Clone + 'static,
) -> impl IntoElement {
    let r_brand = resolved.clone();
    let r_brand_sz = resolved.clone();
    let r_badge = resolved.clone();
    let r_badge_col = resolved.clone();
    let r_sub = resolved.clone();
    let r_pad_x = resolved.clone();
    let r_pad_y = resolved.clone();
    let r_mode_px = resolved.clone();
    let r_mode_py = resolved.clone();
    let r_mode_rad = resolved.clone();
    let r_mode_sz = resolved.clone();
    let r_acct_px = resolved.clone();
    let r_acct_py = resolved.clone();
    let r_acct_sz = resolved.clone();
    let r_icon_w = resolved.clone();
    let r_icon_h = resolved.clone();
    let is_car_icon = resolved;

    let s_status = store.clone();
    let s_mode = store.clone();
    let s_mode_lbl = store.clone();
    let s_acct = store.clone();
    let s_acct_lbl = store.clone();

    view()
        .flex_row()
        .items_center()
        .justify_between()
        .px(move || {
            px(match r_pad_x() {
                DeviceLayout::Car => 24.0,
                DeviceLayout::Desktop => 20.0,
                _ => 14.0,
            })
        })
        .py(move || {
            px(match r_pad_y() {
                DeviceLayout::Car => 14.0,
                DeviceLayout::Desktop => 11.0,
                _ => 10.0,
            })
        })
        .gap_3()
        .border_b_1()
        .border_color(outline_variant())
        .bg(bg_surface_low())
        .child(
            view()
                .flex_1()
                .flex_row()
                .items_center()
                .gap_3()
                .overflow_hidden()
                .child(
                    view()
                        .w(move || px(if r_icon_w() == DeviceLayout::Car { 46.0 } else { 36.0 }))
                        .h(move || px(if r_icon_h() == DeviceLayout::Car { 46.0 } else { 36.0 }))
                        .flex_shrink_0()
                        .rounded(px(10.0))
                        .bg(secondary_container())
                        .items_center()
                        .justify_center()
                        .child(icon_reactive(
                            move || {
                                if is_car_icon() == DeviceLayout::Car {
                                    Icon::DirectionsCar
                                } else {
                                    Icon::GraphicEq
                                }
                            },
                            22.0,
                            primary_hsla,
                        )),
                )
                .child(
                    view()
                        .flex_1()
                        .flex_col()
                        .gap(px(2.0))
                        .overflow_hidden()
                        .child(
                            view()
                                .flex_row()
                                .items_center()
                                .flex_wrap()
                                .gap_2()
                                .child(
                                    text(move || match r_brand() {
                                        DeviceLayout::Car => "海豹06EV 车机",
                                        _ => "APM 收藏夹播放器",
                                    })
                                    .text_size(move || {
                                        px(match r_brand_sz() {
                                            DeviceLayout::Car => 20.0,
                                            DeviceLayout::Desktop => 16.0,
                                            _ => 15.0,
                                        })
                                    })
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(on_surface())
                                    .truncate(),
                                )
                                .child(
                                    view()
                                        .px(px(10.0))
                                        .py(px(2.0))
                                        .rounded_full()
                                        .bg(bg_surface_high())
                                        .border_1()
                                        .border_color(outline_variant())
                                        .child(
                                            text(move || match r_badge() {
                                                DeviceLayout::Car => "低眩光深色 · ≥60px 防误触",
                                                DeviceLayout::Desktop => "Windows 桌面 · 紧凑档位",
                                                DeviceLayout::Mobile => "Android 手机 · 触控档位",
                                                DeviceLayout::Auto => "自动",
                                            })
                                            .text_size(px(11.0))
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(move || {
                                                if r_badge_col() == DeviceLayout::Car {
                                                    tertiary()
                                                } else {
                                                    primary()
                                                }
                                            }),
                                        ),
                                ),
                        )
                        .child(when(move || r_sub() != DeviceLayout::Car, move || {
                            text(move || s_status.status_message.get())
                                .text_size(px(12.0))
                                .text_color(on_surface_variant())
                                .truncate()
                        })),
                ),
        )
        .child(
            view()
                .flex_row()
                .items_center()
                .flex_shrink_0()
                .gap_2()
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap(px(6.0))
                        .px(move || px(if r_mode_px() == DeviceLayout::Car { 18.0 } else { 12.0 }))
                        .py(move || px(if r_mode_py() == DeviceLayout::Car { 14.0 } else { 8.0 }))
                        .rounded(move || px(if r_mode_rad() == DeviceLayout::Car { 12.0 } else { 10.0 }))
                        .bg(bg_surface_high())
                        .border_1()
                        .border_color(outline_variant())
                        .active(|s| s.opacity(0.75))
                        .on_press(move || s_mode.cycle_layout_mode())
                        .child(icon(Icon::DirectionsCar, 16.0, primary_hsla()))
                        .child(
                            text(move || format!("视图:{}", s_mode_lbl.layout_mode.get().label()))
                                .text_size(move || {
                                    px(if r_mode_sz() == DeviceLayout::Car { 15.0 } else { 13.0 })
                                })
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(on_surface()),
                        ),
                )
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap(px(6.0))
                        .px(move || px(if r_acct_px() == DeviceLayout::Car { 18.0 } else { 12.0 }))
                        .py(move || px(if r_acct_py() == DeviceLayout::Car { 14.0 } else { 8.0 }))
                        .rounded_full()
                        .bg(secondary_container())
                        .border_1()
                        .border_color(outline_variant())
                        .active(|s| s.opacity(0.75))
                        .on_press(move || {
                            let cur = s_acct.show_account_panel.get_untracked();
                            s_acct.show_account_panel.set(!cur);
                        })
                        .child(icon(Icon::Person, 16.0, primary_hsla()))
                        .child(
                            text(move || {
                                if s_acct_lbl.show_account_panel.get() {
                                    "返回播放器".into()
                                } else if let Some(sess) = s_acct_lbl.session.get() {
                                    if sess.username.is_empty() {
                                        "已登录".into()
                                    } else {
                                        sess.username
                                    }
                                } else {
                                    "登录/设置".into()
                                }
                            })
                            .text_size(move || {
                                px(if r_acct_sz() == DeviceLayout::Car { 15.0 } else { 13.0 })
                            })
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(on_surface()),
                        ),
                ),
        )
}

// ============================================================================
// 1. WINDOWS DESKTOP SHELL (Widescreen Dual-Column · Compact 48px Density)
// ============================================================================

fn render_desktop_layout(store: AppStore) -> impl IntoElement {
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
                        .items_center()
                        .justify_center()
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

// ============================================================================
// 2. BYD SEAL 06EV CAR DRIVING MODE (Low-Glare · ≥60px Controls · Zero Inputs)
// ============================================================================

fn render_car_layout(store: AppStore) -> impl IntoElement {
    let s_lyr_toggle = store.clone();
    let s_lyr_lbl = store.clone();
    let s_lyr_vis = store.clone();
    let s_cover = store.clone();
    let s_title = store.clone();
    let s_artist = store.clone();
    let s_pos = store.clone();
    let s_dur = store.clone();
    let s_prev = store.clone();
    let s_play = store.clone();
    let s_play_ico = store.clone();
    let s_play_lbl = store.clone();
    let s_next = store.clone();
    let s_lyrics_title = store.clone();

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
                                .active(|s| s.opacity(0.75))
                                .on_press(move || {
                                    let cur = s_lyr_toggle.show_driving_lyrics.get_untracked();
                                    s_lyr_toggle.show_driving_lyrics.set(!cur);
                                })
                                .child(icon(Icon::Lyrics, 20.0, primary_hsla()))
                                .child(
                                    text(move || {
                                        if s_lyr_lbl.show_driving_lyrics.get() {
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
                .child(
                    when(move || !s_lyr_vis.show_driving_lyrics.get(), move || {
                        let s_c = s_cover.clone();
                        let s_t = s_title.clone();
                        let s_a = s_artist.clone();
                        view()
                            .flex_1()
                            .flex_col()
                            .items_center()
                            .justify_center()
                            .gap(px(16.0))
                            .child(cover_art_reactive(
                                move || s_c.current_track().map(|t| t.cover).unwrap_or_default(),
                                210.0,
                                18.0,
                                None,
                            ))
                            .child(
                                view()
                                    .flex_col()
                                    .items_center()
                                    .gap(px(4.0))
                                    .max_w_full()
                                    .child(
                                        text(move || {
                                            let clean = s_t.clean_titles.get();
                                            s_t.current_track()
                                                .map(|t| t.display_title(clean).to_owned())
                                                .unwrap_or_else(|| "尚未开始播放".into())
                                        })
                                        .text_size(px(24.0))
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(on_surface())
                                        .truncate(),
                                    )
                                    .child(
                                        text(move || {
                                            let q = s_a.quality_label.get();
                                            match s_a.current_track() {
                                                Some(t) if !q.is_empty() => {
                                                    format!("{}  ·  {}", t.artist, q)
                                                }
                                                Some(t) => t.artist,
                                                None => "点击右侧歌单开始播放".into(),
                                            }
                                        })
                                        .text_size(px(16.0))
                                        .text_color(on_surface_variant())
                                        .truncate(),
                                    ),
                            )
                    })
                    .otherwise(move || {
                        let s_lt = s_lyrics_title.clone();
                        view()
                            .flex_1()
                            .flex_col()
                            .items_center()
                            .justify_center()
                            .gap(px(14.0))
                            .px_4()
                            .child(icon(Icon::Lyrics, 42.0, primary_hsla()))
                            .child(
                                text(move || {
                                    let clean = s_lt.clean_titles.get();
                                    s_lt.current_track()
                                        .map(|t| t.display_title(clean).to_owned())
                                        .unwrap_or_else(|| "暂无正在播放曲目".into())
                                })
                                .text_size(px(24.0))
                                .font_weight(FontWeight::BOLD)
                                .text_color(primary())
                                .truncate(),
                            )
                            .child(
                                text("驾驶安全提示：当前曲目暂无同步歌词")
                                    .text_size(px(17.0))
                                    .text_color(on_surface_variant()),
                            )
                    }),
                )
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
                                .active(|s| s.opacity(0.75))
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
                                .active(|s| s.opacity(0.8))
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
                                .active(|s| s.opacity(0.75))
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
                        .child(render_track_list(store, Density::Driving)),
                ),
        )
}

// ============================================================================
// 3. ANDROID MOBILE SHELL (Narrow Single-Column · 56px Touch · Full-Screen Sheet)
// ============================================================================

fn render_mobile_layout(store: AppStore) -> impl IntoElement {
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

fn render_mobile_fullscreen_sheet(store: AppStore) -> impl IntoElement {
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

// ============================================================================
// SHARED SLIDERS (Native draggable `nsh_base::slider`)
// ============================================================================

fn progress_slider(store: AppStore, thick: bool) -> impl IntoElement {
    let s_val = store.clone();
    let s_max = store.clone();
    let s_chg = store.clone();
    let s_end = store.clone();

    let track_cls = if thick {
        "h-8 justify-center"
    } else {
        "h-6 justify-center"
    };
    let indicator_cls = if thick {
        "h-3 rounded-full bg-[#30353A]"
    } else {
        "h-1.5 rounded-full bg-[#30353A]"
    };
    let thumb_cls = if thick {
        "size-6 rounded-full bg-[#89CEFF] active:scale-125"
    } else {
        "size-3.5 rounded-full bg-[#89CEFF] hover:scale-125 active:scale-125"
    };

    view()
        .flex_1()
        .child(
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
                    s_chg.scrub_preview_secs.set(Some(v.end().max(0.0).round() as u64));
                })
                .on_change_end(move |v: &SliderValue| {
                    s_end.seek_to(v.end().max(0.0).round() as u64);
                }),
        )
}

fn volume_slider(store: AppStore) -> impl IntoElement {
    let s_val = store.clone();
    let s_chg = store.clone();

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
                .track_class("h-6 justify-center")
                .indicator_class("h-1.5 rounded-full bg-[#30353A]")
                .range_class("rounded-full bg-[#89CEFF]")
                .thumb_class("size-3.5 rounded-full bg-[#89CEFF] hover:scale-125 active:scale-125")
                .on_change(move |v: &SliderValue| {
                    s_chg.set_volume((v.end() / 100.0) as f32);
                }),
        )
}

// ============================================================================
// SHARED WIDGETS: Folder Import, Folder List, Folder Pills, Toolbar, Track List
// ============================================================================

fn render_folder_import_box(store: AppStore) -> impl IntoElement {
    let s_val = store.clone();
    let s_chg = store.clone();
    let s_sub = store.clone();
    let s_btn = store.clone();

    view()
        .flex_col()
        .gap_2()
        .child(
            text("导入收藏夹")
                .text_size(px(13.0))
                .font_weight(FontWeight::MEDIUM)
                .text_color(on_surface_variant()),
        )
        .child(
            view()
                .flex_row()
                .gap_2()
                .child(
                    input()
                        .flex_1()
                        .px_3()
                        .py(px(8.0))
                        .rounded(px(8.0))
                        .bg(bg_surface_highest())
                        .border_1()
                        .border_color(outline_variant())
                        .text_color(on_surface())
                        .value(move || s_val.folder_input.get())
                        .placeholder("收藏夹 ID / ml号 / 链接")
                        .on_change(move |v: &str| s_chg.folder_input.set(v.to_owned()))
                        .on_submit(move |_: &str| s_sub.import_folder_from_input()),
                )
                .child(primary_pill_btn(
                    "导入",
                    None,
                    move || s_btn.import_folder_from_input(),
                )),
        )
}

fn render_folder_list(store: AppStore) -> impl IntoElement {
    let s_empty = store.clone();
    let s_items = store.clone();
    let s_row = store.clone();

    view().flex_col().gap(px(4.0)).child(
        when(move || s_empty.folders.get().is_empty(), move || {
            view()
                .p_3()
                .rounded(px(10.0))
                .bg(bg_surface_container())
                .child(
                    text("暂无收藏夹：可登录 B站自动同步我创建的收藏夹，或在上方粘贴公开收藏夹 ID。")
                        .text_size(px(12.0))
                        .text_color(on_surface_variant()),
                )
        })
        .otherwise(move || {
            let s_i = s_items.clone();
            let s_r = s_row.clone();
            view().flex_col().gap(px(4.0)).child(each(
                move || s_i.folders.get(),
                |f: &FavFolder| f.id,
                move |folder_sig, _| {
                    let s_sel = s_r.clone();
                    let s_ico_sel = s_r.clone();
                    let s_cnt_sel = s_r.clone();
                    let s_click = s_r.clone();
                    let s_del = s_r.clone();
                    view()
                        .flex_row()
                        .items_center()
                        .gap_1()
                        .pl(px(10.0))
                        .pr(px(6.0))
                        .rounded(px(8.0))
                        .bg(move || {
                            if s_sel.selected_folder_id.get() == Some(folder_sig.get().id) {
                                secondary_container()
                            } else {
                                bg_surface_low()
                            }
                        })
                        .child(
                            view()
                                .flex_1()
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .gap_2()
                                .py(px(9.0))
                                .overflow_hidden()
                                .active(|s| s.opacity(0.75))
                                .on_press(move || {
                                    s_click.select_folder(folder_sig.get_untracked().id)
                                })
                                .child(
                                    view()
                                        .flex_1()
                                        .flex_row()
                                        .items_center()
                                        .gap_2()
                                        .overflow_hidden()
                                        .child(icon_reactive(
                                            || Icon::LibraryMusic,
                                            17.0,
                                            move || {
                                                if s_ico_sel.selected_folder_id.get()
                                                    == Some(folder_sig.get().id)
                                                {
                                                    primary_hsla()
                                                } else {
                                                    on_surface_variant_hsla()
                                                }
                                            },
                                        ))
                                        .child(
                                            text(move || folder_sig.get().title)
                                                .flex_1()
                                                .text_size(px(13.5))
                                                .font_weight(FontWeight::MEDIUM)
                                                .text_color(on_surface())
                                                .truncate(),
                                        ),
                                )
                                .child(
                                    text(move || format!("{}", folder_sig.get().media_count))
                                        .text_size(px(12.0))
                                        .tabular_nums()
                                        .text_color(move || {
                                            if s_cnt_sel.selected_folder_id.get()
                                                == Some(folder_sig.get().id)
                                            {
                                                primary()
                                            } else {
                                                on_surface_variant()
                                            }
                                        }),
                                ),
                        )
                        .child(
                            view()
                                .w(px(26.0))
                                .h(px(26.0))
                                .rounded(px(6.0))
                                .items_center()
                                .justify_center()
                                .active(|s| s.opacity(0.5))
                                .on_press(move || {
                                    s_del.remove_folder(folder_sig.get_untracked().id)
                                })
                                .child(icon(Icon::Close, 14.0, on_surface_variant_hsla())),
                        )
                },
            ))
        }),
    )
}

fn render_horizontal_folder_pills(store: AppStore, driving: bool) -> impl IntoElement {
    let s_list = store.clone();
    let s_each = store.clone();
    let s_empty = store.clone();

    scroll().horizontal().child(
        view()
            .flex_row()
            .items_center()
            .gap(px(if driving { 12.0 } else { 8.0 }))
            .child(when(move || s_empty.folders.get().is_empty(), move || {
                text("暂无收藏夹 · 点击右上角登录或导入")
                    .text_size(px(if driving { 16.0 } else { 13.0 }))
                    .text_color(on_surface_variant())
            }))
            .child(each(
                move || s_list.folders.get(),
                |f: &FavFolder| f.id,
                move |folder_sig, _| {
                    let s_sel = s_each.clone();
                    let s_txt = s_each.clone();
                    let s_ico = s_each.clone();
                    let s_click = s_each.clone();
                    view()
                        .flex_row()
                        .items_center()
                        .gap(px(if driving { 10.0 } else { 6.0 }))
                        .px(px(if driving { 22.0 } else { 16.0 }))
                        .py(px(if driving { 15.0 } else { 9.0 }))
                        .flex_shrink_0()
                        .rounded(px(if driving { 14.0 } else { 999.0 }))
                        .border_1()
                        .border_color(outline_variant())
                        .bg(move || {
                            if s_sel.selected_folder_id.get() == Some(folder_sig.get().id) {
                                primary()
                            } else {
                                bg_surface_high()
                            }
                        })
                        .active(|s| s.opacity(0.78))
                        .on_press(move || s_click.select_folder(folder_sig.get_untracked().id))
                        .child(icon_reactive(
                            || Icon::LibraryMusic,
                            if driving { 20.0 } else { 15.0 },
                            move || {
                                if s_ico.selected_folder_id.get() == Some(folder_sig.get().id) {
                                    on_primary_hsla()
                                } else {
                                    on_surface_variant_hsla()
                                }
                            },
                        ))
                        .child(
                            text(move || {
                                let f = folder_sig.get();
                                format!("{} · {}", f.title, f.media_count)
                            })
                            .text_size(px(if driving { 18.0 } else { 13.0 }))
                            .font_weight(FontWeight::SEMIBOLD)
                            .tabular_nums()
                            .text_color(move || {
                                if s_txt.selected_folder_id.get() == Some(folder_sig.get().id) {
                                    on_primary()
                                } else {
                                    on_surface()
                                }
                            }),
                        )
                },
            )),
    )
}

fn render_tracks_toolbar(store: AppStore, density: Density) -> impl IntoElement {
    let s_title = store.clone();
    let s_count = store.clone();
    let s_clean = store.clone();
    let s_clean_lbl = store.clone();
    let s_play_all = store.clone();
    let s_search_v = store.clone();
    let s_search_c = store.clone();

    let is_desktop_d = density == Density::Desktop;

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
                            .text_size(px(if is_desktop_d { 24.0 } else { 18.0 }))
                            .font_weight(FontWeight::BOLD)
                            .text_color(on_surface()),
                        )
                        .child(
                            text(move || {
                                let n = s_count.tracks.get().len();
                                if is_desktop_d {
                                    format!("{n} 首 · 桌面高密度 48px")
                                } else {
                                    format!("{n} 首")
                                }
                            })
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
                        .value(move || s_search_v.search_query.get())
                        .placeholder("搜索歌名 / UP主 / BV号...")
                        .on_change(move |v: &str| s_search_c.search_query.set(v.to_owned())),
                ),
        )
}

fn render_track_list(store: AppStore, density: Density) -> impl IntoElement {
    let s_empty = store.clone();
    let s_items = store.clone();
    let s_row = store.clone();
    let is_driving = density == Density::Driving;
    let is_desktop_d = density == Density::Desktop;

    view()
        .flex_col()
        .gap(px(if is_driving { 12.0 } else { 6.0 }))
        .child(
            when(move || s_empty.filtered_tracks().is_empty(), move || {
                view()
                    .p(px(24.0))
                    .rounded(px(12.0))
                    .bg(bg_surface_low())
                    .border_1()
                    .border_color(outline_variant())
                    .child(
                        text("当前列表为空 · 请先选择或导入 B站收藏夹")
                            .text_size(px(if is_driving { 18.0 } else { 14.0 }))
                            .text_color(on_surface_variant()),
                    )
            })
            .otherwise(move || {
                let s_i = s_items.clone();
                let s_r = s_row.clone();
                view()
                    .flex_col()
                    .gap(px(if is_driving { 12.0 } else { 5.0 }))
                    .child(each(
                        move || s_i.filtered_tracks(),
                        |t: &Track| t.id.clone(),
                        move |track_sig, _idx_sig| {
                            let s_bg = s_r.clone();
                            let s_brd = s_r.clone();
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
                                .min_h(px(density.row_min_height()))
                                .px(px(if is_driving { 18.0 } else { 12.0 }))
                                .py(px(if is_driving { 12.0 } else { 6.0 }))
                                .gap(px(if is_driving { 16.0 } else { 12.0 }))
                                .rounded(px(if is_driving { 14.0 } else { 10.0 }))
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
                                        .gap(px(if is_driving { 14.0 } else { 10.0 }))
                                        .overflow_hidden()
                                        .child(cover_art_reactive(
                                            move || track_sig.get().cover,
                                            density.cover_thumb_size(),
                                            if is_driving { 10.0 } else { 6.0 },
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
                                                    .text_size(px(density.title_size()))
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
                                                    .text_size(px(density.subtitle_size()))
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
                                        .w(px(if is_driving { 64.0 } else { 54.0 }))
                                        .text_size(px(if is_driving { 16.0 } else { 12.5 }))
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
                                                s_l.show_lyrics_drawer.set(true);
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

// ============================================================================
// 4. ACCOUNT & SETTINGS PANEL (Restyled to Stitch Ocean Cyan Dark Palette)
// ============================================================================

fn render_account_panel(store: AppStore) -> impl IntoElement {
    let s_sess = store.clone();
    let s_qr_start = store.clone();
    let s_qr_show = store.clone();
    let s_qr_copy = store.clone();
    let s_qr_stat = store.clone();
    let s_ck_val = store.clone();
    let s_ck_chg = store.clone();
    let s_ck_btn = store.clone();
    let s_logout = store.clone();
    let s_sync_f = store.clone();
    let s_cache_lbl = store.clone();
    let s_cache_clr = store.clone();
    let s_export = store.clone();
    let s_upd_chk = store.clone();
    let s_upd_lbl = store.clone();
    let s_upd_web = store.clone();
    let s_m_auto = store.clone();
    let s_m_desk = store.clone();
    let s_m_mob = store.clone();
    let s_m_car = store.clone();

    scroll().flex_1().bg(bg_surface()).child(
        view()
            .flex_col()
            .p(px(24.0))
            .gap(px(18.0))
            .child(
                settings_card("B站账号登录")
                    .child(
                        text(move || match s_sess.session.get() {
                            Some(s) if s.is_logged_in() => {
                                format!("当前登录：{} (UID: {})", s.username, s.mid)
                            }
                            _ => "未登录（公开收藏夹无需登录，直接输入 ID 即可播放）".into(),
                        })
                        .text_size(px(14.0))
                        .text_color(on_surface_variant()),
                    )
                    .child(
                        view()
                            .flex_row()
                            .flex_wrap()
                            .gap_2()
                            .child(primary_pill_btn(
                                "发起 B站二维码登录",
                                None,
                                move || s_qr_start.start_qr_login(),
                            ))
                            .child(secondary_pill_btn(
                                move || "同步我的收藏夹".into(),
                                move || s_sync_f.refresh_account_and_folders(),
                            ))
                            .child(secondary_pill_btn(
                                move || "退出登录".into(),
                                move || s_logout.logout(),
                            )),
                    )
                    .child(when(
                        move || {
                            s_qr_show.qr_session.get().is_some()
                                || !s_qr_show.qr_status.get().is_empty()
                        },
                        move || {
                            let s_c = s_qr_copy.clone();
                            let s_st = s_qr_stat.clone();
                            let s_qr_img = s_qr_copy.clone();
                            view()
                                .flex_row()
                                .flex_wrap()
                                .items_center()
                                .p_4()
                                .gap_4()
                                .rounded(px(12.0))
                                .bg(bg_surface_container())
                                .border_1()
                                .border_color(outline_variant())
                                .child(when(move || s_qr_img.qr_session.get().is_some(), {
                                    let s_qr_reactive = s_qr_copy.clone();
                                    move || render_qr_code(s_qr_reactive.clone(), 200.0)
                                }))
                                .child(
                                    view()
                                        .flex_1()
                                        .flex_col()
                                        .items_start()
                                        .gap_3()
                                        .child(
                                            text(move || s_st.qr_status.get())
                                                .text_size(px(13.0))
                                                .font_weight(FontWeight::MEDIUM)
                                                .text_color(on_surface()),
                                        )
                                        .child(when(
                                            move || s_c.qr_session.get().is_some(),
                                            move || {
                                                let s_btn = s_c.clone();
                                                primary_pill_btn(
                                                    "复制登录链接到剪贴板",
                                                    None,
                                                    move || {
                                                        if let Some(qr) =
                                                            s_btn.qr_session.get_untracked()
                                                        {
                                                            let _ = set_clipboard_text(qr.url);
                                                            s_btn.status_message.set(
                                                                "已复制 B站登录链接，请用手机 B站打开确认"
                                                                    .into(),
                                                            );
                                                        }
                                                    },
                                                )
                                            },
                                        )),
                                )
                        },
                    ))
                    .child(
                        view()
                            .flex_row()
                            .gap_2()
                            .child(
                                input()
                                    .flex_1()
                                    .px_3()
                                    .py(px(9.0))
                                    .rounded(px(10.0))
                                    .bg(bg_surface_highest())
                                    .border_1()
                                    .border_color(outline_variant())
                                    .text_color(on_surface())
                                    .masked(true)
                                    .value(move || s_ck_val.cookie_input.get())
                                    .placeholder("或直接粘贴 SESSDATA / Cookie 登录")
                                    .on_change(move |v: &str| {
                                        s_ck_chg.cookie_input.set(v.to_owned())
                                    }),
                            )
                            .child(secondary_pill_btn(
                                move || "Cookie 登录".into(),
                                move || s_ck_btn.login_with_cookie_input(),
                            )),
                    ),
            )
            .child(
                settings_card("三端显示模式（Windows / Android / 海豹06EV 车机）").child(
                    view()
                        .flex_row()
                        .flex_wrap()
                        .gap_2()
                        .child(mode_select_btn(s_m_auto, DeviceLayout::Auto, "自动适配"))
                        .child(mode_select_btn(
                            s_m_desk,
                            DeviceLayout::Desktop,
                            "Windows 桌面模式",
                        ))
                        .child(mode_select_btn(
                            s_m_mob,
                            DeviceLayout::Mobile,
                            "Android 手机模式",
                        ))
                        .child(mode_select_btn(
                            s_m_car,
                            DeviceLayout::Car,
                            "海豹06EV 车机模式",
                        )),
                ),
            )
            .child(
                settings_card("离线缓存与多端同步")
                    .child(
                        view()
                            .flex_row()
                            .items_center()
                            .gap_2()
                            .child(icon(Icon::CloudDone, 18.0, tertiary_hsla()))
                            .child(
                                text(move || format!("本地音频缓存：{}", s_cache_lbl.cache_summary()))
                                    .text_size(px(14.0))
                                    .tabular_nums()
                                    .text_color(on_surface()),
                            ),
                    )
                    .child(
                        view()
                            .flex_row()
                            .flex_wrap()
                            .gap_2()
                            .child(secondary_pill_btn(
                                move || "清理本地音频缓存".into(),
                                move || s_cache_clr.clear_cache(),
                            ))
                            .child(secondary_pill_btn(
                                move || "复制多端同步配置".into(),
                                move || s_export.copy_sync_config(),
                            )),
                    ),
            )
            .child(
                settings_card("应用更新（nsh/updater）")
                    .child(
                        text(format!(
                            "当前版本：v{} · 更新源：GitHub (wjyugutou/apm-rust)",
                            env!("CARGO_PKG_VERSION")
                        ))
                        .text_size(px(14.0))
                        .tabular_nums()
                        .text_color(on_surface_variant()),
                    )
                    .child(
                        view()
                            .flex_row()
                            .flex_wrap()
                            .gap_2()
                            .child(
                                view()
                                    .px(px(16.0))
                                    .py(px(9.0))
                                    .rounded_full()
                                    .bg(primary())
                                    .active(|s| s.opacity(0.8))
                                    .on_press(move || s_upd_chk.check_for_updates())
                                    .child(
                                        text(move || {
                                            if s_upd_lbl.checking_update.get() {
                                                "检查中..."
                                            } else {
                                                "检查更新"
                                            }
                                        })
                                        .text_size(px(13.0))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(on_primary()),
                                    ),
                            )
                            .child(secondary_pill_btn(
                                move || "打开发布页".into(),
                                move || s_upd_web.open_releases_page(),
                            )),
                    ),
            ),
    )
}

fn settings_card(title: &'static str) -> View {
    view()
        .flex_col()
        .p(px(20.0))
        .gap_3()
        .rounded(px(14.0))
        .border_1()
        .border_color(outline_variant())
        .bg(bg_surface_low())
        .child(
            text(title)
                .text_size(px(16.0))
                .font_weight(FontWeight::BOLD)
                .text_color(on_surface()),
        )
}

fn mode_select_btn(store: AppStore, target: DeviceLayout, label: &'static str) -> impl IntoElement {
    let s_bg = store.clone();
    let s_fg = store.clone();
    let s_clk = store;
    view()
        .px(px(16.0))
        .py(px(9.0))
        .rounded_full()
        .border_1()
        .border_color(outline_variant())
        .bg(move || {
            if s_bg.layout_mode.get() == target {
                primary()
            } else {
                bg_surface_high()
            }
        })
        .active(|s| s.opacity(0.78))
        .on_press(move || s_clk.set_layout_mode(target))
        .child(
            text(label)
                .text_size(px(13.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(move || {
                    if s_fg.layout_mode.get() == target {
                        on_primary()
                    } else {
                        on_surface()
                    }
                }),
        )
}

fn render_qr_code(store: AppStore, size_pt: f32) -> impl IntoElement {
    view()
        .p_2()
        .rounded(px(10.0))
        .bg(white())
        .items_center()
        .justify_center()
        .child(
            canvas(move || {
                let mut painter = Painter::new()
                    .fill_style(white())
                    .fill_rect(0.0, 0.0, size_pt, size_pt);

                if let Some(qr_session) = store.qr_session.get()
                    && let Ok(qr) = encode_qr(&qr_session.url)
                {
                    const QUIET_MODULES: f32 = 2.0;
                    let total = qr.width as f32 + QUIET_MODULES * 2.0;
                    let cell = size_pt / total;
                    painter = painter.fill_style(black());

                    for y in 0..qr.width {
                        let y0 = (y as f32 + QUIET_MODULES) * cell;
                        let y1 = ((y + 1) as f32 + QUIET_MODULES) * cell;
                        let h = y1 - y0 + 0.15;
                        let mut x = 0;
                        while x < qr.width {
                            if !qr.is_dark(x, y) {
                                x += 1;
                                continue;
                            }
                            let start = x;
                            while x < qr.width && qr.is_dark(x, y) {
                                x += 1;
                            }
                            let x0 = (start as f32 + QUIET_MODULES) * cell;
                            let x1 = (x as f32 + QUIET_MODULES) * cell;
                            painter = painter.fill_rect(x0, y0, x1 - x0, h);
                        }
                    }
                } else {
                    painter = painter
                        .fill_color(error_hsla())
                        .fill_rect(12.0, 12.0, 16.0, 16.0);
                }
                painter
            })
            .w(px(size_pt))
            .h(px(size_pt)),
        )
}

// ============================================================================
// MICRO PRIMITIVES
// ============================================================================

fn primary_pill_btn(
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
        .active(|s| s.opacity(0.8))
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

fn secondary_pill_btn(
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
        .active(|s| s.opacity(0.75))
        .on_press(on_click)
        .child(
            text(label)
                .text_size(px(13.0))
                .font_weight(FontWeight::MEDIUM)
                .text_color(on_surface()),
        )
}

fn icon_btn<C: IntoElement>(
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
        .items_center()
        .justify_center()
        .active(|s| s.opacity(0.75))
        .on_press(on_click)
        .child(content())
}
