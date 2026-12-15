use crate::application::ports::LeagueGateway;
use crate::application::state::AppState;
use std::sync::{Arc, RwLock};

#[derive(Debug, Clone, Copy)]
pub struct ImportRequest {
    pub runes: bool,
    pub build: bool,
    pub spells: bool,
}

/// Application Use Case responsible for pushing runes, item sets, and summoner spells via `LeagueGateway`.
pub struct ImportService;

impl ImportService {
    pub async fn execute<G: LeagueGateway>(
        gateway: &G,
        state: &Arc<RwLock<AppState>>,
        req: ImportRequest,
    ) {
        if !gateway.is_connected() {
            state
                .write()
                .unwrap()
                .push_log("No se puede importar: el cliente de LoL no está abierto.", true);
            return;
        }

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

        if req.runes {
            match gateway
                .import_rune_page(&rec.champion_name, &rec.runes)
                .await
            {
                Ok(_) => successes.push("runas"),
                Err(e) => errors.push(format!("Runas: {}", e)),
            }
        }

        if req.build {
            match gateway
                .import_item_set(rec.champion_id, &rec.champion_name, &rec)
                .await
            {
                Ok(_) => successes.push("build"),
                Err(e) => errors.push(format!("Build: {}", e)),
            }
        }

        if req.spells {
            match gateway
                .import_summoner_spells(rec.summoner_spells, flash_key)
                .await
            {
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
}
