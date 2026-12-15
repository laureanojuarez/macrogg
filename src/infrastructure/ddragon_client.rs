use crate::application::ports::CatalogProvider;
use crate::domain::catalog::{ChampionInfo, GameCatalog, ItemInfo, DDRAGON_BASE};
use serde::Deserialize;
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::time::Duration;

const LOCALE: &str = "es_AR";

pub struct DataDragonCatalogProvider;

impl CatalogProvider for DataDragonCatalogProvider {
    async fn load_catalog(&self) -> Result<GameCatalog, String> {
        load_catalog().await
    }
}

fn cache_root() -> PathBuf {
    if let Ok(local_app_data) = std::env::var("LOCALAPPDATA") {
        PathBuf::from(local_app_data).join("macrogg").join("cache")
    } else {
        PathBuf::from("cache")
    }
}

pub async fn load_catalog() -> Result<GameCatalog, String> {
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(12))
        .build()
        .map_err(|e| format!("Error creando cliente HTTP: {}", e))?;

    let root = cache_root();
    let _ = fs::create_dir_all(&root);

    let latest_version = fetch_latest_version(&client).await.ok();

    if let Some(version) = latest_version {
        let ver_dir = root.join(&version);
        let _ = fs::create_dir_all(&ver_dir);

        let champ_json = get_or_fetch(
            &client,
            ver_dir.join("champion.json"),
            &format!(
                "{}/cdn/{}/data/{}/champion.json",
                DDRAGON_BASE, version, LOCALE
            ),
        )
        .await;
        let item_json = get_or_fetch(
            &client,
            ver_dir.join("item.json"),
            &format!("{}/cdn/{}/data/{}/item.json", DDRAGON_BASE, version, LOCALE),
        )
        .await;
        let runes_json = get_or_fetch(
            &client,
            ver_dir.join("runesReforged.json"),
            &format!(
                "{}/cdn/{}/data/{}/runesReforged.json",
                DDRAGON_BASE, version, LOCALE
            ),
        )
        .await;

        if let (Ok(c), Ok(i), Ok(r)) = (champ_json, item_json, runes_json) {
            return parse_catalog(version, &c, &i, &r, true);
        }
    }

    if let Some((version, ver_dir)) = find_latest_cached_dir(&root) {
        let champ = fs::read_to_string(ver_dir.join("champion.json"));
        let item = fs::read_to_string(ver_dir.join("item.json"));
        let runes = fs::read_to_string(ver_dir.join("runesReforged.json"));
        if let (Ok(c), Ok(i), Ok(r)) = (champ, item, runes) {
            return parse_catalog(version, &c, &i, &r, false);
        }
    }

    Err("No se pudo descargar Data Dragon ni se encontró caché local.".to_string())
}

async fn fetch_latest_version(client: &reqwest::Client) -> Result<String, String> {
    let url = format!("{}/api/versions.json", DDRAGON_BASE);
    let versions: Vec<String> = client
        .get(&url)
        .send()
        .await
        .map_err(|e| e.to_string())?
        .json()
        .await
        .map_err(|e| e.to_string())?;

    versions
        .into_iter()
        .next()
        .ok_or_else(|| "Lista de versiones vacía".to_string())
}

async fn get_or_fetch(
    client: &reqwest::Client,
    path: PathBuf,
    url: &str,
) -> Result<String, String> {
    if let Ok(cached) = fs::read_to_string(&path) {
        if !cached.is_empty() {
            return Ok(cached);
        }
    }

    let text = client
        .get(url)
        .send()
        .await
        .map_err(|e| e.to_string())?
        .error_for_status()
        .map_err(|e| e.to_string())?
        .text()
        .await
        .map_err(|e| e.to_string())?;

    let _ = fs::write(&path, &text);
    Ok(text)
}

fn find_latest_cached_dir(root: &PathBuf) -> Option<(String, PathBuf)> {
    let mut dirs: Vec<(String, PathBuf)> = fs::read_dir(root)
        .ok()?
        .filter_map(|e| e.ok())
        .filter(|e| e.path().is_dir())
        .map(|e| (e.file_name().to_string_lossy().to_string(), e.path()))
        .collect();

    dirs.sort_by(|a, b| compare_patch(&b.0, &a.0));
    dirs.into_iter().next()
}

fn compare_patch(a: &str, b: &str) -> std::cmp::Ordering {
    let parse = |s: &str| -> Vec<u32> { s.split('.').filter_map(|p| p.parse().ok()).collect() };
    parse(a).cmp(&parse(b))
}

#[derive(Deserialize)]
struct DDragonChampionFile {
    data: HashMap<String, DDragonChampion>,
}

#[derive(Deserialize)]
struct DDragonChampion {
    id: String,
    key: String,
    name: String,
    tags: Vec<String>,
    partype: String,
    info: DDragonChampInfo,
}

#[derive(Deserialize)]
struct DDragonChampInfo {
    attack: u8,
    defense: u8,
    magic: u8,
}

#[derive(Deserialize)]
struct DDragonItemFile {
    data: HashMap<String, DDragonItem>,
}

#[derive(Deserialize)]
struct DDragonItem {
    name: String,
    gold: DDragonGold,
    #[serde(default)]
    maps: HashMap<String, bool>,
    #[serde(default)]
    tags: Vec<String>,
    #[serde(default)]
    into: Vec<String>,
}

#[derive(Deserialize)]
struct DDragonGold {
    total: u32,
    purchasable: bool,
}

#[derive(Deserialize)]
struct DDragonRuneTree {
    id: i64,
    #[serde(default)]
    icon: String,
    slots: Vec<DDragonRuneSlot>,
}

#[derive(Deserialize)]
struct DDragonRuneSlot {
    runes: Vec<DDragonRune>,
}

#[derive(Deserialize)]
struct DDragonRune {
    id: i64,
    name: String,
    #[serde(default)]
    icon: String,
}

fn parse_catalog(
    patch: String,
    champ_raw: &str,
    item_raw: &str,
    runes_raw: &str,
    loaded_from_network: bool,
) -> Result<GameCatalog, String> {
    let champ_file: DDragonChampionFile = serde_json::from_str(champ_raw)
        .map_err(|e| format!("Error parseando champion.json: {}", e))?;
    let item_file: DDragonItemFile = serde_json::from_str(item_raw)
        .map_err(|e| format!("Error parseando item.json: {}", e))?;
    let rune_trees_raw: Vec<DDragonRuneTree> = serde_json::from_str(runes_raw)
        .map_err(|e| format!("Error parseando runesReforged.json: {}", e))?;

    let mut champions = HashMap::new();
    for (_, c) in champ_file.data {
        if let Ok(id) = c.key.parse::<i64>() {
            champions.insert(
                id,
                ChampionInfo {
                    id,
                    key_name: c.id,
                    name: c.name,
                    tags: c.tags,
                    partype: c.partype,
                    attack: c.info.attack,
                    defense: c.info.defense,
                    magic: c.info.magic,
                },
            );
        }
    }

    let mut champions_sorted: Vec<ChampionInfo> = champions.values().cloned().collect();
    champions_sorted.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));

    let mut items = HashMap::new();
    for (id_str, item) in item_file.data {
        if let Ok(id) = id_str.parse::<u32>() {
            let maps_sr = item.maps.get("11").copied().unwrap_or(true);
            items.insert(
                id,
                ItemInfo {
                    name: item.name,
                    gold_total: item.gold.total,
                    purchasable: item.gold.purchasable,
                    maps_sr,
                    tags: item.tags,
                    into: item.into,
                },
            );
        }
    }

    let mut rune_names = HashMap::new();
    let mut rune_icons = HashMap::new();
    let mut style_icons = HashMap::new();
    let mut rune_trees = HashMap::new();
    for tree in rune_trees_raw {
        if !tree.icon.is_empty() {
            style_icons.insert(tree.id, tree.icon);
        }
        let mut tree_slots = Vec::new();
        for slot in tree.slots {
            let mut slot_ids = Vec::new();
            for rune in slot.runes {
                rune_names.insert(rune.id, rune.name);
                if !rune.icon.is_empty() {
                    rune_icons.insert(rune.id, rune.icon);
                }
                slot_ids.push(rune.id);
            }
            tree_slots.push(slot_ids);
        }
        rune_trees.insert(tree.id, tree_slots);
    }

    Ok(GameCatalog {
        patch,
        champions,
        champions_sorted,
        items,
        rune_names,
        rune_icons,
        style_icons,
        rune_trees,
        loaded_from_network,
    })
}
