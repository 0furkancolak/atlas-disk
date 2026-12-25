//! What stands in the middle of the chart: the size of the open folder, or why there is no chart.

use gpui::{AnyElement, Context, Div, FontWeight, div, prelude::*, px};

use super::plate::short_name;
use super::space::Space;
use super::{AtlasView, on_click};
use crate::browser::Browser;
use crate::format;
use crate::gui::chart::{self, Shape};
use crate::gui::icons::{Icon, spinner};
use crate::gui::keys::{Command, shortcut_label};
use crate::gui::theme::Theme;
use crate::gui::widgets::{
    Availability, Button, ButtonKind, DISPLAY_SIZE, SMALL_SIZE, TITLE_SIZE, Tip, empty_state,
};
use crate::tree::ROOT;

const STATE_ICON_SIZE: gpui::Pixels = px(24.);
/// No text fits into smaller holes.
const MIN_HOLE_WITH_TEXT: gpui::Pixels = px(32.);
/// Smaller holes have room for the size only.
const MIN_HOLE_WITH_NAME: gpui::Pixels = px(56.);
/// Lower windows would cut off the title of the first screen.
const MIN_HEIGHT_WITH_ALL_ACTIONS: gpui::Pixels = px(240.);
const MIN_HOLE_WITH_LARGE_TEXT: gpui::Pixels = px(88.);

impl AtlasView {
    pub(super) fn center(&self, space: &Space, theme: &Theme, cx: &Context<Self>) -> Option<Div> {
        let area = space.chart();
        let frame =
            div().absolute().left(area.origin.x).top(area.origin.y).w(area.size.width).h(area.size.height);
        match self.model.browser() {
            None => Some(frame.child(self.waiting(space, theme, cx))),
            Some(browser) if browser.entries().is_empty() => {
                Some(frame.child(self.empty_folder(browser, theme, cx)))
            }
            Some(browser) if self.shape == Shape::Rings => {
                let radius = chart::hole_radius(area);
                // The rings run through the middle while the chart zooms.
                if radius < MIN_HOLE_WITH_TEXT || self.chart.is_moving() {
                    return None;
                }
                let text = self.hole_text(browser, radius, theme);
                Some(frame.flex().items_center().justify_center().child(text))
            }
            Some(_) => None,
        }
    }

    /// The entry under the mouse, or else the open folder. Clicks go through to the chart.
    fn hole_text(&self, browser: &Browser, radius: gpui::Pixels, theme: &Theme) -> Div {
        let folder = browser.node(browser.folder());
        let (name, size, note) = match self.model.hovered {
            Some(hovered) => {
                let node = browser.node(hovered);
                let share = format::percent(node.size, folder.size);
                (format::clean_name(&node.name), node.size, share)
            }
            None if browser.folder() == ROOT => {
                (short_name(folder), folder.size, format::count(browser.report().files, "file"))
            }
            None => (short_name(folder), folder.size, "Click to go back".to_string()),
        };
        let size_text = match radius {
            _ if radius >= MIN_HOLE_WITH_LARGE_TEXT => DISPLAY_SIZE,
            _ if radius >= MIN_HOLE_WITH_NAME => TITLE_SIZE,
            _ => SMALL_SIZE,
        };
        let small = || div().max_w_full().truncate().text_size(SMALL_SIZE).text_color(theme.muted);
        let has_names = radius >= MIN_HOLE_WITH_NAME;
        div()
            .w(radius * 1.6)
            .flex()
            .flex_col()
            .items_center()
            .when(has_names, |text| text.child(small().child(name)))
            .child(
                div()
                    .text_size(size_text)
                    .line_height(size_text * 1.2)
                    .font_weight(FontWeight::SEMIBOLD)
                    .whitespace_nowrap()
                    .child(format::size(size)),
            )
            .when(has_names, |text| text.child(small().child(note)))
    }

    /// Before the first result.
    fn waiting(&self, space: &Space, theme: &Theme, cx: &Context<Self>) -> Div {
        if let Some(progress) = self.progress_text() {
            let folder = self.model.root().map(|root| format::clean_name(root.as_os_str()));
            let icon = spinner(STATE_ICON_SIZE, theme.accent);
            let cancel = Button {
                id: "cancel-first",
                kind: ButtonKind::Secondary,
                icon: Icon::Close,
                label: Some("Cancel"),
                tip: Tip::new("Cancel the scan").with_shortcut("Esc".to_string()),
                availability: Availability::Enabled,
            };
            let actions = vec![cancel.draw(theme, on_click(Command::CancelScan, cx)).into_any_element()];
            return empty_state(
                icon,
                format!("Scanning {}", folder.unwrap_or_default()),
                progress,
                actions,
                theme,
            );
        }
        if self.model.root().is_none() {
            return self.start(space, theme, cx);
        }
        let Some(notice) = &self.model.notice else {
            let icon = spinner(STATE_ICON_SIZE, theme.accent);
            return empty_state(icon, "Opening the saved scan", "", Vec::new(), theme);
        };
        let icon = Icon::Cancelled.draw(STATE_ICON_SIZE, theme.muted);
        empty_state(icon, "Nothing to show yet", notice.text.clone(), vec![choose_button(theme, cx)], theme)
    }

    /// Nothing was chosen yet, as after a double click on the app.
    fn start(&self, space: &Space, theme: &Theme, cx: &Context<Self>) -> Div {
        let secondary = |id, icon, label, tip| Button {
            id,
            kind: ButtonKind::Secondary,
            icon,
            label: Some(label),
            tip,
            availability: Availability::Enabled,
        };
        let home =
            secondary("scan-home", Icon::Folder, "Scan home folder", Tip::new("Scan your home folder"));
        let open_tip = Tip::new("Open a saved scan").with_shortcut(shortcut_label("Shift+O"));
        let open = secondary("open-first", Icon::OpenScan, "Open a saved scan", open_tip);
        let mut actions = vec![choose_button(theme, cx)];
        if space.chart().size.height >= MIN_HEIGHT_WITH_ALL_ACTIONS {
            actions.push(home.draw(theme, on_click(Command::ScanHome, cx)).into_any_element());
            actions.push(open.draw(theme, on_click(Command::OpenScan, cx)).into_any_element());
        }
        let (icon, text) = match &self.model.notice {
            Some(notice) => (Icon::Alert.draw(STATE_ICON_SIZE, theme.warning), notice.text.clone()),
            None => {
                let promise = "Nothing in the folder is changed or deleted.".to_string();
                (Icon::Rings.draw(STATE_ICON_SIZE, theme.accent), promise)
            }
        };
        empty_state(icon, "Which folder do you want to see?", text, actions, theme)
    }

    fn empty_folder(&self, browser: &Browser, theme: &Theme, cx: &Context<Self>) -> Div {
        let back = (!self.model.is_at_root()).then(|| back_button(theme, cx)).into_iter().collect();
        if let Some(error) = browser.read_error() {
            let icon = Icon::Alert.draw(STATE_ICON_SIZE, theme.warning);
            return empty_state(icon, "This folder could not be read", error.to_string(), back, theme);
        }
        if self.model.filter().is_active() {
            let icon = Icon::Filter.draw(STATE_ICON_SIZE, theme.muted);
            let text = "No file fits the filter. Clear it to see everything again.";
            return empty_state(icon, "Nothing left", text, back, theme);
        }
        let icon = Icon::FolderOpen.draw(STATE_ICON_SIZE, theme.muted);
        empty_state(icon, "This folder is empty", "It takes up almost no space.", back, theme)
    }
}

fn choose_button(theme: &Theme, cx: &Context<AtlasView>) -> AnyElement {
    let choose = Button {
        id: "choose-first",
        kind: ButtonKind::Primary,
        icon: Icon::FolderOpen,
        label: Some("Choose folder"),
        tip: Tip::new("Choose a folder to scan").with_shortcut(shortcut_label("O")),
        availability: Availability::Enabled,
    };
    choose.draw(theme, on_click(Command::ChooseFolder, cx)).into_any_element()
}

fn back_button(theme: &Theme, cx: &Context<AtlasView>) -> AnyElement {
    let back = Button {
        id: "back",
        kind: ButtonKind::Secondary,
        icon: Icon::Up,
        label: Some("Go back"),
        tip: Tip::new("Go to the parent folder").with_shortcut(shortcut_label("↑")),
        availability: Availability::Enabled,
    };
    back.draw(theme, on_click(Command::Leave, cx)).into_any_element()
}
