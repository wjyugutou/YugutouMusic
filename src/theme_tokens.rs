//! 鱼骨头播放器 — Tactical Cyber-HUD Design Tokens (Stage 2).
//!
//! Single source of truth for colors, elevation tiers, sharp industrial radii,
//! 45° chamfer clip-paths, subtle glow shadows, typography stacks, motion curves,
//! tactical cover frames, and unified equalizer indicators.

use nsh_core::TransformKind;
use nsh_core::prelude::*;

// ============================================================================
// Motion tokens
// ============================================================================

/// Fast interactive feedback (hover, press, slider thumb).
pub const MOTION_STATE_MS: f32 = 120.0;
/// Entering surfaces (desktop lyrics pane, cover scale).
pub const MOTION_ENTER_MS: f32 = 200.0;
/// Exiting surfaces.
#[allow(dead_code)]
pub const MOTION_EXIT_MS: f32 = 140.0;
/// Linked fullscreen mobile sheet choreography.
pub const MOTION_SHEET_MS: f32 = 320.0;
/// Stage crossfade (cover ↔ lyrics).
pub const MOTION_STAGE_MS: f32 = 220.0;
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
// Typography, Radius & 45° Chamfer constants
// ============================================================================

/// System monospace fallback stack for durations, BVIDs, bitrates, and HUD tags.
pub const FONT_MONO_STACK: &str = "Space Mono, Cascadia Mono, Consolas, monospace";

/// Sharp industrial corner radius scale.
#[allow(dead_code)]
pub const RADIUS_NONE: f32 = 0.0;
pub const RADIUS_SM: f32 = 2.0;
pub const RADIUS_DEFAULT: f32 = 4.0;
#[allow(dead_code)]
pub const RADIUS_MD: f32 = 6.0;
pub const RADIUS_LG: f32 = 8.0;
pub const RADIUS_FULL: f32 = 9999.0;

/// 45° chamfered CSS polygon clip-paths.
pub const CHAMFER_SM: &str =
    "polygon(5px 0, 100% 0, 100% calc(100% - 5px), calc(100% - 5px) 100%, 0 100%, 0 5px)";
pub const CHAMFER_MD: &str =
    "polygon(8px 0, 100% 0, 100% calc(100% - 8px), calc(100% - 8px) 100%, 0 100%, 0 8px)";
pub const CHAMFER_LG: &str =
    "polygon(10px 0, 100% 0, 100% calc(100% - 10px), calc(100% - 10px) 100%, 0 100%, 0 10px)";

// ============================================================================
// Centralized Hex Palette & Slider Classes (Zero hex literals in src/ui/**)
// ============================================================================

pub const HEX_BG_SURFACE: u32 = 0x0A0C10;
pub const HEX_BG_PANEL: u32 = 0x11151C;
pub const HEX_BG_CARD: u32 = 0x181E29;
pub const HEX_BG_CARD_HOVER: u32 = 0x202836;
pub const HEX_BG_SELECTED: u32 = 0x0F2730;
pub const HEX_BG_SELECTED_HOVER: u32 = 0x14333F;
pub const HEX_PRIMARY: u32 = 0x00F0FF;
pub const HEX_PRIMARY_HOVER: u32 = 0x38F6FF;
pub const HEX_ON_PRIMARY: u32 = 0x0A0C10;
pub const HEX_SECONDARY: u32 = 0xFCEE0A;
pub const HEX_ON_SECONDARY: u32 = 0x0A0C10;
pub const HEX_TERTIARY: u32 = 0xFF2A85;
pub const HEX_OUTLINE: u32 = 0x232C3D;
pub const HEX_OUTLINE_BRIGHT: u32 = 0x384661;
pub const HEX_ON_SURFACE: u32 = 0xF0F4F8;
pub const HEX_ON_SURFACE_VARIANT: u32 = 0x94A3B8;
pub const HEX_ON_SURFACE_HUD: u32 = 0xBCC8D8;
pub const HEX_PLACEHOLDER: u32 = 0x8896A8;
pub const HEX_ERROR: u32 = 0xFF5449;

/// Structural Tailwind classes for `nsh_base::slider` (colors stay in typed styles).
pub const SLIDER_TRACK_CLASS_DESKTOP: &str = "h-5 justify-center cursor-pointer";
pub const SLIDER_TRACK_CLASS_MOBILE: &str = "h-7 justify-center cursor-pointer";
pub const SLIDER_TRACK_CLASS_CAR: &str = "h-9 justify-center cursor-pointer";
pub const SLIDER_TRACK_CLASS_VOLUME: &str = "h-6 justify-center cursor-pointer";

pub const SLIDER_THUMB_CLASS_COMPACT: &str =
    "size-3 rounded-full cursor-pointer transition duration-[120ms] ease-out hover:scale-125 group-hover:scale-110 data-dragging:scale-125 active:scale-125";
pub const SLIDER_THUMB_CLASS_MOBILE: &str =
    "size-3.5 rounded-full cursor-pointer transition duration-[120ms] ease-out hover:scale-125 group-hover:scale-110 data-dragging:scale-125 active:scale-125";
pub const SLIDER_THUMB_CLASS_CAR: &str =
    "size-6 rounded-full cursor-pointer transition duration-[120ms] ease-out hover:scale-110 group-hover:scale-105 data-dragging:scale-115 active:scale-115";
pub const SLIDER_BUBBLE_VISIBILITY_CLASS: &str =
    "opacity-0 group-hover:opacity-100 group-data-dragging:opacity-100 group-focus-visible:opacity-100 transition duration-[120ms] ease-out";

// ============================================================================
// 4-Tier Carbon Black Surface Hierarchy
// ============================================================================

/// L0 deepest viewport canvas (`#0A0C10`).
pub fn bg_surface() -> AdaptiveColor {
    rgb(HEX_BG_SURFACE).into()
}

/// L1 top bar, sidebar, lyrics pane, player bar, car/mobile panels (`#11151C`).
pub fn bg_surface_panel() -> AdaptiveColor {
    rgb(HEX_BG_PANEL).into()
}

/// L1 frosted glass panel (`#11151C` @ 92% alpha) for mobile drawer sheets.
pub fn bg_surface_panel_glass() -> AdaptiveColor {
    rgba(0x11151CEB).into()
}

/// L2 interactive cards, secondary buttons, slider rails, row hover (`#181E29`).
pub fn bg_surface_card() -> AdaptiveColor {
    rgb(HEX_BG_CARD).into()
}

/// Elevated hover over `bg_surface_card` (`#202836`).
pub fn bg_surface_card_hover() -> AdaptiveColor {
    rgb(HEX_BG_CARD_HOVER).into()
}

/// L3 active / playing track row & selected folder (`#0F2730`).
pub fn bg_surface_selected() -> AdaptiveColor {
    rgb(HEX_BG_SELECTED).into()
}

/// Hover over `bg_surface_selected` (`#14333F`).
#[allow(dead_code)]
pub fn bg_surface_selected_hover() -> AdaptiveColor {
    rgb(HEX_BG_SELECTED_HOVER).into()
}

// ============================================================================
// Semantic Interactive Palette
// ============================================================================

/// Electric Cyan primary interactive accent (`#00F0FF`).
pub fn primary() -> AdaptiveColor {
    rgb(HEX_PRIMARY).into()
}

/// Brighter Electric Cyan hover accent (`#38F6FF`).
pub fn primary_hover() -> AdaptiveColor {
    rgb(HEX_PRIMARY_HOVER).into()
}

/// Deep carbon foreground on electric cyan (`#0A0C10`).
pub fn on_primary() -> AdaptiveColor {
    rgb(HEX_ON_PRIMARY).into()
}

/// Cyber Yellow status badge accent (`#FCEE0A`).
#[allow(dead_code)]
pub fn secondary() -> AdaptiveColor {
    rgb(HEX_SECONDARY).into()
}

/// Deep carbon foreground on cyber yellow (`#0A0C10`).
#[allow(dead_code)]
pub fn on_secondary() -> AdaptiveColor {
    rgb(HEX_ON_SECONDARY).into()
}

/// Neon Magenta accent (`#FF2A85`).
#[allow(dead_code)]
pub fn tertiary() -> AdaptiveColor {
    rgb(HEX_TERTIARY).into()
}

/// 1px crisp structural border (`#232C3D`).
pub fn outline() -> AdaptiveColor {
    rgb(HEX_OUTLINE).into()
}

/// High-contrast 1px border for car HUD anti-glare & hovered frames (`#384661`).
pub fn outline_bright() -> AdaptiveColor {
    rgb(HEX_OUTLINE_BRIGHT).into()
}

/// Primary foreground text (`#F0F4F8`).
pub fn on_surface() -> AdaptiveColor {
    rgb(HEX_ON_SURFACE).into()
}

/// Muted metadata / secondary text (`#94A3B8`).
pub fn on_surface_variant() -> AdaptiveColor {
    rgb(HEX_ON_SURFACE_VARIANT).into()
}

/// High-contrast secondary text for car cockpit readability (`#BCC8D8`).
#[allow(dead_code)]
pub fn on_surface_hud() -> AdaptiveColor {
    rgb(HEX_ON_SURFACE_HUD).into()
}

/// Error foreground (`#FF5449`).
#[allow(dead_code)]
pub fn error_color() -> AdaptiveColor {
    rgb(HEX_ERROR).into()
}

/// Subtle translucent rose background for destructive hover actions.
#[allow(dead_code)]
pub fn error_hover_bg() -> AdaptiveColor {
    rgba(0xFF544929).into()
}

/// Subtle translucent rose tint & border for error/logged-out badges and buttons.
#[allow(dead_code)]
pub fn error_tint_bg() -> AdaptiveColor {
    rgba(0xFF54491F).into()
}
#[allow(dead_code)]
pub fn error_border_soft() -> AdaptiveColor {
    rgba(0xFF544966).into()
}

/// Translucent scrim for active equalizer overlay over cover art.
pub fn scrim_dark() -> AdaptiveColor {
    rgba(0x0A0C10B8).into()
}

/// Semantic badge & HUD highlight tints.
#[allow(dead_code)]
pub fn primary_tint_bg() -> AdaptiveColor {
    rgba(0x00F0FF1F).into()
}
#[allow(dead_code)]
pub fn primary_border_soft() -> AdaptiveColor {
    rgba(0x00F0FF59).into()
}
#[allow(dead_code)]
pub fn secondary_tint_bg() -> AdaptiveColor {
    rgba(0xFCEE0A1F).into()
}
#[allow(dead_code)]
pub fn secondary_border_soft() -> AdaptiveColor {
    rgba(0xFCEE0A59).into()
}
#[allow(dead_code)]
pub fn neutral_tint_bg() -> AdaptiveColor {
    rgba(0x94A3B81A).into()
}

// ============================================================================
// Raw HSLA helpers (Canvas painters & inline styles)
// ============================================================================

pub fn primary_hsla() -> Hsla {
    rgb(HEX_PRIMARY).into()
}
#[allow(dead_code)]
pub fn primary_hover_hsla() -> Hsla {
    rgb(HEX_PRIMARY_HOVER).into()
}
pub fn on_primary_hsla() -> Hsla {
    rgb(HEX_ON_PRIMARY).into()
}
#[allow(dead_code)]
pub fn secondary_hsla() -> Hsla {
    rgb(HEX_SECONDARY).into()
}
#[allow(dead_code)]
pub fn on_secondary_hsla() -> Hsla {
    rgb(HEX_ON_SECONDARY).into()
}
#[allow(dead_code)]
pub fn tertiary_hsla() -> Hsla {
    rgb(HEX_TERTIARY).into()
}
#[allow(dead_code)]
pub fn outline_hsla() -> Hsla {
    rgb(HEX_OUTLINE).into()
}
#[allow(dead_code)]
pub fn outline_bright_hsla() -> Hsla {
    rgb(HEX_OUTLINE_BRIGHT).into()
}
pub fn on_surface_hsla() -> Hsla {
    rgb(HEX_ON_SURFACE).into()
}
pub fn on_surface_variant_hsla() -> Hsla {
    rgb(HEX_ON_SURFACE_VARIANT).into()
}
#[allow(dead_code)]
pub fn on_surface_hud_hsla() -> Hsla {
    rgb(HEX_ON_SURFACE_HUD).into()
}
#[allow(dead_code)]
pub fn placeholder_hsla() -> Hsla {
    rgb(HEX_PLACEHOLDER).into()
}
#[allow(dead_code)]
pub fn error_hsla() -> Hsla {
    rgb(HEX_ERROR).into()
}
#[allow(dead_code)]
pub fn bg_surface_hsla() -> Hsla {
    rgb(HEX_BG_SURFACE).into()
}
#[allow(dead_code)]
pub fn bg_surface_panel_hsla() -> Hsla {
    rgb(HEX_BG_PANEL).into()
}
#[allow(dead_code)]
pub fn bg_surface_card_hsla() -> Hsla {
    rgb(HEX_BG_CARD).into()
}
#[allow(dead_code)]
pub fn bg_surface_selected_hsla() -> Hsla {
    rgb(HEX_BG_SELECTED).into()
}

// ============================================================================
// Subtle Cyber-HUD Glow BoxShadow Helpers
// ============================================================================

/// Restrained electric cyan glow for primary chamfered play buttons (`0 0 12px rgba(0,240,255,0.28)`).
pub fn glow_primary() -> [BoxShadow; 1] {
    [BoxShadow {
        offset_x: px(0.0),
        offset_y: px(0.0),
        blur: px(12.0),
        spread: px(0.0),
        color: rgba(0x00F0FF47).into(),
        inset: false,
    }]
}

/// Active progress bar & slider thumb glow (`0 0 10px rgba(0,240,255,0.45)`).
pub fn glow_track() -> [BoxShadow; 1] {
    [BoxShadow {
        offset_x: px(0.0),
        offset_y: px(0.0),
        blur: px(10.0),
        spread: px(0.0),
        color: rgba(0x00F0FF73).into(),
        inset: false,
    }]
}

/// Focused / hovered ring glow for interactive HUD triggers.
pub fn glow_press_ring() -> [BoxShadow; 1] {
    [BoxShadow {
        offset_x: px(0.0),
        offset_y: px(0.0),
        blur: px(16.0),
        spread: px(2.0),
        color: rgba(0x00F0FF59).into(),
        inset: false,
    }]
}

// ============================================================================
// Equalizer Indicator & Tactical Cover Frames
// ============================================================================

const EQ_MAX_HEIGHT_PT: f32 = 14.0;
const EQ_PAUSED_SCALE: f32 = 6.0 / EQ_MAX_HEIGHT_PT;

/// Unified Cyber-HUD equalizer indicator:
/// - `animated == true` (Desktop / Mobile): 3 vertical `2px` electric cyan bars (`2px` gap)
///   with `680ms / 520ms / 760ms` cycles driven by `animated_value` + `ScaleY` + `origin_bottom()`.
///   Freezes at `6px` height when paused or when `reduce_motion()` is active.
/// - `animated == false` (Car HUD): zero loop animations, renders a static `Icon::GraphicEq`.
pub fn eq_indicator(
    active_playing_fn: impl Fn() -> bool + 'static,
    animated: bool,
) -> impl IntoElement {
    if !animated {
        return view()
            .items_center()
            .justify_center()
            .child(crate::icons::icon(
                crate::icons::Icon::GraphicEq,
                18.0,
                primary_hsla(),
            ))
            .into_element();
    }

    // Half-cycle durations so full up+down periods match 680ms / 520ms / 760ms.
    let bars = [
        (animated_value(EQ_PAUSED_SCALE), 340.0_f32, 0.0_f32),
        (animated_value(EQ_PAUSED_SCALE), 260.0_f32, 130.0_f32),
        (animated_value(EQ_PAUSED_SCALE), 380.0_f32, 240.0_f32),
    ];
    let running: std::rc::Rc<std::cell::RefCell<Vec<Animation>>> =
        std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let running_eff = running.clone();
    let bars_eff = bars.clone();

    effect(move || {
        let playing = active_playing_fn();
        for anim in running_eff.borrow_mut().drain(..) {
            anim.stop();
        }
        if playing && !reduce_motion() {
            let mut active_anims = Vec::with_capacity(3);
            for (val, half_ms, delay_ms) in &bars_eff {
                let up = Animation::timing(val, 1.0, Timing::new(*half_ms, Easing::EaseInOut));
                let down = Animation::timing(val, 0.28, Timing::new(*half_ms, Easing::EaseInOut));
                let cycle = Animation::sequence([up, down])
                    .reset_before_iteration(false)
                    .looped(None);
                let anim = if *delay_ms > 0.0 {
                    Animation::sequence([Animation::delay(*delay_ms), cycle])
                } else {
                    cycle
                };
                val.set(0.28);
                let _ = anim.start();
                active_anims.push(anim);
            }
            *running_eff.borrow_mut() = active_anims;
        } else {
            for (val, _, _) in &bars_eff {
                val.stop();
                val.set(EQ_PAUSED_SCALE);
            }
        }
    });

    let running_clean = running;
    let bars_clean = bars.clone();
    cleanup(move || {
        for anim in running_clean.borrow_mut().drain(..) {
            anim.stop();
        }
        for (val, _, _) in &bars_clean {
            val.stop();
        }
    });

    view()
        .h(px(EQ_MAX_HEIGHT_PT))
        .flex_row()
        .items_end()
        .justify_center()
        .gap(px(2.0))
        .child(eq_bar(&bars[0].0))
        .child(eq_bar(&bars[1].0))
        .child(eq_bar(&bars[2].0))
        .into_element()
}

fn eq_bar(value: &AnimatedValue) -> impl IntoElement {
    view()
        .w(px(2.0))
        .h(px(EQ_MAX_HEIGHT_PT))
        .rounded(px(1.0))
        .bg(primary())
        .origin_bottom()
        .bind_transform(TransformKind::ScaleY, value)
}

/// Corner placement for optional tactical HUD telemetry badge on cover art.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HudBadgeCorner {
    TopRight,
    BottomRight,
}

/// Tactical cover art frame with optional corner monospace telemetry badge
/// and optional 4-corner electric cyan HUD crosshair reticles.
pub fn hud_cover_frame(
    cover_url: impl Fn() -> String + Clone + 'static,
    size_pt: f32,
    radius_pt: f32,
    border_color: AdaptiveColor,
    corner_badge: Option<(HudBadgeCorner, Box<dyn Fn() -> String + 'static>)>,
    crosshairs: bool,
) -> impl IntoElement {
    let url_check = cover_url.clone();
    let url_img = cover_url;

    let badge_layer = match corner_badge {
        Some((corner, badge_fn)) => {
            let badge_rc = std::rc::Rc::new(badge_fn);
            let b_vis = badge_rc.clone();
            let b_txt = badge_rc;
            when(
                move || !b_vis().is_empty(),
                move || {
                    let b_t = b_txt.clone();
                    view()
                        .absolute()
                        .map(|v| match corner {
                            HudBadgeCorner::TopRight => v.top(px(6.0)).right(px(6.0)),
                            HudBadgeCorner::BottomRight => v.bottom(px(6.0)).right(px(6.0)),
                        })
                        .px(px(6.0))
                        .py(px(2.0))
                        .rounded(px(RADIUS_SM))
                        .bg(bg_surface_panel_glass())
                        .border_1()
                        .border_color(primary_border_soft())
                        .child(
                            text(move || b_t())
                                .font_family(FONT_MONO_STACK)
                                .tabular_nums()
                                .text_size(px(10.0))
                                .font_weight(FontWeight::BOLD)
                                .text_color(primary()),
                        )
                },
            )
            .into_element()
        }
        None => view().into_element(),
    };

    let base_box = view()
        .relative()
        .w(px(size_pt))
        .h(px(size_pt))
        .flex_shrink_0()
        .rounded(px(radius_pt))
        .overflow_hidden()
        .bg(bg_surface_card())
        .border_1()
        .border_color(border_color)
        .items_center()
        .justify_center()
        .child(
            when(
                move || !url_check().is_empty(),
                move || {
                    let u = url_img.clone();
                    image(move || u())
                        .w(px(size_pt))
                        .h(px(size_pt))
                        .object_fit(ResizeMode::Cover)
                },
            )
            .otherwise(move || {
                crate::icons::icon(
                    crate::icons::Icon::MusicNote,
                    (size_pt * 0.44).clamp(16.0, 64.0),
                    primary_hsla(),
                )
            }),
        )
        .child(badge_layer);

    if !crosshairs {
        return base_box.into_element();
    }

    view()
        .relative()
        .w(px(size_pt))
        .h(px(size_pt))
        .flex_shrink_0()
        .child(base_box)
        .child(hud_crosshair_corner(true, true))
        .child(hud_crosshair_corner(true, false))
        .child(hud_crosshair_corner(false, true))
        .child(hud_crosshair_corner(false, false))
        .into_element()
}

fn hud_crosshair_corner(top: bool, left: bool) -> impl IntoElement {
    let arm = 12.0_f32;
    let offset = -3.0_f32;
    view()
        .absolute()
        .pointer_events(PointerEvents::None)
        .w(px(arm))
        .h(px(arm))
        .map(|v| if top { v.top(px(offset)) } else { v.bottom(px(offset)) })
        .map(|v| if left { v.left(px(offset)) } else { v.right(px(offset)) })
        .child(
            view()
                .absolute()
                .w(px(arm))
                .h(px(2.0))
                .bg(primary())
                .map(|v| if top { v.top(px(0.0)) } else { v.bottom(px(0.0)) })
                .left(px(0.0)),
        )
        .child(
            view()
                .absolute()
                .w(px(2.0))
                .h(px(arm))
                .bg(primary())
                .top(px(0.0))
                .map(|v| if left { v.left(px(0.0)) } else { v.right(px(0.0)) }),
        )
}

/// Cover art with graceful fallback glyph and optional playing equalizer scrim.
/// Stage 3 keeps this helper for compact list rows; full-size stages use [`hud_cover_frame`].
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
        .bg(bg_surface_card())
        .border_1()
        .border_color(outline())
        .items_center()
        .justify_center()
        .child(
            when(
                move || !url_check().is_empty(),
                move || {
                    let u = url_img.clone();
                    image(move || u())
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
                let st_play = st_rc;
                when(
                    move || st_vis().0,
                    move || {
                        let st_inner = st_play.clone();
                        view()
                            .absolute()
                            .top(px(0.0))
                            .bottom(px(0.0))
                            .left(px(0.0))
                            .right(px(0.0))
                            .bg(scrim_dark())
                            .items_center()
                            .justify_center()
                            .child(eq_indicator(move || st_inner().1, true))
                    },
                )
                .into_element()
            }
            None => view().into_element(),
        })
}
