//! The window. It shares the scan, the browser and the treemap layout with the terminal.

mod chart;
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
mod view;
mod widgets;

use std::io;
use std::sync::{Arc, Mutex, PoisonError};

use gpui::{
    App, Bounds, KeyBinding, Menu, MenuItem, TitlebarOptions, Window, WindowBounds, WindowOptions, actions,
    prelude::*, px, size,
};

use crate::filter::Filter;
use crate::snapshot::Snapshot;
use crate::source::Session;
use view::AtlasView;

const APP_NAME: &str = "atlas-disk";

#[cfg(target_os = "macos")]
const QUIT_KEYS: [&str; 2] = ["cmd-q", "cmd-w"];
#[cfg(not(target_os = "macos"))]
const QUIT_KEYS: [&str; 2] = ["ctrl-q", "ctrl-w"];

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
    check_display()?;
    let failure = Arc::new(Mutex::new(None));
    let reported = Arc::clone(&failure);

    gpui_platform::application().run(move |cx: &mut App| {
        quit_with_the_window(cx);
        let options = window_options(cx);
        let window = cx.open_window(options, move |window, cx| build_view(content, earlier, window, cx));
        cx.spawn(async move |cx| {
            if let Err(error) = window.await {
                *reported.lock().unwrap_or_else(PoisonError::into_inner) = Some(error.to_string());
                cx.update(|cx| cx.quit());
            }
        })
        .detach();
        cx.activate(true);
    });

    let failure = failure.lock().unwrap_or_else(PoisonError::into_inner).take();
    failure.map_or(Ok(()), |error| Err(io::Error::other(format!("could not open the window: {error}"))))
}

/// Without this, the library would run without any window on Linux.
fn check_display() -> io::Result<()> {
    let has_display = ["WAYLAND_DISPLAY", "DISPLAY"].iter().any(|name| std::env::var_os(name).is_some());
    if cfg!(target_os = "linux") && !has_display {
        return Err(io::Error::other("there is no display to open a window on"));
    }
    Ok(())
}

fn quit_with_the_window(cx: &mut App) {
    cx.on_action(|_: &Quit, cx| cx.quit());
    cx.bind_keys(QUIT_KEYS.map(|keys| KeyBinding::new(keys, Quit, None)));
    cx.set_menus([Menu::new(APP_NAME).items([MenuItem::action("Quit atlas-disk", Quit)])]);
    cx.on_window_closed(|cx, _| {
        if cx.windows().is_empty() {
            cx.quit();
        }
    })
    .detach();
}

fn window_options(cx: &App) -> WindowOptions {
    let bounds = Bounds::centered(None, size(px(1200.), px(760.)), cx);
    WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        window_min_size: Some(size(px(400.), px(320.))),
        titlebar: Some(TitlebarOptions { title: Some(APP_NAME.into()), ..Default::default() }),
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
