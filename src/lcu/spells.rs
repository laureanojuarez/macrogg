use crate::lcu::LcuClient;
use serde::{Deserialize, Serialize};

pub const SPELL_CLEANSE: u32 = 1;
pub const SPELL_EXHAUST: u32 = 3;
pub const SPELL_FLASH: u32 = 4;
pub const SPELL_GHOST: u32 = 6;
pub const SPELL_HEAL: u32 = 7;
pub const SPELL_SMITE: u32 = 11;
pub const SPELL_TELEPORT: u32 = 12;
pub const SPELL_IGNITE: u32 = 14;
pub const SPELL_BARRIER: u32 = 21;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FlashKey {
    D,
    F,
}

impl Default for FlashKey {
    fn default() -> Self {
        FlashKey::F
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct MySelectionSpellsPayload {
    spell1_id: u32,
    spell2_id: u32,
}

/// Orders a pair of summoner spells into `(D_slot, F_slot)` respecting the user's Flash key.
/// If Flash is not in the pair (e.g. Ghost + Teleport), places Ghost on the Flash key.
pub fn order_spells_for_flash_key(spells: [u32; 2], flash_key: FlashKey) -> (u32, u32) {
    let primary_mobility = if spells[0] == SPELL_FLASH || spells[1] == SPELL_FLASH {
        Some(SPELL_FLASH)
    } else if spells[0] == SPELL_GHOST || spells[1] == SPELL_GHOST {
        Some(SPELL_GHOST)
    } else {
        None
    };

    if let Some(mob) = primary_mobility {
        let other = if spells[0] == mob { spells[1] } else { spells[0] };
        match flash_key {
            FlashKey::D => (mob, other),
            FlashKey::F => (other, mob),
        }
    } else {
        (spells[0], spells[1])
    }
}

pub fn summoner_spell_name(id: u32) -> &'static str {
    match id {
        SPELL_CLEANSE => "Limpieza",
        SPELL_EXHAUST => "Extenuación",
        SPELL_FLASH => "Destello",
        SPELL_GHOST => "Fantasmal",
        SPELL_HEAL => "Curación",
        SPELL_SMITE => "Castigo",
        SPELL_TELEPORT => "Teletransportación",
        SPELL_IGNITE => "Prender",
        SPELL_BARRIER => "Barrera",
        32 => "Marca",
        _ => "Hechizo",
    }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn orders_flash_respecting_d_and_f_preference() {
        assert_eq!(
            order_spells_for_flash_key([SPELL_IGNITE, SPELL_FLASH], FlashKey::D),
            (SPELL_FLASH, SPELL_IGNITE)
        );
        assert_eq!(
            order_spells_for_flash_key([SPELL_FLASH, SPELL_SMITE], FlashKey::F),
            (SPELL_SMITE, SPELL_FLASH)
        );
        // Ghost takes Flash slot when Flash is absent
        assert_eq!(
            order_spells_for_flash_key([SPELL_TELEPORT, SPELL_GHOST], FlashKey::D),
            (SPELL_GHOST, SPELL_TELEPORT)
        );
    }
}
