use super::*;
use crate::gui::palette::contrast;

const FONTS: Fonts = Fonts { text: "Text", monospace: "Mono" };

fn background(choice: ThemeChoice, system: WindowAppearance) -> Hsla {
    Theme::new(choice, system, FONTS).background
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
fn text_is_readable_on_the_water_and_on_panels() {
    for theme in Theme::both() {
        for water in [theme.water, theme.deep] {
            let panel = water.blend(theme.panel);
            for behind in [water, panel, panel.blend(theme.background), theme.surface] {
                for text in [theme.text, theme.muted] {
                    let contrast = contrast(text, behind);
                    assert!(contrast >= 4.5, "{text:?} on {behind:?}: {contrast}");
                }
            }
        }
        assert!(contrast(theme.accent_text, theme.accent) >= 4.5);
    }
}
