use crate::domain::catalog::GameCatalog;
use crate::domain::models::{
    BuildRecommendation, DraftCoachReport, FlashKey, Role, SummonerProfile,
};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

const MAX_LOGS: usize = 12;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppSettings {
    pub auto_import_runes: bool,
    pub auto_import_build: bool,
    pub auto_import_spells: bool,
    pub wait_for_full_draft: bool,
    pub import_on_hover: bool,
    pub flash_key: FlashKey,
    pub favorite_champions: Vec<String>,
    pub only_favorite_pool: bool,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            auto_import_runes: true,
            auto_import_build: true,
            auto_import_spells: true,
            wait_for_full_draft: true,
            import_on_hover: true,
            flash_key: FlashKey::F,
            favorite_champions: Vec::new(),
            only_favorite_pool: false,
        }
    }
}

#[derive(Debug, Clone)]
pub enum WorkerCommand {
    ImportRunesNow,
    ImportBuildNow,
    ImportSpellsNow,
    ImportAllNow,
    SelectManualChampion {
        champ_id: i64,
        role: Role,
    },
    SetRole(Role),
    ToggleFavoriteChampion(String),
    SimulateDraft {
        ally_keys: Vec<String>,
        enemy_keys: Vec<String>,
        label: String,
    },
    ClearSimulatedDraft,
    UpdateSettings(AppSettings),
    ReloadExternalBuilds,
}

#[derive(Debug)]
pub struct AppState {
    pub lcu_connected: bool,
    pub lcu_port: Option<u16>,
    pub summoner: Option<SummonerProfile>,
    pub gameflow_phase: String,
    pub in_champ_select: bool,
    pub catalog: GameCatalog,
    pub catalog_status: String,
    pub settings: AppSettings,
    pub active_champ_id: Option<i64>,
    pub active_role: Role,
    pub ally_champs: Vec<i64>,
    pub enemy_champs: Vec<i64>,
    pub banned_champs: Vec<i64>,
    pub draft_complete: bool,
    pub draft_total_picks: usize,
    pub draft_expected_picks: usize,
    pub recommendation: Option<BuildRecommendation>,
    pub draft_coach: Option<DraftCoachReport>,
    pub status_line: String,
    pub status_is_error: bool,
    pub logs: VecDeque<String>,
}

impl AppState {
    pub fn with_settings(settings: AppSettings) -> Self {
        Self {
            lcu_connected: false,
            lcu_port: None,
            summoner: None,
            gameflow_phase: String::new(),
            in_champ_select: false,
            catalog: GameCatalog::default(),
            catalog_status: "Cargando Data Dragon...".to_string(),
            settings,
            active_champ_id: None,
            active_role: Role::Mid,
            ally_champs: Vec::new(),
            enemy_champs: Vec::new(),
            banned_champs: Vec::new(),
            draft_complete: false,
            draft_total_picks: 0,
            draft_expected_picks: 10,
            recommendation: None,
            draft_coach: None,
            status_line: "Esperando cliente de League of Legends...".to_string(),
            status_is_error: false,
            logs: VecDeque::with_capacity(MAX_LOGS),
        }
    }

    pub fn push_log(&mut self, msg: impl Into<String>, is_error: bool) {
        let msg = msg.into();
        self.status_line = msg.clone();
        self.status_is_error = is_error;
        if self.logs.len() >= MAX_LOGS {
            self.logs.pop_back();
        }
        self.logs.push_front(msg);
    }
}
