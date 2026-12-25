//! Small notes above the dock: a running scan, the last problem, and what the sizes leave out.

use gpui::{AnyElement, Context, Div, Hsla, Pixels, Stateful, Svg, div, prelude::*, px};

use super::space::NOTE_HEIGHT;
use super::{AtlasView, on_click};
use crate::browser::Browser;
use crate::date;
use crate::filter::{AgeLimit, Filter};
use crate::format;
use crate::gui::icons::{Icon, spinner};
use crate::gui::keys::Command;
use crate::gui::model::NoticeKind;
use crate::gui::theme::Theme;
use crate::gui::widgets::{SMALL_SIZE, Tip, floating};

const NOTE_ICON_SIZE: Pixels = px(14.);

impl AtlasView {
    /// Nothing if there is nothing to say.
    pub(super) fn status(&self, theme: &Theme, cx: &Context<Self>) -> Option<Div> {
        // Without a result, both are shown in the middle of the window.
        let browser = self.model.browser()?;
        let notes: Vec<AnyElement> = [
            self.progress_note(theme, cx),
            self.notice_note(theme, cx),
            self.filter_note(theme, cx),
            self.saved_note(theme),
            omissions_note(browser, theme),
        ]
        .into_iter()
        .flatten()
        .collect();
        let row = div().max_w_full().flex().flex_wrap().justify_center().gap(px(8.));
        (!notes.is_empty()).then(|| row.children(notes))
    }

    /// Notes that stay get their own space. The others cover the chart for a moment.
    pub(super) fn has_lasting_notes(&self) -> bool {
        let is_incomplete = self.model.browser().is_some_and(|browser| {
            let report = browser.report();
            !report.unreadable.is_empty() || report.skipped_mounts > 0
        });
        is_incomplete || self.model.filter().is_active() || self.model.saved_at().is_some()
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
            NoticeKind::Problem => (Icon::Alert, theme.warning),
        };
        let close = small_button("dismiss", theme).on_click(on_click(Command::DismissNotice, cx));
        let tip = Tip::new(notice.text.clone()).show(theme);
        let icon = icon.draw(NOTE_ICON_SIZE, color);
        Some(note("notice", icon, notice.text.clone(), theme).tooltip(tip).child(close).into_any_element())
    }

    fn filter_note(&self, theme: &Theme, cx: &Context<Self>) -> Option<AnyElement> {
        let filter = self.model.filter();
        let clear =
            small_button("clear", theme).on_click(on_click(Command::SetFilter(Filter::default()), cx));
        let icon = Icon::Filter.draw(NOTE_ICON_SIZE, theme.warning);
        let text = format!("Only {}", description(filter));
        filter.is_active().then(|| note("filter-note", icon, text, theme).child(clear).into_any_element())
    }

    fn saved_note(&self, theme: &Theme) -> Option<AnyElement> {
        let day = date::day(self.model.saved_at()?);
        let icon = Icon::OpenScan.draw(NOTE_ICON_SIZE, theme.accent);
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

fn note(id: &'static str, icon: Svg, text: String, theme: &Theme) -> Stateful<Div> {
    floating(theme)
        .occlude()
        .id(id)
        .max_w(px(520.))
        .min_w_0()
        .h(NOTE_HEIGHT)
        .flex()
        .items_center()
        .gap(px(8.))
        .px(px(12.))
        .text_size(SMALL_SIZE)
        .child(icon)
        .child(div().min_w_0().truncate().child(text))
}

fn small_button(id: &'static str, theme: &Theme) -> Stateful<Div> {
    let (hover, focus): (Hsla, Hsla) = (theme.border, theme.text);
    div()
        .id(id)
        .aria_label("Close")
        .tab_index(0)
        .flex_none()
        .p(px(4.))
        .rounded_full()
        .border_1()
        .border_color(focus.opacity(0.))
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
