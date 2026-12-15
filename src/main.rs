#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod ui;

use macrogg::application::ports::{SettingsRepository, UiNotifier};
use macrogg::application::state::{AppState, WorkerCommand};
use macrogg::application::worker::ChampSelectOrchestrator;
use macrogg::infrastructure::ddragon_client::DataDragonCatalogProvider;
use macrogg::infrastructure::json_build_repo::JsonBuildRepository;
use macrogg::infrastructure::json_settings_repo::JsonSettingsRepository;
use macrogg::infrastructure::lcu::LcuHttpGateway;
use std::sync::{Arc, RwLock};
use tokio::sync::mpsc;

#[derive(Clone)]
struct EguiNotifier(eframe::egui::Context);

impl UiNotifier for EguiNotifier {
    fn notify(&self) {
        self.0.request_repaint();
    }
}

/// Composition Root: wires concrete Infrastructure adapters into Application use cases & UI.
fn main() -> eframe::Result<()> {
    let settings_repo = JsonSettingsRepository;
    let initial_settings = settings_repo.load();

    let state = Arc::new(RwLock::new(AppState::with_settings(initial_settings)));
    let (tx, rx) = mpsc::unbounded_channel::<WorkerCommand>();

    let rt = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .worker_threads(2)
        .build()
        .expect("No se pudo iniciar el runtime Tokio");
    let rt_handle = rt.handle().clone();
    let ui_rt_handle = rt.handle().clone();

    let worker_state = Arc::clone(&state);
    let ui_state = Arc::clone(&state);
    let ui_tx = tx.clone();

    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title("Macro.gg — Coach ligero de LoL")
            .with_inner_size([680.0, 620.0])
            .with_min_inner_size([540.0, 460.0]),
        ..Default::default()
    };

    let result = eframe::run_native(
        "Macro.gg",
        options,
        Box::new(move |cc| {
            let notifier = EguiNotifier(cc.egui_ctx.clone());
            let orchestrator = ChampSelectOrchestrator::new(
                LcuHttpGateway::new(),
                Arc::new(DataDragonCatalogProvider),
                JsonBuildRepository,
                settings_repo,
                notifier,
                worker_state,
            );
            rt_handle.spawn(async move {
                orchestrator.run(rx).await;
            });
            Ok(Box::new(ui::MacroGgApp::new(
                cc,
                ui_state,
                ui_tx,
                ui_rt_handle,
            )))
        }),
    );

    rt.shutdown_background();
    result
}
