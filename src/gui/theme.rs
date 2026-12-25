//! Colours and fonts for the light and the dark appearance.

use gpui::{Hsla, WindowAppearance, rgb};

use super::fonts::Fonts;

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

#[derive(Debug, Clone, Copy)]
pub struct Theme {
    pub fonts: Fonts,
    /// The window from top to bottom: shallow water that becomes deeper.
    pub water: Hsla,
    pub deep: Hsla,
    pub depth_line: Hsla,
    /// Lets a little of the water through.
    pub panel: Hsla,
    /// Fields inside panels.
    pub background: Hsla,
    /// For what floats above panels.
    pub surface: Hsla,
    pub border: Hsla,
    pub text: Hsla,
    pub muted: Hsla,
    pub accent: Hsla,
    pub accent_text: Hsla,
    pub warning: Hsla,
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
        let deep_water: Hsla = rgb(0x0b5a66).into();
        Self {
            fonts,
            water: rgb(0xe3f1f3).into(),
            deep: rgb(0xb9dde4).into(),
            depth_line: deep_water.opacity(0.09),
            panel: gpui::white().opacity(0.88),
            background: deep_water.opacity(0.07),
            surface: rgb(0xffffff).into(),
            border: deep_water.opacity(0.16),
            text: rgb(0x0b2830).into(),
            muted: rgb(0x3b5860).into(),
            accent: rgb(0x0b7480).into(),
            accent_text: rgb(0xffffff).into(),
            warning: rgb(0xb45309).into(),
        }
    }

    fn dark(fonts: Fonts) -> Self {
        let foam: Hsla = rgb(0x9fe3ea).into();
        Self {
            fonts,
            water: rgb(0x0b2a35).into(),
            deep: rgb(0x04121a).into(),
            depth_line: foam.opacity(0.055),
            panel: Hsla::from(rgb(0x0a212b)).opacity(0.88),
            background: foam.opacity(0.07),
            surface: rgb(0x10303c).into(),
            border: foam.opacity(0.16),
            text: rgb(0xe2f3f5).into(),
            muted: rgb(0x92b4bc).into(),
            accent: rgb(0x4fd1c5).into(),
            // White would be hard to read on the brighter accent.
            accent_text: rgb(0x04211f).into(),
            warning: rgb(0xf5b83d).into(),
        }
    }

    #[cfg(test)]
    pub fn both() -> [Self; 2] {
        let fonts = Fonts { text: "Text", monospace: "Mono" };
        [Self::light(fonts), Self::dark(fonts)]
    }
}

#[cfg(test)]
mod tests;
