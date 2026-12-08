use gpui::{Hsla, rgb};

/// Dalgona palette matching `D:\gdk\gdk\src\ui\theme.rs`.
/// Matte dark charcoal surfaces, 1px hairline borders, 0px rounding,
/// softened warm off-white text, and latte-cream (#F4E8D0) accent.
pub struct DalgonaTheme;

impl DalgonaTheme {
    pub fn bg() -> Hsla {
        rgb(0x181818).into()
    }

    pub fn surface() -> Hsla {
        rgb(0x1E1E1E).into()
    }

    pub fn control_bg() -> Hsla {
        rgb(0x252525).into()
    }

    pub fn raised() -> Hsla {
        rgb(0x2A2A2A).into()
    }

    pub fn border() -> Hsla {
        rgb(0x323232).into()
    }

    pub fn border_subtle() -> Hsla {
        rgb(0x242424).into()
    }

    pub fn text() -> Hsla {
        rgb(0xC8C5BE).into()
    }

    pub fn text_bright() -> Hsla {
        rgb(0xE6E2D8).into()
    }

    pub fn muted() -> Hsla {
        rgb(0x7C7C7C).into()
    }

    pub fn accent() -> Hsla {
        rgb(0xF4E8D0).into()
    }

    pub fn on_accent() -> Hsla {
        rgb(0x181818).into()
    }

    pub fn warm_mid() -> Hsla {
        rgb(0x998373).into()
    }

    pub fn danger() -> Hsla {
        rgb(0xC86464).into()
    }

    pub const FONT_MONO: &'static str = "JetBrains Mono";
}
