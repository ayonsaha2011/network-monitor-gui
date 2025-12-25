use crate::capture::parser::{get_default_interface, get_local_ips};
use crate::core::packet::NetworkPacket;
use anyhow::Result;
use pnet::datalink::{self, Config, NetworkInterface};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;
use tokio::sync::mpsc::UnboundedSender;

/// Configuration for packet capture
#[derive(Debug, Clone)]
pub struct PacketCaptureConfig {
    /// Interface name to capture from (None for default)
    pub interface_name: Option<String>,
    /// BPF filter expression
    pub filter: Option<String>,
    /// Capture buffer size
    pub buffer_size: usize,
    /// Capture timeout in milliseconds
    pub timeout: Duration,
}

impl Default for PacketCaptureConfig {
    fn default() -> Self {
        Self {
            interface_name: None,
            filter: Some("ip or ip6".to_string()),
            buffer_size: 65536,
            timeout: Duration::from_millis(100),
        }
    }
}

/// Packet capture handler
pub struct PacketCapture {
    interface: NetworkInterface,
    handle: Option<thread::JoinHandle<()>>,
    stop_tx: Option<mpsc::Sender<()>>,
    local_ips: Vec<std::net::IpAddr>,
    config: PacketCaptureConfig,
    running: bool,
}

impl PacketCapture {
    /// Create a new packet capture instance
    pub fn new(config: PacketCaptureConfig) -> Result<Self> {
        let interface = if let Some(name) = &config.interface_name {
            datalink::interfaces()
                .into_iter()
                .find(|iface| iface.name == *name)
                .ok_or_else(|| anyhow::anyhow!("Interface '{}' not found", name))?
        } else {
            get_default_interface()
                .ok_or_else(|| anyhow::anyhow!("No suitable network interface found"))?
        };

        let local_ips = get_local_ips();

        Ok(Self {
            interface,
            handle: None,
            stop_tx: None,
            local_ips,
            config,
            running: false,
        })
    }

    /// Start packet capture
    pub fn start(&mut self, packet_tx: UnboundedSender<NetworkPacket>) -> Result<()> {
        // Create channels
        let (stop_tx, stop_rx) = mpsc::channel();
        self.stop_tx = Some(stop_tx);

        // Open interface for capture
        let config = Config {
            read_timeout: Some(self.config.timeout),
            ..Default::default()
        };

        let channel = datalink::channel(&self.interface, config)
            .map_err(|e| anyhow::anyhow!("Failed to open network interface: {}", e))?;

        // Get the receiver from the channel
        // Channel::Ethernet has (tx, rx) - first is sender, second is receiver
        let (rx, _tx) = match channel {
            pnet::datalink::Channel::Ethernet(_tx, rx) => (rx, _tx),
            _ => return Err(anyhow::anyhow!("Unsupported channel type")),
        };

        self.running = true;

        // Spawn capture thread
        let local_ips = self.local_ips.clone();
        let interface = self.interface.clone();

        let handle = thread::spawn(move || {
            let mut recv = rx;
            let stop_rx = stop_rx;
            let packet_tx = packet_tx;

            loop {
                // Check for stop signal
                match stop_rx.try_recv() {
                    Ok(_) | Err(mpsc::TryRecvError::Disconnected) => {
                        break;
                    }
                    Err(mpsc::TryRecvError::Empty) => {}
                }

                // Receive packet using next() method from DataLinkReceiver
                match recv.next() {
                    Ok(packet) => {
                        // Parse packet
                        if let Some(parsed_packet) =
                            crate::capture::parser::parse_packet(packet, &interface, &local_ips)
                        {
                            let _ = packet_tx.send(parsed_packet);
                        }
                    }
                    Err(e) => {
                        eprintln!("Error receiving packet: {}", e);
                        // Don't break on receive errors, just continue
                    }
                }
            }
        });

        self.handle = Some(handle);

        Ok(())
    }

    /// Stop packet capture
    pub fn stop(&mut self) -> Result<()> {
        // Send stop signal
        if let Some(stop_tx) = self.stop_tx.take() {
            let _ = stop_tx.send(());
        }

        // Wait for thread to finish
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }

        self.running = false;

        Ok(())
    }

    /// Get the interface being captured
    pub fn interface(&self) -> &NetworkInterface {
        &self.interface
    }

    /// Get local IPs
    pub fn local_ips(&self) -> &[std::net::IpAddr] {
        &self.local_ips
    }

    /// Check if capture is running
    pub fn is_running(&self) -> bool {
        self.running
    }
}

impl Drop for PacketCapture {
    fn drop(&mut self) {
        let _ = self.stop();
    }
}

/// Get list of available network interfaces
pub fn get_interfaces() -> Vec<InterfaceInfo> {
    datalink::interfaces()
        .into_iter()
        .map(|iface| InterfaceInfo {
            name: iface.name.clone(),
            description: iface.description.clone(),
            ips: iface.ips.iter().map(|ip| ip.ip().to_string()).collect(),
            is_up: iface.is_up(),
            is_loopback: iface.is_loopback(),
        })
        .collect()
}

/// Interface information for UI display
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct InterfaceInfo {
    pub name: String,
    pub description: String,
    pub ips: Vec<String>,
    pub is_up: bool,
    pub is_loopback: bool,
}
