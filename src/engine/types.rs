use serde::{Deserialize, Serialize};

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

#[derive(Debug, Clone, Serialize, Deserialize)]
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
