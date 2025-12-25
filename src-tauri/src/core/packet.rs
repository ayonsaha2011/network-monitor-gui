use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::net::IpAddr;

/// Network protocol type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Hash)]
#[serde(rename_all = "lowercase")]
pub enum Protocol {
    Tcp,
    Udp,
    Icmp,
    Unknown,
}

impl From<pnet::packet::ip::IpNextHeaderProtocol> for Protocol {
    fn from(protocol: pnet::packet::ip::IpNextHeaderProtocol) -> Self {
        match protocol {
            pnet::packet::ip::IpNextHeaderProtocols::Tcp => Protocol::Tcp,
            pnet::packet::ip::IpNextHeaderProtocols::Udp => Protocol::Udp,
            pnet::packet::ip::IpNextHeaderProtocols::Icmp => Protocol::Icmp,
            _ => Protocol::Unknown,
        }
    }
}

/// Packet direction (incoming or outgoing)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PacketDirection {
    Incoming,
    Outgoing,
    Unknown,
}

/// Process information associated with a network connection
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProcessInfo {
    pub pid: u32,
    pub name: String,
    pub path: String,
    pub command_line: Option<String>,
}

impl ProcessInfo {
    pub fn new(pid: u32, name: String, path: String) -> Self {
        Self {
            pid,
            name,
            path,
            command_line: None,
        }
    }

    pub fn with_command_line(mut self, command_line: String) -> Self {
        self.command_line = Some(command_line);
        self
    }
}

/// Network packet header
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Header {
    pub name: String,
    pub value: String,
}

impl Header {
    pub fn new(name: String, value: String) -> Self {
        Self { name, value }
    }
}

/// Network packet data structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkPacket {
    pub id: String,
    pub timestamp: DateTime<Utc>,
    pub source_ip: String,
    pub source_port: u16,
    pub dest_ip: String,
    pub dest_port: u16,
    pub protocol: Protocol,
    pub process: Option<ProcessInfo>,
    pub size: usize,
    pub direction: PacketDirection,
    pub headers: Vec<Header>,
    pub payload: Option<String>, // Hex-encoded payload for JSON serialization
    pub raw_payload: Option<Vec<u8>>, // Raw bytes for internal use
}

impl NetworkPacket {
    pub fn new(
        source_ip: IpAddr,
        source_port: u16,
        dest_ip: IpAddr,
        dest_port: u16,
        protocol: Protocol,
        size: usize,
    ) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            timestamp: Utc::now(),
            source_ip: source_ip.to_string(),
            source_port,
            dest_ip: dest_ip.to_string(),
            dest_port,
            protocol,
            process: None,
            size,
            direction: PacketDirection::Unknown,
            headers: Vec::new(),
            payload: None,
            raw_payload: None,
        }
    }

    pub fn with_direction(mut self, direction: PacketDirection) -> Self {
        self.direction = direction;
        self
    }

    pub fn with_process(mut self, process: ProcessInfo) -> Self {
        self.process = Some(process);
        self
    }

    pub fn with_headers(mut self, headers: Vec<Header>) -> Self {
        self.headers = headers;
        self
    }

    pub fn with_payload(mut self, payload: Vec<u8>) -> Self {
        self.raw_payload = Some(payload.clone());
        // Convert to hex string for JSON serialization
        self.payload = Some(hex::encode(payload));
        self
    }

    /// Get a summary of the packet for display
    pub fn summary(&self) -> String {
        format!(
            "{} {}:{} -> {}:{} ({} bytes)",
            self.protocol_to_str(),
            self.source_ip,
            self.source_port,
            self.dest_ip,
            self.dest_port,
            self.size
        )
    }

    fn protocol_to_str(&self) -> &'static str {
        match self.protocol {
            Protocol::Tcp => "TCP",
            Protocol::Udp => "UDP",
            Protocol::Icmp => "ICMP",
            Protocol::Unknown => "UNKNOWN",
        }
    }
}

/// Monitoring statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MonitoringStatistics {
    pub total_packets: usize,
    pub total_bytes: usize,
    pub active_connections: usize,
    pub unique_processes: usize,
    pub start_time: Option<DateTime<Utc>>,
    pub packets_by_protocol: std::collections::HashMap<String, usize>,
}

impl Default for MonitoringStatistics {
    fn default() -> Self {
        Self {
            total_packets: 0,
            total_bytes: 0,
            active_connections: 0,
            unique_processes: 0,
            start_time: None,
            packets_by_protocol: std::collections::HashMap::new(),
        }
    }
}

impl MonitoringStatistics {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn start(&mut self) {
        self.start_time = Some(Utc::now());
    }

    pub fn add_packet(&mut self, packet: &NetworkPacket) {
        self.total_packets += 1;
        self.total_bytes += packet.size;

        let protocol_str = match packet.protocol {
            Protocol::Tcp => "tcp",
            Protocol::Udp => "udp",
            Protocol::Icmp => "icmp",
            Protocol::Unknown => "unknown",
        };
        *self.packets_by_protocol.entry(protocol_str.to_string()).or_insert(0) += 1;
    }
}
