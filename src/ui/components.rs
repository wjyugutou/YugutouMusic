//! Shared Tactical Cyber-HUD interactive primitives built on `nsh_base`
//! (`button`, `toggle`, `slider`, `progress`, `tooltip`).

use nsh_base::{SliderThumbContext, SliderValue, button, progress, slider, toggle, tooltip};
use nsh_core::prelude::*;

use crate::format::format_duration;
use crate::icons::{Icon, icon};
use crate::store::AppStore;
use crate::theme_tokens::{
    CHAMFER_LG, CHAMFER_MD, CHAMFER_SM, FONT_MONO_STACK, MOTION_STATE_MS, RADIUS_DEFAULT,
    RADIUS_FULL, RADIUS_SM, SLIDER_BUBBLE_VISIBILITY_CLASS, SLIDER_THUMB_CLASS_CAR,
    SLIDER_THUMB_CLASS_COMPACT, SLIDER_THUMB_CLASS_MOBILE, SLIDER_TRACK_CLASS_CAR,
    SLIDER_TRACK_CLASS_DESKTOP, SLIDER_TRACK_CLASS_MOBILE, SLIDER_TRACK_CLASS_VOLUME,
    bg_surface, bg_surface_card, bg_surface_card_hover, bg_surface_panel, effective_duration,
    glow_press_ring, glow_primary, glow_track, neutral_tint_bg, on_primary, on_primary_hsla,
    on_secondary, on_surface, on_surface_variant, outline, outline_bright, primary,
    primary_border_soft, primary_hover, primary_tint_bg, secondary, secondary_border_soft,
    secondary_tint_bg,
};

fn cyber_tooltip(label: &'static str) -> impl IntoTooltip {
    tooltip()
        .placement(Placement::Top)
        .delay(450.0)
        .px(px(8.0))
        .py(px(4.0))
        .rounded(px(RADIUS_SM))
        .bg(bg_surface_panel())
        .border_1()
        .border_color(outline_bright())
        .child(text(label).text_size(px(11.0)).font_weight(FontWeight::MEDIUM).text_color(on_surface()))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum CyberBadgeTone {
    Primary,
    Secondary,
    SecondarySolid,
    Neutral,
}

pub(super) fn cyber_badge(label: impl Fn() -> String + 'static, tone: CyberBadgeTone) -> impl IntoElement {
    let (bg_col, border_col, fg_col) = match tone {
        CyberBadgeTone::Primary => (primary_tint_bg(), primary_border_soft(), primary()),
        CyberBadgeTone::Secondary => (secondary_tint_bg(), secondary_border_soft(), secondary()),
        CyberBadgeTone::SecondarySolid => (secondary(), secondary(), on_secondary()),
        CyberBadgeTone::Neutral => (neutral_tint_bg(), outline(), on_surface_variant()),
    };
    view()
        .px(px(5.0))
        .py(px(1.5))
        .flex_shrink_0()
        .rounded(px(RADIUS_SM))
        .bg(bg_col)
        .border_1()
        .border_color(border_col)
        .items_center()
        .justify_center()
        .child(
            text(label)
                .font_family(FONT_MONO_STACK)
                .tabular_nums()
                .text_size(px(10.0))
                .font_weight(FontWeight::BOLD)
                .text_color(fg_col),
        )
}

pub(super) fn cyber_linear_progress(
    value_pct: impl Fn() -> f32 + 'static,
    a11y_label: &'static str,
    height_pt: f32,
) -> impl IntoElement {
    progress()
        .value(value_pct)
        .accessibility_label(a11y_label)
        .w_full()
        .track_style(move |s| {
            s.w_full().h(px(height_pt)).rounded(px(RADIUS_SM)).overflow_hidden().bg(bg_surface_card())
        })
        .indicator_style(move |s| s.h_full().rounded(px(RADIUS_SM)).bg(primary()).shadow(glow_track()))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ProgressSliderVariant {
    DesktopTopBar,
    CarHud,
    MobilePlayer,
}

pub(super) fn cyber_progress_slider(store: AppStore, variant: ProgressSliderVariant) -> impl IntoElement {
    let (s_val, s_max, s_chg, s_end, s_bubble) =
        (store.clone(), store.clone(), store.clone(), store.clone(), store);

    let is_car = matches!(variant, ProgressSliderVariant::CarHud);
    let is_desktop = matches!(variant, ProgressSliderVariant::DesktopTopBar);
    let (track_cls, thumb_cls, rail_h) = match variant {
        ProgressSliderVariant::DesktopTopBar => (SLIDER_TRACK_CLASS_DESKTOP, SLIDER_THUMB_CLASS_COMPACT, 3.0_f32),
        ProgressSliderVariant::CarHud => (SLIDER_TRACK_CLASS_CAR, SLIDER_THUMB_CLASS_CAR, 8.0_f32),
        ProgressSliderVariant::MobilePlayer => (SLIDER_TRACK_CLASS_MOBILE, SLIDER_THUMB_CLASS_MOBILE, 4.0_f32),
    };
    let rail_hover_h = if is_desktop { 6.0_f32 } else { rail_h };

    let base_slider = slider()
        .min(0.0).max(move || (s_max.duration_secs.get().max(1)) as f64).step(1.0)
        .value(move || Some(SliderValue::Single(s_val.effective_position_secs() as f64)))
        .accessibility_label("播放进度条").track_class(track_cls)
        .indicator_style(move |s| {
            let base = s.h(px(rail_h)).rounded_full().bg(bg_surface_card()).transition_all()
                .duration(move || effective_duration(MOTION_STATE_MS)).ease_out();
            if is_desktop { base.group_hover(|g| g.h(px(rail_hover_h))) } else { base }
        })
        .range_style(|s| s.rounded_full().bg(primary()).shadow(glow_track()))
        .thumb_class(thumb_cls)
        .thumb_style(move |s| {
            s.bg(primary()).shadow(glow_track()).group_hover(|g| {
                g.bg(primary_hover()).ring(px(if is_car { 5.0 } else { 4.0 })).ring_color(primary().opacity(0.30))
            })
        })
        .on_change(move |v: &SliderValue| s_chg.ui.set_scrub_preview_secs(Some(v.end().max(0.0).round() as u64)))
        .on_change_end(move |v: &SliderValue| s_end.seek_to(v.end().max(0.0).round() as u64));

    let configured = if !is_car {
        base_slider
            .render_thumb(move |_ctx: &SliderThumbContext| {
                let sb = s_bubble.clone();
                view()
                    .absolute().bottom(px(16.0)).left(relative(0.5)).translate_x(relative(-0.5))
                    .px(px(6.0)).py(px(2.0)).rounded(px(RADIUS_SM)).bg(bg_surface_panel())
                    .border_1().border_color(primary_border_soft()).shadow(glow_primary())
                    .pointer_events(PointerEvents::None).app_class(SLIDER_BUBBLE_VISIBILITY_CLASS)
                    .child(
                        text(move || {
                            let secs = sb.ui.scrub_preview_secs.get().unwrap_or_else(|| sb.effective_position_secs());
                            format_duration(secs)
                        })
                        .font_family(FONT_MONO_STACK).tabular_nums().text_size(px(10.5))
                        .font_weight(FontWeight::BOLD).text_color(primary()),
                    )
            })
            .into_element()
    } else {
        base_slider.into_element()
    };

    view().flex_1().child(configured)
}

pub(super) fn cyber_volume_slider(store: AppStore) -> impl IntoElement {
    let (s_val, s_chg, s_end) = (store.clone(), store.clone(), store);
    view().flex_1().child(
        slider()
            .min(0.0)
            .max(100.0)
            .step(1.0)
            .value(move || Some(SliderValue::Single((s_val.volume.get() * 100.0).round() as f64)))
            .accessibility_label("音量滑块")
            .track_class(SLIDER_TRACK_CLASS_VOLUME)
            .indicator_style(|s| s.h(px(4.0)).rounded_full().bg(bg_surface_card()))
            .range_style(|s| s.rounded_full().bg(primary()))
            .thumb_class(SLIDER_THUMB_CLASS_COMPACT)
            .thumb_style(|s| {
                s.bg(primary()).group_hover(|g| {
                    g.bg(primary_hover()).ring(px(3.0)).ring_color(primary().opacity(0.28))
                })
            })
            .on_change(move |v: &SliderValue| s_chg.set_volume_live((v.end() / 100.0) as f32))
            .on_change_end(move |v: &SliderValue| s_end.set_volume((v.end() / 100.0) as f32)),
    )
}

pub(super) fn cyber_primary_btn(
    label: &'static str,
    leading: Option<Icon>,
    chamfer_clip: &'static str,
    on_click: impl Fn() + 'static,
) -> impl IntoElement {
    cyber_primary_btn_reactive(label, label, leading, chamfer_clip, || false, on_click)
}

pub(super) fn cyber_primary_btn_reactive(
    a11y_label: &'static str,
    label: impl IntoReactive<SharedString> + 'static,
    leading: Option<Icon>,
    chamfer_clip: &'static str,
    disabled: impl Fn() -> bool + 'static,
    on_click: impl Fn() + 'static,
) -> impl IntoElement {
    view()
        .flex_shrink_0()
        .shadow(glow_primary())
        .transition_all()
        .duration(move || effective_duration(MOTION_STATE_MS))
        .ease_out()
        .hover(|s| s.shadow(glow_press_ring()))
        .child(
            button()
                .accessibility_label(a11y_label)
                .disabled(disabled)
                .flex_row()
                .items_center()
                .justify_center()
                .gap(px(5.0))
                .px(px(16.0))
                .py(px(8.0))
                .clip_path(chamfer_clip)
                .bg(primary())
                .cursor_pointer()
                .transition_all()
                .duration(move || effective_duration(MOTION_STATE_MS))
                .ease_out()
                .hover(|s| s.bg(primary_hover()))
                .active(|s| s.scale(0.96))
                .on_press(on_click)
                .child(match leading {
                    Some(ico) => icon(ico, 16.0, on_primary_hsla()).into_element(),
                    None => view().into_element(),
                })
                .child(
                    text(label)
                        .text_size(px(13.0))
                        .font_weight(FontWeight::BOLD)
                        .text_color(on_primary()),
                ),
        )
}

pub(super) fn cyber_icon_outline_btn(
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

pub(super) fn cyber_muted_btn(
    label: &'static str,
    a11y_label: &'static str,
    on_click: impl Fn() + 'static,
) -> impl IntoElement {
    button()
        .accessibility_label(a11y_label)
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

pub(super) fn cyber_secondary_btn(
    label: impl Fn() -> String + Clone + 'static,
    on_click: impl Fn() + 'static,
) -> impl IntoElement {
    let a11y = label();
    button()
        .accessibility_label(a11y)
        .px(px(14.0))
        .py(px(8.0))
        .flex_shrink_0()
        .rounded(px(RADIUS_DEFAULT))
        .bg(bg_surface_card())
        .border_1()
        .border_color(outline())
        .cursor_pointer()
        .transition_all()
        .duration(move || effective_duration(MOTION_STATE_MS))
        .ease_out()
        .hover(|s| s.bg(bg_surface_card_hover()).border_color(primary()).shadow(glow_primary()))
        .active(|s| s.scale(0.96))
        .on_press(on_click)
        .child(text(label).text_size(px(13.0)).font_weight(FontWeight::MEDIUM).text_color(on_surface()))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum CyberIconBtnStyle {
    PrimaryChamfer,
    SecondaryOutline,
    Ghost,
}

pub(super) fn cyber_icon_btn<C: IntoElement>(
    size_pt: f32,
    style: CyberIconBtnStyle,
    tooltip_text: Option<&'static str>,
    a11y_label: &'static str,
    on_click: impl Fn() + 'static,
    content: impl FnOnce() -> C,
) -> impl IntoElement {
    let hit = if size_pt < 44.0 { 6.0 } else { 0.0 };
    let chamfer = if size_pt >= 60.0 {
        CHAMFER_LG
    } else if size_pt >= 48.0 {
        CHAMFER_MD
    } else {
        CHAMFER_SM
    };
    let btn = button()
        .accessibility_label(a11y_label)
        .hit_slop(EdgeInsets::all(px(hit)))
        .w(px(size_pt))
        .h(px(size_pt))
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .transition_all()
        .duration(move || effective_duration(MOTION_STATE_MS))
        .ease_out()
        .when(matches!(style, CyberIconBtnStyle::PrimaryChamfer), |b| {
            b.clip_path(chamfer).bg(primary()).hover(|s| s.bg(primary_hover()))
        })
        .when(matches!(style, CyberIconBtnStyle::SecondaryOutline), |b| {
            b.rounded(px(RADIUS_DEFAULT)).bg(bg_surface_card()).border_1().border_color(outline())
                .hover(|s| s.bg(bg_surface_card_hover()).border_color(primary()))
        })
        .when(matches!(style, CyberIconBtnStyle::Ghost), |b| {
            b.rounded(px(RADIUS_DEFAULT)).bg(AdaptiveColor::TRANSPARENT).border_1().border_color(AdaptiveColor::TRANSPARENT)
                .hover(|s| s.bg(bg_surface_card()).border_color(outline()))
        })
        .active(|s| s.scale(0.96))
        .on_press(on_click)
        .child(content());

    let btn = match tooltip_text {
        Some(tip) => btn.tooltip(cyber_tooltip(tip)),
        None => btn,
    };
    if matches!(style, CyberIconBtnStyle::PrimaryChamfer) {
        view().flex_shrink_0().shadow(glow_primary()).hover(|s| s.shadow(glow_press_ring())).child(btn).into_element()
    } else {
        btn.into_element()
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum CyberToggleVariant {
    Chip,
    Icon(f32),
}

pub(super) fn cyber_toggle_btn<C: IntoElement>(
    pressed: impl Fn() -> bool + 'static,
    variant: CyberToggleVariant,
    a11y_label: &'static str,
    tooltip_text: Option<&'static str>,
    on_toggle: impl Fn(bool) + 'static,
    content: impl FnOnce() -> C,
) -> impl IntoElement {
    let t = toggle()
        .pressed(pressed)
        .accessibility_label(a11y_label)
        .flex_row()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .transition_all()
        .duration(move || effective_duration(MOTION_STATE_MS))
        .ease_out()
        .map(|el| match variant {
            CyberToggleVariant::Chip => el
                .px(px(14.0)).py(px(7.0)).rounded(px(RADIUS_FULL)).bg(bg_surface_card())
                .border_1().border_color(outline()).text_color(on_surface_variant())
                .hover(|s| s.bg(bg_surface_card_hover()).border_color(outline_bright()))
                .aria_pressed(|s| s.bg(primary()).border_color(primary()).text_color(on_primary())),
            CyberToggleVariant::Icon(sz) => el
                .w(px(sz)).h(px(sz)).hit_slop(EdgeInsets::all(px(if sz < 44.0 { 6.0 } else { 0.0 })))
                .rounded(px(RADIUS_DEFAULT)).bg(bg_surface_card()).border_1().border_color(outline())
                .hover(|s| s.bg(bg_surface_card_hover()).border_color(outline_bright()))
                .aria_pressed(|s| s.bg(primary_tint_bg()).border_color(primary())),
        })
        .active(|s| s.scale(0.96))
        .on_change(move |next: &bool| on_toggle(*next))
        .child(content());

    match tooltip_text {
        Some(tip) => t.tooltip(cyber_tooltip(tip)),
        None => t,
    }
}
