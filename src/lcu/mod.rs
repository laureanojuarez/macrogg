pub mod champ_select;
pub mod item_sets;
pub mod lockfile;
pub mod runes;
pub mod spells;

use base64::{engine::general_purpose::STANDARD, Engine as _};
use champ_select::ChampSelectSession;
use lockfile::LcuCredentials;
use reqwest::header::{HeaderMap, HeaderValue, AUTHORIZATION};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use std::time::Duration;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SummonerProfile {
    #[serde(default)]
    pub display_name: String,
    #[serde(default)]
    pub game_name: String,
    #[serde(default)]
    pub tag_line: String,
    #[serde(default)]
    pub summoner_level: u32,
}

impl SummonerProfile {
    pub fn formatted_name(&self) -> String {
        if !self.game_name.is_empty() {
            if !self.tag_line.is_empty() {
                format!("{}#{}", self.game_name, self.tag_line)
            } else {
                self.game_name.clone()
            }
        } else if !self.display_name.is_empty() {
            self.display_name.clone()
        } else {
            "Invocador".to_string()
        }
    }
}

#[derive(Clone)]
pub struct LcuClient {
    base_url: String,
    http: reqwest::Client,
}

impl LcuClient {
    pub fn from_credentials(creds: LcuCredentials) -> Result<Self, String> {
        let token = STANDARD.encode(format!("riot:{}", creds.password));
        let mut headers = HeaderMap::new();
        headers.insert(
            AUTHORIZATION,
            HeaderValue::from_str(&format!("Basic {}", token))
                .map_err(|e| format!("Header inválido: {}", e))?,
        );

        let http = reqwest::Client::builder()
            .danger_accept_invalid_certs(true)
            .no_proxy()
            .default_headers(headers)
            .timeout(Duration::from_secs(4))
            .build()
            .map_err(|e| format!("No se pudo inicializar cliente HTTP LCU: {}", e))?;

        let base_url = format!("{}://127.0.0.1:{}", creds.protocol, creds.port);
        Ok(Self { base_url, http })
    }

    pub async fn get_current_summoner(&self) -> Result<SummonerProfile, String> {
        self.get_json("/lol-summoner/v1/current-summoner").await
    }

    pub async fn get_gameflow_phase(&self) -> Result<String, String> {
        self.get_json("/lol-gameflow/v1/gameflow-phase").await
    }

    pub async fn ping(&self) -> bool {
        self.http
            .get(format!("{}/lol-summoner/v1/current-summoner", self.base_url))
            .send()
            .await
            .map(|r| r.status().is_success() || r.status().as_u16() == 404)
            .unwrap_or(false)
    }

    pub async fn get_champ_select(&self) -> Result<Option<ChampSelectSession>, String> {
        let resp = self
            .http
            .get(format!("{}/lol-champ-select/v1/session", self.base_url))
            .send()
            .await
            .map_err(|e| format!("LCU desconectado: {}", e))?;

        if resp.status().as_u16() == 404 {
            return Ok(None);
        }
        if !resp.status().is_success() {
            return Err(format!("Estado HTTP inesperado: {}", resp.status()));
        }

        let session = resp
            .json::<ChampSelectSession>()
            .await
            .map_err(|e| format!("Error leyendo sesión de Champ Select: {}", e))?;
        Ok(Some(session))
    }

    pub async fn get_json<T: DeserializeOwned>(&self, path: &str) -> Result<T, String> {
        let resp = self
            .http
            .get(format!("{}{}", self.base_url, path))
            .send()
            .await
            .map_err(|e| format!("Error GET {}: {}", path, e))?;

        if !resp.status().is_success() {
            let status = resp.status();
            let body = resp.text().await.unwrap_or_default();
            return Err(format!("GET {} falló ({}): {}", path, status, body));
        }

        resp.json::<T>()
            .await
            .map_err(|e| format!("JSON inválido en {}: {}", path, e))
    }

    pub async fn post_json<T: Serialize>(&self, path: &str, body: &T) -> Result<(), String> {
        let resp = self
            .http
            .post(format!("{}{}", self.base_url, path))
            .json(body)
            .send()
            .await
            .map_err(|e| format!("Error POST {}: {}", path, e))?;

        if !resp.status().is_success() {
            let status = resp.status();
            let text = resp.text().await.unwrap_or_default();
            return Err(format!("POST {} falló ({}): {}", path, status, text));
        }
        Ok(())
    }

    pub async fn put_json<T: Serialize>(&self, path: &str, body: &T) -> Result<(), String> {
        let resp = self
            .http
            .put(format!("{}{}", self.base_url, path))
            .json(body)
            .send()
            .await
            .map_err(|e| format!("Error PUT {}: {}", path, e))?;

        if !resp.status().is_success() {
            let status = resp.status();
            let text = resp.text().await.unwrap_or_default();
            return Err(format!("PUT {} falló ({}): {}", path, status, text));
        }
        Ok(())
    }

    pub async fn patch_json<T: Serialize>(&self, path: &str, body: &T) -> Result<(), String> {
        let resp = self
            .http
            .patch(format!("{}{}", self.base_url, path))
            .json(body)
            .send()
            .await
            .map_err(|e| format!("Error PATCH {}: {}", path, e))?;

        if !resp.status().is_success() {
            let status = resp.status();
            let text = resp.text().await.unwrap_or_default();
            return Err(format!("PATCH {} falló ({}): {}", path, status, text));
        }
        Ok(())
    }

    pub async fn delete(&self, path: &str) -> Result<(), String> {
        let resp = self
            .http
            .delete(format!("{}{}", self.base_url, path))
            .send()
            .await
            .map_err(|e| format!("Error DELETE {}: {}", path, e))?;

        if !resp.status().is_success() {
            let status = resp.status();
            let text = resp.text().await.unwrap_or_default();
            return Err(format!("DELETE {} falló ({}): {}", path, status, text));
        }
        Ok(())
    }
}

pub fn format_gameflow_phase(phase: &str) -> &'static str {
    match phase {
        "Lobby" => "En sala",
        "Matchmaking" => "Buscando partida",
        "ReadyCheck" => "Partida encontrada",
        "ChampSelect" => "En Champ Select",
        "GameStart" => "Iniciando partida",
        "InProgress" => "En partida",
        "Reconnect" => "Reconectar",
        "WaitingForStats" | "PreEndOfGame" | "EndOfGame" => "Fin de partida",
        _ => "En menú",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    #[ignore]
    async fn live_lcu_probe() {
        let creds = lockfile::discover_lockfile().expect("No se encontró lockfile");
        let client = LcuClient::from_credentials(creds).expect("No se pudo crear LcuClient");
        let summoner = client
            .get_current_summoner()
            .await
            .expect("Error leyendo summoner");
        let phase = client.get_gameflow_phase().await.unwrap_or_default();
        println!(
            "CONECTADO OK -> {} (Nv. {}) | Fase: {}",
            summoner.formatted_name(),
            summoner.summoner_level,
            phase
        );
    }
}
