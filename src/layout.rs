use serde::{Deserialize, Serialize};

/// Default window width shared across `cargo run` and `nsh run`.
pub const DEFAULT_WINDOW_WIDTH: u32 = 1280;
/// Default window height shared across `cargo run` and `nsh run`.
pub const DEFAULT_WINDOW_HEIGHT: u32 = 800;
/// Minimum landscape viewport width on non-desktop devices to activate car cockpit layout.
pub const CAR_LANDSCAPE_MIN_WIDTH: f32 = 840.0;

/// User-selectable adaptive layout preference:
/// - `Auto`: chooses Desktop / Mobile / Car by viewport & platform
/// - `Desktop`: Windows/macOS/Linux multi-pane layout
/// - `Mobile`: Android portrait tabbed layout
/// - `Car`: 2025 BYD Seal 06 EV (12.8" DiLink 100) landscape driving layout with oversized touch controls
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum DeviceLayout {
    #[default]
    Auto,
    Desktop,
    Mobile,
    Car,
}

/// Concrete layout mode after resolving [`DeviceLayout::Auto`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResolvedLayout {
    Desktop,
    Mobile,
    Car,
}

/// Centralized per-platform layout & density metrics (Stitch Design System `9245064771937931982`).
#[derive(Debug, Clone, Copy)]
pub struct LayoutMetrics {
    // Track list & density metrics
    pub row_min_height: f32,
    pub cover_thumb_size: f32,
    pub title_size: f32,
    pub subtitle_size: f32,
    pub track_list_outer_gap: f32,
    pub track_list_gap: f32,
    pub row_px: f32,
    pub row_py: f32,
    pub row_gap: f32,
    pub row_radius: f32,
    pub cover_gap: f32,
    pub cover_radius: f32,
    pub duration_w: f32,
    pub duration_size: f32,
    pub toolbar_title_size: f32,
    pub empty_text_size: f32,

    // Top bar metrics
    pub top_bar_px: f32,
    pub top_bar_py: f32,
    pub top_bar_gap: f32,
    pub top_bar_left_gap: f32,
    pub brand_logo_size: f32,
    pub brand_title: &'static str,
    pub brand_title_size: f32,
    pub mode_btn_px: f32,
    pub mode_btn_py: f32,
    pub mode_btn_radius: f32,
    pub mode_btn_text_size: f32,
    pub acct_btn_px: f32,
    pub acct_btn_py: f32,
    pub acct_btn_text_size: f32,

    // Settings / account panel
    pub settings_padding: f32,
}

impl ResolvedLayout {
    pub const fn metrics(self) -> LayoutMetrics {
        match self {
            Self::Desktop => LayoutMetrics {
                row_min_height: 48.0,
                cover_thumb_size: 36.0,
                title_size: 14.0,
                subtitle_size: 12.0,
                track_list_outer_gap: 6.0,
                track_list_gap: 5.0,
                row_px: 12.0,
                row_py: 6.0,
                row_gap: 12.0,
                row_radius: 10.0,
                cover_gap: 10.0,
                cover_radius: 6.0,
                duration_w: 54.0,
                duration_size: 12.5,
                toolbar_title_size: 24.0,
                empty_text_size: 14.0,
                top_bar_px: 20.0,
                top_bar_py: 11.0,
                top_bar_gap: 12.0,
                top_bar_left_gap: 12.0,
                brand_logo_size: 36.0,
                brand_title: "鱼骨头播放器",
                brand_title_size: 16.0,
                mode_btn_px: 12.0,
                mode_btn_py: 8.0,
                mode_btn_radius: 10.0,
                mode_btn_text_size: 13.0,
                acct_btn_px: 12.0,
                acct_btn_py: 8.0,
                acct_btn_text_size: 13.0,
                settings_padding: 24.0,
            },
            Self::Mobile => LayoutMetrics {
                row_min_height: 56.0,
                cover_thumb_size: 44.0,
                title_size: 15.0,
                subtitle_size: 13.0,
                track_list_outer_gap: 6.0,
                track_list_gap: 5.0,
                row_px: 12.0,
                row_py: 6.0,
                row_gap: 12.0,
                row_radius: 10.0,
                cover_gap: 10.0,
                cover_radius: 6.0,
                duration_w: 54.0,
                duration_size: 12.5,
                toolbar_title_size: 18.0,
                empty_text_size: 14.0,
                top_bar_px: 12.0,
                top_bar_py: 10.0,
                top_bar_gap: 8.0,
                top_bar_left_gap: 8.0,
                brand_logo_size: 34.0,
                brand_title: "鱼骨头播放器",
                brand_title_size: 15.5,
                mode_btn_px: 10.0,
                mode_btn_py: 7.0,
                mode_btn_radius: 10.0,
                mode_btn_text_size: 12.0,
                acct_btn_px: 11.0,
                acct_btn_py: 7.0,
                acct_btn_text_size: 12.5,
                settings_padding: 14.0,
            },
            Self::Car => LayoutMetrics {
                row_min_height: 76.0,
                cover_thumb_size: 54.0,
                title_size: 19.0,
                subtitle_size: 15.0,
                track_list_outer_gap: 12.0,
                track_list_gap: 12.0,
                row_px: 18.0,
                row_py: 12.0,
                row_gap: 16.0,
                row_radius: 14.0,
                cover_gap: 14.0,
                cover_radius: 10.0,
                duration_w: 64.0,
                duration_size: 16.0,
                toolbar_title_size: 18.0,
                empty_text_size: 18.0,
                top_bar_px: 24.0,
                top_bar_py: 14.0,
                top_bar_gap: 12.0,
                top_bar_left_gap: 12.0,
                brand_logo_size: 46.0,
                brand_title: "海豹06EV 车机",
                brand_title_size: 20.0,
                mode_btn_px: 18.0,
                mode_btn_py: 14.0,
                mode_btn_radius: 12.0,
                mode_btn_text_size: 15.0,
                acct_btn_px: 18.0,
                acct_btn_py: 14.0,
                acct_btn_text_size: 15.0,
                settings_padding: 24.0,
            },
        }
    }
}

impl DeviceLayout {
    pub const fn next(self) -> Self {
        match self {
            Self::Auto => Self::Car,
            Self::Car => Self::Desktop,
            Self::Desktop => Self::Mobile,
            Self::Mobile => Self::Auto,
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Auto => "自动适配",
            Self::Desktop => "桌面模式",
            Self::Mobile => "手机模式",
            Self::Car => "车机模式",
        }
    }

    /// Resolves `Auto` into a concrete [`ResolvedLayout`] given window width/height and desktop flag.
    pub fn resolve(self, width: f32, height: f32, is_desktop: bool) -> ResolvedLayout {
        match self {
            Self::Desktop => ResolvedLayout::Desktop,
            Self::Mobile => ResolvedLayout::Mobile,
            Self::Car => ResolvedLayout::Car,
            Self::Auto => {
                if is_desktop {
                    ResolvedLayout::Desktop
                } else if width >= CAR_LANDSCAPE_MIN_WIDTH && width > height {
                    // Wide landscape Android tablet / BYD 12.8" DiLink 100 head unit
                    ResolvedLayout::Car
                } else {
                    ResolvedLayout::Mobile
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_three_device_layouts_automatically() {
        // Windows desktop
        assert_eq!(
            DeviceLayout::Auto.resolve(
                DEFAULT_WINDOW_WIDTH as f32,
                DEFAULT_WINDOW_HEIGHT as f32,
                true
            ),
            ResolvedLayout::Desktop
        );
        // Android portrait phone
        assert_eq!(
            DeviceLayout::Auto.resolve(412.0, 915.0, false),
            ResolvedLayout::Mobile
        );
        // BYD Seal 06 EV 12.8" DiLink 100 landscape screen
        assert_eq!(
            DeviceLayout::Auto.resolve(1280.0, 720.0, false),
            ResolvedLayout::Car
        );
        // Below car landscape threshold falls back to mobile
        assert_eq!(
            DeviceLayout::Auto.resolve(CAR_LANDSCAPE_MIN_WIDTH - 1.0, 600.0, false),
            ResolvedLayout::Mobile
        );
        // Explicit override always wins
        assert_eq!(
            DeviceLayout::Car.resolve(412.0, 915.0, true),
            ResolvedLayout::Car
        );
    }

    #[test]
    fn layout_metrics_preserve_density_tiers() {
        let desk = ResolvedLayout::Desktop.metrics();
        let mob = ResolvedLayout::Mobile.metrics();
        let car = ResolvedLayout::Car.metrics();
        assert_eq!(desk.row_min_height, 48.0);
        assert_eq!(mob.row_min_height, 56.0);
        assert_eq!(car.row_min_height, 76.0);
        assert_eq!(car.brand_title, "海豹06EV 车机");
        assert_eq!(desk.brand_title, "鱼骨头播放器");
    }
}
