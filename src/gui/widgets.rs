//! Buttons, tooltips and other parts that look the same everywhere in the window.

use gpui::{
    AnyElement, AnyView, App, ClickEvent, Context, Div, FontWeight, Hsla, Pixels, SharedString, Stateful,
    Window, div, prelude::*, px,
};

use super::icons::Icon;
use super::theme::Theme;

/// For the size of the open folder.
pub const DISPLAY_SIZE: Pixels = px(32.);
pub const TITLE_SIZE: Pixels = px(20.);
pub const SECTION_SIZE: Pixels = px(14.);
pub const BODY_SIZE: Pixels = px(13.);
pub const SMALL_SIZE: Pixels = px(12.);
pub const CONTROL_HEIGHT: Pixels = px(32.);
pub const ICON_SIZE: Pixels = px(16.);
const CONTROL_RADIUS: Pixels = px(8.);
const PANEL_RADIUS: Pixels = px(16.);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonKind {
    Primary,
    Secondary,
    /// Without a frame, for small actions next to text.
    Quiet,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Availability {
    Enabled,
    Disabled,
}

/// A button with an icon. The label can be left out where space is short.
pub struct Button {
    pub id: &'static str,
    pub kind: ButtonKind,
    pub icon: Icon,
    pub label: Option<&'static str>,
    pub tip: Tip,
    pub availability: Availability,
}

struct ButtonColors {
    background: Hsla,
    hover: Hsla,
    border: Hsla,
    text: Hsla,
}

impl ButtonColors {
    fn new(kind: ButtonKind, theme: &Theme) -> Self {
        let filled = |color: Hsla, text| Self {
            background: color,
            hover: color.blend(theme.text.opacity(0.12)),
            border: color,
            text,
        };
        match kind {
            ButtonKind::Primary => filled(theme.accent, theme.accent_text),
            ButtonKind::Secondary => Self {
                background: theme.surface,
                hover: theme.background,
                border: theme.border,
                text: theme.text,
            },
            ButtonKind::Quiet => Self {
                background: theme.surface.opacity(0.),
                hover: theme.border,
                border: theme.surface.opacity(0.),
                text: theme.text,
            },
        }
    }
}

impl Button {
    pub fn draw(
        self,
        theme: &Theme,
        on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Stateful<Div> {
        let colors = ButtonColors::new(self.kind, theme);
        let (hover, focus) = (colors.hover, theme.text);
        let name = self.label.map_or_else(|| self.tip.text.clone(), SharedString::from);
        div()
            .id(self.id)
            .aria_label(name)
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .gap(px(8.))
            .h(CONTROL_HEIGHT)
            .min_w(CONTROL_HEIGHT)
            .when(self.label.is_some(), |button| button.px(px(12.)))
            .rounded(CONTROL_RADIUS)
            .border_1()
            .border_color(colors.border)
            .bg(colors.background)
            .text_color(colors.text)
            .font_weight(FontWeight::MEDIUM)
            .child(self.icon.draw(ICON_SIZE, colors.text))
            .children(self.label)
            .tooltip(self.tip.show(theme))
            .map(|button| match self.availability {
                Availability::Disabled => button.opacity(0.4),
                Availability::Enabled => button
                    .tab_index(0)
                    .cursor_pointer()
                    .hover(move |style| style.bg(hover))
                    .active(|style| style.opacity(0.75))
                    .focus_visible(move |style| style.border_color(focus))
                    .on_click(on_click),
            })
    }
}

/// The text of a tooltip and the keys that do the same as a click.
#[derive(Clone)]
pub struct Tip {
    text: SharedString,
    shortcut: Option<SharedString>,
}

struct TipView {
    tip: Tip,
    theme: Theme,
}

impl Tip {
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self { text: text.into(), shortcut: None }
    }

    pub fn with_shortcut(self, shortcut: String) -> Self {
        Self { shortcut: Some(shortcut.into()), ..self }
    }

    pub fn show(self, theme: &Theme) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
        let theme = *theme;
        move |_, cx| cx.new(|_| TipView { tip: self.clone(), theme }).into()
    }
}

impl Render for TipView {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let theme = &self.theme;
        div()
            .max_w(px(420.))
            .flex()
            .items_center()
            .gap(px(8.))
            .px(px(8.))
            .py(px(4.))
            .rounded(CONTROL_RADIUS)
            .border_1()
            .border_color(theme.border)
            .bg(theme.surface)
            .font_family(theme.fonts.text)
            .text_size(SMALL_SIZE)
            .text_color(theme.text)
            .child(div().min_w_0().child(self.tip.text.clone()))
            .children(self.tip.shortcut.clone().map(|keys| key_label(keys, theme)))
    }
}

/// A small label with the keys of a command.
pub fn key_label(keys: SharedString, theme: &Theme) -> Div {
    div()
        .flex_none()
        .px(px(4.))
        .rounded(px(4.))
        .border_1()
        .border_color(theme.border)
        .text_size(px(11.))
        .text_color(theme.muted)
        .child(keys)
}

/// The frame of everything that floats above the chart.
pub fn floating(theme: &Theme) -> Div {
    div()
        .rounded(PANEL_RADIUS)
        .border_1()
        .border_color(theme.border)
        .bg(theme.panel)
        .shadow_md()
        .overflow_hidden()
}

/// One of several choices beside each other.
pub fn segment(label: &'static str, is_chosen: bool, theme: &Theme) -> Stateful<Div> {
    choice(label, is_chosen, theme).child(label)
}

fn choice(label: &'static str, is_chosen: bool, theme: &Theme) -> Stateful<Div> {
    let (hover, focus) = (theme.border, theme.text);
    div()
        .id(label)
        .tab_index(0)
        .flex()
        .items_center()
        .h(px(28.))
        .px(px(12.))
        .rounded(px(8.))
        .border_1()
        .border_color(focus.opacity(0.))
        .cursor_pointer()
        .focus_visible(move |style| style.border_color(focus))
        .map(|segment| {
            if is_chosen {
                segment.bg(theme.accent).text_color(theme.accent_text).font_weight(FontWeight::MEDIUM)
            } else {
                segment.hover(move |style| style.bg(hover))
            }
        })
}

/// A choice that can stand in several lines, with an optional colour.
pub fn chip(label: &'static str, color: Option<Hsla>, is_chosen: bool, theme: &Theme) -> Stateful<Div> {
    let dot = |color| div().size(px(8.)).flex_none().rounded_full().bg(color);
    choice(label, is_chosen, theme)
        .gap(px(8.))
        .when(!is_chosen, |chip| chip.border_color(theme.border))
        .children(color.map(dot))
        .child(label)
}

pub fn section_title(text: impl Into<SharedString>) -> Div {
    div().text_size(SECTION_SIZE).font_weight(FontWeight::SEMIBOLD).truncate().child(text.into())
}

/// Fills an area that has nothing else to show: what happened, why, and what can be done.
pub fn empty_state(
    icon: impl IntoElement,
    title: impl Into<SharedString>,
    text: impl Into<SharedString>,
    actions: Vec<AnyElement>,
    theme: &Theme,
) -> Div {
    let icon_frame = div().flex_none().flex().items_center().justify_center().size(px(56.)).rounded_full();
    div()
        .size_full()
        .px(px(16.))
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(8.))
        .child(icon_frame.bg(theme.background).child(icon))
        .child(section_title(title).flex_none().max_w_full())
        .child(div().flex_none().max_w(px(420.)).text_center().text_color(theme.muted).child(text.into()))
        .child(div().flex().flex_wrap().justify_center().gap(px(8.)).pt(px(8.)).children(actions))
}
