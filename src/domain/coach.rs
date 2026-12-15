use crate::domain::build_index::BuildIndex;
use crate::domain::catalog::{ChampionInfo, GameCatalog};
use crate::domain::data::matchups::{
    role_roster, ANTI_AD_SPECIALISTS, ANTI_AP_SPECIALISTS, ANTI_DIVE_PEEL, DIRECT_COUNTERS,
    ENGAGE_FRONTLINE, HARD_CC_BRINGERS, TANK_SHREDDERS,
};
use crate::domain::draft::{analyze_team, infer_lane_opponent};
use crate::domain::models::{DraftCoachReport, PickRecommendation, Role};
use std::collections::HashSet;

pub fn recommend_picks(
    catalog: &GameCatalog,
    builds: &BuildIndex,
    role: Role,
    ally_ids: &[i64],
    enemy_ids: &[i64],
    banned_ids: &[i64],
    favorite_keys: &[String],
    only_favorites: bool,
) -> DraftCoachReport {
    let lane_opp = infer_lane_opponent(catalog, builds, enemy_ids, role);
    let lane_opp_key = lane_opp.map(|c| c.key_name.to_ascii_lowercase());
    let lane_opp_name = lane_opp.map(|c| c.name.clone());
    let lane_opp_id = lane_opp.map(|c| c.id);

    let ally_profile = analyze_team(catalog, ally_ids);
    let enemy_profile = analyze_team(catalog, enemy_ids);

    let mut unavailable: HashSet<i64> = HashSet::new();
    unavailable.extend(ally_ids.iter().copied());
    unavailable.extend(enemy_ids.iter().copied());
    unavailable.extend(banned_ids.iter().copied());

    let fav_set: HashSet<String> = favorite_keys
        .iter()
        .map(|s| s.to_ascii_lowercase())
        .collect();

    let mut candidate_keys: HashSet<String> =
        role_roster(role).iter().map(|s| s.to_string()).collect();
    for (ckey, entries) in builds.iter() {
        if entries
            .iter()
            .any(|e| e.role == Some(role) && e.games.unwrap_or(0) >= 2)
        {
            candidate_keys.insert(ckey.clone());
        }
    }
    if only_favorites && !fav_set.is_empty() {
        candidate_keys.retain(|k| fav_set.contains(k));
        if candidate_keys.is_empty() {
            candidate_keys.extend(fav_set.iter().cloned());
        }
    }

    let enemy_divers = enemy_ids
        .iter()
        .filter_map(|&id| catalog.champion_by_id(id))
        .filter(|c| {
            c.tags.iter().any(|t| t.eq_ignore_ascii_case("Assassin"))
                || matches!(
                    c.key_name.to_ascii_lowercase().as_str(),
                    "briar" | "irelia" | "yasuo" | "yone" | "vi" | "hecarim" | "camille"
                )
        })
        .count();

    let mut scored: Vec<PickRecommendation> = Vec::new();

    for champ in catalog.champions.values() {
        if unavailable.contains(&champ.id) {
            continue;
        }
        let key = champ.key_name.to_ascii_lowercase();
        if !candidate_keys.contains(&key) {
            continue;
        }

        let mut score: f32 = 62.0;
        let mut reasons: Vec<String> = Vec::new();
        let mut is_direct_counter = false;

        let is_ap = champ.magic > champ.attack;
        let is_tank = champ
            .tags
            .first()
            .map(|t| t.eq_ignore_ascii_case("Tank"))
            .unwrap_or(false)
            || ENGAGE_FRONTLINE.contains(&key.as_str());

        // Pillar 1: Direct Lane Counter
        if let Some(ref opp_k) = lane_opp_key {
            if let Some((_, counters)) = DIRECT_COUNTERS.iter().find(|(e, _)| *e == opp_k.as_str())
            {
                if let Some(pos) = counters.iter().position(|c| *c == key.as_str()) {
                    is_direct_counter = true;
                    score += (24.0 - (pos as f32 * 2.0)).max(12.0);
                    reasons.push(format!(
                        "Counter directo a {}",
                        lane_opp_name.as_deref().unwrap_or("tu rival")
                    ));
                }
            }
            if let Some((_, weak_vs)) = DIRECT_COUNTERS.iter().find(|(e, _)| *e == key.as_str()) {
                if weak_vs.contains(&opp_k.as_str()) {
                    score -= 16.0;
                }
            }
        }

        // Pillar 2: Ally Team Synergy & Comp Balance
        if ally_profile.count >= 2 {
            if ally_profile.ad >= 2 && ally_profile.ap == 0 {
                if is_ap {
                    score += 12.0;
                    reasons.push("Aporta daño AP (evita equipo Full AD)".to_string());
                } else if ally_profile.ad >= 3 {
                    score -= 7.0;
                }
            } else if ally_profile.ap >= 2 && ally_profile.ad == 0 {
                if !is_ap {
                    score += 11.0;
                    reasons.push("Aporta daño AD (equilibra daño mágico)".to_string());
                } else if ally_profile.ap >= 3 {
                    score -= 7.0;
                }
            }

            if ally_profile.tanks == 0
                && matches!(role, Role::Top | Role::Jungle | Role::Support)
                && is_tank
            {
                score += 9.5;
                reasons.push("Aporta frontline y engage al equipo".to_string());
            }

            if ally_profile.heavy_cc < 2 && HARD_CC_BRINGERS.contains(&key.as_str()) {
                score += 6.0;
                if reasons.len() < 3 {
                    reasons.push("Suma CC confiable para teamfights".to_string());
                }
            }
        }

        // Pillar 3: Global Impact vs All 5 Enemies
        if enemy_profile.tanks >= 2 && TANK_SHREDDERS.contains(&key.as_str()) {
            score += 11.0;
            reasons.push(format!(
                "Derrite tanques ({} tanques enemigos)",
                enemy_profile.tanks
            ));
        }
        if enemy_profile.ad >= 3 && ANTI_AD_SPECIALISTS.contains(&key.as_str()) {
            score += 12.0;
            reasons.push(format!("Brilla vs comp Full AD ({} AD)", enemy_profile.ad));
        }
        if enemy_profile.ap >= 3 && ANTI_AP_SPECIALISTS.contains(&key.as_str()) {
            score += 11.0;
            reasons.push(format!("Fuerte vs exceso de AP ({} AP)", enemy_profile.ap));
        }
        if enemy_divers >= 2 && ANTI_DIVE_PEEL.contains(&key.as_str()) {
            score += 9.0;
            reasons.push("Frena asesinos y dive enemigo".to_string());
        }

        // Pillar 4: Real Meta Winrate & User's Champion Pool
        let mut meta_winrate = None;
        if let Some(ext) = builds.find(&key, role, false) {
            if let Some(wr) = ext.winrate {
                meta_winrate = Some(wr);
                score += ((wr - 50.0) * 0.7).clamp(-6.0, 8.0);
                if wr >= 52.0 && reasons.len() < 3 {
                    reasons.push(format!("Meta fuerte ({:.1}% WR)", wr));
                }
            }
        }

        let in_user_pool = fav_set.contains(&key);
        if in_user_pool {
            score += 10.0;
            reasons.insert(0, "★ En tu Champion Pool".to_string());
        }

        if reasons.is_empty() {
            reasons.push(default_pick_reason(champ, is_ap));
        }
        reasons.truncate(3);

        let clamped = score.round().clamp(40.0, 99.0) as u8;
        let tier = if clamped >= 88 {
            "S+"
        } else if clamped >= 80 {
            "S"
        } else if clamped >= 72 {
            "A"
        } else {
            "B"
        };

        scored.push(PickRecommendation {
            champion_id: champ.id,
            champion_key: champ.key_name.clone(),
            champion_name: champ.name.clone(),
            score: clamped,
            tier,
            is_direct_counter,
            in_user_pool,
            meta_winrate,
            reasons,
        });
    }

    scored.sort_by(|a, b| {
        b.score
            .cmp(&a.score)
            .then_with(|| b.is_direct_counter.cmp(&a.is_direct_counter))
            .then_with(|| a.champion_name.cmp(&b.champion_name))
    });
    scored.truncate(5);

    DraftCoachReport {
        role,
        lane_opponent_name: lane_opp_name,
        lane_opponent_id: lane_opp_id,
        picks: scored,
    }
}

fn default_pick_reason(champ: &ChampionInfo, is_ap: bool) -> String {
    let primary = champ.tags.first().map(|s| s.as_str()).unwrap_or("Fighter");
    match primary {
        "Tank" => "Pick sólido de frontline y utilidad".to_string(),
        "Marksman" => "Daño sostenido consistente en peleas".to_string(),
        "Support" => "Buena utilidad y control de línea".to_string(),
        "Assassin" => "Alta presión de picks sobre carries".to_string(),
        _ if is_ap => "Daño mágico sólido en cualquier comp".to_string(),
        _ => "Pick versátil y confiable en SoloQ".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn recommends_ap_counter_vs_zed_when_allies_are_heavy_ad() {
        let mut champions = HashMap::new();
        for (id, key, tags, atk, def, mag) in [
            (238, "Zed", vec!["Assassin"], 9, 2, 1),
            (127, "Lissandra", vec!["Mage"], 2, 5, 8),
            (122, "Darius", vec!["Fighter", "Tank"], 9, 5, 1),
            (64, "LeeSin", vec!["Fighter", "Assassin"], 8, 5, 3),
            (222, "Jinx", vec!["Marksman"], 9, 2, 4),
            (555, "Pyke", vec!["Support", "Assassin"], 9, 3, 1),
            (99, "Lux", vec!["Mage", "Support"], 2, 4, 9),
            (157, "Yasuo", vec!["Fighter", "Assassin"], 8, 4, 4),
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

        let catalog = GameCatalog {
            champions,
            ..Default::default()
        };
        let builds = BuildIndex::default();

        let report = recommend_picks(
            &catalog,
            &builds,
            Role::Mid,
            &[122, 64, 222, 555],
            &[238],
            &[],
            &[],
            false,
        );

        let top_pick = report.picks.first().expect("Debe recomendar al menos 1 pick");
        assert_eq!(top_pick.champion_key, "Lissandra");
        assert!(top_pick.is_direct_counter);
        assert!(top_pick.score >= 85);
    }
}
