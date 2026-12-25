use super::*;
use crate::tree::ROOT;

const FOCUS: Arc = Arc { node: ROOT, start: 0.25, end: 0.75, depth: 1 };

fn is_near(first: (f64, f64), second: (f64, f64)) -> bool {
    (first.0 - second.0).abs() < 1e-9 && (first.1 - second.1).abs() < 1e-9
}

#[test]
fn rings_end_with_the_focus_as_a_full_turn() {
    let start = RingCamera::towards(&FOCUS, 0.0);
    assert!(is_near(start.angles(0.25, 0.75).unwrap(), (0.25, 0.75)));
    let end = RingCamera::towards(&FOCUS, 1.0);
    assert!(is_near(end.angles(0.25, 0.75).unwrap(), (0.0, 1.0)));
    assert_eq!(end.angles(0.0, 0.2), None);
    assert_eq!(end.depth(2.0), 0.0, "the contents of the focus become the first ring");
}

#[test]
fn tiles_end_with_the_focus_as_the_whole_area() {
    let whole = Tile::new(100.0, 50.0);
    let focus = Tile { left: 20.0, top: 10.0, right: 40.0, bottom: 30.0 };
    assert_eq!(TileCamera::towards(whole, &focus, 0.0).project(&focus), focus);
    assert_eq!(TileCamera::towards(whole, &focus, 1.0).project(&focus), whole);
}

#[test]
fn the_movement_is_smooth_and_complete() {
    assert_eq!((eased(0.0), eased(0.5), eased(1.0)), (0.0, 0.5, 1.0));
    let steps: Vec<f64> = (0..=100).map(|step| eased(f64::from(step) / 100.0)).collect();
    assert!(steps.is_sorted());
}
