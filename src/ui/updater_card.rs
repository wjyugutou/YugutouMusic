//! Cyber-HUD inline application updater card (`nsh/updater` + GitHub Releases metadata).

use nsh_base::button;
use nsh_core::prelude::*;

use crate::format::format_bytes;
use crate::icons::{Icon, icon};
use crate::store::{
    AppStore, UpdateAvailableInfo, UpdateDownloadProgress, UpdateReadyInfo, UpdaterPhase,
};
use crate::theme_tokens::{
    CHAMFER_SM, FONT_MONO_STACK, MOTION_STATE_MS, RADIUS_DEFAULT, RADIUS_SM, bg_surface,
    bg_surface_card, bg_surface_card_hover, bg_surface_panel, effective_duration,
    error_border_soft, error_color, error_hsla, error_tint_bg, glow_press_ring, glow_primary,
    on_primary, on_primary_hsla, on_secondary, on_secondary_hsla, on_surface, on_surface_hud,
    on_surface_variant, outline, outline_bright, primary, primary_border_soft, primary_hover,
    primary_hsla, primary_tint_bg, secondary, secondary_border_soft, secondary_hsla,
    secondary_tint_bg,
};

use super::components::{CyberBadgeTone, cyber_badge, cyber_linear_progress, cyber_primary_btn};

pub(super) fn render_updater_card(store: AppStore) -> impl IntoElement {
    let s_badge = store.clone();
    let s_last = store.clone();
    let s_chk_dis = store.clone();
    let s_chk_lbl = store.clone();
    let s_chk_act = store.clone();
    let s_web = store.clone();
    let s_panel_vis = store.clone();
    let s_panel_body = store;

    view()
        .flex_col()
        .p(px(20.0))
        .gap(px(14.0))
        .rounded(px(RADIUS_DEFAULT))
        .border_1()
        .border_color(primary_border_soft())
        .bg(bg_surface_panel())
        .child(
            view()
                .flex_row()
                .flex_wrap()
                .items_center()
                .justify_between()
                .gap_2()
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap_2()
                        .child(icon(Icon::SystemUpdateAlt, 18.0, primary_hsla()))
                        .child(
                            text("应用更新（nsh/updater）")
                                .text_size(px(16.0))
                                .font_weight(FontWeight::BOLD)
                                .text_color(on_surface()),
                        ),
                )
                .child(render_updater_status_badge(s_badge)),
        )
        .child(
            view()
                .flex_row()
                .flex_wrap()
                .items_center()
                .justify_between()
                .gap_2()
                .child(
                    view()
                        .flex_row()
                        .flex_wrap()
                        .items_center()
                        .gap(px(6.0))
                        .child(
                            text("当前版本：")
                                .text_size(px(13.5))
                                .text_color(on_surface_hud()),
                        )
                        .child(
                            text(format!("v{}", env!("CARGO_PKG_VERSION")))
                                .font_family(FONT_MONO_STACK)
                                .tabular_nums()
                                .text_size(px(13.5))
                                .font_weight(FontWeight::BOLD)
                                .text_color(on_surface()),
                        )
                        .child(text("·").text_size(px(13.5)).text_color(on_surface_variant()))
                        .child(
                            text("更新源：")
                                .text_size(px(13.5))
                                .text_color(on_surface_hud()),
                        )
                        .child(
                            text("GitHub (wjyugutou/YugutouMusic)")
                                .font_family(FONT_MONO_STACK)
                                .text_size(px(12.5))
                                .text_color(primary()),
                        ),
                )
                .child(
                    text(move || {
                        let ts = s_last
                            .updater_last_checked
                            .get()
                            .unwrap_or_else(|| "尚未检查".into());
                        format!("上次检查：{ts}")
                    })
                    .font_family(FONT_MONO_STACK)
                    .tabular_nums()
                    .text_size(px(12.0))
                    .text_color(on_surface_variant()),
                ),
        )
        .child(
            view()
                .flex_row()
                .flex_wrap()
                .items_center()
                .gap_2()
                .child(
                    view()
                        .flex_shrink_0()
                        .shadow(glow_primary())
                        .transition_all()
                        .duration(move || effective_duration(MOTION_STATE_MS))
                        .ease_out()
                        .hover(|s| s.shadow(glow_press_ring()))
                        .child(
                            button()
                                .accessibility_label("检查更新")
                                .disabled(move || s_chk_dis.updater_phase.with(|p| p.is_busy()))
                                .flex_row()
                                .items_center()
                                .justify_center()
                                .gap(px(6.0))
                                .px(px(16.0))
                                .py(px(8.0))
                                .clip_path(CHAMFER_SM)
                                .bg(primary())
                                .cursor_pointer()
                                .transition_all()
                                .duration(move || effective_duration(MOTION_STATE_MS))
                                .ease_out()
                                .hover(|s| s.bg(primary_hover()))
                                .active(|s| s.scale(0.96))
                                .on_press(move || s_chk_act.check_for_updates())
                                .child(icon(Icon::Refresh, 16.0, on_primary_hsla()))
                                .child(
                                    text(move || match s_chk_lbl.updater_phase.get() {
                                        UpdaterPhase::Checking => "正在检查...",
                                        UpdaterPhase::Downloading(_) => "下载中...",
                                        _ => "检查更新",
                                    })
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(on_primary()),
                                ),
                        ),
                )
                .child(icon_outline_btn(
                    "打开发布页",
                    Icon::OpenInNew,
                    primary_hsla(),
                    move || s_web.open_releases_page(),
                )),
        )
        .child(when(
            move || s_panel_vis.updater_phase.with(|p| p.is_panel_visible()),
            move || render_updater_state_panel(s_panel_body.clone()),
        ))
}

fn render_updater_status_badge(store: AppStore) -> impl IntoElement {
    let s_bg = store.clone();
    let s_brd = store.clone();
    let s_fg = store.clone();
    let s_txt = store;

    let tone_of = |phase: &UpdaterPhase| match phase {
        UpdaterPhase::Available(_) | UpdaterPhase::ReadyToInstall(_) => 1u8,
        UpdaterPhase::Error(_) => 2u8,
        _ => 0u8,
    };

    view()
        .px(px(8.0))
        .py(px(2.5))
        .rounded(px(RADIUS_SM))
        .border_1()
        .bg(move || match s_bg.updater_phase.with(tone_of) {
            1 => secondary_tint_bg(),
            2 => error_tint_bg(),
            _ => primary_tint_bg(),
        })
        .border_color(move || match s_brd.updater_phase.with(tone_of) {
            1 => secondary_border_soft(),
            2 => error_border_soft(),
            _ => primary_border_soft(),
        })
        .child(
            text(move || match s_txt.updater_phase.get() {
                UpdaterPhase::Idle => format!("IDLE // v{}", env!("CARGO_PKG_VERSION")),
                UpdaterPhase::Checking => "CHECKING...".into(),
                UpdaterPhase::Available(info) => format!("UPDATE AVAILABLE // v{}", info.version),
                UpdaterPhase::Downloading(p) => format!("DOWNLOADING // v{}", p.version),
                UpdaterPhase::ReadyToInstall(_) => "READY TO INSTALL".into(),
                UpdaterPhase::UpToDate => format!("UP TO DATE // v{}", env!("CARGO_PKG_VERSION")),
                UpdaterPhase::Error(_) => "CHECK FAILED".into(),
            })
            .font_family(FONT_MONO_STACK)
            .tabular_nums()
            .text_size(px(11.0))
            .font_weight(FontWeight::BOLD)
            .text_color(move || match s_fg.updater_phase.with(tone_of) {
                1 => secondary(),
                2 => error_color(),
                _ => primary(),
            }),
        )
}

fn render_updater_state_panel(store: AppStore) -> impl IntoElement {
    let s_chk = store.clone();
    let s_avail = store.clone();
    let s_dl = store.clone();
    let s_ready = store.clone();
    let s_latest = store.clone();
    let s_body = store;

    view()
        .flex_col()
        .p(px(16.0))
        .gap(px(12.0))
        .rounded(px(RADIUS_DEFAULT))
        .bg(bg_surface_card())
        .border_1()
        .border_color(outline())
        .child(
            when(
                move || matches!(s_chk.updater_phase.get(), UpdaterPhase::Checking),
                render_checking_state,
            )
            .otherwise(move || {
                let s_a = s_avail.clone();
                let s_d = s_dl.clone();
                let s_r = s_ready.clone();
                let s_l = s_latest.clone();
                let s_b = s_body.clone();
                when(
                    move || matches!(s_a.updater_phase.get(), UpdaterPhase::Available(_)),
                    {
                        let sb = s_b.clone();
                        move || render_available_state(sb.clone())
                    },
                )
                .otherwise(move || {
                    let s_d2 = s_d.clone();
                    let s_r2 = s_r.clone();
                    let s_l2 = s_l.clone();
                    let s_b2 = s_b.clone();
                    when(
                        move || matches!(s_d2.updater_phase.get(), UpdaterPhase::Downloading(_)),
                        {
                            let sb = s_b2.clone();
                            move || render_downloading_state(sb.clone())
                        },
                    )
                    .otherwise(move || {
                        let s_r3 = s_r2.clone();
                        let s_l3 = s_l2.clone();
                        let s_b3 = s_b2.clone();
                        when(
                            move || {
                                matches!(s_r3.updater_phase.get(), UpdaterPhase::ReadyToInstall(_))
                            },
                            {
                                let sb = s_b3.clone();
                                move || render_ready_state(sb.clone())
                            },
                        )
                        .otherwise(move || {
                            let s_l4 = s_l3.clone();
                            let s_b4 = s_b3.clone();
                            when(
                                move || {
                                    matches!(s_l4.updater_phase.get(), UpdaterPhase::UpToDate)
                                },
                                {
                                    let sb = s_b4.clone();
                                    move || render_up_to_date_state(sb.clone())
                                },
                            )
                            .otherwise(move || render_error_state(s_b4.clone()))
                        })
                    })
                })
            }),
        )
}

fn render_checking_state() -> impl IntoElement {
    view()
        .flex_row()
        .items_center()
        .gap(px(12.0))
        .child(icon(Icon::Refresh, 22.0, primary_hsla()))
        .child(
            view()
                .flex_1()
                .flex_col()
                .gap(px(3.0))
                .child(
                    text("正在连接 GitHub Releases 检索最新版本...")
                        .text_size(px(13.5))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(on_surface()),
                )
                .child(
                    text("GET api.github.com/repos/wjyugutou/YugutouMusic/releases/latest")
                        .font_family(FONT_MONO_STACK)
                        .text_size(px(11.5))
                        .text_color(on_surface_variant())
                        .truncate(),
                ),
        )
}

fn render_available_state(store: AppStore) -> impl IntoElement {
    let info: UpdateAvailableInfo = match store.updater_phase.get_untracked() {
        UpdaterPhase::Available(info) => info,
        _ => return view().into_element(),
    };

    let meta_parts: Vec<String> = [
        info.published_date.clone(),
        info.asset_size
            .map(|sz| format!("安装包 {}", format_bytes(sz))),
    ]
    .into_iter()
    .flatten()
    .collect();
    let meta_text = meta_parts.join(" · ");

    let action_label = if info.can_install_in_app {
        match info.asset_size {
            Some(sz) => format!("立即下载并更新 ({})", format_bytes(sz)),
            None => "立即下载并更新".into(),
        }
    } else {
        match info.asset_size {
            Some(sz) => format!("前往下载新版本 ({})", format_bytes(sz)),
            None => "前往下载新版本".into(),
        }
    };

    let s_dl = store.clone();
    let s_skip = store;
    let notes = info.notes_lines;
    let target_ver = info.version;

    view()
        .flex_col()
        .gap(px(12.0))
        .child(
            view()
                .flex_row()
                .flex_wrap()
                .items_center()
                .justify_between()
                .gap_2()
                .pb(px(10.0))
                .border_b_1()
                .border_color(outline())
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap_2()
                        .child(cyber_badge(
                            || "NEW RELEASE".into(),
                            CyberBadgeTone::SecondarySolid,
                        ))
                        .child(
                            text(format!("v{}", env!("CARGO_PKG_VERSION")))
                                .font_family(FONT_MONO_STACK)
                                .tabular_nums()
                                .text_size(px(14.0))
                                .font_weight(FontWeight::BOLD)
                                .text_color(on_surface()),
                        )
                        .child(
                            text("→")
                                .font_family(FONT_MONO_STACK)
                                .text_size(px(14.0))
                                .text_color(primary()),
                        )
                        .child(
                            text(format!("v{target_ver}"))
                                .font_family(FONT_MONO_STACK)
                                .tabular_nums()
                                .text_size(px(14.0))
                                .font_weight(FontWeight::BOLD)
                                .text_color(primary()),
                        ),
                )
                .when(!meta_text.is_empty(), |v| {
                    v.child(
                        text(meta_text)
                            .font_family(FONT_MONO_STACK)
                            .tabular_nums()
                            .text_size(px(11.5))
                            .text_color(on_surface_variant()),
                    )
                }),
        )
        .when(!notes.is_empty(), |v| {
            let mut list = view().flex_col().gap(px(4.0));
            for line in notes {
                list = list.child(
                    text(format!("• {line}"))
                        .text_size(px(12.5))
                        .line_height(px(18.0))
                        .text_color(on_surface_hud()),
                );
            }
            v.child(
                view()
                    .flex_col()
                    .gap(px(6.0))
                    .child(
                        text("更新日志 (RELEASE NOTES)")
                            .font_family(FONT_MONO_STACK)
                            .text_size(px(11.5))
                            .font_weight(FontWeight::BOLD)
                            .text_color(primary()),
                    )
                    .child(list),
            )
        })
        .child(
            view()
                .flex_row()
                .flex_wrap()
                .items_center()
                .gap_2()
                .child(
                    view()
                        .flex_shrink_0()
                        .shadow(glow_primary())
                        .transition_all()
                        .duration(move || effective_duration(MOTION_STATE_MS))
                        .ease_out()
                        .hover(|s| s.shadow(glow_press_ring()))
                        .child(
                            button()
                                .accessibility_label(action_label.clone())
                                .flex_row()
                                .items_center()
                                .justify_center()
                                .gap(px(6.0))
                                .px(px(16.0))
                                .py(px(8.0))
                                .clip_path(CHAMFER_SM)
                                .bg(primary())
                                .cursor_pointer()
                                .transition_all()
                                .duration(move || effective_duration(MOTION_STATE_MS))
                                .ease_out()
                                .hover(|s| s.bg(primary_hover()))
                                .active(|s| s.scale(0.96))
                                .on_press(move || s_dl.download_available_update())
                                .child(icon(Icon::Download, 16.0, on_primary_hsla()))
                                .child(
                                    text(action_label)
                                        .text_size(px(13.0))
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(on_primary()),
                                ),
                        ),
                )
                .child(muted_action_btn("暂不更新", move || {
                    s_skip.skip_available_update()
                })),
        )
        .into_element()
}

fn render_downloading_state(store: AppStore) -> impl IntoElement {
    let s_title = store.clone();
    let s_pct_lbl = store.clone();
    let s_pct_bar = store.clone();
    let s_bytes = store.clone();
    let s_speed = store;

    let read_progress = |st: &AppStore| match st.updater_phase.get() {
        UpdaterPhase::Downloading(p) => p,
        _ => UpdateDownloadProgress {
            version: String::new(),
            asset_name: String::new(),
            received: 0,
            total: None,
            speed_bytes_per_sec: None,
        },
    };

    view()
        .flex_col()
        .gap(px(8.0))
        .child(
            view()
                .flex_row()
                .items_center()
                .justify_between()
                .gap_2()
                .child(
                    text(move || format!("正在下载 {}", read_progress(&s_title).asset_name))
                        .text_size(px(13.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(on_surface())
                        .truncate(),
                )
                .child(
                    text(move || {
                        let p = read_progress(&s_pct_lbl);
                        if p.total.is_some_and(|t| t > 0) {
                            format!("{:.0}%", p.percent())
                        } else {
                            "下载中".into()
                        }
                    })
                    .font_family(FONT_MONO_STACK)
                    .tabular_nums()
                    .text_size(px(12.5))
                    .font_weight(FontWeight::BOLD)
                    .text_color(primary()),
                ),
        )
        .child(cyber_linear_progress(
            move || read_progress(&s_pct_bar).percent(),
            "更新包下载进度",
            5.0,
        ))
        .child(
            view()
                .flex_row()
                .flex_wrap()
                .items_center()
                .justify_between()
                .gap_2()
                .child(
                    text(move || {
                        let p = read_progress(&s_bytes);
                        AppStore::format_download_bytes(p.received, p.total)
                    })
                    .font_family(FONT_MONO_STACK)
                    .tabular_nums()
                    .text_size(px(11.5))
                    .text_color(on_surface_variant()),
                )
                .child(
                    text(move || {
                        let p = read_progress(&s_speed);
                        match p.speed_bytes_per_sec {
                            Some(bps) if bps > 0 => {
                                format!("{}/s · SHA-256 校验就绪", format_bytes(bps))
                            }
                            _ => "SHA-256 校验就绪".into(),
                        }
                    })
                    .font_family(FONT_MONO_STACK)
                    .tabular_nums()
                    .text_size(px(11.5))
                    .text_color(on_surface_variant()),
                ),
        )
}

fn render_ready_state(store: AppStore) -> impl IntoElement {
    let info: UpdateReadyInfo = match store.updater_phase.get_untracked() {
        UpdaterPhase::ReadyToInstall(info) => info,
        _ => return view().into_element(),
    };
    let s_inst = store.clone();
    let s_later = store;

    view()
        .flex_row()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap(px(12.0))
        .child(
            view()
                .flex_row()
                .items_center()
                .gap(px(10.0))
                .child(icon(Icon::Verified, 22.0, secondary_hsla()))
                .child(
                    view()
                        .flex_col()
                        .gap(px(3.0))
                        .child(
                            text(format!("v{} 更新包下载完成且校验通过", info.version))
                                .text_size(px(13.5))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(on_surface()),
                        )
                        .child(
                            text("SHA-256 VERIFIED // 准备覆盖安装并重启")
                                .font_family(FONT_MONO_STACK)
                                .text_size(px(11.5))
                                .text_color(on_surface_variant()),
                        ),
                ),
        )
        .child(
            view()
                .flex_row()
                .flex_wrap()
                .items_center()
                .gap_2()
                .child(
                    button()
                        .accessibility_label("立即重启并安装")
                        .flex_row()
                        .items_center()
                        .justify_center()
                        .gap(px(6.0))
                        .px(px(16.0))
                        .py(px(8.0))
                        .clip_path(CHAMFER_SM)
                        .bg(secondary())
                        .cursor_pointer()
                        .transition_all()
                        .duration(move || effective_duration(MOTION_STATE_MS))
                        .ease_out()
                        .active(|s| s.scale(0.96))
                        .on_press(move || s_inst.install_and_restart_update())
                        .child(icon(Icon::RestartAlt, 16.0, on_secondary_hsla()))
                        .child(
                            text("立即重启并安装")
                                .text_size(px(13.0))
                                .font_weight(FontWeight::BOLD)
                                .text_color(on_secondary()),
                        ),
                )
                .child(muted_action_btn("稍后重启", move || {
                    s_later.install_update_on_quit()
                })),
        )
        .into_element()
}

fn render_up_to_date_state(store: AppStore) -> impl IntoElement {
    let s_recheck = store;
    view()
        .flex_row()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap(px(12.0))
        .child(
            view()
                .flex_row()
                .items_center()
                .gap(px(10.0))
                .child(icon(Icon::CheckCircle, 22.0, primary_hsla()))
                .child(
                    view()
                        .flex_col()
                        .gap(px(3.0))
                        .child(
                            text(format!(
                                "当前已是最新版本 (v{})",
                                env!("CARGO_PKG_VERSION")
                            ))
                            .text_size(px(13.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(on_surface()),
                        )
                        .child(
                            text("CHANNEL: STABLE // GITHUB RELEASES SYNCED")
                                .font_family(FONT_MONO_STACK)
                                .text_size(px(11.5))
                                .text_color(on_surface_variant()),
                        ),
                ),
        )
        .child(icon_outline_btn(
            "重新检查",
            Icon::Refresh,
            primary_hsla(),
            move || s_recheck.check_for_updates(),
        ))
}

fn render_error_state(store: AppStore) -> impl IntoElement {
    let s_msg = store.clone();
    let s_retry = store.clone();
    let s_web = store;

    view()
        .flex_row()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap(px(12.0))
        .child(
            view()
                .flex_1()
                .min_w(px(200.0))
                .flex_row()
                .items_center()
                .gap(px(10.0))
                .child(icon(Icon::ErrorOutline, 22.0, error_hsla()))
                .child(
                    view()
                        .flex_1()
                        .flex_col()
                        .gap(px(3.0))
                        .child(
                            text("检查更新失败")
                                .text_size(px(13.5))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(error_color()),
                        )
                        .child(
                            text(move || match s_msg.updater_phase.get() {
                                UpdaterPhase::Error(msg) => msg,
                                _ => String::new(),
                            })
                            .text_size(px(12.0))
                            .text_color(on_surface_variant()),
                        ),
                ),
        )
        .child(
            view()
                .flex_row()
                .flex_wrap()
                .items_center()
                .gap_2()
                .child(cyber_primary_btn(
                    "重新检查",
                    Some(Icon::Refresh),
                    CHAMFER_SM,
                    move || s_retry.check_for_updates(),
                ))
                .child(muted_action_btn("打开发布页", move || {
                    s_web.open_releases_page()
                })),
        )
}

fn icon_outline_btn(
    label: &'static str,
    ico: Icon,
    icon_color: Hsla,
    on_click: impl Fn() + 'static,
) -> impl IntoElement {
    button()
        .accessibility_label(label)
        .flex_row()
        .items_center()
        .justify_center()
        .gap(px(6.0))
        .px(px(14.0))
        .py(px(8.0))
        .flex_shrink_0()
        .rounded(px(RADIUS_DEFAULT))
        .bg(bg_surface_card())
        .border_1()
        .border_color(outline_bright())
        .cursor_pointer()
        .transition_all()
        .duration(move || effective_duration(MOTION_STATE_MS))
        .ease_out()
        .hover(|s| {
            s.bg(bg_surface_card_hover())
                .border_color(primary())
                .shadow(glow_primary())
        })
        .active(|s| s.scale(0.96))
        .on_press(on_click)
        .child(icon(ico, 15.0, icon_color))
        .child(
            text(label)
                .text_size(px(13.0))
                .font_weight(FontWeight::MEDIUM)
                .text_color(on_surface()),
        )
}

fn muted_action_btn(label: &'static str, on_click: impl Fn() + 'static) -> impl IntoElement {
    button()
        .accessibility_label(label)
        .px(px(14.0))
        .py(px(8.0))
        .flex_shrink_0()
        .rounded(px(RADIUS_DEFAULT))
        .bg(bg_surface())
        .border_1()
        .border_color(outline())
        .cursor_pointer()
        .transition_all()
        .duration(move || effective_duration(MOTION_STATE_MS))
        .ease_out()
        .hover(|s| s.bg(bg_surface_card_hover()).border_color(outline_bright()))
        .active(|s| s.scale(0.96))
        .on_press(on_click)
        .child(
            text(label)
                .text_size(px(12.5))
                .font_weight(FontWeight::MEDIUM)
                .text_color(on_surface_variant()),
        )
}
