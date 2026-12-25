use gpui::size;

use super::*;

#[test]
fn the_chart_always_has_room_between_the_panels() {
    for (width, height) in [(400., 320.), (700., 500.), (860., 480.), (1160., 700.), (2560., 1400.)] {
        for shape in [Shape::Rings, Shape::Tiles] {
            for shows_panel in [false, true] {
                let space = Space::new(size(px(width), px(height)), shape, shows_panel, false);
                let chart = space.chart();
                assert!(chart.size.width >= px(300.), "{width}x{height} {shape:?} {shows_panel}: {chart:?}");
                assert!(chart.size.height >= px(120.), "{width}x{height}: {chart:?}");
            }
        }
    }
}

#[test]
fn a_panel_covers_the_chart_only_in_narrow_windows() {
    let left = |width, shows_panel| {
        Space::new(size(px(width), px(700.)), Shape::Rings, shows_panel, false).chart().origin.x
    };
    assert_eq!(left(700., true), left(700., false));
    assert!(left(1200., true) >= left(1200., false) + PANEL_WIDTH);
}
