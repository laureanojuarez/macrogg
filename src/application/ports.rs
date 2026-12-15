use crate::application::state::AppSettings;
use crate::domain::build_index::BuildIndex;
use crate::domain::catalog::GameCatalog;
use crate::domain::models::{
    ActiveChampSelect, BuildRecommendation, FlashKey, RunePageRecommendation, SummonerProfile,
};
use std::future::Future;

/// Port for communicating with the running League of Legends client (LCU in prod, Mock in tests).
pub trait LeagueGateway: Send + Sync {
    fn connect_if_available(&self) -> impl Future<Output = Result<Option<u16>, String>> + Send;
    fn is_connected(&self) -> bool;
    fn disconnect(&self);
    fn ping(&self) -> impl Future<Output = bool> + Send;
    fn get_current_summoner(&self) -> impl Future<Output = Result<SummonerProfile, String>> + Send;
    fn get_gameflow_phase(&self) -> impl Future<Output = Result<String, String>> + Send;
    fn get_champ_select(
        &self,
    ) -> impl Future<Output = Result<Option<ActiveChampSelect>, String>> + Send;
    fn import_rune_page(
        &self,
        champ_name: &str,
        runes: &RunePageRecommendation,
    ) -> impl Future<Output = Result<String, String>> + Send;
    fn import_item_set(
        &self,
        champ_id: i64,
        champ_name: &str,
        build: &BuildRecommendation,
    ) -> impl Future<Output = Result<String, String>> + Send;
    fn import_summoner_spells(
        &self,
        spells: [u32; 2],
        flash_key: FlashKey,
    ) -> impl Future<Output = Result<(u32, u32), String>> + Send;
}

/// Port for loading the active patch game catalog (Data Dragon CDN + cache in prod).
pub trait CatalogProvider: Send + Sync + 'static {
    fn load_catalog(&self) -> impl Future<Output = Result<GameCatalog, String>> + Send;
}

/// Port for loading meta/custom champion builds (local JSON today, remote CDN / ML tomorrow).
pub trait BuildRepository: Send + Sync {
    fn load_builds(&self) -> BuildIndex;
}

/// Port for persisting user preferences.
pub trait SettingsRepository: Send + Sync {
    fn load(&self) -> AppSettings;
    fn save(&self, settings: &AppSettings);
}

/// Port to wake up the UI layer when background state changes (decouples Application from egui).
pub trait UiNotifier: Send + Sync + Clone + 'static {
    fn notify(&self);
}
