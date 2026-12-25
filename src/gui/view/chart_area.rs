//! The main area: how the chart is drawn, the chart, what its colours mean, and the details.

use std::sync::Arc;

use gpui::{Context, Div, MouseButton, Stateful, div, prelude::*, px};

use super::AtlasView;
use super::space::Space;
use crate::browser::Browser;
use crate::date;
use crate::gui::chart::{ChartStyle, Shape};
use crate::gui::palette::{ColorMode, LegendEntry};
use crate::gui::theme::Theme;
use crate::gui::widgets::{BAR_HEIGHT, ROW_HEIGHT, SMALL_SIZE, Tip, choice, swatch};

impl AtlasView {
    pub(super) fn chart_area(
        &self,
        browser: &Browser,
        space: &Space,
        theme: &Theme,
        cx: &Context<Self>,
    ) -> Div {
        let area = div().flex_1().min_w_0().h_full().flex().flex_col().child(self.view_bar(space, theme, cx));
        if browser.entries().is_empty() {
            return area.child(self.empty_folder(browser, theme, cx).flex_1().min_h_0());
        }
        area.child(self.chart(browser, theme, cx))
            .when(space.shows_legend, |area| area.child(self.legend(space, theme)))
            .when(space.shows_details, |area| area.child(self.details(browser, space, theme, cx)))
    }

    fn chart(&self, browser: &Browser, theme: &Theme, cx: &Context<Self>) -> Div {
        let style = ChartStyle {
            shape: self.shape,
            color_mode: self.color_mode,
            theme: *theme,
            selected: self.model.selected_node(),
            hovered: self.model.hovered,
            now: date::now(),
        };
        let insights = self.model.insights().map(Arc::clone);
        div()
            .flex_1()
            .min_h_0()
            .p(px(8.))
            .on_mouse_move(cx.listener(Self::on_chart_move))
            .on_mouse_exit(cx.listener(Self::on_chart_exit))
            .on_mouse_down(MouseButton::Left, cx.listener(Self::on_chart_click))
            .child(self.chart.element(Some(browser), insights, style))
    }

    fn view_bar(&self, space: &Space, theme: &Theme, cx: &Context<Self>) -> Div {
        let shapes = [Shape::Tiles, Shape::Rings].map(|shape| {
            choice(shape.label(), None, self.shape == shape, theme)
                .tooltip(Tip::new("Shape of the chart").with_shortcut("V".to_string()).show(theme))
                .on_click(cx.listener(move |view, _, _, cx| {
                    view.shape = shape;
                    cx.notify();
                }))
        });
        let modes = ColorMode::ALL.map(|mode| {
            choice(mode.label(), None, self.color_mode == mode, theme)
                .tooltip(Tip::new("What the colours mean").with_shortcut("C".to_string()).show(theme))
                .on_click(cx.listener(move |view, _, _, cx| {
                    view.color_mode = mode;
                    cx.notify();
                }))
        });
        let explanation = div().min_w_0().truncate().text_size(SMALL_SIZE).text_color(theme.muted);
        div()
            .flex_none()
            .h(BAR_HEIGHT)
            .px(px(8.))
            .flex()
            .items_center()
            .justify_between()
            .gap(px(16.))
            .border_b_1()
            .border_color(theme.border)
            .bg(theme.window)
            .child(group(shapes))
            .when(space.is_chart_wide, |bar| bar.child(explanation.child(self.shape.explanation())))
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap(px(4.))
                    .when(space.is_chart_wide, |bar| {
                        bar.child(div().text_size(SMALL_SIZE).text_color(theme.muted).child("Colour by"))
                    })
                    .child(group(modes)),
            )
    }

    fn legend(&self, space: &Space, theme: &Theme) -> Div {
        let entries = self.color_mode.legend().into_iter().enumerate();
        div()
            .flex_none()
            .h(ROW_HEIGHT)
            .px(px(12.))
            .flex()
            .items_center()
            .gap(if space.has_legend_names { px(16.) } else { px(8.) })
            .overflow_hidden()
            .text_size(SMALL_SIZE)
            .text_color(theme.muted)
            .children(entries.map(|(position, entry)| legend_entry(position, entry, space, theme)))
    }
}

fn group(choices: impl IntoIterator<Item = Stateful<Div>>) -> Div {
    div().flex().flex_none().gap(px(4.)).children(choices)
}

fn legend_entry(position: usize, entry: LegendEntry, space: &Space, theme: &Theme) -> Stateful<Div> {
    let item = div()
        .id(("legend", position))
        .flex()
        .flex_none()
        .items_center()
        .gap(px(4.))
        .child(swatch(entry.color));
    if space.has_legend_names {
        item.child(entry.label)
    } else {
        item.tooltip(Tip::new(entry.label).show(theme))
    }
}
