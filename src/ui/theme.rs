use gpui::{
    AnyElement, AnyView, App, Context, Div, Hsla, IntoElement, ParentElement, Render, SharedString,
    Stateful, Styled, Window, div, img, prelude::*, px, rgb, rgba,
};
use std::path::PathBuf;

// Hextech-inspired dark palette (high contrast, minimal visual noise)
pub fn bg_deep() -> Hsla {
    rgb(0x0b0e14).into()
}
pub fn bg_bar() -> Hsla {
    rgb(0x10141d).into()
}
pub fn bg_card() -> Hsla {
    rgb(0x141924).into()
}
pub fn bg_draft_card() -> Hsla {
    rgb(0x151e2e).into()
}
pub fn bg_slot() -> Hsla {
    rgb(0x1c2230).into()
}
pub fn bg_slot_hover() -> Hsla {
    rgb(0x2a3448).into()
}
pub fn bg_input() -> Hsla {
    rgb(0x0d111a).into()
}
pub fn border_subtle() -> Hsla {
    rgb(0x262f40).into()
}
pub fn accent_gold() -> Hsla {
    rgb(0xd4af5f).into()
}
pub fn accent_cyan() -> Hsla {
    rgb(0x58b2ff).into()
}
pub fn accent_green() -> Hsla {
    rgb(0x4cd976).into()
}
pub fn accent_red() -> Hsla {
    rgb(0xff7373).into()
}
pub fn accent_blue_btn() -> Hsla {
    rgb(0x2466be).into()
}
pub fn accent_blue_btn_hover() -> Hsla {
    rgb(0x2f78d8).into()
}
pub fn text_primary() -> Hsla {
    rgb(0xf0f4fb).into()
}
pub fn text_secondary() -> Hsla {
    rgb(0xd4dce8).into()
}
pub fn text_muted() -> Hsla {
    rgb(0x8e9aae).into()
}

pub struct TextTooltip {
    text: SharedString,
}

impl Render for TextTooltip {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .px(px(9.0))
            .py(px(6.0))
            .max_w(px(300.0))
            .bg(rgb(0x0d121c))
            .border_1()
            .border_color(border_subtle())
            .rounded(px(6.0))
            .shadow_md()
            .text_color(text_primary())
            .text_size(px(11.5))
            .line_height(px(16.0))
            .child(self.text.clone())
    }
}

pub fn tooltip_view(text: impl Into<SharedString>) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    let text: SharedString = text.into();
    move |_window: &mut Window, cx: &mut App| {
        let content = text.clone();
        cx.new(|_| TextTooltip { text: content }).into()
    }
}

pub fn icon_box(
    id: impl Into<SharedString>,
    path: Option<PathBuf>,
    size_px: f32,
    border: Hsla,
    tooltip: impl Into<SharedString>,
) -> AnyElement {
    let inner: AnyElement = if let Some(p) = path {
        img(p)
            .size(px(size_px))
            .rounded(px(5.0))
            .into_any_element()
    } else {
        div()
            .size(px(size_px))
            .rounded(px(5.0))
            .bg(bg_slot())
            .into_any_element()
    };

    let tip: SharedString = tooltip.into();
    let el = div()
        .id(id.into())
        .flex_none()
        .p(px(1.5))
        .bg(bg_slot())
        .border_1()
        .border_color(border)
        .rounded(px(6.0))
        .child(inner);

    if tip.is_empty() {
        el.into_any_element()
    } else {
        el.tooltip(tooltip_view(tip)).into_any_element()
    }
}

pub fn pill_badge(text: impl Into<SharedString>, bg: Hsla, fg: Hsla) -> Div {
    div()
        .flex_none()
        .px(px(8.0))
        .py(px(2.0))
        .bg(bg)
        .rounded(px(10.0))
        .text_size(px(11.0))
        .font_weight(gpui::FontWeight::SEMIBOLD)
        .text_color(fg)
        .child(text.into())
}

pub fn card_frame(title: impl Into<SharedString>, body: impl IntoElement) -> Div {
    div()
        .flex()
        .flex_col()
        .w_full()
        .p(px(12.0))
        .bg(bg_card())
        .border_1()
        .border_color(border_subtle())
        .rounded(px(10.0))
        .gap(px(6.0))
        .child(
            div()
                .text_size(px(11.0))
                .font_weight(gpui::FontWeight::BOLD)
                .text_color(text_muted())
                .child(title.into()),
        )
        .child(div().w_full().h(px(1.0)).bg(border_subtle()))
        .child(body)
}

pub fn small_button(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Stateful<Div> {
    div()
        .id(id.into())
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .px(px(9.0))
        .py(px(4.0))
        .bg(bg_slot())
        .hover(|s| s.bg(bg_slot_hover()).border_color(accent_cyan()))
        .active(|s| s.bg(rgba(0x344460ff)))
        .border_1()
        .border_color(border_subtle())
        .rounded(px(6.0))
        .cursor_pointer()
        .text_size(px(11.5))
        .font_weight(gpui::FontWeight::MEDIUM)
        .text_color(text_secondary())
        .child(label.into())
}

pub fn toggle_chip(
    id: impl Into<SharedString>,
    label: impl Into<SharedString>,
    active: bool,
    enabled: bool,
) -> Stateful<Div> {
    let check = if active { "☑" } else { "☐" };
    let text = format!("{} {}", check, label.into());
    let base = div()
        .id(id.into())
        .flex_none()
        .flex()
        .items_center()
        .px(px(8.0))
        .py(px(4.0))
        .rounded(px(6.0))
        .border_1()
        .text_size(px(11.5))
        .font_weight(gpui::FontWeight::MEDIUM)
        .child(text);

    if !enabled {
        base.bg(bg_bar())
            .border_color(border_subtle())
            .text_color(rgba(0x8e9aae77))
    } else if active {
        base.bg(rgb(0x1b2b42))
            .border_color(accent_cyan())
            .text_color(text_primary())
            .hover(|s| s.bg(rgb(0x233856)))
            .cursor_pointer()
    } else {
        base.bg(bg_slot())
            .border_color(border_subtle())
            .text_color(text_muted())
            .hover(|s| s.bg(bg_slot_hover()).text_color(text_secondary()))
            .cursor_pointer()
    }
}
