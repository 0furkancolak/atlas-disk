//! Looks for a new version and leads through its installation. Nothing is downloaded or installed
//! before the user clicked.

use std::path::PathBuf;
use std::time::Duration;

use gpui::{Context, Div, div, prelude::*, px};

use super::{AtlasView, on_click};
use crate::gui::icons::{Icon, spinner};
use crate::gui::keys::Command;
use crate::gui::theme::Theme;
use crate::gui::widgets::{Availability, BAR_HEIGHT, Button, ButtonKind, ICON_SIZE, Tip};
use crate::update::choice::{self, Checks};
use crate::update::{self, Version, Way};

const DAY: Duration = Duration::from_secs(24 * 60 * 60);

pub struct Updates {
    step: Step,
    pub checks: Checks,
}

enum Step {
    Nothing,
    Looking,
    Found(Version),
    Downloading(Version),
    Downloaded(Version, PathBuf),
    Installing(Version),
    /// The result of a search or the reason of a failure.
    Message(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Asked {
    ByUser,
    /// Only a new version is worth a message.
    Automatically,
}

impl Updates {
    pub fn new() -> Self {
        Self { step: Step::Nothing, checks: choice::read() }
    }
}

impl AtlasView {
    /// Looks once after the start and then every day.
    pub(super) fn watch_updates(&self, cx: &Context<Self>) {
        // Builds of developers are never the released version.
        if cfg!(debug_assertions) {
            return;
        }
        cx.spawn(async move |view, cx| {
            let look = |view: &mut Self, cx: &mut Context<Self>| {
                if view.updates.checks == Checks::On {
                    view.look_for_update(Asked::Automatically, cx);
                }
            };
            while view.update(cx, look).is_ok() {
                cx.background_executor().timer(DAY).await;
            }
        })
        .detach();
    }

    pub(super) fn look_for_update(&mut self, asked: Asked, cx: &mut Context<Self>) {
        // A running or finished download must not get lost.
        if !matches!(self.updates.step, Step::Nothing | Step::Found(_) | Step::Message(_)) {
            return;
        }
        if asked == Asked::ByUser {
            self.updates.step = Step::Looking;
        }
        let found = cx.background_executor().spawn(async { update::find_newer() });
        cx.spawn(async move |view, cx| {
            let found = found.await;
            let _ = view.update(cx, |view, cx| {
                match (found, asked) {
                    (Ok(Some(version)), _) => view.updates.step = Step::Found(version),
                    (Ok(None), Asked::ByUser) => {
                        let text = concat!("You have the newest version, ", env!("CARGO_PKG_VERSION"));
                        view.updates.step = Step::Message(text.to_string());
                    }
                    (Err(error), Asked::ByUser) => {
                        view.updates.step = Step::Message(format!("Could not look for updates: {error}"));
                    }
                    (_, Asked::Automatically) => {}
                }
                cx.notify();
            });
        })
        .detach();
    }

    /// The button of the bar: opens the page or downloads, and then installs.
    pub(super) fn continue_update(&mut self, cx: &mut Context<Self>) {
        match std::mem::replace(&mut self.updates.step, Step::Nothing) {
            Step::Found(version) if update::way() == Way::Page => cx.open_url(&version.page()),
            Step::Found(version) => self.download_update(version, cx),
            Step::Downloaded(version, installer) => self.install_update(version, installer, cx),
            step => self.updates.step = step,
        }
    }

    fn download_update(&mut self, version: Version, cx: &mut Context<Self>) {
        self.updates.step = Step::Downloading(version);
        let downloaded = cx.background_executor().spawn(async move { update::download(version) });
        cx.spawn(async move |view, cx| {
            let downloaded = downloaded.await;
            let _ = view.update(cx, |view, cx| {
                view.updates.step = match downloaded {
                    Ok(installer) => Step::Downloaded(version, installer),
                    Err(error) => Step::Message(format!("Could not download {version}: {error}")),
                };
                cx.notify();
            });
        })
        .detach();
    }

    fn install_update(&mut self, version: Version, installer: PathBuf, cx: &mut Context<Self>) {
        self.updates.step = Step::Installing(version);
        let installed = cx.background_executor().spawn(async move { update::install(&installer, version) });
        cx.spawn(async move |view, cx| {
            let installed = installed.await;
            let _ = view.update(cx, |view, cx| match installed {
                Ok(()) => cx.quit(),
                Err(error) => {
                    view.updates.step = Step::Message(format!("Could not install {version}: {error}"));
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub(super) fn dismiss_update(&mut self) {
        self.updates.step = Step::Nothing;
    }

    pub(super) fn change_update_checks(&mut self) {
        let checks = self.updates.checks.other();
        match choice::write(checks) {
            Ok(()) => self.updates.checks = checks,
            Err(error) => self.updates.step = Step::Message(format!("Could not save this choice: {error}")),
        }
    }

    pub(super) fn update_bar(&self, theme: &Theme, cx: &Context<Self>) -> Option<Div> {
        let busy = || spinner(ICON_SIZE, theme.accent);
        let new = || Icon::Up.draw(ICON_SIZE, theme.accent);
        let (icon, text, action) = match &self.updates.step {
            Step::Nothing => return None,
            Step::Looking => (busy(), "Looking for a new version".to_string(), None),
            Step::Found(version) => {
                let label = match update::way() {
                    Way::Install => "Download",
                    Way::Page => "Open the download page",
                };
                (new(), format!("Version {version} is available"), Some(label))
            }
            Step::Downloading(version) => (busy(), format!("Downloading version {version}"), None),
            Step::Downloaded(version, _) => {
                (new(), format!("Version {version} is ready"), Some("Install and restart"))
            }
            Step::Installing(version) => (busy(), format!("Installing version {version}"), None),
            Step::Message(text) => (Icon::Refresh.draw(ICON_SIZE, theme.muted), text.clone(), None),
        };
        let is_busy = matches!(self.updates.step, Step::Looking | Step::Downloading(_) | Step::Installing(_));
        let close_label = if action.is_some() { "Later" } else { "Close" };
        let action = action.map(|label| {
            let command = Command::ContinueUpdate;
            bar_button("update", ButtonKind::Primary, Icon::Up, label).draw(theme, on_click(command, cx))
        });
        let close = (!is_busy).then(|| {
            let command = Command::DismissUpdate;
            bar_button("dismiss-update", ButtonKind::Quiet, Icon::Close, close_label)
                .draw(theme, on_click(command, cx))
        });
        let bar = div()
            .flex_none()
            .h(BAR_HEIGHT)
            .px(px(12.))
            .flex()
            .items_center()
            .gap(px(8.))
            .border_t_1()
            .border_color(theme.border)
            .bg(theme.window)
            .child(icon)
            .child(div().flex_1().min_w_0().truncate().child(text))
            .children(action)
            .children(close);
        Some(bar)
    }
}

fn bar_button(id: &'static str, kind: ButtonKind, icon: Icon, label: &'static str) -> Button {
    let availability = Availability::Enabled;
    Button { id, kind, icon, label: Some(label), tip: Tip::new(label), availability }
}
