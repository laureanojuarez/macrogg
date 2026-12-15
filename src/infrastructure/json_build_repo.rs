use crate::application::ports::BuildRepository;
use crate::domain::build_index::BuildIndex;
use crate::domain::models::ExternalBuildEntry;
use std::fs;
use std::path::PathBuf;

/// Concrete adapter that loads `builds.json` from workspace, exe-relative folder, or LOCALAPPDATA.
pub struct JsonBuildRepository;

impl BuildRepository for JsonBuildRepository {
    fn load_builds(&self) -> BuildIndex {
        let mut candidates = vec![PathBuf::from("data/builds.json")];
        if let Ok(exe) = std::env::current_exe() {
            if let Some(dir) = exe.parent() {
                candidates.push(dir.join("data").join("builds.json"));
                if let Some(root) = dir.parent().and_then(|p| p.parent()) {
                    candidates.push(root.join("data").join("builds.json"));
                }
            }
        }
        if let Ok(local) = std::env::var("LOCALAPPDATA") {
            candidates.push(PathBuf::from(local).join("macrogg").join("builds.json"));
        }

        for path in candidates {
            if let Ok(raw) = fs::read_to_string(&path) {
                if let Ok(list) = serde_json::from_str::<Vec<ExternalBuildEntry>>(&raw) {
                    return BuildIndex::from_entries(list);
                }
            }
        }
        BuildIndex::default()
    }
}
