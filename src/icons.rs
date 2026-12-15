use eframe::egui::{self, ColorImage, TextureHandle, TextureOptions};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, Sender};
use std::time::Duration;
use tokio::runtime::Handle;

const MAX_GPU_TEXTURES: usize = 240;

pub struct IconCache {
    rt: Handle,
    http: reqwest::Client,
    cache_dir: PathBuf,
    textures: HashMap<String, TextureHandle>,
    in_flight: HashSet<String>,
    failed: HashSet<String>,
    tx: Sender<(String, Option<ColorImage>)>,
    rx: Receiver<(String, Option<ColorImage>)>,
}

impl IconCache {
    pub fn new(rt: Handle) -> Self {
        let cache_dir = if let Ok(local) = std::env::var("LOCALAPPDATA") {
            PathBuf::from(local).join("macrogg").join("cache").join("img")
        } else {
            PathBuf::from("cache").join("img")
        };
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
            textures: HashMap::new(),
            in_flight: HashSet::new(),
            failed: HashSet::new(),
            tx,
            rx,
        }
    }

    /// Uploads any background-decoded PNGs to the GPU without blocking the UI thread.
    pub fn drain_ready(&mut self, ctx: &egui::Context) {
        while let Ok((key, maybe_img)) = self.rx.try_recv() {
            self.in_flight.remove(&key);
            if let Some(img) = maybe_img {
                if self.textures.len() >= MAX_GPU_TEXTURES {
                    self.textures.clear();
                }
                let handle = ctx.load_texture(key.clone(), img, TextureOptions::LINEAR);
                self.textures.insert(key, handle);
            } else {
                self.failed.insert(key);
            }
        }
    }

    /// Returns a GPU texture ID if ready, or schedules an async background load (disk cache -> CDN).
    pub fn get_or_load(
        &mut self,
        ctx: &egui::Context,
        key: &str,
        url: Option<String>,
    ) -> Option<egui::TextureId> {
        if let Some(handle) = self.textures.get(key) {
            return Some(handle.id());
        }
        if self.in_flight.contains(key) || self.failed.contains(key) {
            return None;
        }
        let url = url?;

        let key_owned = key.to_string();
        self.in_flight.insert(key_owned.clone());

        let http = self.http.clone();
        let disk_path = self.cache_dir.join(format!("{}.png", sanitize_filename(key)));
        let tx = self.tx.clone();
        let repaint_ctx = ctx.clone();

        self.rt.spawn(async move {
            let bytes = if let Ok(cached) = fs::read(&disk_path) {
                if !cached.is_empty() {
                    Some(cached)
                } else {
                    None
                }
            } else {
                None
            };

            let bytes = match bytes {
                Some(b) => Some(b),
                None => match http.get(&url).send().await {
                    Ok(resp) if resp.status().is_success() => match resp.bytes().await {
                        Ok(b) => {
                            let vec = b.to_vec();
                            let _ = fs::write(&disk_path, &vec);
                            Some(vec)
                        }
                        Err(_) => None,
                    },
                    _ => None,
                },
            };

            let decoded = bytes.and_then(|raw| decode_png_to_color_image(&raw));
            let _ = tx.send((key_owned, decoded));
            repaint_ctx.request_repaint();
        });

        None
    }
}

fn decode_png_to_color_image(raw: &[u8]) -> Option<ColorImage> {
    let img = image::load_from_memory_with_format(raw, image::ImageFormat::Png).ok()?;
    let rgba = img.to_rgba8();
    let size = [rgba.width() as usize, rgba.height() as usize];
    Some(ColorImage::from_rgba_unmultiplied(size, rgba.as_raw()))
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
