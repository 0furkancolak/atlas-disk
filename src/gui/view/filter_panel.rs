//! The panel that limits everything to files of some size, age or type.

use gpui::{Context, Div, Stateful, div, prelude::*, px};

use super::{AtlasView, on_click};
use crate::filetype::FileType;
use crate::filter::{AgeLimit, Filter};
use crate::gui::icons::Icon;
use crate::gui::keys::Command;
use crate::gui::palette::type_color;
use crate::gui::theme::Theme;
use crate::gui::widgets::{Availability, Button, ButtonKind, SMALL_SIZE, Tip, choice};

const SIZES: [(&str, u64); 5] = [
    ("Any size", 0),
    ("1 MiB or more", 1 << 20),
    ("10 MiB", 10 << 20),
    ("100 MiB", 100 << 20),
    ("1 GiB", 1 << 30),
];

const AGES: [(&str, Option<AgeLimit>); 6] = [
    ("Any age", None),
    ("Last 7 days", Some(AgeLimit::NewerThan(7))),
    ("Last 30 days", Some(AgeLimit::NewerThan(30))),
    ("Over 6 months", Some(AgeLimit::OlderThan(182))),
    ("Over 1 year", Some(AgeLimit::OlderThan(365))),
    ("Over 3 years", Some(AgeLimit::OlderThan(1095))),
];

impl AtlasView {
    pub(super) fn filter_panel(&self, theme: &Theme, cx: &Context<Self>) -> Stateful<Div> {
        let filter = self.model.filter();
        let sizes = SIZES.map(|(label, min_size)| {
            let changed = Filter { min_size, ..filter };
            choice(label, None, changed == filter, theme).on_click(on_click(Command::SetFilter(changed), cx))
        });
        let ages = AGES.map(|(label, age)| {
            let changed = Filter { age, ..filter };
            choice(label, None, changed == filter, theme).on_click(on_click(Command::SetFilter(changed), cx))
        });
        let every_type = Filter { file_type: None, ..filter };
        let any_type = choice("Any type", None, filter.file_type.is_none(), theme)
            .on_click(on_click(Command::SetFilter(every_type), cx));
        let types = FileType::ALL.map(|file_type| {
            let changed = Filter { file_type: Some(file_type), ..filter };
            choice(file_type.label(), Some(type_color(file_type)), changed == filter, theme)
                .on_click(on_click(Command::SetFilter(changed), cx))
        });
        let clear = Button {
            id: "clear-filter",
            kind: ButtonKind::Quiet,
            icon: Icon::Close,
            label: Some("Clear the filter"),
            tip: Tip::new("Show everything again"),
            availability: Availability::when(filter.is_active()),
        };
        div()
            .id("filter")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .gap(px(16.))
            .px(px(12.))
            .pb(px(12.))
            .child(group("Size", sizes, theme))
            .child(group("Last change", ages, theme))
            .child(group("Type", std::iter::once(any_type).chain(types), theme))
            .child(div().flex().child(clear.draw(theme, on_click(Command::SetFilter(Filter::default()), cx))))
    }
}

fn group(title: &'static str, choices: impl IntoIterator<Item = Stateful<Div>>, theme: &Theme) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(8.))
        .child(div().text_size(SMALL_SIZE).text_color(theme.muted).child(title))
        .child(div().flex().flex_wrap().gap(px(4.)).children(choices))
}
