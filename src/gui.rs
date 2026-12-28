//! The window. It shares the scan, the browser and the treemap layout with the terminal.

mod chart;
#[cfg(windows)]
mod console;
mod display;
mod duplicate_search;
mod fonts;
mod icons;
mod insights;
mod keys;
mod model;
mod palette;
mod panel;
mod prepare;
mod reveal;
mod theme;
mod update_bar;
mod view;
mod widgets;

use std::fmt::Display;
use std::io::{self, Write};

use gpui::{
    App, Bounds, KeyBinding, Menu, MenuItem, TitlebarOptions, Window, WindowBounds, WindowOptions, actions,
    point, prelude::*, px, size,
};

use crate::filter::Filter;
use crate::snapshot::Snapshot;
use crate::source::Session;
use keys::{MenuEntry, QUIT_KEYS, Run};
use view::AtlasView;

const APP_NAME: &str = "atlas-disk";

actions!(atlas_disk, [Quit]);

/// What the window starts with.
pub enum Content {
    Scan(Session),
    /// The user chooses in the window what to scan with this filter.
    NotChosen(Filter),
}

/// Opens the window and compares with an earlier scan if there is one.
/// Returns when the window is closed.
pub fn run(content: Content, earlier: Option<Snapshot>) -> io::Result<()> {
    if !display::is_available() {
        let problem = "there is no display to open a window on (DISPLAY and WAYLAND_DISPLAY are not set)";
        return Err(io::Error::other(problem));
    }
    #[cfg(windows)]
    console::close_if_unshared();
    display::application().run(move |cx: &mut App| {
        quit_with_the_window(cx);
        bind_shortcuts(cx);
        set_menus(cx);
        open_window(content, earlier, cx);
    });
    Ok(())
}

fn quit_with_the_window(cx: &mut App) {
    cx.on_action(|_: &Quit, cx| cx.quit());
    cx.on_window_closed(|cx, _| {
        if cx.windows().is_empty() {
            cx.quit();
        }
    })
    .detach();
}

fn bind_shortcuts(cx: &mut App) {
    cx.bind_keys(QUIT_KEYS.map(|keys| KeyBinding::new(keys, Quit, None)));
    let shortcuts = keys::shortcuts().into_iter();
    cx.bind_keys(shortcuts.map(|(keys, command)| KeyBinding::new(keys, Run(command), None)));
}

/// The menu bar of macOS. The window has the same commands in its own menu.
fn set_menus(cx: &mut App) {
    let item = |entry: MenuEntry| MenuItem::action(entry.label, Run(entry.command));
    cx.set_menus([
        Menu::new(APP_NAME).items(
            keys::update_menu().into_iter().map(item).chain([MenuItem::action("Quit atlas-disk", Quit)]),
        ),
        Menu::new("File").items(keys::file_menu().into_iter().map(item)),
        Menu::new("View").items(keys::view_menu().into_iter().map(item)),
    ]);
}

fn open_window(content: Content, earlier: Option<Snapshot>, cx: &App) {
    let connected = display::connect(cx);
    cx.spawn(async move |cx| {
        if let Err(error) = connected.await {
            fail(&error);
        }
        let options = cx.update(|cx| window_options(cx));
        let window = cx.open_window(options, move |window, cx| build_view(content, earlier, window, cx));
        if let Err(error) = window.await {
            fail(&error);
        }
        cx.update(|cx| cx.activate(true));
    })
    .detach();
}

/// Ends the program at once, because on macOS quitting the application would report success.
fn fail(error: &impl Display) -> ! {
    let _ = writeln!(io::stderr(), "atlas-disk: could not open the window: {error:#}");
    std::process::exit(1)
}

fn window_options(cx: &App) -> WindowOptions {
    let bounds = Bounds::centered(None, size(px(1200.), px(760.)), cx);
    WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        window_min_size: Some(size(px(400.), px(320.))),
        // On macOS the toolbar takes the place of the title bar.
        titlebar: Some(TitlebarOptions {
            title: Some(APP_NAME.into()),
            appears_transparent: cfg!(target_os = "macos"),
            traffic_light_position: Some(point(px(13.), px(13.))),
        }),
        app_id: Some(APP_NAME.to_string()),
        ..Default::default()
    }
}

fn build_view(
    content: Content,
    earlier: Option<Snapshot>,
    window: &mut Window,
    cx: &mut App,
) -> gpui::Entity<AtlasView> {
    cx.new(|cx| AtlasView::new(content, earlier, window, cx))
}
