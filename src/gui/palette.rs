//! What the colours of the chart mean.

use gpui::{Hsla, rgb};

use super::insights::Traits;
use super::theme::Theme;
use crate::date;
use crate::filetype::FileType;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ColorMode {
    #[default]
    Type,
    Age,
    Depth,
}

/// One line of the explanation.
#[derive(Debug, Clone, PartialEq)]
pub struct LegendEntry {
    pub color: Hsla,
    pub label: &'static str,
}

/// Limit in days, colour and name. The older, the darker.
const AGES: [(u32, u32, &str); 5] = [
    (30, 0xbfd2f3, "Last month"),
    (182, 0x95b2e5, "Half a year"),
    (365, 0x6d92d6, "One year"),
    (1095, 0x4972c0, "Three years"),
    (u32::MAX, 0x2d54a0, "Older"),
];
const DEPTHS: [(u32, &str); 6] = [
    (0xbfd2f3, "Level 1"),
    (0x95b2e5, "2"),
    (0x6d92d6, "3"),
    (0x4972c0, "4"),
    (0x2d54a0, "5"),
    (0x1e3a71, "6 or deeper"),
];

impl ColorMode {
    pub const ALL: [Self; 3] = [Self::Type, Self::Age, Self::Depth];

    pub fn label(self) -> &'static str {
        match self {
            Self::Type => "Type",
            Self::Age => "Age",
            Self::Depth => "Depth",
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::Type => Self::Age,
            Self::Age => Self::Depth,
            Self::Depth => Self::Type,
        }
    }

    pub fn color(self, traits: Option<Traits>, depth: usize, now: i64) -> Hsla {
        match (self, traits) {
            (Self::Depth, _) => rgb(DEPTHS[depth.min(DEPTHS.len() - 1)].0).into(),
            // Not known yet, for a moment after a scan.
            (_, None) => type_color(FileType::Other),
            (Self::Type, Some(traits)) => type_color(traits.file_type),
            (Self::Age, Some(traits)) => age_color(date::days_between(traits.modified, now)),
        }
    }

    /// The explanation. Types are explained by the list of types, which can also filter.
    pub fn legend(self) -> Vec<LegendEntry> {
        match self {
            Self::Type => FileType::ALL.map(|kind| entry(type_color(kind), kind.label())).to_vec(),
            Self::Age => AGES.map(|(_, color, label)| entry(rgb(color).into(), label)).to_vec(),
            Self::Depth => DEPTHS.map(|(color, label)| entry(rgb(color).into(), label)).to_vec(),
        }
    }
}

fn entry(color: Hsla, label: &'static str) -> LegendEntry {
    LegendEntry { color, label }
}

pub fn type_color(file_type: FileType) -> Hsla {
    rgb(match file_type {
        FileType::Video => 0x5788c7,
        FileType::Image => 0xd9b06b,
        FileType::Audio => 0xb496d0,
        FileType::Document => 0x7abec6,
        FileType::Archive => 0xd17468,
        FileType::Code => 0x4f5e9c,
        FileType::Program => 0x955e78,
        FileType::Other => 0x9e9e9e,
    })
    .into()
}

fn age_color(days: u32) -> Hsla {
    let (_, color, _) = AGES.into_iter().find(|(limit, ..)| days < *limit).unwrap_or(AGES[AGES.len() - 1]);
    rgb(color).into()
}

/// The colour for text on a coloured area: the one that is easier to read.
pub fn text_on(color: Hsla) -> Hsla {
    // Pure black and white, because nothing else is readable on every medium colour.
    let (dark, light) = (gpui::black(), gpui::white());
    if contrast(dark, color) >= contrast(light, color) { dark } else { light }
}

/// How strong an entry stands out from the panel behind the chart.
pub fn on_panel(color: Hsla, strength: f32, theme: &Theme) -> Hsla {
    theme.panel.blend(color.opacity(strength))
}

/// Contrast ratio as defined by WCAG, from 1 to 21.
pub fn contrast(first: Hsla, second: Hsla) -> f32 {
    let (first, second) = (luminance(first), luminance(second));
    (first.max(second) + 0.05) / (first.min(second) + 0.05)
}

fn luminance(color: Hsla) -> f32 {
    let gpui::Rgba { r, g, b, .. } = color.into();
    let linear = |c: f32| if c <= 0.040_45 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) };
    0.2126 * linear(r) + 0.7152 * linear(g) + 0.0722 * linear(b)
}

#[cfg(test)]
mod tests;
