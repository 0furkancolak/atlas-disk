//! The menu behind the last button of the toolbar, with everything that is not needed often.

use gpui::{Context, Div, Role, Stateful, div, prelude::*, px};

use super::{AtlasView, Menu, on_click};
use crate::gui::keys::{Command, MenuEntry, file_menu, shortcut_label, update_menu, view_menu};
use crate::gui::theme::Theme;
use crate::gui::widgets::{BAR_HEIGHT, ROW_HEIGHT, key_label, popover};

impl AtlasView {
    pub(super) fn menu(&self, theme: &Theme, cx: &Context<Self>) -> Option<Div> {
        if self.menu == Menu::Closed {
            return None;
        }
        let row = |entry: MenuEntry| self.menu_row(entry, theme, cx);
        let line = || div().h(px(1.)).my(px(4.)).bg(theme.border);
        let list = popover(theme)
            .occlude()
            .w(px(320.))
            .p(px(4.))
            .children(self.disk_list(theme, cx))
            .children(file_menu().into_iter().map(row))
            .child(line())
            .children(view_menu().into_iter().map(row))
            .child(line())
            .children(update_menu().into_iter().map(row))
            .on_mouse_down_out(cx.listener(|view, _, _, cx| {
                view.menu = Menu::Closed;
                cx.notify();
            }));
        Some(div().absolute().top(BAR_HEIGHT).right(px(8.)).child(list))
    }

    fn menu_row(&self, entry: MenuEntry, theme: &Theme, cx: &Context<Self>) -> Stateful<Div> {
        let MenuEntry { label, command, .. } = entry;
        let shortcut = key_label(shortcut_label(&command).into(), theme);
        let is_enabled = match command {
            Command::Rescan => self.model.root().is_some(),
            _ => self.model.browser().is_some() || !command.needs_result(),
        };
        let text = match command {
            Command::ChangeTheme => format!("{label} (now: {})", self.theme_choice.label()),
            Command::ChangeUpdateChecks => format!("{label} (now: {})", self.updates.checks.label()),
            _ => label.to_string(),
        };
        let (hover, focus) = (theme.hover, theme.accent);
        div()
            .id(label)
            .role(Role::MenuItem)
            .aria_label(label)
            .h(ROW_HEIGHT)
            .px(px(8.))
            .flex()
            .items_center()
            .justify_between()
            .rounded(px(4.))
            .border_1()
            .border_color(gpui::transparent_black())
            .child(text)
            .child(shortcut)
            .map(|row| match is_enabled {
                false => row.opacity(0.4),
                true => row
                    .tab_index(0)
                    .cursor_pointer()
                    .hover(move |style| style.bg(hover))
                    .focus_visible(move |style| style.border_color(focus))
                    .on_click(on_click(command, cx)),
            })
    }
}
