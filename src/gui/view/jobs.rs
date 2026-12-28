//! Work that takes long and therefore runs outside the thread of the window.

use std::sync::Arc;
use std::time::Duration;

use gpui::Context;

use super::AtlasView;
use crate::date;
use crate::disks;
use crate::duplicates;
use crate::gui::model::StartedScan;
use crate::search;
use crate::snapshot::Snapshot;

/// How often a running scan is drawn again.
const PROGRESS_INTERVAL: Duration = Duration::from_millis(50);
/// How soon a disk appears after it was connected.
const DISKS_INTERVAL: Duration = Duration::from_secs(2);

impl AtlasView {
    /// Looks for connected disks for as long as they are shown.
    pub(super) fn watch_disks(&self, cx: &Context<Self>) {
        cx.spawn(async move |view, cx| {
            let mut is_first = true;
            while let Ok(is_shown) = view.update(cx, |view, _| view.shows_disks()) {
                if is_shown || is_first {
                    is_first = false;
                    let found = cx.background_executor().spawn(async { disks::list() }).await;
                    let _ = view.update(cx, |view, cx| {
                        if view.disks != found {
                            view.disks = found;
                            cx.notify();
                        }
                    });
                }
                cx.background_executor().timer(DISKS_INTERVAL).await;
            }
        })
        .detach();
    }

    pub(super) fn wait_for_started(&mut self, started: Option<StartedScan>, cx: &mut Context<Self>) {
        if let Some(started) = started {
            self.wait_for(started, cx);
        }
    }

    pub(super) fn wait_for(&mut self, started: StartedScan, cx: &mut Context<Self>) {
        let StartedScan { number, scan } = started;
        let control = scan.control();
        let finished = cx.background_executor().spawn(async move {
            let report = scan.finish();
            // A cancelled report is freed here, because that takes long for many files.
            (!control.is_cancelled()).then(|| Arc::new(report))
        });
        cx.spawn(async move |view, cx| {
            let Some(report) = finished.await else { return };
            loop {
                let Ok(request) = view.update(cx, |view, _| view.model.request_for(Arc::clone(&report)))
                else {
                    return;
                };
                let prepared = cx.background_executor().spawn(async move { request.prepare(date::now()) });
                let prepared = prepared.await;
                let is_done = view.update(cx, |view, cx| {
                    // The filter may have changed while it was applied.
                    if prepared.filter != view.model.filter() {
                        return false;
                    }
                    let old = view.model.finish_scan(number, prepared);
                    view.after_replacement(old, cx);
                    true
                });
                if is_done.unwrap_or(true) {
                    return;
                }
            }
        })
        .detach();
        self.redraw_while(cx, move |view| view.model.is_running(number));
    }

    fn redraw_while(&self, cx: &Context<Self>, is_running: impl Fn(&Self) -> bool + 'static) {
        cx.spawn(async move |view, cx| {
            let update = |view: &mut Self, cx: &mut Context<Self>| {
                cx.notify();
                is_running(view)
            };
            while view.update(cx, update).unwrap_or(false) {
                cx.background_executor().timer(PROGRESS_INTERVAL).await;
            }
        })
        .detach();
    }

    pub(super) fn show_saved(&mut self, saved: Snapshot, cx: &mut Context<Self>) {
        let Snapshot { target, saved_at, report } = saved;
        let request = self.model.request_for(Arc::new(report));
        let prepared = cx.background_executor().spawn(async move { request.prepare(date::now()) });
        cx.spawn(async move |view, cx| {
            let prepared = prepared.await;
            let _ = view.update(cx, |view, cx| {
                let is_outdated = prepared.filter != view.model.filter();
                let old = view.model.show_saved(target, saved_at, prepared);
                view.after_replacement(old, cx);
                if is_outdated {
                    view.prepare_again(cx);
                }
            });
        })
        .detach();
    }

    /// After the filter or the earlier scan changed.
    pub(super) fn prepare_again(&mut self, cx: &mut Context<Self>) {
        let Some(request) = self.model.request_again() else { return };
        let prepared = cx.background_executor().spawn(async move { request.prepare(date::now()) });
        cx.spawn(async move |view, cx| {
            let prepared = prepared.await;
            let _ = view.update(cx, |view, cx| {
                let old = view.model.show_again(prepared);
                view.after_replacement(old, cx);
            });
        })
        .detach();
    }

    /// `old` is freed in the background, because that takes long for many files.
    fn after_replacement(&mut self, old: Option<impl Send + 'static>, cx: &mut Context<Self>) {
        self.chart.clear();
        cx.background_executor().spawn(async move { drop(old) }).detach();
        self.after_change(cx);
        self.search_again(cx);
    }

    pub(super) fn search_again(&mut self, cx: &mut Context<Self>) {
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

    pub(super) fn find_duplicates(&mut self, cx: &mut Context<Self>) {
        let Some(browser) = self.model.browser() else { return };
        let report = Arc::clone(browser.report());
        let control = self.model.duplicates.start();
        let searching = Arc::clone(&control);
        let found = cx.background_executor().spawn(async move { duplicates::find(&report.tree, &searching) });
        let shown = Arc::clone(&control);
        cx.spawn(async move |view, cx| {
            let found = found.await;
            let _ = view.update(cx, |view, cx| {
                view.model.duplicates.finish(&control, found);
                view.after_change(cx);
            });
        })
        .detach();
        self.redraw_while(cx, move |view| view.model.duplicates.is_running(&shown));
    }
}
