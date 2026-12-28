//! The line at the bottom: what was scanned, a running scan, the last problem, and what the sizes
//! leave out.

use gpui::{AnyElement, Context, Div, Pixels, Role, Stateful, Svg, div, prelude::*, px};

use super::{AtlasView, on_click};
use crate::browser::Browser;
use crate::date;
use crate::filter::{AgeLimit, Filter};
use crate::format;
use crate::gui::icons::{Icon, spinner};
use crate::gui::keys::Command;
use crate::gui::model::NoticeKind;
use crate::gui::panel::Panel;
use crate::gui::theme::Theme;
use crate::gui::widgets::{ROW_HEIGHT, SMALL_SIZE, Tip};
use crate::tree::ROOT;

const NOTE_ICON_SIZE: Pixels = px(14.);

impl AtlasView {
    pub(super) fn status_bar(&self, browser: &Browser, theme: &Theme, cx: &Context<Self>) -> Div {
        let notes = [
            self.progress_note(theme, cx),
            self.notice_note(theme, cx),
            self.cleanup_note(theme, cx),
            self.filter_note(theme, cx),
            self.saved_note(theme),
            omissions_note(browser, theme),
        ];
        div()
            .flex_none()
            .h(ROW_HEIGHT)
            .px(px(12.))
            .flex()
            .items_center()
            .justify_between()
            .gap(px(16.))
            .overflow_hidden()
            .border_t_1()
            .border_color(theme.border)
            .bg(theme.window)
            .text_size(SMALL_SIZE)
            .text_color(theme.muted)
            .child(div().min_w_0().truncate().child(summary(browser)))
            .child(div().min_w_0().flex().gap(px(16.)).children(notes.into_iter().flatten()))
    }

    /// Nothing while no scan is running.
    pub(super) fn progress_text(&self) -> Option<String> {
        let (progress, elapsed) = self.model.progress()?;
        let files = format::count(progress.files, "file");
        Some(format!("{files}, {}, {} s", format::size(progress.bytes), elapsed.as_secs()))
    }

    fn progress_note(&self, theme: &Theme, cx: &Context<Self>) -> Option<AnyElement> {
        let text = format!("Scanning: {}", self.progress_text()?);
        let icon = spinner(NOTE_ICON_SIZE, theme.accent);
        let cancel = small_button("cancel-scan", theme).on_click(on_click(Command::CancelScan, cx));
        Some(note("progress", icon, text, theme).child(cancel).into_any_element())
    }

    fn notice_note(&self, theme: &Theme, cx: &Context<Self>) -> Option<AnyElement> {
        let notice = self.model.notice.as_ref()?;
        let (icon, color) = match notice.kind {
            NoticeKind::Done => (Icon::Done, theme.accent),
            NoticeKind::Problem => (Icon::Alert, theme.error),
        };
        let close = small_button("dismiss", theme).on_click(on_click(Command::DismissNotice, cx));
        let tip = Tip::new(notice.text.clone()).show(theme);
        let icon = icon.draw(NOTE_ICON_SIZE, color);
        Some(note("notice", icon, notice.text.clone(), theme).tooltip(tip).child(close).into_any_element())
    }

    /// Leads to the list for cleaning up, unless it is open already.
    fn cleanup_note(&self, theme: &Theme, cx: &Context<Self>) -> Option<AnyElement> {
        let bytes = self.model.insights()?.safe_to_delete();
        if bytes == 0 || self.model.panel() == Some(Panel::Cleanup) {
            return None;
        }
        let (hover, focus) = (theme.hover, theme.accent);
        let text = format!("{} safe to delete", format::size(bytes));
        let icon = Icon::Cleanup.draw(NOTE_ICON_SIZE, theme.accent);
        let note = note("cleanup-note", icon, text.clone(), theme)
            .role(Role::Button)
            .aria_label(text)
            .tab_index(0)
            .flex_none()
            .px(px(4.))
            .rounded(px(4.))
            .border_1()
            .border_color(gpui::transparent_black())
            .cursor_pointer()
            .hover(move |style| style.bg(hover))
            .focus_visible(move |style| style.border_color(focus))
            .tooltip(Tip::new("Show what can be cleaned up").show(theme))
            .on_click(on_click(Command::TogglePanel(Panel::Cleanup), cx));
        Some(note.into_any_element())
    }

    fn filter_note(&self, theme: &Theme, cx: &Context<Self>) -> Option<AnyElement> {
        let filter = self.model.filter();
        let clear =
            small_button("clear", theme).on_click(on_click(Command::SetFilter(Filter::default()), cx));
        let icon = Icon::Filter.draw(NOTE_ICON_SIZE, theme.accent);
        let text = format!("Only {}", description(filter));
        filter.is_active().then(|| note("filter-note", icon, text, theme).child(clear).into_any_element())
    }

    fn saved_note(&self, theme: &Theme) -> Option<AnyElement> {
        let day = date::day(self.model.saved_at()?);
        let icon = Icon::OpenScan.draw(NOTE_ICON_SIZE, theme.muted);
        let tip = Tip::new("Opened from a file. Rescan shows the folder as it is now.").show(theme);
        Some(note("saved", icon, format!("Saved on {day}"), theme).tooltip(tip).into_any_element())
    }
}

/// The conditions of a filter in words.
fn description(filter: Filter) -> String {
    let file_type = filter.file_type.map(|file_type| file_type.label().to_lowercase());
    let size = (filter.min_size > 0).then(|| format!("from {}", format::size(filter.min_size)));
    let age = filter.age.map(|age| match age {
        AgeLimit::OlderThan(days) => format!("unchanged for {} or more", format::count(days as usize, "day")),
        AgeLimit::NewerThan(days) => format!("changed in the last {}", format::count(days as usize, "day")),
    });
    let conditions: Vec<String> = [size, age].into_iter().flatten().collect();
    let files = file_type.map_or("files".to_string(), |file_type| format!("{file_type} files"));
    format!("{files} {}", conditions.join(", ")).trim_end().to_string()
}

/// The whole scan in one sentence.
fn summary(browser: &Browser) -> String {
    let report = browser.report();
    let (files, folders) = (format::count(report.files, "file"), format::count(report.folders, "folder"));
    format!("{} on disk in {files} and {folders}", format::size(browser.node(ROOT).size))
}

fn note(id: &'static str, icon: Svg, text: String, theme: &Theme) -> Stateful<Div> {
    div()
        .id(id)
        .max_w(px(520.))
        .min_w_0()
        .flex()
        .items_center()
        .gap(px(4.))
        .text_color(theme.text)
        .child(icon)
        .child(div().min_w_0().truncate().child(text))
}

fn small_button(id: &'static str, theme: &Theme) -> Stateful<Div> {
    let (hover, focus) = (theme.hover, theme.accent);
    div()
        .id(id)
        .role(Role::Button)
        .aria_label("Close")
        .tab_index(0)
        .flex_none()
        .p(px(3.))
        .rounded(px(4.))
        .border_1()
        .border_color(gpui::transparent_black())
        .cursor_pointer()
        .hover(move |style| style.bg(hover))
        .focus_visible(move |style| style.border_color(focus))
        .child(Icon::Close.draw(px(12.), theme.muted))
}

/// What the scan left out, so that the sizes are not taken for complete.
fn omissions_note(browser: &Browser, theme: &Theme) -> Option<AnyElement> {
    let report = browser.report();
    let mut parts = Vec::new();
    if !report.unreadable.is_empty() {
        parts.push(format!("{} unreadable", format::count(report.unreadable.len(), "folder")));
    }
    if report.skipped_mounts > 0 {
        parts.push(format!("{} skipped", format::count(report.skipped_mounts, "mount point")));
    }
    let icon = Icon::Alert.draw(NOTE_ICON_SIZE, theme.warning);
    let tip = Tip::new("The sizes do not include these.").show(theme);
    (!parts.is_empty())
        .then(|| note("omissions", icon, parts.join(", "), theme).tooltip(tip).into_any_element())
}

#[cfg(test)]
mod tests;
