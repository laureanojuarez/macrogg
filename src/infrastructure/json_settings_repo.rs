use crate::application::ports::SettingsRepository;
use crate::application::state::AppSettings;
use std::fs;
use std::path::PathBuf;

/// Concrete adapter that persists user settings in the platform app data directory.
pub struct JsonSettingsRepository;

impl JsonSettingsRepository {
    fn path() -> PathBuf {
        crate::infrastructure::paths::app_data_dir().join("settings.json")
    }
}

impl SettingsRepository for JsonSettingsRepository {
    fn load(&self) -> AppSettings {
        if let Ok(raw) = fs::read_to_string(Self::path()) {
            if let Ok(parsed) = serde_json::from_str::<AppSettings>(&raw) {
                return parsed;
            }
        }
        AppSettings::default()
    }

    fn save(&self, settings: &AppSettings) {
        let path = Self::path();
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_string_pretty(settings) {
            let _ = fs::write(path, json);
        }
    }
}
