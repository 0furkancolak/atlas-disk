use gpui::Rgba;

use super::*;

const FONTS: Fonts = Fonts { text: "Text", monospace: "Mono" };

fn background(choice: ThemeChoice, system: WindowAppearance) -> Hsla {
    Theme::new(choice, system, FONTS).background
}

/// Relative luminance as defined by WCAG.
fn luminance(color: Hsla) -> f32 {
    let Rgba { r, g, b, .. } = color.into();
    let linear = |c: f32| if c <= 0.040_45 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) };
    0.2126 * linear(r) + 0.7152 * linear(g) + 0.0722 * linear(b)
}

fn contrast(first: Hsla, second: Hsla) -> f32 {
    let (first, second) = (luminance(first), luminance(second));
    (first.max(second) + 0.05) / (first.min(second) + 0.05)
}

#[test]
fn the_system_decides_until_the_user_does() {
    let (light, dark) = (Theme::light(FONTS).background, Theme::dark(FONTS).background);
    assert_eq!(background(ThemeChoice::System, WindowAppearance::Light), light);
    assert_eq!(background(ThemeChoice::System, WindowAppearance::VibrantDark), dark);
    assert_eq!(background(ThemeChoice::Dark, WindowAppearance::Light), dark);
    assert_eq!(background(ThemeChoice::Light, WindowAppearance::Dark), light);
}

#[test]
fn the_choices_repeat() {
    let system = ThemeChoice::default();
    assert_ne!(system.next(), system.next().next());
    assert_eq!(system.next().next().next(), system);
}

#[test]
fn labels_are_readable_on_every_tile() {
    for theme in [Theme::light(FONTS), Theme::dark(FONTS)] {
        for branch in 0..BRANCH_COLORS.len() {
            for kind in [TileKind::File, TileKind::Folder { depth: 0 }, TileKind::Folder { depth: 9 }] {
                let contrast = contrast(theme.text, theme.tile(branch, kind));
                assert!(contrast >= 4.5, "{:?} {branch} {kind:?}: {contrast}", theme.brightness);
            }
        }
    }
}
