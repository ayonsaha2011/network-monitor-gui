use crate::core::manager::get_network_manager;
use crate::core::packet::MonitoringStatistics;
use tauri::{AppHandle, Emitter};

/// Start monitoring network traffic
#[tauri::command]
pub async fn start_monitoring(app_handle: AppHandle) -> Result<(), String> {
    let manager = get_network_manager().await;
    let handle = app_handle.clone();
    manager
        .lock()
        .await
        .start_monitoring(handle)
        .await
        .map_err(|e| e.to_string())?;

    // Emit status update
    let _ = app_handle.emit("monitoring_status", serde_json::json!({
        "status": "running"
    }));

    Ok(())
}

/// Stop monitoring network traffic
#[tauri::command]
pub async fn stop_monitoring(app_handle: AppHandle) -> Result<(), String> {
    let manager = get_network_manager().await;
    manager
        .lock()
        .await
        .stop_monitoring()
        .await
        .map_err(|e| e.to_string())?;

    // Emit status update
    let _ = app_handle.emit("monitoring_status", serde_json::json!({
        "status": "stopped"
    }));

    Ok(())
}

/// Get list of active processes with network activity
#[tauri::command]
pub async fn get_active_processes() -> Result<Vec<crate::core::packet::ProcessInfo>, String> {
    let manager = get_network_manager().await;
    let processes = manager.lock().await.get_active_processes();
    Ok(processes)
}

/// Get full details for a specific packet
#[tauri::command]
pub async fn get_packet_details(id: String) -> Result<Option<crate::core::packet::NetworkPacket>, String> {
    let manager = get_network_manager().await;
    let packet = manager.lock().await.get_packet_details(&id);
    Ok(packet)
}

/// Get monitoring statistics
#[tauri::command]
pub async fn get_statistics() -> Result<MonitoringStatistics, String> {
    let manager = get_network_manager().await;
    let stats = manager.lock().await.get_statistics().await;
    Ok(stats)
}

/// Export packets to file
#[tauri::command]
pub async fn export_packets(format: String) -> Result<String, String> {
    let manager = get_network_manager().await;
    let data = manager
        .lock()
        .await
        .export_packets(&format)
        .map_err(|e| e.to_string())?;
    Ok(data)
}

/// Clear all stored packets
#[tauri::command]
pub async fn clear_packets() -> Result<(), String> {
    let manager = get_network_manager().await;
    manager.lock().await.clear_packets().await;
    Ok(())
}

/// Check if monitoring is currently active
#[tauri::command]
pub async fn is_monitoring() -> Result<bool, String> {
    let manager = get_network_manager().await;
    let is_running = manager.lock().await.is_monitoring().await;
    Ok(is_running)
}

/// Get all captured packets
#[tauri::command]
pub async fn get_all_packets() -> Result<Vec<crate::core::packet::NetworkPacket>, String> {
    let manager = get_network_manager().await;
    let packets = manager.lock().await.storage.get_all_packets();
    Ok(packets)
}
