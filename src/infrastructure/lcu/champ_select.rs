use crate::domain::models::ActiveChampSelect;
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChampSelectSession {
    pub local_player_cell_id: i64,
    #[serde(default)]
    pub my_team: Vec<TeamMember>,
    #[serde(default)]
    pub their_team: Vec<TeamMember>,
    #[serde(default)]
    pub actions: Vec<Vec<ChampSelectAction>>,
    #[serde(default)]
    pub bans: Option<ChampSelectBans>,
    #[serde(default)]
    pub timer: Option<ChampSelectTimer>,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ChampSelectBans {
    #[serde(default)]
    pub my_team_bans: Vec<i64>,
    #[serde(default)]
    pub their_team_bans: Vec<i64>,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ChampSelectTimer {
    #[serde(default)]
    pub phase: String,
    #[serde(default)]
    pub adjusted_time_left_in_phase: i64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TeamMember {
    pub cell_id: i64,
    #[serde(default)]
    pub champion_id: i64,
    #[serde(default)]
    pub champion_pick_intent: i64,
    #[serde(default)]
    pub assigned_position: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChampSelectAction {
    pub actor_cell_id: i64,
    #[serde(rename = "type")]
    pub action_type: String,
    #[serde(default)]
    pub champion_id: i64,
    #[serde(default)]
    pub completed: bool,
}

impl ChampSelectSession {
    pub fn into_domain(&self) -> Option<ActiveChampSelect> {
        let me = self
            .my_team
            .iter()
            .find(|m| m.cell_id == self.local_player_cell_id)?;

        let mut action_champ = 0;
        let mut is_locked_in = false;
        for group in &self.actions {
            for action in group {
                if action.actor_cell_id == self.local_player_cell_id && action.action_type == "pick"
                {
                    if action.champion_id != 0 {
                        action_champ = action.champion_id;
                    }
                    if action.completed && action.champion_id != 0 {
                        is_locked_in = true;
                    }
                }
            }
        }

        let champion_id = if me.champion_id != 0 {
            me.champion_id
        } else if action_champ != 0 {
            action_champ
        } else {
            me.champion_pick_intent
        };

        let timer_phase = self
            .timer
            .as_ref()
            .map(|t| t.phase.clone())
            .unwrap_or_default();

        if me.champion_id != 0 && (self.actions.is_empty() || timer_phase == "FINALIZATION") {
            is_locked_in = true;
        }

        let ally_champions: Vec<i64> = self
            .my_team
            .iter()
            .filter(|m| m.cell_id != self.local_player_cell_id)
            .map(|m| {
                if m.champion_id != 0 {
                    m.champion_id
                } else {
                    m.champion_pick_intent
                }
            })
            .filter(|&id| id != 0)
            .collect();

        let enemy_champions: Vec<i64> = self
            .their_team
            .iter()
            .map(|m| m.champion_id)
            .filter(|&id| id != 0)
            .collect();

        let mut banned_champions: Vec<i64> = Vec::new();
        if let Some(ref b) = self.bans {
            banned_champions.extend(b.my_team_bans.iter().copied().filter(|&id| id > 0));
            banned_champions.extend(b.their_team_bans.iter().copied().filter(|&id| id > 0));
        }
        for group in &self.actions {
            for action in group {
                if action.action_type == "ban" && action.completed && action.champion_id > 0 {
                    if !banned_champions.contains(&action.champion_id) {
                        banned_champions.push(action.champion_id);
                    }
                }
            }
        }
        banned_champions.sort_unstable();
        banned_champions.dedup();

        let locked_allies = self
            .my_team
            .iter()
            .filter(|m| m.champion_id != 0)
            .count();
        let locked_enemies = enemy_champions.len();
        let total_picked = locked_allies + locked_enemies;
        let expected_total = (self.my_team.len() + self.their_team.len()).max(1);

        let is_draft_complete = timer_phase.eq_ignore_ascii_case("FINALIZATION")
            || (is_locked_in && total_picked >= expected_total)
            || (is_locked_in && self.their_team.is_empty());

        Some(ActiveChampSelect {
            champion_id,
            is_locked_in,
            assigned_position: me.assigned_position.clone(),
            ally_champions,
            enemy_champions,
            banned_champions,
            timer_phase,
            total_picked,
            expected_total,
            is_draft_complete,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_champ_select_hover_and_lock() {
        let raw = r#"{
            "localPlayerCellId": 2,
            "myTeam": [
                {"cellId": 1, "championId": 86, "championPickIntent": 0, "assignedPosition": "top"},
                {"cellId": 2, "championId": 0, "championPickIntent": 103, "assignedPosition": "middle"}
            ],
            "theirTeam": [
                {"cellId": 6, "championId": 238, "championPickIntent": 0, "assignedPosition": "middle"}
            ],
            "actions": [[
                {"actorCellId": 2, "type": "pick", "championId": 103, "completed": false}
            ]],
            "timer": {"phase": "BAN_PICK", "adjustedTimeLeftInPhase": 25000}
        }"#;

        let session: ChampSelectSession = serde_json::from_str(raw).unwrap();
        let state = session.into_domain().unwrap();
        assert_eq!(state.champion_id, 103);
        assert!(!state.is_locked_in);
        assert!(!state.is_draft_complete);
        assert_eq!(state.assigned_position, "middle");
        assert_eq!(state.enemy_champions, vec![238]);
    }

    #[test]
    fn detects_finalization_as_draft_complete() {
        let raw = r#"{
            "localPlayerCellId": 2,
            "myTeam": [
                {"cellId": 1, "championId": 86, "assignedPosition": "top"},
                {"cellId": 2, "championId": 103, "assignedPosition": "middle"}
            ],
            "theirTeam": [
                {"cellId": 6, "championId": 238},
                {"cellId": 7, "championId": 122}
            ],
            "actions": [],
            "timer": {"phase": "FINALIZATION", "adjustedTimeLeftInPhase": 30000}
        }"#;

        let session: ChampSelectSession = serde_json::from_str(raw).unwrap();
        let state = session.into_domain().unwrap();
        assert!(state.is_locked_in);
        assert!(state.is_draft_complete);
        assert_eq!(state.total_picked, 4);
    }
}
