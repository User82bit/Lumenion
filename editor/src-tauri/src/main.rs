#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[tauri::command]
fn engine_abi_version() -> u32 {
    lumenion_core::lumenion_abi_version()
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![engine_abi_version])
        .run(tauri::generate_context!())
        .expect("failed to start Lumenion editor");
}
