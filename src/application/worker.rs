use crate::application::import_service::{ImportRequest, ImportService};
use crate::application::ports::{
    BuildRepository, CatalogProvider, LeagueGateway, SettingsRepository, UiNotifier,
};
use crate::application::state::{AppState, WorkerCommand};
use crate::domain::engine::RecommendationEngine;
use crate::domain::models::Role;
use std::sync::{Arc, RwLock};
use std::time::Duration;
use tokio::sync::mpsc::UnboundedReceiver;

type ChampSelectSignature = (i64, Role, Vec<i64>, Vec<i64>, Vec<i64>, bool, bool);
type ImportSignature = (i64, Role, Vec<i64>, Vec<i64>);

/// Core Application Orchestrator with full Dependency Injection through Ports.
pub struct ChampSelectOrchestrator<G, C, B, S, N>
where
    G: LeagueGateway,
    C: CatalogProvider,
    B: BuildRepository,
    S: SettingsRepository,
    N: UiNotifier,
{
    gateway: G,
    catalog_provider: Arc<C>,
    build_repo: B,
    settings_repo: S,
    notifier: N,
    engine: RecommendationEngine,
    state: Arc<RwLock<AppState>>,
    last_imported_signature: Option<ImportSignature>,
    last_seen_cs_signature: Option<ChampSelectSignature>,
    poll_counter: u8,
}

impl<G, C, B, S, N> ChampSelectOrchestrator<G, C, B, S, N>
where
    G: LeagueGateway,
    C: CatalogProvider,
    B: BuildRepository,
    S: SettingsRepository,
    N: UiNotifier,
{
    pub fn new(
        gateway: G,
        catalog_provider: Arc<C>,
        build_repo: B,
        settings_repo: S,
        notifier: N,
        state: Arc<RwLock<AppState>>,
    ) -> Self {
        let initial_builds = build_repo.load_builds();
        let engine = RecommendationEngine::new(initial_builds);
        Self {
            gateway,
            catalog_provider,
            build_repo,
            settings_repo,
            notifier,
            engine,
            state,
            last_imported_signature: None,
            last_seen_cs_signature: None,
            poll_counter: 0,
        }
    }

    pub async fn run(mut self, mut rx: UnboundedReceiver<WorkerCommand>) {
        // Load Data Dragon catalog in parallel so LCU connects immediately
        {
            let provider = Arc::clone(&self.catalog_provider);
            let dd_state = Arc::clone(&self.state);
            let dd_notifier = self.notifier.clone();
            tokio::spawn(async move {
                match provider.load_catalog().await {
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
                        dd_notifier.notify();
                    }
                    Err(e) => {
                        {
                            let mut s = dd_state.write().unwrap();
                            s.catalog_status = "Modo offline".to_string();
                            s.push_log(format!("Aviso Data Dragon: {}", e), true);
                        }
                        dd_notifier.notify();
                    }
                }
            });
        }

        let mut tick = tokio::time::interval(Duration::from_millis(750));

        loop {
            tokio::select! {
                Some(cmd) = rx.recv() => {
                    self.handle_command(cmd).await;
                }
                _ = tick.tick() => {
                    self.poll_once().await;
                }
            }
        }
    }

    pub async fn handle_command(&mut self, cmd: WorkerCommand) {
        match cmd {
            WorkerCommand::UpdateSettings(new_settings) => {
                self.settings_repo.save(&new_settings);
                self.state.write().unwrap().settings = new_settings;
                self.recompute_current();
                self.notifier.notify();
            }
            WorkerCommand::ReloadExternalBuilds => {
                self.engine.update_builds(self.build_repo.load_builds());
                self.recompute_current();
                self.state
                    .write()
                    .unwrap()
                    .push_log("Archivo builds.json recargado.", false);
                self.notifier.notify();
            }
            WorkerCommand::SetRole(role) => {
                self.state.write().unwrap().active_role = role;
                self.recompute_current();
                self.notifier.notify();
            }
            WorkerCommand::ToggleFavoriteChampion(champ_key) => {
                {
                    let mut s = self.state.write().unwrap();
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
                    self.settings_repo.save(&s.settings);
                }
                self.recompute_current();
                self.notifier.notify();
            }
            WorkerCommand::SelectManualChampion { champ_id, role } => {
                {
                    let mut s = self.state.write().unwrap();
                    s.active_champ_id = Some(champ_id);
                    s.active_role = role;
                }
                self.recompute_current();
                {
                    let mut s = self.state.write().unwrap();
                    if let Some(name) = s
                        .recommendation
                        .as_ref()
                        .map(|r| r.champion_name.clone())
                    {
                        s.push_log(
                            format!("Mostrando build de {} ({})", name, role.label()),
                            false,
                        );
                    }
                }
                self.notifier.notify();
            }
            WorkerCommand::SimulateDraft {
                ally_keys,
                enemy_keys,
                label,
            } => {
                {
                    let mut s = self.state.write().unwrap();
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
                self.recompute_current();
                self.notifier.notify();
            }
            WorkerCommand::ClearSimulatedDraft => {
                {
                    let mut s = self.state.write().unwrap();
                    s.ally_champs.clear();
                    s.enemy_champs.clear();
                    s.banned_champs.clear();
                    s.draft_complete = false;
                    s.draft_total_picks = 0;
                    s.draft_coach = None;
                    s.push_log("Simulación de draft limpiada.", false);
                }
                self.recompute_current();
                self.notifier.notify();
            }
            WorkerCommand::ImportRunesNow => {
                ImportService::execute(
                    &self.gateway,
                    &self.state,
                    ImportRequest {
                        runes: true,
                        build: false,
                        spells: false,
                    },
                )
                .await;
                self.notifier.notify();
            }
            WorkerCommand::ImportBuildNow => {
                ImportService::execute(
                    &self.gateway,
                    &self.state,
                    ImportRequest {
                        runes: false,
                        build: true,
                        spells: false,
                    },
                )
                .await;
                self.notifier.notify();
            }
            WorkerCommand::ImportSpellsNow => {
                ImportService::execute(
                    &self.gateway,
                    &self.state,
                    ImportRequest {
                        runes: false,
                        build: false,
                        spells: true,
                    },
                )
                .await;
                self.notifier.notify();
            }
            WorkerCommand::ImportAllNow => {
                let in_cs = self.state.read().unwrap().in_champ_select;
                ImportService::execute(
                    &self.gateway,
                    &self.state,
                    ImportRequest {
                        runes: true,
                        build: true,
                        spells: in_cs,
                    },
                )
                .await;
                self.notifier.notify();
            }
        }
    }

    /// Executes one polling tick against `LeagueGateway` (exposed publicly for deterministic unit testing).
    pub async fn poll_once(&mut self) {
        self.poll_counter = self.poll_counter.wrapping_add(1);

        // Step A: Connect or reconnect when disconnected
        if !self.gateway.is_connected() {
            if self.poll_counter == 1 || self.poll_counter % 3 == 0 {
                match self.gateway.connect_if_available().await {
                    Ok(Some(port)) => {
                        let summoner = self.gateway.get_current_summoner().await.ok();
                        let phase = self.gateway.get_gameflow_phase().await.unwrap_or_default();
                        {
                            let mut s = self.state.write().unwrap();
                            s.lcu_connected = true;
                            s.lcu_port = Some(port);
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
                                    format!("Conectado al cliente de LoL (puerto {}).", port),
                                    false,
                                );
                            }
                        }
                        self.notifier.notify();
                    }
                    Ok(None) => {}
                    Err(e) => {
                        self.state.write().unwrap().push_log(e, true);
                        self.notifier.notify();
                    }
                }
            }
            return;
        }

        // Step B: Refresh summoner & phase periodically
        if self.poll_counter % 4 == 0 {
            let missing_summoner = self.state.read().unwrap().summoner.is_none();
            if missing_summoner {
                if let Ok(sum) = self.gateway.get_current_summoner().await {
                    {
                        let mut s = self.state.write().unwrap();
                        let label = format!(
                            "Invocador detectado: {} (Nv. {}).",
                            sum.formatted_name(),
                            sum.summoner_level
                        );
                        s.summoner = Some(sum);
                        s.push_log(label, false);
                    }
                    self.notifier.notify();
                }
            }
            if let Ok(phase) = self.gateway.get_gameflow_phase().await {
                let mut changed = false;
                {
                    let mut s = self.state.write().unwrap();
                    if s.gameflow_phase != phase {
                        s.gameflow_phase = phase;
                        changed = true;
                    }
                }
                if changed {
                    self.notifier.notify();
                }
            }
        }

        // Step C: Poll Champ Select
        match self.gateway.get_champ_select().await {
            Ok(Some(cs)) => {
                let mut state_dirty = false;
                {
                    let mut s = self.state.write().unwrap();
                    if !s.in_champ_select {
                        s.in_champ_select = true;
                        state_dirty = true;
                    }
                }

                let role = Role::from_lcu_position(&cs.assigned_position).unwrap_or_else(|| {
                    let s = self.state.read().unwrap();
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
                if self.last_seen_cs_signature.as_ref() != Some(&cs_sig) {
                    self.last_seen_cs_signature = Some(cs_sig);
                    state_dirty = true;

                    let (auto_runes, auto_build, auto_spells, wait_full, on_hover) = {
                        let mut s = self.state.write().unwrap();
                        s.active_role = role;
                        s.ally_champs = sorted_allies.clone();
                        s.enemy_champs = sorted_enemies.clone();
                        s.banned_champs = sorted_bans.clone();
                        s.draft_complete = cs.is_draft_complete;
                        s.draft_total_picks = cs.total_picked;
                        s.draft_expected_picks = cs.expected_total;

                        let coach = self.engine.recommend_draft_picks(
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
                            let rec = self.engine.recommend(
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
                        let import_sig =
                            (cs.champion_id, role, sorted_allies, sorted_enemies);
                        let ready_to_import = if wait_full {
                            cs.is_draft_complete
                        } else {
                            cs.is_locked_in || on_hover
                        };

                        let should_auto_import = ready_to_import
                            && (auto_runes || auto_build || auto_spells)
                            && self.last_imported_signature.as_ref() != Some(&import_sig);

                        if should_auto_import {
                            self.last_imported_signature = Some(import_sig);
                            ImportService::execute(
                                &self.gateway,
                                &self.state,
                                ImportRequest {
                                    runes: auto_runes,
                                    build: auto_build,
                                    spells: auto_spells,
                                },
                            )
                            .await;
                        } else if wait_full
                            && !cs.is_draft_complete
                            && (auto_runes || auto_build || auto_spells)
                        {
                            self.state.write().unwrap().push_log(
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
                    self.notifier.notify();
                }
            }
            Ok(None) => {
                let mut changed = false;
                {
                    let mut s = self.state.write().unwrap();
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
                    self.last_seen_cs_signature = None;
                    self.last_imported_signature = None;
                    self.notifier.notify();
                }
            }
            Err(_) => {
                if !self.gateway.ping().await {
                    self.gateway.disconnect();
                    self.last_seen_cs_signature = None;
                    self.last_imported_signature = None;
                    {
                        let mut s = self.state.write().unwrap();
                        s.lcu_connected = false;
                        s.lcu_port = None;
                        s.summoner = None;
                        s.gameflow_phase.clear();
                        s.in_champ_select = false;
                        s.push_log(
                            "Cliente de LoL desconectado. Esperando reconexión...",
                            false,
                        );
                    }
                    self.notifier.notify();
                }
            }
        }
    }

    fn recompute_current(&self) {
        let mut s = self.state.write().unwrap();
        let role = s.active_role;
        let allies = s.ally_champs.clone();
        let enemies = s.enemy_champs.clone();
        let bans = s.banned_champs.clone();
        let complete = s.draft_complete;
        let total = s.draft_total_picks;
        let expected = s.draft_expected_picks;

        if s.in_champ_select || !enemies.is_empty() || !allies.is_empty() {
            let coach = self.engine.recommend_draft_picks(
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
            s.recommendation = Some(self.engine.recommend(
                &s.catalog, cid, role, &allies, &enemies, complete, total, expected,
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::application::state::AppSettings;
    use crate::domain::build_index::BuildIndex;
    use crate::domain::catalog::{ChampionInfo, GameCatalog};
    use crate::domain::models::{
        ActiveChampSelect, BuildRecommendation, FlashKey, RunePageRecommendation, SummonerProfile,
    };
    use std::collections::HashMap;
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    use std::sync::Mutex;

    struct MockGateway {
        connected: AtomicBool,
        cs: Mutex<Option<ActiveChampSelect>>,
        runes_imported: AtomicUsize,
        builds_imported: AtomicUsize,
        spells_imported: AtomicUsize,
    }

    impl MockGateway {
        fn new(cs: Option<ActiveChampSelect>) -> Self {
            Self {
                connected: AtomicBool::new(true),
                cs: Mutex::new(cs),
                runes_imported: AtomicUsize::new(0),
                builds_imported: AtomicUsize::new(0),
                spells_imported: AtomicUsize::new(0),
            }
        }
    }

    impl LeagueGateway for MockGateway {
        async fn connect_if_available(&self) -> Result<Option<u16>, String> {
            self.connected.store(true, Ordering::SeqCst);
            Ok(Some(12345))
        }
        fn is_connected(&self) -> bool {
            self.connected.load(Ordering::SeqCst)
        }
        fn disconnect(&self) {
            self.connected.store(false, Ordering::SeqCst);
        }
        async fn ping(&self) -> bool {
            true
        }
        async fn get_current_summoner(&self) -> Result<SummonerProfile, String> {
            Ok(SummonerProfile {
                display_name: String::new(),
                game_name: "TestPlayer".to_string(),
                tag_line: "LAS".to_string(),
                summoner_level: 200,
            })
        }
        async fn get_gameflow_phase(&self) -> Result<String, String> {
            Ok("ChampSelect".to_string())
        }
        async fn get_champ_select(&self) -> Result<Option<ActiveChampSelect>, String> {
            Ok(self.cs.lock().unwrap().clone())
        }
        async fn import_rune_page(
            &self,
            champ_name: &str,
            _runes: &RunePageRecommendation,
        ) -> Result<String, String> {
            self.runes_imported.fetch_add(1, Ordering::SeqCst);
            Ok(format!("MacroGG: {}", champ_name))
        }
        async fn import_item_set(
            &self,
            _champ_id: i64,
            champ_name: &str,
            _build: &BuildRecommendation,
        ) -> Result<String, String> {
            self.builds_imported.fetch_add(1, Ordering::SeqCst);
            Ok(champ_name.to_string())
        }
        async fn import_summoner_spells(
            &self,
            spells: [u32; 2],
            _flash_key: FlashKey,
        ) -> Result<(u32, u32), String> {
            self.spells_imported.fetch_add(1, Ordering::SeqCst);
            Ok((spells[0], spells[1]))
        }
    }

    struct StubCatalogProvider;
    impl CatalogProvider for StubCatalogProvider {
        async fn load_catalog(&self) -> Result<GameCatalog, String> {
            Ok(GameCatalog::default())
        }
    }

    struct StubBuildRepo;
    impl BuildRepository for StubBuildRepo {
        fn load_builds(&self) -> BuildIndex {
            BuildIndex::default()
        }
    }

    struct InMemorySettingsRepo;
    impl SettingsRepository for InMemorySettingsRepo {
        fn load(&self) -> AppSettings {
            AppSettings::default()
        }
        fn save(&self, _settings: &AppSettings) {}
    }

    #[derive(Clone)]
    struct NoopNotifier;
    impl UiNotifier for NoopNotifier {
        fn notify(&self) {}
    }

    #[tokio::test]
    async fn waits_for_10_picks_then_auto_imports_once() {
        let mut champions = HashMap::new();
        champions.insert(
            233,
            ChampionInfo {
                id: 233,
                key_name: "Briar".to_string(),
                name: "Briar".to_string(),
                tags: vec!["Fighter".to_string(), "Assassin".to_string()],
                partype: "Fury".to_string(),
                attack: 9,
                defense: 5,
                magic: 3,
            },
        );
        champions.insert(
            64,
            ChampionInfo {
                id: 64,
                key_name: "LeeSin".to_string(),
                name: "Lee Sin".to_string(),
                tags: vec!["Fighter".to_string(), "Assassin".to_string()],
                partype: "Energy".to_string(),
                attack: 8,
                defense: 5,
                magic: 3,
            },
        );

        let mut app_state = AppState::with_settings(AppSettings::default());
        app_state.catalog = GameCatalog {
            champions,
            ..Default::default()
        };
        let state = Arc::new(RwLock::new(app_state));

        // Phase 1: Draft NOT complete yet (6/10 picks)
        let incomplete_cs = ActiveChampSelect {
            champion_id: 233,
            is_locked_in: true,
            assigned_position: "jungle".to_string(),
            ally_champions: vec![],
            enemy_champions: vec![64],
            banned_champions: vec![],
            timer_phase: "BAN_PICK".to_string(),
            total_picked: 6,
            expected_total: 10,
            is_draft_complete: false,
        };

        let gateway = MockGateway::new(Some(incomplete_cs.clone()));
        let mut orch = ChampSelectOrchestrator::new(
            gateway,
            Arc::new(StubCatalogProvider),
            StubBuildRepo,
            InMemorySettingsRepo,
            NoopNotifier,
            Arc::clone(&state),
        );

        orch.poll_once().await;
        // Must NOT import prematurely while waiting for 10 picks
        assert_eq!(orch.gateway.runes_imported.load(Ordering::SeqCst), 0);
        assert_eq!(orch.gateway.builds_imported.load(Ordering::SeqCst), 0);
        assert_eq!(orch.gateway.spells_imported.load(Ordering::SeqCst), 0);
        assert!(state.read().unwrap().draft_coach.is_some());

        // Phase 2: Draft reaches FINALIZATION (10/10)
        let mut complete_cs = incomplete_cs;
        complete_cs.timer_phase = "FINALIZATION".to_string();
        complete_cs.total_picked = 10;
        complete_cs.is_draft_complete = true;
        *orch.gateway.cs.lock().unwrap() = Some(complete_cs);

        orch.poll_once().await;
        assert_eq!(orch.gateway.runes_imported.load(Ordering::SeqCst), 1);
        assert_eq!(orch.gateway.builds_imported.load(Ordering::SeqCst), 1);
        assert_eq!(orch.gateway.spells_imported.load(Ordering::SeqCst), 1);

        // Phase 3: Subsequent identical tick must NOT duplicate imports
        orch.poll_once().await;
        assert_eq!(orch.gateway.runes_imported.load(Ordering::SeqCst), 1);
    }
}
