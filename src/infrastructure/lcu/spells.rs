use crate::domain::models::{order_spells_for_flash_key, FlashKey};
use crate::infrastructure::lcu::LcuClient;
use serde::Serialize;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct MySelectionSpellsPayload {
    spell1_id: u32,
    spell2_id: u32,
}

pub async fn import_summoner_spells(
    lcu: &LcuClient,
    spells: [u32; 2],
    flash_key: FlashKey,
) -> Result<(u32, u32), String> {
    let (spell1_id, spell2_id) = order_spells_for_flash_key(spells, flash_key);
    let payload = MySelectionSpellsPayload {
        spell1_id,
        spell2_id,
    };

    lcu.patch_json("/lol-champ-select/v1/session/my-selection", &payload)
        .await
        .map_err(|e| {
            if e.contains("404") {
                "Los Summoner Spells solo se pueden aplicar durante Champ Select.".to_string()
            } else {
                e
            }
        })?;

    Ok((spell1_id, spell2_id))
}
