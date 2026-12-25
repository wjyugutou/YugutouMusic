use serde::{Deserialize, Serialize};

/// Three-device adaptive layout mode:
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

    /// Resolves `Auto` into a concrete layout given window width/height and desktop flag.
    pub fn resolve(self, width: f32, height: f32, is_desktop: bool) -> Self {
        if self != Self::Auto {
            return self;
        }
        if is_desktop {
            Self::Desktop
        } else if width >= 840.0 && width > height {
            // Wide landscape Android tablet / BYD 12.8" DiLink 100 head unit
            Self::Car
        } else {
            Self::Mobile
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
            DeviceLayout::Auto.resolve(1280.0, 800.0, true),
            DeviceLayout::Desktop
        );
        // Android portrait phone
        assert_eq!(
            DeviceLayout::Auto.resolve(412.0, 915.0, false),
            DeviceLayout::Mobile
        );
        // BYD Seal 06 EV 12.8" DiLink 100 landscape screen
        assert_eq!(
            DeviceLayout::Auto.resolve(1280.0, 720.0, false),
            DeviceLayout::Car
        );
        // Explicit override always wins
        assert_eq!(
            DeviceLayout::Car.resolve(412.0, 915.0, true),
            DeviceLayout::Car
        );
    }
}
