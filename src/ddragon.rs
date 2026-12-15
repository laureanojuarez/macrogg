use serde::Deserialize;
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::time::Duration;

const DDRAGON_BASE: &str = "https://ddragon.leagueoflegends.com";
const LOCALE: &str = "es_AR";

#[derive(Debug, Clone)]
pub struct ChampionInfo {
    pub id: i64,
    pub key_name: String, // e.g. "MonkeyKing", "Ahri"
    pub name: String,     // Display name e.g. "Wukong", "Ahri"
    pub tags: Vec<String>, // Fighter, Tank, Mage, Assassin, Marksman, Support
    pub partype: String,   // Mana, Energy, None, etc.
    pub attack: u8,
    pub defense: u8,
    pub magic: u8,
}

#[derive(Debug, Clone)]
pub struct ItemInfo {
    pub name: String,
    pub gold_total: u32,
    pub purchasable: bool,
    pub maps_sr: bool,
    pub tags: Vec<String>,
    pub into: Vec<String>,
}

impl ItemInfo {
    pub fn is_boots(&self) -> bool {
        self.tags.iter().any(|t| t.eq_ignore_ascii_case("Boots")) && self.gold_total >= 900
    }

    pub fn is_completed_legendary(&self) -> bool {
        if !self.purchasable || !self.maps_sr || self.is_boots() {
            return false;
        }
        let is_consumable_or_trinket = self.tags.iter().any(|t| {
            t.eq_ignore_ascii_case("Consumable")
                || t.eq_ignore_ascii_case("Trinket")
                || t.eq_ignore_ascii_case("Lane")
                || t.eq_ignore_ascii_case("Jungle")
        });
        if is_consumable_or_trinket {
            return false;
        }
        self.into.is_empty() && self.gold_total >= 2100
    }
}

#[derive(Debug, Clone, Default)]
pub struct GameCatalog {
    pub patch: String,
    pub champions: HashMap<i64, ChampionInfo>,
    pub champions_sorted: Vec<ChampionInfo>,
    pub items: HashMap<u32, ItemInfo>,
    pub rune_names: HashMap<i64, String>,
    pub rune_icons: HashMap<i64, String>,
    pub style_icons: HashMap<i64, String>,
    /// style_id -> 4 slots (slot 0 = keystones, slots 1..=3 = minor rows)
    pub rune_trees: HashMap<i64, Vec<Vec<i64>>>,
    pub loaded_from_network: bool,
}

impl GameCatalog {
    pub fn champion_by_id(&self, id: i64) -> Option<&ChampionInfo> {
        self.champions.get(&id)
    }

    pub fn item_exists(&self, id: u32) -> bool {
        if self.items.is_empty() {
            return true;
        }
        self.items
            .get(&id)
            .map(|item| item.purchasable && item.maps_sr)
            .unwrap_or(false)
    }

    pub fn item_name(&self, id: u32) -> String {
        if let Some(item) = self.items.get(&id) {
            return item.name.clone();
        }
        fallback_item_name(id).to_string()
    }

    pub fn item_gold(&self, id: u32) -> Option<u32> {
        self.items.get(&id).map(|i| i.gold_total).filter(|&g| g > 0)
    }

    pub fn is_boots_item(&self, id: u32) -> bool {
        self.items.get(&id).map(|i| i.is_boots()).unwrap_or(false)
    }

    pub fn is_completed_item(&self, id: u32) -> bool {
        self.items
            .get(&id)
            .map(|i| i.is_completed_legendary())
            .unwrap_or(false)
    }

    pub fn patch_major_minor(&self) -> String {
        let mut parts = self.patch.split('.');
        match (parts.next(), parts.next()) {
            (Some(a), Some(b)) => format!("{}.{}", a, b),
            _ => self.patch.clone(),
        }
    }

    pub fn champion_icon_url(&self, champ_key: &str) -> Option<String> {
        if self.patch.is_empty() {
            return None;
        }
        Some(format!(
            "{}/cdn/{}/img/champion/{}.png",
            DDRAGON_BASE, self.patch, champ_key
        ))
    }

    pub fn item_icon_url(&self, id: u32) -> Option<String> {
        if self.patch.is_empty() {
            return None;
        }
        Some(format!(
            "{}/cdn/{}/img/item/{}.png",
            DDRAGON_BASE, self.patch, id
        ))
    }

    pub fn rune_icon_url(&self, id: i64) -> Option<String> {
        self.rune_icons
            .get(&id)
            .map(|rel| format!("{}/cdn/img/{}", DDRAGON_BASE, rel))
    }

    pub fn style_icon_url(&self, style_id: i64) -> Option<String> {
        self.style_icons
            .get(&style_id)
            .map(|rel| format!("{}/cdn/img/{}", DDRAGON_BASE, rel))
    }

    pub fn spell_icon_url(&self, spell_id: u32) -> Option<String> {
        if self.patch.is_empty() {
            return None;
        }
        let filename = match spell_id {
            1 => "SummonerBoost.png",
            3 => "SummonerExhaust.png",
            4 => "SummonerFlash.png",
            6 => "SummonerHaste.png",
            7 => "SummonerHeal.png",
            11 => "SummonerSmite.png",
            12 => "SummonerTeleport.png",
            14 => "SummonerDot.png",
            21 => "SummonerBarrier.png",
            32 => "SummonerSnowball.png",
            _ => return None,
        };
        Some(format!(
            "{}/cdn/{}/img/spell/{}",
            DDRAGON_BASE, self.patch, filename
        ))
    }

    pub fn rune_name(&self, id: i64) -> String {
        if let Some(shard) = stat_shard_name(id) {
            return shard.to_string();
        }
        self.rune_names
            .get(&id)
            .cloned()
            .unwrap_or_else(|| format!("Runa #{}", id))
    }

    pub fn style_name(style_id: i64) -> &'static str {
        match style_id {
            8000 => "Precisión",
            8100 => "Dominación",
            8200 => "Brujería",
            8300 => "Inspiración",
            8400 => "Valor",
            _ => "Desconocido",
        }
    }

    /// Ensures a perk ID is valid for a given style and slot (0 = keystone, 1..=3 = minor row).
    /// If Riot retired an old rune in a newer patch, automatically falls back to a valid rune in the same slot.
    pub fn ensure_valid_rune(&self, style_id: i64, slot_idx: usize, preferred_id: i64) -> i64 {
        if self.rune_trees.is_empty() {
            return preferred_id;
        }
        if let Some(slots) = self.rune_trees.get(&style_id) {
            if let Some(slot) = slots.get(slot_idx) {
                if slot.contains(&preferred_id) {
                    return preferred_id;
                }
                if let Some(&first) = slot.first() {
                    return first;
                }
            }
        }
        preferred_id
    }

    /// Ensures two secondary runes belong to distinct minor rows (slots 1..=3) of sub_style_id.
    pub fn ensure_valid_secondary(&self, sub_style_id: i64, first: i64, second: i64) -> [i64; 2] {
        if self.rune_trees.is_empty() {
            return [first, second];
        }
        let Some(slots) = self.rune_trees.get(&sub_style_id) else {
            return [first, second];
        };
        if slots.len() < 4 {
            return [first, second];
        }

        let find_slot = |id: i64| -> Option<usize> {
            (1..=3).find(|&idx| slots[idx].contains(&id))
        };

        let mut chosen = Vec::with_capacity(2);
        let mut used_slots = Vec::with_capacity(2);

        if let Some(s1) = find_slot(first) {
            chosen.push(first);
            used_slots.push(s1);
        }
        if let Some(s2) = find_slot(second) {
            if !used_slots.contains(&s2) {
                chosen.push(second);
                used_slots.push(s2);
            }
        }

        for idx in 1..=3 {
            if chosen.len() == 2 {
                break;
            }
            if !used_slots.contains(&idx) {
                if let Some(&fallback) = slots[idx].first() {
                    chosen.push(fallback);
                    used_slots.push(idx);
                }
            }
        }

        if chosen.len() == 2 {
            [chosen[0], chosen[1]]
        } else {
            [first, second]
        }
    }
}

pub fn stat_shard_name(id: i64) -> Option<&'static str> {
    match id {
        5008 => Some("+9 Fuerza Adaptable"),
        5005 => Some("+10% Vel. de Ataque"),
        5007 => Some("+8 Aceleración de Hab."),
        5010 => Some("+2% Vel. de Movimiento"),
        5011 => Some("+65 Vida fija"),
        5001 => Some("+10-180 Vida progresiva"),
        5013 => Some("+10% Tenacidad y Res. Ralentización"),
        _ => None,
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

    // Try latest version from Data Dragon
    let latest_version = match fetch_latest_version(&client).await {
        Ok(v) => Some(v),
        Err(_) => None,
    };

    if let Some(version) = latest_version {
        let ver_dir = root.join(&version);
        let _ = fs::create_dir_all(&ver_dir);

        let champ_json = get_or_fetch(
            &client,
            ver_dir.join("champion.json"),
            &format!("{}/cdn/{}/data/{}/champion.json", DDRAGON_BASE, version, LOCALE),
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

    // Fallback: try latest cached directory on disk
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
    let champ_file: DDragonChampionFile =
        serde_json::from_str(champ_raw).map_err(|e| format!("Error parseando champion.json: {}", e))?;
    let item_file: DDragonItemFile =
        serde_json::from_str(item_raw).map_err(|e| format!("Error parseando item.json: {}", e))?;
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

fn fallback_item_name(id: u32) -> &'static str {
    match id {
        1055 => "Espada de Doran",
        1056 => "Anillo de Doran",
        1054 => "Escudo de Doran",
        1101 => "Cachorro de Garraígnea",
        1102 => "Cría de Brisacaminante",
        1103 => "Brote de Musgopaso",
        3865 => "Atlas Mundial",
        2003 => "Poción de Vida",
        3340 => "Tótem Centinela",
        3364 => "Lente del Oráculo",
        3006 => "Grebas de Berserker",
        3020 => "Botas de Hechicero",
        3047 => "Botas Blindadas",
        3111 => "Botas de Mercurio",
        3158 => "Botas Jonias de la Lucidez",
        3009 => "Botas de Rapidez",
        _ => "Objeto",
    }
}
