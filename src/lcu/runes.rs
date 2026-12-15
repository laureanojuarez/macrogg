use crate::engine::types::RunePageRecommendation;
use crate::lcu::LcuClient;
use serde::{Deserialize, Serialize};

const PAGE_PREFIX: &str = "MacroGG:";

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct LcuRunePage {
    id: i64,
    name: String,
    #[serde(default)]
    current: bool,
    #[serde(default)]
    is_deletable: bool,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct LcuPerksInventory {
    #[serde(default)]
    owned_page_count: usize,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct CreateRunePagePayload {
    name: String,
    primary_style_id: i64,
    sub_style_id: i64,
    selected_perk_ids: Vec<i64>,
    current: bool,
}

pub async fn import_rune_page(
    lcu: &LcuClient,
    champ_name: &str,
    runes: &RunePageRecommendation,
) -> Result<String, String> {
    let pages: Vec<LcuRunePage> = lcu.get_json("/lol-perks/v1/pages").await?;
    let owned_cap = lcu
        .get_json::<LcuPerksInventory>("/lol-perks/v1/inventory")
        .await
        .map(|inv| inv.owned_page_count)
        .unwrap_or(2);

    let deletable: Vec<&LcuRunePage> = pages.iter().filter(|p| p.is_deletable).collect();

    // 1. Prefer replacing an existing MacroGG-managed page so we don't touch user's pages
    let target_to_delete = deletable
        .iter()
        .find(|p| p.name.starts_with(PAGE_PREFIX))
        .copied()
        .or_else(|| {
            // 2. Otherwise only delete if the user has reached their owned custom page cap
            if deletable.len() >= owned_cap {
                deletable
                    .iter()
                    .find(|p| p.current)
                    .copied()
                    .or_else(|| deletable.last().copied())
            } else {
                None
            }
        });

    if let Some(old) = target_to_delete {
        let _ = lcu.delete(&format!("/lol-perks/v1/pages/{}", old.id)).await;
    }

    let page_name = format!("{} {}", PAGE_PREFIX, champ_name);
    let payload = CreateRunePagePayload {
        name: page_name.clone(),
        primary_style_id: runes.primary_style_id,
        sub_style_id: runes.sub_style_id,
        selected_perk_ids: runes.all_perk_ids(),
        current: true,
    };

    lcu.post_json("/lol-perks/v1/pages", &payload).await?;
    Ok(page_name)
}
