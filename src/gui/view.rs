//! The contents of the window and what happens on clicks and keys.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use gpui::{
    App, ClickEvent, Context, FocusHandle, KeyDownEvent, MouseDownEvent, MouseExitEvent, MouseMoveEvent,
    PathPromptOptions, ScrollStrategy, Task, UniformListScrollHandle, Window,
};

mod parts;

use super::keys::{self, Command, InputMode, MainModifier};
use super::map::Map;
use super::model::{Model, StartedScan};
use super::{reveal, search};
use crate::scan::{Scan, Target};
use crate::tree::{NodeId, NodeKind};

/// How often the numbers of a running scan are updated.
const PROGRESS_INTERVAL: Duration = Duration::from_millis(100);

pub struct AtlasView {
    model: Model,
    map: Map,
    list_scroll: UniformListScrollHandle,
    focus: FocusHandle,
    /// Replacing it drops the search for an earlier text.
    search_task: Option<Task<()>>,
}

impl AtlasView {
    pub fn new(target: Target, scan: Scan, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus = cx.focus_handle();
        focus.focus(window, cx);
        // The colours follow the system.
        cx.observe_window_appearance(window, |_, _, cx| cx.notify()).detach();

        let mut model = Model::new(target.clone());
        let started = model.watch(target, scan);
        let mut view = Self {
            model,
            map: Map::default(),
            list_scroll: UniformListScrollHandle::new(),
            focus,
            search_task: None,
        };
        view.wait_for(started, cx);
        view
    }

    fn wait_for(&mut self, started: StartedScan, cx: &mut Context<Self>) {
        let StartedScan { number, scan } = started;
        let control = scan.control();
        let finished = cx.background_executor().spawn(async move {
            let report = scan.finish();
            // A cancelled report is freed here, because that takes long for many files.
            (!control.is_cancelled()).then_some(report)
        });
        cx.spawn(async move |view, cx| {
            let Some(report) = finished.await else { return };
            let _ = view.update(cx, |view, cx| {
                let old = view.model.finish_scan(number, report);
                view.map.clear();
                cx.background_executor().spawn(async move { drop(old) }).detach();
                view.after_change(cx);
                view.search_again(cx);
            });
        })
        .detach();
        cx.spawn(async move |view, cx| {
            let update = |view: &mut Self, cx: &mut Context<Self>| {
                cx.notify();
                view.model.is_running(number)
            };
            while view.update(cx, update).unwrap_or(false) {
                cx.background_executor().timer(PROGRESS_INTERVAL).await;
            }
        })
        .detach();
    }

    /// Draws again and keeps the selected row visible.
    fn after_change(&mut self, cx: &mut Context<Self>) {
        self.list_scroll.scroll_to_item(self.model.selected_row(), ScrollStrategy::Nearest);
        cx.notify();
    }

    fn on_key(&mut self, event: &KeyDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        let is_held = event.keystroke.modifiers.secondary(cx);
        let main = if is_held { MainModifier::Held } else { MainModifier::Free };
        if let Some(command) = keys::command_for(&event.keystroke, main, self.model.input_mode()) {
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
            Command::ChooseFolder => self.choose_folder(cx),
            Command::Reveal => self.reveal_selected(cx),
            Command::StartSearch => self.model.start_search(),
            Command::Cancel if self.model.input_mode() == InputMode::Search => self.model.end_search(),
            Command::Cancel => self.model.cancel_scan(),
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

    fn wait_for_started(&mut self, started: Option<StartedScan>, cx: &mut Context<Self>) {
        if let Some(started) = started {
            self.wait_for(started, cx);
        }
    }

    fn type_text(&mut self, text: &str, cx: &mut Context<Self>) {
        self.model.type_text(text);
        self.search_again(cx);
    }

    /// Searches in the background, because a tree can hold millions of names.
    fn search_again(&mut self, cx: &mut Context<Self>) {
        let (Some(browser), Some(text)) = (self.model.browser(), self.model.search_text()) else { return };
        let (report, text) = (Arc::clone(browser.report()), text.to_string());
        let (searched_report, searched_text) = (Arc::clone(&report), text.clone());
        let matches = cx
            .background_executor()
            .spawn(async move { search::find(&searched_report.tree, &searched_text) });
        self.search_task = Some(cx.spawn(async move |view, cx| {
            let matches = matches.await;
            let _ = view.update(cx, |view, cx| {
                view.model.set_matches(&report, &text, matches);
                view.after_change(cx);
            });
        }));
    }

    fn choose_folder(&mut self, cx: &mut Context<Self>) {
        let answer = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some("Scan".into()),
        });
        cx.spawn(async move |view, cx| {
            // The dialog went away without an answer.
            let Ok(answer) = answer.await else { return };
            let _ = view.update(cx, |view, cx| {
                match answer {
                    Ok(paths) => view.scan_first(paths.unwrap_or_default(), cx),
                    Err(error) => {
                        view.model.notice = Some(format!("Could not open the folder dialog: {error}"));
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    /// The dialog returns no path when it is cancelled.
    fn scan_first(&mut self, paths: Vec<PathBuf>, cx: &mut Context<Self>) {
        if let Some(root) = paths.into_iter().next() {
            let started = self.model.scan_folder(root);
            self.wait_for_started(started, cx);
        }
    }

    fn reveal_selected(&mut self, cx: &mut Context<Self>) {
        let Some(browser) = self.model.browser() else { return };
        let node = self.model.selected_node().unwrap_or(browser.folder());
        let path = browser.report().tree.path(node);
        let result = cx.background_executor().spawn(async move { reveal::reveal(&path) });
        cx.spawn(async move |view, cx| {
            if let Err(error) = result.await {
                let _ = view.update(cx, |view, cx| {
                    view.model.notice = Some(format!("Could not open the file manager: {error}"));
                    cx.notify();
                });
            }
        })
        .detach();
    }

    fn on_map_move(&mut self, event: &MouseMoveEvent, _: &mut Window, cx: &mut Context<Self>) {
        self.set_hovered(self.map.node_at(event.position), cx);
    }

    fn on_map_exit(&mut self, _: &MouseExitEvent, _: &mut Window, cx: &mut Context<Self>) {
        self.set_hovered(None, cx);
    }

    fn set_hovered(&mut self, node: Option<NodeId>, cx: &mut Context<Self>) {
        if self.model.hovered != node {
            self.model.hovered = node;
            cx.notify();
        }
    }

    /// Opens the folder under the mouse. A file is selected in its own folder.
    fn on_map_click(&mut self, event: &MouseDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        let (Some(node), Some(browser)) = (self.map.node_at(event.position), self.model.browser()) else {
            return;
        };
        if browser.node(node).kind == NodeKind::Folder {
            self.model.open_folder(node);
        } else {
            self.model.show(node);
        }
        self.model.hovered = None;
        self.after_change(cx);
    }

    fn on_row_click(&mut self, row: usize, event: &ClickEvent, cx: &mut Context<Self>) {
        self.model.select_row(row);
        if event.click_count() > 1 {
            self.model.open_selected();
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
    cx.listener(move |view, _, _, cx| view.run(command.clone(), cx))
}
