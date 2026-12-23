use apm_core::{DeviceLayout, FavFolder, Track, encode_qr, format_duration};
use nsh_base::theme;
use nsh_core::element::input;
use nsh_core::prelude::*;

use crate::store::{AppStore, MobileTab};

// Cockpit dark theme colors tailored for BYD Seal 06 EV 12.8" DiLink 100 night/day readability.
fn car_bg() -> AdaptiveColor {
    rgb(0x0B101B).into()
}
fn car_card() -> AdaptiveColor {
    rgb(0x151E30).into()
}
fn car_card_active() -> AdaptiveColor {
    rgb(0x1E3A5F).into()
}
fn car_border() -> AdaptiveColor {
    rgb(0x26344E).into()
}
fn car_accent() -> AdaptiveColor {
    rgb(0x38BDF8).into()
}
fn car_fg() -> AdaptiveColor {
    rgb(0xF8FAFC).into()
}
fn car_muted() -> AdaptiveColor {
    rgb(0x94A3B8).into()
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

    let is_car = {
        let r = resolved_layout.clone();
        move || r() == DeviceLayout::Car
    };

    let s_bg = is_car.clone();
    let s_fg = is_car.clone();

    view()
        .flex_1()
        .flex_col()
        .bg(move || if s_bg() { car_bg() } else { theme().background })
        .text_color(move || if s_fg() { car_fg() } else { theme().foreground })
        .child(
            view()
                .flex_1()
                .flex_col()
                .p_safe_area()
                .child(render_top_bar(store.clone(), resolved_layout.clone()))
                .child(
                    when(
                        {
                            let s = store.clone();
                            move || s.show_account_panel.get()
                        },
                        {
                            let s = store.clone();
                            move || render_account_panel(s.clone())
                        },
                    )
                    .otherwise({
                        let s = store.clone();
                        let r = resolved_layout.clone();
                        move || {
                            let s_car = s.clone();
                            let s_desk = s.clone();
                            let s_mob = s.clone();
                            let r_car = r.clone();
                            let r_desk = r.clone();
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
                        }
                    }),
                ),
        )
}

fn render_top_bar(
    store: AppStore,
    resolved: impl Fn() -> DeviceLayout + Clone + 'static,
) -> impl IntoElement {
    let is_car_bar = {
        let r = resolved.clone();
        move || r() == DeviceLayout::Car
    };
    let is_car_border = is_car_bar.clone();
    let is_car_badge = is_car_bar.clone();

    let s_mode = store.clone();
    let s_mode_label = store.clone();
    let s_acct = store.clone();
    let s_acct_label = store.clone();
    let s_status = store.clone();

    view()
        .flex_row()
        .items_center()
        .justify_between()
        .px_4()
        .py_3()
        .gap_3()
        .border_b_1()
        .border_color(move || if is_car_border() { car_border() } else { theme().border })
        .bg(move || if is_car_bar() { car_card() } else { theme().card })
        .child(
            view()
                .flex_1()
                .flex_col()
                .gap_1()
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap_2()
                        .child(
                            text("APM 收藏夹播放器")
                                .text_size(px(18.0))
                                .font_weight(FontWeight::BOLD),
                        )
                        .child(
                            view()
                                .px_2()
                                .py_1()
                                .rounded_md()
                                .bg(move || {
                                    if is_car_badge() {
                                        car_card_active()
                                    } else {
                                        theme().secondary
                                    }
                                })
                                .child(
                                    text(move || match resolved() {
                                        DeviceLayout::Car => "海豹06EV 车机",
                                        DeviceLayout::Desktop => "Windows 桌面",
                                        DeviceLayout::Mobile => "Android 手机",
                                        DeviceLayout::Auto => "自动",
                                    })
                                    .text_size(px(12.0)),
                                ),
                        ),
                )
                .child(
                    text(move || s_status.status_message.get())
                        .text_size(px(12.0))
                        .text_color(move || theme().muted_foreground),
                ),
        )
        .child(
            view()
                .flex_row()
                .items_center()
                .gap_2()
                .child(pill_button(
                    move || format!("视图:{}", s_mode_label.layout_mode.get().label()),
                    false,
                    move || s_mode.cycle_layout_mode(),
                ))
                .child(pill_button(
                    move || {
                        if s_acct_label.show_account_panel.get() {
                            "返回播放器".into()
                        } else if let Some(sess) = s_acct_label.session.get() {
                            if sess.username.is_empty() {
                                "已登录".into()
                            } else {
                                sess.username
                            }
                        } else {
                            "登录/设置".into()
                        }
                    },
                    true,
                    move || {
                        let cur = s_acct.show_account_panel.get_untracked();
                        s_acct.show_account_panel.set(!cur);
                    },
                )),
        )
}

// ============================================================================
// 1. DESKTOP LAYOUT (Windows / macOS / Linux)
// ============================================================================

fn render_desktop_layout(store: AppStore) -> impl IntoElement {
    view()
        .flex_1()
        .flex_col()
        .child(
            view()
                .flex_1()
                .flex_row()
                .child(
                    // Left sidebar: folder import + favorites list
                    view()
                        .w(px(280.0))
                        .flex_col()
                        .border_r_1()
                        .border_color(move || theme().border)
                        .bg(move || theme().sidebar)
                        .p_3()
                        .gap_3()
                        .child(render_folder_import_box(store.clone()))
                        .child(
                            scroll()
                                .flex_1()
                                .child(render_folder_list(store.clone(), false)),
                        ),
                )
                .child(
                    // Main track list area
                    view()
                        .flex_1()
                        .flex_col()
                        .p_4()
                        .gap_3()
                        .child(render_tracks_toolbar(store.clone(), false))
                        .child(
                            scroll()
                                .flex_1()
                                .child(render_track_list(store.clone(), false)),
                        ),
                ),
        )
        .child(render_desktop_player_bar(store))
}

fn render_desktop_player_bar(store: AppStore) -> impl IntoElement {
    let s_title = store.clone();
    let s_meta = store.clone();
    let s_time = store.clone();
    let s_mode = store.clone();
    let s_mode_lbl = store.clone();
    let s_prev = store.clone();
    let s_play = store.clone();
    let s_play_lbl = store.clone();
    let s_next = store.clone();
    let s_seek_back = store.clone();
    let s_seek_fwd = store.clone();
    let s_vol_down = store.clone();
    let s_vol_up = store.clone();
    let s_vol_lbl = store.clone();

    view()
        .flex_row()
        .items_center()
        .justify_between()
        .px_4()
        .py_3()
        .gap_4()
        .border_t_1()
        .border_color(move || theme().border)
        .bg(move || theme().card)
        .child(
            view()
                .w(px(260.0))
                .flex_col()
                .gap_1()
                .child(
                    text(move || {
                        let clean = s_title.clean_titles.get();
                        s_title
                            .current_track()
                            .map(|t| t.display_title(clean).to_owned())
                            .unwrap_or_else(|| "未选择歌曲".into())
                    })
                    .text_size(px(15.0))
                    .font_weight(FontWeight::SEMIBOLD),
                )
                .child(
                    text(move || {
                        let q = s_meta.quality_label.get();
                        match s_meta.current_track() {
                            Some(t) if !q.is_empty() => format!("{} · {}", t.artist, q),
                            Some(t) => t.artist,
                            None => "从收藏夹选择歌曲开始播放".into(),
                        }
                    })
                    .text_size(px(12.0))
                    .text_color(move || theme().muted_foreground),
                ),
        )
        .child(
            view()
                .flex_1()
                .flex_col()
                .items_center()
                .gap_2()
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap_2()
                        .child(pill_button(
                            move || s_mode_lbl.play_mode.get().label().into(),
                            false,
                            move || s_mode.cycle_play_mode(),
                        ))
                        .child(pill_button(
                            move || "-15s".into(),
                            false,
                            move || s_seek_back.seek_relative(-15),
                        ))
                        .child(pill_button(
                            move || "上一首".into(),
                            false,
                            move || s_prev.prev_track(),
                        ))
                        .child(pill_button(
                            move || {
                                if s_play_lbl.is_buffering.get() {
                                    "缓冲中...".into()
                                } else if s_play_lbl.is_playing.get() {
                                    "暂停".into()
                                } else {
                                    "播放".into()
                                }
                            },
                            true,
                            move || s_play.toggle_play_pause(),
                        ))
                        .child(pill_button(
                            move || "下一首".into(),
                            false,
                            move || s_next.next_track(false),
                        ))
                        .child(pill_button(
                            move || "+15s".into(),
                            false,
                            move || s_seek_fwd.seek_relative(15),
                        )),
                )
                .child(
                    text(move || {
                        format!(
                            "{} / {}",
                            format_duration(s_time.position_secs.get()),
                            format_duration(s_time.duration_secs.get())
                        )
                    })
                    .text_size(px(12.0))
                    .text_color(move || theme().muted_foreground),
                ),
        )
        .child(
            view()
                .flex_row()
                .items_center()
                .gap_2()
                .child(pill_button(
                    move || "音量-".into(),
                    false,
                    move || s_vol_down.adjust_volume(-0.1),
                ))
                .child(
                    text(move || format!("{}%", (s_vol_lbl.volume.get() * 100.0).round() as u32))
                        .text_size(px(13.0)),
                )
                .child(pill_button(
                    move || "音量+".into(),
                    false,
                    move || s_vol_up.adjust_volume(0.1),
                )),
        )
}

// ============================================================================
// 2. MOBILE LAYOUT (Android Portrait)
// ============================================================================

fn render_mobile_layout(store: AppStore) -> impl IntoElement {
    let tab_bar = view()
        .flex_row()
        .items_center()
        .justify_around()
        .px_2()
        .py_2()
        .border_b_1()
        .border_color(move || theme().border)
        .child(mobile_tab_btn(store.clone(), MobileTab::Favorites))
        .child(mobile_tab_btn(store.clone(), MobileTab::Tracks))
        .child(mobile_tab_btn(store.clone(), MobileTab::NowPlaying))
        .child(mobile_tab_btn(store.clone(), MobileTab::Account));

    let s1 = store.clone();
    let s2 = store.clone();
    let s3 = store.clone();
    let s_fav = store.clone();
    let s_trk = store.clone();
    let s_now = store.clone();
    let s_acc = store.clone();

    let body = when(move || s1.mobile_tab.get() == MobileTab::Favorites, move || {
        view()
            .flex_1()
            .flex_col()
            .p_3()
            .gap_3()
            .child(render_folder_import_box(s_fav.clone()))
            .child(scroll().flex_1().child(render_folder_list(s_fav.clone(), false)))
    })
    .otherwise(move || {
        let s2_inner = s2.clone();
        let s3_inner = s3.clone();
        let s_trk_inner = s_trk.clone();
        let s_now_inner = s_now.clone();
        let s_acc_inner = s_acc.clone();
        when(
            move || s2_inner.mobile_tab.get() == MobileTab::Tracks,
            move || {
                view()
                    .flex_1()
                    .flex_col()
                    .p_3()
                    .gap_3()
                    .child(render_tracks_toolbar(s_trk_inner.clone(), false))
                    .child(
                        scroll()
                            .flex_1()
                            .child(render_track_list(s_trk_inner.clone(), false)),
                    )
            },
        )
        .otherwise(move || {
            let s3_i = s3_inner.clone();
            let s_n = s_now_inner.clone();
            let s_a = s_acc_inner.clone();
            when(
                move || s3_i.mobile_tab.get() == MobileTab::NowPlaying,
                move || render_now_playing_card(s_n.clone(), false),
            )
            .otherwise(move || render_account_panel(s_a.clone()))
        })
    });

    view()
        .flex_1()
        .flex_col()
        .child(tab_bar)
        .child(body)
        .child(render_mobile_mini_player(store))
}

fn mobile_tab_btn(store: AppStore, tab: MobileTab) -> impl IntoElement {
    let s_active = store.clone();
    let s_text = store.clone();
    let s_click = store.clone();
    view()
        .px_3()
        .py_2()
        .rounded_lg()
        .bg(move || {
            if s_active.mobile_tab.get() == tab {
                theme().primary
            } else {
                theme().secondary
            }
        })
        .active(|s| s.opacity(0.7))
        .on_press(move || s_click.mobile_tab.set(tab))
        .child(
            text(tab.label())
                .text_size(px(14.0))
                .text_color(move || {
                    if s_text.mobile_tab.get() == tab {
                        theme().primary_foreground
                    } else {
                        theme().secondary_foreground
                    }
                }),
        )
}

fn render_mobile_mini_player(store: AppStore) -> impl IntoElement {
    let s_title = store.clone();
    let s_open = store.clone();
    let s_play = store.clone();
    let s_play_lbl = store.clone();
    let s_next = store.clone();

    view()
        .flex_row()
        .items_center()
        .justify_between()
        .px_3()
        .py_3()
        .gap_2()
        .border_t_1()
        .border_color(move || theme().border)
        .bg(move || theme().card)
        .child(
            view()
                .flex_1()
                .on_press(move || s_open.mobile_tab.set(MobileTab::NowPlaying))
                .child(
                    text(move || {
                        let clean = s_title.clean_titles.get();
                        s_title
                            .current_track()
                            .map(|t| format!("♪ {}", t.display_title(clean)))
                            .unwrap_or_else(|| "♪ 未播放".into())
                    })
                    .text_size(px(15.0))
                    .font_weight(FontWeight::SEMIBOLD),
                ),
        )
        .child(pill_button(
            move || {
                if s_play_lbl.is_playing.get() {
                    "暂停".into()
                } else {
                    "播放".into()
                }
            },
            true,
            move || s_play.toggle_play_pause(),
        ))
        .child(pill_button(
            move || "下一首".into(),
            false,
            move || s_next.next_track(false),
        ))
}

// ============================================================================
// 3. CAR COCKPIT LAYOUT (2025 BYD Seal 06 EV · 12.8" DiLink 100 Landscape)
// ============================================================================

fn render_car_layout(store: AppStore) -> impl IntoElement {
    view()
        .flex_1()
        .flex_row()
        .p_4()
        .gap_4()
        .bg(car_bg())
        .child(
            // Left cockpit column: Now Playing + Giant Touch Controls
            view()
                .flex_1()
                .flex_col()
                .p_5()
                .gap_4()
                .rounded_2xl()
                .border_1()
                .border_color(car_border())
                .bg(car_card())
                .child(render_now_playing_card(store.clone(), true)),
        )
        .child(
            // Right cockpit column: Folder quick-switcher + Giant Track List
            view()
                .flex_1()
                .flex_col()
                .p_4()
                .gap_3()
                .rounded_2xl()
                .border_1()
                .border_color(car_border())
                .bg(car_card())
                .child(render_car_folder_strip(store.clone()))
                .child(
                    scroll()
                        .flex_1()
                        .child(render_track_list(store, true)),
                ),
        )
}

fn render_car_folder_strip(store: AppStore) -> impl IntoElement {
    let s_list = store.clone();
    let s_each = store.clone();

    view()
        .flex_row()
        .flex_wrap()
        .gap_2()
        .child(each(
            move || s_list.folders.get(),
            |f: &FavFolder| f.id,
            move |folder_sig, _| {
                let s_sel = s_each.clone();
                let s_click = s_each.clone();
                let s_del = s_each.clone();
                view()
                    .flex_row()
                    .items_center()
                    .gap_2()
                    .pl_4()
                    .pr_2()
                    .py_2()
                    .rounded_xl()
                    .border_1()
                    .border_color(car_border())
                    .bg(move || {
                        if s_sel.selected_folder_id.get() == Some(folder_sig.get().id) {
                            car_accent()
                        } else {
                            car_card_active()
                        }
                    })
                    .child(
                        view()
                            .py_1()
                            .active(|s| s.opacity(0.7))
                            .on_press(move || s_click.select_folder(folder_sig.get_untracked().id))
                            .child(
                                text(move || {
                                    let f = folder_sig.get();
                                    format!("{} ({})", f.title, f.media_count)
                                })
                                .text_size(px(16.0))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(car_fg()),
                            ),
                    )
                    .child(
                        view()
                            .px_2()
                            .py_1()
                            .rounded_md()
                            .active(|s| s.opacity(0.6))
                            .on_press(move || s_del.remove_folder(folder_sig.get_untracked().id))
                            .child(
                                text("×")
                                    .text_size(px(16.0))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(car_fg()),
                            ),
                    )
            },
        ))
}

fn render_now_playing_card(store: AppStore, car_mode: bool) -> impl IntoElement {
    let s_title = store.clone();
    let s_artist = store.clone();
    let s_time = store.clone();
    let s_prev = store.clone();
    let s_play = store.clone();
    let s_play_lbl = store.clone();
    let s_next = store.clone();
    let s_mode = store.clone();
    let s_mode_lbl = store.clone();
    let s_back = store.clone();
    let s_fwd = store.clone();

    let title_size = if car_mode { 28.0 } else { 22.0 };
    let btn_py = if car_mode { px(20.0) } else { px(14.0) };
    let btn_px = if car_mode { px(24.0) } else { px(18.0) };
    let btn_font = if car_mode { 20.0 } else { 16.0 };

    view()
        .flex_1()
        .flex_col()
        .justify_between()
        .p_3()
        .gap_4()
        .child(
            view()
                .flex_col()
                .gap_2()
                .child(
                    text(if car_mode {
                        "正在驾驶播放"
                    } else {
                        "正在播放"
                    })
                    .text_size(px(13.0))
                    .text_color(move || if car_mode { car_accent() } else { theme().primary }),
                )
                .child(
                    text(move || {
                        let clean = s_title.clean_titles.get();
                        s_title
                            .current_track()
                            .map(|t| t.display_title(clean).to_owned())
                            .unwrap_or_else(|| "尚未开始播放".into())
                    })
                    .text_size(px(title_size))
                    .font_weight(FontWeight::BOLD),
                )
                .child(
                    text(move || {
                        let q = s_artist.quality_label.get();
                        match s_artist.current_track() {
                            Some(t) if !q.is_empty() => format!("{}  ·  {}", t.artist, q),
                            Some(t) => t.artist,
                            None => "点击右侧歌单开始播放".into(),
                        }
                    })
                    .text_size(px(if car_mode { 18.0 } else { 15.0 }))
                    .text_color(move || {
                        if car_mode {
                            car_muted()
                        } else {
                            theme().muted_foreground
                        }
                    }),
                ),
        )
        .child(
            view()
                .flex_col()
                .gap_3()
                .child(
                    text(move || {
                        format!(
                            "{}  /  {}",
                            format_duration(s_time.position_secs.get()),
                            format_duration(s_time.duration_secs.get())
                        )
                    })
                    .text_size(px(if car_mode { 20.0 } else { 15.0 }))
                    .font_weight(FontWeight::SEMIBOLD),
                )
                .child(
                    // Primary oversized transport controls
                    view()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .gap_3()
                        .child(
                            view()
                                .flex_1()
                                .items_center()
                                .justify_center()
                                .px(btn_px)
                                .py(btn_py)
                                .rounded_xl()
                                .bg(move || {
                                    if car_mode {
                                        car_card_active()
                                    } else {
                                        theme().secondary
                                    }
                                })
                                .active(|s| s.opacity(0.7))
                                .on_press(move || s_prev.prev_track())
                                .child(
                                    text("上一首")
                                        .text_size(px(btn_font))
                                        .font_weight(FontWeight::SEMIBOLD),
                                ),
                        )
                        .child(
                            view()
                                .flex_1()
                                .items_center()
                                .justify_center()
                                .px(btn_px)
                                .py(btn_py)
                                .rounded_xl()
                                .bg(move || if car_mode { car_accent() } else { theme().primary })
                                .active(|s| s.opacity(0.7))
                                .on_press(move || s_play.toggle_play_pause())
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
                                    .text_size(px(btn_font))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(move || {
                                        if car_mode {
                                            car_bg()
                                        } else {
                                            theme().primary_foreground
                                        }
                                    }),
                                ),
                        )
                        .child(
                            view()
                                .flex_1()
                                .items_center()
                                .justify_center()
                                .px(btn_px)
                                .py(btn_py)
                                .rounded_xl()
                                .bg(move || {
                                    if car_mode {
                                        car_card_active()
                                    } else {
                                        theme().secondary
                                    }
                                })
                                .active(|s| s.opacity(0.7))
                                .on_press(move || s_next.next_track(false))
                                .child(
                                    text("下一首")
                                        .text_size(px(btn_font))
                                        .font_weight(FontWeight::SEMIBOLD),
                                ),
                        ),
                )
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .gap_2()
                        .child(pill_button(
                            move || "-15秒".into(),
                            false,
                            move || s_back.seek_relative(-15),
                        ))
                        .child(pill_button(
                            move || format!("模式: {}", s_mode_lbl.play_mode.get().label()),
                            false,
                            move || s_mode.cycle_play_mode(),
                        ))
                        .child(pill_button(
                            move || "+15秒".into(),
                            false,
                            move || s_fwd.seek_relative(15),
                        )),
                ),
        )
}

// ============================================================================
// SHARED WIDGETS: Folder Import, Folder List, Tracks Toolbar, Track Rows, Login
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
            text("收藏夹列表")
                .text_size(px(14.0))
                .font_weight(FontWeight::SEMIBOLD),
        )
        .child(
            view()
                .flex_row()
                .gap_2()
                .child(
                    input()
                        .flex_1()
                        .px_3()
                        .py_2()
                        .rounded_lg()
                        .border_1()
                        .border_color(move || theme().input)
                        .value(move || s_val.folder_input.get())
                        .placeholder("收藏夹 ID / ml号 / 链接")
                        .on_change(move |v: &str| s_chg.folder_input.set(v.to_owned()))
                        .on_submit(move |_: &str| s_sub.import_folder_from_input()),
                )
                .child(pill_button(
                    move || "导入".into(),
                    true,
                    move || s_btn.import_folder_from_input(),
                )),
        )
}

fn render_folder_list(store: AppStore, car_mode: bool) -> impl IntoElement {
    let s_empty = store.clone();
    let s_items = store.clone();
    let s_row = store.clone();

    view()
        .flex_col()
        .gap_2()
        .child(
            when(move || s_empty.folders.get().is_empty(), move || {
                view().p_3().child(
                    text("暂无收藏夹：可登录 B站自动同步我创建的收藏夹，或在上方粘贴公开收藏夹 ID。")
                        .text_size(px(13.0))
                        .text_color(move || theme().muted_foreground),
                )
            })
            .otherwise(move || {
                let s_i = s_items.clone();
                let s_r = s_row.clone();
                view().flex_col().gap_2().child(each(
                    move || s_i.folders.get(),
                    |f: &FavFolder| f.id,
                    move |folder_sig, _| {
                        let s_sel = s_r.clone();
                        let s_click = s_r.clone();
                        let s_del = s_r.clone();
                        view()
                            .flex_row()
                            .items_center()
                            .gap_1()
                            .pl_3()
                            .pr_2()
                            .rounded_lg()
                            .bg(move || {
                                if s_sel.selected_folder_id.get() == Some(folder_sig.get().id) {
                                    theme().accent
                                } else {
                                    theme().card
                                }
                            })
                            .child(
                                view()
                                    .flex_1()
                                    .flex_row()
                                    .items_center()
                                    .justify_between()
                                    .gap_2()
                                    .py(px(if car_mode { 16.0 } else { 10.0 }))
                                    .active(|s| s.opacity(0.7))
                                    .on_press(move || {
                                        s_click.select_folder(folder_sig.get_untracked().id)
                                    })
                                    .child(
                                        text(move || folder_sig.get().title)
                                            .flex_1()
                                            .text_size(px(if car_mode { 17.0 } else { 14.0 }))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(
                                        text(move || format!("{}", folder_sig.get().media_count))
                                            .text_size(px(12.0))
                                            .text_color(move || theme().muted_foreground),
                                    ),
                            )
                            .child(
                                view()
                                    .px_2()
                                    .py_1()
                                    .rounded_md()
                                    .active(|s| s.opacity(0.5))
                                    .on_press(move || {
                                        s_del.remove_folder(folder_sig.get_untracked().id)
                                    })
                                    .child(
                                        text("×")
                                            .text_size(px(if car_mode { 18.0 } else { 15.0 }))
                                            .text_color(move || theme().muted_foreground),
                                    ),
                            )
                    },
                ))
            }),
        )
}

fn render_tracks_toolbar(store: AppStore, car_mode: bool) -> impl IntoElement {
    let s_title = store.clone();
    let s_play_all = store.clone();
    let s_clean = store.clone();
    let s_clean_lbl = store.clone();
    let s_search_v = store.clone();
    let s_search_c = store.clone();

    view()
        .flex_col()
        .gap_2()
        .child(
            view()
                .flex_row()
                .items_center()
                .justify_between()
                .gap_2()
                .child(
                    text(move || {
                        s_title
                            .selected_folder()
                            .map(|f| format!("{} ({} 首)", f.title, s_title.tracks.get().len()))
                            .unwrap_or_else(|| "歌曲列表".into())
                    })
                    .text_size(px(if car_mode { 20.0 } else { 16.0 }))
                    .font_weight(FontWeight::BOLD),
                )
                .child(
                    view()
                        .flex_row()
                        .gap_2()
                        .child(pill_button(
                            move || {
                                if s_clean_lbl.clean_titles.get() {
                                    "歌名清洗:开".into()
                                } else {
                                    "歌名清洗:关".into()
                                }
                            },
                            false,
                            move || s_clean.toggle_clean_titles(),
                        ))
                        .child(pill_button(
                            move || "播放全部".into(),
                            true,
                            move || s_play_all.play_all_from_start(),
                        )),
                ),
        )
        .child(
            input()
                .px_3()
                .py_2()
                .rounded_lg()
                .border_1()
                .border_color(move || theme().input)
                .value(move || s_search_v.search_query.get())
                .placeholder("搜索歌名 / UP主 / BV号...")
                .on_change(move |v: &str| s_search_c.search_query.set(v.to_owned())),
        )
}

fn render_track_list(store: AppStore, car_mode: bool) -> impl IntoElement {
    let s_empty = store.clone();
    let s_items = store.clone();
    let s_row = store.clone();

    view()
        .flex_col()
        .gap_2()
        .child(
            when(move || s_empty.filtered_tracks().is_empty(), move || {
                view().p_4().child(
                    text("当前列表为空 · 请先在左侧选择或导入收藏夹")
                        .text_size(px(if car_mode { 18.0 } else { 14.0 }))
                        .text_color(move || {
                            if car_mode {
                                car_muted()
                            } else {
                                theme().muted_foreground
                            }
                        }),
                )
            })
            .otherwise(move || {
                let s_i = s_items.clone();
                let s_r = s_row.clone();
                view().flex_col().gap_2().child(each(
                    move || s_i.filtered_tracks(),
                    |t: &Track| t.id.clone(),
                    move |track_sig, idx_sig| {
                        let s_bg = s_r.clone();
                        let s_play = s_r.clone();
                        let s_clean = s_r.clone();
                        let s_cache = s_r.clone();
                        let s_expand = s_r.clone();
                        let s_has_parts = track_sig;

                        view()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .px(px(if car_mode { 16.0 } else { 12.0 }))
                            .py(px(if car_mode { 16.0 } else { 10.0 }))
                            .gap_3()
                            .rounded_xl()
                            .border_1()
                            .border_color(move || {
                                if car_mode {
                                    car_border()
                                } else {
                                    theme().border
                                }
                            })
                            .bg(move || {
                                let active =
                                    s_bg.current_track_id.get().as_deref() == Some(&track_sig.get().id);
                                if car_mode {
                                    if active {
                                        car_card_active()
                                    } else {
                                        car_bg()
                                    }
                                } else if active {
                                    theme().accent
                                } else {
                                    theme().card
                                }
                            })
                            .active(|s| s.opacity(0.75))
                            .on_press(move || {
                                let id = track_sig.get_untracked().id;
                                s_play.play_track_by_id(&id);
                            })
                            .child(
                                view()
                                    .flex_1()
                                    .flex_col()
                                    .gap_1()
                                    .child(
                                        text(move || {
                                            let t = track_sig.get();
                                            let idx = idx_sig.get() + 1;
                                            let title = t.display_title(s_clean.clean_titles.get());
                                            format!("{idx:02}. {title}")
                                        })
                                        .text_size(px(if car_mode { 18.0 } else { 14.0 }))
                                        .font_weight(FontWeight::SEMIBOLD),
                                    )
                                    .child(
                                        text(move || {
                                            let t = track_sig.get();
                                            let cached = if s_cache.is_track_cached(&t) {
                                                " · 已缓存"
                                            } else {
                                                ""
                                            };
                                            format!(
                                                "{} · {}{}",
                                                t.artist,
                                                format_duration(t.duration_secs),
                                                cached
                                            )
                                        })
                                        .text_size(px(if car_mode { 14.0 } else { 12.0 }))
                                        .text_color(move || {
                                            if car_mode {
                                                car_muted()
                                            } else {
                                                theme().muted_foreground
                                            }
                                        }),
                                    ),
                            )
                            .child(when(
                                move || !car_mode && s_has_parts.get().page_count > 1,
                                move || {
                                    let s_exp = s_expand.clone();
                                    pill_button(
                                        move || format!("展开{}P", track_sig.get().page_count),
                                        false,
                                        move || {
                                            let t = track_sig.get_untracked();
                                            s_exp.expand_track_pages(t.bvid, t.folder_id);
                                        },
                                    )
                                },
                            ))
                    },
                ))
            }),
        )
}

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

    scroll().flex_1().child(
        view()
            .flex_col()
            .p_4()
            .gap_4()
            .child(
                // Account Card
                view()
                    .flex_col()
                    .p_4()
                    .gap_3()
                    .rounded_xl()
                    .border_1()
                    .border_color(move || theme().border)
                    .bg(move || theme().card)
                    .child(
                        text("B站账号登录")
                            .text_size(px(17.0))
                            .font_weight(FontWeight::BOLD),
                    )
                    .child(
                        text(move || match s_sess.session.get() {
                            Some(s) if s.is_logged_in() => {
                                format!("当前登录：{} (UID: {})", s.username, s.mid)
                            }
                            _ => "未登录（公开收藏夹无需登录，直接输入 ID 即可播放）".into(),
                        })
                        .text_size(px(14.0)),
                    )
                    .child(
                        view()
                            .flex_row()
                            .flex_wrap()
                            .gap_2()
                            .child(pill_button(
                                move || "发起 B站二维码登录".into(),
                                true,
                                move || s_qr_start.start_qr_login(),
                            ))
                            .child(pill_button(
                                move || "同步我的收藏夹".into(),
                                false,
                                move || s_sync_f.refresh_account_and_folders(),
                            ))
                            .child(pill_button(
                                move || "退出登录".into(),
                                false,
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
                                .p_3()
                                .gap_4()
                                .rounded_lg()
                                .bg(move || theme().muted)
                                .child(when(
                                    move || s_qr_img.qr_session.get().is_some(),
                                    {
                                        let s_qr_reactive = s_qr_copy.clone();
                                        move || render_qr_code(s_qr_reactive.clone(), 200.0)
                                    },
                                ))
                                .child(
                                    view()
                                        .flex_1()
                                        .flex_col()
                                        .items_start()
                                        .gap_2()
                                        .child(
                                            text(move || s_st.qr_status.get())
                                                .text_size(px(13.0))
                                                .font_weight(FontWeight::MEDIUM),
                                        )
                                        .child(when(
                                            move || s_c.qr_session.get().is_some(),
                                            move || {
                                                let s_btn = s_c.clone();
                                                pill_button(
                                                    move || "复制登录链接到剪贴板".into(),
                                                    true,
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
                                    .py_2()
                                    .rounded_lg()
                                    .border_1()
                                    .border_color(move || theme().input)
                                    .masked(true)
                                    .value(move || s_ck_val.cookie_input.get())
                                    .placeholder("或直接粘贴 SESSDATA / Cookie 登录")
                                    .on_change(move |v: &str| {
                                        s_ck_chg.cookie_input.set(v.to_owned())
                                    }),
                            )
                            .child(pill_button(
                                move || "Cookie 登录".into(),
                                false,
                                move || s_ck_btn.login_with_cookie_input(),
                            )),
                    ),
            )
            .child(
                // 3-device layout presets card
                view()
                    .flex_col()
                    .p_4()
                    .gap_3()
                    .rounded_xl()
                    .border_1()
                    .border_color(move || theme().border)
                    .bg(move || theme().card)
                    .child(
                        text("三端显示模式（Windows / Android / 海豹06EV 车机）")
                            .text_size(px(16.0))
                            .font_weight(FontWeight::BOLD),
                    )
                    .child(
                        view()
                            .flex_row()
                            .flex_wrap()
                            .gap_2()
                            .child(pill_button(
                                move || "自动适配".into(),
                                false,
                                move || s_m_auto.set_layout_mode(DeviceLayout::Auto),
                            ))
                            .child(pill_button(
                                move || "Windows 桌面模式".into(),
                                false,
                                move || s_m_desk.set_layout_mode(DeviceLayout::Desktop),
                            ))
                            .child(pill_button(
                                move || "Android 手机模式".into(),
                                false,
                                move || s_m_mob.set_layout_mode(DeviceLayout::Mobile),
                            ))
                            .child(pill_button(
                                move || "海豹06EV 车机模式".into(),
                                true,
                                move || s_m_car.set_layout_mode(DeviceLayout::Car),
                            )),
                    ),
            )
            .child(
                // Cache & multi-device sync card
                view()
                    .flex_col()
                    .p_4()
                    .gap_3()
                    .rounded_xl()
                    .border_1()
                    .border_color(move || theme().border)
                    .bg(move || theme().card)
                    .child(
                        text("离线缓存与多端同步")
                            .text_size(px(16.0))
                            .font_weight(FontWeight::BOLD),
                    )
                    .child(
                        text(move || format!("本地音频缓存：{}", s_cache_lbl.cache_summary()))
                            .text_size(px(14.0)),
                    )
                    .child(
                        view()
                            .flex_row()
                            .gap_2()
                            .child(pill_button(
                                move || "清理本地音频缓存".into(),
                                false,
                                move || s_cache_clr.clear_cache(),
                            ))
                            .child(pill_button(
                                move || "复制多端同步配置".into(),
                                false,
                                move || s_export.copy_sync_config(),
                            )),
                    ),
            )
            .child(
                // App updates card (nsh/updater)
                view()
                    .flex_col()
                    .p_4()
                    .gap_3()
                    .rounded_xl()
                    .border_1()
                    .border_color(move || theme().border)
                    .bg(move || theme().card)
                    .child(
                        text("应用更新（nsh/updater）")
                            .text_size(px(16.0))
                            .font_weight(FontWeight::BOLD),
                    )
                    .child(
                        text(format!(
                            "当前版本：v{} · 更新源：GitHub (wjyugutou/apm-rust)",
                            env!("CARGO_PKG_VERSION")
                        ))
                        .text_size(px(14.0)),
                    )
                    .child(
                        view()
                            .flex_row()
                            .flex_wrap()
                            .gap_2()
                            .child(pill_button(
                                move || {
                                    if s_upd_lbl.checking_update.get() {
                                        "检查中...".into()
                                    } else {
                                        "检查更新".into()
                                    }
                                },
                                true,
                                move || s_upd_chk.check_for_updates(),
                            ))
                            .child(pill_button(
                                move || "打开发布页".into(),
                                false,
                                move || s_upd_web.open_releases_page(),
                            )),
                    ),
            ),
    )
}

fn render_qr_code(store: AppStore, size_pt: f32) -> impl IntoElement {
    view()
        .p_2()
        .rounded_lg()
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
                }
                painter
            })
            .w(px(size_pt))
            .h(px(size_pt)),
        )
}

fn pill_button(
    label: impl Fn() -> String + 'static,
    primary: bool,
    on_click: impl Fn() + 'static,
) -> impl IntoElement {
    view()
        .px_3()
        .py_2()
        .rounded_lg()
        .bg(move || {
            if primary {
                theme().primary
            } else {
                theme().secondary
            }
        })
        .active(|s| s.opacity(0.65))
        .on_press(on_click)
        .child(
            text(label)
                .text_size(px(13.0))
                .font_weight(FontWeight::MEDIUM)
                .text_color(move || {
                    if primary {
                        theme().primary_foreground
                    } else {
                        theme().secondary_foreground
                    }
                }),
        )
}
