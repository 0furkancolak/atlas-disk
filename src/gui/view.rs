//! The contents of the window and what happens on clicks and keys.

mod center;
mod dialogs;
mod dock;
mod filter_panel;
mod jobs;
mod panels;
mod plate;
mod rail;
mod space;
mod status;
mod top;

use std::sync::Arc;

use gpui::{
    App, ClickEvent, Context, Div, FocusHandle, KeyDownEvent, MouseButton, MouseDownEvent, MouseExitEvent,
    MouseMoveEvent, ScrollStrategy, Task, UniformListScrollHandle, Window, div, prelude::*, px,
};

use super::Content;
use super::chart::{self, Chart, ChartStyle, Shape};
use super::fonts::Fonts;
use super::keys::{self, Command, InputMode, MainModifier};
use super::model::Model;
use super::palette::ColorMode;
use super::theme::{Theme, ThemeChoice};
use super::widgets::BODY_SIZE;
use crate::date;
use crate::snapshot::Snapshot;
use crate::source::{Session, Source};
use crate::tree::{NodeId, NodeKind};
use space::{EDGE, GAP, Space};

pub struct AtlasView {
    model: Model,
    theme_choice: ThemeChoice,
    fonts: Fonts,
    shape: Shape,
    color_mode: ColorMode,
    chart: Chart,
    list_scroll: UniformListScrollHandle,
    focus: FocusHandle,
    /// Replacing it drops the search for an earlier text.
    search_task: Option<Task<()>>,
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
        let mut view = Self {
            model,
            theme_choice: ThemeChoice::default(),
            fonts: Fonts::choose(&cx.text_system().all_font_names()),
            shape: Shape::default(),
            color_mode: ColorMode::default(),
            chart: Chart::default(),
            list_scroll: UniformListScrollHandle::new(),
            focus,
            search_task: None,
        };
        match content {
            Content::Scan(Session { target, source: Source::Running(scan), .. }) => {
                let started = view.model.watch(target, scan);
                view.wait_for(started, cx);
            }
            Content::Scan(Session { source: Source::Saved(saved), .. }) => view.show_saved(*saved, cx),
            Content::NotChosen(_) => {}
        }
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
        let is_held = event.keystroke.modifiers.secondary(cx);
        let main = if is_held { MainModifier::Held } else { MainModifier::Free };
        if let Some(command) = keys::command_for(&event.keystroke, main, self.model.input_mode()) {
            self.focus.focus(window, cx);
            self.run(command, cx);
            cx.stop_propagation();
        }
    }

    fn run(&mut self, command: Command, cx: &mut Context<Self>) {
        match command {
            Command::Select(movement) => self.model.select(movement),
            Command::Open => self.model.open_selected(),
            Command::Leave => self.model.leave_folder(),
            Command::Rescan => {
                let started = self.model.rescan();
                self.wait_for_started(started, cx);
            }
            Command::ScanHome => self.scan_home(cx),
            Command::ChooseFolder => self.choose_folder(cx),
            Command::OpenScan => self.open_scan(cx),
            Command::SaveScan => self.save_scan(cx),
            Command::CompareWithScan => self.choose_earlier_scan(cx),
            Command::StopComparing => self.model.stop_comparing(),
            Command::ExportCsv => self.export_csv(cx),
            Command::Reveal => self.reveal_selected(cx),
            Command::TogglePanel(panel) => self.model.toggle_panel(panel),
            Command::ToggleShape => self.shape = self.shape.next(),
            Command::NextColorMode => self.color_mode = self.color_mode.next(),
            Command::ChangeTheme => self.theme_choice = self.theme_choice.next(),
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
        view.run(command.clone(), cx);
    })
}

impl Render for AtlasView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = self.theme(window);
        let space =
            Space::new(window.viewport_size(), self.shape, self.shows_panel(), self.has_lasting_notes());
        div()
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::on_key))
            .size_full()
            .relative()
            .overflow_hidden()
            .bg(theme.water)
            .font_family(theme.fonts.text)
            .text_color(theme.text)
            .text_size(BODY_SIZE)
            .child(self.chart_layer(&space, &theme, cx))
            .children(self.center(&space, &theme, cx))
            .child(self.top(&space, &theme, cx))
            .child(self.side(&space, &theme, cx))
            .children(self.plates(&space, &theme, cx))
            .child(self.bottom(&space, &theme, cx))
    }
}

impl AtlasView {
    /// Matches of a search need the panel, whether it was open or not.
    fn shows_panel(&self) -> bool {
        self.model.panel().is_some() || self.model.matches().is_some()
    }

    fn chart_layer(&self, space: &Space, theme: &Theme, cx: &Context<Self>) -> Div {
        let style = ChartStyle {
            shape: self.shape,
            color_mode: self.color_mode,
            theme: *theme,
            margins: space.margins,
            selected: self.model.selected_node(),
            hovered: self.model.hovered,
            now: date::now(),
            pulse: self.model.progress().map(|(_, elapsed)| elapsed),
        };
        let insights = self.model.insights().map(Arc::clone);
        div()
            .absolute()
            .inset_0()
            .on_mouse_move(cx.listener(Self::on_chart_move))
            .on_mouse_exit(cx.listener(Self::on_chart_exit))
            .on_mouse_down(MouseButton::Left, cx.listener(Self::on_chart_click))
            .child(self.chart.element(self.model.browser(), insights, style))
    }

    /// The buttons at the left edge and the panel that they open.
    fn side(&self, space: &Space, theme: &Theme, cx: &Context<Self>) -> Div {
        div()
            .absolute()
            .left(EDGE)
            .top(space.side_top())
            .bottom(space.side_bottom())
            .when(space.is_narrow(), |side| side.right(EDGE))
            .flex()
            .items_start()
            .gap(GAP)
            .child(self.rail(theme, cx))
            .when(self.shows_panel(), |side| side.child(self.panel(space, theme, cx)))
    }

    fn bottom(&self, space: &Space, theme: &Theme, cx: &Context<Self>) -> Div {
        div()
            .absolute()
            .left(EDGE)
            .right(EDGE)
            .bottom(EDGE)
            .flex()
            .flex_col()
            .items_center()
            .gap(px(8.))
            .children(self.status(theme, cx))
            .child(self.dock(space, theme, cx))
    }
}
