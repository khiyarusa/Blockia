// Blockia desktop shell entry point. The heavy core lives in blockia-core;
// this crate only wires Tauri commands and events to it.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[tauri::command]
fn app_info() -> serde_json::Value {
    serde_json::json!({
        "app": blockia_core::APP_NAME,
        "irVersion": blockia_core::IR_VERSION,
        "target": blockia_core::target_summary()
    })
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![app_info])
        .run(tauri::generate_context!())
        .expect("error while running Blockia");
}
