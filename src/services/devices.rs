//! Device profiles for the SwiftUI canvas simulator.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Notch {
    DynamicIsland,
    Notch,
    None,
    HomeButton,
}

#[derive(Debug, Clone)]
pub struct DeviceProfile {
    pub name: &'static str,
    pub logical_width: f32,
    pub logical_height: f32,
    pub corner_radius: f32,
    pub notch: Notch,
    pub safe_top: f32,
    pub safe_bottom: f32,
    /// Bezel thickness around the screen (px at logical size).
    pub bezel: f32,
}

impl DeviceProfile {
    /// Compute the display scale so the device fits inside the available
    /// canvas area, never exceeding 1:1.
    pub fn scale(&self, available_w: f32, available_h: f32) -> f32 {
        let total_w = self.logical_width + self.bezel * 2.0;
        let total_h = self.logical_height + self.bezel * 2.0;
        let sw = available_w / total_w;
        let sh = available_h / total_h;
        sw.min(sh).min(1.0).max(0.1)
    }
}

/// All built-in device profiles, in display order.
pub const PROFILES: &[DeviceProfile] = &[
    DeviceProfile {
        name: "iPhone SE (3rd gen)",
        logical_width: 375.0,
        logical_height: 667.0,
        corner_radius: 0.0,
        notch: Notch::HomeButton,
        safe_top: 20.0,
        safe_bottom: 0.0,
        bezel: 18.0,
    },
    DeviceProfile {
        name: "iPhone 14",
        logical_width: 390.0,
        logical_height: 844.0,
        corner_radius: 47.33,
        notch: Notch::Notch,
        safe_top: 47.0,
        safe_bottom: 34.0,
        bezel: 11.0,
    },
    DeviceProfile {
        name: "iPhone 15",
        logical_width: 393.0,
        logical_height: 852.0,
        corner_radius: 55.0,
        notch: Notch::DynamicIsland,
        safe_top: 59.0,
        safe_bottom: 34.0,
        bezel: 11.0,
    },
    DeviceProfile {
        name: "iPhone 15 Pro",
        logical_width: 393.0,
        logical_height: 852.0,
        corner_radius: 55.0,
        notch: Notch::DynamicIsland,
        safe_top: 59.0,
        safe_bottom: 34.0,
        bezel: 11.0,
    },
    DeviceProfile {
        name: "iPhone 15 Pro Max",
        logical_width: 430.0,
        logical_height: 932.0,
        corner_radius: 55.0,
        notch: Notch::DynamicIsland,
        safe_top: 59.0,
        safe_bottom: 34.0,
        bezel: 11.0,
    },
    DeviceProfile {
        name: "iPhone 16 Pro",
        logical_width: 402.0,
        logical_height: 874.0,
        corner_radius: 55.0,
        notch: Notch::DynamicIsland,
        safe_top: 62.0,
        safe_bottom: 34.0,
        bezel: 10.0,
    },
    DeviceProfile {
        name: "iPhone 16 Pro Max",
        logical_width: 440.0,
        logical_height: 956.0,
        corner_radius: 55.0,
        notch: Notch::DynamicIsland,
        safe_top: 62.0,
        safe_bottom: 34.0,
        bezel: 10.0,
    },
    DeviceProfile {
        name: "iPad (10th gen)",
        logical_width: 820.0,
        logical_height: 1180.0,
        corner_radius: 18.0,
        notch: Notch::None,
        safe_top: 24.0,
        safe_bottom: 20.0,
        bezel: 20.0,
    },
    DeviceProfile {
        name: "iPad Pro 11\"",
        logical_width: 834.0,
        logical_height: 1194.0,
        corner_radius: 18.0,
        notch: Notch::None,
        safe_top: 24.0,
        safe_bottom: 20.0,
        bezel: 16.0,
    },
    DeviceProfile {
        name: "iPad Pro 13\"",
        logical_width: 1032.0,
        logical_height: 1376.0,
        corner_radius: 18.0,
        notch: Notch::None,
        safe_top: 24.0,
        safe_bottom: 20.0,
        bezel: 16.0,
    },
];

/// Index of the default profile (iPhone 15 Pro).
pub const DEFAULT_PROFILE_IDX: usize = 3;

pub fn default_profile() -> &'static DeviceProfile {
    &PROFILES[DEFAULT_PROFILE_IDX]
}
