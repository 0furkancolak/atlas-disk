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
    /// Bars around the content.
    pub window: Hsla,
    /// Lists, the chart and menus.
    pub panel: Hsla,
    /// Below the mouse, and the selected row.
    pub hover: Hsla,
    pub border: Hsla,
    pub text: Hsla,
    pub muted: Hsla,
    /// Focus, the primary button and selected data.
    pub accent: Hsla,
    pub accent_text: Hsla,
    pub error: Hsla,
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

    pub fn label(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::Light => "light",
            Self::Dark => "dark",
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
            fonts,
            window: rgb(0xf6f6f6).into(),
            panel: rgb(0xffffff).into(),
            hover: rgb(0xececec).into(),
            border: rgb(0xdcdcdc).into(),
            text: rgb(0x171717).into(),
            muted: rgb(0x525252).into(),
            accent: rgb(0x1d4fd7).into(),
            accent_text: rgb(0xffffff).into(),
            error: rgb(0xb42318).into(),
            warning: rgb(0x8a5300).into(),
        }
    }

    fn dark(fonts: Fonts) -> Self {
        Self {
            fonts,
            window: rgb(0x121212).into(),
            panel: rgb(0x181818).into(),
            hover: rgb(0x242424).into(),
            border: rgb(0x2c2c2c).into(),
            text: rgb(0xededed).into(),
            muted: rgb(0xa3a3a3).into(),
            accent: rgb(0x8ab0ff).into(),
            accent_text: rgb(0x121212).into(),
            error: rgb(0xff8a80).into(),
            warning: rgb(0xe8b45a).into(),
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
