//! The contents of the window and what happens on clicks and keys.

mod chart_area;
mod details;
mod dialogs;
mod disks;
mod empty;
mod filter_panel;
mod jobs;
mod menu;
mod panels;
mod space;
mod status;
mod toolbar;
mod trash;

use gpui::{
    App, ClickEvent, Context, Entity, FocusHandle, KeyDownEvent, MouseDownEvent, MouseExitEvent,
    MouseMoveEvent, ScrollStrategy, Task, UniformListScrollHandle, Window, div, prelude::*,
};

use super::Content;
use super::chart::{self, Chart, Shape};
use super::fonts::Fonts;
use super::keys::{self, Command, InputMode, Run};
use super::model::Model;
use super::palette::ColorMode;
use super::panel::Panel;
use super::theme::{Theme, ThemeChoice};
use super::update_bar::{ChangeUpdateChecks, Look, LookForUpdate, UpdateBar};
use super::widgets::BODY_SIZE;
use crate::disks::Disk;
use crate::snapshot::Snapshot;
use crate::source::{Session, Source};
use crate::tree::{NodeId, NodeKind};
use space::Space;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Menu {
    Open,
    Closed,
}

pub struct AtlasView {
    model: Model,
    theme_choice: ThemeChoice,
    fonts: Fonts,
    shape: Shape,
    color_mode: ColorMode,
    chart: Chart,
    list_scroll: UniformListScrollHandle,
    menu: Menu,
    /// Connected now.
    disks: Vec<Disk>,
    focus: FocusHandle,
    /// Replacing it drops the search for an earlier text.
    search_task: Option<Task<()>>,
    updates: Entity<UpdateBar>,
}

impl AtlasView {
    pub fn new(
        content: Content,
        earlier: Option<Snapshot>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let focus = cx.focus_handle();
        focus.focus(window, cx);
        // The colours follow the system.
        cx.observe_window_appearance(window, |_, _, cx| cx.notify()).detach();

        let (target, filter) = match &content {
            Content::Scan(session) => (Some(session.target.clone()), session.filter),
            Content::NotChosen(filter) => (None, *filter),
        };
        let mut model = Model::new(target, filter);
        if let Some(earlier) = earlier {
            model.compare_with(earlier);
        }
        let theme_choice = ThemeChoice::default();
        let fonts = Fonts::choose(&cx.text_system().all_font_names());
        let look = look(&Theme::new(theme_choice, window.appearance(), fonts));
        let updates = cx.new(|cx| UpdateBar::new(look, focus.clone(), cx));
        let mut view = Self {
            model,
            theme_choice,
            fonts,
            shape: Shape::default(),
            color_mode: ColorMode::default(),
            chart: Chart::default(),
            list_scroll: UniformListScrollHandle::new(),
            menu: Menu::Closed,
            disks: Vec::new(),
            focus,
            search_task: None,
            updates,
        };
        // In a narrow window the list would hide the chart.
        if view.model.panel().is_none() && !view.space(window).is_narrow {
            view.model.open_panel(Panel::Contents);
        }
        match content {
            Content::Scan(Session { target, source: Source::Running(scan), .. }) => {
                let started = view.model.watch(target, scan);
                view.wait_for(started, cx);
            }
            Content::Scan(Session { source: Source::Saved(saved), .. }) => view.show_saved(*saved, cx),
            Content::NotChosen(_) => {}
        }
        view.watch_disks(cx);
        view
    }

    /// Draws again and keeps the selected row visible.
    fn after_change(&mut self, cx: &mut Context<Self>) {
        self.list_scroll.scroll_to_item(self.model.selected_row(), ScrollStrategy::Nearest);
        cx.notify();
    }

    fn theme(&self, window: &Window) -> Theme {
        Theme::new(self.theme_choice, window.appearance(), self.fonts)
    }

    fn on_key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let key = event.keystroke.key.as_str();
        if key == "tab" {
            if event.keystroke.modifiers.shift {
                window.focus_prev(cx)
            } else {
                window.focus_next(cx)
            }
            cx.stop_propagation();
            return;
        }
        if matches!(key, "enter" | "space") && !self.focus.is_focused(window) {
            // Presses the button that has the focus.
            return;
        }
        if let Some(command) = keys::command_for(&event.keystroke, self.model.input_mode()) {
            self.focus.focus(window, cx);
            self.run(command, window, cx);
            cx.stop_propagation();
        }
    }

    fn on_run(&mut self, Run(command): &Run, window: &mut Window, cx: &mut Context<Self>) {
        self.focus.focus(window, cx);
        self.run(command.clone(), window, cx);
    }

    fn run(&mut self, command: Command, window: &mut Window, cx: &mut Context<Self>) {
        if command.needs_result() && self.model.browser().is_none() {
            return;
        }
        let menu = std::mem::replace(&mut self.menu, Menu::Closed);
        match command {
            Command::ToggleMenu if menu == Menu::Closed => self.menu = Menu::Open,
            Command::ToggleMenu => {}
            Command::Cancel if menu == Menu::Open => {}
            Command::Select(movement) => self.model.select(movement),
            Command::Open => self.model.open_selected(),
            Command::Leave => self.model.leave_folder(),
            Command::Rescan => {
                let started = self.model.rescan();
                self.wait_for_started(started, cx);
            }
            Command::ScanHome => self.scan_home(cx),
            Command::ScanDisk(disk) => {
                let started = self.model.scan_folder(disk);
                self.wait_for_started(started, cx);
            }
            Command::ChooseFolder => self.choose_folder(cx),
            Command::OpenScan => self.open_scan(cx),
            Command::SaveScan => self.save_scan(cx),
            Command::CompareWithScan => self.choose_earlier_scan(cx),
            Command::StopComparing => self.model.stop_comparing(),
            Command::ExportCsv => self.export_csv(cx),
            Command::Reveal => self.reveal_selected(cx),
            Command::ToggleMark => self.model.toggle_mark(self.model.selected_row()),
            Command::MarkAllSafe => self.model.mark_all_safe(),
            Command::MoveToTrash => self.ask_before_trash(window, cx),
            Command::TogglePanel(panel) => self.model.toggle_panel(panel),
            Command::ToggleShape => self.shape = self.shape.next(),
            Command::NextColorMode => self.color_mode = self.color_mode.next(),
            Command::ChangeTheme => self.theme_choice = self.theme_choice.next(),
            Command::LookForUpdate => window.dispatch_action(Box::new(LookForUpdate), cx),
            Command::ChangeUpdateChecks => window.dispatch_action(Box::new(ChangeUpdateChecks), cx),
            Command::SetFilter(filter) => {
                if self.model.set_filter(filter) {
                    self.prepare_again(cx);
                }
            }
            Command::FindDuplicates => self.find_duplicates(cx),
            Command::StopFindingDuplicates => self.model.duplicates.reset(),
            Command::DismissNotice => self.model.notice = None,
            Command::StartSearch => self.model.start_search(),
            Command::Cancel => self.cancel(),
            Command::CancelScan => self.model.cancel_scan(),
            Command::Type(text) => self.type_text(&text, cx),
            Command::DeleteCharacter => {
                self.model.delete_character();
                self.search_again(cx);
            }
            Command::Paste => {
                let pasted = cx.read_from_clipboard().and_then(|item| item.text());
                self.type_text(&pasted.unwrap_or_default(), cx);
            }
        }
        self.after_change(cx);
    }

    fn cancel(&mut self) {
        if self.model.input_mode() == InputMode::Search {
            self.model.end_search();
        } else if self.model.progress().is_some() {
            self.model.cancel_scan();
        } else {
            self.model.close_panel();
        }
    }

    fn type_text(&mut self, text: &str, cx: &mut Context<Self>) {
        self.model.type_text(text);
        self.search_again(cx);
    }

    fn on_chart_move(&mut self, event: &MouseMoveEvent, _: &mut Window, cx: &mut Context<Self>) {
        let hovered = match self.chart.target_at(event.position) {
            Some(chart::Target::Entry(node)) => Some(node),
            Some(chart::Target::Center) | None => None,
        };
        self.set_hovered(hovered, cx);
    }

    fn on_chart_exit(&mut self, _: &MouseExitEvent, _: &mut Window, cx: &mut Context<Self>) {
        self.set_hovered(None, cx);
    }

    fn set_hovered(&mut self, node: Option<NodeId>, cx: &mut Context<Self>) {
        if self.model.hovered != node {
            self.model.hovered = node;
            cx.notify();
        }
    }

    /// Opens the folder under the mouse. A file is selected in its own folder.
    /// The middle of the rings goes back to the parent.
    fn on_chart_click(&mut self, event: &MouseDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        self.focus.focus(window, cx);
        let (Some(target), Some(browser)) = (self.chart.target_at(event.position), self.model.browser())
        else {
            return;
        };
        match target {
            chart::Target::Center => self.model.leave_folder(),
            chart::Target::Entry(node) if browser.node(node).kind == NodeKind::Folder => {
                self.model.open_folder(node);
            }
            chart::Target::Entry(node) => self.model.show(node),
        }
        self.model.hovered = None;
        self.after_change(cx);
    }

    fn on_row_click(&mut self, row: usize, event: &ClickEvent, cx: &mut Context<Self>) {
        self.model.select_row(row);
        if event.click_count() > 1 {
            self.model.open_selected();
        } else if let Some(node) = self.model.selected_node() {
            self.model.locate(node);
        }
        self.after_change(cx);
    }

    fn open_folder(&mut self, folder: NodeId, cx: &mut Context<Self>) {
        self.model.open_folder(folder);
        self.after_change(cx);
    }
}

/// The colours for the bar about updates.
fn look(theme: &Theme) -> Look {
    Look {
        background: theme.window,
        border: theme.border,
        text: theme.text,
        accent: theme.accent,
        accent_text: theme.accent_text,
        hover: theme.hover,
    }
}

/// Runs a command when a button is clicked.
fn on_click(
    command: Command,
    cx: &Context<AtlasView>,
) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
    cx.listener(move |view, event: &ClickEvent, window, cx| {
        // After a click with the mouse the keys go on moving in the list.
        if !event.is_keyboard() {
            view.focus.focus(window, cx);
        }
        view.run(command.clone(), window, cx);
    })
}

impl Render for AtlasView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = self.theme(window);
        self.updates.update(cx, |bar, _| bar.set_look(look(&theme)));
        let space = self.space(window);
        let content = match self.model.browser() {
            None => self.waiting(window.viewport_size().height, &theme, cx),
            Some(browser) => div()
                .flex()
                .when(self.shows_panel(), |row| row.child(self.panel(&space, &theme, cx)))
                .when(!space.is_narrow || !self.shows_panel(), |row| {
                    row.child(self.chart_area(browser, &space, &theme, cx))
                }),
        };
        div()
            .track_focus(&self.focus)
            .on_action(cx.listener(Self::on_run))
            .on_key_down(cx.listener(Self::on_key))
            .size_full()
            .flex()
            .flex_col()
            .overflow_hidden()
            .bg(theme.panel)
            .font_family(theme.fonts.text)
            .text_color(theme.text)
            .text_size(BODY_SIZE)
            .child(self.toolbar(&space, &theme, window, cx))
            .child(content.flex_1().min_h_0().w_full())
            .child(self.updates.clone())
            .children(self.model.browser().map(|browser| self.status_bar(browser, &theme, cx)))
            .children(self.menu(&theme, cx))
    }
}

impl AtlasView {
    fn space(&self, window: &Window) -> Space {
        Space::new(window.viewport_size(), self.shows_panel())
    }

    /// Matches of a search need the panel, whether it was open or not.
    fn shows_panel(&self) -> bool {
        self.model.panel().is_some() || self.model.matches().is_some()
    }
}
