//! Tauri commands called from the Svelte frontend.

use serde::Serialize;
use tauri::State;

use crate::AppState;
use crate::controller::Snapshot;
use crate::profiles::ProfileKind;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KindInfo {
    kind: ProfileKind,
    default_name: &'static str,
    description: &'static str,
}

#[tauri::command]
pub fn get_state(state: State<AppState>) -> Snapshot {
    state.snapshot()
}

#[tauri::command]
pub fn list_profile_kinds() -> Vec<KindInfo> {
    ProfileKind::ALL
        .into_iter()
        .map(|kind| KindInfo {
            kind,
            default_name: kind.default_name(),
            description: kind.description(),
        })
        .collect()
}

#[tauri::command]
pub fn activate_profile(state: State<AppState>, id: i32) -> Result<(), String> {
    state.controller.lock().unwrap().activate(id)
}

#[tauri::command]
pub fn deactivate_profile(state: State<AppState>) {
    state.controller.lock().unwrap().deactivate();
}

#[tauri::command]
pub fn create_profile(
    state: State<AppState>,
    kind: ProfileKind,
    name: Option<String>,
) -> Result<i32, String> {
    state.controller.lock().unwrap().create_profile(kind, name)
}

#[tauri::command]
pub fn rename_profile(state: State<AppState>, id: i32, name: String) -> Result<(), String> {
    state.controller.lock().unwrap().rename_profile(id, name)
}

#[tauri::command]
pub fn delete_profile(state: State<AppState>, id: i32) -> Result<(), String> {
    state.controller.lock().unwrap().delete_profile(id)
}

// --- Mock-only controls: these stand in for a hand on the knob / the USB cable / the OS. ---

#[tauri::command]
pub fn mock_turn(state: State<AppState>, delta: f32) {
    state.mock.turn(delta);
}

#[tauri::command]
pub fn mock_set_plugged_in(state: State<AppState>, plugged_in: bool) {
    state.mock.set_plugged_in(plugged_in);
    state.controller.lock().unwrap().mark_dirty();
}

#[tauri::command]
pub fn mock_external_change(state: State<AppState>, steps: i32) -> Result<(), String> {
    state.controller.lock().unwrap().external_change(steps)
}
