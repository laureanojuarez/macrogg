use macrogg::ddragon::GameCatalog;
use macrogg::engine::types::{BuildRecommendation, DraftCoachReport, Role};
use macrogg::lcu::spells::FlashKey;
use macrogg::lcu::SummonerProfile;
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::fs;
use std::path::PathBuf;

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

impl AppSettings {
    fn path() -> PathBuf {
        if let Ok(local) = std::env::var("LOCALAPPDATA") {
            PathBuf::from(local).join("macrogg").join("settings.json")
        } else {
            PathBuf::from("settings.json")
        }
    }

    pub fn load() -> Self {
        if let Ok(raw) = fs::read_to_string(Self::path()) {
            if let Ok(parsed) = serde_json::from_str::<Self>(&raw) {
                return parsed;
            }
        }
        Self::default()
    }

    pub fn save(&self) {
        let path = Self::path();
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = fs::write(path, json);
        }
    }
}

#[derive(Debug, Clone)]
pub enum WorkerCommand {
    ImportRunesNow,
    ImportBuildNow,
    ImportSpellsNow,
    ImportAllNow,
    SelectManualChampion { champ_id: i64, role: Role },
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

impl Default for AppState {
    fn default() -> Self {
        Self {
            lcu_connected: false,
            lcu_port: None,
            summoner: None,
            gameflow_phase: String::new(),
            in_champ_select: false,
            catalog: GameCatalog::default(),
            catalog_status: "Cargando Data Dragon...".to_string(),
            settings: AppSettings::load(),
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
}

impl AppState {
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
