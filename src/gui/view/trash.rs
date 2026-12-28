//! Asks before anything goes to the trash, and moves it in the background.

use gpui::{Context, PromptButton, PromptLevel, Window};

use super::AtlasView;
use crate::cleanup;
use crate::format;
use crate::gui::keys::TRASH_LABEL;
use crate::gui::model::TrashJob;
use crate::trash::{self, Item};

/// Longer lists would not fit into the dialog.
const MAX_NAMED: usize = 8;
/// Position of the button in the dialog.
const MOVE: usize = 0;

impl AtlasView {
    pub(super) fn ask_before_trash(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let items = match self.model.entries_for_trash() {
            Ok(items) => items,
            Err(problem) => return self.model.problem(problem),
        };
        self.model.trash_job = TrashJob::Busy;
        let buttons = [PromptButton::ok(TRASH_LABEL), PromptButton::cancel("Cancel")];
        let answer =
            window.prompt(PromptLevel::Warning, &question(&items), Some(&details(&items)), &buttons, cx);
        cx.spawn(async move |view, cx| {
            let outcome = if answer.await == Ok(MOVE) {
                let home = cleanup::home();
                let moved =
                    cx.background_executor().spawn(async move { trash::move_all(&items, home.as_deref()) });
                Some(moved.await)
            } else {
                None
            };
            let _ = view.update(cx, |view, cx| {
                match outcome {
                    Some(outcome) => {
                        let started = view.model.finish_trash(&outcome);
                        view.wait_for_started(started, cx);
                    }
                    None => view.model.trash_job = TrashJob::Idle,
                }
                cx.notify();
            });
        })
        .detach();
    }
}

fn question(items: &[Item]) -> String {
    let bytes = items.iter().fold(0_u64, |sum, item| sum.saturating_add(item.bytes));
    format!("Move {} ({}) to the {}?", format::entries(items.len()), format::size(bytes), trash::NAME)
}

fn details(items: &[Item]) -> String {
    let mut lines: Vec<String> = items
        .iter()
        .take(MAX_NAMED)
        .map(|item| format!("{} ({})", format::clean_name(item.path.as_os_str()), format::size(item.bytes)))
        .collect();
    if items.len() > MAX_NAMED {
        lines.push(format!("and {} more", items.len() - MAX_NAMED));
    }
    lines.push(format!("\nYou can put them back until the {} is emptied.", trash::NAME));
    lines.join("\n")
}

#[cfg(test)]
mod tests;
