//! Shared interactive UI primitives: draggable sliders, pill buttons, and icon buttons.

use nsh_base::{SliderValue, slider};
use nsh_core::prelude::*;

use crate::icons::{Icon, icon};
use crate::store::AppStore;
use crate::theme_tokens::{
    bg_surface_high, bg_surface_high_hover, on_primary, on_primary_hsla, on_surface,
    outline_hover, outline_variant, primary, primary_hover,
};

// ============================================================================
// SLIDERS (Native draggable `nsh_base::slider`)
// ============================================================================

pub(super) fn progress_slider(store: AppStore, thick: bool) -> impl IntoElement {
    let s_val = store.clone();
    let s_max = store.clone();
    let s_chg = store.clone();
    let s_end = store.clone();

    let track_cls = if thick {
        "h-8 justify-center cursor-pointer"
    } else {
        "h-6 justify-center cursor-pointer"
    };
    let indicator_cls = if thick {
        "h-3 rounded-full bg-[#30353A]"
    } else {
        "h-1.5 rounded-full bg-[#30353A]"
    };
    let thumb_cls = if thick {
        "size-6 rounded-full bg-[#89CEFF] cursor-pointer transition hover:scale-110 hover:bg-[#A8DCFF] hover:ring-4 hover:ring-[#89CEFF]/30 group-hover:scale-105 group-hover:bg-[#A8DCFF] active:scale-125"
    } else {
        "size-3.5 rounded-full bg-[#89CEFF] cursor-pointer transition hover:scale-125 hover:bg-[#A8DCFF] hover:ring-4 hover:ring-[#89CEFF]/35 group-hover:scale-110 group-hover:bg-[#A8DCFF] group-hover:ring-2 group-hover:ring-[#89CEFF]/25 active:scale-125"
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

pub(super) fn volume_slider(store: AppStore) -> impl IntoElement {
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
                .track_class("h-6 justify-center cursor-pointer")
                .indicator_class("h-1.5 rounded-full bg-[#30353A]")
                .range_class("rounded-full bg-[#89CEFF]")
                .thumb_class("size-3.5 rounded-full bg-[#89CEFF] cursor-pointer transition hover:scale-125 hover:bg-[#A8DCFF] hover:ring-4 hover:ring-[#89CEFF]/35 group-hover:scale-110 group-hover:bg-[#A8DCFF] group-hover:ring-2 group-hover:ring-[#89CEFF]/25 active:scale-125")
                .on_change(move |v: &SliderValue| {
                    s_chg.set_volume((v.end() / 100.0) as f32);
                }),
        )
}

// ============================================================================
// BUTTON PRIMITIVES
// ============================================================================

pub(super) fn primary_pill_btn(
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
        .cursor_pointer()
        .transition()
        .hover(|s| s.bg(primary_hover()))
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

pub(super) fn secondary_pill_btn(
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
        .cursor_pointer()
        .transition()
        .hover(|s| {
            s.bg(bg_surface_high_hover())
                .border_color(primary().opacity(0.6))
        })
        .active(|s| s.opacity(0.75))
        .on_press(on_click)
        .child(
            text(label)
                .text_size(px(13.0))
                .font_weight(FontWeight::MEDIUM)
                .text_color(on_surface()),
        )
}

pub(super) fn icon_btn<C: IntoElement>(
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
        .border_1()
        .border_color(AdaptiveColor::TRANSPARENT)
        .items_center()
        .justify_center()
        .cursor_pointer()
        .transition()
        .hover(|s| {
            if filled {
                s.bg(primary_hover()).scale(1.06)
            } else {
                s.bg(bg_surface_high_hover()).border_color(outline_hover())
            }
        })
        .active(|s| s.opacity(0.75))
        .on_press(on_click)
        .child(content())
}
