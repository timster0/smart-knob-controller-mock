pub mod commands;
pub mod controller;
pub mod db;
pub mod device;
pub mod profiles;
pub mod protocol;
mod schema;

use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use log::error;
use tauri::{AppHandle, Emitter, Manager};

use controller::{Controller, MockView, Snapshot};
use db::Db;
use device::mock::MockDevice;
use protocol::DeviceMessage;

/// Event carrying a full [`Snapshot`] whenever anything changed.
pub const STATE_EVENT: &str = "knob://state";
/// Upper bound for UI updates (~60 Hz).
const FRAME: Duration = Duration::from_millis(16);

pub struct AppState {
    pub controller: Arc<Mutex<Controller>>,
    pub mock: MockDevice,
}

impl AppState {
    pub fn snapshot(&self) -> Snapshot {
        let mut snap = self.controller.lock().unwrap().snapshot();
        snap.mock = MockView {
            plugged_in: self.mock.plugged_in(),
            profile_updates: self.mock.profile_updates(),
        };
        snap
    }
}

pub fn run() {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();

    tauri::Builder::default()
        .setup(|app| {
            let dir = app.path().app_data_dir()?;
            std::fs::create_dir_all(&dir)?;
            let db_path = dir.join("smart-knob.sqlite");
            log::info!("database: {}", db_path.display());
            let db = Db::open(&db_path.to_string_lossy()).map_err(|e| e.to_string())?;

            let (tx, rx) = mpsc::channel();
            let mock = MockDevice::spawn(tx);
            let controller = Arc::new(Mutex::new(
                Controller::new(Arc::new(mock.clone()), db).map_err(|e| e.to_string())?,
            ));
            app.manage(AppState {
                controller: controller.clone(),
                mock: mock.clone(),
            });

            let handle = app.handle().clone();
            thread::Builder::new()
                .name("knob-host".into())
                .spawn(move || host_loop(handle, controller, rx))?;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_state,
            commands::list_profile_kinds,
            commands::activate_profile,
            commands::deactivate_profile,
            commands::create_profile,
            commands::rename_profile,
            commands::delete_profile,
            commands::mock_turn,
            commands::mock_set_plugged_in,
            commands::mock_external_change,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

/// Feeds device messages into the controller, runs the watchdog and pushes
/// state snapshots to the frontend whenever something changed.
fn host_loop(
    app: AppHandle,
    controller: Arc<Mutex<Controller>>,
    rx: mpsc::Receiver<DeviceMessage>,
) {
    loop {
        let first = match rx.recv_timeout(FRAME) {
            Ok(msg) => Some(msg),
            Err(RecvTimeoutError::Timeout) => None,
            Err(RecvTimeoutError::Disconnected) => break,
        };
        let dirty = {
            let mut c = controller.lock().unwrap();
            // Handle everything that queued up before rendering a frame.
            for msg in first.into_iter().chain(rx.try_iter()) {
                c.handle(msg, Instant::now());
            }
            c.tick(Instant::now());
            c.take_dirty()
        };
        if dirty && let Err(e) = app.emit(STATE_EVENT, app.state::<AppState>().snapshot()) {
            error!("failed to emit state: {e}");
        }
    }
}
