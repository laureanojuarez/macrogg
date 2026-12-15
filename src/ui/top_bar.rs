use crate::ui::theme::{
    pill_badge, ACCENT_GOLD, ACCENT_GREEN, BG_BAR, BG_SLOT, BORDER_SUBTLE, TEXT_MUTED,
};
use eframe::egui::{self, Color32, RichText, Stroke, ViewportCommand};
use macrogg::domain::models::{format_gameflow_phase, SummonerProfile};
use std::collections::VecDeque;

pub fn render_top_bar(
    ctx: &egui::Context,
    lcu_connected: bool,
    summoner: Option<&SummonerProfile>,
    gameflow_phase: &str,
    in_champ_select: bool,
    catalog_status: &str,
    always_on_top: &mut bool,
) {
    egui::TopBottomPanel::top("top_bar")
        .frame(
            egui::Frame::NONE
                .fill(BG_BAR)
                .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
                .inner_margin(egui::Margin::symmetric(14, 9)),
        )
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("MACRO.GG")
                        .strong()
                        .size(15.5)
                        .color(ACCENT_GOLD),
                );
                ui.separator();

                let (dot_color, conn_text) = if lcu_connected {
                    let phase_label = if in_champ_select {
                        "En Champ Select"
                    } else {
                        format_gameflow_phase(gameflow_phase)
                    };
                    if let Some(sum) = summoner {
                        (
                            ACCENT_GREEN,
                            format!(
                                "{} (Nv. {}) · {}",
                                sum.formatted_name(),
                                sum.summoner_level,
                                phase_label
                            ),
                        )
                    } else {
                        (ACCENT_GREEN, format!("LoL Conectado · {}", phase_label))
                    }
                } else {
                    (TEXT_MUTED, "Esperando LoL...".to_string())
                };

                ui.label(RichText::new("●").color(dot_color));
                ui.label(
                    RichText::new(conn_text)
                        .strong()
                        .size(12.5)
                        .color(Color32::from_rgb(230, 236, 246)),
                );

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .checkbox(always_on_top, "Fijar")
                        .on_hover_text("Mantener ventana siempre encima")
                        .changed()
                    {
                        let level = if *always_on_top {
                            egui::WindowLevel::AlwaysOnTop
                        } else {
                            egui::WindowLevel::Normal
                        };
                        ctx.send_viewport_cmd(ViewportCommand::WindowLevel(level));
                    }

                    pill_badge(ui, catalog_status, BG_SLOT, TEXT_MUTED);
                });
            });
        });
}

pub fn render_bottom_bar(
    ctx: &egui::Context,
    status_line: &str,
    status_is_error: bool,
    logs: &VecDeque<String>,
    show_logs: &mut bool,
) {
    egui::TopBottomPanel::bottom("bottom_bar")
        .frame(
            egui::Frame::NONE
                .fill(BG_BAR)
                .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
                .inner_margin(egui::Margin::symmetric(14, 7)),
        )
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                let color = if status_is_error {
                    Color32::from_rgb(255, 115, 115)
                } else {
                    ACCENT_GREEN
                };
                ui.label(RichText::new(status_line).size(12.0).color(color));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .small_button(if *show_logs { "Ocultar log" } else { "Log" })
                        .clicked()
                    {
                        *show_logs = !*show_logs;
                    }
                });
            });

            if *show_logs && !logs.is_empty() {
                ui.separator();
                egui::ScrollArea::vertical()
                    .max_height(80.0)
                    .show(ui, |ui| {
                        for entry in logs {
                            ui.label(RichText::new(entry).size(11.0).color(TEXT_MUTED));
                        }
                    });
            }
        });
}
