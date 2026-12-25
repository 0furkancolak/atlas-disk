use gpui::size;

use super::*;

#[test]
fn the_chart_always_has_room_between_the_panels() {
    for (width, height) in [(400., 320.), (700., 500.), (760., 480.), (1160., 700.), (2560., 1400.)] {
        for shows_panel in [false, true] {
            let space = Space::new(size(px(width), px(height)), shows_panel);
            let chart = chart_width(px(width), space.is_narrow, shows_panel);
            assert!(chart >= px(300.), "{width}x{height} {shows_panel}: {chart:?}");
            assert!(space.chart_height(px(height)) >= px(120.), "{width}x{height}");
        }
    }
}

#[test]
fn the_panel_takes_the_place_of_the_chart_only_in_narrow_windows() {
    let is_narrow = |width| Space::new(size(px(width), px(700.)), true).is_narrow;
    assert!(is_narrow(700.));
    assert!(!is_narrow(1200.));
}
