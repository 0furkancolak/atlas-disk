//! The buttons at the left edge that open the panels.

use gpui::{Context, Stateful, div, prelude::*, px};

use super::space::RAIL_WIDTH;
use super::{AtlasView, on_click};
use crate::gui::icons::Icon;
use crate::gui::keys::Command;
use crate::gui::panel::Panel;
use crate::gui::theme::Theme;
use crate::gui::widgets::{Availability, Button, ButtonKind, Tip, floating};

impl AtlasView {
    pub(super) fn rail(&self, theme: &Theme, cx: &Context<Self>) -> Stateful<gpui::Div> {
        let buttons = Panel::ALL.into_iter().enumerate().map(|(position, panel)| {
            let is_open = self.model.panel() == Some(panel) && self.model.matches().is_none();
            let is_in_use = panel == Panel::Filter && self.model.filter().is_active();
            let button = Button {
                id: panel.title(),
                kind: if is_open { ButtonKind::Primary } else { ButtonKind::Quiet },
                icon: icon_of_panel(panel),
                label: None,
                tip: Tip::new(panel.title()).with_shortcut((position + 1).to_string()),
                availability: Availability::Enabled,
            };
            let mark = div().absolute().top(px(2.)).right(px(2.)).size(px(8.)).rounded_full();
            div()
                .relative()
                .flex_none()
                .child(button.draw(theme, on_click(Command::TogglePanel(panel), cx)))
                .when(is_in_use, |frame| frame.child(mark.bg(theme.warning)))
        });
        // Scrolls in low windows.
        floating(theme)
            .id("rail")
            .w(RAIL_WIDTH)
            .max_h_full()
            .flex_none()
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .items_center()
            .gap(px(4.))
            .py(px(8.))
            .children(buttons)
    }
}

fn icon_of_panel(panel: Panel) -> Icon {
    match panel {
        Panel::Contents => Icon::List,
        Panel::Files => Icon::File,
        Panel::OldFiles => Icon::Old,
        Panel::Types => Icon::Types,
        Panel::Cleanup => Icon::Cleanup,
        Panel::Duplicates => Icon::Copies,
        Panel::Changes => Icon::Changes,
        Panel::Filter => Icon::Filter,
    }
}
