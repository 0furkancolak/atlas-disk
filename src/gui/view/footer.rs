//! The line at the bottom: a running scan, the last problem, or the entry under the mouse.

use gpui::{AnyElement, Div, Hsla, div, prelude::*, px};

use super::AtlasView;
use crate::browser::Browser;
use crate::format;
use crate::gui::icons::{Icon, spinner};
use crate::gui::theme::Theme;
use crate::gui::widgets::{SMALL_SIZE, Tip};
use crate::tree::NodeId;

const ICON_SIZE: gpui::Pixels = px(14.);

impl AtlasView {
    pub(super) fn footer(&self, theme: &Theme) -> Div {
        let status = div().flex().flex_1().min_w_0().items_center().gap(px(8.));
        div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(16.))
            .h(px(36.))
            .px(px(16.))
            .text_size(SMALL_SIZE)
            .text_color(theme.muted)
            .child(status.children(self.status(theme)))
            .children(self.model.browser().and_then(|browser| omissions(browser, theme)))
    }

    fn status(&self, theme: &Theme) -> Vec<AnyElement> {
        if let Some(progress) = self.progress_text() {
            let text = one_line(format!("Scanning: {progress}"), theme.text);
            return vec![spinner(ICON_SIZE, theme.accent).into_any_element(), text.into_any_element()];
        }
        // Without a result, the notice is shown in the middle of the window.
        let browser = self.model.browser();
        if let (Some(notice), Some(_)) = (&self.model.notice, browser) {
            let icon = Icon::Alert.draw(ICON_SIZE, theme.warning);
            return vec![icon.into_any_element(), one_line(notice.clone(), theme.text).into_any_element()];
        }
        let Some(browser) = browser else { return Vec::new() };
        match self.model.hovered {
            Some(node) => entry_under_mouse(browser, node, theme),
            None => {
                let report = browser.report();
                let files = format::count(report.files, "file");
                let folders = format::count(report.folders, "folder");
                vec![one_line(format!("{files} and {folders} scanned"), theme.muted).into_any_element()]
            }
        }
    }
}

fn one_line(text: String, color: Hsla) -> Div {
    div().min_w_0().truncate().text_color(color).child(text)
}

fn entry_under_mouse(browser: &Browser, node: NodeId, theme: &Theme) -> Vec<AnyElement> {
    let path_text = format::clean_name(browser.report().tree.path(node).as_os_str());
    let size = div().flex_none().text_color(theme.text).child(format::size(browser.node(node).size));
    // The end of a long path matters most.
    let path = div()
        .flex_1()
        .min_w_0()
        .overflow_hidden()
        .whitespace_nowrap()
        .text_ellipsis_start()
        .font_family(theme.fonts.monospace)
        .child(path_text);
    vec![size.into_any_element(), path.into_any_element()]
}

/// What the scan left out, so that the sizes are not taken for complete.
fn omissions(browser: &Browser, theme: &Theme) -> Option<AnyElement> {
    let report = browser.report();
    let mut parts = Vec::new();
    if !report.unreadable.is_empty() {
        parts.push(format!("{} unreadable", format::count(report.unreadable.len(), "folder")));
    }
    if report.skipped_mounts > 0 {
        parts.push(format!("{} skipped", format::count(report.skipped_mounts, "mount point")));
    }
    let badge = div()
        .id("omissions")
        .flex()
        .flex_none()
        .items_center()
        .gap(px(4.))
        .px(px(8.))
        .py(px(2.))
        .rounded_full()
        .bg(theme.warning.opacity(0.15))
        .text_color(theme.text)
        .tooltip(Tip::new("The sizes do not include these.").show(theme))
        .child(Icon::Alert.draw(ICON_SIZE, theme.warning))
        .child(parts.join(", "));
    (!parts.is_empty()).then(|| badge.into_any_element())
}
