use crate::ui::icons::IconCache;
use crate::ui::theme::{
    pill_badge, render_icon_box, ACCENT_CYAN, ACCENT_GOLD, ACCENT_GREEN, BG_CARD, BORDER_SUBTLE,
    TEXT_MUTED,
};
use eframe::egui::{self, Color32, CornerRadius, RichText, Stroke, Vec2};
use macrogg::application::state::{AppSettings, WorkerCommand};
use macrogg::domain::catalog::GameCatalog;
use macrogg::domain::models::BuildRecommendation;
use tokio::sync::mpsc::UnboundedSender;

#[allow(clippy::too_many_arguments)]
pub fn render_hero_card(
    ui: &mut egui::Ui,
    ctx: &egui::Context,
    icons: &mut IconCache,
    rec: &BuildRecommendation,
    catalog: &GameCatalog,
    settings: &AppSettings,
    lcu_connected: bool,
    in_champ_select: bool,
    tx: &UnboundedSender<WorkerCommand>,
) {
    egui::Frame::NONE
        .fill(BG_CARD)
        .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(egui::Margin::same(12))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                let champ_key = format!("champ_{}_{}", catalog.patch, rec.champion_key);
                let champ_tex = icons.get_or_load(
                    ctx,
                    &champ_key,
                    catalog.champion_icon_url(&rec.champion_key),
                );
                render_icon_box(ui, champ_tex, 54.0, ACCENT_GOLD, &rec.champion_name);

                ui.add_space(6.0);

                ui.vertical(|ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(&rec.champion_name)
                                .strong()
                                .size(21.0)
                                .color(Color32::WHITE),
                        );
                        pill_badge(
                            ui,
                            rec.role.label(),
                            Color32::from_rgb(26, 54, 92),
                            ACCENT_CYAN,
                        );
                        let is_fav = settings
                            .favorite_champions
                            .iter()
                            .any(|k| k.eq_ignore_ascii_case(&rec.champion_key));
                        if ui
                            .small_button(if is_fav {
                                "★ En tu pool"
                            } else {
                                "☆ Favorito"
                            })
                            .on_hover_text("Agrega o quita este campeón de tu Champion Pool")
                            .clicked()
                        {
                            let _ = tx.send(WorkerCommand::ToggleFavoriteChampion(
                                rec.champion_key.clone(),
                            ));
                        }
                        if ui
                            .small_button("OneTricks ↗")
                            .on_hover_text("Abrir builds OTP en onetricks.gg")
                            .clicked()
                        {
                            let url = format!(
                                "https://www.onetricks.gg/es/champions/builds/{}",
                                rec.champion_key
                            );
                            ctx.open_url(egui::OpenUrl::new_tab(url));
                        }
                    });

                    ui.add_space(2.0);
                    ui.horizontal_wrapped(|ui| {
                        ui.label(
                            RichText::new(format!("{} · {}", rec.archetype_label, rec.source_label))
                                .size(12.0)
                                .color(TEXT_MUTED),
                        );
                        if let Some(ref stats) = rec.meta_stats_label {
                            pill_badge(ui, stats, Color32::from_rgb(22, 56, 38), ACCENT_GREEN);
                        }
                    });
                });

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let btn_all = ui
                        .add_enabled(
                            lcu_connected,
                            egui::Button::new(
                                RichText::new("Importar Todo")
                                    .strong()
                                    .color(Color32::WHITE),
                            )
                            .fill(Color32::from_rgb(36, 102, 190))
                            .min_size(Vec2::new(104.0, 30.0)),
                        )
                        .on_disabled_hover_text("Abrí League of Legends para importar");
                    if btn_all.clicked() {
                        let _ = tx.send(WorkerCommand::ImportAllNow);
                    }

                    let btn_spells = ui
                        .add_enabled(
                            lcu_connected && in_champ_select,
                            egui::Button::new("Spells").min_size(Vec2::new(50.0, 30.0)),
                        )
                        .on_disabled_hover_text("Disponible al estar en Champ Select");
                    if btn_spells.clicked() {
                        let _ = tx.send(WorkerCommand::ImportSpellsNow);
                    }

                    let btn_build = ui.add_enabled(
                        lcu_connected,
                        egui::Button::new("Build").min_size(Vec2::new(48.0, 30.0)),
                    );
                    if btn_build.clicked() {
                        let _ = tx.send(WorkerCommand::ImportBuildNow);
                    }

                    let btn_runes = ui.add_enabled(
                        lcu_connected,
                        egui::Button::new("Runas").min_size(Vec2::new(50.0, 30.0)),
                    );
                    if btn_runes.clicked() {
                        let _ = tx.send(WorkerCommand::ImportRunesNow);
                    }
                });
            });
        });
}
