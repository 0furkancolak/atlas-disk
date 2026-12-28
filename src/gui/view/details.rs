//! The line below the chart about the entry that is selected or under the mouse.

use gpui::{Context, Div, FontWeight, div, prelude::*, px};

use super::panels::icon_of;
use super::space::{DETAILS_HEIGHT, Space};
use super::{AtlasView, on_click};
use crate::browser::Browser;
use crate::date;
use crate::format;
use crate::gui::icons::Icon;
use crate::gui::keys::{Command, TRASH_LABEL, shortcut_label};
use crate::gui::reveal;
use crate::gui::theme::Theme;
use crate::gui::widgets::{Availability, Button, ButtonKind, ICON_SIZE, SMALL_SIZE, Tip};
use crate::tree::{self, NodeId, NodeKind, ROOT};

impl AtlasView {
    /// About the open folder when nothing is selected, so that the chart keeps its size.
    pub(super) fn details(&self, browser: &Browser, space: &Space, theme: &Theme, cx: &Context<Self>) -> Div {
        let described = self.model.hovered.or_else(|| self.model.selected_node());
        let id = described.unwrap_or(browser.folder());
        let can_open = id != browser.folder() && browser.node(id).kind == NodeKind::Folder;
        let line = div()
            .flex_none()
            .h(DETAILS_HEIGHT)
            .px(px(12.))
            .flex()
            .items_center()
            .gap(px(24.))
            .border_t_1()
            .border_color(theme.border)
            .child(name_and_path(browser, id, theme));
        let line = if space.is_chart_wide {
            line.children(self.facts(browser, id, theme))
        } else {
            line.child(fact("Size", format::size(browser.node(id).size), theme))
        };
        line.child(buttons(Availability::when(can_open), space, theme, cx))
    }

    fn facts(&self, browser: &Browser, id: NodeId, theme: &Theme) -> [Div; 4] {
        let node = browser.node(id);
        let folder = browser.node(node.parent.unwrap_or(ROOT));
        let traits = self.model.insights().and_then(|insights| insights.traits(id));
        let kind = traits.map_or("", |traits| traits.file_type.label());
        let changed = traits.map_or(node.modified, |traits| traits.modified);
        let kind_name = if node.kind == NodeKind::Folder { "Mostly" } else { "Type" };
        [
            fact("Size", format::size(node.size), theme),
            fact("Of its folder", format::percent(node.size, folder.size), theme),
            fact(kind_name, kind.to_string(), theme),
            fact("Last change", date::day(changed), theme),
        ]
    }
}

fn name_and_path(browser: &Browser, id: NodeId, theme: &Theme) -> Div {
    let node = browser.node(id);
    let path = format::clean_name(browser.report().tree.path(id).as_os_str());
    let name =
        div().flex().items_center().gap(px(8.)).child(icon_of(node).draw(ICON_SIZE, theme.muted)).child(
            div().min_w_0().truncate().font_weight(FontWeight::SEMIBOLD).child(tree::short_name(node)),
        );
    // The end of a long path matters most.
    let path_line = div()
        .id("described-path")
        .overflow_hidden()
        .whitespace_nowrap()
        .text_ellipsis_start()
        .font_family(theme.fonts.monospace)
        .text_size(SMALL_SIZE)
        .text_color(theme.muted)
        .tooltip(Tip::new(path.clone()).show(theme))
        .child(path);
    div().flex_1().min_w_0().flex().flex_col().gap(px(4.)).child(name).child(path_line)
}

fn fact(name: &'static str, value: String, theme: &Theme) -> Div {
    div()
        .flex_none()
        .flex()
        .flex_col()
        .gap(px(4.))
        .child(div().text_size(SMALL_SIZE).text_color(theme.muted).child(name))
        .child(value)
}

fn buttons(can_open: Availability, space: &Space, theme: &Theme, cx: &Context<AtlasView>) -> Div {
    let has_labels = space.is_chart_wide;
    let open = Button {
        id: "open",
        kind: ButtonKind::Quiet,
        icon: Icon::FolderOpen,
        label: has_labels.then_some("Open"),
        tip: Tip::new("Show what is inside").with_shortcut("Enter".to_string()),
        availability: can_open,
    };
    let reveal = Button {
        id: "reveal",
        kind: ButtonKind::Quiet,
        icon: Icon::FolderSearch,
        label: has_labels.then_some(reveal::LABEL),
        tip: Tip::new(reveal::LABEL).with_shortcut(shortcut_label(&Command::Reveal)),
        availability: Availability::Enabled,
    };
    let trash = Button {
        id: "trash",
        kind: ButtonKind::Quiet,
        icon: Icon::Trash,
        label: None,
        tip: Tip::new(TRASH_LABEL).with_shortcut(shortcut_label(&Command::MoveToTrash)),
        availability: Availability::Enabled,
    };
    div()
        .flex_none()
        .flex()
        .gap(px(4.))
        .child(open.draw(theme, on_click(Command::Open, cx)))
        .child(reveal.draw(theme, on_click(Command::Reveal, cx)))
        .child(trash.draw(theme, on_click(Command::MoveToTrash, cx)))
}
