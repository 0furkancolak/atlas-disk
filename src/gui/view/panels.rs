//! The panel beside the chart: buttons that choose a list, and the list.

use std::ops::Range;
use std::path::MAIN_SEPARATOR_STR;

use gpui::{
    AnyElement, Context, Div, FontWeight, Hsla, Role, Stateful, Window, div, prelude::*, px, relative,
    uniform_list,
};

use super::space::{PANEL_WIDTH, Space};
use super::{AtlasView, on_click};
use crate::browser::Browser;
use crate::cleanup::{Safety, Suggestion};
use crate::compare::Change;
use crate::date;
use crate::format;
use crate::gui::duplicate_search::{DuplicateSearch, Row};
use crate::gui::icons::{Icon, spinner};
use crate::gui::insights::CleanupRow;
use crate::gui::keys::{Command, TRASH_LABEL, shortcut_label};
use crate::gui::palette::type_color;
use crate::gui::panel::Panel;
use crate::gui::theme::Theme;
use crate::gui::widgets::{
    Availability, BAR_HEIGHT, Button, ButtonKind, ICON_SIZE, ROW_HEIGHT, SMALL_SIZE, Tip, empty_state, swatch,
};
use crate::insight::TypeTotal;
use crate::tree::{Node, NodeId, NodeKind, ROOT};

pub(super) const STATE_ICON_SIZE: gpui::Pixels = px(24.);
/// Enough for the longest size with a sign.
const VALUE_WIDTH: gpui::Pixels = px(76.);

/// What a row says, whatever list it is in.
struct RowText {
    mark: Mark,
    title: String,
    /// Stands after the title. Not needed if the list is about nothing else.
    note: Option<String>,
    value: String,
    share: Option<Share>,
}

/// What a row starts with.
enum Mark {
    Icon(Icon),
    Problem(Icon),
    Color(Hsla),
}

/// How much of the whole something takes up, and its colour in the chart.
struct Share {
    part: f32,
    color: Hsla,
}

impl AtlasView {
    pub(super) fn panel(&self, space: &Space, theme: &Theme, cx: &Context<Self>) -> Div {
        let frame = div()
            .h_full()
            .flex()
            .flex_col()
            .when(space.is_narrow, Styled::w_full)
            .when(!space.is_narrow, |panel| {
                panel.w(PANEL_WIDTH).flex_none().border_r_1().border_color(theme.border)
            })
            .child(self.panel_buttons(theme, cx));
        let Some(matches) = self.model.matches() else {
            let panel = self.model.panel().unwrap_or(Panel::Contents);
            let content = match panel {
                Panel::Filter => self.filter_panel(theme, cx).into_any_element(),
                _ => self.list(panel, theme, cx),
            };
            return frame.child(header(panel.title(), self.panel_note(panel), theme)).child(content);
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

    /// One button for each list. An active filter is marked, because it changes all of them.
    fn panel_buttons(&self, theme: &Theme, cx: &Context<Self>) -> Div {
        let buttons = Panel::ALL.into_iter().enumerate().map(|(position, panel)| {
            let is_open = self.model.panel() == Some(panel) && self.model.matches().is_none();
            let is_in_use = panel == Panel::Filter && self.model.filter().is_active();
            let button = Button {
                id: panel.title(),
                kind: if is_open { ButtonKind::Chosen } else { ButtonKind::Quiet },
                icon: icon_of_panel(panel),
                label: None,
                tip: Tip::new(panel.title()).with_shortcut((position + 1).to_string()),
                availability: Availability::Enabled,
            };
            let mark = div().absolute().top(px(4.)).right(px(4.)).size(px(4.)).bg(theme.accent);
            div()
                .relative()
                .child(button.draw(theme, on_click(Command::TogglePanel(panel), cx)))
                .when(is_in_use, |frame| frame.child(mark))
        });
        div()
            .flex_none()
            .h(BAR_HEIGHT)
            .px(px(8.))
            .flex()
            .items_center()
            .justify_between()
            .border_b_1()
            .border_color(theme.border)
            .bg(theme.window)
            .children(buttons)
    }

    fn panel_note(&self, panel: Panel) -> String {
        match (panel, self.model.earlier(), &self.model.duplicates) {
            (Panel::Changes, Some(earlier), _) => format!("Since {}.", date::day(earlier.saved_at)),
            (Panel::Duplicates, _, DuplicateSearch::Done(found)) => {
                let groups = format::count(found.groups, "group");
                format!("{} in extra copies, {groups}.", format::size(found.extra_bytes))
            }
            _ => panel.explanation().to_string(),
        }
    }

    /// Nothing for entries that must stay.
    fn tick_box(&self, position: usize, theme: &Theme, cx: &Context<Self>) -> Option<AnyElement> {
        let suggestion = self.model.suggestion_at(position)?;
        if suggestion.safety == Safety::Keep {
            return None;
        }
        let is_ticked = self.model.is_marked(suggestion.entry);
        let (icon, color) =
            if is_ticked { (Icon::Ticked, theme.accent) } else { (Icon::Unticked, theme.muted) };
        let tick_box = div()
            .id(("tick", position))
            .role(Role::CheckBox)
            .aria_label("Choose for the trash")
            .aria_toggled(is_ticked.into())
            .flex_none()
            .child(icon.draw(ICON_SIZE, color))
            .on_click(cx.listener(move |view, _, window, cx| {
                view.focus.focus(window, cx);
                view.model.toggle_mark(position);
                // The row would select its entry as well.
                cx.stop_propagation();
                cx.notify();
            }));
        Some(tick_box.into_any_element())
    }

    fn cleanup_actions(&self, theme: &Theme, cx: &Context<Self>) -> Div {
        let (entries, bytes) = self.model.marked_total();
        let text = match entries {
            0 => "Nothing ticked".to_string(),
            _ => format!("{} ticked, {}", format::entries(entries), format::size(bytes)),
        };
        let all = Button {
            id: "mark-all-safe",
            kind: ButtonKind::Quiet,
            icon: Icon::Ticked,
            label: Some("Tick all safe"),
            tip: Tip::new("Tick everything in the first group, or take the ticks away"),
            availability: Availability::Enabled,
        };
        let trash = Button {
            id: "trash-ticked",
            kind: ButtonKind::Primary,
            icon: Icon::Trash,
            label: Some(TRASH_LABEL),
            tip: Tip::new("Asks before anything is moved")
                .with_shortcut(shortcut_label(&Command::MoveToTrash)),
            availability: Availability::when(entries > 0),
        };
        let buttons = div()
            .flex()
            .justify_between()
            .child(all.draw(theme, on_click(Command::MarkAllSafe, cx)))
            .child(trash.draw(theme, on_click(Command::MoveToTrash, cx)));
        div()
            .flex_none()
            .p(px(8.))
            .flex()
            .flex_col()
            .gap(px(8.))
            .border_t_1()
            .border_color(theme.border)
            .child(div().px(px(4.)).text_size(SMALL_SIZE).text_color(theme.muted).child(text))
            .child(buttons)
    }

    fn rows(&self, cx: &Context<Self>) -> AnyElement {
        uniform_list("rows", self.model.row_count(), cx.processor(Self::list_rows))
            .track_scroll(&self.list_scroll)
            .flex_1()
            .min_h_0()
            .into_any_element()
    }

    fn list(&self, panel: Panel, theme: &Theme, cx: &Context<Self>) -> AnyElement {
        if self.model.row_count() == 0 {
            return self.empty_list(panel, theme, cx);
        }
        let list = div().flex_1().min_h_0().flex().flex_col().child(self.rows(cx));
        let stop = Button {
            id: "stop-comparing",
            kind: ButtonKind::Quiet,
            icon: Icon::Close,
            label: Some("Stop comparing"),
            tip: Tip::new("Forget the earlier scan"),
            availability: Availability::Enabled,
        };
        if panel == Panel::Cleanup {
            return list.child(self.cleanup_actions(theme, cx)).into_any_element();
        }
        if panel == Panel::Changes {
            let button = stop.draw(theme, on_click(Command::StopComparing, cx));
            return list.child(div().p(px(8.)).flex().flex_col().child(button)).into_any_element();
        }
        list.into_any_element()
    }

    fn empty_list(&self, panel: Panel, theme: &Theme, cx: &Context<Self>) -> AnyElement {
        match panel {
            Panel::Duplicates => self.duplicates_state(theme, cx),
            Panel::Changes => self.changes_state(theme, cx),
            Panel::Cleanup => {
                let text = "Nothing here is known to be left over or created again by a program.";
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
                let stop = button("Stop", Icon::Close, ButtonKind::Quiet)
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
            tip: Tip::new("Compare with a saved scan")
                .with_shortcut(shortcut_label(&Command::CompareWithScan)),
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
        let (text, tip) = match (self.row_without_node(position), node) {
            (Some(text), _) => (text, None),
            (None, Some(node)) => {
                let path = format::clean_name(browser.report().tree.path(node).as_os_str());
                let suggestion = self.model.suggestion_at(position);
                let reason = suggestion.map(|suggestion| suggestion.reason);
                let tip = reason.map_or(path.clone(), |reason| format!("{path}: {reason}"));
                (self.node_row(browser, node, suggestion), Some(tip))
            }
            (None, None) => return None,
        };
        let is_selected = position == self.model.selected_row() && node.is_some();
        let row = draw_row(position, text, self.tick_box(position, theme, cx), theme)
            .aria_selected(is_selected)
            .when(is_selected, |row| row.bg(theme.hover))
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
    fn row_without_node(&self, position: usize) -> Option<RowText> {
        if self.model.matches().is_some() {
            return None;
        }
        match self.model.panel()? {
            Panel::Types => Some(self.type_row(self.model.insights()?.types.get(position)?)),
            Panel::Changes => Some(change_row(self.model.changes()?.get(position)?)),
            Panel::Duplicates => match self.model.duplicates.rows().get(position)? {
                Row::File(_) => None,
                Row::Heading { copies, extra_bytes } => Some(RowText {
                    mark: Mark::Icon(Icon::Copies),
                    title: format!("{copies} equal files"),
                    note: Some("extra space".to_string()),
                    value: format::size(*extra_bytes),
                    share: None,
                }),
            },
            Panel::Cleanup => match *self.model.insights()?.cleanup.get(position)? {
                CleanupRow::Entry(_) => None,
                CleanupRow::Heading { safety, entries, bytes } => Some(RowText {
                    mark: match safety {
                        Safety::Safe => Mark::Icon(Icon::Done),
                        Safety::LookFirst => Mark::Icon(Icon::Search),
                        Safety::Keep => Mark::Problem(Icon::Alert),
                    },
                    title: safety.title().to_string(),
                    note: Some(format::entries(entries)),
                    value: format::size(bytes),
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
        let color = type_color(total.file_type);
        RowText {
            mark: if is_chosen { Mark::Icon(Icon::Done) } else { Mark::Color(color) },
            title: total.file_type.label().to_string(),
            note: Some(format::count(total.files, "file")),
            value: format::size(total.bytes),
            share: Some(Share { part: share_of(total.bytes, whole), color }),
        }
    }

    /// Shows only the files of a type, or all of them again.
    fn type_command(&self, position: usize) -> Option<Command> {
        let clicked = self.model.insights()?.types.get(position)?.file_type;
        let mut filter = self.model.filter();
        filter.file_type = (filter.file_type != Some(clicked)).then_some(clicked);
        Some(Command::SetFilter(filter))
    }

    fn node_row(&self, browser: &Browser, id: NodeId, suggestion: Option<Suggestion>) -> RowText {
        let node = browser.node(id);
        let row = |note, share| RowText {
            mark: Mark::Icon(icon_of(node)),
            title: format::clean_name(&node.name),
            note,
            value: format::size(node.size),
            share,
        };
        let panel = self.model.panel().filter(|_| self.model.matches().is_none());
        match panel {
            Some(Panel::Contents) => {
                let is_extra = node.kind == NodeKind::ExtraHardLink;
                let note = is_extra.then(|| "hard link, counted elsewhere".to_string());
                let traits = self.model.insights().and_then(|insights| insights.traits(id));
                let color = self.color_mode.color(traits, 0, date::now());
                let part = share_of(node.size, browser.node(browser.folder()).size);
                row(note, (!is_extra).then_some(Share { part, color }))
            }
            // Many safe entries have the same name, so the project they are in matters more.
            Some(Panel::Cleanup) => match suggestion {
                Some(Suggestion { safety: Safety::LookFirst | Safety::Keep, reason, .. }) => {
                    row(Some(reason.to_string()), None)
                }
                _ => row(Some(folder_text(browser, node)), None),
            },
            Some(Panel::OldFiles) => row(Some(date::day(node.modified)), None),
            _ => row(Some(folder_text(browser, node)), None),
        }
    }
}

pub(super) fn icon_of_panel(panel: Panel) -> Icon {
    match panel {
        Panel::Contents => Icon::List,
        Panel::Files => Icon::File,
        Panel::OldFiles => Icon::Old,
        Panel::Types => Icon::Types,
        Panel::Cleanup => Icon::Cleanup,
        Panel::Duplicates => Icon::Copies,
        Panel::Changes => Icon::Changes,
        Panel::Filter => Icon::Filter,
    }
}

fn header(title: &'static str, note: String, theme: &Theme) -> Div {
    div()
        .flex_none()
        .px(px(12.))
        .py(px(8.))
        .flex()
        .flex_col()
        .child(div().font_weight(FontWeight::SEMIBOLD).child(title))
        .child(div().text_size(SMALL_SIZE).text_color(theme.muted).child(note))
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

fn change_row(change: &Change) -> RowText {
    let has_grown = change.grown_by() > 0;
    let note = match (change.before, change.after) {
        (0, _) => "new".to_string(),
        (before, _) if change.node.is_none() => format!("gone, was {}", format::size(before)),
        (before, after) => format!("{} to {}", format::size(before), format::size(after)),
    };
    RowText {
        mark: if has_grown { Mark::Problem(Icon::Grown) } else { Mark::Icon(Icon::Shrunk) },
        title: format::clean_name(change.path.file_name().unwrap_or(change.path.as_os_str())),
        note: Some(note),
        value: format::difference(change.grown_by()),
        share: None,
    }
}

fn share_of(part: u64, whole: u64) -> f32 {
    if whole == 0 { 0. } else { part as f32 / whole as f32 }
}

/// The folder that an entry is in, seen from the scanned one.
fn folder_text(browser: &Browser, node: &Node) -> String {
    let parent = node.parent.unwrap_or(ROOT);
    let names = browser.report().tree.lineage(parent).into_iter().skip(1);
    let names: Vec<String> = names.map(|id| format::clean_name(&browser.node(id).name)).collect();
    if names.is_empty() { "in the scanned folder".to_string() } else { names.join(MAIN_SEPARATOR_STR) }
}

pub(super) fn icon_of(node: &Node) -> Icon {
    match node.kind {
        NodeKind::Folder => Icon::Folder,
        NodeKind::File => Icon::File,
        NodeKind::ExtraHardLink => Icon::Link,
    }
}

fn draw_row(position: usize, text: RowText, tick_box: Option<AnyElement>, theme: &Theme) -> Stateful<Div> {
    let hover = theme.hover;
    let mark = match text.mark {
        Mark::Icon(icon) => icon.draw(ICON_SIZE, theme.muted).into_any_element(),
        Mark::Problem(icon) => icon.draw(ICON_SIZE, theme.warning).into_any_element(),
        Mark::Color(color) => {
            let frame = div().size(ICON_SIZE).flex_none().flex().items_center().justify_center();
            frame.child(swatch(color)).into_any_element()
        }
    };
    let title = div().min_w_0().truncate().child(text.title.clone());
    let note = |note| {
        div().flex_1().min_w(px(64.)).truncate().text_size(SMALL_SIZE).text_color(theme.muted).child(note)
    };
    div()
        .id(("row", position))
        .role(Role::ListItem)
        .aria_label(format!("{}, {}", text.title, text.value))
        .flex()
        .items_center()
        .w_full()
        .h(ROW_HEIGHT)
        .px(px(12.))
        .gap(px(8.))
        .cursor_pointer()
        .hover(move |style| style.bg(hover))
        .child(tick_box.unwrap_or(mark))
        .child(title)
        .map(|row| match text.note {
            Some(text) => row.child(note(text)),
            None => row.child(div().flex_1()),
        })
        .children(text.share.map(|share| share_bar(&share, theme)))
        .child(div().flex_none().w(VALUE_WIDTH).text_right().whitespace_nowrap().child(text.value))
}

fn share_bar(share: &Share, theme: &Theme) -> Div {
    let filled = div().h_full().w(relative(share.part.clamp(0., 1.))).bg(share.color);
    div().w(px(64.)).h(px(4.)).flex_none().bg(theme.border).child(filled)
}
