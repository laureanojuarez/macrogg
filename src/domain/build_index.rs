use crate::domain::models::{ExternalBuildEntry, Role};
use std::collections::HashMap;

/// Pure in-memory index of meta/custom build entries (no disk or network I/O).
#[derive(Debug, Clone, Default)]
pub struct BuildIndex {
    entries: HashMap<String, Vec<ExternalBuildEntry>>,
}

impl BuildIndex {
    pub fn from_entries(list: Vec<ExternalBuildEntry>) -> Self {
        let mut entries: HashMap<String, Vec<ExternalBuildEntry>> = HashMap::new();
        for item in list {
            entries
                .entry(item.champion_key.to_ascii_lowercase())
                .or_default()
                .push(item);
        }
        Self { entries }
    }

    pub fn entries_for(&self, champ_key_lower: &str) -> Option<&[ExternalBuildEntry]> {
        self.entries.get(champ_key_lower).map(|v| v.as_slice())
    }

    pub fn iter(&self) -> impl Iterator<Item = (&String, &Vec<ExternalBuildEntry>)> {
        self.entries.iter()
    }

    pub fn find(
        &self,
        champ_key: &str,
        role: Role,
        allow_low_sample: bool,
    ) -> Option<&ExternalBuildEntry> {
        let list = self.entries.get(&champ_key.to_ascii_lowercase())?;
        let is_reliable = |e: &ExternalBuildEntry| -> bool {
            match e.games {
                None => true,
                Some(g) => allow_low_sample || g >= 3 || e.otp_games.unwrap_or(0) >= 2,
            }
        };

        if let Some(exact) = list.iter().find(|e| e.role == Some(role) && is_reliable(e)) {
            return Some(exact);
        }
        if let Some(any_role) = list.iter().find(|e| e.role.is_none() && is_reliable(e)) {
            return Some(any_role);
        }
        if allow_low_sample {
            return list
                .iter()
                .filter(|e| e.role == Some(role))
                .max_by_key(|e| e.games.unwrap_or(0))
                .or_else(|| list.iter().max_by_key(|e| e.games.unwrap_or(0)));
        }
        None
    }
}
