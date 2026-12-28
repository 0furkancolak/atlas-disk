//! What stands in place of the chart when there is none: the first screen, a first scan, and
//! folders without contents.

use gpui::{AnyElement, Context, Div, FontWeight, Pixels, div, prelude::*, px};

use super::panels::{STATE_ICON_SIZE, icon_of_panel};
use super::{AtlasView, on_click};
use crate::browser::Browser;
use crate::format;
use crate::gui::icons::{Icon, spinner};
use crate::gui::keys::{Command, shortcut_label};
use crate::gui::model::Notice;
use crate::gui::panel::Panel;
use crate::gui::theme::Theme;
use crate::gui::widgets::{Availability, Button, ButtonKind, ICON_SIZE, Tip, empty_state, title};

/// Lower windows would cut off the title of the first screen.
const MIN_HEIGHT_WITH_LISTS: Pixels = px(560.);
/// The lists that the first screen introduces.
const INTRODUCED: [Panel; 5] =
    [Panel::Files, Panel::OldFiles, Panel::Cleanup, Panel::Duplicates, Panel::Changes];
const PURPOSE: &str = "atlas-disk scans a folder and draws every file in it as a box. The larger the box, \
    the more space the file takes. Nothing is deleted without your confirmation.";

impl AtlasView {
    /// Before the first result.
    pub(super) fn waiting(&self, window_height: Pixels, theme: &Theme, cx: &Context<Self>) -> Div {
        if let Some(progress) = self.progress_text() {
            let folder = self.model.root().map(|root| format::clean_name(root.as_os_str()));
            let heading = format!("Scanning {}", folder.unwrap_or_default());
            let cancel = Button {
                id: "cancel-first",
                kind: ButtonKind::Quiet,
                icon: Icon::Close,
                label: Some("Cancel"),
                tip: Tip::new("Cancel the scan").with_shortcut("Esc".to_string()),
                availability: Availability::Enabled,
            };
            let actions = vec![cancel.draw(theme, on_click(Command::CancelScan, cx)).into_any_element()];
            return empty_state(spinner(STATE_ICON_SIZE, theme.accent), heading, progress, actions, theme);
        }
        if self.model.root().is_none() {
            return self.first_screen(window_height, theme, cx);
        }
        let Some(notice) = &self.model.notice else {
            let icon = spinner(STATE_ICON_SIZE, theme.accent);
            return empty_state(icon, "Opening the saved scan", "", Vec::new(), theme);
        };
        let icon = Icon::Cancelled.draw(STATE_ICON_SIZE, theme.muted);
        empty_state(icon, "Nothing to show yet", notice.text.clone(), vec![choose_button(theme, cx)], theme)
    }

    /// Nothing was chosen yet, as after a double click on the app.
    fn first_screen(&self, window_height: Pixels, theme: &Theme, cx: &Context<Self>) -> Div {
        let home = Button {
            id: "scan-home",
            kind: ButtonKind::Quiet,
            icon: Icon::Folder,
            label: Some("Scan home folder"),
            tip: Tip::new("Scan your home folder"),
            availability: Availability::Enabled,
        };
        let open = Button {
            id: "open-first",
            kind: ButtonKind::Quiet,
            icon: Icon::OpenScan,
            label: Some("Open a saved scan"),
            tip: Tip::new("Open a saved scan").with_shortcut(shortcut_label(&Command::OpenScan)),
            availability: Availability::Enabled,
        };
        let actions = div()
            .flex()
            .flex_wrap()
            .gap(px(8.))
            .child(choose_button(theme, cx))
            .child(home.draw(theme, on_click(Command::ScanHome, cx)))
            .child(open.draw(theme, on_click(Command::OpenScan, cx)));
        let column = div()
            .w_full()
            .max_w(px(480.))
            .flex()
            .flex_col()
            .gap(px(16.))
            .child(title("What do you want to see?"))
            .child(div().text_color(theme.muted).child(PURPOSE))
            .children(self.model.notice.as_ref().map(|notice| problem(notice, theme)))
            .children(self.disk_list(theme, cx))
            .child(actions)
            .when(window_height >= MIN_HEIGHT_WITH_LISTS + self.disk_list_height(), |column| {
                column.child(introduction(theme))
            });
        div().p(px(16.)).flex().items_center().justify_center().child(column)
    }

    pub(super) fn empty_folder(&self, browser: &Browser, theme: &Theme, cx: &Context<Self>) -> Div {
        let back = (!self.model.is_at_root()).then(|| back_button(theme, cx)).into_iter().collect();
        if let Some(error) = browser.read_error() {
            let icon = Icon::Alert.draw(STATE_ICON_SIZE, theme.error);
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

fn problem(notice: &Notice, theme: &Theme) -> Div {
    div()
        .flex()
        .gap(px(8.))
        .text_color(theme.error)
        .child(Icon::Alert.draw(ICON_SIZE, theme.error))
        .child(div().min_w_0().child(notice.text.clone()))
}

/// What else there is to see after a scan.
fn introduction(theme: &Theme) -> Div {
    let rows = INTRODUCED.map(|panel| {
        div()
            .h(px(32.))
            .flex()
            .items_center()
            .gap(px(8.))
            .border_t_1()
            .border_color(theme.border)
            .child(icon_of_panel(panel).draw(ICON_SIZE, theme.muted))
            .child(div().w(px(168.)).flex_none().child(panel.title()))
            .child(div().min_w_0().truncate().text_color(theme.muted).child(panel.explanation()))
    });
    div()
        .flex()
        .flex_col()
        .child(div().pb(px(8.)).font_weight(FontWeight::SEMIBOLD).child("After the scan you also see"))
        .children(rows)
}

fn choose_button(theme: &Theme, cx: &Context<AtlasView>) -> AnyElement {
    let choose = Button {
        id: "choose-first",
        kind: ButtonKind::Primary,
        icon: Icon::FolderOpen,
        label: Some("Choose folder"),
        tip: Tip::new("Choose a folder to scan").with_shortcut(shortcut_label(&Command::ChooseFolder)),
        availability: Availability::Enabled,
    };
    choose.draw(theme, on_click(Command::ChooseFolder, cx)).into_any_element()
}

fn back_button(theme: &Theme, cx: &Context<AtlasView>) -> AnyElement {
    let back = Button {
        id: "back",
        kind: ButtonKind::Quiet,
        icon: Icon::Up,
        label: Some("Go back"),
        tip: Tip::new("Go to the parent folder").with_shortcut(shortcut_label(&Command::Leave)),
        availability: Availability::Enabled,
    };
    back.draw(theme, on_click(Command::Leave, cx)).into_any_element()
}
