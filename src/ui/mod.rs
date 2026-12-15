mod build_panel;
mod coach_card;
mod controls;
mod draft_card;
mod hero_card;
pub mod icons;
mod runes_panel;
mod theme;
mod top_bar;

use eframe::egui::{self, Color32, RichText};
use icons::IconCache;
use macrogg::application::state::{AppState, WorkerCommand};
use macrogg::domain::models::Role;
use std::sync::{Arc, RwLock};
use theme::{configure_dark_theme, ACCENT_GREEN, BG_DEEP, TEXT_MUTED};
use tokio::runtime::Handle;
use tokio::sync::mpsc::UnboundedSender;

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

        top_bar::render_top_bar(
            ctx,
            lcu_connected,
            summoner.as_ref(),
            &gameflow_phase,
            in_champ_select,
            &catalog_status,
            &mut self.always_on_top,
        );

        top_bar::render_bottom_bar(ctx, &status_line, status_is_error, &logs, &mut self.show_logs);

        egui::CentralPanel::default()
            .frame(
                egui::Frame::NONE
                    .fill(BG_DEEP)
                    .inner_margin(egui::Margin::same(14)),
            )
            .show(ctx, |ui| {
                controls::render_settings_bar(ui, &mut settings, &self.tx);
                ui.add_space(9.0);

                controls::render_search_and_simulator(
                    ui,
                    &catalog,
                    &mut self.search_query,
                    &mut self.selected_role,
                    &mut self.show_simulator,
                    &self.tx,
                );
                ui.add_space(11.0);

                if draft_coach.is_some() || recommendation.is_some() {
                    egui::ScrollArea::vertical()
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            if let Some(ref coach) = draft_coach {
                                if !coach.picks.is_empty() {
                                    coach_card::render_draft_coach_card(
                                        ui,
                                        ctx,
                                        &mut self.icons,
                                        coach,
                                        &catalog,
                                        &mut settings,
                                        &self.tx,
                                    );
                                    ui.add_space(10.0);
                                }
                            }

                            let Some(ref rec) = recommendation else {
                                return;
                            };

                            hero_card::render_hero_card(
                                ui,
                                ctx,
                                &mut self.icons,
                                rec,
                                &catalog,
                                &settings,
                                lcu_connected,
                                in_champ_select,
                                &self.tx,
                            );

                            if let Some(ref draft) = rec.draft_summary {
                                ui.add_space(8.0);
                                draft_card::render_draft_card(
                                    ui,
                                    ctx,
                                    &mut self.icons,
                                    rec,
                                    draft,
                                    &catalog,
                                    &ally_champs,
                                    &enemy_champs,
                                );
                            }

                            ui.add_space(10.0);

                            ui.columns(2, |cols| {
                                build_panel::render_build_panel(
                                    &mut cols[0],
                                    ctx,
                                    &mut self.icons,
                                    rec,
                                    &catalog,
                                );
                                runes_panel::render_runes_panel(
                                    &mut cols[1],
                                    ctx,
                                    &mut self.icons,
                                    rec,
                                    &catalog,
                                    settings.flash_key,
                                );
                            });
                        });
                } else {
                    render_empty_welcome(ui, summoner.as_ref());
                }
            });
    }
}

fn render_empty_welcome(
    ui: &mut egui::Ui,
    summoner: Option<&macrogg::domain::models::SummonerProfile>,
) {
    ui.add_space(48.0);
    ui.vertical_centered(|ui| {
        if let Some(sum) = summoner {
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
