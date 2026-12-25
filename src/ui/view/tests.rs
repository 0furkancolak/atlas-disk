use std::io;
use std::path::PathBuf;

use ratatui::Terminal;
use ratatui::backend::TestBackend;

use super::map::cell_layout;
use super::*;
use crate::browser::Movement;
use crate::scan::UnreadableFolder;
use crate::tree::{NodeKind, ROOT, Tree};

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
    let screen = rendered(100, 20, |frame| draw_browser(frame, &browser, None));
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
    assert_eq!(screen.matches("videos/").count(), 3, "in the map, in the list and as the selection");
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
            drawn(width, height, |frame| draw_browser(frame, &browser, None));
            drawn(width, height, |frame| draw_progress(frame, &Progress::default(), Duration::ZERO));
        }
    }
}

#[test]
fn an_empty_folder_says_so() {
    let browser = Browser::new(ScanReport { tree: Tree::new("/".into(), 0), ..ScanReport::default() });
    assert!(rendered(80, 10, |frame| draw_browser(frame, &browser, None)).contains("(empty folder)"));
}

#[test]
fn a_long_path_keeps_its_end() {
    let name = format!("/{}/the-end", "x".repeat(100));
    let browser = Browser::new(ScanReport { tree: Tree::new(name.into(), 0), ..ScanReport::default() });
    assert!(rendered(40, 5, |frame| draw_browser(frame, &browser, None)).contains("xx/the-end"));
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

/// One folder that holds a single file.
fn browser_with_file(name: &str, size: u64) -> Browser {
    let mut tree = Tree::new("/data".into(), 0);
    tree.add(ROOT, name.into(), NodeKind::File, size);
    tree.add_up_sizes();
    Browser::new(ScanReport { tree, ..ScanReport::default() })
}

#[test]
fn an_unreadable_folder_is_not_called_empty() {
    let mut tree = Tree::new("/data".into(), 0);
    tree.add(ROOT, "locked".into(), NodeKind::Folder, 0);
    let error = io::ErrorKind::PermissionDenied.into();
    let unreadable = vec![UnreadableFolder { path: PathBuf::from("/data/locked"), error }];
    let mut browser = Browser::new(ScanReport { tree, unreadable, ..ScanReport::default() });
    browser.open_selected();

    // Wide enough to keep the message on one line.
    let screen = rendered(140, 24, |frame| draw_browser(frame, &browser, None));
    assert!(!screen.contains("empty folder"), "{screen}");
    assert!(screen.contains("could not be read"), "{screen}");
    assert!(screen.contains("permission denied"), "{screen}");
}

#[test]
fn small_tiles_never_show_a_part_of_a_size() {
    let browser = browser_with_file("holiday.mov", 17 * MIB + 700 * 1024);
    for width in 1..=12 {
        let screen = rendered(width, 4, |frame| map::draw(frame, frame.area(), &browser));
        let shows_digits = screen.contains(|c: char| c.is_ascii_digit());
        assert_eq!(shows_digits, screen.contains("17.7 MiB"), "width {width}:\n{screen}");
        assert_eq!(screen.contains("holiday.mov"), !screen.contains('…'), "width {width}:\n{screen}");
    }
}

#[test]
fn narrow_lists_never_show_a_part_of_a_number() {
    let browser = browser_with_file("holiday.mov", 17 * MIB + 700 * 1024);
    for width in 1..=40 {
        let screen = rendered(width, 1, |frame| draw_list(frame, frame.area(), &browser));
        let shows_digits = screen.contains(|c: char| c.is_ascii_digit());
        assert_eq!(shows_digits, screen.contains("17.7 MiB 100.0% "), "width {width}:\n{screen}");
    }
}

#[test]
fn long_names_are_marked_in_the_list_and_shown_in_full_when_selected() {
    for length in [40, 78, 90, 250] {
        let name: String = ('a'..='z').cycle().take(length).collect();
        let browser = browser_with_file(&name, MIB);
        let screen = rendered(80, 24, |frame| draw_browser(frame, &browser, None));
        let row = screen.lines().find(|line| line.contains("100.0%")).unwrap();
        assert!(row.contains('…'), "{row}");
        let text: String = screen.lines().map(|line| line.trim_matches(['"', ' '])).collect();
        assert!(text.contains(&name), "{name} is missing in\n{screen}");
    }
}

#[test]
fn the_quit_key_stays_visible_beside_warnings() {
    let browser = sample_browser();
    let screen = rendered(60, 20, |frame| draw_browser(frame, &browser, None));
    for text in ["q quit", "1 folder unreadable", "2 mount points skipped"] {
        assert!(screen.contains(text), "missing {text:?} in\n{screen}");
    }
}

#[test]
fn a_notice_replaces_the_warnings_but_not_the_quit_key() {
    let browser = sample_browser();
    let screen = rendered(60, 20, |frame| draw_browser(frame, &browser, Some("Could not scan again")));
    assert!(screen.contains("q quit  Could not scan again"), "{screen}");
    assert!(!screen.contains("unreadable"), "{screen}");
}
