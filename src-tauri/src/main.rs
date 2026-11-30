#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod system;
mod iso;
use system::{HostInfo, DiskInfo};

#[tauri::command]
fn get_host_info() -> HostInfo { system::host_info() }

#[tauri::command]
fn list_disks() -> Result<Vec<DiskInfo>, String> { system::list_disks() }

#[tauri::command]
fn inspect_iso(path: String) -> Result<iso::IsoReport, String> { iso::inspect(&path) }

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![get_host_info, list_disks, inspect_iso])
        .run(tauri::generate_context!())
        .expect("error while running MT Universal Boot Manager");
}