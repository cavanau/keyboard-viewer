use std::path::PathBuf;

use serde::{Deserialize, Serialize};

pub const BASE_UNIT_PX: f32 = 34.0;
pub const BASE_GAP_PX: f32 = 3.0;
pub const BASE_PAD_PX: f32 = 8.0;
pub const MIN_SCALE: f32 = 0.55;
pub const MAX_SCALE: f32 = 2.50;
pub const MIN_OPACITY: f32 = 0.35;
pub const MAX_OPACITY: f32 = 1.00;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum GlyphMode {
    /// Single glyph centered on each keycap.
    Marshmallow,
    /// Two glyphs per keycap (primary + secondary language overlay).
    Dual,
}

impl GlyphMode {
    pub fn label(self) -> &'static str {
        match self {
            Self::Marshmallow => "marshmallow",
            Self::Dual => "dual",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum KeyboardLayoutId {
    LatinUs,
    RussianJcuken,
}

impl KeyboardLayoutId {
    pub const ALL: &'static [KeyboardLayoutId] = &[Self::LatinUs, Self::RussianJcuken];

    pub fn short_name(self) -> &'static str {
        match self {
            Self::LatinUs => "latin (us)",
            Self::RussianJcuken => "russian (йцукен)",
        }
    }

    pub fn badge(self) -> &'static str {
        match self {
            Self::LatinUs => "en",
            Self::RussianJcuken => "ru",
        }
    }
}

/// Predefined screen docking positions within the active monitor's work area.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum DockPosition {
    TopLeft,
    TopMiddle,
    TopRight,
    MiddleLeft,
    Center,
    MiddleRight,
    BottomLeft,
    BottomMiddle,
    BottomRight,
}

/// Persisted user configuration for the keyboard overlay.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    pub glyph_mode: GlyphMode,
    pub primary_layout: KeyboardLayoutId,
    pub secondary_layout: KeyboardLayoutId,
    pub scale: f32,
    pub opacity: f32,
    pub always_on_top: bool,
    pub click_through: bool,
    pub hide_from_taskbar: bool,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            glyph_mode: GlyphMode::Marshmallow,
            primary_layout: KeyboardLayoutId::LatinUs,
            secondary_layout: KeyboardLayoutId::RussianJcuken,
            scale: 1.0,
            opacity: 1.0,
            always_on_top: true,
            click_through: false,
            hide_from_taskbar: true,
        }
    }
}

impl AppConfig {
    pub fn clamp(&mut self) {
        self.scale = self.scale.clamp(MIN_SCALE, MAX_SCALE);
        self.opacity = self.opacity.clamp(MIN_OPACITY, MAX_OPACITY);
    }

    /// Ideal logical window dimensions (width, height) for a given scale factor.
    pub fn window_size_for_scale(scale: f32) -> (f32, f32) {
        let s = scale.clamp(MIN_SCALE, MAX_SCALE);
        let unit = BASE_UNIT_PX * s;
        let gap = (BASE_GAP_PX * s).max(1.5);
        let pad = (BASE_PAD_PX * s).max(4.0);
        let board_w = 15.0 * unit - gap;
        let board_h = 5.0 * unit - gap;
        ((board_w + pad * 2.0).round(), (board_h + pad * 2.0).round())
    }

    pub fn config_path() -> Option<PathBuf> {
        #[cfg(target_os = "windows")]
        {
            std::env::var_os("APPDATA")
                .map(PathBuf::from)
                .map(|p| p.join("keyboard-viewer").join("config.json"))
        }
        #[cfg(not(target_os = "windows"))]
        {
            std::env::var_os("HOME").map(PathBuf::from).map(|p| {
                p.join(".config")
                    .join("keyboard-viewer")
                    .join("config.json")
            })
        }
    }

    pub fn load() -> Self {
        let Some(path) = Self::config_path() else {
            return Self::default();
        };
        let Ok(raw) = std::fs::read_to_string(path) else {
            return Self::default();
        };
        let mut cfg = serde_json::from_str::<Self>(&raw).unwrap_or_default();
        cfg.clamp();
        cfg
    }

    pub fn save(&self) {
        let Some(path) = Self::config_path() else {
            return;
        };
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = std::fs::write(path, json);
        }
    }
}
