use crate::ui::MacroGgView;
use crate::ui::theme::{
    accent_gold, accent_green, accent_red, bg_bar, bg_slot, border_subtle, pill_badge,
    small_button, text_muted, text_primary, toggle_chip, tooltip_view,
};
use gpui::{
    Context, Div, FontWeight, ParentElement, Styled, div, prelude::*, px,
};
use macrogg::domain::models::{SummonerProfile, format_gameflow_phase};
use macrogg::infrastructure::window_pin::set_always_on_top;
use std::collections::VecDeque;

#[allow(clippy::too_many_arguments)]
pub fn render_top_bar(
    lcu_connected: bool,
    summoner: Option<&SummonerProfile>,
    gameflow_phase: &str,
    in_champ_select: bool,
    catalog_status: &str,
    always_on_top: bool,
    cx: &mut Context<MacroGgView>,
) -> Div {
    let (dot_color, conn_text) = if lcu_connected {
        let phase_label = if in_champ_select {
            "En Champ Select"
        } else {
            format_gameflow_phase(gameflow_phase)
        };
        if let Some(sum) = summoner {
            (
                accent_green(),
                format!(
                    "{} (Nv. {}) · {}",
                    sum.formatted_name(),
                    sum.summoner_level,
                    phase_label
                ),
            )
        } else {
            (accent_green(), format!("LoL Conectado · {}", phase_label))
        }
    } else {
        (text_muted(), "Esperando LoL...".to_string())
    };

    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_between()
        .w_full()
        .px(px(14.0))
        .py(px(9.0))
        .bg(bg_bar())
        .border_b_1()
        .border_color(border_subtle())
        .gap(px(10.0))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(10.0))
                .min_w_0()
                .child(
                    div()
                        .flex_none()
                        .text_size(px(15.0))
                        .font_weight(FontWeight::BOLD)
                        .text_color(accent_gold())
                        .child("MACRO.GG"),
                )
                .child(div().flex_none().w(px(1.0)).h(px(16.0)).bg(border_subtle()))
                .child(
                    div()
                        .flex_none()
                        .size(px(8.0))
                        .rounded(px(4.0))
                        .bg(dot_color),
                )
                .child(
                    div()
                        .text_size(px(12.5))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(text_primary())
                        .truncate()
                        .child(conn_text),
                ),
        )
        .child(
            div()
                .flex()
                .flex_none()
                .items_center()
                .gap(px(8.0))
                .child(pill_badge(
                    catalog_status.to_string(),
                    bg_slot(),
                    text_muted(),
                ))
                .child(
                    toggle_chip("pin-window-btn", "Fijar", always_on_top, true)
                        .tooltip(tooltip_view("Mantener ventana siempre encima"))
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.always_on_top = !this.always_on_top;
                            set_always_on_top(window, this.always_on_top);
                            cx.notify();
                        })),
                ),
        )
}

pub fn render_bottom_bar(
    status_line: &str,
    status_is_error: bool,
    logs: &VecDeque<String>,
    show_logs: bool,
    cx: &mut Context<MacroGgView>,
) -> Div {
    let status_color = if status_is_error {
        accent_red()
    } else {
        accent_green()
    };

    let mut bar = div()
        .flex()
        .flex_col()
        .flex_none()
        .w_full()
        .px(px(14.0))
        .py(px(7.0))
        .bg(bg_bar())
        .border_t_1()
        .border_color(border_subtle())
        .gap(px(6.0))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(10.0))
                .child(
                    div()
                        .text_size(px(12.0))
                        .text_color(status_color)
                        .truncate()
                        .child(status_line.to_string()),
                )
                .child(
                    small_button(
                        "toggle-logs-btn",
                        if show_logs { "Ocultar log" } else { "Log" },
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.show_logs = !this.show_logs;
                        cx.notify();
                    })),
                ),
        );

    if show_logs && !logs.is_empty() {
        let mut list = div()
            .id("logs-scroll-area")
            .flex()
            .flex_col()
            .gap(px(2.0))
            .max_h(px(88.0))
            .overflow_y_scroll()
            .pt(px(5.0))
            .border_t_1()
            .border_color(border_subtle());

        for entry in logs {
            list = list.child(
                div()
                    .text_size(px(11.0))
                    .text_color(text_muted())
                    .child(entry.clone()),
            );
        }
        bar = bar.child(list);
    }

    bar
}
