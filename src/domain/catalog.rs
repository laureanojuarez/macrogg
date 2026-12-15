use std::collections::HashMap;

pub const DDRAGON_BASE: &str = "https://ddragon.leagueoflegends.com";

#[derive(Debug, Clone)]
pub struct ChampionInfo {
    pub id: i64,
    pub key_name: String,
    pub name: String,
    pub tags: Vec<String>,
    pub partype: String,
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

        let find_slot = |id: i64| -> Option<usize> { (1..=3).find(|&idx| slots[idx].contains(&id)) };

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
