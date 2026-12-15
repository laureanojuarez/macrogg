use crate::ui::theme::{ACCENT_GOLD, BG_CARD, BORDER_SUBTLE, TEXT_MUTED};
use eframe::egui::{self, CornerRadius, RichText, Stroke};
use macrogg::application::state::{AppSettings, WorkerCommand};
use macrogg::domain::catalog::GameCatalog;
use macrogg::domain::engine::RecommendationEngine;
use macrogg::domain::models::{FlashKey, Role};
use tokio::sync::mpsc::UnboundedSender;

pub fn render_settings_bar(
    ui: &mut egui::Ui,
    settings: &mut AppSettings,
    tx: &UnboundedSender<WorkerCommand>,
) {
    let mut settings_changed = false;
    egui::Frame::NONE
        .fill(BG_CARD)
        .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(egui::Margin::symmetric(12, 8))
        .show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                settings_changed |= ui
                    .checkbox(&mut settings.auto_import_runes, "Auto Runas")
                    .changed();
                settings_changed |= ui
                    .checkbox(&mut settings.auto_import_build, "Auto Build")
                    .changed();
                settings_changed |= ui
                    .checkbox(&mut settings.auto_import_spells, "Auto Spells")
                    .changed();
                settings_changed |= ui
                    .checkbox(&mut settings.wait_for_full_draft, "Esperar 10 picks")
                    .on_hover_text(
                        "Estilo iTero: espera a que ambos equipos elijan los 10 campeones para optimizar e importar runas, build y spells según el matchup completo",
                    )
                    .changed();
                if !settings.wait_for_full_draft {
                    settings_changed |= ui
                        .checkbox(&mut settings.import_on_hover, "Al preseleccionar")
                        .on_hover_text(
                            "Si está desactivado, importa recién cuando fijás el campeón",
                        )
                        .changed();
                }

                ui.separator();
                ui.label(RichText::new("Flash:").size(12.0).color(TEXT_MUTED));
                settings_changed |= ui
                    .selectable_value(&mut settings.flash_key, FlashKey::D, "D")
                    .changed();
                settings_changed |= ui
                    .selectable_value(&mut settings.flash_key, FlashKey::F, "F")
                    .changed();

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .small_button("Recargar builds")
                        .on_hover_text("Recarga overrides desde data/builds.json")
                        .clicked()
                    {
                        let _ = tx.send(WorkerCommand::ReloadExternalBuilds);
                    }
                });
            });
        });

    if settings_changed {
        let _ = tx.send(WorkerCommand::UpdateSettings(settings.clone()));
    }
}

pub fn render_search_and_simulator(
    ui: &mut egui::Ui,
    catalog: &GameCatalog,
    search_query: &mut String,
    selected_role: &mut Role,
    show_simulator: &mut bool,
    tx: &UnboundedSender<WorkerCommand>,
) {
    ui.horizontal(|ui| {
        ui.label(RichText::new("Buscar:").size(12.5).color(TEXT_MUTED));
        let edit = ui.add(
            egui::TextEdit::singleline(search_query)
                .hint_text("Ej: Briar, Zed, Darius...")
                .desired_width(170.0),
        );

        egui::ComboBox::from_id_salt("role_selector")
            .selected_text(selected_role.label())
            .width(82.0)
            .show_ui(ui, |ui| {
                for role in Role::ALL {
                    if ui
                        .selectable_value(selected_role, role, role.label())
                        .clicked()
                    {
                        let _ = tx.send(WorkerCommand::SetRole(role));
                    }
                }
            });

        if ui
            .small_button(if *show_simulator {
                "Ocultar 5v5"
            } else {
                "Simular 5v5"
            })
            .on_hover_text("Probar el analizador de draft 10 campeones fuera de partida")
            .clicked()
        {
            *show_simulator = !*show_simulator;
        }

        if !search_query.trim().is_empty() && !catalog.champions_sorted.is_empty() {
            let q = search_query.trim().to_ascii_lowercase();
            let matches: Vec<_> = catalog
                .champions_sorted
                .iter()
                .filter(|c| {
                    c.name.to_ascii_lowercase().contains(&q)
                        || c.key_name.to_ascii_lowercase().contains(&q)
                })
                .take(5)
                .collect();

            if edit.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                if let Some(first) = matches.first() {
                    let role = RecommendationEngine::infer_default_role(first);
                    *selected_role = role;
                    let _ = tx.send(WorkerCommand::SelectManualChampion {
                        champ_id: first.id,
                        role,
                    });
                    search_query.clear();
                }
            }

            for champ in matches {
                if ui.small_button(&champ.name).clicked() {
                    let role = RecommendationEngine::infer_default_role(champ);
                    *selected_role = role;
                    let _ = tx.send(WorkerCommand::SelectManualChampion {
                        champ_id: champ.id,
                        role,
                    });
                    search_query.clear();
                }
            }
        }
    });

    if *show_simulator {
        ui.add_space(6.0);
        egui::Frame::NONE
            .fill(BG_CARD)
            .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
            .corner_radius(CornerRadius::same(6))
            .inner_margin(egui::Margin::symmetric(10, 6))
            .show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        RichText::new("Escenario 5v5:")
                            .strong()
                            .size(11.5)
                            .color(ACCENT_GOLD),
                    );
                    if ui.small_button("vs Poke + CC").clicked() {
                        send_sim(
                            tx,
                            &["Garen", "LeeSin", "Jinx", "Thresh"],
                            &["Teemo", "Amumu", "Lux", "Caitlyn", "Morgana"],
                            "vs Poke + CC (Teemo/Amumu/Lux/Caitlyn/Morgana)",
                        );
                    }
                    if ui.small_button("vs 3 Tanques + Curación").clicked() {
                        send_sim(
                            tx,
                            &["Ornn", "Ahri", "Jinx", "Nautilus"],
                            &["Aatrox", "Zac", "Sylas", "Samira", "Soraka"],
                            "vs Tanques + Curación (Aatrox/Zac/Sylas/Samira/Soraka)",
                        );
                    }
                    if ui.small_button("vs Full AD + Asesino").clicked() {
                        send_sim(
                            tx,
                            &["Ornn", "Viego", "Jinx", "Lulu"],
                            &["Darius", "LeeSin", "Zed", "Caitlyn", "Pyke"],
                            "vs Full AD + Asesino (Darius/LeeSin/Zed/Caitlyn/Pyke)",
                        );
                    }
                    if ui.small_button("Aliados Full AD + Escudos").clicked() {
                        send_sim(
                            tx,
                            &["Yasuo", "LeeSin", "Jinx", "Pyke"],
                            &["Shen", "Ivern", "Orianna", "Jinx", "Lulu"],
                            "Aliados Full AD vs Comp de Escudos (Shen/Ivern/Orianna/Lulu)",
                        );
                    }
                    if ui.small_button("Limpiar").clicked() {
                        let _ = tx.send(WorkerCommand::ClearSimulatedDraft);
                    }
                });
            });
    }
}

fn send_sim(tx: &UnboundedSender<WorkerCommand>, allies: &[&str], enemies: &[&str], label: &str) {
    let _ = tx.send(WorkerCommand::SimulateDraft {
        ally_keys: allies.iter().map(|s| s.to_string()).collect(),
        enemy_keys: enemies.iter().map(|s| s.to_string()).collect(),
        label: label.to_string(),
    });
}
