use crate::domain::models::BuildRecommendation;
use crate::infrastructure::lcu::LcuClient;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::time::{SystemTime, UNIX_EPOCH};

const MACROGG_SET_UID: &str = "macrogg-auto-build";

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct CurrentSummoner {
    summoner_id: i64,
    #[serde(default)]
    account_id: i64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct ItemSetBlock {
    #[serde(rename = "type")]
    block_type: String,
    items: Vec<ItemSetEntry>,
    rec_math: bool,
    min_summoner_level: i32,
    max_summoner_level: i32,
    show_if_summoner_spell: String,
    hide_if_summoner_spell: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct ItemSetEntry {
    id: String,
    count: u32,
}

fn make_block(title: &str, items: &[(u32, u32)]) -> ItemSetBlock {
    ItemSetBlock {
        block_type: title.to_string(),
        items: items
            .iter()
            .map(|(id, count)| ItemSetEntry {
                id: id.to_string(),
                count: *count,
            })
            .collect(),
        rec_math: false,
        min_summoner_level: -1,
        max_summoner_level: -1,
        show_if_summoner_spell: String::new(),
        hide_if_summoner_spell: String::new(),
    }
}

pub async fn import_item_set(
    lcu: &LcuClient,
    champ_id: i64,
    champ_name: &str,
    build: &BuildRecommendation,
) -> Result<String, String> {
    let summoner: CurrentSummoner = lcu
        .get_json("/lol-summoner/v1/current-summoner")
        .await
        .map_err(|e| format!("No se pudo leer el invocador actual: {}", e))?;

    let endpoint = format!(
        "/lol-item-sets/v1/item-sets/{}/sets",
        summoner.summoner_id
    );

    let mut container: Value = match lcu.get_json::<Value>(&endpoint).await {
        Ok(val) if val.is_object() => val,
        _ => json!({
            "accountId": summoner.account_id,
            "itemSets": [],
            "timestamp": 0
        }),
    };

    let mut blocks = Vec::new();
    if !build.starters.is_empty() {
        let items: Vec<(u32, u32)> = build.starters.iter().map(|i| (i.id, i.count)).collect();
        blocks.push(make_block("Inicio", &items));
    }
    if !build.boots.is_empty() {
        let items: Vec<(u32, u32)> = build.boots.iter().map(|i| (i.id, 1)).collect();
        blocks.push(make_block("Botas recomendadas", &items));
    }
    if !build.core.is_empty() {
        let items: Vec<(u32, u32)> = build.core.iter().map(|i| (i.id, 1)).collect();
        blocks.push(make_block("Core Build (Orden recomendado)", &items));
    }
    if !build.situational.is_empty() {
        let items: Vec<(u32, u32)> = build.situational.iter().map(|i| (i.id, 1)).collect();
        blocks.push(make_block("Situacional (Adaptado a la partida)", &items));
    }

    let title = format!("MacroGG · {} ({})", champ_name, build.role.label());
    let new_set = json!({
        "uid": MACROGG_SET_UID,
        "title": title,
        "associatedChampions": [champ_id],
        "associatedMaps": [11],
        "blocks": blocks,
        "map": "any",
        "mode": "any",
        "preferredItemSlots": [],
        "sortrank": 0,
        "startedFrom": "blank",
        "type": "custom"
    });

    if let Some(obj) = container.as_object_mut() {
        let now_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_millis() as u64)
            .unwrap_or(0);
        obj.insert("timestamp".to_string(), json!(now_ms));

        let sets_val = obj
            .entry("itemSets".to_string())
            .or_insert_with(|| json!([]));
        if let Some(arr) = sets_val.as_array_mut() {
            arr.retain(|entry| {
                entry.get("uid").and_then(|u| u.as_str()) != Some(MACROGG_SET_UID)
            });
            arr.insert(0, new_set);
        }
    }

    lcu.put_json(&endpoint, &container).await?;
    Ok(title)
}
