#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![forbid(unsafe_code)]

mod ui;

use gpui::{
    App, Bounds, TitlebarOptions, WindowBounds, WindowOptions, prelude::*, px, size,
};
use gpui_platform::application;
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
struct GpuiNotifier(mpsc::UnboundedSender<()>);

impl UiNotifier for GpuiNotifier {
    fn notify(&self) {
        let _ = self.0.send(());
    }
}

/// Composition Root: wires concrete Infrastructure adapters into Application use cases & GPUI.
fn main() {
    let settings_repo = JsonSettingsRepository;
    let initial_settings = settings_repo.load();

    let state = Arc::new(RwLock::new(AppState::with_settings(initial_settings)));
    let (cmd_tx, cmd_rx) = mpsc::unbounded_channel::<WorkerCommand>();
    let (wake_tx, wake_rx) = mpsc::unbounded_channel::<()>();

    let rt = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .worker_threads(2)
        .build()
        .expect("No se pudo iniciar el runtime Tokio");
    let rt_handle = rt.handle().clone();
    let ui_rt_handle = rt.handle().clone();

    let worker_state = Arc::clone(&state);
    let notifier = GpuiNotifier(wake_tx.clone());
    let orchestrator = ChampSelectOrchestrator::new(
        LcuHttpGateway::new(),
        Arc::new(DataDragonCatalogProvider),
        JsonBuildRepository,
        settings_repo,
        notifier,
        worker_state,
    );
    rt_handle.spawn(async move {
        orchestrator.run(cmd_rx).await;
    });

    let ui_state = Arc::clone(&state);
    let ui_tx = cmd_tx.clone();
    let ui_wake_tx = wake_tx.clone();
    let mut wake_rx_opt = Some(wake_rx);

    application().run(move |cx: &mut App| {
        cx.on_window_closed(|cx, _window_id| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();

        let bounds = Bounds::centered(None, size(px(760.0), px(680.0)), cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            window_min_size: Some(size(px(580.0), px(480.0))),
            titlebar: Some(TitlebarOptions {
                title: Some("Macro.gg — Coach ligero de LoL".into()),
                appears_transparent: false,
                traffic_light_position: None,
            }),
            ..Default::default()
        };

        let rx_for_view = wake_rx_opt.take().expect("wake_rx already consumed");
        let state_for_view = Arc::clone(&ui_state);
        let tx_for_view = ui_tx.clone();
        let rt_for_view = ui_rt_handle.clone();
        let wake_tx_for_view = ui_wake_tx.clone();

        cx.open_window(options, move |_window, cx| {
            cx.new(|cx| {
                ui::MacroGgView::new(
                    state_for_view,
                    tx_for_view,
                    rt_for_view,
                    wake_tx_for_view,
                    rx_for_view,
                    cx,
                )
            })
        })
        .detach_and_log_err(cx);

        cx.activate(true);
    });

    rt.shutdown_background();
}
