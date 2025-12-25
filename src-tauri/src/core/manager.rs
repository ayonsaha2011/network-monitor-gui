use crate::capture::{PacketCapture, PacketCaptureConfig};
use crate::core::packet::{MonitoringStatistics, NetworkPacket};
use crate::core::storage::SharedStorage;
use crate::process::{ProcessMonitor, ProcessMonitorTrait};
use anyhow::Result;
use std::sync::Arc;
use tokio::sync::mpsc;
use tokio::sync::Mutex as AsyncMutex;
use tauri::Emitter;

/// Core manager that coordinates packet capture and process monitoring
pub struct NetworkManager {
    pub storage: SharedStorage,
    capture: Option<PacketCapture>,
    process_monitor: ProcessMonitor,
    statistics: Arc<AsyncMutex<MonitoringStatistics>>,
    is_monitoring: Arc<AsyncMutex<bool>>,
    packet_sender: Option<mpsc::UnboundedSender<NetworkPacket>>,
}

impl NetworkManager {
    pub fn new() -> Self {
        Self {
            storage: SharedStorage::new_default(),
            capture: None,
            process_monitor: ProcessMonitor::new(),
            statistics: Arc::new(AsyncMutex::new(MonitoringStatistics::new())),
            is_monitoring: Arc::new(AsyncMutex::new(false)),
            packet_sender: None,
        }
    }

    /// Start monitoring network traffic
    pub async fn start_monitoring(&mut self, app_handle: tauri::AppHandle) -> Result<()> {
        let mut is_monitoring = self.is_monitoring.lock().await;
        if *is_monitoring {
            return Err(anyhow::anyhow!("Monitoring is already running"));
        }
        *is_monitoring = true;
        drop(is_monitoring);

        self.statistics.lock().await.start();

        // Create channel for packet events
        let (tx, mut rx) = mpsc::unbounded_channel();
        let packet_tx = tx.clone();
        self.packet_sender = Some(tx);

        // Start packet capture
        let capture_config = PacketCaptureConfig::default();
        let mut capture = PacketCapture::new(capture_config)?;
        capture.start(packet_tx)?;

        self.capture = Some(capture);

        // Start process monitor
        self.process_monitor.start()?;

        // Spawn task to handle packet events and emit to frontend
        let storage = self.storage.clone();
        let statistics = self.statistics.clone();

        tokio::spawn(async move {
            while let Some(mut packet) = rx.recv().await {
                // Get process info for this packet
                if let (Ok(source_ip), Ok(dest_ip)) =
                    (packet.source_ip.parse(), packet.dest_ip.parse())
                {
                    if let Ok(process) = ProcessMonitor::get_process_for_connection(
                        source_ip,
                        packet.source_port,
                        dest_ip,
                        packet.dest_port,
                        packet.protocol,
                    ) {
                        packet = packet.with_process(process.clone());
                        storage.register_process(process);
                    }
                }

                // Add to storage
                storage.add_packet(packet.clone());

                // Update statistics
                {
                    let mut stats = statistics.lock().await;
                    stats.add_packet(&packet);
                }

                // Emit to frontend
                let _ = app_handle.emit("network_packet", packet);
            }
        });

        Ok(())
    }

    /// Stop monitoring network traffic
    pub async fn stop_monitoring(&mut self) -> Result<()> {
        let mut is_monitoring = self.is_monitoring.lock().await;
        if !*is_monitoring {
            return Err(anyhow::anyhow!("Monitoring is not running"));
        }
        *is_monitoring = false;
        drop(is_monitoring);

        // Stop capture
        if let Some(mut capture) = self.capture.take() {
            capture.stop()?;
        }

        // Stop process monitor
        ProcessMonitorTrait::stop(&mut self.process_monitor)?;

        // Close packet sender
        self.packet_sender = None;

        Ok(())
    }

    /// Check if monitoring is active
    pub async fn is_monitoring(&self) -> bool {
        *self.is_monitoring.lock().await
    }

    /// Get packet details by ID
    pub fn get_packet_details(&self, id: &str) -> Option<NetworkPacket> {
        self.storage.get_packet(id)
    }

    /// Get all active processes
    pub fn get_active_processes(&self) -> Vec<crate::core::packet::ProcessInfo> {
        self.storage.get_active_processes()
    }

    /// Get monitoring statistics
    pub async fn get_statistics(&self) -> MonitoringStatistics {
        let mut stats = self.statistics.lock().await.clone();
        stats.unique_processes = self.storage.active_process_count();
        stats.active_connections = self.storage.active_connection_count();
        stats
    }

    /// Export packets to JSON
    pub fn export_packets(&self, format: &str) -> Result<String> {
        let packets = self.storage.get_all_packets();
        match format {
            "json" => Ok(serde_json::to_string_pretty(&packets)?),
            _ => Err(anyhow::anyhow!("Unsupported export format: {}", format)),
        }
    }

    /// Clear all stored packets
    pub async fn clear_packets(&self) {
        self.storage.clear_packets();
        let mut stats = self.statistics.lock().await;
        stats.total_packets = 0;
        stats.total_bytes = 0;
        stats.active_connections = 0;
        stats.unique_processes = 0;
        stats.packets_by_protocol.clear();
    }
}

impl Default for NetworkManager {
    fn default() -> Self {
        Self::new()
    }
}

/// Global network manager instance
static NETWORK_MANAGER: once_cell::sync::Lazy<tokio::sync::Mutex<NetworkManager>> =
    once_cell::sync::Lazy::new(|| tokio::sync::Mutex::new(NetworkManager::new()));

/// Get the global network manager instance
pub async fn get_network_manager() -> &'static tokio::sync::Mutex<NetworkManager> {
    &NETWORK_MANAGER
}
