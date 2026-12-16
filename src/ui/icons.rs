use macrogg::infrastructure::paths::app_cache_dir;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, Sender};
use std::time::Duration;
use tokio::runtime::Handle;
use tokio::sync::mpsc::UnboundedSender;

pub struct IconCache {
    rt: Handle,
    http: reqwest::Client,
    cache_dir: PathBuf,
    paths: HashMap<String, PathBuf>,
    in_flight: HashSet<String>,
    failed: HashSet<String>,
    tx: Sender<(String, Option<PathBuf>)>,
    rx: Receiver<(String, Option<PathBuf>)>,
    wake_tx: UnboundedSender<()>,
}

impl IconCache {
    pub fn new(rt: Handle, wake_tx: UnboundedSender<()>) -> Self {
        let cache_dir = app_cache_dir().join("img");
        let _ = fs::create_dir_all(&cache_dir);

        let http = reqwest::Client::builder()
            .timeout(Duration::from_secs(8))
            .build()
            .expect("No se pudo crear cliente HTTP de íconos");

        let (tx, rx) = mpsc::channel();
        Self {
            rt,
            http,
            cache_dir,
            paths: HashMap::new(),
            in_flight: HashSet::new(),
            failed: HashSet::new(),
            tx,
            rx,
            wake_tx,
        }
    }

    pub fn drain_ready(&mut self) -> bool {
        let mut changed = false;
        while let Ok((key, maybe_path)) = self.rx.try_recv() {
            self.in_flight.remove(&key);
            if let Some(path) = maybe_path {
                self.paths.insert(key, path);
                changed = true;
            } else {
                self.failed.insert(key);
            }
        }
        changed
    }

    pub fn get_or_load(&mut self, key: &str, url: Option<String>) -> Option<PathBuf> {
        if let Some(path) = self.paths.get(key) {
            return Some(path.clone());
        }
        if self.in_flight.contains(key) || self.failed.contains(key) {
            return None;
        }

        let disk_path = self.cache_dir.join(format!("{}.png", sanitize_filename(key)));
        if disk_path.metadata().map(|m| m.len() > 0).unwrap_or(false) {
            self.paths.insert(key.to_string(), disk_path.clone());
            return Some(disk_path);
        }

        let url = url?;
        let key_owned = key.to_string();
        self.in_flight.insert(key_owned.clone());

        let http = self.http.clone();
        let tx = self.tx.clone();
        let wake_tx = self.wake_tx.clone();

        self.rt.spawn(async move {
            let saved = match http.get(&url).send().await {
                Ok(resp) if resp.status().is_success() => match resp.bytes().await {
                    Ok(bytes) if !bytes.is_empty() => {
                        if fs::write(&disk_path, &bytes).is_ok() {
                            Some(disk_path)
                        } else {
                            None
                        }
                    }
                    _ => None,
                },
                _ => None,
            };

            let _ = tx.send((key_owned, saved));
            let _ = wake_tx.send(());
        });

        None
    }
}

fn sanitize_filename(key: &str) -> String {
    key.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '_' || c == '-' {
                c
            } else {
                '_'
            }
        })
        .collect()
}
