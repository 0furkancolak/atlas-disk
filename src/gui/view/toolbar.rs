//! The actions at the top of the window and the path of the open folder.

use std::path::Path;

use gpui::{Context, Div, FontWeight, Stateful, div, prelude::*, px};

use super::{AtlasView, WidthClass, on_click};
use crate::format;
use crate::gui::APP_NAME;
use crate::gui::icons::Icon;
use crate::gui::keys::{Command, InputMode, shortcut_label};
use crate::gui::theme::{Theme, ThemeChoice};
use crate::gui::widgets::{
    Availability, Button, ButtonKind, CONTROL_HEIGHT, ICON_SIZE, SMALL_SIZE, TITLE_SIZE, Tip, key_label,
};
use crate::tree::{Node, ROOT};

const SEARCH_HINT: &str = "Search by name";

impl AtlasView {
    pub(super) fn toolbar(&self, width: WidthClass, theme: &Theme, cx: &Context<Self>) -> Div {
        let is_wide = width == WidthClass::Wide;
        let title = div().text_size(TITLE_SIZE).font_weight(FontWeight::SEMIBOLD).child(APP_NAME);
        let choose = Button {
            id: "choose",
            kind: ButtonKind::Secondary,
            icon: Icon::FolderOpen,
            label: is_wide.then_some("Choose folder"),
            tip: Tip::new("Choose a folder to scan").with_shortcut(shortcut_label("O")),
            availability: Availability::Enabled,
        };
        div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(8.))
            .h(px(56.))
            .px(px(16.))
            .bg(theme.surface)
            .border_b_1()
            .border_color(theme.border)
            .child(Icon::Disk.draw(px(20.), theme.accent))
            .when(is_wide, |bar| bar.child(title.mr(px(16.))))
            .child(choose.draw(theme, on_click(Command::ChooseFolder, cx)))
            .child(self.scan_button(theme, cx))
            .when(is_wide, |bar| bar.child(div().flex_1()))
            .child(self.search_field(width, theme, cx))
            .child(self.theme_button(theme, cx))
    }

    fn scan_button(&self, theme: &Theme, cx: &Context<Self>) -> Stateful<Div> {
        // Both have the same id, so that the keyboard focus stays on the button.
        if self.model.progress().is_some() {
            let cancel = Button {
                id: "scan",
                kind: ButtonKind::Danger,
                icon: Icon::Close,
                label: Some("Cancel"),
                tip: Tip::new("Cancel the scan").with_shortcut("Esc".to_string()),
                availability: Availability::Enabled,
            };
            return cancel.draw(theme, on_click(Command::CancelScan, cx));
        }
        let rescan = Button {
            id: "scan",
            kind: ButtonKind::Primary,
            icon: Icon::Refresh,
            label: Some("Rescan"),
            tip: Tip::new("Scan the folder again").with_shortcut(shortcut_label("R")),
            availability: Availability::Enabled,
        };
        rescan.draw(theme, on_click(Command::Rescan, cx))
    }

    fn theme_button(&self, theme: &Theme, cx: &Context<Self>) -> Stateful<Div> {
        let (icon, text) = match self.theme_choice {
            ThemeChoice::System => (Icon::Monitor, "Colours follow the system"),
            ThemeChoice::Light => (Icon::Sun, "Light colours"),
            ThemeChoice::Dark => (Icon::Moon, "Dark colours"),
        };
        let button = Button {
            id: "theme",
            kind: ButtonKind::Secondary,
            icon,
            label: None,
            tip: Tip::new(text).with_shortcut(shortcut_label("T")),
            availability: Availability::Enabled,
        };
        button.draw(theme, on_click(Command::ChangeTheme, cx))
    }

    fn search_field(&self, width: WidthClass, theme: &Theme, cx: &Context<Self>) -> Stateful<Div> {
        let is_active = self.model.input_mode() == InputMode::Search;
        let text = self.model.search_text().unwrap_or_default();
        let hint = div().flex_1().min_w_0().truncate().text_color(theme.muted).child(SEARCH_HINT);
        // The end of a long text is where the caret is.
        let typed = div().min_w_0().overflow_hidden().whitespace_nowrap().text_ellipsis_start();
        let caret = div().w(px(1.)).h(ICON_SIZE).flex_none().bg(theme.text);
        div()
            .id("search")
            .flex()
            .items_center()
            .gap(px(8.))
            .h(CONTROL_HEIGHT)
            .px(px(8.))
            .map(|field| match width {
                WidthClass::Wide => field.w(px(280.)),
                WidthClass::Narrow => field.flex_1().min_w_0(),
            })
            .rounded(px(6.))
            .border_1()
            .border_color(if is_active { theme.accent } else { theme.border })
            .bg(theme.background)
            .cursor_text()
            .on_click(on_click(Command::StartSearch, cx))
            .child(Icon::Search.draw(ICON_SIZE, theme.muted))
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_w_0()
                    .items_center()
                    .when(!text.is_empty(), |line| line.child(typed.child(format::clean_name(text.as_ref()))))
                    .when(is_active, |line| line.child(caret))
                    .when(text.is_empty(), |line| line.child(hint)),
            )
            .child(key_label(if is_active { "Esc".to_string() } else { shortcut_label("F") }.into(), theme))
    }

    /// The folders on the way to the open one. Each can be clicked.
    pub(super) fn path_bar(&self, theme: &Theme, cx: &Context<Self>) -> Div {
        let bar = div().flex().flex_none().items_center().gap(px(4.)).h(px(48.)).px(px(16.));
        let Some(browser) = self.model.browser() else {
            return bar.child(div().truncate().child(last_part(self.model.root())));
        };
        let up = Button {
            id: "up",
            kind: ButtonKind::Quiet,
            icon: Icon::Up,
            label: None,
            tip: Tip::new("Go to the parent folder").with_shortcut(shortcut_label("↑")),
            availability: if browser.folder() == ROOT {
                Availability::Disabled
            } else {
                Availability::Enabled
            },
        };
        let folders = browser.report().tree.lineage(browser.folder());
        let last = folders.len() - 1;
        let parts = folders.into_iter().enumerate().map(|(position, folder)| {
            let path = format::clean_name(browser.report().tree.path(folder).as_os_str());
            let name = path_part(position, browser.node(folder), theme)
                .tooltip(Tip::new(path).show(theme))
                .on_click(cx.listener(move |view, _, _, cx| view.open_folder(folder, cx)));
            let name = if position == last {
                name.font_weight(FontWeight::SEMIBOLD)
            } else {
                name.text_color(theme.muted)
            };
            div()
                .flex()
                .min_w_0()
                .items_center()
                .gap(px(4.))
                .when(position > 0, |part| part.child(Icon::ChevronRight.draw(SMALL_SIZE, theme.muted)))
                .child(name)
        });
        bar.child(up.draw(theme, on_click(Command::Leave, cx))).children(parts)
    }
}

fn path_part(position: usize, folder: &Node, theme: &Theme) -> Stateful<Div> {
    let hover = theme.border;
    div()
        .id(("path", position))
        .px(px(8.))
        .py(px(4.))
        .rounded(px(6.))
        .truncate()
        .cursor_pointer()
        .hover(move |style| style.bg(hover))
        .child(last_part(Path::new(&folder.name)))
}

/// The scanned folder is named by its full path, which is too long for the bar.
fn last_part(path: &Path) -> String {
    format::clean_name(path.file_name().unwrap_or(path.as_os_str()))
}
