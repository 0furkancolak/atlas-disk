//! Builds the elements of the window from the model.

use std::ops::Range;

use gpui::{
    AnyElement, Context, Div, ElementId, MouseButton, Pixels, SharedString, Stateful, Window, div,
    prelude::*, px, uniform_list,
};

use super::{AtlasView, on_click};
use crate::browser::Browser;
use crate::format;
use crate::gui::keys::{Command, InputMode};
use crate::gui::map::Highlights;
use crate::gui::reveal;
use crate::gui::theme::Theme;
use crate::tree::Node;

const LIST_WIDTH: Pixels = px(340.);
/// Narrower windows show only the treemap, or only the matches of a search.
const MIN_WIDTH_WITH_LIST: Pixels = px(640.);
const ROW_HEIGHT: Pixels = px(24.);
const SEARCH_HINT: &str = "Search by name";

impl Render for AtlasView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::for_appearance(window.appearance());
        let has_room_for_list = window.viewport_size().width >= MIN_WIDTH_WITH_LIST;
        let is_searching = self.model.matches().is_some();
        div()
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::on_key))
            .size_full()
            .flex()
            .flex_col()
            .bg(theme.background)
            .text_color(theme.text)
            .text_size(px(13.))
            .child(self.toolbar(&theme, cx))
            .child(self.path_bar(&theme, cx))
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .when(has_room_for_list || !is_searching, |body| body.child(self.map_area(theme, cx)))
                    .when(has_room_for_list || is_searching, |body| {
                        body.child(self.list_area(&theme, has_room_for_list, cx))
                    }),
            )
            .child(self.status_bar(&theme))
    }
}

impl AtlasView {
    fn toolbar(&self, theme: &Theme, cx: &Context<Self>) -> Div {
        let scan = match self.model.progress() {
            Some(_) => button("cancel", "Cancel scan", theme).on_click(cx.listener(|view, _, _, cx| {
                view.model.cancel_scan();
                cx.notify();
            })),
            None => button("rescan", "Scan again", theme).on_click(on_click(Command::Rescan, cx)),
        };
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_2()
            .p_2()
            .bg(theme.panel)
            .child(button("up", "Up", theme).on_click(on_click(Command::Leave, cx)))
            .child(scan)
            .child(button("choose", "Choose folder…", theme).on_click(on_click(Command::ChooseFolder, cx)))
            .child(button("reveal", reveal::LABEL, theme).on_click(on_click(Command::Reveal, cx)))
            .child(self.search_field(theme, cx))
    }

    fn search_field(&self, theme: &Theme, cx: &Context<Self>) -> Stateful<Div> {
        let is_active = self.model.input_mode() == InputMode::Search;
        let text = self.model.search_text().unwrap_or_default();
        div()
            .id("search")
            .flex()
            .items_center()
            .flex_1()
            .min_w(px(140.))
            .h(px(26.))
            .px_2()
            .rounded_md()
            .border_1()
            .border_color(if is_active { theme.accent } else { theme.border })
            .bg(theme.background)
            .overflow_hidden()
            .cursor_text()
            .on_click(on_click(Command::StartSearch, cx))
            .child(div().whitespace_nowrap().child(format::clean_name(text.as_ref())))
            .when(is_active, |field| field.child(div().w(px(1.)).h(px(15.)).flex_none().bg(theme.text)))
            .when(text.is_empty(), |field| {
                field.child(div().pl_1().text_color(theme.muted).whitespace_nowrap().child(SEARCH_HINT))
            })
    }

    /// The folders on the way to the open one. Each can be clicked.
    fn path_bar(&self, theme: &Theme, cx: &Context<Self>) -> Div {
        let bar = div()
            .flex()
            .flex_wrap()
            .items_center()
            .px_2()
            .py_1()
            .border_b_1()
            .border_color(theme.border)
            .bg(theme.panel);
        let Some(browser) = self.model.browser() else {
            return bar.child(format::clean_name(self.model.root().as_os_str()));
        };
        let folders = browser.report().tree.lineage(browser.folder());
        let last = folders.len() - 1;
        bar.children(folders.into_iter().enumerate().map(|(position, folder)| {
            let is_open = position == last;
            let name = format::clean_name(&browser.node(folder).name);
            div()
                .flex()
                .min_w_0()
                .child(
                    div()
                        .id(("path", position))
                        .px_1()
                        .rounded_sm()
                        .truncate()
                        .text_color(if is_open { theme.text } else { theme.accent })
                        .when(!is_open, |part| part.cursor_pointer().hover(|style| style.bg(theme.border)))
                        .on_click(cx.listener(move |view, _, _, cx| view.open_folder(folder, cx)))
                        .child(name),
                )
                .when(!is_open, |part| part.child(div().text_color(theme.muted).child("›")))
        }))
    }

    fn map_area(&self, theme: Theme, cx: &Context<Self>) -> AnyElement {
        let area = div().id("map").relative().flex_1().min_w_0().h_full();
        let Some(browser) = self.model.browser() else {
            return area.child(message(self.waiting_text(), &theme)).into_any_element();
        };
        if browser.entries().is_empty() {
            return area.child(message(empty_folder_text(browser), &theme)).into_any_element();
        }
        let highlights = Highlights { selected: self.model.selected_node(), hovered: self.model.hovered };
        area.on_mouse_move(cx.listener(Self::on_map_move))
            .on_mouse_exit(cx.listener(Self::on_map_exit))
            .on_hover(cx.listener(|view, is_inside: &bool, _, cx| {
                if !is_inside {
                    view.set_hovered(None, cx);
                }
            }))
            .on_mouse_down(MouseButton::Left, cx.listener(Self::on_map_click))
            .child(self.map.element(browser, highlights, theme))
            .into_any_element()
    }

    fn waiting_text(&self) -> String {
        match (self.model.progress(), &self.model.notice) {
            (Some(_), _) => "Scanning…".to_string(),
            (None, Some(notice)) => format!("{notice} Scan again or choose another folder."),
            (None, None) => "Choose a folder to scan.".to_string(),
        }
    }

    fn list_area(&self, theme: &Theme, has_room_for_map: bool, cx: &Context<Self>) -> Div {
        let count = self.model.rows().len();
        let rows = uniform_list("rows", count, cx.processor(Self::list_rows))
            .track_scroll(&self.list_scroll)
            .flex_1()
            .min_h_0();
        div()
            .flex()
            .flex_col()
            .h_full()
            .when(has_room_for_map, |area| area.w(LIST_WIDTH).flex_none().border_l_1())
            .when(!has_room_for_map, |area| area.flex_1().min_w_0())
            .border_color(theme.border)
            .bg(theme.panel)
            .child(div().px_2().py_1().text_color(theme.muted).truncate().child(self.list_title()))
            .child(rows)
    }

    fn list_title(&self) -> String {
        if let Some(matches) = self.model.matches() {
            let noun = if matches.total == 1 { "match" } else { "matches" };
            let listed = matches.listed.len();
            let limit =
                if listed < matches.total { format!(", {listed} largest shown") } else { String::new() };
            return format!("{} {noun}{limit}", matches.total);
        }
        let Some(browser) = self.model.browser() else { return String::new() };
        let count = browser.entries().len();
        let noun = if count == 1 { "entry" } else { "entries" };
        format!("{} in {count} {noun}", format::size(browser.node(browser.folder()).size))
    }

    fn list_rows(
        &mut self,
        range: Range<usize>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<Stateful<Div>> {
        let theme = Theme::for_appearance(window.appearance());
        let Some(browser) = self.model.browser() else { return Vec::new() };
        // Shares of matches refer to the whole scan, because they come from different folders.
        let is_searching = self.model.matches().is_some();
        let whole = if is_searching { crate::tree::ROOT } else { browser.folder() };
        let whole_size = browser.node(whole).size;
        range
            .filter_map(|position| Some((position, browser.node(*self.model.rows().get(position)?))))
            .map(|(position, node)| {
                let is_selected = position == self.model.selected_row();
                list_row(position, node, whole_size, is_selected, &theme)
                    .on_click(cx.listener(move |view, event, _, cx| view.on_row_click(position, event, cx)))
            })
            .collect()
    }

    fn status_bar(&self, theme: &Theme) -> Div {
        let bar = div().flex().gap_3().px_2().py_1().border_t_1().border_color(theme.border).bg(theme.panel);
        if let Some((progress, elapsed)) = self.model.progress() {
            let files = format::count(progress.files, "file");
            let size = format::size(progress.bytes);
            return bar.child(format!("Scanning… {files}, {size}, {} s", elapsed.as_secs()));
        }
        if let Some(notice) = &self.model.notice {
            return bar.child(div().truncate().text_color(theme.warning).child(notice.clone()));
        }
        let Some(browser) = self.model.browser() else { return bar.child("Ready") };
        let described = self.model.hovered.or(self.model.selected_node()).unwrap_or(browser.folder());
        let path_text = format::clean_name(browser.report().tree.path(described).as_os_str());
        // The end of a long path matters most.
        let path = div().flex_1().min_w_0().overflow_hidden().whitespace_nowrap().text_ellipsis_start();
        bar.child(div().flex_none().child(format::size(browser.node(described).size)))
            .child(path.child(path_text))
            .child(div().flex_none().text_color(theme.warning).child(omissions(browser)))
    }
}

fn omissions(browser: &Browser) -> String {
    let report = browser.report();
    let mut parts = Vec::new();
    if !report.unreadable.is_empty() {
        parts.push(format!("{} unreadable", format::count(report.unreadable.len(), "folder")));
    }
    if report.skipped_mounts > 0 {
        parts.push(format!("{} skipped", format::count(report.skipped_mounts, "mount point")));
    }
    parts.join(", ")
}

fn empty_folder_text(browser: &Browser) -> String {
    match browser.read_error() {
        Some(error) => format!("This folder could not be read: {error}"),
        None => "This folder is empty.".to_string(),
    }
}

fn message(text: String, theme: &Theme) -> Div {
    div().size_full().p_4().flex().items_center().justify_center().text_color(theme.muted).child(text)
}

fn button(id: &'static str, label: &'static str, theme: &Theme) -> Stateful<Div> {
    let hover_color = theme.border;
    div()
        .id(ElementId::from(id))
        .flex_none()
        .px_2()
        .h(px(26.))
        .flex()
        .items_center()
        .rounded_md()
        .border_1()
        .border_color(theme.border)
        .cursor_pointer()
        .hover(move |style| style.bg(hover_color))
        .child(SharedString::from(label))
}

fn list_row(
    position: usize,
    node: &Node,
    whole_size: u64,
    is_selected: bool,
    theme: &Theme,
) -> Stateful<Div> {
    let number_color = if is_selected { theme.accent_text } else { theme.muted };
    let number = |text: String, width: Pixels| {
        div().w(width).flex_none().flex().justify_end().text_color(number_color).child(text)
    };
    div()
        .id(("row", position))
        .flex()
        .items_center()
        .w_full()
        .h(ROW_HEIGHT)
        .px_2()
        .gap_2()
        .when(is_selected, |row| row.bg(theme.accent).text_color(theme.accent_text))
        .child(div().flex_1().min_w_0().truncate().child(format::label(node)))
        .child(number(format::size(node.size), px(76.)))
        .child(number(format::percent(node.size, whole_size), px(48.)))
}
