//! The connected disks, on the first screen and in the menu. A click scans one.

use gpui::{Context, Div, Pixels, Role, Stateful, div, prelude::*, px};

use super::{AtlasView, Menu, on_click};
use crate::disks::Disk;
use crate::format;
use crate::gui::icons::Icon;
use crate::gui::keys::Command;
use crate::gui::theme::Theme;
use crate::gui::widgets::{ICON_SIZE, ROW_HEIGHT, SMALL_SIZE, Tip};

/// With more disks the list scrolls.
const MAX_ROWS: usize = 6;

impl AtlasView {
    pub(super) fn shows_disks(&self) -> bool {
        self.menu == Menu::Open || self.model.root().is_none()
    }

    pub(super) fn disk_list_height(&self) -> Pixels {
        ROW_HEIGHT * self.disks.len().min(MAX_ROWS) as f32
    }

    /// Nothing while no disk is known.
    pub(super) fn disk_list(&self, theme: &Theme, cx: &Context<Self>) -> Option<Stateful<Div>> {
        let rows = self.disks.iter().enumerate().map(|(row, disk)| disk_row(row, disk, theme, cx));
        let list = div()
            .id("disks")
            .flex()
            .flex_col()
            .flex_none()
            .max_h(ROW_HEIGHT * MAX_ROWS as f32)
            .overflow_y_scroll()
            .children(rows);
        (!self.disks.is_empty()).then_some(list)
    }
}

fn disk_row(row: usize, disk: &Disk, theme: &Theme, cx: &Context<AtlasView>) -> Stateful<Div> {
    let (hover, focus) = (theme.hover, theme.accent);
    let name = format::clean_name(disk.name.as_ref());
    let space = format!("{} free of {}", format::size(disk.free), format::size(disk.total));
    let tip = Tip::new(format!("Scan {}", format::clean_name(disk.path.as_os_str())));
    div()
        .id(("disk", row))
        .role(Role::Button)
        .aria_label(format!("Scan {name}, {space}"))
        .tab_index(0)
        .h(ROW_HEIGHT)
        .flex_none()
        .px(px(8.))
        .flex()
        .items_center()
        .gap(px(8.))
        .rounded(px(4.))
        .border_1()
        .border_color(gpui::transparent_black())
        .cursor_pointer()
        .hover(move |style| style.bg(hover))
        .focus_visible(move |style| style.border_color(focus))
        .tooltip(tip.show(theme))
        .on_click(on_click(Command::ScanDisk(disk.path.clone()), cx))
        .child(Icon::Disk.draw(ICON_SIZE, theme.muted))
        .child(div().flex_1().min_w_0().truncate().child(name))
        .child(div().flex_none().text_size(SMALL_SIZE).text_color(theme.muted).child(space))
}
