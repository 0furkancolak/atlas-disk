//! Actions that ask for a file or folder first, or that use another program.

use std::io::{self, BufWriter};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use gpui::{Context, PathPromptOptions};

use super::AtlasView;
use crate::csv;
use crate::date;
use crate::format;
use crate::gui::reveal;
use crate::new_file;
use crate::snapshot;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Wanted {
    Folder,
    File,
}

impl AtlasView {
    pub(super) fn choose_folder(&mut self, cx: &mut Context<Self>) {
        self.ask_for_existing(Wanted::Folder, "Scan", cx, |view, folder, cx| {
            let started = view.model.scan_folder(folder);
            view.wait_for_started(started, cx);
        });
    }

    pub(super) fn scan_home(&mut self, cx: &mut Context<Self>) {
        let Some(home) = std::env::home_dir() else {
            return self.model.problem("Your home folder is not known. Choose a folder instead.".to_string());
        };
        let started = self.model.scan_folder(home);
        self.wait_for_started(started, cx);
    }

    pub(super) fn open_scan(&mut self, cx: &mut Context<Self>) {
        self.ask_for_existing(Wanted::File, "Open", cx, |view, path, cx| {
            view.read_scan(path, cx, |view, saved, cx| view.show_saved(saved, cx));
        });
    }

    pub(super) fn choose_earlier_scan(&mut self, cx: &mut Context<Self>) {
        self.ask_for_existing(Wanted::File, "Compare", cx, |view, path, cx| {
            view.read_scan(path, cx, |view, saved, cx| {
                view.model.compare_with(saved);
                view.prepare_again(cx);
            });
        });
    }

    fn read_scan(
        &mut self,
        path: PathBuf,
        cx: &mut Context<Self>,
        then: impl FnOnce(&mut Self, snapshot::Snapshot, &mut Context<Self>) + 'static,
    ) {
        let opened = cx.background_executor().spawn(async move {
            snapshot::open(&path).map_err(|error| format!("Could not open {}: {error}", short_name(&path)))
        });
        cx.spawn(async move |view, cx| {
            let opened = opened.await;
            let _ = view.update(cx, |view, cx| {
                match opened {
                    Ok(saved) => then(view, saved, cx),
                    Err(problem) => view.model.problem(problem),
                }
                cx.notify();
            });
        })
        .detach();
    }

    /// Does nothing when the dialog is cancelled.
    fn ask_for_existing(
        &mut self,
        wanted: Wanted,
        button: &'static str,
        cx: &mut Context<Self>,
        then: impl FnOnce(&mut Self, PathBuf, &mut Context<Self>) + 'static,
    ) {
        let answer = cx.prompt_for_paths(PathPromptOptions {
            files: wanted == Wanted::File,
            directories: wanted == Wanted::Folder,
            multiple: false,
            prompt: Some(button.into()),
        });
        cx.spawn(async move |view, cx| {
            // The dialog went away without an answer.
            let Ok(answer) = answer.await else { return };
            let _ = view.update(cx, |view, cx| {
                match answer.map(|paths| paths.unwrap_or_default().into_iter().next()) {
                    Ok(Some(path)) => then(view, path, cx),
                    Ok(None) => {}
                    Err(error) => view.model.problem(format!("Could not open the dialog: {error}")),
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(super) fn save_scan(&mut self, cx: &mut Context<Self>) {
        let Some((report, target)) = self.model.full_scan() else { return };
        let name = format!("scan-{}.atlas", date::day(date::now()));
        let write = move |path: &Path| snapshot::save(path, &target, &report, date::now());
        self.ask_for_new_file(name, write, cx);
    }

    /// Writes what is shown, so the filter applies.
    pub(super) fn export_csv(&mut self, cx: &mut Context<Self>) {
        let Some(browser) = self.model.browser() else { return };
        let report = Arc::clone(browser.report());
        let name = format!("scan-{}.csv", date::day(date::now()));
        let write = move |path: &Path| {
            let mut file = BufWriter::new(new_file::create(path)?);
            csv::write_report(&report, &mut file)
        };
        self.ask_for_new_file(name, write, cx);
    }

    /// `write` must not replace a file that exists already, whatever the dialog promises.
    fn ask_for_new_file(
        &mut self,
        name: String,
        write: impl FnOnce(&Path) -> io::Result<()> + Send + 'static,
        cx: &mut Context<Self>,
    ) {
        let folder = std::env::home_dir().unwrap_or_else(|| PathBuf::from("/"));
        let answer = cx.prompt_for_new_path(&folder, Some(&name));
        cx.spawn(async move |view, cx| {
            let Ok(answer) = answer.await else { return };
            let result = match answer {
                Ok(None) => return,
                Ok(Some(path)) => {
                    let written = cx.background_executor().spawn(async move {
                        let result = write(&path);
                        result
                            .map(|()| format!("Saved to {}", path.display()))
                            .map_err(|error| format!("Could not write {}: {error}", short_name(&path)))
                    });
                    written.await
                }
                Err(error) => Err(format!("Could not open the dialog: {error}")),
            };
            let _ = view.update(cx, |view, cx| {
                match result {
                    Ok(text) => view.model.done(text),
                    Err(problem) => view.model.problem(problem),
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(super) fn reveal_selected(&mut self, cx: &mut Context<Self>) {
        let Some(browser) = self.model.browser() else { return };
        let node = self.model.selected_node().unwrap_or(browser.folder());
        let path = browser.report().tree.path(node);
        let result = cx.background_executor().spawn(async move { reveal::reveal(&path) });
        cx.spawn(async move |view, cx| {
            if let Err(error) = result.await {
                let _ = view.update(cx, |view, cx| {
                    view.model.problem(format!("Could not open the file manager: {error}"));
                    cx.notify();
                });
            }
        })
        .detach();
    }
}

/// A complete path would leave no room for the reason of a problem.
fn short_name(path: &Path) -> String {
    format::clean_name(path.file_name().unwrap_or(path.as_os_str()))
}
