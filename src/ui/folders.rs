//! Shared Tactical Cyber-HUD favorite folder widgets:
//! import box, sidebar list, and horizontal switcher pills.

use yugutou_music_core::FavFolder;
use nsh_base::button;
use nsh_core::element::input;
use nsh_core::prelude::*;

use crate::icons::{Icon, icon, icon_reactive};
use crate::store::AppStore;
use crate::theme_tokens::{
    CHAMFER_SM, FONT_MONO_STACK, MOTION_STATE_MS, RADIUS_DEFAULT, RADIUS_FULL, bg_surface,
    bg_surface_card, bg_surface_card_hover, bg_surface_selected, bg_surface_selected_hover,
    effective_duration, error_color, error_hover_bg, on_primary, on_primary_hsla, on_surface,
    on_surface_hud, on_surface_hud_hsla, on_surface_variant, on_surface_variant_hsla, outline,
    outline_bright, placeholder_hsla, primary, primary_hover, primary_hsla,
};

use super::components::cyber_primary_btn;

pub(super) fn render_folder_import_box(store: AppStore) -> impl IntoElement {
    let s_val = store.clone();
    let s_chg = store.clone();
    let s_sub = store.clone();
    let s_btn = store;

    view()
        .flex_col()
        .gap_2()
        .child(
            text("IMPORT // 导入收藏夹")
                .font_family(FONT_MONO_STACK)
                .text_size(px(11.0))
                .font_weight(FontWeight::BOLD)
                .text_color(on_surface_variant()),
        )
        .child(
            view()
                .flex_row()
                .items_center()
                .gap(px(6.0))
                .child(
                    input()
                        .flex_1()
                        .px(px(10.0))
                        .py(px(7.0))
                        .rounded(px(RADIUS_DEFAULT))
                        .bg(bg_surface())
                        .border_1()
                        .border_color(outline())
                        .focus(|s| s.border_color(primary()))
                        .text_size(px(12.5))
                        .text_color(on_surface())
                        .value(move || s_val.ui.folder_input.get())
                        .placeholder("收藏夹 ID / ml号 / 链接")
                        .placeholder_color(placeholder_hsla())
                        .on_change(move |v: &str| s_chg.ui.set_folder_input(v.to_owned()))
                        .on_submit(move |_: &str| s_sub.import_folder_from_input()),
                )
                .child(cyber_primary_btn(
                    "导入",
                    Some(Icon::Add),
                    CHAMFER_SM,
                    move || s_btn.import_folder_from_input(),
                )),
        )
}

pub(super) fn render_folder_list(store: AppStore) -> impl IntoElement {
    let s_empty = store.clone();
    let s_items = store.clone();
    let s_row = store;

    view().flex_col().gap(px(4.0)).child(
        when(
            move || s_empty.folders.with(|f| f.is_empty()),
            move || {
                view()
                    .p_3()
                    .rounded(px(RADIUS_DEFAULT))
                    .bg(bg_surface_card())
                    .border_1()
                    .border_color(outline())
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
                    let s_bar = s_r.clone();
                    let s_ico_sel = s_r.clone();
                    let s_title_sel = s_r.clone();
                    let s_cnt_sel = s_r.clone();
                    let s_click = s_r.clone();
                    let s_del = s_r.clone();

                    view()
                        .relative()
                        .flex_row()
                        .items_center()
                        .gap_1()
                        .pl(px(10.0))
                        .pr(px(6.0))
                        .rounded(px(RADIUS_DEFAULT))
                        .overflow_hidden()
                        .bg(move || {
                            if s_sel.selected_folder_id.get() == Some(folder_sig.get().id) {
                                bg_surface_selected()
                            } else {
                                AdaptiveColor::TRANSPARENT
                            }
                        })
                        .transition_all()
                        .duration(move || effective_duration(MOTION_STATE_MS))
                        .ease_out()
                        .hover(|s| {
                            s.bg(move || {
                                if s_hov.selected_folder_id.get() == Some(folder_sig.get().id) {
                                    bg_surface_selected_hover()
                                } else {
                                    bg_surface_card()
                                }
                            })
                        })
                        .child(
                            view()
                                .absolute()
                                .left(px(0.0))
                                .top(px(6.0))
                                .bottom(px(6.0))
                                .w(px(3.0))
                                .rounded(px(1.5))
                                .pointer_events(PointerEvents::None)
                                .bg(move || {
                                    if s_bar.selected_folder_id.get() == Some(folder_sig.get().id) {
                                        primary()
                                    } else {
                                        AdaptiveColor::TRANSPARENT
                                    }
                                }),
                        )
                        .child(
                            view()
                                .flex_1()
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .gap_2()
                                .py(px(8.0))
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
                                            16.0,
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
                                                .text_size(px(13.0))
                                                .font_weight(FontWeight::MEDIUM)
                                                .text_color(move || {
                                                    if s_title_sel.selected_folder_id.get()
                                                        == Some(folder_sig.get().id)
                                                    {
                                                        primary()
                                                    } else {
                                                        on_surface()
                                                    }
                                                })
                                                .truncate(),
                                        ),
                                )
                                .child(
                                    text(move || format!("{}", folder_sig.get().media_count))
                                        .font_family(FONT_MONO_STACK)
                                        .tabular_nums()
                                        .text_size(px(11.5))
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
                            button()
                                .accessibility_label("移除收藏夹")
                                .w(px(26.0))
                                .h(px(26.0))
                                .rounded(px(RADIUS_DEFAULT))
                                .border_1()
                                .border_color(AdaptiveColor::TRANSPARENT)
                                .items_center()
                                .justify_center()
                                .cursor_pointer()
                                .transition_all()
                                .duration(move || effective_duration(MOTION_STATE_MS))
                                .ease_out()
                                .hover(|s| {
                                    s.bg(error_hover_bg())
                                        .border_color(error_color().opacity(0.45))
                                })
                                .active(|s| s.scale(0.95))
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
    let (s_list, s_each, s_empty) = (store.clone(), store.clone(), store);

    scroll().horizontal().child(
        view()
            .flex_row()
            .items_center()
            .gap(px(if driving { 12.0 } else { 8.0 }))
            .child(when(
                move || s_empty.folders.with(|f| f.is_empty()),
                move || {
                    text("暂无收藏夹 · 点击右上角登录或导入")
                        .text_size(px(if driving { 16.0 } else { 13.0 }))
                        .text_color(if driving { on_surface_hud() } else { on_surface_variant() })
                },
            ))
            .child(each(
                move || s_list.folders.get(),
                |f: &FavFolder| f.id,
                move |folder_sig, _| {
                    if driving {
                        render_car_folder_pill(s_each.clone(), folder_sig).into_element()
                    } else {
                        render_mobile_folder_pill(s_each.clone(), folder_sig).into_element()
                    }
                },
            )),
    )
}

fn render_car_folder_pill(store: AppStore, folder_sig: ReadSignal<FavFolder>) -> impl IntoElement {
    let (s_sel, s_brd, s_hov_bg, s_hov_brd, s_ico, s_txt, s_clk, s_del_bg, s_del_ico, s_del) = (
        store.clone(), store.clone(), store.clone(), store.clone(), store.clone(),
        store.clone(), store.clone(), store.clone(), store.clone(), store,
    );
    let is_sel = move |st: &AppStore| st.selected_folder_id.get() == Some(folder_sig.get().id);

    view()
        .flex_row().items_center().flex_shrink_0().rounded(px(RADIUS_FULL)).border_1().overflow_hidden()
        .border_color(move || if is_sel(&s_brd) { primary() } else { outline_bright() })
        .bg(move || if is_sel(&s_sel) { primary() } else { bg_surface_card() })
        .transition_all().duration(move || effective_duration(MOTION_STATE_MS)).ease_out()
        .hover(move |s| {
            s.bg(move || if is_sel(&s_hov_bg) { primary_hover() } else { bg_surface_card_hover() })
                .border_color(move || if is_sel(&s_hov_brd) { primary_hover() } else { primary() })
        })
        .child(
            button()
                .accessibility_label("选择收藏夹")
                .flex_row().items_center().gap(px(10.0)).pl(px(18.0)).pr(px(10.0)).py(px(12.0))
                .cursor_pointer().active(|s| s.opacity(0.8))
                .on_press(move || s_clk.select_folder(folder_sig.get_untracked().id))
                .child(icon_reactive(
                    || Icon::LibraryMusic, 20.0,
                    move || if is_sel(&s_ico) { on_primary_hsla() } else { on_surface_hud_hsla() },
                ))
                .child(
                    text(move || { let f = folder_sig.get(); format!("{} · {}", f.title, f.media_count) })
                        .font_family(FONT_MONO_STACK).tabular_nums().text_size(px(17.0)).font_weight(FontWeight::SEMIBOLD)
                        .text_color(move || if is_sel(&s_txt) { on_primary() } else { on_surface_hud() }),
                ),
        )
        .child(
            button()
                .accessibility_label("移除收藏夹")
                .w(px(34.0)).h(px(34.0)).mr(px(8.0)).flex_shrink_0().rounded_full()
                .border_1().border_color(AdaptiveColor::TRANSPARENT)
                .bg(move || if is_sel(&s_del_bg) { on_primary().opacity(0.14) } else { outline().opacity(0.35) })
                .items_center().justify_center().cursor_pointer()
                .transition_all().duration(move || effective_duration(MOTION_STATE_MS)).ease_out()
                .hover(|s| s.bg(error_hover_bg()).border_color(error_color().opacity(0.5)))
                .active(|s| s.scale(0.92).bg(error_hover_bg()).border_color(error_color().opacity(0.6)))
                .on_press(move || s_del.remove_folder(folder_sig.get_untracked().id))
                .child(icon_reactive(
                    || Icon::Close, 18.0,
                    move || if is_sel(&s_del_ico) { on_primary_hsla() } else { on_surface_hud_hsla() },
                )),
        )
}

fn render_mobile_folder_pill(store: AppStore, folder_sig: ReadSignal<FavFolder>) -> impl IntoElement {
    let (s_sel, s_brd, s_hov_bg, s_hov_brd, s_ico, s_txt, s_clk) = (
        store.clone(), store.clone(), store.clone(), store.clone(), store.clone(), store.clone(), store,
    );
    let is_sel = move |st: &AppStore| st.selected_folder_id.get() == Some(folder_sig.get().id);

    button()
        .accessibility_label("选择收藏夹")
        .flex_row().items_center().gap(px(6.0)).px(px(16.0)).py(px(8.0)).flex_shrink_0()
        .rounded(px(RADIUS_FULL)).border_1()
        .border_color(move || if is_sel(&s_brd) { primary() } else { outline_bright() })
        .bg(move || if is_sel(&s_sel) { primary() } else { bg_surface_card() })
        .cursor_pointer().transition_all().duration(move || effective_duration(MOTION_STATE_MS)).ease_out()
        .hover(move |s| {
            s.bg(move || if is_sel(&s_hov_bg) { primary_hover() } else { bg_surface_card_hover() })
                .border_color(move || if is_sel(&s_hov_brd) { primary_hover() } else { primary() })
        })
        .active(|s| s.scale(0.96))
        .on_press(move || s_clk.select_folder(folder_sig.get_untracked().id))
        .child(icon_reactive(
            || Icon::LibraryMusic, 15.0,
            move || if is_sel(&s_ico) { on_primary_hsla() } else { on_surface_variant_hsla() },
        ))
        .child(
            text(move || { let f = folder_sig.get(); format!("{} · {}", f.title, f.media_count) })
                .font_family(FONT_MONO_STACK).tabular_nums().text_size(px(13.0)).font_weight(FontWeight::SEMIBOLD)
                .text_color(move || if is_sel(&s_txt) { on_primary() } else { on_surface() }),
        )
}

pub(super) fn render_mobile_folder_grid(
    store: AppStore,
    on_selected: impl Fn() + Clone + 'static,
) -> impl IntoElement {
    let (s_empty, s_items, s_row) = (store.clone(), store.clone(), store);

    when(
        move || s_empty.folders.with(|f| f.is_empty()),
        move || {
            view()
                .p_3().rounded(px(RADIUS_DEFAULT)).bg(bg_surface_card()).border_1().border_color(outline())
                .child(
                    text("暂无收藏夹：可登录 B站自动同步我创建的收藏夹，或在下方导入公开收藏夹。")
                        .text_size(px(12.5)).text_color(on_surface_variant()),
                )
        },
    )
    .otherwise(move || {
        let (s_i, s_r, on_sel) = (s_items.clone(), s_row.clone(), on_selected.clone());
        view().flex_row().flex_wrap().gap(px(8.0)).child(each(
            move || s_i.folders.get(),
            |f: &FavFolder| f.id,
            move |folder_sig, _| {
                let (s_sel, s_brd, s_hov, s_ico, s_title, s_cnt, s_clk, s_del) = (
                    s_r.clone(), s_r.clone(), s_r.clone(), s_r.clone(),
                    s_r.clone(), s_r.clone(), s_r.clone(), s_r.clone(),
                );
                let on_sel_card = on_sel.clone();
                let is_sel = move |st: &AppStore| st.selected_folder_id.get() == Some(folder_sig.get().id);

                view()
                    .w(relative(0.48)).flex_grow(1.0).min_w(px(142.0))
                    .flex_row().items_center().gap(px(4.0)).pl(px(10.0)).pr(px(6.0)).py(px(8.0))
                    .rounded(px(RADIUS_DEFAULT)).border_1()
                    .border_color(move || if is_sel(&s_brd) { primary() } else { outline() })
                    .bg(move || if is_sel(&s_sel) { bg_surface_selected() } else { bg_surface_card() })
                    .transition_all().duration(move || effective_duration(MOTION_STATE_MS)).ease_out()
                    .hover(move |s| {
                        s.bg(move || if is_sel(&s_hov) { bg_surface_selected_hover() } else { bg_surface_card_hover() })
                            .border_color(primary())
                    })
                    .child(
                        view()
                            .flex_1().flex_row().items_center().gap(px(8.0)).overflow_hidden()
                            .cursor_pointer().active(|s| s.opacity(0.75))
                            .on_press(move || {
                                s_clk.select_folder(folder_sig.get_untracked().id);
                                on_sel_card();
                            })
                            .child(icon_reactive(
                                || Icon::LibraryMusic, 16.0,
                                move || if is_sel(&s_ico) { primary_hsla() } else { on_surface_variant_hsla() },
                            ))
                            .child(
                                view().flex_1().flex_col().gap(px(2.0)).overflow_hidden()
                                    .child(
                                        text(move || folder_sig.get().title)
                                            .text_size(px(13.0)).font_weight(FontWeight::SEMIBOLD)
                                            .text_color(move || if is_sel(&s_title) { primary() } else { on_surface() })
                                            .truncate(),
                                    )
                                    .child(
                                        text(move || format!("{} 首", folder_sig.get().media_count))
                                            .font_family(FONT_MONO_STACK).tabular_nums().text_size(px(11.0))
                                            .text_color(move || if is_sel(&s_cnt) { primary() } else { on_surface_variant() }),
                                    ),
                            ),
                    )
                    .child(
                        button()
                            .accessibility_label("移除收藏夹")
                            .w(px(24.0)).h(px(24.0)).flex_shrink_0().rounded(px(RADIUS_DEFAULT))
                            .items_center().justify_center().cursor_pointer()
                            .hover(|s| s.bg(error_hover_bg())).active(|s| s.scale(0.95))
                            .on_press(move || s_del.remove_folder(folder_sig.get_untracked().id))
                            .child(icon(Icon::Close, 13.0, on_surface_variant_hsla())),
                    )
            },
        ))
    })
}
