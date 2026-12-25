//! The bar at the top: the way to the open folder, the search and the most common actions.

use gpui::{AnyElement, Context, Div, FontWeight, MouseButton, Role, Stateful, Window, div, prelude::*, px};

use super::space::Space;
use super::{AtlasView, on_click};
use crate::format;
use crate::gui::icons::Icon;
use crate::gui::keys::{Command, InputMode, shortcut_label};
use crate::gui::panel::Panel;
use crate::gui::theme::Theme;
use crate::gui::widgets::{
    Availability, BAR_HEIGHT, Button, ButtonKind, ICON_SIZE, ROW_HEIGHT, SMALL_SIZE, Tip, key_label,
};
use crate::tree::{Node, short_name};

const SEARCH_HINT: &str = "Search by name";
/// Deeper paths start with their last folders. The details have the complete path.
const MAX_PATH_PARTS: usize = 5;
/// For the buttons that macOS draws into the transparent title bar.
const WINDOW_BUTTONS_WIDTH: gpui::Pixels = px(76.);

impl AtlasView {
    pub(super) fn toolbar(&self, space: &Space, theme: &Theme, window: &Window, cx: &Context<Self>) -> Div {
        let has_window_buttons = cfg!(target_os = "macos") && !window.is_fullscreen();
        let is_searching = self.model.input_mode() == InputMode::Search;
        let left = if has_window_buttons { WINDOW_BUTTONS_WIDTH } else { px(8.) };
        let bar = div()
            .flex_none()
            .h(BAR_HEIGHT)
            .pl(left)
            .pr(px(8.))
            .flex()
            .items_center()
            .gap(px(4.))
            .border_b_1()
            .border_color(theme.border)
            .bg(theme.window);
        let has_result = self.model.browser().is_some();
        let bar = match (space.is_narrow, is_searching) {
            // Nothing to search in yet.
            _ if !has_result => bar.child(self.path(theme, cx)).child(handle()),
            (true, true) => bar.child(self.search_field(theme, cx).flex_1()),
            (true, false) => bar.child(self.path(theme, cx)).child(handle()).child(search_button(theme, cx)),
            (false, _) => bar
                .child(self.path(theme, cx))
                .child(handle())
                .child(self.search_field(theme, cx).w(px(240.)).flex_none()),
        };
        bar.children(self.actions(space, theme, cx))
    }

    fn actions(&self, space: &Space, theme: &Theme, cx: &Context<Self>) -> [Stateful<Div>; 3] {
        let (scan_icon, scan_text, scan_key, scan) = if self.model.progress().is_some() {
            (Icon::Close, "Cancel the scan", "Esc".to_string(), Command::CancelScan)
        } else {
            (Icon::Refresh, "Scan the folder again", shortcut_label(&Command::Rescan), Command::Rescan)
        };
        let has_folder = Availability::when(self.model.root().is_some());
        let choose = quiet(
            "choose",
            Icon::FolderOpen,
            "Choose another folder to scan",
            shortcut_label(&Command::ChooseFolder),
        );
        let choose = Button { label: (!space.is_narrow).then_some("Choose folder"), ..choose };
        let scan_button =
            Button { availability: has_folder, ..quiet("scan", scan_icon, scan_text, scan_key) };
        let more = Button { tip: Tip::new("More actions"), ..quiet("more", Icon::More, "", String::new()) };
        [
            choose.draw(theme, on_click(Command::ChooseFolder, cx)),
            scan_button.draw(theme, on_click(scan, cx)),
            more.draw(theme, on_click(Command::ToggleMenu, cx)),
        ]
    }

    fn search_field(&self, theme: &Theme, cx: &Context<Self>) -> Stateful<Div> {
        let is_active = self.model.input_mode() == InputMode::Search;
        let text = self.model.search_text().unwrap_or_default();
        let hint = div().flex_1().min_w_0().truncate().text_color(theme.muted).child(SEARCH_HINT);
        // The end of a long text is where the caret is.
        let typed = div().min_w_0().overflow_hidden().whitespace_nowrap().text_ellipsis_start();
        let caret = div().w(px(1.)).h(ICON_SIZE).flex_none().bg(theme.text);
        div()
            .id("search")
            .role(Role::SearchInput)
            .aria_label(SEARCH_HINT)
            .h(ROW_HEIGHT)
            .px(px(8.))
            .flex()
            .items_center()
            .gap(px(8.))
            .rounded(px(4.))
            .border_1()
            .border_color(if is_active { theme.accent } else { theme.border })
            .bg(theme.panel)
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
            .child(key_label(
                if is_active { "Esc".to_string() } else { shortcut_label(&Command::StartSearch) }.into(),
                theme,
            ))
    }

    /// The folders on the way to the open one. Each can be clicked.
    fn path(&self, theme: &Theme, cx: &Context<Self>) -> Div {
        let path = div().flex().items_center().min_w_0().overflow_hidden();
        let Some(browser) = self.model.browser() else {
            let name = self.model.root().map(|root| format::clean_name(root.as_os_str()));
            let name = name.unwrap_or_else(|| crate::gui::APP_NAME.to_string());
            return path.child(div().min_w_0().px(px(8.)).truncate().child(name));
        };
        let up = Button {
            availability: Availability::when(!self.model.is_at_root()),
            ..quiet("up", Icon::Up, "Go to the parent folder", shortcut_label(&Command::Leave))
        };
        let folders = browser.report().tree.lineage(browser.folder());
        let last = folders.len() - 1;
        let hidden = folders.len().saturating_sub(MAX_PATH_PARTS);
        let parts = folders.into_iter().enumerate().skip(hidden).map(|(position, folder)| {
            let full_path = format::clean_name(browser.report().tree.path(folder).as_os_str());
            let name = path_part(position, browser.node(folder), theme)
                .tooltip(Tip::new(full_path).show(theme))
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
        path.child(self.panel_toggle(theme, cx))
            .child(up.draw(theme, on_click(Command::Leave, cx)))
            .children(parts)
    }

    fn panel_toggle(&self, theme: &Theme, cx: &Context<Self>) -> Stateful<Div> {
        let panel = self.model.panel();
        let text = if panel.is_some() { "Hide the list" } else { "Show the list" };
        let shortcut = if panel.is_some() { "Esc" } else { "1" };
        let toggle = Command::TogglePanel(panel.unwrap_or(Panel::Contents));
        quiet("panel", Icon::Sidebar, text, shortcut.to_string()).draw(theme, on_click(toggle, cx))
    }
}

/// Free space that moves the window, as a title bar does.
fn handle() -> Div {
    div().h_full().flex_1().min_w(px(16.)).when(cfg!(target_os = "macos"), |handle| {
        handle.on_mouse_down(MouseButton::Left, |event, window, _| {
            if event.click_count > 1 {
                window.titlebar_double_click();
            } else {
                window.start_window_move();
            }
        })
    })
}

fn search_button(theme: &Theme, cx: &Context<AtlasView>) -> Stateful<Div> {
    let search = quiet("search", Icon::Search, SEARCH_HINT, shortcut_label(&Command::StartSearch));
    search.draw(theme, on_click(Command::StartSearch, cx))
}

fn quiet(id: &'static str, icon: Icon, text: &'static str, shortcut: String) -> Button {
    let tip = Tip::new(text).with_shortcut(shortcut);
    Button { id, kind: ButtonKind::Quiet, icon, label: None, tip, availability: Availability::Enabled }
}

fn path_part(position: usize, folder: &Node, theme: &Theme) -> Stateful<Div> {
    let hover = theme.hover;
    div()
        .id(("path", position))
        .h(ROW_HEIGHT)
        .flex()
        .items_center()
        .min_w_0()
        .px(px(8.))
        .rounded(px(4.))
        .cursor_pointer()
        .hover(move |style| style.bg(hover))
        .child(div().min_w_0().truncate().child(short_name(folder)))
}
