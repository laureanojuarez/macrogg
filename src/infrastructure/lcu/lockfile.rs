use std::fs::OpenOptions;
use std::io::Read;
use std::path::{Path, PathBuf};
use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LcuCredentials {
    pub port: u16,
    pub password: String,
    pub protocol: String,
}

#[cfg(target_os = "windows")]
const FALLBACK_DRIVES: &[&str] = &["C", "D", "E", "F", "G"];

pub fn discover_lockfile() -> Option<LcuCredentials> {
    #[cfg(target_os = "windows")]
    {
        for drive in FALLBACK_DRIVES {
            let candidate = PathBuf::from(format!(
                r"{}:\Riot Games\League of Legends\lockfile",
                drive
            ));
            if let Some(creds) = parse_lockfile(&candidate) {
                return Some(creds);
            }
        }
    }

    #[cfg(target_os = "macos")]
    {
        let mut candidates = vec![PathBuf::from(
            "/Applications/League of Legends.app/Contents/LoL/lockfile",
        )];
        if let Ok(home) = std::env::var("HOME") {
            candidates.push(
                PathBuf::from(home)
                    .join("Applications")
                    .join("League of Legends.app")
                    .join("Contents")
                    .join("LoL")
                    .join("lockfile"),
            );
        }
        for candidate in candidates {
            if let Some(creds) = parse_lockfile(&candidate) {
                return Some(creds);
            }
        }
    }

    find_from_running_process()
}

fn find_from_running_process() -> Option<LcuCredentials> {
    let mut sys = System::new();
    sys.refresh_processes_specifics(
        ProcessesToUpdate::All,
        true,
        ProcessRefreshKind::nothing()
            .with_exe(UpdateKind::Always)
            .with_cmd(UpdateKind::Always),
    );

    for process in sys.processes().values() {
        let name = process.name().to_string_lossy().to_ascii_lowercase();
        let is_league = matches!(
            name.as_str(),
            "leagueclientux.exe" | "leagueclient.exe" | "leagueclientux" | "leagueclient"
        );
        if is_league {
            if let Some(creds) = parse_from_cmd(process.cmd()) {
                return Some(creds);
            }

            if let Some(exe) = process.exe() {
                if let Some(dir) = exe.parent() {
                    if let Some(creds) = parse_lockfile(&dir.join("lockfile")) {
                        return Some(creds);
                    }
                    if let Some(parent) = dir.parent() {
                        if let Some(creds) = parse_lockfile(&parent.join("lockfile")) {
                            return Some(creds);
                        }
                    }
                }
            }
        }
    }

    None
}

fn parse_from_cmd(cmd: &[std::ffi::OsString]) -> Option<LcuCredentials> {
    let mut port: Option<u16> = None;
    let mut token: Option<String> = None;

    for arg in cmd {
        let s = arg.to_string_lossy();
        if let Some(val) = s.strip_prefix("--app-port=") {
            port = val.trim_matches('"').parse::<u16>().ok();
        } else if let Some(val) = s.strip_prefix("--remoting-auth-token=") {
            token = Some(val.trim_matches('"').to_string());
        }
    }

    Some(LcuCredentials {
        port: port?,
        password: token?,
        protocol: "https".to_string(),
    })
}

fn read_file_shared(path: &Path) -> Option<String> {
    let mut opts = OpenOptions::new();
    opts.read(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        opts.share_mode(0x7);
    }
    let mut file = opts.open(path).ok()?;
    let mut content = String::new();
    file.read_to_string(&mut content).ok()?;
    Some(content)
}

fn parse_lockfile(path: &Path) -> Option<LcuCredentials> {
    let content = read_file_shared(path)?;
    let parts: Vec<&str> = content.trim().split(':').collect();
    if parts.len() < 5 {
        return None;
    }

    let port = parts[2].parse::<u16>().ok()?;
    let password = parts[3].to_string();
    let protocol = parts[4].to_string();

    Some(LcuCredentials {
        port,
        password,
        protocol,
    })
}
