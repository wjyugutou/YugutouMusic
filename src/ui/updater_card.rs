//! Cyber-HUD inline application updater card (`nsh/updater` + GitHub Releases metadata).

use nsh_base::button;
use nsh_core::prelude::*;

use crate::format::format_bytes;
use crate::icons::{Icon, icon};
use crate::store::{AppStore, UpdaterPhase};
use crate::theme_tokens::{
    CHAMFER_SM, FONT_MONO_STACK, MOTION_STATE_MS, RADIUS_DEFAULT, RADIUS_SM, bg_surface_card,
    bg_surface_panel, effective_duration, error_border_soft, error_color, error_hsla,
    error_tint_bg, on_secondary, on_secondary_hsla, on_surface, on_surface_hud, on_surface_variant,
    outline, primary, primary_border_soft, primary_hsla, primary_tint_bg, secondary,
    secondary_border_soft, secondary_hsla, secondary_tint_bg,
};

use super::components::{
    CyberBadgeTone, cyber_badge, cyber_icon_outline_btn, cyber_linear_progress, cyber_muted_btn,
    cyber_primary_btn, cyber_primary_btn_reactive,
};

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
                        s_last.updater_last_checked.with(|ts| {
                            format!("上次检查：{}", ts.as_deref().unwrap_or("尚未检查"))
                        })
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
                .child(cyber_primary_btn_reactive(
                    "检查更新",
                    move || {
                        s_chk_lbl.updater_phase.with(|p| match p {
                            UpdaterPhase::Checking => "正在检查...",
                            UpdaterPhase::Downloading(_) => "下载中...",
                            UpdaterPhase::Installing(_) => "安装中...",
                            _ => "检查更新",
                        })
                    },
                    Some(Icon::Refresh),
                    CHAMFER_SM,
                    move || s_chk_dis.updater_phase.with(UpdaterPhase::is_busy),
                    move || s_chk_act.check_for_updates(),
                ))
                .child(cyber_icon_outline_btn(
                    "打开发布页",
                    Icon::OpenInNew,
                    primary_hsla(),
                    move || s_web.open_releases_page(),
                )),
        )
        .child(when(
            move || s_panel_vis.updater_phase.with(UpdaterPhase::is_panel_visible),
            move || render_updater_state_panel(s_panel_body.clone()),
        ))
}

fn render_updater_status_badge(store: AppStore) -> impl IntoElement {
    let s_bg = store.clone();
    let s_brd = store.clone();
    let s_fg = store.clone();
    let s_txt = store;

    let tone_of = |phase: &UpdaterPhase| match phase {
        UpdaterPhase::Available(_)
        | UpdaterPhase::ReadyToInstall(_)
        | UpdaterPhase::Installing(_) => 1u8,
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
            text(move || {
                s_txt.updater_phase.with(|p| match p {
                    UpdaterPhase::Idle => format!("IDLE // v{}", env!("CARGO_PKG_VERSION")),
                    UpdaterPhase::Checking => "CHECKING...".into(),
                    UpdaterPhase::Available(info) => {
                        format!("UPDATE AVAILABLE // v{}", info.version)
                    }
                    UpdaterPhase::Downloading(dl) => format!("DOWNLOADING // v{}", dl.version),
                    UpdaterPhase::ReadyToInstall(_) => "READY TO INSTALL".into(),
                    UpdaterPhase::Installing(_) => "INSTALLING...".into(),
                    UpdaterPhase::UpToDate => {
                        format!("UP TO DATE // v{}", env!("CARGO_PKG_VERSION"))
                    }
                    UpdaterPhase::Error(_) => "CHECK FAILED".into(),
                })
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
    let s_err = store.clone();

    let s_a_body = store.clone();
    let s_d_body = store.clone();
    let s_r_body = store.clone();
    let s_l_body = store.clone();
    let s_e_body = store;

    view()
        .flex_col()
        .p(px(16.0))
        .gap(px(12.0))
        .rounded(px(RADIUS_DEFAULT))
        .bg(bg_surface_card())
        .border_1()
        .border_color(outline())
        .child(when(
            move || s_chk.updater_phase.with(|p| matches!(p, UpdaterPhase::Checking)),
            render_checking_state,
        ))
        .child(when(
            move || s_avail.updater_phase.with(|p| matches!(p, UpdaterPhase::Available(_))),
            move || render_available_state(s_a_body.clone()),
        ))
        .child(when(
            move || s_dl.updater_phase.with(|p| matches!(p, UpdaterPhase::Downloading(_))),
            move || render_downloading_state(s_d_body.clone()),
        ))
        .child(when(
            move || {
                s_ready.updater_phase.with(|p| {
                    matches!(p, UpdaterPhase::ReadyToInstall(_) | UpdaterPhase::Installing(_))
                })
            },
            move || render_ready_state(s_r_body.clone()),
        ))
        .child(when(
            move || s_latest.updater_phase.with(|p| matches!(p, UpdaterPhase::UpToDate)),
            move || render_up_to_date_state(s_l_body.clone()),
        ))
        .child(when(
            move || s_err.updater_phase.with(|p| matches!(p, UpdaterPhase::Error(_))),
            move || render_error_state(s_e_body.clone()),
        ))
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
    let s_ver = store.clone();
    let s_meta_vis = store.clone();
    let s_meta_txt = store.clone();
    let s_notes_vis = store.clone();
    let s_notes_items = store.clone();
    let s_btn_lbl = store.clone();
    let s_dl = store.clone();
    let s_skip = store;

    let format_meta = |phase: &UpdaterPhase| -> String {
        let UpdaterPhase::Available(info) = phase else {
            return String::new();
        };
        let parts: Vec<String> = [
            info.published_date.clone(),
            info.asset_size
                .map(|sz| format!("安装包 {}", format_bytes(sz))),
        ]
        .into_iter()
        .flatten()
        .collect();
        parts.join(" · ")
    };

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
                            text(move || {
                                s_ver.updater_phase.with(|p| match p {
                                    UpdaterPhase::Available(info) => format!("v{}", info.version),
                                    _ => String::new(),
                                })
                            })
                            .font_family(FONT_MONO_STACK)
                            .tabular_nums()
                            .text_size(px(14.0))
                            .font_weight(FontWeight::BOLD)
                            .text_color(primary()),
                        ),
                )
                .child(when(
                    move || {
                        s_meta_vis.updater_phase.with(|p| match p {
                            UpdaterPhase::Available(info) => {
                                info.published_date.is_some() || info.asset_size.is_some()
                            }
                            _ => false,
                        })
                    },
                    move || {
                        let sm = s_meta_txt.clone();
                        text(move || sm.updater_phase.with(format_meta))
                            .font_family(FONT_MONO_STACK)
                            .tabular_nums()
                            .text_size(px(11.5))
                            .text_color(on_surface_variant())
                    },
                )),
        )
        .child(when(
            move || {
                s_notes_vis.updater_phase.with(|p| match p {
                    UpdaterPhase::Available(info) => !info.notes_lines.is_empty(),
                    _ => false,
                })
            },
            move || {
                let sn = s_notes_items.clone();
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
                    .child(
                        view().flex_col().gap(px(4.0)).child(each(
                            move || {
                                sn.updater_phase.with(|p| match p {
                                    UpdaterPhase::Available(info) => info
                                        .notes_lines
                                        .iter()
                                        .enumerate()
                                        .map(|(i, l)| (i, l.clone()))
                                        .collect::<Vec<_>>(),
                                    _ => Vec::new(),
                                })
                            },
                            |(i, _): &(usize, String)| *i,
                            |item_sig, _| {
                                text(move || format!("• {}", item_sig.get().1))
                                    .text_size(px(12.5))
                                    .line_height(px(18.0))
                                    .text_color(on_surface_hud())
                            },
                        )),
                    )
            },
        ))
        .child(
            view()
                .flex_row()
                .flex_wrap()
                .items_center()
                .gap_2()
                .child(cyber_primary_btn_reactive(
                    "下载或前往更新",
                    move || {
                        s_btn_lbl.updater_phase.with(|p| match p {
                            UpdaterPhase::Available(info) => {
                                let base = if info.can_install_in_app {
                                    "立即下载并更新"
                                } else {
                                    "前往下载新版本"
                                };
                                match info.asset_size {
                                    Some(sz) => format!("{base} ({})", format_bytes(sz)),
                                    None => base.to_owned(),
                                }
                            }
                            _ => "下载更新".into(),
                        })
                    },
                    Some(Icon::Download),
                    CHAMFER_SM,
                    || false,
                    move || s_dl.download_available_update(),
                ))
                .child(cyber_muted_btn("暂不更新", "暂不更新", move || {
                    s_skip.skip_available_update()
                })),
        )
}

fn render_downloading_state(store: AppStore) -> impl IntoElement {
    let s_title = store.clone();
    let s_pct_lbl = store.clone();
    let s_pct_bar = store.clone();
    let s_bytes = store.clone();
    let s_speed = store;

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
                    text(move || {
                        s_title.updater_phase.with(|p| match p {
                            UpdaterPhase::Downloading(dl) => format!("正在下载 {}", dl.asset_name),
                            _ => String::new(),
                        })
                    })
                    .text_size(px(13.0))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(on_surface())
                    .truncate(),
                )
                .child(
                    text(move || {
                        s_pct_lbl.updater_phase.with(|p| match p {
                            UpdaterPhase::Downloading(dl) if dl.total.is_some_and(|t| t > 0) => {
                                format!("{:.0}%", dl.percent())
                            }
                            _ => "下载中".into(),
                        })
                    })
                    .font_family(FONT_MONO_STACK)
                    .tabular_nums()
                    .text_size(px(12.5))
                    .font_weight(FontWeight::BOLD)
                    .text_color(primary()),
                ),
        )
        .child(cyber_linear_progress(
            move || {
                s_pct_bar.updater_phase.with(|p| match p {
                    UpdaterPhase::Downloading(dl) => dl.percent(),
                    _ => 0.0,
                })
            },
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
                        s_bytes.updater_phase.with(|p| match p {
                            UpdaterPhase::Downloading(dl) => {
                                AppStore::format_download_bytes(dl.received, dl.total)
                            }
                            _ => String::new(),
                        })
                    })
                    .font_family(FONT_MONO_STACK)
                    .tabular_nums()
                    .text_size(px(11.5))
                    .text_color(on_surface_variant()),
                )
                .child(
                    text(move || {
                        s_speed.updater_phase.with(|p| match p {
                            UpdaterPhase::Downloading(dl) => match dl.speed_bytes_per_sec {
                                Some(bps) if bps > 0 => {
                                    format!("{}/s · SHA-256 校验就绪", format_bytes(bps))
                                }
                                _ => "SHA-256 校验就绪".into(),
                            },
                            _ => String::new(),
                        })
                    })
                    .font_family(FONT_MONO_STACK)
                    .tabular_nums()
                    .text_size(px(11.5))
                    .text_color(on_surface_variant()),
                ),
        )
}

fn render_ready_state(store: AppStore) -> impl IntoElement {
    let s_title = store.clone();
    let s_sub = store.clone();
    let s_busy_a = store.clone();
    let s_lbl_a = store.clone();
    let s_inst = store.clone();
    let s_busy_b = store.clone();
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
                            text(move || {
                                s_title.updater_phase.with(|p| match p {
                                    UpdaterPhase::ReadyToInstall(info) => {
                                        format!("v{} 更新包下载完成且校验通过", info.version)
                                    }
                                    UpdaterPhase::Installing(info) => {
                                        format!("正在安装 v{} 更新包...", info.version)
                                    }
                                    _ => String::new(),
                                })
                            })
                            .text_size(px(13.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(on_surface()),
                        )
                        .child(
                            text(move || {
                                s_sub.updater_phase.with(|p| match p {
                                    UpdaterPhase::Installing(_) => {
                                        "INSTALLING // 正在校验并应用更新，请勿关闭应用"
                                    }
                                    _ => "SHA-256 VERIFIED // 准备覆盖安装并重启",
                                })
                            })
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
                        .disabled(move || s_busy_a.updater_phase.with(UpdaterPhase::is_busy))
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
                            text(move || {
                                s_lbl_a.updater_phase.with(|p| match p {
                                    UpdaterPhase::Installing(_) => "正在安装...",
                                    _ => "立即重启并安装",
                                })
                            })
                            .text_size(px(13.0))
                            .font_weight(FontWeight::BOLD)
                            .text_color(on_secondary()),
                        ),
                )
                .child(when(
                    move || !s_busy_b.updater_phase.with(UpdaterPhase::is_busy),
                    move || {
                        let sl = s_later.clone();
                        cyber_muted_btn("稍后重启", "稍后重启", move || {
                            sl.install_update_on_quit()
                        })
                    },
                )),
        )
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
        .child(cyber_icon_outline_btn(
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
                            text(move || {
                                s_msg.updater_phase.with(|p| match p {
                                    UpdaterPhase::Error(msg) => msg.clone(),
                                    _ => String::new(),
                                })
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
                .child(cyber_muted_btn("打开发布页", "打开发布页", move || {
                    s_web.open_releases_page()
                })),
        )
}
