use serde::{Deserialize, Serialize};

// Common Rune Style IDs
pub const PRECISION: i64 = 8000;
pub const DOMINATION: i64 = 8100;
pub const SORCERY: i64 = 8200;
pub const INSPIRATION: i64 = 8300;
pub const RESOLVE: i64 = 8400;

// Common Stat Shards (S14+)
pub const SHARD_AS: i64 = 5005;
pub const SHARD_AH: i64 = 5007;
pub const SHARD_ADAPTIVE: i64 = 5008;
pub const SHARD_MS: i64 = 5010;
pub const SHARD_HP_FLAT: i64 = 5011;
pub const SHARD_HP_SCALE: i64 = 5001;
pub const SHARD_TENACITY: i64 = 5013;

// Summoner Spell IDs
pub const SPELL_CLEANSE: u32 = 1;
pub const SPELL_EXHAUST: u32 = 3;
pub const SPELL_FLASH: u32 = 4;
pub const SPELL_GHOST: u32 = 6;
pub const SPELL_HEAL: u32 = 7;
pub const SPELL_SMITE: u32 = 11;
pub const SPELL_TELEPORT: u32 = 12;
pub const SPELL_IGNITE: u32 = 14;
pub const SPELL_BARRIER: u32 = 21;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum FlashKey {
    D,
    #[default]
    F,
}

/// Orders a pair of summoner spells into `(D_slot, F_slot)` respecting the user's Flash key.
/// If Flash is not in the pair (e.g. Ghost + Teleport), places Ghost on the Flash key.
pub fn order_spells_for_flash_key(spells: [u32; 2], flash_key: FlashKey) -> (u32, u32) {
    let primary_mobility = if spells[0] == SPELL_FLASH || spells[1] == SPELL_FLASH {
        Some(SPELL_FLASH)
    } else if spells[0] == SPELL_GHOST || spells[1] == SPELL_GHOST {
        Some(SPELL_GHOST)
    } else {
        None
    };

    if let Some(mob) = primary_mobility {
        let other = if spells[0] == mob { spells[1] } else { spells[0] };
        match flash_key {
            FlashKey::D => (mob, other),
            FlashKey::F => (other, mob),
        }
    } else {
        (spells[0], spells[1])
    }
}

pub fn summoner_spell_name(id: u32) -> &'static str {
    match id {
        SPELL_CLEANSE => "Limpieza",
        SPELL_EXHAUST => "Extenuación",
        SPELL_FLASH => "Destello",
        SPELL_GHOST => "Fantasmal",
        SPELL_HEAL => "Curación",
        SPELL_SMITE => "Castigo",
        SPELL_TELEPORT => "Teletransportación",
        SPELL_IGNITE => "Prender",
        SPELL_BARRIER => "Barrera",
        32 => "Marca",
        _ => "Hechizo",
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    Top,
    Jungle,
    Mid,
    Bot,
    Support,
}

impl Role {
    pub const ALL: [Role; 5] = [
        Role::Top,
        Role::Jungle,
        Role::Mid,
        Role::Bot,
        Role::Support,
    ];

    pub fn from_lcu_position(pos: &str) -> Option<Self> {
        match pos.trim().to_ascii_lowercase().as_str() {
            "top" => Some(Role::Top),
            "jungle" => Some(Role::Jungle),
            "middle" | "mid" => Some(Role::Mid),
            "bottom" | "bot" | "adc" => Some(Role::Bot),
            "utility" | "support" | "sup" => Some(Role::Support),
            _ => None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Role::Top => "Top",
            Role::Jungle => "Jungla",
            Role::Mid => "Mid",
            Role::Bot => "ADC",
            Role::Support => "Soporte",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ItemEntry {
    pub id: u32,
    #[serde(default = "default_count")]
    pub count: u32,
    #[serde(default)]
    pub note: String,
}

fn default_count() -> u32 {
    1
}

impl ItemEntry {
    pub fn new(id: u32, count: u32, note: impl Into<String>) -> Self {
        Self {
            id,
            count,
            note: note.into(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RunePageRecommendation {
    pub primary_style_id: i64,
    pub primary_perks: [i64; 4],
    pub sub_style_id: i64,
    pub secondary_perks: [i64; 2],
    pub stat_shards: [i64; 3],
}

impl RunePageRecommendation {
    pub fn all_perk_ids(&self) -> Vec<i64> {
        vec![
            self.primary_perks[0],
            self.primary_perks[1],
            self.primary_perks[2],
            self.primary_perks[3],
            self.secondary_perks[0],
            self.secondary_perks[1],
            self.stat_shards[0],
            self.stat_shards[1],
            self.stat_shards[2],
        ]
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExternalBuildEntry {
    pub champion_key: String,
    pub role: Option<Role>,
    pub archetype_label: Option<String>,
    #[serde(default)]
    pub patch: Option<String>,
    #[serde(default)]
    pub region: Option<String>,
    #[serde(default)]
    pub games: Option<u32>,
    #[serde(default)]
    pub winrate: Option<f32>,
    #[serde(default)]
    pub otp_games: Option<u32>,
    #[serde(default)]
    pub summoner_spells: Option<[u32; 2]>,
    pub runes: RunePageRecommendation,
    pub starters: Option<Vec<u32>>,
    pub boots: Option<Vec<u32>>,
    pub core: Vec<u32>,
    #[serde(default)]
    pub situational: Vec<u32>,
}

#[derive(Debug, Clone)]
pub struct PickRecommendation {
    pub champion_id: i64,
    pub champion_key: String,
    pub champion_name: String,
    pub score: u8,
    pub tier: &'static str,
    pub is_direct_counter: bool,
    pub in_user_pool: bool,
    pub meta_winrate: Option<f32>,
    pub reasons: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct DraftCoachReport {
    pub role: Role,
    pub lane_opponent_name: Option<String>,
    pub lane_opponent_id: Option<i64>,
    pub picks: Vec<PickRecommendation>,
}

#[derive(Debug, Clone)]
pub struct DraftAnalysisSummary {
    pub lane_opponent_id: Option<i64>,
    pub lane_opponent_name: Option<String>,
    pub lane_matchup_style: Option<String>,
    pub ally_summary: Option<String>,
    pub enemy_summary: String,
    pub draft_complete: bool,
    pub total_picks: usize,
    pub expected_picks: usize,
}

#[derive(Debug, Clone)]
pub struct BuildRecommendation {
    pub champion_id: i64,
    pub champion_key: String,
    pub champion_name: String,
    pub role: Role,
    pub archetype_label: String,
    pub source_label: String,
    pub meta_stats_label: Option<String>,
    pub summoner_spells: [u32; 2],
    pub runes: RunePageRecommendation,
    pub starters: Vec<ItemEntry>,
    pub boots: Vec<ItemEntry>,
    pub core: Vec<ItemEntry>,
    pub situational: Vec<ItemEntry>,
    pub adaptations: Vec<String>,
    pub draft_summary: Option<DraftAnalysisSummary>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DamageKind {
    Physical,
    Magic,
    Tank,
    SupportEnchanter,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActiveChampSelect {
    pub champion_id: i64,
    pub is_locked_in: bool,
    pub assigned_position: String,
    pub ally_champions: Vec<i64>,
    pub enemy_champions: Vec<i64>,
    pub banned_champions: Vec<i64>,
    pub timer_phase: String,
    pub total_picked: usize,
    pub expected_total: usize,
    pub is_draft_complete: bool,
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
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

    #[test]
    fn orders_flash_respecting_d_and_f_preference() {
        assert_eq!(
            order_spells_for_flash_key([SPELL_IGNITE, SPELL_FLASH], FlashKey::D),
            (SPELL_FLASH, SPELL_IGNITE)
        );
        assert_eq!(
            order_spells_for_flash_key([SPELL_FLASH, SPELL_SMITE], FlashKey::F),
            (SPELL_SMITE, SPELL_FLASH)
        );
        assert_eq!(
            order_spells_for_flash_key([SPELL_TELEPORT, SPELL_GHOST], FlashKey::D),
            (SPELL_GHOST, SPELL_TELEPORT)
        );
    }
}
