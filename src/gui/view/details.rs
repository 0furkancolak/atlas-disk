//! What is known about the selected entry.

use gpui::{Context, Div, div, prelude::*, px};

use super::list::icon_of;
use super::{AtlasView, HeightClass, on_click};
use crate::browser::Browser;
use crate::format;
use crate::gui::icons::Icon;
use crate::gui::keys::{Command, shortcut_label};
use crate::gui::reveal;
use crate::gui::theme::Theme;
use crate::gui::widgets::{
    Availability, Button, ButtonKind, ICON_SIZE, SMALL_SIZE, Tip, card, section_title,
};
use crate::tree::{Node, NodeId, NodeKind, ROOT};

impl AtlasView {
    /// Nothing when there is no selection or no room for it.
    pub(super) fn details(&self, height: HeightClass, theme: &Theme, cx: &Context<Self>) -> Option<Div> {
        let (browser, selected) = (self.model.browser()?, self.model.selected_node()?);
        match height {
            HeightClass::Low => None,
            HeightClass::Medium => Some(short_details(browser.node(selected), theme, cx)),
            HeightClass::Tall => Some(full_details(browser, selected, theme, cx)),
        }
    }
}

fn short_details(node: &Node, theme: &Theme, cx: &Context<AtlasView>) -> Div {
    let reveal = Button { label: None, ..reveal_button() };
    card(theme)
        .flex()
        .flex_none()
        .items_center()
        .gap(px(8.))
        .px(px(16.))
        .py(px(8.))
        .child(icon_of(node).draw(ICON_SIZE, theme.muted))
        .child(section_title(format::clean_name(&node.name)).flex_1().min_w_0())
        .child(div().flex_none().text_color(theme.muted).child(format::size(node.size)))
        .child(reveal.draw(theme, on_click(Command::Reveal, cx)))
}

fn full_details(browser: &Browser, selected: NodeId, theme: &Theme, cx: &Context<AtlasView>) -> Div {
    let node = browser.node(selected);
    let folder = browser.node(node.parent.unwrap_or(ROOT));
    let path = format::clean_name(browser.report().tree.path(selected).as_os_str());
    let title = div()
        .flex()
        .items_center()
        .gap(px(8.))
        .child(icon_of(node).draw(ICON_SIZE, theme.muted))
        .child(section_title(format::clean_name(&node.name)).flex_1().min_w_0());
    let path_line = div()
        .id("selected-path")
        .overflow_hidden()
        .whitespace_nowrap()
        .text_ellipsis_start()
        .font_family(theme.fonts.monospace)
        .text_size(SMALL_SIZE)
        .text_color(theme.muted)
        .tooltip(Tip::new(path.clone()).show(theme))
        .child(path);
    let facts = div()
        .flex()
        .flex_col()
        .gap(px(4.))
        .child(fact("Size", format::size(node.size), theme))
        .child(fact("Share of its folder", format::percent(node.size, folder.size), theme))
        .child(fact("Type", type_text(node), theme));
    card(theme)
        .flex()
        .flex_none()
        .flex_col()
        .gap(px(12.))
        .p(px(16.))
        .child(div().flex().flex_col().gap(px(4.)).child(title).child(path_line))
        .child(facts)
        .child(actions(node, theme, cx))
}

fn fact(name: &'static str, value: String, theme: &Theme) -> Div {
    div().flex().justify_between().gap(px(8.)).child(div().text_color(theme.muted).child(name)).child(value)
}

fn type_text(node: &Node) -> String {
    match node.kind {
        NodeKind::Folder => format!("Folder with {}", format::count(node.children.len(), "item")),
        NodeKind::File => "File".to_string(),
        NodeKind::ExtraHardLink => "Hard link, counted elsewhere".to_string(),
    }
}

fn actions(node: &Node, theme: &Theme, cx: &Context<AtlasView>) -> Div {
    let open = Button {
        id: "open",
        kind: ButtonKind::Secondary,
        icon: Icon::FolderOpen,
        label: Some("Open"),
        tip: Tip::new("Show what is inside").with_shortcut("Enter".to_string()),
        availability: Availability::Enabled,
    };
    div()
        .flex()
        .gap(px(8.))
        .when(node.kind == NodeKind::Folder, |row| {
            row.child(open.draw(theme, on_click(Command::Open, cx)).flex_1())
        })
        .child(reveal_button().draw(theme, on_click(Command::Reveal, cx)).flex_1())
}

fn reveal_button() -> Button {
    Button {
        id: "reveal",
        kind: ButtonKind::Secondary,
        icon: Icon::FolderSearch,
        label: Some(reveal::LABEL),
        tip: Tip::new("Show it in the file manager").with_shortcut(shortcut_label("Shift+R")),
        availability: Availability::Enabled,
    }
}
