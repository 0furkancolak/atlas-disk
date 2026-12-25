//! The panel beside the chart with one of the lists.

use std::ops::Range;

use gpui::{AnyElement, Context, Div, Hsla, Stateful, Window, div, prelude::*, px, relative, uniform_list};

use super::space::{PANEL_WIDTH, Space};
use super::{AtlasView, on_click};
use crate::browser::Browser;
use crate::compare::Change;
use crate::date;
use crate::format;
use crate::gui::duplicate_search::{DuplicateSearch, Row};
use crate::gui::icons::{Icon, spinner};
use crate::gui::keys::{Command, shortcut_label};
use crate::gui::palette::type_color;
use crate::gui::panel::Panel;
use crate::gui::theme::Theme;
use crate::gui::widgets::{
    Availability, Button, ButtonKind, ICON_SIZE, SMALL_SIZE, Tip, empty_state, floating, section_title,
};
use crate::insight::TypeTotal;
use crate::tree::{Node, NodeId, NodeKind, ROOT};

const ROW_HEIGHT: gpui::Pixels = px(44.);
const STATE_ICON_SIZE: gpui::Pixels = px(24.);

/// What a row says, whatever list it is in.
struct RowText {
    icon: Icon,
    icon_color: Hsla,
    title: String,
    /// The second line.
    note: String,
    value: String,
    share: Option<f32>,
}

impl AtlasView {
    pub(super) fn panel(&self, space: &Space, theme: &Theme, cx: &Context<Self>) -> Div {
        // Clicks and the mouse wheel must not reach the chart below.
        let frame = floating(theme)
            .occlude()
            .h_full()
            .when(!space.is_narrow(), |panel| panel.w(PANEL_WIDTH).flex_none())
            // Opaque, because the chart is right below it.
            .when(space.is_narrow(), |panel| panel.flex_1().min_w_0().bg(theme.surface))
            .flex()
            .flex_col();
        let Some(matches) = self.model.matches() else {
            let panel = self.model.panel().unwrap_or(Panel::Contents);
            let content = match panel {
                Panel::Filter => self.filter_panel(theme, cx).into_any_element(),
                _ => self.list(panel, theme, cx),
            };
            return frame.child(self.panel_header(panel, theme, cx)).child(content);
        };
        let note = match matches.total {
            total if matches.listed.len() < total => format!("{} largest of {total}", matches.listed.len()),
            total => format!("{total} found"),
        };
        frame.child(header("Matches", note, theme)).child(if matches.listed.is_empty() {
            state(Icon::Search, "No matches", "No file or folder has this in its name.", Vec::new(), theme)
        } else {
            self.rows(cx)
        })
    }

    fn panel_header(&self, panel: Panel, theme: &Theme, cx: &Context<Self>) -> Div {
        let note = match (panel, self.model.earlier(), &self.model.duplicates) {
            (Panel::Changes, Some(earlier), _) => format!("Since {}", date::day(earlier.saved_at)),
            (Panel::Duplicates, _, DuplicateSearch::Done(found)) => {
                let groups = format::count(found.groups, "group");
                format!("{} in extra copies, {groups}", format::size(found.extra_bytes))
            }
            (Panel::Cleanup, ..) => format!("{}. {}", self.cleanup_total(), panel.explanation()),
            _ => panel.explanation().to_string(),
        };
        let close = Button {
            id: "close-panel",
            kind: ButtonKind::Quiet,
            icon: Icon::Close,
            label: None,
            tip: Tip::new("Close this panel").with_shortcut("Esc".to_string()),
            availability: Availability::Enabled,
        };
        header(panel.title(), note, theme).child(close.draw(theme, on_click(Command::TogglePanel(panel), cx)))
    }

    fn cleanup_total(&self) -> String {
        let (Some(insights), Some(browser)) = (self.model.insights(), self.model.browser()) else {
            return String::new();
        };
        let sizes = insights.cleanup.iter().map(|suggestion| browser.node(suggestion.folder).size);
        format::size(sizes.fold(0, u64::saturating_add))
    }

    fn rows(&self, cx: &Context<Self>) -> AnyElement {
        uniform_list("rows", self.model.row_count(), cx.processor(Self::list_rows))
            .track_scroll(&self.list_scroll)
            .flex_1()
            .min_h_0()
            .px(px(8.))
            .pb(px(8.))
            .into_any_element()
    }

    fn list(&self, panel: Panel, theme: &Theme, cx: &Context<Self>) -> AnyElement {
        if self.model.row_count() == 0 {
            return self.empty_list(panel, theme, cx);
        }
        let list = div().flex_1().min_h_0().flex().flex_col().child(self.rows(cx));
        let stop = Button {
            id: "stop-comparing",
            kind: ButtonKind::Secondary,
            icon: Icon::Close,
            label: Some("Stop comparing"),
            tip: Tip::new("Forget the earlier scan"),
            availability: Availability::Enabled,
        };
        if panel == Panel::Changes {
            let button = stop.draw(theme, on_click(Command::StopComparing, cx));
            return list.child(div().p(px(8.)).flex().flex_col().child(button)).into_any_element();
        }
        list.into_any_element()
    }

    fn empty_list(&self, panel: Panel, theme: &Theme, cx: &Context<Self>) -> AnyElement {
        if self.model.browser().is_none() {
            return state(
                Icon::Water,
                "Nothing scanned yet",
                "The list follows the scan.",
                Vec::new(),
                theme,
            );
        }
        match panel {
            Panel::Duplicates => self.duplicates_state(theme, cx),
            Panel::Changes => self.changes_state(theme, cx),
            Panel::Cleanup => {
                let text = "No folder here is known to be created again by a program.";
                state(Icon::Cleanup, "Nothing found", text, Vec::new(), theme)
            }
            Panel::OldFiles => {
                let text = "Every file changed within the last year.";
                state(Icon::Old, "No old files", text, Vec::new(), theme)
            }
            _ => state(Icon::FolderOpen, "Nothing here", "There are no files to list.", Vec::new(), theme),
        }
    }

    fn duplicates_state(&self, theme: &Theme, cx: &Context<Self>) -> AnyElement {
        let button = |label, icon, kind| Button {
            id: "duplicates",
            kind,
            icon,
            label: Some(label),
            tip: Tip::new("Reads the contents of files that have the same size"),
            availability: Availability::Enabled,
        };
        match &self.model.duplicates {
            DuplicateSearch::NotStarted => {
                let find = button("Find copies", Icon::Copies, ButtonKind::Primary)
                    .draw(theme, on_click(Command::FindDuplicates, cx));
                let text = "This reads files that have the same size, which can take a while.";
                state(Icon::Copies, "Look for equal files", text, vec![find.into_any_element()], theme)
            }
            DuplicateSearch::Running(control) => {
                let stop = button("Stop", Icon::Close, ButtonKind::Secondary)
                    .draw(theme, on_click(Command::StopFindingDuplicates, cx));
                let text = format!("{} read", format::size(control.bytes_read()));
                let icon = spinner(STATE_ICON_SIZE, theme.accent);
                let content =
                    empty_state(icon, "Comparing files", text, vec![stop.into_any_element()], theme);
                content.flex_1().into_any_element()
            }
            DuplicateSearch::Done(found) => {
                let text = match found.unreadable {
                    0 => "No two files are equal.".to_string(),
                    count => format!("{} could not be read.", format::count(count, "file")),
                };
                state(Icon::Done, "No copies found", text, Vec::new(), theme)
            }
        }
    }

    fn changes_state(&self, theme: &Theme, cx: &Context<Self>) -> AnyElement {
        if self.model.changes().is_some() {
            let text = "All sizes are the same as in the earlier scan.";
            return state(Icon::Done, "Nothing changed", text, Vec::new(), theme);
        }
        let choose = Button {
            id: "compare",
            kind: ButtonKind::Primary,
            icon: Icon::OpenScan,
            label: Some("Choose a saved scan"),
            tip: Tip::new("Compare with a saved scan").with_shortcut(shortcut_label("D")),
            availability: Availability::Enabled,
        };
        let choose = choose.draw(theme, on_click(Command::CompareWithScan, cx)).into_any_element();
        let text = "Save a scan now, and compare with it later to see what grew.";
        state(Icon::Changes, "No earlier scan", text, vec![choose], theme)
    }

    fn list_rows(
        &mut self,
        range: Range<usize>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<Stateful<Div>> {
        let theme = self.theme(window);
        range.filter_map(|position| self.list_row(position, &theme, cx)).collect()
    }

    fn list_row(&self, position: usize, theme: &Theme, cx: &Context<Self>) -> Option<Stateful<Div>> {
        let browser = self.model.browser()?;
        let node = self.model.node_at(position);
        let (text, tip) = match (self.row_without_node(position, theme), node) {
            (Some(text), _) => (text, None),
            (None, Some(node)) => {
                let path = format::clean_name(browser.report().tree.path(node).as_os_str());
                (self.node_row(browser, node, position), Some(path))
            }
            (None, None) => return None,
        };
        let is_selected = position == self.model.selected_row() && node.is_some();
        let row = draw_row(position, text, theme)
            .when(is_selected, |row| row.bg(theme.accent.opacity(0.18)))
            .when_some(tip, |row, tip| row.tooltip(Tip::new(tip).show(theme)));
        if self.model.panel() == Some(Panel::Types) && self.model.matches().is_none() {
            let command = self.type_command(position)?;
            return Some(row.on_click(on_click(command, cx)));
        }
        Some(row.on_click(cx.listener(move |view, event, window, cx| {
            view.focus.focus(window, cx);
            view.on_row_click(position, event, cx);
        })))
    }

    /// Rows about a type, about a group of copies, or about something that is gone.
    fn row_without_node(&self, position: usize, theme: &Theme) -> Option<RowText> {
        if self.model.matches().is_some() {
            return None;
        }
        match self.model.panel()? {
            Panel::Types => Some(self.type_row(self.model.insights()?.types.get(position)?)),
            Panel::Changes => Some(change_row(self.model.changes()?.get(position)?, theme)),
            Panel::Duplicates => match self.model.duplicates.rows().get(position)? {
                Row::File(_) => None,
                Row::Heading { copies, extra_bytes } => Some(RowText {
                    icon: Icon::Copies,
                    icon_color: theme.accent,
                    title: format!("{copies} equal files"),
                    note: "Extra space of the copies".to_string(),
                    value: format::size(*extra_bytes),
                    share: None,
                }),
            },
            _ => None,
        }
    }

    fn type_row(&self, total: &TypeTotal) -> RowText {
        let types = self.model.insights().map_or(&[][..], |insights| &insights.types);
        let whole = types.iter().fold(0_u64, |sum, total| sum.saturating_add(total.bytes));
        let is_chosen = self.model.filter().file_type == Some(total.file_type);
        RowText {
            icon: if is_chosen { Icon::Done } else { Icon::Rings },
            icon_color: type_color(total.file_type),
            title: total.file_type.label().to_string(),
            note: format::count(total.files, "file"),
            value: format::size(total.bytes),
            share: Some(share_of(total.bytes, whole)),
        }
    }

    /// Shows only the files of a type, or all of them again.
    fn type_command(&self, position: usize) -> Option<Command> {
        let clicked = self.model.insights()?.types.get(position)?.file_type;
        let mut filter = self.model.filter();
        filter.file_type = (filter.file_type != Some(clicked)).then_some(clicked);
        Some(Command::SetFilter(filter))
    }

    fn node_row(&self, browser: &Browser, id: NodeId, position: usize) -> RowText {
        let node = browser.node(id);
        let is_contents =
            self.model.matches().is_none() && matches!(self.model.panel(), None | Some(Panel::Contents));
        let traits = self.model.insights().and_then(|insights| insights.traits(id));
        let note = match self.model.panel() {
            _ if self.model.matches().is_some() => folder_text(browser, node),
            Some(Panel::OldFiles) => format!("Changed {}", date::day(node.modified)),
            Some(Panel::Cleanup) => {
                let suggestions = self.model.insights().map_or(&[][..], |insights| &insights.cleanup);
                suggestions.get(position).map(|suggestion| suggestion.reason.to_string()).unwrap_or_default()
            }
            None | Some(Panel::Contents) => kind_text(node),
            _ => folder_text(browser, node),
        };
        let whole = browser.node(if is_contents { browser.folder() } else { ROOT }).size;
        RowText {
            icon: icon_of(node),
            icon_color: self.color_mode.color(traits, 0, date::now()),
            title: format::clean_name(&node.name),
            note,
            value: format::size(node.size),
            share: Some(share_of(node.size, whole)),
        }
    }
}

fn header(title: &'static str, note: String, theme: &Theme) -> Div {
    let texts = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .child(section_title(title))
        .child(div().text_size(SMALL_SIZE).text_color(theme.muted).child(note));
    div().flex().flex_none().gap(px(8.)).pl(px(16.)).pr(px(8.)).pt(px(12.)).pb(px(8.)).child(texts)
}

fn state(
    icon: Icon,
    title: &'static str,
    text: impl Into<gpui::SharedString>,
    actions: Vec<AnyElement>,
    theme: &Theme,
) -> AnyElement {
    let icon = icon.draw(STATE_ICON_SIZE, theme.muted);
    empty_state(icon, title, text, actions, theme).flex_1().into_any_element()
}

fn change_row(change: &Change, theme: &Theme) -> RowText {
    let has_grown = change.grown_by() > 0;
    let note = match (change.before, change.after) {
        (0, _) => "New".to_string(),
        (before, _) if change.node.is_none() => format!("Gone, was {}", format::size(before)),
        (before, after) => format!("{} to {}", format::size(before), format::size(after)),
    };
    RowText {
        icon: if has_grown { Icon::Grown } else { Icon::Shrunk },
        icon_color: if has_grown { theme.warning } else { theme.accent },
        title: format::clean_name(change.path.file_name().unwrap_or(change.path.as_os_str())),
        note,
        value: format::difference(change.grown_by()),
        share: None,
    }
}

fn share_of(part: u64, whole: u64) -> f32 {
    if whole == 0 { 0. } else { part as f32 / whole as f32 }
}

fn kind_text(node: &Node) -> String {
    match node.kind {
        NodeKind::Folder => format::count(node.children.len(), "item"),
        NodeKind::File => format!("Changed {}", date::day(node.modified)),
        NodeKind::ExtraHardLink => "Hard link, counted elsewhere".to_string(),
    }
}

/// The folder that an entry is in, seen from the scanned one.
fn folder_text(browser: &Browser, node: &Node) -> String {
    let parent = node.parent.unwrap_or(ROOT);
    let names = browser.report().tree.lineage(parent).into_iter().skip(1);
    let names: Vec<String> = names.map(|id| format::clean_name(&browser.node(id).name)).collect();
    if names.is_empty() { "In the scanned folder".to_string() } else { names.join("/") }
}

pub(super) fn icon_of(node: &Node) -> Icon {
    match node.kind {
        NodeKind::Folder => Icon::Folder,
        NodeKind::File => Icon::File,
        NodeKind::ExtraHardLink => Icon::Link,
    }
}

fn draw_row(position: usize, text: RowText, theme: &Theme) -> Stateful<Div> {
    let hover = theme.background;
    let note = div().flex_1().min_w_0().truncate().child(text.note);
    let first_line = div()
        .flex()
        .gap(px(8.))
        .child(div().flex_1().min_w_0().truncate().child(text.title))
        .child(div().flex_none().child(text.value));
    let second_line = div()
        .flex()
        .items_center()
        .gap(px(8.))
        .text_size(SMALL_SIZE)
        .text_color(theme.muted)
        .child(note)
        .children(text.share.map(|share| share_bar(share, text.icon_color, theme)));
    div()
        .id(("row", position))
        .flex()
        .items_center()
        .w_full()
        .h(ROW_HEIGHT)
        .px(px(8.))
        .gap(px(12.))
        .rounded(px(8.))
        .cursor_pointer()
        .hover(move |style| style.bg(hover))
        .child(text.icon.draw(ICON_SIZE, text.icon_color))
        .child(div().flex_1().min_w_0().flex().flex_col().child(first_line).child(second_line))
}

fn share_bar(share: f32, color: Hsla, theme: &Theme) -> Div {
    let filled = div().h_full().w(relative(share.clamp(0., 1.))).rounded_full().bg(color);
    div().w(px(64.)).h(px(4.)).flex_none().rounded_full().bg(theme.border).child(filled)
}
