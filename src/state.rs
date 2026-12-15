use macrogg::ddragon::GameCatalog;
use macrogg::engine::types::{BuildRecommendation, Role};
use macrogg::lcu::SummonerProfile;
use std::collections::VecDeque;

const MAX_LOGS: usize = 12;

#[derive(Debug, Clone)]
pub struct AppSettings {
    pub auto_import_runes: bool,
    pub auto_import_build: bool,
    pub import_on_hover: bool,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            auto_import_runes: true,
            auto_import_build: true,
            import_on_hover: true,
        }
    }
}

#[derive(Debug, Clone)]
pub enum WorkerCommand {
    ImportRunesNow,
    ImportBuildNow,
    ImportAllNow,
    SelectManualChampion { champ_id: i64, role: Role },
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
    pub enemy_champs: Vec<i64>,
    pub recommendation: Option<BuildRecommendation>,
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
            settings: AppSettings::default(),
            active_champ_id: None,
            active_role: Role::Mid,
            enemy_champs: Vec::new(),
            recommendation: None,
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
