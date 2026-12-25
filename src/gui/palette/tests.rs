use super::*;
use crate::date::SECONDS_PER_DAY;

const NOW: i64 = 10_000 * SECONDS_PER_DAY;

fn traits(days_old: i64) -> Option<Traits> {
    Some(Traits { file_type: FileType::Video, modified: NOW - days_old * SECONDS_PER_DAY })
}

#[test]
fn every_mode_uses_the_colours_of_its_legend() {
    for mode in ColorMode::ALL {
        let legend = mode.legend();
        for (days, depth) in [(0, 0), (29, 1), (30, 2), (400, 3), (5000, 99)] {
            let color = mode.color(traits(days), depth, NOW);
            assert!(legend.iter().any(|entry| entry.color == color), "{mode:?} {days} {depth}");
        }
    }
}

#[test]
fn files_change_their_colour_with_age() {
    let color = |days| ColorMode::Age.color(traits(days), 0, NOW);
    assert_eq!(color(0), color(29));
    assert_ne!(color(29), color(30));
    assert_eq!(color(1095), color(9000));
    assert_eq!(color(-5), color(0), "a time in the future");
}

#[test]
fn text_is_readable_on_every_colour() {
    let all = ColorMode::ALL.into_iter().flat_map(ColorMode::legend);
    for entry in all {
        for theme in Theme::both() {
            for strength in [0.18, 0.3, 0.7, 0.85, 1.0] {
                let color = on_panel(entry.color, strength, &theme);
                let contrast = contrast(text_on(color), color);
                assert!(contrast >= 4.5, "{} at {strength}: {contrast}", entry.label);
            }
        }
    }
}

#[test]
fn the_modes_repeat() {
    let mode = ColorMode::default();
    assert_eq!(mode.next().next().next(), mode);
}
