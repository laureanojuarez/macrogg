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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActiveChampSelect {
    pub champion_id: i64,
    pub is_locked_in: bool,
    pub assigned_position: String,
    pub ally_champions: Vec<i64>,
    pub enemy_champions: Vec<i64>,
}

impl ChampSelectSession {
    pub fn extract_state(&self) -> Option<ActiveChampSelect> {
        let me = self
            .my_team
            .iter()
            .find(|m| m.cell_id == self.local_player_cell_id)?;

        // Check if local player has an active pick action in progress or completed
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

        if me.champion_id != 0 && self.actions.is_empty() {
            // Modes like ARAM / Quickplay without pick actions
            is_locked_in = true;
        }

        let ally_champions = self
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

        let enemy_champions = self
            .their_team
            .iter()
            .map(|m| m.champion_id)
            .filter(|&id| id != 0)
            .collect();

        Some(ActiveChampSelect {
            champion_id,
            is_locked_in,
            assigned_position: me.assigned_position.clone(),
            ally_champions,
            enemy_champions,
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
            ]]
        }"#;

        let session: ChampSelectSession = serde_json::from_str(raw).unwrap();
        let state = session.extract_state().unwrap();
        assert_eq!(state.champion_id, 103);
        assert!(!state.is_locked_in);
        assert_eq!(state.assigned_position, "middle");
        assert_eq!(state.enemy_champions, vec![238]);
    }
}
