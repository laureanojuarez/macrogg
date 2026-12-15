use crate::icons::IconCache;
use crate::state::{AppSettings, AppState, WorkerCommand};
use eframe::egui::{self, Color32, CornerRadius, RichText, Stroke, Vec2, ViewportCommand};
use macrogg::ddragon::GameCatalog;
use macrogg::engine::types::{DraftCoachReport, ItemEntry, Role};
use macrogg::lcu::format_gameflow_phase;
use macrogg::lcu::spells::{order_spells_for_flash_key, summoner_spell_name, FlashKey};
use std::sync::{Arc, RwLock};
use tokio::runtime::Handle;
use tokio::sync::mpsc::UnboundedSender;

// Hextech-inspired dark palette (high contrast, minimal visual noise)
const BG_DEEP: Color32 = Color32::from_rgb(11, 14, 20);
const BG_BAR: Color32 = Color32::from_rgb(16, 20, 29);
const BG_CARD: Color32 = Color32::from_rgb(20, 25, 36);
const BG_SLOT: Color32 = Color32::from_rgb(28, 34, 48);
const BORDER_SUBTLE: Color32 = Color32::from_rgb(38, 47, 64);
const ACCENT_GOLD: Color32 = Color32::from_rgb(212, 175, 95);
const ACCENT_CYAN: Color32 = Color32::from_rgb(88, 178, 255);
const ACCENT_GREEN: Color32 = Color32::from_rgb(76, 217, 118);
const TEXT_MUTED: Color32 = Color32::from_rgb(142, 154, 174);

pub struct MacroGgApp {
    state: Arc<RwLock<AppState>>,
    tx: UnboundedSender<WorkerCommand>,
    icons: IconCache,
    search_query: String,
    selected_role: Role,
    always_on_top: bool,
    show_logs: bool,
    show_simulator: bool,
}

impl MacroGgApp {
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        state: Arc<RwLock<AppState>>,
        tx: UnboundedSender<WorkerCommand>,
        rt: Handle,
    ) -> Self {
        configure_dark_theme(&cc.egui_ctx);
        Self {
            state,
            tx,
            icons: IconCache::new(rt),
            search_query: String::new(),
            selected_role: Role::Mid,
            always_on_top: false,
            show_logs: false,
            show_simulator: false,
        }
    }
}

fn configure_dark_theme(ctx: &egui::Context) {
    let mut visuals = egui::Visuals::dark();
    visuals.window_fill = BG_DEEP;
    visuals.panel_fill = BG_DEEP;
    visuals.faint_bg_color = BG_CARD;
    visuals.extreme_bg_color = Color32::from_rgb(8, 10, 15);
    visuals.widgets.noninteractive.bg_fill = BG_CARD;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, BORDER_SUBTLE);
    visuals.widgets.inactive.bg_fill = BG_SLOT;
    visuals.widgets.inactive.weak_bg_fill = BG_SLOT;
    visuals.widgets.hovered.bg_fill = Color32::from_rgb(42, 52, 72);
    visuals.widgets.active.bg_fill = Color32::from_rgb(52, 68, 96);
    visuals.selection.bg_fill = Color32::from_rgb(38, 104, 192);
    ctx.set_visuals(visuals);
}

impl eframe::App for MacroGgApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.icons.drain_ready(ctx);

        let (
            lcu_connected,
            summoner,
            gameflow_phase,
            in_champ_select,
            catalog,
            catalog_status,
            mut settings,
            ally_champs,
            enemy_champs,
            recommendation,
            draft_coach,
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
                guard.ally_champs.clone(),
                guard.enemy_champs.clone(),
                guard.recommendation.clone(),
                guard.draft_coach.clone(),
                guard.status_line.clone(),
                guard.status_is_error,
                guard.logs.clone(),
            )
        };

        if let Some(ref rec) = recommendation {
            if in_champ_select {
                self.selected_role = rec.role;
            }
        } else if let Some(ref coach) = draft_coach {
            if in_champ_select {
                self.selected_role = coach.role;
            }
        }

        // Top Bar: Brand + Live Account + Patch + Pin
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
                            format_gameflow_phase(&gameflow_phase)
                        };
                        if let Some(ref sum) = summoner {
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

                        pill_badge(ui, &catalog_status, BG_SLOT, TEXT_MUTED);
                    });
                });
            });

        // Bottom Bar: Live status + expandable log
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
                    ui.label(RichText::new(&status_line).size(12.0).color(color));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui
                            .small_button(if self.show_logs { "Ocultar log" } else { "Log" })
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
                                ui.label(RichText::new(entry).size(11.0).color(TEXT_MUTED));
                            }
                        });
                }
            });

        // Central Main Area
        egui::CentralPanel::default()
            .frame(
                egui::Frame::NONE
                    .fill(BG_DEEP)
                    .inner_margin(egui::Margin::same(14)),
            )
            .show(ctx, |ui| {
                // 1. Auto-Import Toggles Bar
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
                                    let _ = self.tx.send(WorkerCommand::ReloadExternalBuilds);
                                }
                            });
                        });
                    });

                if settings_changed {
                    let _ = self
                        .tx
                        .send(WorkerCommand::UpdateSettings(settings.clone()));
                }

                ui.add_space(9.0);

                // 2. Quick Champion Search Bar
                self.render_champion_search(ui, &catalog);

                ui.add_space(11.0);

                // 3. Main Scrollable Content: Draft Coach (Top Picks) + Active Build/Runes
                if draft_coach.is_some() || recommendation.is_some() {
                    egui::ScrollArea::vertical()
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            // Draft Coach Card (shows which champion to pick vs lane & enemy/ally comps!)
                            if let Some(ref coach) = draft_coach {
                                if !coach.picks.is_empty() {
                                    self.render_draft_coach_card(
                                        ui,
                                        ctx,
                                        coach,
                                        &catalog,
                                        &mut settings,
                                    );
                                    ui.add_space(10.0);
                                }
                            }

                            let Some(ref rec) = recommendation else {
                                return;
                            };

                            // Champion Hero Card
                            egui::Frame::NONE
                                .fill(BG_CARD)
                                .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
                                .corner_radius(CornerRadius::same(10))
                                .inner_margin(egui::Margin::same(12))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        // Champion portrait (54x54)
                                        let champ_key = format!("champ_{}_{}", catalog.patch, rec.champion_key);
                                        let champ_tex = self.icons.get_or_load(
                                            ctx,
                                            &champ_key,
                                            catalog.champion_icon_url(&rec.champion_key),
                                        );
                                        render_icon_box(
                                            ui,
                                            champ_tex,
                                            54.0,
                                            ACCENT_GOLD,
                                            &rec.champion_name,
                                        );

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
                                                    .small_button(if is_fav { "★ En tu pool" } else { "☆ Favorito" })
                                                    .on_hover_text(
                                                        "Agrega o quita este campeón de tu Champion Pool",
                                                    )
                                                    .clicked()
                                                {
                                                    let _ = self.tx.send(
                                                        WorkerCommand::ToggleFavoriteChampion(
                                                            rec.champion_key.clone(),
                                                        ),
                                                    );
                                                }
                                                if ui
                                                    .small_button("OneTricks ↗")
                                                    .on_hover_text(
                                                        "Abrir builds OTP en onetricks.gg",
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

                                            ui.add_space(2.0);
                                            ui.horizontal_wrapped(|ui| {
                                                ui.label(
                                                    RichText::new(format!(
                                                        "{} · {}",
                                                        rec.archetype_label, rec.source_label
                                                    ))
                                                    .size(12.0)
                                                    .color(TEXT_MUTED),
                                                );
                                                if let Some(ref stats) = rec.meta_stats_label {
                                                    pill_badge(
                                                        ui,
                                                        stats,
                                                        Color32::from_rgb(22, 56, 38),
                                                        ACCENT_GREEN,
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
                                                            RichText::new("Importar Todo")
                                                                .strong()
                                                                .color(Color32::WHITE),
                                                        )
                                                        .fill(Color32::from_rgb(36, 102, 190))
                                                        .min_size(Vec2::new(104.0, 30.0)),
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
                                                            .min_size(Vec2::new(50.0, 30.0)),
                                                    )
                                                    .on_disabled_hover_text(
                                                        "Disponible al estar en Champ Select",
                                                    );
                                                if btn_spells.clicked() {
                                                    let _ =
                                                        self.tx.send(WorkerCommand::ImportSpellsNow);
                                                }

                                                let btn_build = ui.add_enabled(
                                                    lcu_connected,
                                                    egui::Button::new("Build")
                                                        .min_size(Vec2::new(48.0, 30.0)),
                                                );
                                                if btn_build.clicked() {
                                                    let _ =
                                                        self.tx.send(WorkerCommand::ImportBuildNow);
                                                }

                                                let btn_runes = ui.add_enabled(
                                                    lcu_connected,
                                                    egui::Button::new("Runas")
                                                        .min_size(Vec2::new(50.0, 30.0)),
                                                );
                                                if btn_runes.clicked() {
                                                    let _ =
                                                        self.tx.send(WorkerCommand::ImportRunesNow);
                                                }
                                            },
                                        );
                                    });
                                });

                            // Full 5v5 Draft & Matchup Analysis Card
                            if let Some(ref draft) = rec.draft_summary {
                                ui.add_space(8.0);
                                let border_color = if draft.draft_complete {
                                    Color32::from_rgb(65, 165, 110)
                                } else {
                                    Color32::from_rgb(205, 160, 65)
                                };
                                egui::Frame::NONE
                                    .fill(Color32::from_rgb(21, 30, 46))
                                    .stroke(Stroke::new(1.0_f32, border_color))
                                    .corner_radius(CornerRadius::same(8))
                                    .inner_margin(egui::Margin::same(10))
                                    .show(ui, |ui| {
                                        // Row 1: Draft status + Direct Lane Matchup badge
                                        ui.horizontal_wrapped(|ui| {
                                            if draft.draft_complete {
                                                pill_badge(
                                                    ui,
                                                    &format!(
                                                        "✓ Draft {}/{} · Optimizado",
                                                        draft.total_picks, draft.expected_picks
                                                    ),
                                                    Color32::from_rgb(22, 62, 42),
                                                    ACCENT_GREEN,
                                                );
                                            } else {
                                                pill_badge(
                                                    ui,
                                                    &format!(
                                                        "⏳ Esperando picks ({}/{})",
                                                        draft.total_picks, draft.expected_picks
                                                    ),
                                                    Color32::from_rgb(66, 52, 22),
                                                    ACCENT_GOLD,
                                                );
                                            }

                                            if let Some(ref opp_name) = draft.lane_opponent_name {
                                                let style_str = draft
                                                    .lane_matchup_style
                                                    .as_deref()
                                                    .unwrap_or("Matchup");
                                                pill_badge(
                                                    ui,
                                                    &format!("VS {} · {}", opp_name, style_str),
                                                    Color32::from_rgb(62, 28, 36),
                                                    Color32::from_rgb(255, 155, 155),
                                                );
                                            }
                                        });

                                        // Row 2: Compact 5v5 champion portrait strip
                                        if !ally_champs.is_empty() || !enemy_champs.is_empty() {
                                            ui.add_space(6.0);
                                            ui.horizontal_wrapped(|ui| {
                                                ui.label(
                                                    RichText::new("Aliados:")
                                                        .size(11.0)
                                                        .color(ACCENT_CYAN),
                                                );
                                                self.render_mini_champ(
                                                    ui,
                                                    ctx,
                                                    &catalog,
                                                    rec.champion_id,
                                                    ACCENT_CYAN,
                                                );
                                                for &aid in &ally_champs {
                                                    self.render_mini_champ(
                                                        ui,
                                                        ctx,
                                                        &catalog,
                                                        aid,
                                                        BORDER_SUBTLE,
                                                    );
                                                }

                                                ui.add_space(8.0);
                                                ui.label(
                                                    RichText::new("VS")
                                                        .strong()
                                                        .size(11.5)
                                                        .color(ACCENT_GOLD),
                                                );
                                                ui.add_space(4.0);

                                                for &eid in &enemy_champs {
                                                    let is_lane_opp =
                                                        draft.lane_opponent_id == Some(eid);
                                                    let bcol = if is_lane_opp {
                                                        Color32::from_rgb(240, 105, 105)
                                                    } else {
                                                        BORDER_SUBTLE
                                                    };
                                                    self.render_mini_champ(
                                                        ui, ctx, &catalog, eid, bcol,
                                                    );
                                                }
                                            });
                                        }

                                        // Row 3: Team summaries & concrete rune/item adaptations
                                        ui.add_space(5.0);
                                        if let Some(ref ally_sum) = draft.ally_summary {
                                            ui.label(
                                                RichText::new(format!(
                                                    "{}   |   {}",
                                                    ally_sum, draft.enemy_summary
                                                ))
                                                .size(11.5)
                                                .color(TEXT_MUTED),
                                            );
                                        } else {
                                            ui.label(
                                                RichText::new(&draft.enemy_summary)
                                                    .size(11.5)
                                                    .color(TEXT_MUTED),
                                            );
                                        }

                                        if !rec.adaptations.is_empty() {
                                            ui.add_space(4.0);
                                            for note in &rec.adaptations {
                                                ui.label(
                                                    RichText::new(format!("• {}", note))
                                                        .size(12.0)
                                                        .color(Color32::from_rgb(232, 238, 248)),
                                                );
                                            }
                                        }
                                    });
                            }

                            ui.add_space(10.0);

                            // Main Two-Column Visual Dashboard
                            ui.columns(2, |cols| {
                                // LEFT COLUMN: Visual Build Path
                                card_frame(&mut cols[0], "BUILD RECOMENDADA", |ui| {
                                    // Core Build Chain (Visual highlight)
                                    if !rec.core.is_empty() {
                                        ui.label(
                                            RichText::new("Core Build (en orden)")
                                                .strong()
                                                .size(12.0)
                                                .color(ACCENT_GOLD),
                                        );
                                        ui.add_space(4.0);
                                        ui.horizontal_wrapped(|ui| {
                                            for (idx, item) in rec.core.iter().enumerate() {
                                                if idx > 0 {
                                                    ui.label(
                                                        RichText::new("→")
                                                            .strong()
                                                            .size(16.0)
                                                            .color(TEXT_MUTED),
                                                    );
                                                }
                                                self.render_item_tile(
                                                    ui,
                                                    ctx,
                                                    item,
                                                    &catalog,
                                                    42.0,
                                                    ACCENT_GOLD,
                                                );
                                            }
                                        });
                                        ui.add_space(3.0);
                                        for (idx, item) in rec.core.iter().enumerate() {
                                            let gold = catalog
                                                .item_gold(item.id)
                                                .map(|g| format!(" ({}g)", g))
                                                .unwrap_or_default();
                                            ui.label(
                                                RichText::new(format!(
                                                    "{}. {}{}",
                                                    idx + 1,
                                                    catalog.item_name(item.id),
                                                    gold
                                                ))
                                                .size(11.8)
                                                .color(Color32::from_rgb(218, 226, 238)),
                                            );
                                        }
                                        ui.add_space(10.0);
                                    }

                                    // Starters + Boots row
                                    ui.horizontal_top(|ui| {
                                        if !rec.starters.is_empty() {
                                            ui.vertical(|ui| {
                                                ui.label(
                                                    RichText::new("Inicio")
                                                        .strong()
                                                        .size(11.8)
                                                        .color(ACCENT_CYAN),
                                                );
                                                ui.add_space(3.0);
                                                ui.horizontal(|ui| {
                                                    for item in &rec.starters {
                                                        self.render_item_tile(
                                                            ui,
                                                            ctx,
                                                            item,
                                                            &catalog,
                                                            34.0,
                                                            BORDER_SUBTLE,
                                                        );
                                                    }
                                                });
                                            });
                                        }

                                        if !rec.boots.is_empty() {
                                            ui.add_space(14.0);
                                            ui.vertical(|ui| {
                                                ui.label(
                                                    RichText::new("Botas")
                                                        .strong()
                                                        .size(11.8)
                                                        .color(ACCENT_CYAN),
                                                );
                                                ui.add_space(3.0);
                                                ui.horizontal(|ui| {
                                                    for item in &rec.boots {
                                                        self.render_item_tile(
                                                            ui,
                                                            ctx,
                                                            item,
                                                            &catalog,
                                                            34.0,
                                                            Color32::from_rgb(72, 130, 198),
                                                        );
                                                    }
                                                });
                                            });
                                        }
                                    });

                                    // Situational Items Grid
                                    if !rec.situational.is_empty() {
                                        ui.add_space(10.0);
                                        ui.label(
                                            RichText::new("Situacional (pasá el mouse para detalles)")
                                                .strong()
                                                .size(11.8)
                                                .color(TEXT_MUTED),
                                        );
                                        ui.add_space(4.0);
                                        ui.horizontal_wrapped(|ui| {
                                            for item in &rec.situational {
                                                self.render_item_tile(
                                                    ui,
                                                    ctx,
                                                    item,
                                                    &catalog,
                                                    36.0,
                                                    BORDER_SUBTLE,
                                                );
                                            }
                                        });
                                        ui.add_space(4.0);
                                        let names: Vec<String> = rec
                                            .situational
                                            .iter()
                                            .map(|i| catalog.item_name(i.id))
                                            .collect();
                                        ui.label(
                                            RichText::new(names.join(" · "))
                                                .size(11.0)
                                                .color(TEXT_MUTED),
                                        );
                                    }
                                });

                                // RIGHT COLUMN: Visual Runes & Summoner Spells
                                card_frame(&mut cols[1], "RUNAS Y HECHIZOS", |ui| {
                                    // Summoner Spells with real icons + [D] / [F] tags
                                    let (d_spell, f_spell) = order_spells_for_flash_key(
                                        rec.summoner_spells,
                                        settings.flash_key,
                                    );
                                    ui.horizontal(|ui| {
                                        self.render_spell_badge(ui, ctx, &catalog, "D", d_spell);
                                        ui.add_space(10.0);
                                        self.render_spell_badge(ui, ctx, &catalog, "F", f_spell);
                                    });

                                    ui.add_space(10.0);

                                    // Primary Rune Tree
                                    let p_style_id = rec.runes.primary_style_id;
                                    let p_style_name = GameCatalog::style_name(p_style_id);
                                    ui.horizontal(|ui| {
                                        let skey = format!("style_{}", p_style_id);
                                        let stex = self.icons.get_or_load(
                                            ctx,
                                            &skey,
                                            catalog.style_icon_url(p_style_id),
                                        );
                                        if let Some(tid) = stex {
                                            ui.image(egui::load::SizedTexture::new(
                                                tid,
                                                Vec2::splat(18.0),
                                            ));
                                        }
                                        ui.label(
                                            RichText::new(format!("Primaria · {}", p_style_name))
                                                .strong()
                                                .size(12.5)
                                                .color(ACCENT_GOLD),
                                        );
                                    });
                                    ui.add_space(3.0);

                                    for (idx, &perk_id) in
                                        rec.runes.primary_perks.iter().enumerate()
                                    {
                                        let name = catalog.rune_name(perk_id);
                                        let rkey = format!("rune_{}", perk_id);
                                        let rtex = self.icons.get_or_load(
                                            ctx,
                                            &rkey,
                                            catalog.rune_icon_url(perk_id),
                                        );
                                        let is_keystone = idx == 0;
                                        let size = if is_keystone { 32.0 } else { 22.0 };

                                        ui.horizontal(|ui| {
                                            render_icon_box(
                                                ui,
                                                rtex,
                                                size,
                                                if is_keystone {
                                                    ACCENT_GOLD
                                                } else {
                                                    BORDER_SUBTLE
                                                },
                                                &name,
                                            );
                                            if is_keystone {
                                                ui.label(
                                                    RichText::new(name)
                                                        .strong()
                                                        .size(13.5)
                                                        .color(Color32::WHITE),
                                                );
                                            } else {
                                                ui.label(
                                                    RichText::new(name)
                                                        .size(12.0)
                                                        .color(Color32::from_rgb(212, 220, 232)),
                                                );
                                            }
                                        });
                                    }

                                    ui.add_space(8.0);

                                    // Secondary Rune Tree
                                    let s_style_id = rec.runes.sub_style_id;
                                    let s_style_name = GameCatalog::style_name(s_style_id);
                                    ui.horizontal(|ui| {
                                        let skey = format!("style_{}", s_style_id);
                                        let stex = self.icons.get_or_load(
                                            ctx,
                                            &skey,
                                            catalog.style_icon_url(s_style_id),
                                        );
                                        if let Some(tid) = stex {
                                            ui.image(egui::load::SizedTexture::new(
                                                tid,
                                                Vec2::splat(16.0),
                                            ));
                                        }
                                        ui.label(
                                            RichText::new(format!("Secundaria · {}", s_style_name))
                                                .strong()
                                                .size(12.2)
                                                .color(ACCENT_CYAN),
                                        );
                                    });
                                    ui.add_space(2.0);

                                    for &perk_id in &rec.runes.secondary_perks {
                                        let name = catalog.rune_name(perk_id);
                                        let rkey = format!("rune_{}", perk_id);
                                        let rtex = self.icons.get_or_load(
                                            ctx,
                                            &rkey,
                                            catalog.rune_icon_url(perk_id),
                                        );
                                        ui.horizontal(|ui| {
                                            render_icon_box(ui, rtex, 22.0, BORDER_SUBTLE, &name);
                                            ui.label(
                                                RichText::new(name)
                                                    .size(12.0)
                                                    .color(Color32::from_rgb(212, 220, 232)),
                                            );
                                        });
                                    }

                                    ui.add_space(8.0);

                                    // Stat Shards as compact pills
                                    ui.label(
                                        RichText::new("Fragmentos")
                                            .strong()
                                            .size(11.5)
                                            .color(TEXT_MUTED),
                                    );
                                    ui.add_space(2.0);
                                    ui.horizontal_wrapped(|ui| {
                                        for &shard_id in &rec.runes.stat_shards {
                                            pill_badge(
                                                ui,
                                                &catalog.rune_name(shard_id),
                                                BG_SLOT,
                                                Color32::from_rgb(205, 214, 228),
                                            );
                                        }
                                    });
                                });
                            });
                        });
                } else {
                    ui.add_space(48.0);
                    ui.vertical_centered(|ui| {
                        if let Some(ref sum) = summoner {
                            ui.label(
                                RichText::new(format!(
                                    "Conectado como {} (Nv. {})",
                                    sum.formatted_name(),
                                    sum.summoner_level
                                ))
                                .strong()
                                .size(17.0)
                                .color(ACCENT_GREEN),
                            );
                            ui.add_space(8.0);
                        }
                        ui.label(
                            RichText::new("Entrá a Champ Select o buscá un campeón arriba")
                                .size(15.0)
                                .color(Color32::from_rgb(185, 195, 212)),
                        );
                        ui.add_space(6.0);
                        ui.label(
                            RichText::new(
                                "Cuando elijas campeón en LoL, Macro.gg detecta el pick,\nadapta la build a los enemigos e importa runas, hechizos e item set al instante.",
                            )
                            .size(12.5)
                            .color(TEXT_MUTED),
                        );
                    });
                }
            });
    }
}

impl MacroGgApp {
    fn render_draft_coach_card(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        coach: &DraftCoachReport,
        catalog: &GameCatalog,
        settings: &mut AppSettings,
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
                            let _ = self
                                .tx
                                .send(WorkerCommand::UpdateSettings(settings.clone()));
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
                                let tex = self.icons.get_or_load(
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
                                            let _ = self.tx.send(
                                                WorkerCommand::SelectManualChampion {
                                                    champ_id: pick.champion_id,
                                                    role: coach.role,
                                                },
                                            );
                                        }
                                        let star = if pick.in_user_pool { "★" } else { "☆" };
                                        if ui
                                            .small_button(star)
                                            .on_hover_text("Agregar/quitar de tu Champion Pool")
                                            .clicked()
                                        {
                                            let _ = self.tx.send(
                                                WorkerCommand::ToggleFavoriteChampion(
                                                    pick.champion_key.clone(),
                                                ),
                                            );
                                        }
                                    },
                                );
                            });
                        });
                }
            });
    }

    fn render_item_tile(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        item: &ItemEntry,
        catalog: &GameCatalog,
        size: f32,
        border: Color32,
    ) {
        let name = catalog.item_name(item.id);
        let gold = catalog
            .item_gold(item.id)
            .map(|g| format!(" · {}g", g))
            .unwrap_or_default();
        let qty = if item.count > 1 {
            format!(" x{}", item.count)
        } else {
            String::new()
        };
        let note = if !item.note.is_empty() && item.note != "Situacional" {
            format!("\n{}", item.note)
        } else {
            String::new()
        };
        let tooltip = format!("{}{}{}{}", name, qty, gold, note);

        let key = format!("item_{}_{}", catalog.patch, item.id);
        let tex = self
            .icons
            .get_or_load(ctx, &key, catalog.item_icon_url(item.id));
        render_icon_box(ui, tex, size, border, &tooltip);
    }

    fn render_spell_badge(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        catalog: &GameCatalog,
        key_label: &str,
        spell_id: u32,
    ) {
        let name = summoner_spell_name(spell_id);
        let ikey = format!("spell_{}_{}", catalog.patch, spell_id);
        let tex = self
            .icons
            .get_or_load(ctx, &ikey, catalog.spell_icon_url(spell_id));

        egui::Frame::NONE
            .fill(BG_SLOT)
            .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
            .corner_radius(CornerRadius::same(6))
            .inner_margin(egui::Margin::symmetric(7, 5))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    render_icon_box(ui, tex, 28.0, ACCENT_GOLD, name);
                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new(format!("Tecla {}", key_label))
                                .size(10.0)
                                .color(TEXT_MUTED),
                        );
                        ui.label(
                            RichText::new(name)
                                .strong()
                                .size(12.0)
                                .color(Color32::WHITE),
                        );
                    });
                });
            });
    }

    fn render_mini_champ(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        catalog: &GameCatalog,
        champ_id: i64,
        border: Color32,
    ) {
        if let Some(c) = catalog.champion_by_id(champ_id) {
            let key = format!("champ_{}_{}", catalog.patch, c.key_name);
            let tex = self
                .icons
                .get_or_load(ctx, &key, catalog.champion_icon_url(&c.key_name));
            render_icon_box(ui, tex, 24.0, border, &c.name);
        }
    }

    fn render_champion_search(&mut self, ui: &mut egui::Ui, catalog: &GameCatalog) {
        ui.horizontal(|ui| {
            ui.label(RichText::new("Buscar:").size(12.5).color(TEXT_MUTED));
            let edit = ui.add(
                egui::TextEdit::singleline(&mut self.search_query)
                    .hint_text("Ej: Briar, Zed, Darius...")
                    .desired_width(170.0),
            );

            egui::ComboBox::from_id_salt("role_selector")
                .selected_text(self.selected_role.label())
                .width(82.0)
                .show_ui(ui, |ui| {
                    for role in Role::ALL {
                        if ui
                            .selectable_value(&mut self.selected_role, role, role.label())
                            .clicked()
                        {
                            let _ = self.tx.send(WorkerCommand::SetRole(role));
                        }
                    }
                });

            if ui
                .small_button(if self.show_simulator {
                    "Ocultar 5v5"
                } else {
                    "Simular 5v5"
                })
                .on_hover_text("Probar el analizador de draft 10 campeones fuera de partida")
                .clicked()
            {
                self.show_simulator = !self.show_simulator;
            }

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

        if self.show_simulator {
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
                            let _ = self.tx.send(WorkerCommand::SimulateDraft {
                                ally_keys: vec!["Garen", "LeeSin", "Jinx", "Thresh"]
                                    .into_iter()
                                    .map(String::from)
                                    .collect(),
                                enemy_keys: vec!["Teemo", "Amumu", "Lux", "Caitlyn", "Morgana"]
                                    .into_iter()
                                    .map(String::from)
                                    .collect(),
                                label: "vs Poke + CC (Teemo/Amumu/Lux/Caitlyn/Morgana)".to_string(),
                            });
                        }
                        if ui.small_button("vs 3 Tanques + Curación").clicked() {
                            let _ = self.tx.send(WorkerCommand::SimulateDraft {
                                ally_keys: vec!["Ornn", "Ahri", "Jinx", "Nautilus"]
                                    .into_iter()
                                    .map(String::from)
                                    .collect(),
                                enemy_keys: vec!["Aatrox", "Zac", "Sylas", "Samira", "Soraka"]
                                    .into_iter()
                                    .map(String::from)
                                    .collect(),
                                label: "vs Tanques + Curación (Aatrox/Zac/Sylas/Samira/Soraka)"
                                    .to_string(),
                            });
                        }
                        if ui.small_button("vs Full AD + Asesino").clicked() {
                            let _ = self.tx.send(WorkerCommand::SimulateDraft {
                                ally_keys: vec!["Ornn", "Viego", "Jinx", "Lulu"]
                                    .into_iter()
                                    .map(String::from)
                                    .collect(),
                                enemy_keys: vec!["Darius", "LeeSin", "Zed", "Caitlyn", "Pyke"]
                                    .into_iter()
                                    .map(String::from)
                                    .collect(),
                                label: "vs Full AD + Asesino (Darius/LeeSin/Zed/Caitlyn/Pyke)"
                                    .to_string(),
                            });
                        }
                        if ui.small_button("Aliados Full AD + Escudos").clicked() {
                            let _ = self.tx.send(WorkerCommand::SimulateDraft {
                                ally_keys: vec!["Yasuo", "LeeSin", "Jinx", "Pyke"]
                                    .into_iter()
                                    .map(String::from)
                                    .collect(),
                                enemy_keys: vec!["Shen", "Ivern", "Orianna", "Jinx", "Lulu"]
                                    .into_iter()
                                    .map(String::from)
                                    .collect(),
                                label: "Aliados Full AD vs Comp de Escudos (Shen/Ivern/Orianna/Lulu)"
                                    .to_string(),
                            });
                        }
                        if ui.small_button("Limpiar").clicked() {
                            let _ = self.tx.send(WorkerCommand::ClearSimulatedDraft);
                        }
                    });
                });
        }
    }
}

fn render_icon_box(
    ui: &mut egui::Ui,
    tex: Option<egui::TextureId>,
    size: f32,
    border: Color32,
    tooltip: &str,
) {
    let resp = egui::Frame::NONE
        .fill(BG_SLOT)
        .stroke(Stroke::new(1.2_f32, border))
        .corner_radius(CornerRadius::same(6))
        .inner_margin(egui::Margin::same(1))
        .show(ui, |ui| {
            if let Some(tid) = tex {
                ui.add(
                    egui::Image::from_texture(egui::load::SizedTexture::new(
                        tid,
                        Vec2::splat(size),
                    ))
                    .corner_radius(CornerRadius::same(5)),
                )
            } else {
                let (rect, resp) =
                    ui.allocate_exact_size(Vec2::splat(size), egui::Sense::hover());
                ui.painter().rect_filled(rect, CornerRadius::same(5), BG_SLOT);
                resp
            }
        });
    resp.inner.on_hover_text(tooltip);
}

fn pill_badge(ui: &mut egui::Ui, text: &str, bg: Color32, fg: Color32) {
    egui::Frame::NONE
        .fill(bg)
        .corner_radius(CornerRadius::same(10))
        .inner_margin(egui::Margin::symmetric(8, 2))
        .show(ui, |ui| {
            ui.label(RichText::new(text).strong().size(11.0).color(fg));
        });
}

fn card_frame(ui: &mut egui::Ui, title: &str, body: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::NONE
        .fill(BG_CARD)
        .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(egui::Margin::same(12))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.label(
                RichText::new(title)
                    .strong()
                    .size(11.0)
                    .color(TEXT_MUTED),
            );
            ui.add_space(4.0);
            ui.separator();
            ui.add_space(6.0);
            body(ui);
        });
}
