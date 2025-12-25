use crate::core::packet::{ProcessInfo, Protocol};
use anyhow::Result;
use std::net::IpAddr;

/// Trait for process monitoring implementations
pub trait ProcessMonitorTrait: Send + Sync {
    /// Start monitoring processes
    fn start(&mut self) -> Result<()>;

    /// Stop monitoring processes
    fn stop(&mut self) -> Result<()>;

    /// Get process information for a given PID
    fn get_process_info(&self, pid: u32) -> Result<ProcessInfo>;

    /// Get process ID for a network connection
    fn get_process_for_connection(
        &self,
        source_ip: IpAddr,
        source_port: u16,
        dest_ip: IpAddr,
        dest_port: u16,
        protocol: Protocol,
    ) -> Result<ProcessInfo>;

    /// Get all processes with network connections
    fn get_active_processes(&self) -> Result<Vec<ProcessInfo>>;

    /// Check if monitoring is active
    fn is_running(&self) -> bool;
}
