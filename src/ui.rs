use crate::state::{AppSettings, AppState, WorkerCommand};
use eframe::egui::{self, Color32, CornerRadius, RichText, Stroke, Vec2, ViewportCommand};
use macrogg::ddragon::GameCatalog;
use macrogg::engine::types::{ItemEntry, Role};
use macrogg::lcu::format_gameflow_phase;
use macrogg::lcu::spells::{order_spells_for_flash_key, summoner_spell_name, FlashKey};
use std::sync::{Arc, RwLock};
use tokio::sync::mpsc::UnboundedSender;

pub struct MacroGgApp {
    state: Arc<RwLock<AppState>>,
    tx: UnboundedSender<WorkerCommand>,
    search_query: String,
    selected_role: Role,
    always_on_top: bool,
    show_logs: bool,
}

impl MacroGgApp {
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        state: Arc<RwLock<AppState>>,
        tx: UnboundedSender<WorkerCommand>,
    ) -> Self {
        configure_dark_theme(&cc.egui_ctx);
        Self {
            state,
            tx,
            search_query: String::new(),
            selected_role: Role::Mid,
            always_on_top: false,
            show_logs: false,
        }
    }
}

fn configure_dark_theme(ctx: &egui::Context) {
    let mut visuals = egui::Visuals::dark();
    visuals.window_fill = Color32::from_rgb(15, 18, 24);
    visuals.panel_fill = Color32::from_rgb(15, 18, 24);
    visuals.faint_bg_color = Color32::from_rgb(22, 26, 35);
    visuals.extreme_bg_color = Color32::from_rgb(10, 12, 16);
    visuals.widgets.noninteractive.bg_fill = Color32::from_rgb(24, 29, 39);
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, Color32::from_rgb(42, 49, 64));
    visuals.widgets.inactive.bg_fill = Color32::from_rgb(30, 36, 48);
    visuals.widgets.hovered.bg_fill = Color32::from_rgb(44, 54, 72);
    visuals.selection.bg_fill = Color32::from_rgb(42, 118, 210);
    ctx.set_visuals(visuals);
}

impl eframe::App for MacroGgApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Snapshot minimal data from shared state without holding the lock during painting
        let (
            lcu_connected,
            summoner,
            gameflow_phase,
            in_champ_select,
            catalog,
            catalog_status,
            mut settings,
            recommendation,
            status_line,
            status_is_error,
            logs,
        ) = {
            let guard = self.state.read().unwrap();
            (
                guard.lcu_connected,
                guard.summoner.clone(),
                guard.gameflow_phase.clone(),
                guard.in_champ_select,
                guard.catalog.clone(),
                guard.catalog_status.clone(),
                guard.settings.clone(),
                guard.recommendation.clone(),
                guard.status_line.clone(),
                guard.status_is_error,
                guard.logs.clone(),
            )
        };

        if let Some(ref rec) = recommendation {
            if in_champ_select {
                self.selected_role = rec.role;
            }
        }

        // Top Bar: Status + Patch + Always on top
        egui::TopBottomPanel::top("top_bar")
            .frame(
                egui::Frame::NONE
                    .fill(Color32::from_rgb(19, 23, 31))
                    .inner_margin(egui::Margin::symmetric(12, 8)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("MACRO.GG")
                            .strong()
                            .size(15.0)
                            .color(Color32::from_rgb(100, 185, 255)),
                    );

                    ui.separator();

                    let (dot_color, conn_text) = if lcu_connected {
                        let phase_label = if in_champ_select {
                            "En Champ Select"
                        } else {
                            format_gameflow_phase(&gameflow_phase)
                        };
                        if let Some(ref sum) = summoner {
                            (
                                Color32::from_rgb(76, 217, 100),
                                format!(
                                    "{} (Nv. {}) · {}",
                                    sum.formatted_name(),
                                    sum.summoner_level,
                                    phase_label
                                ),
                            )
                        } else {
                            (
                                Color32::from_rgb(76, 217, 100),
                                format!("LoL Conectado · {}", phase_label),
                            )
                        }
                    } else {
                        (
                            Color32::from_rgb(150, 158, 172),
                            "Esperando LoL...".to_string(),
                        )
                    };

                    ui.label(RichText::new("●").color(dot_color));
                    ui.label(RichText::new(conn_text).strong().size(12.5));

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui
                            .checkbox(&mut self.always_on_top, "Fijar")
                            .on_hover_text("Mantener ventana siempre encima")
                            .changed()
                        {
                            let level = if self.always_on_top {
                                egui::WindowLevel::AlwaysOnTop
                            } else {
                                egui::WindowLevel::Normal
                            };
                            ctx.send_viewport_cmd(ViewportCommand::WindowLevel(level));
                        }

                        ui.label(
                            RichText::new(&catalog_status)
                                .size(11.5)
                                .color(Color32::from_rgb(140, 150, 168)),
                        );
                    });
                });
            });

        // Bottom Bar: Live status + expandable log
        egui::TopBottomPanel::bottom("bottom_bar")
            .frame(
                egui::Frame::NONE
                    .fill(Color32::from_rgb(19, 23, 31))
                    .inner_margin(egui::Margin::symmetric(12, 6)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    let color = if status_is_error {
                        Color32::from_rgb(255, 110, 110)
                    } else {
                        Color32::from_rgb(130, 215, 155)
                    };
                    ui.label(RichText::new(&status_line).size(12.0).color(color));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui
                            .small_button(if self.show_logs {
                                "Ocultar log"
                            } else {
                                "Log"
                            })
                            .clicked()
                        {
                            self.show_logs = !self.show_logs;
                        }
                    });
                });

                if self.show_logs && !logs.is_empty() {
                    ui.separator();
                    egui::ScrollArea::vertical()
                        .max_height(80.0)
                        .show(ui, |ui| {
                            for entry in &logs {
                                ui.label(
                                    RichText::new(entry)
                                        .size(11.0)
                                        .color(Color32::from_rgb(155, 164, 180)),
                                );
                            }
                        });
                }
            });

        // Central Main Area
        egui::CentralPanel::default()
            .frame(
                egui::Frame::NONE
                    .fill(Color32::from_rgb(15, 18, 24))
                    .inner_margin(egui::Margin::same(12)),
            )
            .show(ctx, |ui| {
                // 1. Auto-Import Toggles Row
                let mut settings_changed = false;
                egui::Frame::NONE
                    .fill(Color32::from_rgb(22, 27, 37))
                    .corner_radius(CornerRadius::same(6))
                    .inner_margin(egui::Margin::symmetric(10, 7))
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
                                .checkbox(&mut settings.import_on_hover, "Al preseleccionar")
                                .on_hover_text(
                                    "Si está desactivado, importa recién cuando fijás el campeón",
                                )
                                .changed();

                            ui.separator();
                            ui.label(RichText::new("Flash:").size(12.0));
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
                                    let _ = self.tx.send(WorkerCommand::ReloadExternalBuilds);
                                }
                            });
                        });
                    });

                if settings_changed {
                    let _ = self
                        .tx
                        .send(WorkerCommand::UpdateSettings(AppSettings { ..settings }));
                }

                ui.add_space(8.0);

                // 2. Manual Quick Search Bar (works even when LoL is closed)
                self.render_champion_search(ui, &catalog);

                ui.add_space(10.0);

                // 3. Active Champion Recommendation
                if let Some(ref rec) = recommendation {
                    egui::ScrollArea::vertical()
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            // Champion Header + Manual Import Buttons
                            ui.horizontal(|ui| {
                                ui.vertical(|ui| {
                                    ui.horizontal(|ui| {
                                        ui.label(
                                            RichText::new(&rec.champion_name)
                                                .strong()
                                                .size(22.0)
                                                .color(Color32::WHITE),
                                        );
                                        ui.label(
                                            RichText::new(format!("· {}", rec.role.label()))
                                                .strong()
                                                .size(16.0)
                                                .color(Color32::from_rgb(100, 185, 255)),
                                        );
                                        if ui
                                            .small_button("OneTricks ↗")
                                            .on_hover_text(
                                                "Abrir builds OTP de este campeón en onetricks.gg",
                                            )
                                            .clicked()
                                        {
                                            let url = format!(
                                                "https://www.onetricks.gg/es/champions/builds/{}",
                                                rec.champion_key
                                            );
                                            ctx.open_url(egui::OpenUrl::new_tab(url));
                                        }
                                    });
                                    ui.horizontal_wrapped(|ui| {
                                        ui.label(
                                            RichText::new(format!(
                                                "{}  |  {}",
                                                rec.archetype_label, rec.source_label
                                            ))
                                            .size(12.0)
                                            .color(Color32::from_rgb(155, 165, 182)),
                                        );
                                        if let Some(ref stats) = rec.meta_stats_label {
                                            ui.label(
                                                RichText::new(format!("· {}", stats))
                                                    .strong()
                                                    .size(12.0)
                                                    .color(Color32::from_rgb(110, 215, 145)),
                                            );
                                        }
                                    });
                                });

                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        let btn_all = ui
                                            .add_enabled(
                                                lcu_connected,
                                                egui::Button::new(
                                                    RichText::new("Importar Todo").strong(),
                                                )
                                                .min_size(Vec2::new(105.0, 28.0)),
                                            )
                                            .on_disabled_hover_text(
                                                "Abrí League of Legends para importar",
                                            );
                                        if btn_all.clicked() {
                                            let _ = self.tx.send(WorkerCommand::ImportAllNow);
                                        }

                                        let btn_spells = ui
                                            .add_enabled(
                                                lcu_connected && in_champ_select,
                                                egui::Button::new("Spells")
                                                    .min_size(Vec2::new(54.0, 28.0)),
                                            )
                                            .on_disabled_hover_text(
                                                "Disponible al estar en Champ Select",
                                            );
                                        if btn_spells.clicked() {
                                            let _ = self.tx.send(WorkerCommand::ImportSpellsNow);
                                        }

                                        let btn_build = ui.add_enabled(
                                            lcu_connected,
                                            egui::Button::new("Build")
                                                .min_size(Vec2::new(52.0, 28.0)),
                                        );
                                        if btn_build.clicked() {
                                            let _ = self.tx.send(WorkerCommand::ImportBuildNow);
                                        }

                                        let btn_runes = ui.add_enabled(
                                            lcu_connected,
                                            egui::Button::new("Runas")
                                                .min_size(Vec2::new(54.0, 28.0)),
                                        );
                                        if btn_runes.clicked() {
                                            let _ = self.tx.send(WorkerCommand::ImportRunesNow);
                                        }
                                    },
                                );
                            });

                            // Enemy Adaptation Banner (when enemies are detected in Champ Select)
                            if rec.enemy_profile_summary.is_some() || !rec.adaptations.is_empty() {
                                ui.add_space(8.0);
                                egui::Frame::NONE
                                    .fill(Color32::from_rgb(28, 36, 52))
                                    .stroke(Stroke::new(1.0_f32, Color32::from_rgb(65, 115, 185)))
                                    .corner_radius(CornerRadius::same(6))
                                    .inner_margin(egui::Margin::same(8))
                                    .show(ui, |ui| {
                                        if let Some(ref summary) = rec.enemy_profile_summary {
                                            ui.label(
                                                RichText::new(summary)
                                                    .strong()
                                                    .size(12.0)
                                                    .color(Color32::from_rgb(135, 200, 255)),
                                            );
                                        }
                                        for note in &rec.adaptations {
                                            ui.label(
                                                RichText::new(format!("• {}", note))
                                                    .size(12.0)
                                                    .color(Color32::from_rgb(228, 234, 244)),
                                            );
                                        }
                                    });
                            }

                            ui.add_space(10.0);

                            // Two-column compact view: Items (Left) | Runes (Right)
                            ui.columns(2, |cols| {
                                // LEFT: Build Path
                                card_frame(&mut cols[0], "BUILD RECOMENDADA", |ui| {
                                    render_item_group(ui, "Inicio", &rec.starters, &catalog);
                                    ui.add_space(6.0);
                                    render_item_group(ui, "Botas", &rec.boots, &catalog);
                                    ui.add_space(6.0);
                                    render_item_group(ui, "Core (en orden)", &rec.core, &catalog);
                                    ui.add_space(6.0);
                                    render_item_group(
                                        ui,
                                        "Situacional",
                                        &rec.situational,
                                        &catalog,
                                    );
                                });

                                // RIGHT: Runes & Summoner Spells
                                card_frame(&mut cols[1], "RUNAS Y HECHIZOS", |ui| {
                                    let (d_spell, f_spell) = order_spells_for_flash_key(
                                        rec.summoner_spells,
                                        settings.flash_key,
                                    );
                                    ui.horizontal_wrapped(|ui| {
                                        ui.label(
                                            RichText::new("Hechizos:")
                                                .strong()
                                                .size(12.0)
                                                .color(Color32::from_rgb(165, 175, 192)),
                                        );
                                        ui.label(
                                            RichText::new(format!(
                                                "[D] {}",
                                                summoner_spell_name(d_spell)
                                            ))
                                            .strong()
                                            .size(12.5)
                                            .color(Color32::from_rgb(245, 210, 110)),
                                        );
                                        ui.label(
                                            RichText::new(format!(
                                                "[F] {}",
                                                summoner_spell_name(f_spell)
                                            ))
                                            .strong()
                                            .size(12.5)
                                            .color(Color32::from_rgb(130, 200, 255)),
                                        );
                                    });
                                    ui.add_space(6.0);

                                    let p_style =
                                        GameCatalog::style_name(rec.runes.primary_style_id);
                                    ui.label(
                                        RichText::new(format!("Primaria · {}", p_style))
                                            .strong()
                                            .size(12.5)
                                            .color(Color32::from_rgb(245, 200, 95)),
                                    );
                                    for (idx, &perk_id) in
                                        rec.runes.primary_perks.iter().enumerate()
                                    {
                                        let name = catalog.rune_name(perk_id);
                                        if idx == 0 {
                                            ui.label(
                                                RichText::new(format!("★ {}", name))
                                                    .strong()
                                                    .size(13.5)
                                                    .color(Color32::WHITE),
                                            );
                                        } else {
                                            ui.label(
                                                RichText::new(format!("  • {}", name))
                                                    .size(12.5)
                                                    .color(Color32::from_rgb(210, 218, 230)),
                                            );
                                        }
                                    }

                                    ui.add_space(8.0);
                                    let s_style = GameCatalog::style_name(rec.runes.sub_style_id);
                                    ui.label(
                                        RichText::new(format!("Secundaria · {}", s_style))
                                            .strong()
                                            .size(12.5)
                                            .color(Color32::from_rgb(130, 195, 255)),
                                    );
                                    for &perk_id in &rec.runes.secondary_perks {
                                        ui.label(
                                            RichText::new(format!(
                                                "  • {}",
                                                catalog.rune_name(perk_id)
                                            ))
                                            .size(12.5)
                                            .color(Color32::from_rgb(210, 218, 230)),
                                        );
                                    }

                                    ui.add_space(8.0);
                                    ui.label(
                                        RichText::new("Fragmentos")
                                            .strong()
                                            .size(12.5)
                                            .color(Color32::from_rgb(165, 175, 192)),
                                    );
                                    for &shard_id in &rec.runes.stat_shards {
                                        ui.label(
                                            RichText::new(format!(
                                                "  ◦ {}",
                                                catalog.rune_name(shard_id)
                                            ))
                                            .size(12.0)
                                            .color(Color32::from_rgb(195, 205, 220)),
                                        );
                                    }
                                });
                            });
                        });
                } else {
                    ui.add_space(40.0);
                    ui.vertical_centered(|ui| {
                        if let Some(ref sum) = summoner {
                            ui.label(
                                RichText::new(format!(
                                    "Conectado como {} (Nv. {})",
                                    sum.formatted_name(),
                                    sum.summoner_level
                                ))
                                .strong()
                                .size(16.0)
                                .color(Color32::from_rgb(76, 217, 100)),
                            );
                            ui.add_space(6.0);
                        }
                        ui.label(
                            RichText::new("Entrá a Champ Select o buscá un campeón arriba")
                                .size(15.0)
                                .color(Color32::from_rgb(170, 180, 198)),
                        );
                        ui.add_space(6.0);
                        ui.label(
                            RichText::new(
                                "Cuando elijas campeón en LoL, Macro.gg detecta el pick,\nadapta la build a los enemigos e importa runas + item set al instante.",
                            )
                            .size(12.5)
                            .color(Color32::from_rgb(120, 130, 148)),
                        );
                    });
                }
            });
    }
}

impl MacroGgApp {
    fn render_champion_search(&mut self, ui: &mut egui::Ui, catalog: &GameCatalog) {
        ui.horizontal(|ui| {
            ui.label(RichText::new("Buscar:").size(12.5));
            let edit = ui.add(
                egui::TextEdit::singleline(&mut self.search_query)
                    .hint_text("Ej: Ahri, Jinx, Darius...")
                    .desired_width(180.0),
            );

            egui::ComboBox::from_id_salt("role_selector")
                .selected_text(self.selected_role.label())
                .width(85.0)
                .show_ui(ui, |ui| {
                    for role in Role::ALL {
                        if ui
                            .selectable_value(&mut self.selected_role, role, role.label())
                            .clicked()
                        {
                            let current_champ = self.state.read().unwrap().active_champ_id;
                            if let Some(cid) = current_champ {
                                let _ = self.tx.send(WorkerCommand::SelectManualChampion {
                                    champ_id: cid,
                                    role,
                                });
                            }
                        }
                    }
                });

            if !self.search_query.trim().is_empty() && !catalog.champions_sorted.is_empty() {
                let q = self.search_query.trim().to_ascii_lowercase();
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
                        let role = macrogg::engine::RecommendationEngine::infer_default_role(first);
                        self.selected_role = role;
                        let _ = self.tx.send(WorkerCommand::SelectManualChampion {
                            champ_id: first.id,
                            role,
                        });
                        self.search_query.clear();
                    }
                }

                for champ in matches {
                    if ui.small_button(&champ.name).clicked() {
                        let role = macrogg::engine::RecommendationEngine::infer_default_role(champ);
                        self.selected_role = role;
                        let _ = self.tx.send(WorkerCommand::SelectManualChampion {
                            champ_id: champ.id,
                            role,
                        });
                        self.search_query.clear();
                    }
                }
            }
        });
    }
}

fn card_frame(ui: &mut egui::Ui, title: &str, body: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::NONE
        .fill(Color32::from_rgb(21, 25, 34))
        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(38, 45, 60)))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(egui::Margin::same(10))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.label(
                RichText::new(title)
                    .strong()
                    .size(11.5)
                    .color(Color32::from_rgb(130, 145, 170)),
            );
            ui.separator();
            body(ui);
        });
}

fn render_item_group(
    ui: &mut egui::Ui,
    heading: &str,
    items: &[ItemEntry],
    catalog: &GameCatalog,
) {
    if items.is_empty() {
        return;
    }
    ui.label(
        RichText::new(heading)
            .strong()
            .size(12.0)
            .color(Color32::from_rgb(130, 195, 255)),
    );
    for (i, item) in items.iter().enumerate() {
        let name = catalog.item_name(item.id);
        let gold_tag = catalog
            .item_gold(item.id)
            .map(|g| format!(" · {}g", g))
            .unwrap_or_default();
        let qty = if item.count > 1 {
            format!(" x{}", item.count)
        } else {
            String::new()
        };
        let prefix = if heading.starts_with("Core") {
            format!("{}. ", i + 1)
        } else {
            "• ".to_string()
        };
        ui.horizontal_wrapped(|ui| {
            ui.label(
                RichText::new(format!("{}{}{}", prefix, name, qty))
                    .size(12.5)
                    .color(Color32::from_rgb(225, 232, 242)),
            );
            if !gold_tag.is_empty() {
                ui.label(
                    RichText::new(gold_tag)
                        .size(11.0)
                        .color(Color32::from_rgb(235, 195, 95)),
                );
            }
            if !item.note.is_empty() && !item.note.starts_with("Core") && item.note != "Situacional"
            {
                ui.label(
                    RichText::new(format!("({})", item.note))
                        .size(11.0)
                        .color(Color32::from_rgb(140, 152, 172)),
                );
            }
        });
    }
}
