//! Template definitions for the Xcode-style project creation wizard.

use crate::assets;

#[allow(clippy::upper_case_acronyms)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlatformTab {
    Multiplatform,
    IOS,
    MacOS,
    WatchOS,
    TvOS,
    VisionOS,
    DriverKit,
    Other,
}

impl PlatformTab {
    pub const ALL: [PlatformTab; 8] = [
        PlatformTab::Multiplatform,
        PlatformTab::IOS,
        PlatformTab::MacOS,
        PlatformTab::WatchOS,
        PlatformTab::TvOS,
        PlatformTab::VisionOS,
        PlatformTab::DriverKit,
        PlatformTab::Other,
    ];

    pub fn label(&self) -> &'static str {
        match self {
            Self::Multiplatform => "Multiplatform",
            Self::IOS => "iOS",
            Self::MacOS => "macOS",
            Self::WatchOS => "watchOS",
            Self::TvOS => "tvOS",
            Self::VisionOS => "visionOS",
            Self::DriverKit => "DriverKit",
            Self::Other => "Other",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TemplateCategory {
    Application,
    FrameworkAndLibrary,
    Other,
}

impl TemplateCategory {
    pub fn title(&self) -> &'static str {
        match self {
            Self::Application => "Application",
            Self::FrameworkAndLibrary => "Framework & Library",
            Self::Other => "Other",
        }
    }
}

#[derive(Debug, Clone)]
pub struct TemplateItem {
    pub id: &'static str,
    pub name: &'static str,
    pub category: TemplateCategory,
    pub platforms: &'static [PlatformTab],
    pub icon_bytes: &'static [u8],
}

pub const TEMPLATES: &[TemplateItem] = &[
    TemplateItem {
        id: "app",
        name: "App",
        category: TemplateCategory::Application,
        platforms: &[PlatformTab::Multiplatform, PlatformTab::IOS, PlatformTab::MacOS, PlatformTab::WatchOS, PlatformTab::TvOS, PlatformTab::VisionOS],
        icon_bytes: assets::TEMPLATE_APP_SVG,
    },
    TemplateItem {
        id: "document_app",
        name: "Document App",
        category: TemplateCategory::Application,
        platforms: &[PlatformTab::Multiplatform, PlatformTab::IOS, PlatformTab::MacOS],
        icon_bytes: assets::TEMPLATE_DOCUMENT_SVG,
    },
    TemplateItem {
        id: "game",
        name: "Game",
        category: TemplateCategory::Application,
        platforms: &[PlatformTab::Multiplatform, PlatformTab::IOS, PlatformTab::MacOS, PlatformTab::TvOS, PlatformTab::VisionOS],
        icon_bytes: assets::TEMPLATE_GAME_SVG,
    },
    TemplateItem {
        id: "ar_app",
        name: "Augmented\nReality App",
        category: TemplateCategory::Application,
        platforms: &[PlatformTab::IOS, PlatformTab::VisionOS],
        icon_bytes: assets::TEMPLATE_AR_SVG,
    },
    TemplateItem {
        id: "app_playground",
        name: "App Playground",
        category: TemplateCategory::Application,
        platforms: &[PlatformTab::IOS, PlatformTab::MacOS],
        icon_bytes: assets::TEMPLATE_PLAYGROUND_SVG,
    },
    TemplateItem {
        id: "sticker_app",
        name: "Sticker Pack App",
        category: TemplateCategory::Application,
        platforms: &[PlatformTab::IOS],
        icon_bytes: assets::TEMPLATE_STICKER_SVG,
    },
    TemplateItem {
        id: "imessage_app",
        name: "iMessage App",
        category: TemplateCategory::Application,
        platforms: &[PlatformTab::IOS],
        icon_bytes: assets::TEMPLATE_APP_SVG,
    },
    TemplateItem {
        id: "safari_ext",
        name: "Safari Extension\nApp",
        category: TemplateCategory::Application,
        platforms: &[PlatformTab::Multiplatform, PlatformTab::IOS, PlatformTab::MacOS],
        icon_bytes: assets::TEMPLATE_SAFARI_SVG,
    },
    TemplateItem {
        id: "framework",
        name: "Framework",
        category: TemplateCategory::FrameworkAndLibrary,
        platforms: &[PlatformTab::Multiplatform, PlatformTab::IOS, PlatformTab::MacOS, PlatformTab::WatchOS, PlatformTab::TvOS, PlatformTab::VisionOS],
        icon_bytes: assets::TEMPLATE_FRAMEWORK_SVG,
    },
    TemplateItem {
        id: "static_lib",
        name: "Static Library",
        category: TemplateCategory::FrameworkAndLibrary,
        platforms: &[PlatformTab::IOS, PlatformTab::MacOS, PlatformTab::WatchOS, PlatformTab::TvOS],
        icon_bytes: assets::TEMPLATE_LIBRARY_SVG,
    },
    TemplateItem {
        id: "metal_lib",
        name: "Metal Library",
        category: TemplateCategory::FrameworkAndLibrary,
        platforms: &[PlatformTab::IOS, PlatformTab::MacOS, PlatformTab::TvOS],
        icon_bytes: assets::TEMPLATE_METAL_SVG,
    },
    TemplateItem {
        id: "audio_unit",
        name: "Audio Unit\nExtension App",
        category: TemplateCategory::Other,
        platforms: &[PlatformTab::IOS, PlatformTab::MacOS, PlatformTab::Other],
        icon_bytes: assets::TEMPLATE_AUDIO_SVG,
    },
];
