//! Plates at the right edge: the open folder and the entry that is selected or under the mouse.

use gpui::{Context, Div, FontWeight, div, prelude::*, px};

use super::panels::icon_of;
use super::space::{EDGE, GAP, PLATE_WIDTH, Space};
use super::{AtlasView, on_click};
use crate::browser::Browser;
use crate::date;
use crate::format;
use crate::gui::chart::Shape;
use crate::gui::icons::Icon;
use crate::gui::keys::{Command, shortcut_label};
use crate::gui::reveal;
use crate::gui::theme::Theme;
use crate::gui::widgets::{
    Availability, Button, ButtonKind, DISPLAY_SIZE, ICON_SIZE, SMALL_SIZE, Tip, floating, section_title,
};
use crate::tree::{Node, NodeId, NodeKind, ROOT};

impl AtlasView {
    /// Nothing when there is no room or nothing to describe.
    pub(super) fn plates(&self, space: &Space, theme: &Theme, cx: &Context<Self>) -> Option<Div> {
        let browser = self.model.browser().filter(|_| space.shows_plates)?;
        let described = self.model.hovered.or_else(|| self.model.selected_node());
        let plates = div()
            .absolute()
            .right(EDGE)
            .top(space.side_top())
            .bottom(space.side_bottom())
            .w(PLATE_WIDTH)
            .flex()
            .flex_col()
            .justify_end()
            .gap(GAP)
            // The rings show the open folder in their middle.
            .when(self.shape == Shape::Tiles, |plates| {
                plates.child(folder_plate(browser, theme)).child(div().flex_1())
            })
            .children(described.map(|node| self.entry_plate(browser, node, theme, cx)));
        Some(plates)
    }

    fn entry_plate(&self, browser: &Browser, id: NodeId, theme: &Theme, cx: &Context<Self>) -> Div {
        let node = browser.node(id);
        let folder = browser.node(node.parent.unwrap_or(ROOT));
        let path = format::clean_name(browser.report().tree.path(id).as_os_str());
        let traits = self.model.insights().and_then(|insights| insights.traits(id));
        let color = self.color_mode.color(traits, 0, date::now());
        let title = div()
            .flex()
            .items_center()
            .gap(px(8.))
            .child(icon_of(node).draw(ICON_SIZE, color))
            .child(section_title(format::clean_name(&node.name)).flex_1().min_w_0());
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
        let changed = traits.map_or(node.modified, |traits| traits.modified);
        let kind = traits.map_or("", |traits| traits.file_type.label());
        let facts = div()
            .flex()
            .flex_col()
            .gap(px(4.))
            .child(fact("Size", format::size(node.size), theme))
            .child(fact("Share of its folder", format::percent(node.size, folder.size), theme))
            .child(fact(
                if node.kind == NodeKind::Folder { "Mostly" } else { "Type" },
                kind.to_string(),
                theme,
            ))
            .child(fact("Last change", date::day(changed), theme));
        floating(theme)
            .occlude()
            .flex()
            .flex_none()
            .flex_col()
            .gap(px(12.))
            .p(px(16.))
            .child(div().flex().flex_col().gap(px(4.)).child(title).child(path_line))
            .child(facts)
            .child(actions(node, theme, cx))
    }
}

fn folder_plate(browser: &Browser, theme: &Theme) -> Div {
    let folder = browser.node(browser.folder());
    floating(theme)
        .occlude()
        .flex_none()
        .p(px(16.))
        .flex()
        .flex_col()
        .gap(px(4.))
        .child(div().truncate().text_color(theme.muted).child(short_name(folder)))
        .child(
            div()
                .text_size(DISPLAY_SIZE)
                .line_height(DISPLAY_SIZE * 1.2)
                .font_weight(FontWeight::SEMIBOLD)
                .child(format::size(folder.size)),
        )
        .child(
            div()
                .text_size(SMALL_SIZE)
                .text_color(theme.muted)
                .child(format::count(folder.children.len(), "item")),
        )
}

/// The scanned folder is named by its full path, which is too long for most places.
pub(super) fn short_name(folder: &Node) -> String {
    let path = std::path::Path::new(&folder.name);
    format::clean_name(path.file_name().unwrap_or(path.as_os_str()))
}

fn fact(name: &'static str, value: String, theme: &Theme) -> Div {
    div()
        .flex()
        .justify_between()
        .gap(px(8.))
        .text_size(SMALL_SIZE)
        .child(div().text_color(theme.muted).child(name))
        .child(value)
}

/// A folder has two buttons, so the label of the second one does not fit.
fn actions(node: &Node, theme: &Theme, cx: &Context<AtlasView>) -> Div {
    let is_folder = node.kind == NodeKind::Folder;
    let open = Button {
        id: "open",
        kind: ButtonKind::Secondary,
        icon: Icon::FolderOpen,
        label: Some("Open"),
        tip: Tip::new("Show what is inside").with_shortcut("Enter".to_string()),
        availability: Availability::Enabled,
    };
    let reveal = Button {
        id: "reveal",
        kind: ButtonKind::Secondary,
        icon: Icon::FolderSearch,
        label: (!is_folder).then_some(reveal::LABEL),
        tip: Tip::new(reveal::LABEL).with_shortcut(shortcut_label("Shift+R")),
        availability: Availability::Enabled,
    };
    div()
        .flex()
        .gap(px(8.))
        .when(is_folder, |row| row.child(open.draw(theme, on_click(Command::Open, cx)).flex_1()))
        .child(reveal.draw(theme, on_click(Command::Reveal, cx)).when(!is_folder, |button| button.flex_1()))
}
