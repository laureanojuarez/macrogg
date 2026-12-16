use std::path::PathBuf;

/// Returns the platform-appropriate directory for Macro.gg user data & settings.
/// - Windows: `%LOCALAPPDATA%\macrogg`
/// - macOS: `~/Library/Application Support/macrogg`
/// - Linux/other: `$XDG_DATA_HOME/macrogg` or `~/.local/share/macrogg`
pub fn app_data_dir() -> PathBuf {
    #[cfg(target_os = "windows")]
    {
        if let Ok(local) = std::env::var("LOCALAPPDATA") {
            return PathBuf::from(local).join("macrogg");
        }
    }

    #[cfg(target_os = "macos")]
    {
        if let Ok(home) = std::env::var("HOME") {
            return PathBuf::from(home)
                .join("Library")
                .join("Application Support")
                .join("macrogg");
        }
    }

    #[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
    {
        if let Ok(xdg) = std::env::var("XDG_DATA_HOME") {
            return PathBuf::from(xdg).join("macrogg");
        }
        if let Ok(home) = std::env::var("HOME") {
            return PathBuf::from(home)
                .join(".local")
                .join("share")
                .join("macrogg");
        }
    }

    PathBuf::from(".")
}

/// Returns the platform-appropriate directory for Macro.gg caches (Data Dragon & icons).
/// - Windows: `%LOCALAPPDATA%\macrogg\cache`
/// - macOS: `~/Library/Caches/macrogg`
/// - Linux/other: `$XDG_CACHE_HOME/macrogg` or `~/.cache/macrogg`
pub fn app_cache_dir() -> PathBuf {
    #[cfg(target_os = "windows")]
    {
        if let Ok(local) = std::env::var("LOCALAPPDATA") {
            return PathBuf::from(local).join("macrogg").join("cache");
        }
    }

    #[cfg(target_os = "macos")]
    {
        if let Ok(home) = std::env::var("HOME") {
            return PathBuf::from(home)
                .join("Library")
                .join("Caches")
                .join("macrogg");
        }
    }

    #[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
    {
        if let Ok(xdg) = std::env::var("XDG_CACHE_HOME") {
            return PathBuf::from(xdg).join("macrogg");
        }
        if let Ok(home) = std::env::var("HOME") {
            return PathBuf::from(home).join(".cache").join("macrogg");
        }
    }

    PathBuf::from("cache")
}
