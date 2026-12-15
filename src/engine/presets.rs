use crate::engine::types::{DamageKind, Role, RunePageRecommendation};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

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

#[derive(Debug, Clone)]
pub struct PresetBuild {
    pub archetype_label: &'static str,
    pub damage_kind: DamageKind,
    pub runes: RunePageRecommendation,
    pub default_boots: u32,
    pub core_items: Vec<u32>,
    pub situational_items: Vec<u32>,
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

#[derive(Debug, Clone, Default)]
pub struct ExternalBuildStore {
    pub entries: HashMap<String, Vec<ExternalBuildEntry>>,
}

impl ExternalBuildStore {
    pub fn load_default() -> Self {
        let mut candidates = vec![PathBuf::from("data/builds.json")];
        if let Ok(exe) = std::env::current_exe() {
            if let Some(dir) = exe.parent() {
                candidates.push(dir.join("data").join("builds.json"));
                // Also support running directly from target/release/macrogg.exe or target/debug/macrogg.exe
                if let Some(root) = dir.parent().and_then(|p| p.parent()) {
                    candidates.push(root.join("data").join("builds.json"));
                }
            }
        }
        if let Ok(local) = std::env::var("LOCALAPPDATA") {
            candidates.push(PathBuf::from(local).join("macrogg").join("builds.json"));
        }

        for path in candidates {
            if let Ok(raw) = fs::read_to_string(&path) {
                if let Ok(list) = serde_json::from_str::<Vec<ExternalBuildEntry>>(&raw) {
                    let mut entries: HashMap<String, Vec<ExternalBuildEntry>> = HashMap::new();
                    for item in list {
                        entries
                            .entry(item.champion_key.to_ascii_lowercase())
                            .or_default()
                            .push(item);
                    }
                    return Self { entries };
                }
            }
        }
        Self::default()
    }

    pub fn find(&self, champ_key: &str, role: Role) -> Option<&ExternalBuildEntry> {
        let list = self.entries.get(&champ_key.to_ascii_lowercase())?;
        list.iter()
            .find(|e| e.role == Some(role))
            .or_else(|| list.iter().find(|e| e.role.is_none()))
            .or_else(|| list.first())
    }
}

pub fn builtin_preset(champ_key: &str, role: Role) -> Option<PresetBuild> {
    let key = champ_key.to_ascii_lowercase();
    let p = match key.as_str() {
        // --- MID ---
        "ahri" => PresetBuild {
            archetype_label: "Mago de Movilidad / Burst",
            damage_kind: DamageKind::Magic,
            runes: RunePageRecommendation {
                primary_style_id: DOMINATION,
                primary_perks: [8112, 8139, 8140, 8106],
                sub_style_id: SORCERY,
                secondary_perks: [8226, 8210],
                stat_shards: [SHARD_AS, SHARD_ADAPTIVE, SHARD_HP_FLAT],
            },
            default_boots: 3020,
            core_items: vec![6655, 3118, 3089],
            situational_items: vec![3157, 4645, 3135, 3102],
        },
        "yasuo" | "yone" => PresetBuild {
            archetype_label: "Escaramuzador Crítico",
            damage_kind: DamageKind::Physical,
            runes: RunePageRecommendation {
                primary_style_id: PRECISION,
                primary_perks: [8008, 9101, 9104, 8299],
                sub_style_id: RESOLVE,
                secondary_perks: [8444, 8451],
                stat_shards: [SHARD_AS, SHARD_ADAPTIVE, SHARD_HP_FLAT],
            },
            default_boots: 3006,
            core_items: vec![3153, 6673, 3031],
            situational_items: vec![6333, 3033, 3026, 3091],
        },
        "zed" | "talon" | "qiyana" => PresetBuild {
            archetype_label: "Asesino AD / Letalidad",
            damage_kind: DamageKind::Physical,
            runes: RunePageRecommendation {
                primary_style_id: DOMINATION,
                primary_perks: [8112, 8143, 8140, 8106],
                sub_style_id: SORCERY,
                secondary_perks: [8210, 8237],
                stat_shards: [SHARD_ADAPTIVE, SHARD_ADAPTIVE, SHARD_HP_FLAT],
            },
            default_boots: 3158,
            core_items: vec![3142, 6692, 6694],
            situational_items: vec![3814, 6695, 3071, 3156],
        },
        "lux" | "xerath" | "velkoz" | "hwei" => PresetBuild {
            archetype_label: "Mago de Artillería / Poke",
            damage_kind: DamageKind::Magic,
            runes: RunePageRecommendation {
                primary_style_id: SORCERY,
                primary_perks: [8229, 8226, 8210, 8237],
                sub_style_id: INSPIRATION,
                secondary_perks: [8345, 8347],
                stat_shards: [SHARD_ADAPTIVE, SHARD_ADAPTIVE, SHARD_HP_FLAT],
            },
            default_boots: 3020,
            core_items: vec![6655, 4628, 3089],
            situational_items: vec![4645, 3157, 3135, 3165],
        },
        "syndra" | "orianna" | "viktor" => PresetBuild {
            archetype_label: "Mago de Control / Escalado",
            damage_kind: DamageKind::Magic,
            runes: RunePageRecommendation {
                primary_style_id: SORCERY,
                primary_perks: [8214, 8226, 8210, 8237],
                sub_style_id: INSPIRATION,
                secondary_perks: [8345, 8347],
                stat_shards: [SHARD_AH, SHARD_ADAPTIVE, SHARD_HP_SCALE],
            },
            default_boots: 3020,
            core_items: vec![2503, 4645, 3089],
            situational_items: vec![3157, 3135, 3102, 3003],
        },
        "akali" | "katarina" | "fizz" | "ekko" => PresetBuild {
            archetype_label: "Asesino AP",
            damage_kind: DamageKind::Magic,
            runes: RunePageRecommendation {
                primary_style_id: DOMINATION,
                primary_perks: [8112, 8143, 8140, 8106],
                sub_style_id: RESOLVE,
                secondary_perks: [8444, 8451],
                stat_shards: [SHARD_ADAPTIVE, SHARD_ADAPTIVE, SHARD_HP_FLAT],
            },
            default_boots: 3020,
            core_items: vec![3100, 4645, 3157],
            situational_items: vec![3089, 3135, 3102, 3152],
        },
        // --- TOP ---
        "darius" | "sett" | "aatrox" | "illaoi" => PresetBuild {
            archetype_label: "Coloso AD / Luchador",
            damage_kind: DamageKind::Physical,
            runes: RunePageRecommendation {
                primary_style_id: PRECISION,
                primary_perks: [8010, 9111, 9104, 8299],
                sub_style_id: RESOLVE,
                secondary_perks: [8473, 8451],
                stat_shards: [SHARD_AS, SHARD_ADAPTIVE, SHARD_HP_FLAT],
            },
            default_boots: 3047,
            core_items: vec![6631, 3053, 3742],
            situational_items: vec![6333, 3071, 4401, 3075],
        },
        "garen" => PresetBuild {
            archetype_label: "Coloso de Velocidad",
            damage_kind: DamageKind::Physical,
            runes: RunePageRecommendation {
                primary_style_id: PRECISION,
                primary_perks: [8010, 9111, 9105, 8299],
                sub_style_id: SORCERY,
                secondary_perks: [8275, 8234],
                stat_shards: [SHARD_ADAPTIVE, SHARD_MS, SHARD_HP_SCALE],
            },
            default_boots: 3006,
            core_items: vec![6631, 3046, 3742],
            situational_items: vec![3033, 3053, 4401, 3071],
        },
        "jax" | "camille" | "irelia" | "fiora" => PresetBuild {
            archetype_label: "Duelista / Splitpush",
            damage_kind: DamageKind::Physical,
            runes: RunePageRecommendation {
                primary_style_id: PRECISION,
                primary_perks: [8010, 9111, 9104, 8299],
                sub_style_id: INSPIRATION,
                secondary_perks: [8304, 8345],
                stat_shards: [SHARD_AS, SHARD_ADAPTIVE, SHARD_HP_FLAT],
            },
            default_boots: 3047,
            core_items: vec![3078, 6610, 3053],
            situational_items: vec![6333, 3156, 3026, 3074],
        },
        "mordekaiser" | "gwen" | "rumble" => PresetBuild {
            archetype_label: "Luchador AP",
            damage_kind: DamageKind::Magic,
            runes: RunePageRecommendation {
                primary_style_id: PRECISION,
                primary_perks: [8010, 9111, 9104, 8299],
                sub_style_id: RESOLVE,
                secondary_perks: [8473, 8451],
                stat_shards: [SHARD_AS, SHARD_ADAPTIVE, SHARD_HP_FLAT],
            },
            default_boots: 3047,
            core_items: vec![3116, 4633, 6653],
            situational_items: vec![3157, 3065, 3075, 6665],
        },
        // --- JUNGLE ---
        "leesin" | "viego" | "jarvaniv" | "xinzhao" | "vi" => PresetBuild {
            archetype_label: "Jungla Luchador AD",
            damage_kind: DamageKind::Physical,
            runes: RunePageRecommendation {
                primary_style_id: PRECISION,
                primary_perks: [8010, 9111, 9104, 8014],
                sub_style_id: INSPIRATION,
                secondary_perks: [8304, 8347],
                stat_shards: [SHARD_AS, SHARD_ADAPTIVE, SHARD_HP_FLAT],
            },
            default_boots: 3047,
            core_items: vec![6610, 3071, 3053],
            situational_items: vec![6333, 3156, 3026, 6692],
        },
        "khazix" | "rengar" | "kayn" | "graves" => PresetBuild {
            archetype_label: "Jungla Asesino / Carry AD",
            damage_kind: DamageKind::Physical,
            runes: RunePageRecommendation {
                primary_style_id: DOMINATION,
                primary_perks: [8128, 8143, 8140, 8135],
                sub_style_id: INSPIRATION,
                secondary_perks: [8304, 8347],
                stat_shards: [SHARD_ADAPTIVE, SHARD_ADAPTIVE, SHARD_HP_FLAT],
            },
            default_boots: 3158,
            core_items: vec![3142, 6697, 6694],
            situational_items: vec![3814, 6695, 3026, 3156],
        },
        "amumu" | "sejuani" | "zac" | "rammus" | "maokai" => PresetBuild {
            archetype_label: "Tanque Iniciador",
            damage_kind: DamageKind::Tank,
            runes: RunePageRecommendation {
                primary_style_id: RESOLVE,
                primary_perks: [8439, 8463, 8429, 8451],
                sub_style_id: PRECISION,
                secondary_perks: [9111, 9105],
                stat_shards: [SHARD_AS, SHARD_HP_SCALE, SHARD_HP_FLAT],
            },
            default_boots: 3047,
            core_items: vec![3068, 6653, 3075],
            situational_items: vec![6665, 2504, 3110, 3143],
        },
        // --- ADC ---
        "jinx" | "caitlyn" | "aphelios" | "sivir" | "tristana" => PresetBuild {
            archetype_label: "Tirador Crítico",
            damage_kind: DamageKind::Physical,
            runes: RunePageRecommendation {
                primary_style_id: PRECISION,
                primary_perks: [8008, 9101, 9104, 8017],
                sub_style_id: INSPIRATION,
                secondary_perks: [8304, 8345],
                stat_shards: [SHARD_AS, SHARD_ADAPTIVE, SHARD_HP_FLAT],
            },
            default_boots: 3006,
            core_items: vec![3032, 3031, 3085],
            situational_items: vec![3036, 3033, 3072, 3026],
        },
        "jhin" | "missfortune" | "samira" | "draven" => PresetBuild {
            archetype_label: "Tirador Burst / Crítico",
            damage_kind: DamageKind::Physical,
            runes: RunePageRecommendation {
                primary_style_id: PRECISION,
                primary_perks: [8021, 8009, 9103, 8014],
                sub_style_id: SORCERY,
                secondary_perks: [8234, 8236],
                stat_shards: [SHARD_ADAPTIVE, SHARD_ADAPTIVE, SHARD_HP_FLAT],
            },
            default_boots: 3009,
            core_items: vec![6676, 3031, 3094],
            situational_items: vec![3036, 3033, 3072, 3026],
        },
        "kaisa" | "vayne" | "kogmaw" | "varus" => PresetBuild {
            archetype_label: "Tirador On-Hit / Velocidad",
            damage_kind: DamageKind::Physical,
            runes: RunePageRecommendation {
                primary_style_id: PRECISION,
                primary_perks: [8008, 8009, 9104, 8014],
                sub_style_id: INSPIRATION,
                secondary_perks: [8304, 8345],
                stat_shards: [SHARD_AS, SHARD_ADAPTIVE, SHARD_HP_FLAT],
            },
            default_boots: 3006,
            core_items: vec![6672, 3124, 3153],
            situational_items: vec![3091, 3302, 3157, 3026],
        },
        "ezreal" => PresetBuild {
            archetype_label: "Tirador Spellblade",
            damage_kind: DamageKind::Physical,
            runes: RunePageRecommendation {
                primary_style_id: PRECISION,
                primary_perks: [8005, 8009, 9105, 8017],
                sub_style_id: INSPIRATION,
                secondary_perks: [8304, 8345],
                stat_shards: [SHARD_AS, SHARD_ADAPTIVE, SHARD_HP_FLAT],
            },
            default_boots: 3158,
            core_items: vec![3078, 3004, 6694],
            situational_items: vec![3156, 3026, 3110, 6695],
        },
        // --- SUPPORT ---
        "thresh" | "nautilus" | "leona" | "blitzcrank" | "alistar" | "rell" => PresetBuild {
            archetype_label: "Soporte Engage / Tanque",
            damage_kind: DamageKind::Tank,
            runes: RunePageRecommendation {
                primary_style_id: RESOLVE,
                primary_perks: [8439, 8463, 8473, 8451],
                sub_style_id: INSPIRATION,
                secondary_perks: [8345, 8347],
                stat_shards: [SHARD_AH, SHARD_MS, SHARD_HP_FLAT],
            },
            default_boots: 3009,
            core_items: vec![3190, 3109, 3050],
            situational_items: vec![3075, 3110, 2504, 3107],
        },
        "lulu" | "nami" | "janna" | "soraka" | "milio" | "karma" => PresetBuild {
            archetype_label: "Soporte Encantador / Utilidad",
            damage_kind: DamageKind::SupportEnchanter,
            runes: RunePageRecommendation {
                primary_style_id: SORCERY,
                primary_perks: [8214, 8226, 8210, 8237],
                sub_style_id: RESOLVE,
                secondary_perks: [8473, 8453],
                stat_shards: [SHARD_AH, SHARD_ADAPTIVE, SHARD_HP_FLAT],
            },
            default_boots: 3158,
            core_items: vec![6617, 3107, 3504],
            situational_items: vec![6616, 3222, 3190, 6620],
        },
        "pyke" => PresetBuild {
            archetype_label: "Soporte Asesino",
            damage_kind: DamageKind::Physical,
            runes: RunePageRecommendation {
                primary_style_id: DOMINATION,
                primary_perks: [9923, 8143, 8140, 8106],
                sub_style_id: RESOLVE,
                secondary_perks: [8473, 8242],
                stat_shards: [SHARD_ADAPTIVE, SHARD_MS, SHARD_HP_FLAT],
            },
            default_boots: 3009,
            core_items: vec![3179, 3142, 3814],
            situational_items: vec![3026, 3156, 6695],
        },
        _ => return None,
    };

    let _ = role;
    Some(p)
}
