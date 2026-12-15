pub mod champ_select;
pub mod item_sets;
pub mod lockfile;
pub mod runes;
pub mod spells;

use crate::application::ports::LeagueGateway;
use crate::domain::models::{
    ActiveChampSelect, BuildRecommendation, FlashKey, RunePageRecommendation, SummonerProfile,
};
use base64::{engine::general_purpose::STANDARD, Engine as _};
use champ_select::ChampSelectSession;
use lockfile::LcuCredentials;
use reqwest::header::{HeaderMap, HeaderValue, AUTHORIZATION};
use serde::de::DeserializeOwned;
use serde::Serialize;
use std::sync::RwLock;
use std::time::Duration;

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

/// Concrete Infrastructure Adapter implementing `LeagueGateway` via local LCU HTTPS API.
#[derive(Default)]
pub struct LcuHttpGateway {
    client: RwLock<Option<LcuClient>>,
}

impl LcuHttpGateway {
    pub fn new() -> Self {
        Self::default()
    }

    fn current_client(&self) -> Result<LcuClient, String> {
        self.client
            .read()
            .unwrap()
            .clone()
            .ok_or_else(|| "Cliente LCU no conectado".to_string())
    }
}

impl LeagueGateway for LcuHttpGateway {
    async fn connect_if_available(&self) -> Result<Option<u16>, String> {
        let Some(creds) = lockfile::discover_lockfile() else {
            return Ok(None);
        };
        let port = creds.port;
        let client = LcuClient::from_credentials(creds)?;
        if client.ping().await {
            *self.client.write().unwrap() = Some(client);
            Ok(Some(port))
        } else {
            Ok(None)
        }
    }

    fn is_connected(&self) -> bool {
        self.client.read().unwrap().is_some()
    }

    fn disconnect(&self) {
        *self.client.write().unwrap() = None;
    }

    async fn ping(&self) -> bool {
        match self.current_client() {
            Ok(c) => c.ping().await,
            Err(_) => false,
        }
    }

    async fn get_current_summoner(&self) -> Result<SummonerProfile, String> {
        let c = self.current_client()?;
        c.get_json("/lol-summoner/v1/current-summoner").await
    }

    async fn get_gameflow_phase(&self) -> Result<String, String> {
        let c = self.current_client()?;
        c.get_json("/lol-gameflow/v1/gameflow-phase").await
    }

    async fn get_champ_select(&self) -> Result<Option<ActiveChampSelect>, String> {
        let c = self.current_client()?;
        Ok(c.get_champ_select().await?.and_then(|s| s.into_domain()))
    }

    async fn import_rune_page(
        &self,
        champ_name: &str,
        runes: &RunePageRecommendation,
    ) -> Result<String, String> {
        let c = self.current_client()?;
        runes::import_rune_page(&c, champ_name, runes).await
    }

    async fn import_item_set(
        &self,
        champ_id: i64,
        champ_name: &str,
        build: &BuildRecommendation,
    ) -> Result<String, String> {
        let c = self.current_client()?;
        item_sets::import_item_set(&c, champ_id, champ_name, build).await
    }

    async fn import_summoner_spells(
        &self,
        spells_pair: [u32; 2],
        flash_key: FlashKey,
    ) -> Result<(u32, u32), String> {
        let c = self.current_client()?;
        spells::import_summoner_spells(&c, spells_pair, flash_key).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    #[ignore]
    async fn live_lcu_probe() {
        let gw = LcuHttpGateway::new();
        gw.connect_if_available()
            .await
            .expect("Error conectando")
            .expect("No se encontró lockfile");
        let summoner = gw
            .get_current_summoner()
            .await
            .expect("Error leyendo summoner");
        let phase = gw.get_gameflow_phase().await.unwrap_or_default();
        println!(
            "CONECTADO OK -> {} (Nv. {}) | Fase: {}",
            summoner.formatted_name(),
            summoner.summoner_level,
            phase
        );
    }
}
