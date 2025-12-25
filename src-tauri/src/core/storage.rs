use crate::core::packet::{NetworkPacket, ProcessInfo};
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// Configuration for packet storage
#[derive(Debug, Clone)]
pub struct StorageConfig {
    pub max_packets: usize,
    pub retention_period: Duration,
}

impl Default for StorageConfig {
    fn default() -> Self {
        Self {
            max_packets: 10000,
            retention_period: Duration::from_secs(3600), // 1 hour
        }
    }
}

/// In-memory storage for network packets
pub struct PacketStorage {
    packets: Vec<NetworkPacket>,
    packets_by_id: HashMap<String, usize>,
    processes: HashMap<u32, ProcessInfo>,
    active_processes: HashSet<u32>,
    config: StorageConfig,
}

impl PacketStorage {
    pub fn new(config: StorageConfig) -> Self {
        Self {
            packets: Vec::new(),
            packets_by_id: HashMap::new(),
            processes: HashMap::new(),
            active_processes: HashSet::new(),
            config,
        }
    }

    pub fn new_default() -> Self {
        Self::new(StorageConfig::default())
    }

    /// Add a packet to storage
    pub fn add_packet(&mut self, packet: NetworkPacket) {
        // Remove oldest packet if we exceed max capacity
        if self.packets.len() >= self.config.max_packets {
            if let Some(oldest) = self.packets.first() {
                self.packets_by_id.remove(&oldest.id);
                self.packets.remove(0);
            }
        }

        let index = self.packets.len();
        self.packets_by_id.insert(packet.id.clone(), index);
        self.packets.push(packet);
    }

    /// Get a packet by ID
    pub fn get_packet(&self, id: &str) -> Option<&NetworkPacket> {
        self.packets_by_id
            .get(id)
            .and_then(|&index| self.packets.get(index))
    }

    /// Get all packets
    pub fn get_all_packets(&self) -> &[NetworkPacket] {
        &self.packets
    }

    /// Get packets filtered by process
    pub fn get_packets_by_process(&self, pid: u32) -> Vec<&NetworkPacket> {
        self.packets
            .iter()
            .filter(|p| p.process.as_ref().map(|proc| proc.pid == pid).unwrap_or(false))
            .collect()
    }

    /// Get packets filtered by protocol
    pub fn get_packets_by_protocol(&self, protocol: &str) -> Vec<&NetworkPacket> {
        self.packets
            .iter()
            .filter(|p| {
                let protocol_str = match p.protocol {
                    crate::core::packet::Protocol::Tcp => "tcp",
                    crate::core::packet::Protocol::Udp => "udp",
                    crate::core::packet::Protocol::Icmp => "icmp",
                    crate::core::packet::Protocol::Unknown => "unknown",
                };
                protocol_str == protocol
            })
            .collect()
    }

    /// Get all active processes
    pub fn get_active_processes(&self) -> Vec<ProcessInfo> {
        self.active_processes
            .iter()
            .filter_map(|pid| self.processes.get(pid).cloned())
            .collect()
    }

    /// Register a process as active
    pub fn register_process(&mut self, process: ProcessInfo) {
        self.active_processes.insert(process.pid);
        self.processes.insert(process.pid, process);
    }

    /// Unregister a process
    pub fn unregister_process(&mut self, pid: u32) {
        self.active_processes.remove(&pid);
    }

    /// Clear all packets
    pub fn clear_packets(&mut self) {
        self.packets.clear();
        self.packets_by_id.clear();
        self.processes.clear();
        self.active_processes.clear();
    }

    /// Get packet count
    pub fn packet_count(&self) -> usize {
        self.packets.len()
    }

    /// Get active process count
    pub fn active_process_count(&self) -> usize {
        self.active_processes.len()
    }

    /// Get active connection count based on unique 5-tuples
    pub fn active_connection_count(&self) -> usize {
        let mut connections = HashSet::new();
        for packet in &self.packets {
            connections.insert((
                packet.source_ip.clone(),
                packet.source_port,
                packet.dest_ip.clone(),
                packet.dest_port,
                packet.protocol,
            ));
        }
        connections.len()
    }

    /// Clean up old packets based on retention period
    pub fn cleanup_old_packets(&mut self, now: chrono::DateTime<chrono::Utc>) {
        let cutoff = now - chrono::Duration::from_std(self.config.retention_period).unwrap();
        
        self.packets.retain(|p| p.timestamp > cutoff);
        
        // Rebuild index
        self.packets_by_id.clear();
        for (index, packet) in self.packets.iter().enumerate() {
            self.packets_by_id.insert(packet.id.clone(), index);
        }
    }
}

/// Thread-safe wrapper for packet storage
#[derive(Clone)]
pub struct SharedStorage {
    inner: Arc<Mutex<PacketStorage>>,
}

impl SharedStorage {
    pub fn new(config: StorageConfig) -> Self {
        Self {
            inner: Arc::new(Mutex::new(PacketStorage::new(config))),
        }
    }

    pub fn new_default() -> Self {
        Self::new(StorageConfig::default())
    }

    pub fn add_packet(&self, packet: NetworkPacket) {
        let mut storage = self.inner.lock().unwrap();
        storage.add_packet(packet);
    }

    pub fn get_packet(&self, id: &str) -> Option<NetworkPacket> {
        let storage = self.inner.lock().unwrap();
        storage.get_packet(id).cloned()
    }

    pub fn get_all_packets(&self) -> Vec<NetworkPacket> {
        let storage = self.inner.lock().unwrap();
        storage.get_all_packets().to_vec()
    }

    pub fn get_packets_by_process(&self, pid: u32) -> Vec<NetworkPacket> {
        let storage = self.inner.lock().unwrap();
        storage
            .get_packets_by_process(pid)
            .into_iter()
            .cloned()
            .collect()
    }

    pub fn get_active_processes(&self) -> Vec<ProcessInfo> {
        let storage = self.inner.lock().unwrap();
        storage.get_active_processes()
    }

    pub fn register_process(&self, process: ProcessInfo) {
        let mut storage = self.inner.lock().unwrap();
        storage.register_process(process);
    }

    pub fn unregister_process(&self, pid: u32) {
        let mut storage = self.inner.lock().unwrap();
        storage.unregister_process(pid);
    }

    pub fn clear_packets(&self) {
        let mut storage = self.inner.lock().unwrap();
        storage.clear_packets();
    }

    pub fn packet_count(&self) -> usize {
        let storage = self.inner.lock().unwrap();
        storage.packet_count()
    }

    pub fn active_process_count(&self) -> usize {
        let storage = self.inner.lock().unwrap();
        storage.active_process_count()
    }

    pub fn active_connection_count(&self) -> usize {
        let storage = self.inner.lock().unwrap();
        storage.active_connection_count()
    }

    pub fn cleanup_old_packets(&self) {
        let mut storage = self.inner.lock().unwrap();
        storage.cleanup_old_packets(chrono::Utc::now());
    }
}
