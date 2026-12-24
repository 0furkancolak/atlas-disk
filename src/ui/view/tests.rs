use std::io;
use std::path::PathBuf;

use ratatui::Terminal;
use ratatui::backend::TestBackend;

use super::map::cell_layout;
use super::*;
use crate::scan::UnreadableFolder;
use crate::tree::{ROOT, Tree};
use crate::ui::keys::Movement;

const MIB: u64 = 1024 * 1024;

fn sample_browser() -> Browser {
    let mut tree = Tree::new("/data".into(), 0);
    let videos = tree.add(ROOT, "videos".into(), NodeKind::Folder, 0);
    tree.add(videos, "clip.mp4".into(), NodeKind::File, 6 * MIB);
    tree.add(ROOT, "backup.zip".into(), NodeKind::File, 3 * MIB);
    tree.add(ROOT, "müzik 🎵\n".into(), NodeKind::File, MIB);
    tree.add(ROOT, "copy".into(), NodeKind::ExtraHardLink, 0);
    tree.add_up_sizes();
    let denied =
        UnreadableFolder { path: PathBuf::from("/x"), error: io::ErrorKind::PermissionDenied.into() };
    Browser::new(ScanReport { tree, unreadable: vec![denied], skipped_mounts: 2, ..ScanReport::default() })
}

fn drawn(width: u16, height: u16, draw: impl FnOnce(&mut Frame)) -> TestBackend {
    let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
    terminal.draw(draw).unwrap();
    terminal.backend().clone()
}

/// The screen as text. The test backend cannot turn a screen without columns into text.
fn rendered(width: u16, height: u16, draw: impl FnOnce(&mut Frame)) -> String {
    drawn(width, height, draw).to_string()
}

#[test]
fn shows_treemap_list_and_omissions() {
    let browser = sample_browser();
    let screen = rendered(100, 20, |frame| draw_browser(frame, &browser));
    let expected = [
        "/data",
        "10.0 MiB in 4 entries",
        "6.0 MiB  60.0% videos/",
        "3.0 MiB  30.0% backup.zip",
        "0 B   0.0% copy (hard link)",
        "1 folder unreadable",
        "2 mount points skipped",
    ];
    for text in expected {
        assert!(screen.contains(text), "missing {text:?} in\n{screen}");
    }
    assert_eq!(screen.matches("videos/").count(), 2, "once in the map and once in the list");
}

#[test]
fn shows_scan_progress() {
    let progress = Progress { files: 12, folders: 1, bytes: 5 * MIB, unreadable: 3 };
    let screen = rendered(40, 8, |frame| draw_progress(frame, &progress, Duration::from_secs(7)));
    for text in ["Scanning... 7 s", "12 files", "1 folder", "5.0 MiB", "3 folders unreadable"] {
        assert!(screen.contains(text), "missing {text:?} in\n{screen}");
    }
}

#[test]
fn every_tiny_terminal_size_can_be_drawn() {
    let mut browser = sample_browser();
    browser.select(Movement::Last);
    for width in 0..=30 {
        for height in 0..=12 {
            drawn(width, height, |frame| draw_browser(frame, &browser));
            drawn(width, height, |frame| draw_progress(frame, &Progress::default(), Duration::ZERO));
        }
    }
}

#[test]
fn an_empty_folder_says_so() {
    let browser = Browser::new(ScanReport { tree: Tree::new("/".into(), 0), ..ScanReport::default() });
    assert!(rendered(80, 10, |frame| draw_browser(frame, &browser)).contains("(empty folder)"));
}

#[test]
fn a_long_path_keeps_its_end() {
    let name = format!("/{}/the-end", "x".repeat(100));
    let browser = Browser::new(ScanReport { tree: Tree::new(name.into(), 0), ..ScanReport::default() });
    assert!(rendered(40, 5, |frame| draw_browser(frame, &browser)).contains("xx/the-end"));
}

#[test]
fn the_selection_is_always_visible() {
    for height in 1..8 {
        for count in 1..20 {
            for selected in 0..count {
                let first = first_visible(selected, count, height);
                assert!((first..first + height).contains(&selected));
            }
        }
    }
}

#[test]
fn cells_cover_the_area_exactly_once() {
    let sizes: Vec<u64> = (1..=40).rev().map(|n| n * n).collect();
    for (width, height) in [(1, 1), (2, 1), (7, 3), (60, 20), (3, 50)] {
        let area = Rect::new(5, 2, width, height);
        let tiles = cell_layout(&sizes, area);
        for position in area.positions() {
            let covering = tiles.iter().filter(|tile| tile.contains(position)).count();
            assert_eq!(covering, 1, "{position:?} in {area:?}");
        }
        let cells: u32 = tiles.iter().map(|tile| tile.area()).sum();
        assert_eq!(cells, area.area());
    }
}

/// Rounding moves every edge by at most half a cell, which bounds the error of the area.
#[test]
fn cell_counts_are_proportional_within_rounding() {
    let sizes = [500, 300, 120, 50, 20, 10];
    let area = Rect::new(0, 0, 100, 40);
    let total: u64 = sizes.iter().sum();
    for (size, tile) in sizes.iter().zip(cell_layout(&sizes, area)) {
        let exact = *size as f64 / total as f64 * f64::from(area.area());
        let allowed = f64::from(tile.width) + f64::from(tile.height) + 1.0;
        assert!((f64::from(tile.area()) - exact).abs() <= allowed, "{size}: {tile:?}, exact {exact}");
    }
}
