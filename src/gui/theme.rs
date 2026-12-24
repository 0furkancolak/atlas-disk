//! Colours and fonts for the light and the dark appearance.

use gpui::{Hsla, WindowAppearance, rgb};

use super::fonts::Fonts;

/// Calm colours for the branches of the treemap. Neighbours in this list differ clearly.
const BRANCH_COLORS: [u32; 8] =
    [0x5b8def, 0x2fb5a5, 0xe0a23b, 0x9b7bea, 0xe57a92, 0x6bb56b, 0xe88b5a, 0x4fa9d1];
/// Deeper folders do not get stronger colours.
const MAX_SHADED_DEPTH: usize = 4;

/// What the user chose. Not kept after the window closes.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ThemeChoice {
    #[default]
    System,
    Light,
    Dark,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Brightness {
    Light,
    Dark,
}

/// How much a treemap tile stands out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TileKind {
    File,
    Folder { depth: usize },
}

#[derive(Debug, Clone, Copy)]
pub struct Theme {
    brightness: Brightness,
    pub fonts: Fonts,
    pub background: Hsla,
    pub surface: Hsla,
    pub border: Hsla,
    pub text: Hsla,
    pub muted: Hsla,
    pub accent: Hsla,
    pub accent_text: Hsla,
    pub warning: Hsla,
    pub danger: Hsla,
}

impl ThemeChoice {
    pub fn next(self) -> Self {
        match self {
            Self::System => Self::Light,
            Self::Light => Self::Dark,
            Self::Dark => Self::System,
        }
    }

    fn brightness(self, system: WindowAppearance) -> Brightness {
        match (self, system) {
            (Self::Light, _) => Brightness::Light,
            (Self::Dark, _) => Brightness::Dark,
            (Self::System, WindowAppearance::Light | WindowAppearance::VibrantLight) => Brightness::Light,
            (Self::System, WindowAppearance::Dark | WindowAppearance::VibrantDark) => Brightness::Dark,
        }
    }
}

impl Theme {
    pub fn new(choice: ThemeChoice, system: WindowAppearance, fonts: Fonts) -> Self {
        match choice.brightness(system) {
            Brightness::Light => Self::light(fonts),
            Brightness::Dark => Self::dark(fonts),
        }
    }

    fn light(fonts: Fonts) -> Self {
        Self {
            brightness: Brightness::Light,
            fonts,
            background: rgb(0xf7f8fa).into(),
            surface: rgb(0xffffff).into(),
            border: rgb(0xe4e7ec).into(),
            text: rgb(0x1a1d23).into(),
            muted: rgb(0x667085).into(),
            accent: rgb(0x3b6ff5).into(),
            accent_text: rgb(0xffffff).into(),
            warning: rgb(0xd97706).into(),
            danger: rgb(0xdc2626).into(),
        }
    }

    fn dark(fonts: Fonts) -> Self {
        Self {
            brightness: Brightness::Dark,
            fonts,
            background: rgb(0x15171c).into(),
            surface: rgb(0x1d2027).into(),
            border: rgb(0x2c313b).into(),
            text: rgb(0xe8eaed).into(),
            muted: rgb(0x98a1b0).into(),
            accent: rgb(0x6c93ff).into(),
            // White would be hard to read on the brighter accent.
            accent_text: rgb(0x10131a).into(),
            warning: rgb(0xfbbf24).into(),
            danger: rgb(0xf87171).into(),
        }
    }

    /// The colour of an entry of the open folder and of everything inside it.
    pub fn branch(&self, branch: usize) -> Hsla {
        rgb(BRANCH_COLORS[branch % BRANCH_COLORS.len()]).into()
    }

    /// Folders are a light tint, so that the files in them stand out.
    pub fn tile(&self, branch: usize, kind: TileKind) -> Hsla {
        let strength = match (kind, self.brightness) {
            (TileKind::File, Brightness::Light) => 0.42,
            (TileKind::File, Brightness::Dark) => 0.48,
            (TileKind::Folder { depth }, _) => 0.14 + 0.05 * depth.min(MAX_SHADED_DEPTH) as f32,
        };
        self.surface.blend(self.branch(branch).opacity(strength))
    }
}

#[cfg(test)]
mod tests;
