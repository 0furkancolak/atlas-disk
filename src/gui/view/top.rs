//! What floats at the top: the way to the open folder, the search and the actions.

use gpui::{AnyElement, Context, Div, FontWeight, Stateful, div, prelude::*, px};

use super::plate::short_name;
use super::space::{BAR_HEIGHT, EDGE, GAP, Space};
use super::{AtlasView, on_click};
use crate::format;
use crate::gui::icons::Icon;
use crate::gui::keys::{Command, InputMode, shortcut_label};
use crate::gui::theme::{Theme, ThemeChoice};
use crate::gui::widgets::{
    Availability, Button, ButtonKind, CONTROL_HEIGHT, ICON_SIZE, SMALL_SIZE, Tip, floating, key_label,
};
use crate::tree::Node;

const SEARCH_HINT: &str = "Search by name";
/// Deeper paths start with their last folders. The plate has the complete path.
const MAX_PATH_PARTS: usize = 5;

impl AtlasView {
    pub(super) fn top(&self, space: &Space, theme: &Theme, cx: &Context<Self>) -> Div {
        let row = || div().flex().w_full().gap(GAP);
        let (path, search, actions) =
            (self.path_bar(theme, cx), self.search_field(theme, cx), self.actions(theme, cx));
        let area = div().absolute().left(EDGE).right(EDGE).top(EDGE).flex().flex_col().gap(GAP);
        if space.is_narrow() {
            let first = row().child(search.flex_1().min_w_0()).child(actions);
            return area.child(first).when(space.shows_path, |area| area.child(row().child(path)));
        }
        area.child(
            row().child(path).child(div().flex_1()).child(search.w(px(240.)).flex_none()).child(actions),
        )
    }

    fn actions(&self, theme: &Theme, cx: &Context<Self>) -> Div {
        let has_result = self.model.browser().is_some();
        let needs_result = if has_result { Availability::Enabled } else { Availability::Disabled };
        let always = Availability::Enabled;
        let needs_folder = if self.model.root().is_some() { always } else { Availability::Disabled };
        let (scan_icon, scan_text, scan_key, scan) = if self.model.progress().is_some() {
            (Icon::Close, "Cancel the scan", "Esc".to_string(), Command::CancelScan)
        } else {
            (Icon::Refresh, "Scan the folder again", shortcut_label("R"), Command::Rescan)
        };
        let (theme_icon, theme_text) = match self.theme_choice {
            ThemeChoice::System => (Icon::Monitor, "Colours follow the system"),
            ThemeChoice::Light => (Icon::Sun, "Light colours"),
            ThemeChoice::Dark => (Icon::Moon, "Dark colours"),
        };
        let buttons = [
            action("choose", Icon::FolderOpen, "Scan another folder", shortcut_label("O"), always)
                .draw(theme, on_click(Command::ChooseFolder, cx)),
            action("scan", scan_icon, scan_text, scan_key, needs_folder).draw(theme, on_click(scan, cx)),
            action("save", Icon::Save, "Save this scan", shortcut_label("S"), needs_result)
                .draw(theme, on_click(Command::SaveScan, cx)),
            action("open-scan", Icon::OpenScan, "Open a saved scan", shortcut_label("Shift+O"), always)
                .draw(theme, on_click(Command::OpenScan, cx)),
            action("export", Icon::Export, "Export as CSV", shortcut_label("E"), needs_result)
                .draw(theme, on_click(Command::ExportCsv, cx)),
            action("theme", theme_icon, theme_text, shortcut_label("T"), always)
                .draw(theme, on_click(Command::ChangeTheme, cx)),
        ];
        bar(theme).flex_none().children(buttons)
    }

    fn search_field(&self, theme: &Theme, cx: &Context<Self>) -> Stateful<Div> {
        let is_active = self.model.input_mode() == InputMode::Search;
        let text = self.model.search_text().unwrap_or_default();
        let hint = div().flex_1().min_w_0().truncate().text_color(theme.muted).child(SEARCH_HINT);
        // The end of a long text is where the caret is.
        let typed = div().min_w_0().overflow_hidden().whitespace_nowrap().text_ellipsis_start();
        let caret = div().w(px(1.)).h(ICON_SIZE).flex_none().bg(theme.text);
        bar(theme)
            .id("search")
            .px(px(12.))
            .when(is_active, |field| field.border_color(theme.accent))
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
    fn path_bar(&self, theme: &Theme, cx: &Context<Self>) -> Div {
        let bar = bar(theme).min_w_0().overflow_hidden();
        let up = Button {
            id: "up",
            kind: ButtonKind::Quiet,
            icon: Icon::Up,
            label: None,
            tip: Tip::new("Go to the parent folder").with_shortcut(shortcut_label("↑")),
            availability: if self.model.is_at_root() {
                Availability::Disabled
            } else {
                Availability::Enabled
            },
        };
        let bar = bar.child(up.draw(theme, on_click(Command::Leave, cx)));
        let Some(browser) = self.model.browser() else {
            let root = self.model.root();
            let name =
                root.map_or("No folder chosen".to_string(), |root| format::clean_name(root.as_os_str()));
            return bar.child(div().min_w_0().px(px(8.)).truncate().child(name));
        };
        let folders = browser.report().tree.lineage(browser.folder());
        let last = folders.len() - 1;
        let hidden = folders.len().saturating_sub(MAX_PATH_PARTS);
        let parts = folders.into_iter().enumerate().skip(hidden).map(|(position, folder)| {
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
                .when(position > 0, |part| part.child(Icon::ChevronRight.draw(SMALL_SIZE, theme.muted)))
                .child(name)
                .into_any_element()
        });
        let parts: Vec<AnyElement> = parts.collect();
        bar.children(parts)
    }
}

fn bar(theme: &Theme) -> Div {
    floating(theme).occlude().h(BAR_HEIGHT).flex().items_center().gap(px(4.)).px(px(8.))
}

fn action(
    id: &'static str,
    icon: Icon,
    text: &'static str,
    shortcut: String,
    availability: Availability,
) -> Button {
    let tip = Tip::new(text).with_shortcut(shortcut);
    Button { id, kind: ButtonKind::Quiet, icon, label: None, tip, availability }
}

fn path_part(position: usize, folder: &Node, theme: &Theme) -> Stateful<Div> {
    let hover = theme.background;
    div()
        .id(("path", position))
        .h(CONTROL_HEIGHT)
        .flex()
        .items_center()
        .min_w_0()
        .px(px(8.))
        .rounded(px(8.))
        .cursor_pointer()
        .hover(move |style| style.bg(hover))
        .child(div().min_w_0().truncate().child(short_name(folder)))
}
