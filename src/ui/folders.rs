//! Shared favorite folder widgets: import box, sidebar list, and horizontal switcher pills.

use apm_core::FavFolder;
use nsh_core::element::input;
use nsh_core::prelude::*;

use crate::icons::{Icon, icon, icon_reactive};
use crate::store::AppStore;
use crate::theme_tokens::{
    bg_surface_container, bg_surface_high, bg_surface_high_hover, bg_surface_highest,
    bg_surface_hover, bg_surface_low, error_color, error_hover_bg, on_primary, on_primary_hsla,
    on_surface, on_surface_variant, on_surface_variant_hsla, outline_variant, placeholder_hsla,
    primary, primary_hover, primary_hsla, secondary_container, secondary_container_hover,
};

use super::components::primary_pill_btn;

pub(super) fn render_folder_import_box(store: AppStore) -> impl IntoElement {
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
                        .value(move || s_val.ui.folder_input.get())
                        .placeholder("收藏夹 ID / ml号 / 链接")
                        .placeholder_color(placeholder_hsla())
                        .on_change(move |v: &str| s_chg.ui.set_folder_input(v.to_owned()))
                        .on_submit(move |_: &str| s_sub.import_folder_from_input()),
                )
                .child(primary_pill_btn("导入", None, move || {
                    s_btn.import_folder_from_input()
                })),
        )
}

pub(super) fn render_folder_list(store: AppStore) -> impl IntoElement {
    let s_empty = store.clone();
    let s_items = store.clone();
    let s_row = store.clone();

    view().flex_col().gap(px(4.0)).child(
        when(
            move || s_empty.folders.get().is_empty(),
            move || {
                view()
                    .p_3()
                    .rounded(px(10.0))
                    .bg(bg_surface_container())
                    .child(
                    text(
                        "暂无收藏夹：可登录 B站自动同步我创建的收藏夹，或在上方粘贴公开收藏夹 ID。",
                    )
                    .text_size(px(12.0))
                    .text_color(on_surface_variant()),
                )
            },
        )
        .otherwise(move || {
            let s_i = s_items.clone();
            let s_r = s_row.clone();
            view().flex_col().gap(px(4.0)).child(each(
                move || s_i.folders.get(),
                |f: &FavFolder| f.id,
                move |folder_sig, _| {
                    let s_sel = s_r.clone();
                    let s_hov = s_r.clone();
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
                        .transition()
                        .hover(|s| {
                            s.bg(move || {
                                if s_hov.selected_folder_id.get() == Some(folder_sig.get().id) {
                                    secondary_container_hover()
                                } else {
                                    bg_surface_hover()
                                }
                            })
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
                                .cursor_pointer()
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
                                .border_1()
                                .border_color(AdaptiveColor::TRANSPARENT)
                                .items_center()
                                .justify_center()
                                .cursor_pointer()
                                .transition()
                                .hover(|s| {
                                    s.bg(error_hover_bg())
                                        .border_color(error_color().opacity(0.45))
                                })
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

pub(super) fn render_horizontal_folder_pills(store: AppStore, driving: bool) -> impl IntoElement {
    let s_list = store.clone();
    let s_each = store.clone();
    let s_empty = store.clone();

    scroll().horizontal().child(
        view()
            .flex_row()
            .items_center()
            .gap(px(if driving { 12.0 } else { 8.0 }))
            .child(when(
                move || s_empty.folders.get().is_empty(),
                move || {
                    text("暂无收藏夹 · 点击右上角登录或导入")
                        .text_size(px(if driving { 16.0 } else { 13.0 }))
                        .text_color(on_surface_variant())
                },
            ))
            .child(each(
                move || s_list.folders.get(),
                |f: &FavFolder| f.id,
                move |folder_sig, _| {
                    let s_sel = s_each.clone();
                    let s_hov_bg = s_each.clone();
                    let s_hov_brd = s_each.clone();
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
                        .cursor_pointer()
                        .transition()
                        .hover(|s| {
                            s.bg(move || {
                                if s_hov_bg.selected_folder_id.get() == Some(folder_sig.get().id) {
                                    primary_hover()
                                } else {
                                    bg_surface_high_hover()
                                }
                            })
                            .border_color(move || {
                                if s_hov_brd.selected_folder_id.get() == Some(folder_sig.get().id) {
                                    primary_hover()
                                } else {
                                    primary().opacity(0.6)
                                }
                            })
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
