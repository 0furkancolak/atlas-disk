//! The list of the largest entries, or of the matches of a search.

use std::ops::Range;

use gpui::{Context, Div, Hsla, Stateful, Window, div, prelude::*, px, relative, uniform_list};

use super::AtlasView;
use crate::format;
use crate::gui::icons::Icon;
use crate::gui::theme::Theme;
use crate::gui::widgets::{ICON_SIZE, SMALL_SIZE, Tip, card, empty_state, section_title};
use crate::tree::{Node, NodeKind, ROOT};

impl AtlasView {
    pub(super) fn list_card(&self, theme: &Theme, cx: &Context<Self>) -> Div {
        let count = self.model.rows().len();
        let title = if self.model.matches().is_some() { "Matches" } else { "Largest items" };
        let header = div()
            .flex()
            .flex_none()
            .items_center()
            .justify_between()
            .gap(px(8.))
            .px(px(16.))
            .pt(px(16.))
            .pb(px(8.))
            .child(section_title(title))
            .child(div().text_size(SMALL_SIZE).text_color(theme.muted).truncate().child(self.summary()));
        let rows = uniform_list("rows", count, cx.processor(Self::list_rows))
            .track_scroll(&self.list_scroll)
            .flex_1()
            .min_h_0()
            .px(px(8.))
            .pb(px(8.));
        let list = card(theme).flex_1().min_h_0().flex().flex_col().child(header);
        if self.model.matches().is_some() && count == 0 {
            list.child(no_match(theme))
        } else {
            list.child(rows)
        }
    }

    fn summary(&self) -> String {
        if let Some(matches) = self.model.matches() {
            let listed = matches.listed.len();
            if listed < matches.total {
                return format!("{listed} largest of {}", matches.total);
            }
            return format!("{} found", matches.total);
        }
        let Some(browser) = self.model.browser() else { return String::new() };
        let size = format::size(browser.node(browser.folder()).size);
        format!("{size} in {}", format::count(browser.entries().len(), "item"))
    }

    fn list_rows(
        &mut self,
        range: Range<usize>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<Stateful<Div>> {
        let theme = self.theme(window);
        let Some(browser) = self.model.browser() else { return Vec::new() };
        // Shares of matches refer to the whole scan, because they come from different folders.
        let is_searching = self.model.matches().is_some();
        let whole = if is_searching { ROOT } else { browser.folder() };
        let whole_size = browser.node(whole).size;
        range
            .filter_map(|position| Some((position, *self.model.rows().get(position)?)))
            .map(|(position, id)| {
                let node = browser.node(id);
                let path = format::clean_name(browser.report().tree.path(id).as_os_str());
                // The same colour as in the treemap, where the order is the same.
                let color = if is_searching { theme.muted } else { theme.branch(position) };
                let share = if whole_size == 0 { 0. } else { node.size as f32 / whole_size as f32 };
                let selected = (position == self.model.selected_row()).then_some(theme.accent.opacity(0.14));
                list_row(position, node, share, color, &theme)
                    .when_some(selected, |row, color| row.bg(color))
                    .tooltip(Tip::new(path).show(&theme))
                    .on_click(cx.listener(move |view, event, _, cx| view.on_row_click(position, event, cx)))
            })
            .collect()
    }
}

fn no_match(theme: &Theme) -> Div {
    let icon = Icon::Search.draw(px(24.), theme.muted);
    empty_state(icon, "No matches", "No file or folder has this in its name.", Vec::new(), theme)
}

pub(super) fn icon_of(node: &Node) -> Icon {
    match node.kind {
        NodeKind::Folder => Icon::Folder,
        NodeKind::File => Icon::File,
        NodeKind::ExtraHardLink => Icon::Link,
    }
}

fn list_row(position: usize, node: &Node, share: f32, color: Hsla, theme: &Theme) -> Stateful<Div> {
    let hover = theme.border.opacity(0.6);
    div()
        .id(("row", position))
        .flex()
        .items_center()
        .w_full()
        .h(px(34.))
        .px(px(8.))
        .gap(px(8.))
        .rounded(px(6.))
        .hover(move |style| style.bg(hover))
        .child(icon_of(node).draw(ICON_SIZE, color))
        .child(div().flex_1().min_w_0().truncate().child(format::clean_name(&node.name)))
        .child(share_bar(share, theme))
        .child(div().w(px(72.)).flex_none().text_right().child(format::size(node.size)))
}

fn share_bar(share: f32, theme: &Theme) -> Div {
    let filled = div().h_full().w(relative(share.clamp(0., 1.))).rounded_full().bg(theme.accent);
    div().w(px(56.)).h(px(4.)).flex_none().rounded_full().bg(theme.border).child(filled)
}
