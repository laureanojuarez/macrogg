pub mod presets;
pub mod types;

use crate::ddragon::{ChampionInfo, GameCatalog};
use crate::engine::presets::{
    builtin_preset, ExternalBuildStore, PresetBuild, DOMINATION, INSPIRATION, PRECISION, RESOLVE,
    SHARD_ADAPTIVE, SHARD_AH, SHARD_AS, SHARD_HP_FLAT, SHARD_HP_SCALE, SHARD_MS, SHARD_TENACITY,
    SORCERY,
};
use crate::engine::types::{
    BuildRecommendation, DamageKind, ItemEntry, Role, RunePageRecommendation,
};
use crate::lcu::spells::{
    SPELL_BARRIER, SPELL_EXHAUST, SPELL_FLASH, SPELL_GHOST, SPELL_HEAL, SPELL_IGNITE, SPELL_SMITE,
    SPELL_TELEPORT,
};

const HEAVY_HEALERS: &[&str] = &[
    "aatrox", "soraka", "warwick", "drmundo", "vladimir", "sylas", "briar", "swain", "zac",
    "redkayn", "kayn", "yuumi", "fiora", "olaf", "illaoi", "darius", "ww", "sona", "nami",
];

const HEAVY_CC_CHAMPS: &[&str] = &[
    "nautilus", "leona", "amumu", "sejuani", "lissandra", "morgana", "lux", "thresh", "alistar",
    "rell", "maokai", "zac", "ashe", "varus", "twistedfate", "galio", "malzahar", "skarner",
    "braum", "rakan", "neeko", "veigar", "annie", "pantheon", "vi",
];

pub struct RecommendationEngine {
    external: ExternalBuildStore,
}

impl RecommendationEngine {
    pub fn new() -> Self {
        Self {
            external: ExternalBuildStore::load_default(),
        }
    }

    pub fn reload_external(&mut self) {
        self.external = ExternalBuildStore::load_default();
    }

    pub fn infer_default_role(champ: &ChampionInfo) -> Role {
        let has = |tag: &str| champ.tags.iter().any(|t| t.eq_ignore_ascii_case(tag));
        if has("Marksman") {
            Role::Bot
        } else if has("Support") && !has("Mage") {
            Role::Support
        } else if has("Mage") || has("Assassin") {
            Role::Mid
        } else if has("Tank") || has("Fighter") {
            Role::Top
        } else {
            Role::Mid
        }
    }

    pub fn recommend(
        &self,
        catalog: &GameCatalog,
        champ_id: i64,
        role: Role,
        enemy_champ_ids: &[i64],
    ) -> BuildRecommendation {
        let champ = catalog.champion_by_id(champ_id);
        let champ_name = champ
            .map(|c| c.name.clone())
            .unwrap_or_else(|| format!("Campeón #{}", champ_id));
        let champ_key = champ
            .map(|c| c.key_name.clone())
            .unwrap_or_else(|| champ_name.clone());

        // 1. Base recommendation:
        //    Priority:
        //      a) Reliable Riot API / custom builds.json entry (>= 3 games or >= 2 OTP games or hand-edited)
        //      b) Built-in curated preset for this champion
        //      c) Low-sample Riot API entry (if champion has no curated preset)
        //      d) Smart primary-tag archetype fallback
        let has_curated = builtin_preset(&champ_key, role).is_some();
        let ext_match = self.external.find(&champ_key, role, !has_curated);

        let (
            mut runes,
            damage_kind,
            archetype_label,
            source_label,
            meta_stats_label,
            external_spells,
            mut default_boots,
            mut core_ids,
            mut sit_ids,
            custom_starters,
        ) = if let Some(ext) = ext_match {
            let dk = infer_damage_kind(champ, role);
            let stats_badge = format_meta_stats(ext);
            let src = match (&ext.region, &ext.patch) {
                (Some(r), Some(p)) => format!("Riot API ({} · {})", r.to_uppercase(), p),
                _ => "builds.json".to_string(),
            };
            (
                ext.runes.clone(),
                dk,
                ext.archetype_label
                    .clone()
                    .unwrap_or_else(|| "Meta High Elo / OTP".to_string()),
                src,
                stats_badge,
                ext.summoner_spells,
                ext.boots
                    .as_ref()
                    .and_then(|b| b.first().copied())
                    .unwrap_or(3047),
                ext.core.clone(),
                ext.situational.clone(),
                ext.starters.clone(),
            )
        } else if let Some(preset) = builtin_preset(&champ_key, role) {
            (
                preset.runes,
                preset.damage_kind,
                preset.archetype_label.to_string(),
                "Preset curado".to_string(),
                None,
                None,
                preset.default_boots,
                preset.core_items,
                preset.situational_items,
                None,
            )
        } else {
            let fallback = generate_archetype_build(champ, role);
            (
                fallback.runes,
                fallback.damage_kind,
                fallback.archetype_label.to_string(),
                "Motor adaptativo".to_string(),
                None,
                None,
                fallback.default_boots,
                fallback.core_items,
                fallback.situational_items,
                None,
            )
        };

        let summoner_spells = resolve_summoner_spells(&champ_key, champ, role, external_spells);

        // 2. Role-aware starter items
        let starters = if let Some(custom) = custom_starters {
            custom
                .into_iter()
                .filter(|&id| catalog.item_exists(id))
                .map(|id| ItemEntry::new(id, 1, ""))
                .collect()
        } else {
            starters_for_role(role, damage_kind, catalog)
        };

        // 3. Comp-aware dynamic adaptation against enemy picks in Champ Select
        let mut adaptations = Vec::new();
        let mut boots_list: Vec<ItemEntry> = Vec::new();
        let enemy_profile_summary = if !enemy_champ_ids.is_empty() {
            let profile = analyze_enemies(catalog, enemy_champ_ids);

            // Boots adaptation
            if profile.heavy_cc >= 2 || profile.ap_threats >= 3 {
                if default_boots != 3111 {
                    adaptations.push(format!(
                        "Comp enemiga con {} AP / {} CC fuerte → priorizá Botas de Mercurio",
                        profile.ap_threats, profile.heavy_cc
                    ));
                    boots_list.push(ItemEntry::new(3111, 1, "Recomendada vs AP/CC"));
                }
            } else if profile.ad_threats >= 3 && damage_kind != DamageKind::Magic {
                if default_boots != 3047 {
                    adaptations.push(format!(
                        "Comp enemiga mayormente AD ({}/5) → considerá Botas Blindadas",
                        profile.ad_threats
                    ));
                    boots_list.push(ItemEntry::new(3047, 1, "Recomendada vs Full AD"));
                }
            }

            // Defense shard adaptation for heavy CC
            if profile.heavy_cc >= 2 {
                runes.stat_shards[2] = SHARD_TENACITY;
                adaptations.push("Fragmento defensivo ajustado a Tenacidad por exceso de CC enemigo".to_string());
            }

            // Anti-Heal adaptation
            if profile.healers >= 2 {
                let antiheal = match damage_kind {
                    DamageKind::Magic => 3165, // Morellonomicon
                    DamageKind::Tank => 3075,  // Thornmail
                    DamageKind::Physical => {
                        if role == Role::Bot {
                            3033 // Mortal Reminder
                        } else {
                            6609 // Chempunk Chainsword
                        }
                    }
                    DamageKind::SupportEnchanter => 3165,
                };
                if !sit_ids.contains(&antiheal) && !core_ids.contains(&antiheal) {
                    sit_ids.insert(0, antiheal);
                }
                adaptations.push(format!(
                    "Curación alta enemiga ({} campeones) → agregamos corta-curas prioritario",
                    profile.healers
                ));
            }

            // Anti-Tank penetration adaptation
            if profile.tanks >= 2 {
                let pen_item = match damage_kind {
                    DamageKind::Magic => 3135,    // Void Staff
                    DamageKind::Physical => {
                        if role == Role::Bot {
                            3036 // Lord Dominik's Regards
                        } else {
                            3071 // Black Cleaver
                        }
                    }
                    _ => 0,
                };
                if pen_item != 0 && !sit_ids.contains(&pen_item) && !core_ids.contains(&pen_item) {
                    sit_ids.insert(0, pen_item);
                    adaptations.push(format!(
                        "Frontline pesada ({} tanques) → priorizá penetración temprana",
                        profile.tanks
                    ));
                }
            }

            // Heavy AP defensive tech
            if profile.ap_threats >= 3 {
                let mr_item = match damage_kind {
                    DamageKind::Physical => 3156, // Maw of Malmortius
                    DamageKind::Magic => 3102,    // Banshee's Veil
                    DamageKind::Tank => 2504,     // Kaenic Rookern
                    DamageKind::SupportEnchanter => 3190,
                };
                if !sit_ids.contains(&mr_item) && !core_ids.contains(&mr_item) {
                    sit_ids.insert(0, mr_item);
                }
            }

            // Heavy AD defensive tech
            if profile.ad_threats >= 3 {
                let armor_item = match damage_kind {
                    DamageKind::Physical => 6333, // Death's Dance
                    DamageKind::Magic => 3157,    // Zhonya's Hourglass
                    DamageKind::Tank => 3110,     // Frozen Heart
                    DamageKind::SupportEnchanter => 3190,
                };
                if !sit_ids.contains(&armor_item) && !core_ids.contains(&armor_item) {
                    sit_ids.insert(0, armor_item);
                }
            }

            Some(format!(
                "Enemigos ({}): {} AD · {} AP · {} Tanques · {} Curación · {} CC",
                enemy_champ_ids.len(),
                profile.ad_threats,
                profile.ap_threats,
                profile.tanks,
                profile.healers,
                profile.heavy_cc
            ))
        } else {
            None
        };

        if !catalog.item_exists(default_boots) {
            default_boots = 3047;
        }
        if !boots_list.iter().any(|b| b.id == default_boots) {
            boots_list.push(ItemEntry::new(default_boots, 1, "Estándar"));
        }

        // 4. Patch validation pass: filter out any item retired in the live patch
        core_ids.retain(|&id| catalog.item_exists(id));
        sit_ids.retain(|&id| catalog.item_exists(id) && !core_ids.contains(&id));
        sit_ids.truncate(5);

        let core = core_ids
            .into_iter()
            .enumerate()
            .map(|(i, id)| ItemEntry::new(id, 1, format!("Core #{}", i + 1)))
            .collect();

        let situational = sit_ids
            .into_iter()
            .map(|id| ItemEntry::new(id, 1, "Situacional"))
            .collect();

        // 5. Patch rune validation pass: ensure every rune ID exists in live runesReforged.json
        sanitize_runes(catalog, &mut runes);

        BuildRecommendation {
            champion_id: champ_id,
            champion_key: champ_key,
            champion_name: champ_name,
            role,
            archetype_label,
            source_label,
            meta_stats_label,
            summoner_spells,
            runes,
            starters,
            boots: boots_list,
            core,
            situational,
            adaptations,
            enemy_profile_summary,
        }
    }
}

fn resolve_summoner_spells(
    champ_key: &str,
    champ: Option<&ChampionInfo>,
    role: Role,
    external_spells: Option<[u32; 2]>,
) -> [u32; 2] {
    let key = champ_key.to_ascii_lowercase();

    // Jungle safety net: ALWAYS ensure Smite is equipped
    if role == Role::Jungle {
        if let Some(ext) = external_spells {
            if ext[0] == SPELL_SMITE || ext[1] == SPELL_SMITE {
                return ext;
            }
        }
        return match key.as_str() {
            "hecarim" | "udyr" | "karthus" => [SPELL_GHOST, SPELL_SMITE],
            "shaco" => [SPELL_IGNITE, SPELL_SMITE],
            _ => [SPELL_FLASH, SPELL_SMITE],
        };
    }

    if let Some(ext) = external_spells {
        if ext[0] != 0 && ext[1] != 0 && ext[0] != ext[1] {
            return ext;
        }
    }

    // Champion-specific preferences when not overridden by Riot API data
    match key.as_str() {
        "darius" | "nasus" | "singed" | "tryndamere" => return [SPELL_FLASH, SPELL_GHOST],
        "garen" | "katarina" | "zed" | "talon" | "qiyana" | "akali" | "fizz" | "leblanc"
        | "yasuo" | "yone" | "pyke" => return [SPELL_FLASH, SPELL_IGNITE],
        "camille" | "gwen" => return [SPELL_TELEPORT, SPELL_IGNITE],
        "yuumi" => return [SPELL_EXHAUST, SPELL_HEAL],
        _ => {}
    }

    let has = |tag: &str| {
        champ
            .map(|c| c.tags.iter().any(|t| t.eq_ignore_ascii_case(tag)))
            .unwrap_or(false)
    };

    match role {
        Role::Top => [SPELL_FLASH, SPELL_TELEPORT],
        Role::Jungle => [SPELL_FLASH, SPELL_SMITE],
        Role::Mid => {
            if has("Assassin") {
                [SPELL_FLASH, SPELL_IGNITE]
            } else {
                [SPELL_FLASH, SPELL_TELEPORT]
            }
        }
        Role::Bot => [SPELL_FLASH, SPELL_BARRIER],
        Role::Support => {
            if has("Tank") || has("Assassin") {
                [SPELL_FLASH, SPELL_IGNITE]
            } else {
                [SPELL_FLASH, SPELL_HEAL]
            }
        }
    }
}

fn format_meta_stats(ext: &presets::ExternalBuildEntry) -> Option<String> {
    let games = ext.games?;
    let mut parts = Vec::new();
    if let Some(wr) = ext.winrate {
        parts.push(format!("{:.1}% WR", wr));
    }
    if let Some(otp) = ext.otp_games {
        if otp > 0 {
            parts.push(format!("{} partidas ({} OTP)", games, otp));
        } else {
            parts.push(format!("{} partidas", games));
        }
    } else {
        parts.push(format!("{} partidas", games));
    }
    Some(parts.join(" · "))
}

fn sanitize_runes(catalog: &GameCatalog, runes: &mut RunePageRecommendation) {
    for slot_idx in 0..4 {
        runes.primary_perks[slot_idx] =
            catalog.ensure_valid_rune(runes.primary_style_id, slot_idx, runes.primary_perks[slot_idx]);
    }
    runes.secondary_perks = catalog.ensure_valid_secondary(
        runes.sub_style_id,
        runes.secondary_perks[0],
        runes.secondary_perks[1],
    );
}

fn starters_for_role(role: Role, damage_kind: DamageKind, catalog: &GameCatalog) -> Vec<ItemEntry> {
    let raw: Vec<(u32, u32, &str)> = match role {
        Role::Jungle => {
            let pet = match damage_kind {
                DamageKind::Tank => 1103,     // Mosstomper
                DamageKind::Magic => 1102,    // Gustwalker
                _ => 1101,                    // Scorchclaw
            };
            vec![(pet, 1, "Mascota de Jungla"), (2003, 1, "Poción"), (3340, 1, "Centinela")]
        }
        Role::Support => {
            vec![(3865, 1, "Ítem de Soporte"), (2003, 2, "Pociones"), (3340, 1, "Centinela")]
        }
        _ => match damage_kind {
            DamageKind::Magic => vec![(1056, 1, "Anillo de Doran"), (2003, 2, "Pociones"), (3340, 1, "Centinela")],
            DamageKind::Tank => vec![(1054, 1, "Escudo de Doran"), (2003, 1, "Poción"), (3340, 1, "Centinela")],
            _ => vec![(1055, 1, "Espada de Doran"), (2003, 1, "Poción"), (3340, 1, "Centinela")],
        },
    };

    raw.into_iter()
        .filter(|(id, _, _)| catalog.item_exists(*id))
        .map(|(id, count, note)| ItemEntry::new(id, count, note))
        .collect()
}

struct EnemyProfile {
    ad_threats: usize,
    ap_threats: usize,
    tanks: usize,
    healers: usize,
    heavy_cc: usize,
}

fn analyze_enemies(catalog: &GameCatalog, enemy_ids: &[i64]) -> EnemyProfile {
    let mut profile = EnemyProfile {
        ad_threats: 0,
        ap_threats: 0,
        tanks: 0,
        healers: 0,
        heavy_cc: 0,
    };

    for &id in enemy_ids {
        let Some(champ) = catalog.champion_by_id(id) else {
            continue;
        };
        let key = champ.key_name.to_ascii_lowercase();
        let has = |t: &str| champ.tags.iter().any(|tag| tag.eq_ignore_ascii_case(t));

        if has("Tank") || champ.defense >= 8 {
            profile.tanks += 1;
        }
        if champ.magic >= champ.attack && (has("Mage") || champ.magic >= 6) {
            profile.ap_threats += 1;
        } else if champ.attack >= 5 || has("Marksman") || has("Fighter") || has("Assassin") {
            profile.ad_threats += 1;
        }

        if HEAVY_HEALERS.contains(&key.as_str()) {
            profile.healers += 1;
        }
        if HEAVY_CC_CHAMPS.contains(&key.as_str()) || has("Tank") {
            profile.heavy_cc += 1;
        }
    }

    profile
}

fn infer_damage_kind(champ: Option<&ChampionInfo>, role: Role) -> DamageKind {
    let Some(c) = champ else {
        return DamageKind::Physical;
    };
    let has = |t: &str| c.tags.iter().any(|tag| tag.eq_ignore_ascii_case(t));
    if role == Role::Support && has("Support") && !has("Tank") {
        return DamageKind::SupportEnchanter;
    }
    if has("Tank") && c.defense >= 7 {
        return DamageKind::Tank;
    }
    if c.magic > c.attack && (has("Mage") || c.magic >= 6) {
        DamageKind::Magic
    } else {
        DamageKind::Physical
    }
}

fn generate_archetype_build(champ: Option<&ChampionInfo>, role: Role) -> PresetBuild {
    let Some(c) = champ else {
        return PresetBuild {
            archetype_label: "Luchador AD Estándar",
            damage_kind: DamageKind::Physical,
            runes: RunePageRecommendation {
                primary_style_id: PRECISION,
                primary_perks: [8010, 9111, 9104, 8299],
                sub_style_id: RESOLVE,
                secondary_perks: [8473, 8451],
                stat_shards: [SHARD_AS, SHARD_ADAPTIVE, SHARD_HP_FLAT],
            },
            default_boots: 3047,
            core_items: vec![3078, 6610, 3053],
            situational_items: vec![6333, 3071, 3156, 3026],
        };
    };

    let has = |t: &str| c.tags.iter().any(|tag| tag.eq_ignore_ascii_case(t));
    let primary_tag = c.tags.first().map(|s| s.as_str()).unwrap_or("");
    let is_primary = |t: &str| primary_tag.eq_ignore_ascii_case(t);
    let is_ap = c.magic > c.attack;

    if role == Role::Support {
        if is_primary("Tank") || (has("Tank") && c.defense >= 7) {
            return PresetBuild {
                archetype_label: "Soporte Tanque / Engage",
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
            };
        } else if is_primary("Mage") {
            return PresetBuild {
                archetype_label: "Soporte Mago / Daño",
                damage_kind: DamageKind::Magic,
                runes: RunePageRecommendation {
                    primary_style_id: SORCERY,
                    primary_perks: [8229, 8226, 8210, 8237],
                    sub_style_id: INSPIRATION,
                    secondary_perks: [8345, 8347],
                    stat_shards: [SHARD_ADAPTIVE, SHARD_ADAPTIVE, SHARD_HP_FLAT],
                },
                default_boots: 3020,
                core_items: vec![6653, 3116, 3157],
                situational_items: vec![3165, 3135, 4645],
            };
        } else {
            return PresetBuild {
                archetype_label: "Soporte Encantador",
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
                situational_items: vec![6616, 3222, 3190],
            };
        }
    }

    if is_primary("Marksman") || role == Role::Bot {
        return PresetBuild {
            archetype_label: "Tirador AD / Crítico",
            damage_kind: DamageKind::Physical,
            runes: RunePageRecommendation {
                primary_style_id: PRECISION,
                primary_perks: [8008, 9101, 9104, 8017],
                sub_style_id: INSPIRATION,
                secondary_perks: [8304, 8345],
                stat_shards: [SHARD_AS, SHARD_ADAPTIVE, SHARD_HP_FLAT],
            },
            default_boots: 3006,
            core_items: vec![3032, 3031, 3094],
            situational_items: vec![3036, 3033, 3072, 3026],
        };
    }

    // Check PRIMARY Fighter BEFORE Assassin so Fighter/Assassin hybrids (Briar, Riven, Yi, Nocturne, Pantheon, etc.)
    // get Precision (Conqueror/PTA) bruiser builds instead of Electrocute Lethality!
    if is_primary("Fighter") {
        if is_ap {
            return PresetBuild {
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
                core_items: vec![4633, 6653, 3157],
                situational_items: vec![3116, 3089, 3135, 3102],
            };
        }
        return PresetBuild {
            archetype_label: "Luchador AD",
            damage_kind: DamageKind::Physical,
            runes: RunePageRecommendation {
                primary_style_id: PRECISION,
                primary_perks: [8010, 9111, 9104, 8299],
                sub_style_id: RESOLVE,
                secondary_perks: [8473, 8451],
                stat_shards: [SHARD_AS, SHARD_ADAPTIVE, SHARD_HP_FLAT],
            },
            default_boots: 3047,
            core_items: vec![6610, 3071, 3053],
            situational_items: vec![6333, 3156, 3026, 3075],
        };
    }

    if is_primary("Tank") || (has("Tank") && c.defense >= 8) {
        return PresetBuild {
            archetype_label: "Tanque / Frontline",
            damage_kind: DamageKind::Tank,
            runes: RunePageRecommendation {
                primary_style_id: RESOLVE,
                primary_perks: [8437, 8446, 8429, 8451],
                sub_style_id: INSPIRATION,
                secondary_perks: [8345, 8410],
                stat_shards: [SHARD_AH, SHARD_HP_SCALE, SHARD_HP_FLAT],
            },
            default_boots: 3047,
            core_items: vec![3068, 3075, 6665],
            situational_items: vec![2504, 3110, 3143, 3065],
        };
    }

    if is_primary("Assassin") && !is_ap {
        return PresetBuild {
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
            situational_items: vec![3814, 6695, 3156, 3026],
        };
    }

    if is_ap && is_primary("Assassin") {
        return PresetBuild {
            archetype_label: "Asesino AP",
            damage_kind: DamageKind::Magic,
            runes: RunePageRecommendation {
                primary_style_id: DOMINATION,
                primary_perks: [8112, 8143, 8140, 8106],
                sub_style_id: SORCERY,
                secondary_perks: [8210, 8237],
                stat_shards: [SHARD_ADAPTIVE, SHARD_ADAPTIVE, SHARD_HP_FLAT],
            },
            default_boots: 3020,
            core_items: vec![3100, 4645, 3157],
            situational_items: vec![3089, 3135, 3102],
        };
    }

    if is_ap || is_primary("Mage") {
        let uses_mana = c.partype.eq_ignore_ascii_case("Mana");
        let first_item = if uses_mana { 6655 } else { 6653 };
        return PresetBuild {
            archetype_label: "Mago AP",
            damage_kind: DamageKind::Magic,
            runes: RunePageRecommendation {
                primary_style_id: SORCERY,
                primary_perks: [8229, 8226, 8210, 8237],
                sub_style_id: INSPIRATION,
                secondary_perks: [8345, 8347],
                stat_shards: [SHARD_AH, SHARD_ADAPTIVE, SHARD_HP_SCALE],
            },
            default_boots: 3020,
            core_items: vec![first_item, 4645, 3089],
            situational_items: vec![3157, 3135, 3102, 3165],
        };
    }

    // Default AD Fighter / Bruiser
    PresetBuild {
        archetype_label: "Luchador AD",
        damage_kind: DamageKind::Physical,
        runes: RunePageRecommendation {
            primary_style_id: PRECISION,
            primary_perks: [8010, 9111, 9104, 8299],
            sub_style_id: RESOLVE,
            secondary_perks: [8473, 8451],
            stat_shards: [SHARD_AS, SHARD_ADAPTIVE, SHARD_HP_FLAT],
        },
        default_boots: 3047,
        core_items: vec![3078, 6610, 3053],
        situational_items: vec![6333, 3071, 3156, 3026],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ddragon::ChampionInfo;
    use std::collections::HashMap;

    fn mock_catalog() -> GameCatalog {
        let mut champions = HashMap::new();
        champions.insert(
            103,
            ChampionInfo {
                id: 103,
                key_name: "Ahri".to_string(),
                name: "Ahri".to_string(),
                tags: vec!["Mage".to_string(), "Assassin".to_string()],
                partype: "Mana".to_string(),
                attack: 3,
                defense: 4,
                magic: 8,
            },
        );
        // Heavy AP + CC + Healing enemy team
        for (id, key, tags, atk, def, mag) in [
            (266, "Aatrox", vec!["Fighter"], 8, 4, 3),
            (16, "Soraka", vec!["Support", "Mage"], 2, 5, 7),
            (111, "Nautilus", vec!["Tank", "Support"], 4, 6, 6),
            (99, "Lux", vec!["Mage", "Support"], 2, 4, 9),
            (127, "Lissandra", vec!["Mage"], 2, 5, 8),
        ] {
            champions.insert(
                id,
                ChampionInfo {
                    id,
                    key_name: key.to_string(),
                    name: key.to_string(),
                    tags: tags.into_iter().map(String::from).collect(),
                    partype: "Mana".to_string(),
                    attack: atk,
                    defense: def,
                    magic: mag,
                },
            );
        }

        let mut rune_trees = HashMap::new();
        rune_trees.insert(
            DOMINATION,
            vec![
                vec![8112, 8128, 9923],
                vec![8126, 8139, 8143],
                vec![8137, 8140, 8141],
                vec![8135, 8105, 8106],
            ],
        );
        rune_trees.insert(
            SORCERY,
            vec![
                vec![8214, 8229, 8230],
                vec![8224, 8226, 8275],
                vec![8210, 8234, 8233],
                vec![8237, 8232, 8236],
            ],
        );

        GameCatalog {
            patch: "16.1.1".to_string(),
            champions,
            rune_trees,
            ..Default::default()
        }
    }

    #[test]
    fn adapts_boots_shard_and_antiheal_vs_heavy_ap_cc_heal() {
        let catalog = mock_catalog();
        let engine = RecommendationEngine::new();
        let rec = engine.recommend(&catalog, 103, Role::Mid, &[266, 16, 111, 99, 127]);

        // Should recommend Mercury's Treads (3111) first vs heavy AP/CC
        assert_eq!(rec.boots.first().map(|b| b.id), Some(3111));
        // Defense shard should adapt to Tenacity (5013)
        assert_eq!(rec.runes.stat_shards[2], SHARD_TENACITY);
        // Should add Morellonomicon (3165) for anti-heal
        assert!(rec.situational.iter().any(|i| i.id == 3165));
        // Should always produce exactly 9 perk IDs for LCU
        assert_eq!(rec.runes.all_perk_ids().len(), 9);
    }

    #[test]
    fn jungle_role_uses_jungle_pet_starter() {
        let catalog = mock_catalog();
        let engine = RecommendationEngine::new();
        let rec = engine.recommend(&catalog, 266, Role::Jungle, &[]);
        assert!(rec.starters.iter().any(|i| matches!(i.id, 1101..=1103)));
        assert!(rec.summoner_spells.contains(&SPELL_SMITE));
    }

    #[test]
    fn briar_and_fighter_assassins_never_get_electrocute() {
        let mut catalog = mock_catalog();
        catalog.champions.insert(
            233,
            ChampionInfo {
                id: 233,
                key_name: "Briar".to_string(),
                name: "Briar".to_string(),
                tags: vec!["Fighter".to_string(), "Assassin".to_string()],
                partype: "Fury".to_string(),
                attack: 9,
                defense: 5,
                magic: 3,
            },
        );
        catalog.champions.insert(
            999,
            ChampionInfo {
                id: 999,
                key_name: "CustomFighterAssassin".to_string(),
                name: "CustomFighterAssassin".to_string(),
                tags: vec!["Fighter".to_string(), "Assassin".to_string()],
                partype: "Mana".to_string(),
                attack: 8,
                defense: 5,
                magic: 2,
            },
        );

        let engine = RecommendationEngine::new();
        let briar = engine.recommend(&catalog, 233, Role::Jungle, &[]);
        assert_eq!(briar.runes.primary_style_id, PRECISION);
        assert_eq!(briar.runes.primary_perks[0], 8005); // Press the Attack, NOT Electrocute

        let generic = engine.recommend(&catalog, 999, Role::Jungle, &[]);
        assert_eq!(generic.runes.primary_style_id, PRECISION);
        assert_eq!(generic.runes.primary_perks[0], 8010); // Conqueror, NOT Electrocute
    }
}
