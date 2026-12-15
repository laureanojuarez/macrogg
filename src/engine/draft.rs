use crate::ddragon::{ChampionInfo, GameCatalog};
use crate::engine::presets::{
    ExternalBuildStore, PRECISION, RESOLVE, SHARD_HP_FLAT, SHARD_HP_SCALE, SHARD_TENACITY,
};
use crate::engine::types::{
    DamageKind, DraftAnalysisSummary, ItemEntry, Role, RunePageRecommendation,
};
use crate::lcu::spells::{SPELL_BARRIER, SPELL_CLEANSE, SPELL_EXHAUST, SPELL_FLASH, SPELL_SMITE};

const HEAVY_HEALERS: &[&str] = &[
    "aatrox", "soraka", "warwick", "drmundo", "vladimir", "sylas", "briar", "swain", "zac",
    "kayn", "yuumi", "fiora", "olaf", "illaoi", "darius", "sona", "nami", "senna", "nilah",
];

const HEAVY_CC_CHAMPS: &[&str] = &[
    "nautilus", "leona", "amumu", "sejuani", "lissandra", "morgana", "lux", "thresh", "alistar",
    "rell", "maokai", "zac", "ashe", "varus", "twistedfate", "galio", "malzahar", "skarner",
    "braum", "rakan", "neeko", "veigar", "annie", "pantheon", "vi", "kennen", "ornn", "udyr",
];

const HEAVY_SHIELDERS: &[&str] = &[
    "lulu", "janna", "karma", "ivern", "tahmkench", "shen", "sett", "orianna", "nautilus",
    "milio", "lux", "seraphine", "riven", "mordekaiser", "yone", "yasuo", "viktor",
];

const RANGED_POKE_CHAMPS: &[&str] = &[
    "lux", "xerath", "velkoz", "hwei", "jayce", "teemo", "kennen", "quinn", "vayne", "caitlyn",
    "ezreal", "varus", "ashe", "syndra", "orianna", "viktor", "karma", "brand", "zyra", "ziggs",
    "mel", "aurora", "corki", "smolder", "jhin", "senna", "missfortune", "sivir", "gnar", "kayle",
];

const MELEE_BURST_CHAMPS: &[&str] = &[
    "zed", "talon", "qiyana", "fizz", "akali", "katarina", "ekko", "yasuo", "yone", "riven",
    "renekton", "pantheon", "darius", "sett", "irelia", "camille", "jax", "fiora", "briar",
    "khazix", "rengar", "pyke", "ambessa", "naafiri", "leblanc", "sylas", "diana", "wukong",
];

const JUNGLE_PRIMARY: &[&str] = &[
    "leesin", "viego", "khazix", "rengar", "kayn", "graves", "amumu", "sejuani", "zac", "rammus",
    "briar", "masteryi", "belveth", "nocturne", "warwick", "hecarim", "udyr", "lillia", "kindred",
    "shaco", "elise", "evelynn", "nidalee", "reksai", "vi", "jarvaniv", "xinzhao", "ivern",
    "fiddlesticks", "karthus", "ekko", "diana", "skarner", "taliyah", "shyvana", "wukong",
];

const SUPPORT_PRIMARY: &[&str] = &[
    "thresh", "nautilus", "leona", "blitzcrank", "alistar", "rell", "lulu", "nami", "janna",
    "soraka", "milio", "karma", "pyke", "braum", "rakan", "bard", "yuumi", "senna", "renata",
    "taric", "sona", "seraphine", "zyra", "morgana", "tahmkench", "poppy",
];

const TOP_PRIMARY: &[&str] = &[
    "darius", "garen", "sett", "aatrox", "illaoi", "jax", "camille", "irelia", "fiora",
    "mordekaiser", "gwen", "rumble", "riven", "renekton", "ambessa", "kled", "olaf", "ornn",
    "malphite", "shen", "drmundo", "ksante", "chogath", "sion", "nasus", "tryndamere", "urgot",
    "yorick", "gnar", "jayce", "kennen", "teemo", "singed", "gangplank", "quinn", "kayle",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LaneThreatStyle {
    RangedPoke,
    MeleeBurst,
    TankExtended,
    Balanced,
}

impl LaneThreatStyle {
    pub fn label(self) -> &'static str {
        match self {
            LaneThreatStyle::RangedPoke => "Poke a distancia",
            LaneThreatStyle::MeleeBurst => "All-in / Burst cuerpo a cuerpo",
            LaneThreatStyle::TankExtended => "Tanque / Peleas largas",
            LaneThreatStyle::Balanced => "Matchup estándar",
        }
    }
}

pub struct TeamProfile {
    pub count: usize,
    pub ad: usize,
    pub ap: usize,
    pub tanks: usize,
    pub healers: usize,
    pub heavy_cc: usize,
    pub shielders: usize,
    pub melee_frontline: usize,
}

pub struct DraftContext<'a> {
    pub my_champ_id: i64,
    pub my_role: Role,
    pub my_damage_kind: DamageKind,
    pub ally_ids: &'a [i64],
    pub enemy_ids: &'a [i64],
    pub draft_complete: bool,
    pub total_picks: usize,
    pub expected_picks: usize,
}

/// Applies full 10-champion matchup & team-composition optimization to runes, spells, boots, and items.
pub fn optimize_for_full_draft(
    catalog: &GameCatalog,
    external: &ExternalBuildStore,
    ctx: &DraftContext<'_>,
    runes: &mut RunePageRecommendation,
    summoner_spells: &mut [u32; 2],
    default_boots: u32,
    boots_list: &mut Vec<ItemEntry>,
    core_ids: &mut Vec<u32>,
    sit_ids: &mut Vec<u32>,
    adaptations: &mut Vec<String>,
) -> Option<DraftAnalysisSummary> {
    if ctx.enemy_ids.is_empty() && ctx.ally_ids.is_empty() {
        return None;
    }

    let enemy_profile = analyze_team(catalog, ctx.enemy_ids);
    let mut full_ally_ids = Vec::with_capacity(ctx.ally_ids.len() + 1);
    full_ally_ids.push(ctx.my_champ_id);
    full_ally_ids.extend_from_slice(ctx.ally_ids);
    let ally_profile = analyze_team(catalog, &full_ally_ids);

    // 1. Identify direct lane opponent from enemy team
    let lane_opponent = infer_lane_opponent(catalog, external, ctx.enemy_ids, ctx.my_role);
    let (lane_opp_id, lane_opp_name, lane_style) = if let Some(opp) = lane_opponent {
        let style = classify_lane_threat(opp);
        (Some(opp.id), Some(opp.name.clone()), Some(style))
    } else {
        (None, None, None)
    };

    // --- A. DIRECT LANE MATCHUP ADAPTATIONS (Runes + Shards + Early Tech) ---
    if let (Some(opp), Some(style)) = (lane_opponent, lane_style) {
        let opp_key = opp.key_name.to_ascii_lowercase();
        let opp_is_ap = opp.magic > opp.attack;
        let opp_is_ad_assassin = !opp_is_ap && MELEE_BURST_CHAMPS.contains(&opp_key.as_str());

        // Resolve Row 2 rune adaptation: Second Wind (8444) vs Poke, Bone Plating (8473) vs Melee Burst
        adapt_resolve_row2(runes, style, &opp.name, adaptations);

        // Defense stat shard for laning vs teamfight CC
        if enemy_profile.heavy_cc >= 2 {
            if runes.stat_shards[2] != SHARD_TENACITY {
                runes.stat_shards[2] = SHARD_TENACITY;
                adaptations.push(format!(
                    "Mucho CC enemigo ({} campeones) → Fragmento defensivo a Tenacidad",
                    enemy_profile.heavy_cc
                ));
            }
        } else {
            match style {
                LaneThreatStyle::MeleeBurst => {
                    runes.stat_shards[2] = SHARD_HP_FLAT;
                    adaptations.push(format!(
                        "Matchup vs {} (All-in temprano) → Vida fija (+65) para sobrevivir niveles 1–6",
                        opp.name
                    ));
                }
                LaneThreatStyle::TankExtended => {
                    runes.stat_shards[2] = SHARD_HP_SCALE;
                    adaptations.push(format!(
                        "Matchup vs {} (Pelea larga) → Vida progresiva para escalar",
                        opp.name
                    ));
                }
                _ => {}
            }
        }

        // Squishy Mid Mage vs AD Assassin (Zed, Talon, Qiyana, Yone, Yasuo)
        if ctx.my_role == Role::Mid && ctx.my_damage_kind == DamageKind::Magic && opp_is_ad_assassin
        {
            promote_item(sit_ids, core_ids, 3157); // Zhonya's Hourglass
            adaptations.push(format!(
                "Rival directo {} (Asesino AD) → Reloj de Arena de Zhonya prioritario",
                opp.name
            ));
            // Suggest Barrier instead of Teleport if currently running TP vs lethal burst assassin
            if summoner_spells.contains(&12) && !summoner_spells.contains(&SPELL_SMITE) {
                *summoner_spells = [SPELL_FLASH, SPELL_BARRIER];
                adaptations.push(format!(
                    "Hechizo adaptado vs burst de {} → Barrera en lugar de TP",
                    opp.name
                ));
            }
        }
    } else if enemy_profile.heavy_cc >= 2 && runes.stat_shards[2] != SHARD_TENACITY {
        runes.stat_shards[2] = SHARD_TENACITY;
        adaptations.push(format!(
            "Comp enemiga con {} campeones de CC fuerte → Fragmento de Tenacidad",
            enemy_profile.heavy_cc
        ));
    }

    // --- B. PRECISION KEYSTONE & ROW 3 ADAPTATIONS vs FULL ENEMY COMP ---
    if runes.primary_style_id == PRECISION {
        // Row 3: Cut Down (8017) when facing >= 2 Tanks
        if enemy_profile.tanks >= 2 && runes.primary_perks[3] != 8017 {
            runes.primary_perks[3] = 8017;
            adaptations.push(format!(
                "Enemigos con {} tanques → Corte (Cut Down) en vez de Golpe de Gracia",
                enemy_profile.tanks
            ));
        }
        // Fighter Keystone swap: PTA (8005) -> Conqueror (8010) into 3+ heavy melee/tank comp
        if runes.primary_perks[0] == 8005
            && ctx.my_damage_kind == DamageKind::Physical
            && ctx.my_role != Role::Bot
            && enemy_profile.melee_frontline >= 3
        {
            runes.primary_perks[0] = 8010;
            adaptations.push(format!(
                "Composición rival muy cuerpo a cuerpo ({} melés/tanques) → Conquistador rinde más en peleas largas",
                enemy_profile.melee_frontline
            ));
        }
    }

    // --- C. SUMMONER SPELL ADAPTATION vs EXTREME CC (Mid/ADC only) ---
    if matches!(ctx.my_role, Role::Mid | Role::Bot)
        && enemy_profile.heavy_cc >= 3
        && !summoner_spells.contains(&SPELL_SMITE)
        && !summoner_spells.contains(&SPELL_EXHAUST)
    {
        *summoner_spells = [SPELL_FLASH, SPELL_CLEANSE];
        adaptations.push(format!(
            "Exceso de CC rival ({} campeones) → Limpieza (Cleanse) recomendada",
            enemy_profile.heavy_cc
        ));
    }

    // --- D. ALLY TEAM BALANCE ADAPTATION (5-Ally Synergy) ---
    if ally_profile.count >= 4 {
        if ally_profile.ad >= 4 && ally_profile.ap <= 1 && ctx.my_damage_kind == DamageKind::Physical
        {
            let pen_item = if ctx.my_role == Role::Bot {
                3036 // Lord Dominik's
            } else {
                3071 // Black Cleaver
            };
            promote_item(sit_ids, core_ids, pen_item);
            adaptations.push(format!(
                "Tu equipo es casi Full AD ({} AD / {} AP) → los rivales acumularán Armadura, priorizá penetración",
                ally_profile.ad, ally_profile.ap
            ));
        } else if ally_profile.ap >= 4
            && ally_profile.ad <= 1
            && ctx.my_damage_kind == DamageKind::Magic
        {
            promote_item(sit_ids, core_ids, 3135); // Void Staff
            adaptations.push(format!(
                "Tu equipo es casi Full AP ({} AP / {} AD) → priorizá Báculo del Vacío temprano",
                ally_profile.ap, ally_profile.ad
            ));
        }

        if ally_profile.tanks == 0 && ctx.my_damage_kind == DamageKind::Physical && ctx.my_role != Role::Bot {
            promote_item(sit_ids, core_ids, 3053); // Sterak's Gage
            adaptations.push(
                "Tu equipo no tiene tanque puro → priorizá aguante (Guantelete de Sterak) en peleas"
                    .to_string(),
            );
        }
    }

    // --- E. ENEMY TEAM THREAT ADAPTATIONS (Boots + Anti-Heal + Anti-Shield + Resistances) ---
    if enemy_profile.count > 0 {
        if enemy_profile.heavy_cc >= 2 || enemy_profile.ap >= 3 {
            if default_boots != 3111 {
                boots_list.push(ItemEntry::new(3111, 1, "Adaptada vs AP/CC"));
                adaptations.push(format!(
                    "Comp rival con {} AP / {} CC → Botas de Mercurio recomendadas",
                    enemy_profile.ap, enemy_profile.heavy_cc
                ));
            }
        } else if enemy_profile.ad >= 3 && ctx.my_damage_kind != DamageKind::Magic {
            if default_boots != 3047 {
                boots_list.push(ItemEntry::new(3047, 1, "Adaptada vs AD"));
                adaptations.push(format!(
                    "Comp rival mayormente AD ({}/5) → Botas Blindadas recomendadas",
                    enemy_profile.ad
                ));
            }
        }

        if enemy_profile.healers >= 2 {
            let antiheal = match ctx.my_damage_kind {
                DamageKind::Magic | DamageKind::SupportEnchanter => 3165, // Morellonomicon
                DamageKind::Tank => 3075,                                 // Thornmail
                DamageKind::Physical => {
                    if ctx.my_role == Role::Bot {
                        3033 // Mortal Reminder
                    } else {
                        6609 // Chempunk Chainsword
                    }
                }
            };
            promote_item(sit_ids, core_ids, antiheal);
            adaptations.push(format!(
                "Curación alta rival ({} campeones) → Corta-curas prioritario",
                enemy_profile.healers
            ));
        }

        if enemy_profile.shielders >= 2 && ctx.my_damage_kind == DamageKind::Physical && ctx.my_role != Role::Bot {
            promote_item(sit_ids, core_ids, 6695); // Serpent's Fang
            adaptations.push(format!(
                "Muchos escudos enemigos ({} campeones) → Colmillo de la Serpiente muy eficiente",
                enemy_profile.shielders
            ));
        }

        if enemy_profile.tanks >= 2 {
            let pen_item = match ctx.my_damage_kind {
                DamageKind::Magic => 3135, // Void Staff
                DamageKind::Physical => {
                    if ctx.my_role == Role::Bot {
                        3036 // Lord Dominik's
                    } else {
                        3071 // Black Cleaver
                    }
                }
                _ => 0,
            };
            if pen_item != 0 {
                promote_item(sit_ids, core_ids, pen_item);
            }
        }

        if enemy_profile.ap >= 3 {
            let mr_item = match ctx.my_damage_kind {
                DamageKind::Physical => 3156, // Maw of Malmortius
                DamageKind::Magic => 3102,    // Banshee's Veil
                DamageKind::Tank => 2504,     // Kaenic Rookern
                DamageKind::SupportEnchanter => 3190,
            };
            promote_item(sit_ids, core_ids, mr_item);
        }

        if enemy_profile.ad >= 3 {
            let armor_item = match ctx.my_damage_kind {
                DamageKind::Physical => 6333, // Death's Dance
                DamageKind::Magic => 3157,    // Zhonya's Hourglass
                DamageKind::Tank => 3110,     // Frozen Heart
                DamageKind::SupportEnchanter => 3190,
            };
            promote_item(sit_ids, core_ids, armor_item);
        }
    }

    let ally_summary = if ally_profile.count > 1 {
        Some(format!(
            "Tu equipo ({}): {} AD · {} AP · {} Tanques",
            ally_profile.count, ally_profile.ad, ally_profile.ap, ally_profile.tanks
        ))
    } else {
        None
    };

    let enemy_summary = format!(
        "Enemigos ({}): {} AD · {} AP · {} Tanques · {} CC · {} Curación",
        enemy_profile.count,
        enemy_profile.ad,
        enemy_profile.ap,
        enemy_profile.tanks,
        enemy_profile.heavy_cc,
        enemy_profile.healers
    );

    Some(DraftAnalysisSummary {
        lane_opponent_id: lane_opp_id,
        lane_opponent_name: lane_opp_name,
        lane_matchup_style: lane_style.map(|s| s.label().to_string()),
        ally_summary,
        enemy_summary,
        draft_complete: ctx.draft_complete,
        total_picks: ctx.total_picks,
        expected_picks: ctx.expected_picks,
    })
}

fn promote_item(sit_ids: &mut Vec<u32>, core_ids: &[u32], item_id: u32) {
    if core_ids.contains(&item_id) {
        return;
    }
    sit_ids.retain(|&id| id != item_id);
    sit_ids.insert(0, item_id);
}

fn adapt_resolve_row2(
    runes: &mut RunePageRecommendation,
    style: LaneThreatStyle,
    opp_name: &str,
    adaptations: &mut Vec<String>,
) {
    let desired = match style {
        LaneThreatStyle::RangedPoke => Some((8444, "Segundo Aire", "poke a distancia")),
        LaneThreatStyle::MeleeBurst => Some((8473, "Coraza Ósea", "all-in cuerpo a cuerpo")),
        LaneThreatStyle::TankExtended => Some((8429, "Acondicionamiento", "línea de escalado")),
        LaneThreatStyle::Balanced => None,
    };
    let Some((target_rune, rune_label, reason)) = desired else {
        return;
    };

    // Check Resolve as Primary tree (row 2 = index 2)
    if runes.primary_style_id == RESOLVE && runes.primary_perks[2] != target_rune {
        runes.primary_perks[2] = target_rune;
        adaptations.push(format!(
            "Matchup vs {} ({}) → {} en árbol Valor",
            opp_name, reason, rune_label
        ));
        return;
    }

    // Check Resolve as Secondary tree (replace any existing row 2 rune: 8429/8444/8473)
    if runes.sub_style_id == RESOLVE {
        for slot in &mut runes.secondary_perks {
            if matches!(*slot, 8429 | 8444 | 8473) && *slot != target_rune {
                *slot = target_rune;
                adaptations.push(format!(
                    "Matchup vs {} ({}) → {} en runas secundarias",
                    opp_name, reason, rune_label
                ));
                break;
            }
        }
    }
}

fn classify_lane_threat(opp: &ChampionInfo) -> LaneThreatStyle {
    let key = opp.key_name.to_ascii_lowercase();
    if RANGED_POKE_CHAMPS.contains(&key.as_str()) {
        return LaneThreatStyle::RangedPoke;
    }
    if MELEE_BURST_CHAMPS.contains(&key.as_str()) {
        return LaneThreatStyle::MeleeBurst;
    }
    let primary = opp.tags.first().map(|s| s.as_str()).unwrap_or("");
    match primary {
        "Marksman" | "Mage" => LaneThreatStyle::RangedPoke,
        "Assassin" => LaneThreatStyle::MeleeBurst,
        "Tank" => LaneThreatStyle::TankExtended,
        _ => LaneThreatStyle::Balanced,
    }
}

/// Scores how likely a champion is to be playing `role`, combining Riot API builds.json + curated role lists + tags.
fn role_likelihood_score(
    champ: &ChampionInfo,
    external: &ExternalBuildStore,
    role: Role,
) -> i32 {
    let key = champ.key_name.to_ascii_lowercase();
    let mut score = 0;

    // 1. Check real Riot API data in builds.json for role game counts
    if let Some(entries) = external.entries.get(&key) {
        for e in entries {
            if e.role == Some(role) {
                score += 40 + e.games.unwrap_or(1).min(30) as i32;
            }
        }
    }

    // 2. Curated primary role tables
    match role {
        Role::Jungle if JUNGLE_PRIMARY.contains(&key.as_str()) => score += 50,
        Role::Support if SUPPORT_PRIMARY.contains(&key.as_str()) => score += 50,
        Role::Top if TOP_PRIMARY.contains(&key.as_str()) => score += 45,
        _ => {}
    }

    // 3. Data Dragon tag fallback
    let primary = champ.tags.first().map(|s| s.as_str()).unwrap_or("");
    let has = |t: &str| champ.tags.iter().any(|tag| tag.eq_ignore_ascii_case(t));
    match role {
        Role::Bot => {
            if primary == "Marksman" {
                score += 60;
            }
        }
        Role::Support => {
            if primary == "Support" || (has("Support") && !has("Mage")) {
                score += 45;
            }
        }
        Role::Mid => {
            if primary == "Mage" || primary == "Assassin" {
                score += 35;
            }
        }
        Role::Top => {
            if primary == "Fighter" || primary == "Tank" {
                score += 25;
            }
        }
        Role::Jungle => {
            if primary == "Fighter" || primary == "Assassin" || primary == "Tank" {
                score += 15;
            }
        }
    }

    score
}

/// Infers which enemy champion is most likely playing the user's `my_role`.
pub fn infer_lane_opponent<'a>(
    catalog: &'a GameCatalog,
    external: &ExternalBuildStore,
    enemy_ids: &[i64],
    my_role: Role,
) -> Option<&'a ChampionInfo> {
    let enemies: Vec<&ChampionInfo> = enemy_ids
        .iter()
        .filter_map(|&id| catalog.champion_by_id(id))
        .collect();
    if enemies.is_empty() {
        return None;
    }

    // Greedy assignment across the 5 roles so an ADC isn't mistaken for Mid when a real Mid is present
    let mut best: Option<(&ChampionInfo, i32)> = None;
    for champ in enemies {
        let my_score = role_likelihood_score(champ, external, my_role);
        let best_other = Role::ALL
            .iter()
            .filter(|&&r| r != my_role)
            .map(|&r| role_likelihood_score(champ, external, r))
            .max()
            .unwrap_or(0);
        // Prefer champions whose strongest role IS my_role
        let relative = my_score * 2 - best_other;
        if best.map(|(_, s)| relative > s).unwrap_or(true) {
            best = Some((champ, relative));
        }
    }

    best.and_then(|(champ, score)| if score > -20 { Some(champ) } else { None })
}

pub fn analyze_team(catalog: &GameCatalog, champ_ids: &[i64]) -> TeamProfile {
    let mut profile = TeamProfile {
        count: 0,
        ad: 0,
        ap: 0,
        tanks: 0,
        healers: 0,
        heavy_cc: 0,
        shielders: 0,
        melee_frontline: 0,
    };

    for &id in champ_ids {
        let Some(champ) = catalog.champion_by_id(id) else {
            continue;
        };
        profile.count += 1;
        let key = champ.key_name.to_ascii_lowercase();
        let primary = champ.tags.first().map(|s| s.as_str()).unwrap_or("");
        let has = |t: &str| champ.tags.iter().any(|tag| tag.eq_ignore_ascii_case(t));

        if primary == "Tank" || (has("Tank") && champ.defense >= 7) {
            profile.tanks += 1;
            profile.melee_frontline += 1;
        } else if primary == "Fighter" {
            profile.melee_frontline += 1;
        }

        if champ.magic > champ.attack && (has("Mage") || champ.magic >= 6) {
            profile.ap += 1;
        } else if champ.attack >= 5 || has("Marksman") || has("Fighter") || has("Assassin") {
            profile.ad += 1;
        }

        if HEAVY_HEALERS.contains(&key.as_str()) {
            profile.healers += 1;
        }
        if HEAVY_CC_CHAMPS.contains(&key.as_str()) || primary == "Tank" {
            profile.heavy_cc += 1;
        }
        if HEAVY_SHIELDERS.contains(&key.as_str()) {
            profile.shielders += 1;
        }
    }

    profile
}
