//! APM 收藏夹播放器 — Stitch Design System tokens (project `9245064771937931982`).
//!
//! Dark-first, low-glare Ocean Cyan palette shared across all three density tiers:
//! - Desktop (Windows): compact, high-density productivity (48px rows)
//! - Touch (Android): one-handed thumb comfort (56px rows)
//! - Driving (BYD Seal 06EV 12.8" DiLink 100): oversized ≥60px targets & +30% type

use nsh_core::TransformKind;
use nsh_core::prelude::*;

// ============================================================================
// Motion tokens (matching Stitch Design System `9245064771937931982`)
// ============================================================================

/// Fast interactive feedback (hover, press, slider thumb).
pub const MOTION_STATE_MS: f32 = 120.0;
/// Stage crossfade (cover ↔ lyrics in car & mobile).
pub const MOTION_STAGE_MS: f32 = 240.0;
/// Entering surfaces (desktop lyrics drawer, cover scale).
pub const MOTION_ENTER_MS: f32 = 260.0;
/// Exiting surfaces.
#[allow(dead_code)]
pub const MOTION_EXIT_MS: f32 = 180.0;
/// Linked fullscreen mobile sheet choreography.
pub const MOTION_SHEET_MS: f32 = 320.0;
/// Emphasized decelerating curve (`surface-enter`).
pub const EASE_DECEL: (f32, f32, f32, f32) = (0.2, 0.0, 0.0, 1.0);
/// Emphasized accelerating curve (`surface-exit`).
#[allow(dead_code)]
pub const EASE_ACCEL: (f32, f32, f32, f32) = (0.3, 0.0, 1.0, 1.0);

/// Returns `0.0` when the user has enabled reduced motion.
#[inline]
pub fn effective_duration(ms: f32) -> f32 {
    if reduce_motion() { 0.0 } else { ms }
}

// ============================================================================
// Dark-first Ocean Cyan palette (Calm Technical Precision)
// ============================================================================

/// Base window background (`#0F1418`).
pub fn bg_surface() -> AdaptiveColor {
    rgb(0x0F1418).into()
}

/// Deepest inset surface (`#0A0F13`).
#[allow(dead_code)]
pub fn bg_surface_lowest() -> AdaptiveColor {
    rgb(0x0A0F13).into()
}

/// Header, sidebar, lyrics drawer, car stage, mobile cards (`#171C20`).
pub fn bg_surface_low() -> AdaptiveColor {
    rgb(0x171C20).into()
}

/// Docked player bar & default card surfaces (`#1B2024`).
pub fn bg_surface_container() -> AdaptiveColor {
    rgb(0x1B2024).into()
}

/// Interactive buttons, pills, desktop active track row (`#252B2F`).
pub fn bg_surface_high() -> AdaptiveColor {
    rgb(0x252B2F).into()
}

/// Inputs, slider track rails, hover elevation (`#30353A`).
pub fn bg_surface_highest() -> AdaptiveColor {
    rgb(0x30353A).into()
}

/// Subtle hover elevation over `bg_surface_low` / `bg_surface_container` rows (`#21282D`).
pub fn bg_surface_hover() -> AdaptiveColor {
    rgb(0x21282D).into()
}

/// Hover elevation over `bg_surface_high` buttons & pills (`#333B42`).
pub fn bg_surface_high_hover() -> AdaptiveColor {
    rgb(0x333B42).into()
}

/// Primary Ocean Cyan accent (`#89CEFF`).
pub fn primary() -> AdaptiveColor {
    rgb(0x89CEFF).into()
}

/// Brighter Ocean Cyan hover accent (`#A8DCFF`).
pub fn primary_hover() -> AdaptiveColor {
    rgb(0xA8DCFF).into()
}

/// Text/icon color on primary Ocean Cyan (`#00344D`).
pub fn on_primary() -> AdaptiveColor {
    rgb(0x00344D).into()
}

/// Secondary container for active folder pill, active driving row, lyrics toggle (`#234B64`).
pub fn secondary_container() -> AdaptiveColor {
    rgb(0x234B64).into()
}

/// Hover state for `secondary_container` buttons & active rows (`#2E5F7E`).
pub fn secondary_container_hover() -> AdaptiveColor {
    rgb(0x2E5F7E).into()
}

/// Tertiary amber indicator for offline cache & driving safety notice (`#FFB86E`).
pub fn tertiary() -> AdaptiveColor {
    rgb(0xFFB86E).into()
}

/// Primary text on dark surface (`#DEE3E9`).
pub fn on_surface() -> AdaptiveColor {
    rgb(0xDEE3E9).into()
}

/// Muted metadata/secondary text on dark surface (`#BEC8D2`).
pub fn on_surface_variant() -> AdaptiveColor {
    rgb(0xBEC8D2).into()
}

/// Subtle 1px hairline border (`#3E4850`).
pub fn outline_variant() -> AdaptiveColor {
    rgb(0x3E4850).into()
}

/// Highlighted border on hover (`#647480`).
pub fn outline_hover() -> AdaptiveColor {
    rgb(0x647480).into()
}

/// Stronger outline (`#88929B`).
#[allow(dead_code)]
pub fn outline() -> AdaptiveColor {
    rgb(0x88929B).into()
}

/// Error foreground (`#FFB4AB`).
pub fn error_color() -> AdaptiveColor {
    rgb(0xFFB4AB).into()
}

/// Subtle translucent rose background for destructive hover actions (e.g. remove folder `×`).
pub fn error_hover_bg() -> AdaptiveColor {
    rgba(0xFFB4AB29).into()
}

/// Translucent scrim for active equalizer overlay over cover art.
pub fn scrim_dark() -> AdaptiveColor {
    rgba(0x0F1418B8).into()
}

// ============================================================================
// Raw Hex helpers (for Canvas painters / Tailwind slider classes)
// ============================================================================

pub fn primary_hsla() -> Hsla {
    rgb(0x89CEFF).into()
}

pub fn on_primary_hsla() -> Hsla {
    rgb(0x00344D).into()
}

pub fn on_surface_hsla() -> Hsla {
    rgb(0xDEE3E9).into()
}

pub fn on_surface_variant_hsla() -> Hsla {
    rgb(0xBEC8D2).into()
}

/// Input placeholder text (`#9AA4AE`, >= 4.5:1 contrast on both `bg_surface_low` and `bg_surface_highest`).
pub fn placeholder_hsla() -> Hsla {
    rgb(0x9AA4AE).into()
}

pub fn tertiary_hsla() -> Hsla {
    rgb(0xFFB86E).into()
}

pub fn error_hsla() -> Hsla {
    rgb(0xFFB4AB).into()
}

// ============================================================================
// Three-tier Density axis
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Density {
    /// Windows Desktop: compact, high-density productivity.
    Desktop,
    /// Android Mobile: one-handed touch comfort.
    Touch,
    /// BYD Seal 06EV 12.8" DiLink 100: low-glare, ≥60px targets, +30% type.
    Driving,
}

impl Density {
    pub const fn row_min_height(self) -> f32 {
        match self {
            Self::Desktop => 48.0,
            Self::Touch => 56.0,
            Self::Driving => 76.0,
        }
    }

    pub const fn cover_thumb_size(self) -> f32 {
        match self {
            Self::Desktop => 36.0,
            Self::Touch => 44.0,
            Self::Driving => 54.0,
        }
    }

    pub const fn title_size(self) -> f32 {
        match self {
            Self::Desktop => 14.0,
            Self::Touch => 15.0,
            Self::Driving => 19.0,
        }
    }

    pub const fn subtitle_size(self) -> f32 {
        match self {
            Self::Desktop => 12.0,
            Self::Touch => 13.0,
            Self::Driving => 15.0,
        }
    }
}

// ============================================================================
// Cover art & Equalizer indicators
// ============================================================================

/// Normalizes Bilibili cover URLs (upgrading `http://` to `https://` for safer loading).
pub fn normalize_cover_url(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    if let Some(rest) = trimmed.strip_prefix("//") {
        format!("https://{rest}")
    } else if let Some(rest) = trimmed.strip_prefix("http://") {
        format!("https://{rest}")
    } else {
        trimmed.to_owned()
    }
}

/// Rounded album/video cover art with graceful fallback glyph when URL is absent.
pub fn cover_art_reactive(
    cover_url: impl Fn() -> String + Clone + 'static,
    size_pt: f32,
    radius_pt: f32,
    show_eq: Option<Box<dyn Fn() -> (bool, bool) + 'static>>,
) -> impl IntoElement {
    let url_check = cover_url.clone();
    let url_img = cover_url;

    view()
        .relative()
        .w(px(size_pt))
        .h(px(size_pt))
        .flex_shrink_0()
        .rounded(px(radius_pt))
        .overflow_hidden()
        .bg(secondary_container())
        .border_1()
        .border_color(outline_variant())
        .items_center()
        .justify_center()
        .child(
            when(
                move || !url_check().is_empty(),
                move || {
                    let u = url_img.clone();
                    image(move || normalize_cover_url(&u()))
                        .w(px(size_pt))
                        .h(px(size_pt))
                        .object_fit(ResizeMode::Cover)
                },
            )
            .otherwise(move || {
                crate::icons::icon(
                    crate::icons::Icon::MusicNote,
                    (size_pt * 0.48).clamp(16.0, 64.0),
                    primary_hsla(),
                )
            }),
        )
        .child(match show_eq {
            Some(state_fn) => {
                let st_rc = std::rc::Rc::new(state_fn);
                let st_vis = st_rc.clone();
                let st_bars = st_rc;
                when(
                    move || st_vis().0,
                    move || {
                        let st_inner = st_bars.clone();
                        let bars = [
                            (animated_value(0.4), 0.0_f32, 0.55_f32, 0.40_f32),
                            (animated_value(0.4), 200.0_f32, 1.00_f32, 0.40_f32),
                            (animated_value(0.4), 450.0_f32, 0.72_f32, 0.40_f32),
                        ];
                        let running: std::rc::Rc<std::cell::RefCell<Vec<Animation>>> =
                            std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
                        let running_eff = running.clone();
                        let bars_eff = bars.clone();

                        effect(move || {
                            let (_active, playing) = st_inner();
                            for anim in running_eff.borrow_mut().drain(..) {
                                anim.stop();
                            }
                            if playing && !reduce_motion() {
                                let mut active_anims = Vec::with_capacity(3);
                                for (val, delay_ms, _, _) in &bars_eff {
                                    let up = Animation::timing(
                                        val,
                                        1.0,
                                        Timing::new(450.0, Easing::EaseInOut),
                                    );
                                    let down = Animation::timing(
                                        val,
                                        0.35,
                                        Timing::new(450.0, Easing::EaseInOut),
                                    );
                                    let cycle = Animation::sequence([up, down])
                                        .reset_before_iteration(false)
                                        .looped(None);
                                    let anim = if *delay_ms > 0.0 {
                                        Animation::sequence([Animation::delay(*delay_ms), cycle])
                                    } else {
                                        cycle
                                    };
                                    val.set(0.35);
                                    let _ = anim.start();
                                    active_anims.push(anim);
                                }
                                *running_eff.borrow_mut() = active_anims;
                            } else {
                                for (val, _, static_play, static_pause) in &bars_eff {
                                    val.stop();
                                    val.set(if playing { *static_play } else { *static_pause });
                                }
                            }
                        });

                        let running_clean = running;
                        let bars_clean = bars.clone();
                        cleanup(move || {
                            for anim in running_clean.borrow_mut().drain(..) {
                                anim.stop();
                            }
                            for (val, _, _, _) in &bars_clean {
                                val.stop();
                            }
                        });

                        view()
                            .absolute()
                            .top(px(0.0))
                            .bottom(px(0.0))
                            .left(px(0.0))
                            .right(px(0.0))
                            .bg(scrim_dark())
                            .flex_row()
                            .items_end()
                            .justify_center()
                            .pb(px((size_pt * 0.16).max(5.0)))
                            .gap(px(3.0))
                            .child(eq_bar(&bars[0].0))
                            .child(eq_bar(&bars[1].0))
                            .child(eq_bar(&bars[2].0))
                    },
                )
                .into_element()
            }
            None => view().into_element(),
        })
}

fn eq_bar(value: &AnimatedValue) -> impl IntoElement {
    view()
        .w(px(3.0))
        .h(px(16.0))
        .rounded_full()
        .bg(primary())
        .origin_bottom()
        .bind_transform(TransformKind::ScaleY, value)
}
