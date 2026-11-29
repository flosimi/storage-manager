use storage_manager_core::ram::{ProcessMemory, RamMonitor, RamSnapshot};
use storage_manager_core::disk::{DiskInfo, list_disks};
use storage_manager_core::alerts::{evaluate, Alert, AlertRules};

#[tauri::command]
fn get_alerts() -> Result<Vec<Alert>,String>{
    let mut monitor = RamMonitor::new().map_err(|e| e.to_string())?;
    let ram = monitor.snapshot();
    let disks = list_disks().map_err(|e| e.to_string())?;
    Ok(evaluate(&AlertRules::default(), &ram, &disks))
}
#[tauri::command]
fn get_disks() -> Result<Vec<DiskInfo>, String> {
    list_disks().map_err(|e| e.to_string())
}

#[tauri::command]
fn get_top_processes(limit: usize) -> Result<Vec<ProcessMemory>, String> {
    let mut monitor = RamMonitor::new().map_err(|e| e.to_string())?;
    Ok(monitor.top_processes(limit))
}
#[tauri::command]
fn get_ram() -> Result<RamSnapshot, String> {
    let mut monitor = RamMonitor::new().map_err(|e| e.to_string())?;
    Ok(monitor.snapshot())
}
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![get_ram, get_top_processes, get_disks,get_alerts])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
