use super::*;
use crate::gui::palette::contrast;

const FONTS: Fonts = Fonts { text: "Text", monospace: "Mono" };

fn window_color(choice: ThemeChoice, system: WindowAppearance) -> Hsla {
    Theme::new(choice, system, FONTS).window
}

#[test]
fn the_system_decides_until_the_user_does() {
    let (light, dark) = (Theme::light(FONTS).window, Theme::dark(FONTS).window);
    assert_eq!(window_color(ThemeChoice::System, WindowAppearance::Light), light);
    assert_eq!(window_color(ThemeChoice::System, WindowAppearance::VibrantDark), dark);
    assert_eq!(window_color(ThemeChoice::Dark, WindowAppearance::Light), dark);
    assert_eq!(window_color(ThemeChoice::Light, WindowAppearance::Dark), light);
}

#[test]
fn the_choices_repeat() {
    let system = ThemeChoice::default();
    assert_ne!(system.next(), system.next().next());
    assert_eq!(system.next().next().next(), system);
}

#[test]
fn text_is_readable_on_every_surface() {
    for theme in Theme::both() {
        for behind in [theme.window, theme.panel, theme.hover] {
            for text in [theme.text, theme.muted, theme.accent, theme.error, theme.warning] {
                let contrast = contrast(text, behind);
                assert!(contrast >= 4.5, "{text:?} on {behind:?}: {contrast}");
            }
        }
        assert!(contrast(theme.accent_text, theme.accent) >= 4.5);
    }
}
