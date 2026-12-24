//! The card with the treemap, or with the reason why there is none.

use gpui::{AnyElement, Context, Div, MouseButton, div, prelude::*, px};

use super::{AtlasView, on_click};
use crate::browser::Browser;
use crate::format;
use crate::gui::icons::{Icon, spinner};
use crate::gui::keys::{Command, shortcut_label};
use crate::gui::map::Highlights;
use crate::gui::theme::Theme;
use crate::gui::widgets::{Availability, Button, ButtonKind, Tip, card, empty_state};

const STATE_ICON_SIZE: gpui::Pixels = px(24.);

impl AtlasView {
    pub(super) fn map_card(&self, theme: &Theme, cx: &Context<Self>) -> Div {
        let content = match self.model.browser() {
            None => self.waiting(theme, cx).into_any_element(),
            Some(browser) if browser.entries().is_empty() => {
                empty_folder(browser, theme, cx).into_any_element()
            }
            Some(browser) => self.treemap(browser, theme, cx),
        };
        card(theme).flex_1().min_w_0().min_h_0().p(px(8.)).child(content)
    }

    fn treemap(&self, browser: &Browser, theme: &Theme, cx: &Context<Self>) -> AnyElement {
        let highlights = Highlights { selected: self.model.selected_node(), hovered: self.model.hovered };
        div()
            .id("map")
            .size_full()
            .on_mouse_move(cx.listener(Self::on_map_move))
            .on_mouse_exit(cx.listener(Self::on_map_exit))
            .on_hover(cx.listener(|view, is_inside: &bool, _, cx| {
                if !is_inside {
                    view.set_hovered(None, cx);
                }
            }))
            .on_mouse_down(MouseButton::Left, cx.listener(Self::on_map_click))
            .child(self.map.element(browser, highlights, *theme))
            .into_any_element()
    }

    /// Before the first result.
    fn waiting(&self, theme: &Theme, cx: &Context<Self>) -> Div {
        if let Some(progress) = self.progress_text() {
            let folder = format::clean_name(self.model.root().as_os_str());
            let icon = spinner(STATE_ICON_SIZE, theme.accent);
            return empty_state(icon, format!("Scanning {folder}"), progress, Vec::new(), theme);
        }
        let choose = Button {
            id: "choose-first",
            kind: ButtonKind::Secondary,
            icon: Icon::FolderOpen,
            label: Some("Choose folder"),
            tip: Tip::new("Choose a folder to scan").with_shortcut(shortcut_label("O")),
            availability: Availability::Enabled,
        };
        let text = self.model.notice.clone().unwrap_or_default();
        let icon = Icon::Cancelled.draw(STATE_ICON_SIZE, theme.muted);
        let actions = vec![choose.draw(theme, on_click(Command::ChooseFolder, cx)).into_any_element()];
        empty_state(icon, "Nothing to show yet", text, actions, theme)
    }

    /// Nothing while no scan is running.
    pub(super) fn progress_text(&self) -> Option<String> {
        let (progress, elapsed) = self.model.progress()?;
        let files = format::count(progress.files, "file");
        Some(format!("{files}, {}, {} s", format::size(progress.bytes), elapsed.as_secs()))
    }
}

fn empty_folder(browser: &Browser, theme: &Theme, cx: &Context<AtlasView>) -> Div {
    let back = Button {
        id: "back",
        kind: ButtonKind::Secondary,
        icon: Icon::Up,
        label: Some("Go back"),
        tip: Tip::new("Go to the parent folder").with_shortcut(shortcut_label("↑")),
        availability: Availability::Enabled,
    };
    let has_parent = browser.node(browser.folder()).parent.is_some();
    let actions = has_parent
        .then(|| back.draw(theme, on_click(Command::Leave, cx)).into_any_element())
        .into_iter()
        .collect();
    match browser.read_error() {
        Some(error) => {
            let icon = Icon::Alert.draw(STATE_ICON_SIZE, theme.warning);
            empty_state(icon, "This folder could not be read", error.to_string(), actions, theme)
        }
        None => {
            let icon = Icon::FolderOpen.draw(STATE_ICON_SIZE, theme.muted);
            empty_state(icon, "This folder is empty", "It takes up almost no space.", actions, theme)
        }
    }
}
