#![forbid(unsafe_code)]

use macrogg::domain::catalog::GameCatalog;
use macrogg::domain::models::{ExternalBuildEntry, Role, RunePageRecommendation};
use macrogg::infrastructure::ddragon_client;
use reqwest::header::{HeaderMap, HeaderValue};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::PathBuf;
use std::time::{Duration, Instant};

#[derive(Debug)]
struct CliArgs {
    region: String,
    tier: String,
    players: usize,
    matches: usize,
    delay_ms: u64,
    reset: bool,
    rebuild_only: bool,
}

impl Default for CliArgs {
    fn default() -> Self {
        Self {
            region: "kr".to_string(),
            tier: "challenger".to_string(),
            players: 20,
            matches: 60,
            delay_ms: 1250,
            reset: false,
            rebuild_only: false,
        }
    }
}

fn parse_args() -> CliArgs {
    let mut args = CliArgs::default();
    let mut it = std::env::args().skip(1);
    while let Some(arg) = it.next() {
        match arg.as_str() {
            "--region" => {
                if let Some(v) = it.next() {
                    args.region = v.to_ascii_lowercase();
                }
            }
            "--tier" => {
                if let Some(v) = it.next() {
                    args.tier = v.to_ascii_lowercase();
                }
            }
            "--players" => {
                if let Some(v) = it.next().and_then(|s| s.parse().ok()) {
                    args.players = v;
                }
            }
            "--matches" => {
                if let Some(v) = it.next().and_then(|s| s.parse().ok()) {
                    args.matches = v;
                }
            }
            "--delay-ms" => {
                if let Some(v) = it.next().and_then(|s| s.parse().ok()) {
                    args.delay_ms = v;
                }
            }
            "--reset" => args.reset = true,
            "--rebuild-only" => args.rebuild_only = true,
            "--help" | "-h" => {
                print_help();
                std::process::exit(0);
            }
            other => {
                eprintln!("Flag desconocido: {}", other);
                print_help();
                std::process::exit(1);
            }
        }
    }
    args
}

fn print_help() {
    println!(
        r#"macrogg-sync — Recolector de builds High-Elo & OTP usando la API oficial de Riot

Uso:
  cargo run --bin macrogg-sync -- [opciones]

Opciones:
  --region <codigo>    kr, euw1, na1, la2, la1, br1, eun1, jp1, oc1 (default: kr)
  --tier <liga>        challenger, grandmaster, master (default: challenger)
  --players <N>        Cantidad de jugadores top para buscar partidas (default: 20)
  --matches <N>        Máximo de partidas únicas nuevas a descargar (default: 60 = ~600 muestras)
  --delay-ms <N>       Pausa entre requests en ms (default: 1250ms, seguro para Riot Dev Key)
  --reset              Reinicia la caché estadística acumulada del parche actual
  --rebuild-only       Regenera data/builds.json desde la caché local sin llamar a la API

API Key:
  Poné tu key en la variable de entorno RIOT_API_KEY o creá un archivo .env en la raíz:
    RIOT_API_KEY=RGAPI-tu-clave-aca
"#
    );
}

fn load_riot_api_key() -> Option<String> {
    if let Ok(k) = std::env::var("RIOT_API_KEY") {
        let trimmed = k.trim().trim_matches('"').trim_matches('\'').to_string();
        if !trimmed.is_empty() {
            return Some(trimmed);
        }
    }
    if let Ok(env_text) = fs::read_to_string(".env") {
        for line in env_text.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if let Some(val) = line.strip_prefix("RIOT_API_KEY=") {
                let trimmed = val.trim().trim_matches('"').trim_matches('\'').to_string();
                if !trimmed.is_empty() {
                    return Some(trimmed);
                }
            }
        }
    }
    None
}

fn regional_routing(platform: &str) -> &'static str {
    match platform {
        "kr" | "jp1" => "asia",
        "euw1" | "eun1" | "tr1" | "ru" | "me1" => "europe",
        "oc1" | "ph2" | "sg2" | "th2" | "tw2" | "vn2" => "sea",
        _ => "americas", // na1, la1, la2, br1
    }
}

struct RiotApiClient {
    http: reqwest::Client,
    delay: Duration,
    last_request: Option<Instant>,
}

impl RiotApiClient {
    fn new(api_key: &str, delay_ms: u64) -> Result<Self, String> {
        let mut headers = HeaderMap::new();
        headers.insert(
            "X-Riot-Token",
            HeaderValue::from_str(api_key).map_err(|e| format!("API Key inválida: {}", e))?,
        );
        let http = reqwest::Client::builder()
            .default_headers(headers)
            .timeout(Duration::from_secs(15))
            .build()
            .map_err(|e| format!("Error creando cliente HTTP: {}", e))?;

        Ok(Self {
            http,
            delay: Duration::from_millis(delay_ms),
            last_request: None,
        })
    }

    async fn get_json<T: DeserializeOwned>(&mut self, url: &str) -> Result<T, String> {
        for attempt in 0..4 {
            if let Some(prev) = self.last_request {
                let elapsed = prev.elapsed();
                if elapsed < self.delay {
                    tokio::time::sleep(self.delay - elapsed).await;
                }
            }
            self.last_request = Some(Instant::now());

            let resp = self
                .http
                .get(url)
                .send()
                .await
                .map_err(|e| format!("Error de red: {}", e))?;

            let status = resp.status().as_u16();
            if status == 429 {
                let retry_after = resp
                    .headers()
                    .get("retry-after")
                    .and_then(|v| v.to_str().ok())
                    .and_then(|s| s.parse::<u64>().ok())
                    .unwrap_or(10);
                println!(
                    "  [Rate limit 429] Esperando {}s antes de reintentar (intento {}/4)...",
                    retry_after + 1,
                    attempt + 1
                );
                tokio::time::sleep(Duration::from_secs(retry_after + 1)).await;
                continue;
            }
            if status == 401 || status == 403 {
                return Err(
                    "Riot API devolvió 401/403: tu RIOT_API_KEY es inválida o expiró (las Development Keys duran 24 horas). Regenerala en https://developer.riotgames.com/".to_string()
                );
            }
            if !resp.status().is_success() {
                let body = resp.text().await.unwrap_or_default();
                return Err(format!("HTTP {} en {}: {}", status, url, body));
            }

            return resp
                .json::<T>()
                .await
                .map_err(|e| format!("Error parseando JSON de {}: {}", url, e));
        }

        Err(format!("Demasiados 429 consecutivos en {}", url))
    }
}

// --- Riot API DTOs ---

#[derive(Deserialize)]
struct LeagueListDto {
    entries: Vec<LeagueEntryDto>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct LeagueEntryDto {
    #[serde(default)]
    puuid: Option<String>,
    #[serde(default)]
    summoner_id: Option<String>,
    #[serde(default)]
    league_points: i32,
}

#[derive(Deserialize)]
struct SummonerV4Dto {
    puuid: String,
}

#[derive(Deserialize)]
struct MatchV5Dto {
    info: MatchInfoDto,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct MatchInfoDto {
    game_version: String,
    queue_id: u32,
    game_duration: u64,
    participants: Vec<ParticipantDto>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ParticipantDto {
    puuid: String,
    champion_id: i64,
    champion_name: String,
    #[serde(default)]
    team_position: String,
    win: bool,
    item0: u32,
    item1: u32,
    item2: u32,
    item3: u32,
    item4: u32,
    item5: u32,
    summoner1_id: u32,
    summoner2_id: u32,
    perks: ParticipantPerksDto,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ParticipantPerksDto {
    stat_perks: StatPerksDto,
    styles: Vec<PerkStyleDto>,
}

#[derive(Deserialize)]
struct StatPerksDto {
    offense: i64,
    flex: i64,
    defense: i64,
}

#[derive(Deserialize)]
struct PerkStyleDto {
    style: i64,
    selections: Vec<PerkSelectionDto>,
}

#[derive(Deserialize)]
struct PerkSelectionDto {
    perk: i64,
}

// --- Persistent Incremental Stats Store ---

#[derive(Debug, Clone, Serialize, Deserialize)]
struct StoredSample {
    puuid: String,
    champion_key: String,
    role: Role,
    win: bool,
    region: String,
    runes: RunePageRecommendation,
    boots: Option<u32>,
    completed_items: Vec<u32>,
    summoner_spells: [u32; 2],
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct PatchStatsCache {
    patch: String,
    seen_matches: HashSet<String>,
    samples: Vec<StoredSample>,
}

fn stats_cache_path(patch_mm: &str) -> PathBuf {
    PathBuf::from("cache").join(format!("riot_stats_{}.json", patch_mm))
}

fn load_stats_cache(patch_mm: &str, reset: bool) -> PatchStatsCache {
    if reset {
        return PatchStatsCache {
            patch: patch_mm.to_string(),
            ..Default::default()
        };
    }
    let path = stats_cache_path(patch_mm);
    if let Ok(raw) = fs::read_to_string(&path) {
        if let Ok(cache) = serde_json::from_str::<PatchStatsCache>(&raw) {
            return cache;
        }
    }
    PatchStatsCache {
        patch: patch_mm.to_string(),
        ..Default::default()
    }
}

fn save_stats_cache(patch_mm: &str, cache: &PatchStatsCache) {
    let _ = fs::create_dir_all("cache");
    if let Ok(json) = serde_json::to_string(cache) {
        let _ = fs::write(stats_cache_path(patch_mm), json);
    }
}

fn extract_runes(perks: &ParticipantPerksDto) -> Option<RunePageRecommendation> {
    if perks.styles.len() < 2 {
        return None;
    }
    let p = &perks.styles[0];
    let s = &perks.styles[1];
    if p.selections.len() < 4 || s.selections.len() < 2 {
        return None;
    }
    Some(RunePageRecommendation {
        primary_style_id: p.style,
        primary_perks: [
            p.selections[0].perk,
            p.selections[1].perk,
            p.selections[2].perk,
            p.selections[3].perk,
        ],
        sub_style_id: s.style,
        secondary_perks: [s.selections[0].perk, s.selections[1].perk],
        stat_shards: [
            perks.stat_perks.offense,
            perks.stat_perks.flex,
            perks.stat_perks.defense,
        ],
    })
}

/// Maps Feats of Strength Tier-3 upgraded boots back to their purchasable Tier-2 equivalents.
fn normalize_boot_id(id: u32) -> u32 {
    match id {
        3170 => 3009, // Swiftmarch -> Boots of Swiftness
        3171 => 3158, // Crimson Lucidity -> Ionian Boots of Lucidity
        3172 => 3006, // Gunmetal Greaves -> Berserker's Greaves
        3173 => 3111, // Chainlaced Crushers -> Mercury's Treads
        3174 => 3047, // Armored Advance -> Plated Steelcaps
        3175 => 3020, // Spellslinger's Shoes -> Sorcerer's Shoes
        3176 => 3013, // Forever Forward -> Synchronized Souls
        other => other,
    }
}

fn best_key<K: Copy + Eq + std::hash::Hash>(map: &HashMap<K, f64>) -> Option<K> {
    map.iter()
        .max_by(|a, b| a.1.partial_cmp(b.1).unwrap_or(std::cmp::Ordering::Equal))
        .map(|(&k, _)| k)
}

fn aggregate_runes_hierarchical(
    catalog: &GameCatalog,
    weighted_samples: &[(&StoredSample, f64)],
) -> Option<RunePageRecommendation> {
    // 1. Vote on winning (primary_style_id, keystone_id)
    let mut keystone_votes: HashMap<(i64, i64), f64> = HashMap::new();
    for (s, w) in weighted_samples {
        let key = (s.runes.primary_style_id, s.runes.primary_perks[0]);
        *keystone_votes.entry(key).or_insert(0.0) += *w;
    }
    let (primary_style_id, keystone) = best_key(&keystone_votes)?;

    // 2. Filter to samples using the winning keystone to vote on each primary minor row independently
    let matching_ks: Vec<(&StoredSample, f64)> = weighted_samples
        .iter()
        .copied()
        .filter(|(s, _)| {
            s.runes.primary_style_id == primary_style_id && s.runes.primary_perks[0] == keystone
        })
        .collect();

    let mut primary_perks = [keystone, 0, 0, 0];
    for slot in 1..4 {
        let mut slot_votes: HashMap<i64, f64> = HashMap::new();
        for (s, w) in &matching_ks {
            *slot_votes.entry(s.runes.primary_perks[slot]).or_insert(0.0) += *w;
        }
        let chosen = best_key(&slot_votes).unwrap_or(matching_ks[0].0.runes.primary_perks[slot]);
        primary_perks[slot] = catalog.ensure_valid_rune(primary_style_id, slot, chosen);
    }

    // 3. Vote on winning secondary style (preferring samples with the winning keystone)
    let mut sub_style_votes: HashMap<i64, f64> = HashMap::new();
    for (s, w) in &matching_ks {
        if s.runes.sub_style_id != primary_style_id {
            *sub_style_votes.entry(s.runes.sub_style_id).or_insert(0.0) += *w;
        }
    }
    let sub_style_id = best_key(&sub_style_votes).unwrap_or(matching_ks[0].0.runes.sub_style_id);

    // 4. Vote on individual secondary runes within that secondary style and pick top 2 from distinct rows
    let mut sub_perk_votes: HashMap<i64, f64> = HashMap::new();
    for (s, w) in &matching_ks {
        if s.runes.sub_style_id == sub_style_id {
            for &perk in &s.runes.secondary_perks {
                *sub_perk_votes.entry(perk).or_insert(0.0) += *w;
            }
        }
    }
    let mut ranked_sub: Vec<(i64, f64)> = sub_perk_votes.into_iter().collect();
    ranked_sub.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
    let raw_s1 = ranked_sub.first().map(|(id, _)| *id).unwrap_or(0);
    let raw_s2 = ranked_sub.get(1).map(|(id, _)| *id).unwrap_or(0);
    let secondary_perks = catalog.ensure_valid_secondary(sub_style_id, raw_s1, raw_s2);

    // 5. Vote independently on each stat shard slot
    let mut stat_shards = [5008, 5008, 5011];
    for idx in 0..3 {
        let mut shard_votes: HashMap<i64, f64> = HashMap::new();
        for (s, w) in &matching_ks {
            *shard_votes.entry(s.runes.stat_shards[idx]).or_insert(0.0) += *w;
        }
        if let Some(best_shard) = best_key(&shard_votes) {
            stat_shards[idx] = best_shard;
        }
    }

    Some(RunePageRecommendation {
        primary_style_id,
        primary_perks,
        sub_style_id,
        secondary_perks,
        stat_shards,
    })
}

fn aggregate_builds(catalog: &GameCatalog, cache: &PatchStatsCache) -> Vec<ExternalBuildEntry> {
    // Step 1: Compute per-player champion counts to detect OTPs
    let mut player_totals: HashMap<&str, u32> = HashMap::new();
    let mut player_champ: HashMap<(&str, &str), u32> = HashMap::new();

    for s in &cache.samples {
        *player_totals.entry(s.puuid.as_str()).or_insert(0) += 1;
        *player_champ
            .entry((s.puuid.as_str(), s.champion_key.as_str()))
            .or_insert(0) += 1;
    }

    let is_otp = |puuid: &str, champ_key: &str| -> bool {
        let champ_games = player_champ.get(&(puuid, champ_key)).copied().unwrap_or(0);
        let total = player_totals.get(puuid).copied().unwrap_or(0);
        champ_games >= 2 && total > 0 && (champ_games as f32 / total as f32) >= 0.50
    };

    // Step 2: Group samples by (champion_key, role)
    let mut grouped: HashMap<(String, Role), Vec<&StoredSample>> = HashMap::new();
    for s in &cache.samples {
        grouped
            .entry((s.champion_key.clone(), s.role))
            .or_default()
            .push(s);
    }

    let mut entries = Vec::new();
    for ((champ_key, role), samples) in grouped {
        let total_games = samples.len() as u32;
        if total_games == 0 {
            continue;
        }
        let wins = samples.iter().filter(|s| s.win).count() as u32;
        let otp_games = samples
            .iter()
            .filter(|s| is_otp(&s.puuid, &champ_key))
            .count() as u32;
        let winrate = (wins as f32 / total_games as f32) * 100.0;

        let mut weighted_samples: Vec<(&StoredSample, f64)> = Vec::with_capacity(samples.len());
        let mut boots_scores: HashMap<u32, f64> = HashMap::new();
        let mut item_scores: HashMap<u32, f64> = HashMap::new();
        let mut spell_scores: HashMap<[u32; 2], f64> = HashMap::new();
        let mut region_counts: HashMap<&str, u32> = HashMap::new();

        for s in &samples {
            let mut weight = 1.0_f64;
            if s.win {
                weight *= 1.5;
            }
            if is_otp(&s.puuid, &champ_key) {
                weight *= 2.5;
            }

            weighted_samples.push((*s, weight));

            if let Some(raw_b) = s.boots {
                let b = normalize_boot_id(raw_b);
                if catalog.item_exists(b) {
                    *boots_scores.entry(b).or_insert(0.0) += weight;
                }
            }

            let mut seen_in_game = HashSet::new();
            for &item_id in &s.completed_items {
                if seen_in_game.insert(item_id) && catalog.item_exists(item_id) {
                    *item_scores.entry(item_id).or_insert(0.0) += weight;
                }
            }

            let mut sp = s.summoner_spells;
            sp.sort_unstable();
            *spell_scores.entry(sp).or_insert(0.0) += weight;
            *region_counts.entry(s.region.as_str()).or_insert(0) += 1;
        }

        let Some(runes) = aggregate_runes_hierarchical(catalog, &weighted_samples) else {
            continue;
        };

        let mut ranked_items: Vec<(u32, f64)> = item_scores.into_iter().collect();
        ranked_items.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
        if ranked_items.is_empty() {
            continue;
        }

        let core: Vec<u32> = ranked_items.iter().take(3).map(|(id, _)| *id).collect();
        let situational: Vec<u32> = ranked_items
            .iter()
            .skip(3)
            .take(5)
            .map(|(id, _)| *id)
            .collect();

        let best_boots = best_key(&boots_scores).map(|id| vec![id]);
        let best_spells = best_key(&spell_scores);

        let top_region = region_counts
            .into_iter()
            .max_by_key(|(_, c)| *c)
            .map(|(r, _)| r.to_string());

        let archetype_label = if otp_games > 0 {
            "Meta High Elo + OTP".to_string()
        } else {
            "Meta High Elo".to_string()
        };

        entries.push(ExternalBuildEntry {
            champion_key: champ_key,
            role: Some(role),
            archetype_label: Some(archetype_label),
            patch: Some(cache.patch.clone()),
            region: top_region,
            games: Some(total_games),
            winrate: Some(winrate),
            otp_games: Some(otp_games),
            summoner_spells: best_spells,
            runes,
            starters: None,
            boots: best_boots,
            core,
            situational,
        });
    }

    entries.sort_by(|a, b| {
        a.champion_key
            .cmp(&b.champion_key)
            .then_with(|| b.games.unwrap_or(0).cmp(&a.games.unwrap_or(0)))
    });
    entries
}

#[tokio::main]
async fn main() {
    let args = parse_args();

    println!("Cargando catálogo de Data Dragon...");
    let catalog = match ddragon_client::load_catalog().await {
        Ok(c) => c,
        Err(e) => {
            eprintln!("Error cargando Data Dragon: {}", e);
            std::process::exit(1);
        }
    };
    let patch_mm = catalog.patch_major_minor();
    println!(
        "Parche activo: {} (filtrando partidas de {}.*)",
        catalog.patch, patch_mm
    );

    let mut stats_cache = load_stats_cache(&patch_mm, args.reset);
    let initial_samples = stats_cache.samples.len();

    if args.rebuild_only {
        let builds = aggregate_builds(&catalog, &stats_cache);
        write_builds_json(&builds);
        println!(
            "Regenerado data/builds.json desde caché local: {} builds ({} muestras, parche {}).",
            builds.len(),
            stats_cache.samples.len(),
            patch_mm
        );
        return;
    }

    let Some(api_key) = load_riot_api_key() else {
        eprintln!("Error: no se encontró RIOT_API_KEY.");
        eprintln!("Configurala en PowerShell con:");
        eprintln!(r#"  $env:RIOT_API_KEY = "RGAPI-tu-clave-aca""#);
        eprintln!("o creá un archivo .env en la raíz del proyecto con:");
        eprintln!("  RIOT_API_KEY=RGAPI-tu-clave-aca");
        std::process::exit(1);
    };

    let mut riot = match RiotApiClient::new(&api_key, args.delay_ms) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("{}", e);
            std::process::exit(1);
        }
    };

    let platform = args.region.as_str();
    let regional = regional_routing(platform);
    let league_endpoint = match args.tier.as_str() {
        "grandmaster" | "gm" => "grandmasterleagues",
        "master" => "masterleagues",
        _ => "challengerleagues",
    };

    let league_url = format!(
        "https://{}.api.riotgames.com/lol/league/v4/{}/by-queue/RANKED_SOLO_5x5",
        platform, league_endpoint
    );
    println!(
        "Descargando liga {} de {}...",
        args.tier.to_uppercase(),
        platform.to_uppercase()
    );

    let mut league: LeagueListDto = match riot.get_json(&league_url).await {
        Ok(l) => l,
        Err(e) => {
            eprintln!("Error obteniendo liga: {}", e);
            std::process::exit(1);
        }
    };

    league
        .entries
        .sort_by(|a, b| b.league_points.cmp(&a.league_points));
    let selected_players: Vec<LeagueEntryDto> =
        league.entries.into_iter().take(args.players).collect();

    println!(
        "Analizando {} jugadores top para recolectar hasta {} partidas únicas...",
        selected_players.len(),
        args.matches
    );

    let mut candidate_matches: Vec<String> = Vec::new();
    let mut queued_set: HashSet<String> = stats_cache.seen_matches.clone();

    for (idx, entry) in selected_players.iter().enumerate() {
        if candidate_matches.len() >= args.matches {
            break;
        }

        let puuid = if let Some(ref p) = entry.puuid {
            if !p.is_empty() {
                p.clone()
            } else {
                continue;
            }
        } else if let Some(ref sid) = entry.summoner_id {
            let sum_url = format!(
                "https://{}.api.riotgames.com/lol/summoner/v4/summoners/{}",
                platform, sid
            );
            match riot.get_json::<SummonerV4Dto>(&sum_url).await {
                Ok(s) => s.puuid,
                Err(e) => {
                    eprintln!("  Aviso summoner-v4: {}", e);
                    continue;
                }
            }
        } else {
            continue;
        };

        let ids_url = format!(
            "https://{}.api.riotgames.com/lol/match/v5/matches/by-puuid/{}/ids?queue=420&type=ranked&count=12",
            regional, puuid
        );
        match riot.get_json::<Vec<String>>(&ids_url).await {
            Ok(ids) => {
                let mut added = 0;
                for mid in ids {
                    if candidate_matches.len() >= args.matches {
                        break;
                    }
                    if queued_set.insert(mid.clone()) {
                        candidate_matches.push(mid);
                        added += 1;
                    }
                }
                println!(
                    "  Jugador {}/{}: +{} partidas nuevas (cola: {}/{})",
                    idx + 1,
                    selected_players.len(),
                    added,
                    candidate_matches.len(),
                    args.matches
                );
            }
            Err(e) => {
                eprintln!("  Error listando partidas: {}", e);
                if e.contains("401/403") {
                    std::process::exit(1);
                }
            }
        }
    }

    println!(
        "\nDescargando {} partidas de SoloQ (1 partida = 10 muestras de campeones)...",
        candidate_matches.len()
    );

    let patch_prefix = format!("{}.", patch_mm);
    let mut fetched_ok = 0usize;
    let mut skipped_old_patch = 0usize;

    for (i, match_id) in candidate_matches.iter().enumerate() {
        let url = format!(
            "https://{}.api.riotgames.com/lol/match/v5/matches/{}",
            regional, match_id
        );
        match riot.get_json::<MatchV5Dto>(&url).await {
            Ok(m) => {
                stats_cache.seen_matches.insert(match_id.clone());

                if m.info.queue_id != 420 || m.info.game_duration < 900 {
                    continue;
                }
                if !m.info.game_version.starts_with(&patch_prefix) {
                    skipped_old_patch += 1;
                    continue;
                }

                for p in &m.info.participants {
                    let Some(role) = Role::from_lcu_position(&p.team_position) else {
                        continue;
                    };
                    let Some(runes) = extract_runes(&p.perks) else {
                        continue;
                    };

                    let champ_key = catalog
                        .champion_by_id(p.champion_id)
                        .map(|c| c.key_name.clone())
                        .unwrap_or_else(|| p.champion_name.clone());

                    let raw_items = [p.item0, p.item1, p.item2, p.item3, p.item4, p.item5];
                    let boots = raw_items
                        .iter()
                        .copied()
                        .find(|&id| id != 0 && catalog.is_boots_item(id));
                    let completed_items: Vec<u32> = raw_items
                        .iter()
                        .copied()
                        .filter(|&id| id != 0 && catalog.is_completed_item(id))
                        .collect();

                    if completed_items.is_empty() {
                        continue;
                    }

                    stats_cache.samples.push(StoredSample {
                        puuid: p.puuid.clone(),
                        champion_key: champ_key,
                        role,
                        win: p.win,
                        region: platform.to_string(),
                        runes,
                        boots,
                        completed_items,
                        summoner_spells: [p.summoner1_id, p.summoner2_id],
                    });
                }

                fetched_ok += 1;
                if fetched_ok % 5 == 0 || i + 1 == candidate_matches.len() {
                    println!(
                        "  Progreso: {}/{} partidas ({} muestras acumuladas en parche {})",
                        i + 1,
                        candidate_matches.len(),
                        stats_cache.samples.len(),
                        patch_mm
                    );
                    save_stats_cache(&patch_mm, &stats_cache);
                }
            }
            Err(e) => {
                eprintln!("  Error en {}: {}", match_id, e);
                if e.contains("401/403") {
                    break;
                }
            }
        }
    }

    save_stats_cache(&patch_mm, &stats_cache);

    let builds = aggregate_builds(&catalog, &stats_cache);
    write_builds_json(&builds);

    println!("\n=== Sincronización completa ===");
    println!("Parche:               {}", patch_mm);
    println!("Partidas nuevas:      {} (descartadas parche viejo: {})", fetched_ok, skipped_old_patch);
    println!(
        "Muestras totales:     {} (+{} nuevas)",
        stats_cache.samples.len(),
        stats_cache.samples.len().saturating_sub(initial_samples)
    );
    println!("Builds generadas:     {} (campeón + rol)", builds.len());
    println!("Guardado en:          data/builds.json");
    println!("Tip: En Macro.gg tocá 'Recargar builds' (o reabrí la app) para verlas al instante.");
}

fn write_builds_json(builds: &[ExternalBuildEntry]) {
    let _ = fs::create_dir_all("data");
    let json = serde_json::to_string_pretty(builds).expect("Error serializando builds.json");

    fs::write("data/builds.json", &json).expect("No se pudo escribir data/builds.json");
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        let dir = PathBuf::from(local).join("macrogg");
        let _ = fs::create_dir_all(&dir);
        let _ = fs::write(dir.join("builds.json"), &json);
    }
}
