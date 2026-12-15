use crate::ddragon::{ChampionInfo, GameCatalog};
use crate::engine::draft::{analyze_team, infer_lane_opponent};
use crate::engine::presets::ExternalBuildStore;
use crate::engine::types::{DraftCoachReport, PickRecommendation, Role};
use std::collections::HashSet;

// Legitimate role pools (key_name lowercase)
const ROLE_TOP: &[&str] = &[
    "aatrox", "ambessa", "camille", "chogath", "darius", "drmundo", "fiora", "gangplank", "garen",
    "gnar", "gragas", "gwen", "illaoi", "irelia", "jax", "jayce", "kayle", "kennen", "kled",
    "ksante", "malphite", "mordekaiser", "nasus", "olaf", "ornn", "pantheon", "poppy", "quinn",
    "renekton", "riven", "rumble", "sett", "shen", "singed", "sion", "teemo", "trundle",
    "tryndamere", "urgot", "vayne", "volibear", "warwick", "wukong", "yasuo", "yone", "yorick",
];

const ROLE_JUNGLE: &[&str] = &[
    "amumu", "belveth", "briar", "diana", "ekko", "elise", "evelynn", "fiddlesticks", "gragas",
    "graves", "gwen", "hecarim", "ivern", "jarvaniv", "jax", "karthus", "kayn", "khazix",
    "kindred", "leesin", "lillia", "maokai", "masteryi", "nidalee", "nocturne", "nunu", "pantheon",
    "poppy", "rammus", "reksai", "rengar", "sejuani", "shaco", "shyvana", "skarner", "taliyah",
    "trundle", "udyr", "vi", "viego", "volibear", "warwick", "wukong", "xinzhao", "zac", "zed",
];

const ROLE_MID: &[&str] = &[
    "ahri", "akali", "anivia", "annie", "aurelionsol", "aurora", "azir", "brand", "cassiopeia",
    "corki", "diana", "ekko", "fizz", "galio", "hwei", "irelia", "kassadin", "katarina", "leblanc",
    "lissandra", "lux", "malzahar", "mel", "naafiri", "neeko", "orianna", "pantheon", "qiyana",
    "ryze", "smolder", "sylas", "syndra", "taliyah", "talon", "twistedfate", "veigar", "velkoz",
    "vex", "viktor", "vladimir", "xerath", "yasuo", "yone", "zed", "ziggs", "zoe",
];

const ROLE_BOT: &[&str] = &[
    "aphelios", "ashe", "caitlyn", "corki", "draven", "ezreal", "jhin", "jinx", "kaisa", "kalista",
    "kogmaw", "lucian", "missfortune", "nilah", "samira", "senna", "sivir", "smolder", "tristana",
    "twitch", "varus", "vayne", "xayah", "yunara", "zeri", "ziggs",
];

const ROLE_SUPPORT: &[&str] = &[
    "alistar", "bard", "blitzcrank", "brand", "braum", "janna", "karma", "leona", "lulu", "lux",
    "maokai", "milio", "morgana", "nami", "nautilus", "neeko", "pantheon", "poppy", "pyke",
    "rakan", "rell", "renata", "senna", "seraphine", "sona", "soraka", "swain", "tahmkench",
    "taric", "thresh", "velkoz", "xerath", "yuumi", "zilean", "zyra",
];

// Direct counter matrix: (enemy_champ_key, &[best_counters_in_order])
const DIRECT_COUNTERS: &[(&str, &[&str])] = &[
    // --- TOP ---
    ("darius", &["quinn", "vayne", "kayle", "kennen", "yorick", "jax", "wukong"]),
    ("aatrox", &["irelia", "fiora", "kled", "camille", "malphite", "vayne"]),
    ("garen", &["camille", "kayle", "quinn", "darius", "mordekaiser", "vayne", "gnar"]),
    ("teemo", &["malphite", "ornn", "mordekaiser", "yorick", "olaf", "rumble", "sion"]),
    ("mordekaiser", &["fiora", "olaf", "vayne", "warwick", "gangplank", "jax", "trundle"]),
    ("sett", &["volibear", "jax", "mordekaiser", "quinn", "kennen", "renekton", "malphite"]),
    ("irelia", &["jax", "warwick", "sett", "volibear", "malphite", "poppy", "renekton"]),
    ("jax", &["malphite", "gragas", "garen", "kennen", "poppy", "pantheon", "jayce"]),
    ("fiora", &["malphite", "poppy", "warwick", "kennen", "quinn", "renekton", "jax"]),
    ("camille", &["jax", "renekton", "darius", "poppy", "mordekaiser", "teemo"]),
    ("riven", &["renekton", "poppy", "malphite", "quinn", "kennen", "volibear", "garen"]),
    ("renekton", &["quinn", "illaoi", "kennen", "garen", "jax", "volibear", "ornn"]),
    ("illaoi", &["mordekaiser", "yorick", "vayne", "gwen", "kayle", "quinn", "tryndamere"]),
    ("ornn", &["fiora", "gwen", "camille", "vayne", "darius", "illaoi", "mordekaiser"]),
    ("malphite", &["sylas", "mordekaiser", "gwen", "ornn", "drmundo", "sion", "rumble"]),
    ("drmundo", &["gwen", "fiora", "vayne", "aatrox", "irelia", "trundle", "darius"]),
    ("nasus", &["darius", "garen", "jax", "camille", "olaf", "vayne", "quinn"]),
    ("ambessa", &["renekton", "poppy", "warwick", "jax", "darius", "malphite"]),
    // --- JUNGLE ---
    ("briar", &["jax", "rammus", "amumu", "warwick", "nocturne", "poppy", "vi"]),
    ("masteryi", &["rammus", "jax", "amumu", "vi", "warwick", "pantheon", "nocturne"]),
    ("leesin", &["warwick", "volibear", "nocturne", "amumu", "zac", "poppy", "reksai"]),
    ("viego", &["rammus", "jax", "warwick", "amumu", "kindred", "poppy", "volibear"]),
    ("khazix", &["rammus", "warwick", "vi", "amumu", "elise", "poppy", "reksai"]),
    ("rengar", &["rammus", "warwick", "poppy", "vi", "amumu", "volibear", "jax"]),
    ("kayn", &["warwick", "poppy", "kindred", "nocturne", "vi", "masteryi", "graves"]),
    ("hecarim", &["warwick", "nocturne", "trundle", "poppy", "kindred", "udyr", "amumu"]),
    ("amumu", &["lillia", "gwen", "kindred", "trundle", "nocturne", "belveth", "udyr"]),
    ("zac", &["poppy", "lillia", "kindred", "trundle", "belveth", "vi", "gwen"]),
    ("sejuani", &["trundle", "lillia", "gwen", "kindred", "udyr", "belveth"]),
    ("graves", &["amumu", "lillia", "evelynn", "elise", "diana", "rammus", "ekko"]),
    ("nocturne", &["rammus", "warwick", "amumu", "jax", "volibear", "poppy", "udyr"]),
    ("shaco", &["reksai", "warwick", "amumu", "lillia", "nocturne", "volibear", "graves"]),
    ("warwick", &["lillia", "kindred", "jax", "graves", "olaf", "trundle", "udyr"]),
    ("evelynn", &["reksai", "warwick", "nocturne", "kindred", "leesin", "vi"]),
    // --- MID ---
    ("zed", &["lissandra", "malphite", "pantheon", "diana", "ekko", "ahri", "galio"]),
    ("yasuo", &["vex", "pantheon", "annie", "lissandra", "renekton", "malzahar", "akali"]),
    ("yone", &["vex", "pantheon", "renekton", "annie", "lissandra", "akali", "zed"]),
    ("ahri", &["yasuo", "kassadin", "annie", "syndra", "malzahar", "vex", "lissandra"]),
    ("lux", &["fizz", "zed", "ekko", "kassadin", "yasuo", "katarina", "diana"]),
    ("xerath", &["fizz", "zed", "ekko", "kassadin", "ahri", "yasuo", "diana"]),
    ("katarina", &["kassadin", "pantheon", "lissandra", "diana", "galio", "annie", "vex"]),
    ("fizz", &["lissandra", "galio", "diana", "pantheon", "kassadin", "malzahar", "sylas"]),
    ("akali", &["galio", "vex", "lissandra", "malzahar", "pantheon", "annie", "twistedfate"]),
    ("sylas", &["cassiopeia", "vex", "pantheon", "ahri", "malzahar", "lissandra", "leblanc"]),
    ("syndra", &["fizz", "ekko", "zed", "kassadin", "diana", "xerath", "galio"]),
    ("orianna", &["fizz", "ekko", "zed", "kassadin", "syndra", "xerath", "leblanc"]),
    ("viktor", &["fizz", "kassadin", "ekko", "zed", "xerath", "diana", "sylas"]),
    ("leblanc", &["lissandra", "galio", "vex", "malzahar", "kassadin", "annie", "diana"]),
    ("talon", &["pantheon", "lissandra", "diana", "galio", "annie", "vex", "ekko"]),
    ("veigar", &["fizz", "kassadin", "katarina", "zed", "ekko", "xerath", "syndra"]),
    ("malzahar", &["syndra", "orianna", "viktor", "xerath", "lux", "galio", "hwei"]),
    // --- BOT ---
    ("jinx", &["draven", "lucian", "caitlyn", "tristana", "samira", "ashe", "missfortune"]),
    ("caitlyn", &["ashe", "jhin", "sivir", "varus", "missfortune", "ezreal", "ziggs"]),
    ("kaisa", &["caitlyn", "draven", "missfortune", "ashe", "kogmaw", "varus", "jinx"]),
    ("vayne", &["caitlyn", "draven", "missfortune", "ashe", "varus", "tristana", "jhin"]),
    ("ezreal", &["sivir", "draven", "kaisa", "vayne", "kalista", "lucian", "tristana"]),
    ("jhin", &["tristana", "lucian", "twitch", "kaisa", "sivir", "draven", "samira"]),
    ("samira", &["caitlyn", "nilah", "missfortune", "ashe", "xayah", "draven", "varus"]),
    ("missfortune", &["tristana", "draven", "samira", "lucian", "caitlyn", "yasuo", "sivir"]),
    ("draven", &["caitlyn", "ashe", "varus", "jhin", "nilah", "xayah", "sivir"]),
    ("ashe", &["tristana", "lucian", "sivir", "samira", "draven", "ezreal", "missfortune"]),
    // --- SUPPORT ---
    ("thresh", &["morgana", "braum", "alistar", "taric", "janna", "rell", "zyra"]),
    ("nautilus", &["morgana", "braum", "alistar", "taric", "rell", "janna", "tahmkench"]),
    ("leona", &["morgana", "alistar", "braum", "janna", "thresh", "poppy", "taric"]),
    ("blitzcrank", &["morgana", "alistar", "leona", "nautilus", "braum", "taric", "rell"]),
    ("lulu", &["blitzcrank", "nautilus", "pyke", "leona", "brand", "xerath", "zyra"]),
    ("nami", &["blitzcrank", "nautilus", "pyke", "leona", "thresh", "brand", "zyra"]),
    ("janna", &["blitzcrank", "nautilus", "sona", "nami", "xerath", "brand", "senna"]),
    ("soraka", &["blitzcrank", "nautilus", "pyke", "leona", "thresh", "brand", "zyra"]),
    ("pyke", &["morgana", "nautilus", "leona", "alistar", "rakan", "lulu", "poppy"]),
    ("morgana", &["karma", "zyra", "brand", "senna", "velkoz", "xerath", "lux"]),
    ("lux", &["blitzcrank", "nautilus", "pyke", "leona", "rakan", "thresh", "morgana"]),
    ("brand", &["blitzcrank", "nautilus", "leona", "pyke", "xerath", "velkoz", "nami"]),
];

// Global team-comp specialist tags
const TANK_SHREDDERS: &[&str] = &[
    "fiora", "gwen", "vayne", "kogmaw", "lillia", "trundle", "brand", "darius", "mordekaiser",
    "varus", "masteryi", "belveth", "camille", "cassiopeia", "velkoz", "vi", "amumu", "kaisa",
];
const ANTI_AD_SPECIALISTS: &[&str] = &[
    "malphite", "rammus", "ornn", "sejuani", "braum", "poppy", "taric", "amumu", "ksante",
    "shen", "leona", "nautilus", "alistar", "jax", "nilah",
];
const ANTI_AP_SPECIALISTS: &[&str] = &[
    "galio", "kassadin", "drmundo", "maokai", "ornn", "sylas", "zac", "amumu", "kaisa", "morgana",
];
const ANTI_DIVE_PEEL: &[&str] = &[
    "lissandra", "poppy", "vex", "lulu", "braum", "janna", "alistar", "xayah", "pantheon",
    "taric", "malzahar", "annie", "morgana", "tahmkench", "gragas", "maokai",
];
const ENGAGE_FRONTLINE: &[&str] = &[
    "ornn", "malphite", "amumu", "sejuani", "zac", "jarvaniv", "vi", "maokai", "nautilus",
    "leona", "rell", "alistar", "rakan", "thresh", "sion", "shen", "ksante", "galio", "lissandra",
    "volibear", "wukong", "hecarim", "skarner", "poppy", "sett", "aatrox", "briar", "warwick",
];
const HARD_CC_BRINGERS: &[&str] = &[
    "amumu", "sejuani", "nautilus", "leona", "thresh", "alistar", "rell", "lissandra", "annie",
    "malzahar", "galio", "vex", "pantheon", "vi", "maokai", "zac", "ornn", "morgana", "lux",
    "ashe", "varus", "braum", "rakan", "neeko", "twistedfate", "skarner", "poppy", "syndra",
];

fn role_roster(role: Role) -> &'static [&'static str] {
    match role {
        Role::Top => ROLE_TOP,
        Role::Jungle => ROLE_JUNGLE,
        Role::Mid => ROLE_MID,
        Role::Bot => ROLE_BOT,
        Role::Support => ROLE_SUPPORT,
    }
}

pub fn recommend_picks(
    catalog: &GameCatalog,
    external: &ExternalBuildStore,
    role: Role,
    ally_ids: &[i64],
    enemy_ids: &[i64],
    banned_ids: &[i64],
    favorite_keys: &[String],
    only_favorites: bool,
) -> DraftCoachReport {
    let lane_opp = infer_lane_opponent(catalog, external, enemy_ids, role);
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

    // Build candidate pool: curated role roster + champions with >=2 Riot API games in this role
    let roster = role_roster(role);
    let mut candidate_keys: HashSet<String> = roster.iter().map(|s| s.to_string()).collect();
    for (ckey, entries) in &external.entries {
        if entries
            .iter()
            .any(|e| e.role == Some(role) && e.games.unwrap_or(0) >= 2)
        {
            candidate_keys.insert(ckey.clone());
        }
    }
    if only_favorites && !fav_set.is_empty() {
        candidate_keys.retain(|k| fav_set.contains(k));
        // If user starred a champion outside the strict roster, still let it show when filtering by pool
        if candidate_keys.is_empty() {
            candidate_keys.extend(fav_set.iter().cloned());
        }
    }

    let enemy_assassins_or_divers = enemy_ids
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

        // --- PILLAR 1: Direct Lane Counter ---
        if let Some(ref opp_k) = lane_opp_key {
            if let Some((_, counters)) = DIRECT_COUNTERS.iter().find(|(e, _)| *e == opp_k.as_str()) {
                if let Some(pos) = counters.iter().position(|c| *c == key.as_str()) {
                    is_direct_counter = true;
                    let bonus = (24.0 - (pos as f32 * 2.0)).max(12.0);
                    score += bonus;
                    reasons.push(format!(
                        "Counter directo a {}",
                        lane_opp_name.as_deref().unwrap_or("tu rival")
                    ));
                }
            }
            // Reverse check: penalize if our candidate is countered BY the lane opponent!
            if let Some((_, weak_vs)) = DIRECT_COUNTERS.iter().find(|(e, _)| *e == key.as_str()) {
                if weak_vs.contains(&opp_k.as_str()) {
                    score -= 16.0;
                }
            }
        }

        // --- PILLAR 2: Ally Team Synergy & Comp Balance ---
        if ally_profile.count >= 2 {
            // Avoid Full-AD / Full-AP ally comps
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

            // Frontline / Engage deficit
            if ally_profile.tanks == 0
                && matches!(role, Role::Top | Role::Jungle | Role::Support)
                && is_tank
            {
                score += 9.5;
                reasons.push("Aporta frontline y engage al equipo".to_string());
            }

            // CC deficit
            if ally_profile.heavy_cc < 2 && HARD_CC_BRINGERS.contains(&key.as_str()) {
                score += 6.0;
                if reasons.len() < 3 {
                    reasons.push("Suma CC confiable para teamfights".to_string());
                }
            }
        }

        // --- PILLAR 3: Global Impact vs All 5 Enemies ---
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
        if enemy_assassins_or_divers >= 2 && ANTI_DIVE_PEEL.contains(&key.as_str()) {
            score += 9.0;
            reasons.push("Frena asesinos y dive enemigo".to_string());
        }

        // --- PILLAR 4: Real Patch Meta Winrate & User's Champion Pool ---
        let mut meta_winrate = None;
        if let Some(ext) = external.find(&key, role, false) {
            if let Some(wr) = ext.winrate {
                meta_winrate = Some(wr);
                let wr_delta = ((wr - 50.0) * 0.7).clamp(-6.0, 8.0);
                score += wr_delta;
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
        let external = ExternalBuildStore::default();

        // Allies are 4 AD (Darius, LeeSin, Jinx, Pyke); enemy locked Zed Mid (238)
        let report = recommend_picks(
            &catalog,
            &external,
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
