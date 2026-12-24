//! Colours for the light and the dark appearance.

use gpui::{Hsla, WindowAppearance, hsla, rgb};

/// Neighbouring hues are far apart when the hue advances by the golden ratio.
const GOLDEN_RATIO: f32 = 0.618_034;
const FIRST_HUE: f32 = 0.58;
/// Deeper levels do not change the colour further.
const MAX_SHADED_DEPTH: usize = 5;

#[derive(Debug, Clone, Copy)]
pub struct Theme {
    is_dark: bool,
    pub background: Hsla,
    pub panel: Hsla,
    pub border: Hsla,
    pub text: Hsla,
    pub muted: Hsla,
    pub accent: Hsla,
    pub accent_text: Hsla,
    pub warning: Hsla,
}

impl Theme {
    pub fn for_appearance(appearance: WindowAppearance) -> Self {
        match appearance {
            WindowAppearance::Dark | WindowAppearance::VibrantDark => Self::dark(),
            WindowAppearance::Light | WindowAppearance::VibrantLight => Self::light(),
        }
    }

    fn dark() -> Self {
        Self {
            is_dark: true,
            background: rgb(0x1c1d21).into(),
            panel: rgb(0x26282d).into(),
            border: rgb(0x3b3e45).into(),
            text: rgb(0xe6e7ea).into(),
            muted: rgb(0x9da1aa).into(),
            accent: rgb(0x3d7de0).into(),
            accent_text: rgb(0xffffff).into(),
            warning: rgb(0xe2b04a).into(),
        }
    }

    fn light() -> Self {
        Self {
            is_dark: false,
            background: rgb(0xf7f7f8).into(),
            panel: rgb(0xffffff).into(),
            border: rgb(0xd5d7dc).into(),
            text: rgb(0x1f2126).into(),
            muted: rgb(0x646973).into(),
            accent: rgb(0x2563c9).into(),
            accent_text: rgb(0xffffff).into(),
            warning: rgb(0x8f5f00).into(),
        }
    }

    /// Entries of one branch share a hue, and each level stands out from the one around it.
    pub fn tile(&self, branch: usize, depth: usize) -> Hsla {
        let hue = (FIRST_HUE + branch as f32 * GOLDEN_RATIO).fract();
        let depth = depth.min(MAX_SHADED_DEPTH) as f32;
        if self.is_dark {
            hsla(hue, 0.38, 0.23 + depth * 0.04, 1.0)
        } else {
            hsla(hue, 0.55, 0.87 - depth * 0.04, 1.0)
        }
    }
}
