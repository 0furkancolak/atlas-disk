//! The bar at the bottom: how the chart is drawn and what its colours mean.

use gpui::{Context, Div, Stateful, div, prelude::*, px};

use super::AtlasView;
use super::space::{BAR_HEIGHT, Space};
use crate::gui::chart::Shape;
use crate::gui::palette::{ColorMode, LegendEntry};
use crate::gui::theme::Theme;
use crate::gui::widgets::{SMALL_SIZE, Tip, floating, segment};

impl AtlasView {
    pub(super) fn dock(&self, space: &Space, theme: &Theme, cx: &Context<Self>) -> Div {
        let shapes = [(Shape::Rings, "Rings"), (Shape::Tiles, "Map")].map(|(shape, label)| {
            let choose = cx.listener(move |view, _, _, cx| {
                view.shape = shape;
                cx.notify();
            });
            segment(label, self.shape == shape, theme)
                .tooltip(Tip::new("Shape of the chart").with_shortcut("V".to_string()).show(theme))
                .on_click(choose)
        });
        let modes = ColorMode::ALL.map(|mode| {
            let choose = cx.listener(move |view, _, _, cx| {
                view.color_mode = mode;
                cx.notify();
            });
            segment(mode.label(), self.color_mode == mode, theme)
                .tooltip(Tip::new("What the colours mean").with_shortcut("C".to_string()).show(theme))
                .on_click(choose)
        });
        floating(theme)
            .occlude()
            .max_w_full()
            .h(BAR_HEIGHT)
            .flex()
            .items_center()
            .gap(px(12.))
            .px(px(8.))
            .child(group(shapes, theme))
            .child(group(modes, theme))
            .when(space.has_legend(), |dock| dock.child(self.legend(space, theme)))
    }

    fn legend(&self, space: &Space, theme: &Theme) -> Div {
        let has_labels = space.is_extra_wide();
        let entries = self.color_mode.legend().into_iter().enumerate();
        div()
            .flex()
            .min_w_0()
            .overflow_hidden()
            .items_center()
            .gap(if has_labels { px(12.) } else { px(4.) })
            .pr(px(8.))
            .children(entries.map(|(position, entry)| legend_entry(position, entry, has_labels, theme)))
    }
}

fn group(segments: impl IntoIterator<Item = Stateful<Div>>, theme: &Theme) -> Div {
    div().flex().flex_none().p(px(2.)).rounded(px(8.)).bg(theme.background).children(segments)
}

fn legend_entry(position: usize, entry: LegendEntry, has_label: bool, theme: &Theme) -> Stateful<Div> {
    let dot = div().size(px(12.)).flex_none().rounded(px(4.)).bg(entry.color);
    div()
        .id(("legend", position))
        .flex()
        .flex_none()
        .items_center()
        .gap(px(4.))
        .text_size(SMALL_SIZE)
        .text_color(theme.muted)
        .child(dot)
        .when(has_label, |item| item.child(entry.label))
        .when(!has_label, |item| item.tooltip(Tip::new(entry.label).show(theme)))
}
