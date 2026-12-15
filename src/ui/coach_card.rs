use crate::ui::icons::IconCache;
use crate::ui::theme::{
    pill_badge, render_icon_box, ACCENT_CYAN, ACCENT_GOLD, ACCENT_GREEN, BG_CARD, BG_SLOT,
    BORDER_SUBTLE, TEXT_MUTED,
};
use eframe::egui::{self, Color32, CornerRadius, RichText, Stroke};
use macrogg::application::state::{AppSettings, WorkerCommand};
use macrogg::domain::catalog::GameCatalog;
use macrogg::domain::models::DraftCoachReport;
use tokio::sync::mpsc::UnboundedSender;

pub fn render_draft_coach_card(
    ui: &mut egui::Ui,
    ctx: &egui::Context,
    icons: &mut IconCache,
    coach: &DraftCoachReport,
    catalog: &GameCatalog,
    settings: &mut AppSettings,
    tx: &UnboundedSender<WorkerCommand>,
) {
    egui::Frame::NONE
        .fill(BG_CARD)
        .stroke(Stroke::new(1.0_f32, ACCENT_GOLD))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(egui::Margin::same(12))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    RichText::new(format!(
                        "COACH DE DRAFT · MEJORES PICKS PARA {}",
                        coach.role.label().to_uppercase()
                    ))
                    .strong()
                    .size(12.0)
                    .color(ACCENT_GOLD),
                );
                if let Some(ref opp) = coach.lane_opponent_name {
                    pill_badge(
                        ui,
                        &format!("Counter vs {}", opp),
                        Color32::from_rgb(64, 28, 36),
                        Color32::from_rgb(255, 155, 155),
                    );
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let mut only_fav = settings.only_favorite_pool;
                    let fav_count = settings.favorite_champions.len();
                    let cb = ui
                        .add_enabled(
                            fav_count > 0,
                            egui::Checkbox::new(
                                &mut only_fav,
                                format!("★ Solo mi pool ({})", fav_count),
                            ),
                        )
                        .on_disabled_hover_text(
                            "Marcá campeones con ☆ para armar tu Champion Pool",
                        );
                    if cb.changed() {
                        settings.only_favorite_pool = only_fav;
                        let _ = tx.send(WorkerCommand::UpdateSettings(settings.clone()));
                    }
                });
            });

            ui.add_space(6.0);

            for (idx, pick) in coach.picks.iter().enumerate() {
                if idx > 0 {
                    ui.add_space(4.0);
                }
                egui::Frame::NONE
                    .fill(BG_SLOT)
                    .stroke(Stroke::new(
                        1.0_f32,
                        if pick.is_direct_counter {
                            Color32::from_rgb(80, 145, 105)
                        } else {
                            BORDER_SUBTLE
                        },
                    ))
                    .corner_radius(CornerRadius::same(7))
                    .inner_margin(egui::Margin::symmetric(8, 6))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            let key = format!("champ_{}_{}", catalog.patch, pick.champion_key);
                            let tex = icons.get_or_load(
                                ctx,
                                &key,
                                catalog.champion_icon_url(&pick.champion_key),
                            );
                            let border = if pick.tier == "S+" {
                                ACCENT_GOLD
                            } else if pick.is_direct_counter {
                                ACCENT_GREEN
                            } else {
                                BORDER_SUBTLE
                            };
                            render_icon_box(ui, tex, 34.0, border, &pick.champion_name);

                            ui.vertical(|ui| {
                                ui.horizontal_wrapped(|ui| {
                                    ui.label(
                                        RichText::new(format!(
                                            "#{}. {}",
                                            idx + 1,
                                            pick.champion_name
                                        ))
                                        .strong()
                                        .size(13.5)
                                        .color(Color32::WHITE),
                                    );

                                    let (t_bg, t_fg) = match pick.tier {
                                        "S+" => (Color32::from_rgb(72, 56, 20), ACCENT_GOLD),
                                        "S" => (Color32::from_rgb(22, 62, 42), ACCENT_GREEN),
                                        _ => (Color32::from_rgb(24, 48, 78), ACCENT_CYAN),
                                    };
                                    pill_badge(
                                        ui,
                                        &format!("{} · {}", pick.tier, pick.score),
                                        t_bg,
                                        t_fg,
                                    );

                                    if pick.is_direct_counter {
                                        pill_badge(
                                            ui,
                                            "COUNTER",
                                            Color32::from_rgb(24, 66, 46),
                                            ACCENT_GREEN,
                                        );
                                    }
                                    if let Some(wr) = pick.meta_winrate {
                                        ui.label(
                                            RichText::new(format!("{:.1}% WR", wr))
                                                .size(11.0)
                                                .color(TEXT_MUTED),
                                        );
                                    }
                                });

                                ui.label(
                                    RichText::new(pick.reasons.join("  ·  "))
                                        .size(11.5)
                                        .color(Color32::from_rgb(206, 216, 232)),
                                );
                            });

                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if ui.small_button("Ver build").clicked() {
                                        let _ = tx.send(WorkerCommand::SelectManualChampion {
                                            champ_id: pick.champion_id,
                                            role: coach.role,
                                        });
                                    }
                                    let star = if pick.in_user_pool { "★" } else { "☆" };
                                    if ui
                                        .small_button(star)
                                        .on_hover_text("Agregar/quitar de tu Champion Pool")
                                        .clicked()
                                    {
                                        let _ = tx.send(WorkerCommand::ToggleFavoriteChampion(
                                            pick.champion_key.clone(),
                                        ));
                                    }
                                },
                            );
                        });
                    });
            }
        });
}
