#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod icons;
mod state;
mod ui;

use macrogg::{ddragon, engine, lcu};
use engine::types::Role;
use engine::RecommendationEngine;
use lcu::{item_sets, lockfile, runes, spells, LcuClient};
use state::{AppState, WorkerCommand};
use std::sync::{Arc, RwLock};
use std::time::Duration;
use tokio::sync::mpsc::{self, UnboundedReceiver};

fn main() -> eframe::Result<()> {
    let state = Arc::new(RwLock::new(AppState::default()));
    let (tx, rx) = mpsc::unbounded_channel::<WorkerCommand>();

    let rt = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .worker_threads(2)
        .build()
        .expect("No se pudo iniciar el runtime Tokio");
    let rt_handle = rt.handle().clone();

    let worker_state = Arc::clone(&state);
    let ui_state = Arc::clone(&state);
    let ui_tx = tx.clone();

    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title("Macro.gg — Coach ligero de LoL")
            .with_inner_size([680.0, 600.0])
            .with_min_inner_size([540.0, 460.0]),
        ..Default::default()
    };

    let ui_rt_handle = rt.handle().clone();
    let result = eframe::run_native(
        "Macro.gg",
        options,
        Box::new(move |cc| {
            let egui_ctx = cc.egui_ctx.clone();
            rt_handle.spawn(async move {
                run_background_worker(worker_state, rx, egui_ctx).await;
            });
            Ok(Box::new(ui::MacroGgApp::new(
                cc,
                ui_state,
                ui_tx,
                ui_rt_handle,
            )))
        }),
    );

    rt.shutdown_background();
    result
}

async fn run_background_worker(
    state: Arc<RwLock<AppState>>,
    mut rx: UnboundedReceiver<WorkerCommand>,
    egui_ctx: eframe::egui::Context,
) {
    let mut engine = RecommendationEngine::new();

    // 1. Load Data Dragon catalog in parallel so LCU connects immediately on startup
    {
        let dd_state = Arc::clone(&state);
        let dd_ctx = egui_ctx.clone();
        tokio::spawn(async move {
            match ddragon::load_catalog().await {
                Ok(catalog) => {
                    let patch = catalog.patch.clone();
                    let count = catalog.champions.len();
                    let source = if catalog.loaded_from_network {
                        "online"
                    } else {
                        "caché"
                    };
                    {
                        let mut s = dd_state.write().unwrap();
                        s.catalog = catalog;
                        s.catalog_status = format!("Parche {} ({})", patch, source);
                        s.push_log(
                            format!("Catálogo cargado: parche {} ({} campeones)", patch, count),
                            false,
                        );
                    }
                    dd_ctx.request_repaint();
                }
                Err(e) => {
                    {
                        let mut s = dd_state.write().unwrap();
                        s.catalog_status = "Modo offline".to_string();
                        s.push_log(format!("Aviso Data Dragon: {}", e), true);
                    }
                    dd_ctx.request_repaint();
                }
            }
        });
    }

    let mut lcu_client: Option<LcuClient> = None;
    let mut last_imported_signature: Option<(i64, Role, Vec<i64>, Vec<i64>)> = None;
    let mut last_seen_cs_signature: Option<(i64, Role, Vec<i64>, Vec<i64>, Vec<i64>, bool, bool)> =
        None;

    let mut tick = tokio::time::interval(Duration::from_millis(750));
    let mut poll_counter: u8 = 0;

    loop {
        tokio::select! {
            Some(cmd) = rx.recv() => {
                match cmd {
                    WorkerCommand::UpdateSettings(new_settings) => {
                        new_settings.save();
                        state.write().unwrap().settings = new_settings;
                        recompute_current(&state, &engine);
                        egui_ctx.request_repaint();
                    }
                    WorkerCommand::ReloadExternalBuilds => {
                        engine.reload_external();
                        recompute_current(&state, &engine);
                        state.write().unwrap().push_log("Archivo builds.json recargado.", false);
                        egui_ctx.request_repaint();
                    }
                    WorkerCommand::SetRole(role) => {
                        state.write().unwrap().active_role = role;
                        recompute_current(&state, &engine);
                        egui_ctx.request_repaint();
                    }
                    WorkerCommand::ToggleFavoriteChampion(champ_key) => {
                        {
                            let mut s = state.write().unwrap();
                            let lower = champ_key.to_ascii_lowercase();
                            if let Some(pos) = s
                                .settings
                                .favorite_champions
                                .iter()
                                .position(|k| k.eq_ignore_ascii_case(&lower))
                            {
                                s.settings.favorite_champions.remove(pos);
                            } else {
                                s.settings.favorite_champions.push(champ_key);
                            }
                            s.settings.save();
                        }
                        recompute_current(&state, &engine);
                        egui_ctx.request_repaint();
                    }
                    WorkerCommand::SelectManualChampion { champ_id, role } => {
                        {
                            let mut s = state.write().unwrap();
                            s.active_champ_id = Some(champ_id);
                            s.active_role = role;
                        }
                        recompute_current(&state, &engine);
                        {
                            let mut s = state.write().unwrap();
                            if let Some(name) = s.recommendation.as_ref().map(|r| r.champion_name.clone()) {
                                s.push_log(format!("Mostrando build de {} ({})", name, role.label()), false);
                            }
                        }
                        egui_ctx.request_repaint();
                    }
                    WorkerCommand::SimulateDraft {
                        ally_keys,
                        enemy_keys,
                        label,
                    } => {
                        {
                            let mut s = state.write().unwrap();
                            let resolve_ids = |keys: &[String]| -> Vec<i64> {
                                keys.iter()
                                    .filter_map(|k| {
                                        s.catalog
                                            .champions
                                            .values()
                                            .find(|c| c.key_name.eq_ignore_ascii_case(k))
                                            .map(|c| c.id)
                                    })
                                    .collect()
                            };
                            let allies = resolve_ids(&ally_keys);
                            let enemies = resolve_ids(&enemy_keys);
                            let total = 1 + allies.len() + enemies.len();
                            s.ally_champs = allies;
                            s.enemy_champs = enemies;
                            s.banned_champs.clear();
                            s.draft_complete = true;
                            s.draft_total_picks = total;
                            s.draft_expected_picks = 10;
                            s.push_log(format!("Draft simulado: {}", label), false);
                        }
                        recompute_current(&state, &engine);
                        egui_ctx.request_repaint();
                    }
                    WorkerCommand::ClearSimulatedDraft => {
                        {
                            let mut s = state.write().unwrap();
                            s.ally_champs.clear();
                            s.enemy_champs.clear();
                            s.banned_champs.clear();
                            s.draft_complete = false;
                            s.draft_total_picks = 0;
                            s.draft_coach = None;
                            s.push_log("Simulación de draft limpiada.", false);
                        }
                        recompute_current(&state, &engine);
                        egui_ctx.request_repaint();
                    }
                    WorkerCommand::ImportRunesNow => {
                        do_import(&state, lcu_client.as_ref(), true, false, false).await;
                        egui_ctx.request_repaint();
                    }
                    WorkerCommand::ImportBuildNow => {
                        do_import(&state, lcu_client.as_ref(), false, true, false).await;
                        egui_ctx.request_repaint();
                    }
                    WorkerCommand::ImportSpellsNow => {
                        do_import(&state, lcu_client.as_ref(), false, false, true).await;
                        egui_ctx.request_repaint();
                    }
                    WorkerCommand::ImportAllNow => {
                        let in_cs = state.read().unwrap().in_champ_select;
                        do_import(&state, lcu_client.as_ref(), true, true, in_cs).await;
                        egui_ctx.request_repaint();
                    }
                }
            }
            _ = tick.tick() => {
                poll_counter = poll_counter.wrapping_add(1);

                // Step A: Connect or reconnect to League Client if disconnected
                if lcu_client.is_none() {
                    if poll_counter == 1 || poll_counter % 3 == 0 {
                        if let Some(creds) = lockfile::discover_lockfile() {
                            match LcuClient::from_credentials(creds.clone()) {
                                Ok(client) => {
                                    if client.ping().await {
                                        let summoner = client.get_current_summoner().await.ok();
                                        let phase = client
                                            .get_gameflow_phase()
                                            .await
                                            .unwrap_or_default();
                                        {
                                            let mut s = state.write().unwrap();
                                            s.lcu_connected = true;
                                            s.lcu_port = Some(creds.port);
                                            s.gameflow_phase = phase;
                                            if let Some(ref sum) = summoner {
                                                let label = format!(
                                                    "Conectado como {} (Nv. {}).",
                                                    sum.formatted_name(),
                                                    sum.summoner_level
                                                );
                                                s.summoner = Some(sum.clone());
                                                s.push_log(label, false);
                                            } else {
                                                s.push_log(
                                                    format!("Conectado al cliente de LoL (puerto {}).", creds.port),
                                                    false,
                                                );
                                            }
                                        }
                                        lcu_client = Some(client);
                                        egui_ctx.request_repaint();
                                    }
                                }
                                Err(e) => {
                                    state.write().unwrap().push_log(e, true);
                                    egui_ctx.request_repaint();
                                }
                            }
                        }
                    }
                    continue;
                }

                // Step B: Refresh summoner/phase periodically while connected
                let client_ref = lcu_client.as_ref().unwrap();
                if poll_counter % 4 == 0 {
                    let missing_summoner = state.read().unwrap().summoner.is_none();
                    if missing_summoner {
                        if let Ok(sum) = client_ref.get_current_summoner().await {
                            {
                                let mut s = state.write().unwrap();
                                let label = format!(
                                    "Invocador detectado: {} (Nv. {}).",
                                    sum.formatted_name(),
                                    sum.summoner_level
                                );
                                s.summoner = Some(sum);
                                s.push_log(label, false);
                            }
                            egui_ctx.request_repaint();
                        }
                    }
                    if let Ok(phase) = client_ref.get_gameflow_phase().await {
                        let mut changed = false;
                        {
                            let mut s = state.write().unwrap();
                            if s.gameflow_phase != phase {
                                s.gameflow_phase = phase;
                                changed = true;
                            }
                        }
                        if changed {
                            egui_ctx.request_repaint();
                        }
                    }
                }

                // Step C: Poll Champ Select session while connected
                match client_ref.get_champ_select().await {
                    Ok(Some(session)) => {
                        let Some(cs) = session.extract_state() else {
                            continue;
                        };

                        let mut state_dirty = false;
                        {
                            let mut s = state.write().unwrap();
                            if !s.in_champ_select {
                                s.in_champ_select = true;
                                state_dirty = true;
                            }
                        }

                        let role = Role::from_lcu_position(&cs.assigned_position).unwrap_or_else(|| {
                            let s = state.read().unwrap();
                            if cs.champion_id != 0 {
                                s.catalog
                                    .champion_by_id(cs.champion_id)
                                    .map(RecommendationEngine::infer_default_role)
                                    .unwrap_or(s.active_role)
                            } else {
                                s.active_role
                            }
                        });

                        let mut sorted_allies = cs.ally_champions.clone();
                        sorted_allies.sort_unstable();
                        let mut sorted_enemies = cs.enemy_champions.clone();
                        sorted_enemies.sort_unstable();
                        let sorted_bans = cs.banned_champions.clone();

                        let cs_sig = (
                            cs.champion_id,
                            role,
                            sorted_allies.clone(),
                            sorted_enemies.clone(),
                            sorted_bans.clone(),
                            cs.is_locked_in,
                            cs.is_draft_complete,
                        );
                        if last_seen_cs_signature.as_ref() != Some(&cs_sig) {
                            last_seen_cs_signature = Some(cs_sig);
                            state_dirty = true;

                            let (auto_runes, auto_build, auto_spells, wait_full, on_hover) = {
                                let mut s = state.write().unwrap();
                                s.active_role = role;
                                s.ally_champs = sorted_allies.clone();
                                s.enemy_champs = sorted_enemies.clone();
                                s.banned_champs = sorted_bans.clone();
                                s.draft_complete = cs.is_draft_complete;
                                s.draft_total_picks = cs.total_picked;
                                s.draft_expected_picks = cs.expected_total;

                                // Always compute Top 5 Counter & Comp-Fit picks for the player's role!
                                let coach = engine.recommend_draft_picks(
                                    &s.catalog,
                                    role,
                                    &sorted_allies,
                                    &sorted_enemies,
                                    &sorted_bans,
                                    &s.settings.favorite_champions,
                                    s.settings.only_favorite_pool,
                                );
                                s.draft_coach = Some(coach);

                                if cs.champion_id != 0 {
                                    s.active_champ_id = Some(cs.champion_id);
                                    let rec = engine.recommend(
                                        &s.catalog,
                                        cs.champion_id,
                                        role,
                                        &sorted_allies,
                                        &sorted_enemies,
                                        cs.is_draft_complete,
                                        cs.total_picked,
                                        cs.expected_total,
                                    );
                                    s.recommendation = Some(rec);
                                }
                                (
                                    s.settings.auto_import_runes,
                                    s.settings.auto_import_build,
                                    s.settings.auto_import_spells,
                                    s.settings.wait_for_full_draft,
                                    s.settings.import_on_hover,
                                )
                            };

                            if cs.champion_id != 0 {
                                let import_sig = (
                                    cs.champion_id,
                                    role,
                                    sorted_allies,
                                    sorted_enemies,
                                );
                                let ready_to_import = if wait_full {
                                    cs.is_draft_complete
                                } else {
                                    cs.is_locked_in || on_hover
                                };

                                let should_auto_import = ready_to_import
                                    && (auto_runes || auto_build || auto_spells)
                                    && last_imported_signature.as_ref() != Some(&import_sig);

                                if should_auto_import {
                                    last_imported_signature = Some(import_sig);
                                    do_import(
                                        &state,
                                        Some(client_ref),
                                        auto_runes,
                                        auto_build,
                                        auto_spells,
                                    )
                                    .await;
                                } else if wait_full
                                    && !cs.is_draft_complete
                                    && (auto_runes || auto_build || auto_spells)
                                {
                                    state.write().unwrap().push_log(
                                        format!(
                                            "Esperando draft completo ({}/{}) para optimizar runas y build...",
                                            cs.total_picked, cs.expected_total
                                        ),
                                        false,
                                    );
                                }
                            }
                        }

                        if state_dirty {
                            egui_ctx.request_repaint();
                        }
                    }
                    Ok(None) => {
                        // Connected to LoL, not in Champ Select
                        let mut changed = false;
                        {
                            let mut s = state.write().unwrap();
                            if s.in_champ_select {
                                s.in_champ_select = false;
                                s.ally_champs.clear();
                                s.enemy_champs.clear();
                                s.banned_champs.clear();
                                s.draft_complete = false;
                                s.draft_total_picks = 0;
                                s.draft_coach = None;
                                changed = true;
                            }
                        }
                        if changed {
                            last_seen_cs_signature = None;
                            last_imported_signature = None;
                            egui_ctx.request_repaint();
                        }
                    }
                    Err(_) => {
                        // Verify if LoL client was closed
                        if !client_ref.ping().await {
                            lcu_client = None;
                            last_seen_cs_signature = None;
                            last_imported_signature = None;
                            {
                                let mut s = state.write().unwrap();
                                s.lcu_connected = false;
                                s.lcu_port = None;
                                s.summoner = None;
                                s.gameflow_phase.clear();
                                s.in_champ_select = false;
                                s.push_log("Cliente de LoL desconectado. Esperando reconexión...", false);
                            }
                            egui_ctx.request_repaint();
                        }
                    }
                }
            }
        }
    }
}

fn recompute_current(state: &Arc<RwLock<AppState>>, engine: &RecommendationEngine) {
    let mut s = state.write().unwrap();
    let role = s.active_role;
    let allies = s.ally_champs.clone();
    let enemies = s.enemy_champs.clone();
    let bans = s.banned_champs.clone();
    let complete = s.draft_complete;
    let total = s.draft_total_picks;
    let expected = s.draft_expected_picks;

    if s.in_champ_select || !enemies.is_empty() || !allies.is_empty() {
        let coach = engine.recommend_draft_picks(
            &s.catalog,
            role,
            &allies,
            &enemies,
            &bans,
            &s.settings.favorite_champions,
            s.settings.only_favorite_pool,
        );
        s.draft_coach = Some(coach);
    }

    if let Some(cid) = s.active_champ_id {
        s.recommendation = Some(engine.recommend(
            &s.catalog, cid, role, &allies, &enemies, complete, total, expected,
        ));
    }
}

async fn do_import(
    state: &Arc<RwLock<AppState>>,
    lcu: Option<&LcuClient>,
    import_runes: bool,
    import_build: bool,
    import_spells: bool,
) {
    let Some(client) = lcu else {
        state
            .write()
            .unwrap()
            .push_log("No se puede importar: el cliente de LoL no está abierto.", true);
        return;
    };

    let (rec, flash_key) = {
        let s = state.read().unwrap();
        (s.recommendation.clone(), s.settings.flash_key)
    };
    let Some(rec) = rec else {
        state
            .write()
            .unwrap()
            .push_log("No hay ningún campeón seleccionado para importar.", true);
        return;
    };

    let mut successes = Vec::new();
    let mut errors = Vec::new();

    if import_runes {
        match runes::import_rune_page(client, &rec.champion_name, &rec.runes).await {
            Ok(_) => successes.push("runas"),
            Err(e) => errors.push(format!("Runas: {}", e)),
        }
    }

    if import_build {
        match item_sets::import_item_set(client, rec.champion_id, &rec.champion_name, &rec).await {
            Ok(_) => successes.push("build"),
            Err(e) => errors.push(format!("Build: {}", e)),
        }
    }

    if import_spells {
        match spells::import_summoner_spells(client, rec.summoner_spells, flash_key).await {
            Ok(_) => successes.push("hechizos"),
            Err(e) => errors.push(format!("Hechizos: {}", e)),
        }
    }

    let mut s = state.write().unwrap();
    if !successes.is_empty() {
        s.push_log(
            format!(
                "✓ {} de {} ({}) aplicados al cliente.",
                successes.join(", "),
                rec.champion_name,
                rec.role.label()
            ),
            false,
        );
    }
    for err in errors {
        s.push_log(err, true);
    }
}
