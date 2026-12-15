use crate::domain::build_index::BuildIndex;
use crate::domain::catalog::{ChampionInfo, GameCatalog};
use crate::domain::data::matchups::{
    HEAVY_CC_CHAMPS, HEAVY_HEALERS, HEAVY_SHIELDERS, MELEE_BURST_CHAMPS, RANGED_POKE_CHAMPS,
    ROLE_JUNGLE, ROLE_SUPPORT, ROLE_TOP,
};
use crate::domain::models::{
    DamageKind, DraftAnalysisSummary, ItemEntry, Role, RunePageRecommendation, PRECISION, RESOLVE,
    SHARD_HP_FLAT, SHARD_HP_SCALE, SHARD_TENACITY, SPELL_BARRIER, SPELL_CLEANSE, SPELL_EXHAUST,
    SPELL_FLASH, SPELL_SMITE, SPELL_TELEPORT,
};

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

pub fn optimize_for_full_draft(
    catalog: &GameCatalog,
    builds: &BuildIndex,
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

    let lane_opponent = infer_lane_opponent(catalog, builds, ctx.enemy_ids, ctx.my_role);
    let (lane_opp_id, lane_opp_name, lane_style) = if let Some(opp) = lane_opponent {
        let style = classify_lane_threat(opp);
        (Some(opp.id), Some(opp.name.clone()), Some(style))
    } else {
        (None, None, None)
    };

    // 1. Direct Lane Matchup Adaptations
    if let (Some(opp), Some(style)) = (lane_opponent, lane_style) {
        let opp_key = opp.key_name.to_ascii_lowercase();
        let opp_is_ad_assassin =
            opp.attack >= opp.magic && MELEE_BURST_CHAMPS.contains(&opp_key.as_str());

        adapt_resolve_row2(runes, style, &opp.name, adaptations);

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

        if ctx.my_role == Role::Mid && ctx.my_damage_kind == DamageKind::Magic && opp_is_ad_assassin
        {
            promote_item(sit_ids, core_ids, 3157);
            adaptations.push(format!(
                "Rival directo {} (Asesino AD) → Reloj de Arena de Zhonya prioritario",
                opp.name
            ));
            if summoner_spells.contains(&SPELL_TELEPORT) && !summoner_spells.contains(&SPELL_SMITE)
            {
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

    // 2. Precision Keystone & Row 3 vs Full Enemy Comp
    if runes.primary_style_id == PRECISION {
        if enemy_profile.tanks >= 2 && runes.primary_perks[3] != 8017 {
            runes.primary_perks[3] = 8017;
            adaptations.push(format!(
                "Enemigos con {} tanques → Corte (Cut Down) en vez de Golpe de Gracia",
                enemy_profile.tanks
            ));
        }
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

    // 3. Summoner Spell Adaptation vs Extreme CC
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

    // 4. Ally Team Balance Adaptation
    if ally_profile.count >= 4 {
        if ally_profile.ad >= 4
            && ally_profile.ap <= 1
            && ctx.my_damage_kind == DamageKind::Physical
        {
            let pen_item = if ctx.my_role == Role::Bot { 3036 } else { 3071 };
            promote_item(sit_ids, core_ids, pen_item);
            adaptations.push(format!(
                "Tu equipo es casi Full AD ({} AD / {} AP) → los rivales acumularán Armadura, priorizá penetración",
                ally_profile.ad, ally_profile.ap
            ));
        } else if ally_profile.ap >= 4
            && ally_profile.ad <= 1
            && ctx.my_damage_kind == DamageKind::Magic
        {
            promote_item(sit_ids, core_ids, 3135);
            adaptations.push(format!(
                "Tu equipo es casi Full AP ({} AP / {} AD) → priorizá Báculo del Vacío temprano",
                ally_profile.ap, ally_profile.ad
            ));
        }

        if ally_profile.tanks == 0
            && ctx.my_damage_kind == DamageKind::Physical
            && ctx.my_role != Role::Bot
        {
            promote_item(sit_ids, core_ids, 3053);
            adaptations.push(
                "Tu equipo no tiene tanque puro → priorizá aguante (Guantelete de Sterak) en peleas"
                    .to_string(),
            );
        }
    }

    // 5. Enemy Comp Threat Itemization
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
                DamageKind::Magic | DamageKind::SupportEnchanter => 3165,
                DamageKind::Tank => 3075,
                DamageKind::Physical => {
                    if ctx.my_role == Role::Bot {
                        3033
                    } else {
                        6609
                    }
                }
            };
            promote_item(sit_ids, core_ids, antiheal);
            adaptations.push(format!(
                "Curación alta rival ({} campeones) → Corta-curas prioritario",
                enemy_profile.healers
            ));
        }

        if enemy_profile.shielders >= 2
            && ctx.my_damage_kind == DamageKind::Physical
            && ctx.my_role != Role::Bot
        {
            promote_item(sit_ids, core_ids, 6695);
            adaptations.push(format!(
                "Muchos escudos enemigos ({} campeones) → Colmillo de la Serpiente muy eficiente",
                enemy_profile.shielders
            ));
        }

        if enemy_profile.tanks >= 2 {
            let pen_item = match ctx.my_damage_kind {
                DamageKind::Magic => 3135,
                DamageKind::Physical => {
                    if ctx.my_role == Role::Bot {
                        3036
                    } else {
                        3071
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
                DamageKind::Physical => 3156,
                DamageKind::Magic => 3102,
                DamageKind::Tank => 2504,
                DamageKind::SupportEnchanter => 3190,
            };
            promote_item(sit_ids, core_ids, mr_item);
        }

        if enemy_profile.ad >= 3 {
            let armor_item = match ctx.my_damage_kind {
                DamageKind::Physical => 6333,
                DamageKind::Magic => 3157,
                DamageKind::Tank => 3110,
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

    if runes.primary_style_id == RESOLVE && runes.primary_perks[2] != target_rune {
        runes.primary_perks[2] = target_rune;
        adaptations.push(format!(
            "Matchup vs {} ({}) → {} en árbol Valor",
            opp_name, reason, rune_label
        ));
        return;
    }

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

fn role_likelihood_score(champ: &ChampionInfo, builds: &BuildIndex, role: Role) -> i32 {
    let key = champ.key_name.to_ascii_lowercase();
    let mut score = 0;

    if let Some(entries) = builds.entries_for(&key) {
        for e in entries {
            if e.role == Some(role) {
                score += 40 + e.games.unwrap_or(1).min(30) as i32;
            }
        }
    }

    match role {
        Role::Jungle if ROLE_JUNGLE.contains(&key.as_str()) => score += 50,
        Role::Support if ROLE_SUPPORT.contains(&key.as_str()) => score += 50,
        Role::Top if ROLE_TOP.contains(&key.as_str()) => score += 45,
        _ => {}
    }

    let primary = champ.tags.first().map(|s| s.as_str()).unwrap_or("");
    let has = |t: &str| champ.tags.iter().any(|tag| tag.eq_ignore_ascii_case(t));
    match role {
        Role::Bot if primary == "Marksman" => score += 60,
        Role::Support if primary == "Support" || (has("Support") && !has("Mage")) => score += 45,
        Role::Mid if primary == "Mage" || primary == "Assassin" => score += 35,
        Role::Top if primary == "Fighter" || primary == "Tank" => score += 25,
        Role::Jungle if matches!(primary, "Fighter" | "Assassin" | "Tank") => score += 15,
        _ => {}
    }

    score
}

pub fn infer_lane_opponent<'a>(
    catalog: &'a GameCatalog,
    builds: &BuildIndex,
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

    let mut best: Option<(&ChampionInfo, i32)> = None;
    for champ in enemies {
        let my_score = role_likelihood_score(champ, builds, my_role);
        let best_other = Role::ALL
            .iter()
            .filter(|&&r| r != my_role)
            .map(|&r| role_likelihood_score(champ, builds, r))
            .max()
            .unwrap_or(0);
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
