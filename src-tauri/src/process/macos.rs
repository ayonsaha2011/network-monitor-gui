use crate::core::packet::{ProcessInfo, Protocol};
use crate::process::base::ProcessMonitorTrait;
use anyhow::{anyhow, Result};
use std::net::IpAddr;
use std::process::Command;
use std::str;

/// macOS process monitor using lsof and netstat
pub struct MacOSProcessMonitor {
    running: bool,
}

impl MacOSProcessMonitor {
    pub fn new() -> Self {
        Self { running: false }
    }

    /// Static method to get process for a connection using lsof
    pub fn get_process_for_connection_static(
        source_ip: IpAddr,
        source_port: u16,
        dest_ip: IpAddr,
        dest_port: u16,
        protocol: Protocol,
    ) -> Result<ProcessInfo> {
        // Use lsof to find the process owning the connection
        // lsof -i TCP:port -i UDP:port finds processes using those ports

        let protocol_str = match protocol {
            Protocol::Tcp => "TCP",
            Protocol::Udp => "UDP",
            _ => return Err(anyhow!("Unsupported protocol for process lookup")),
        };

        // Try to find by source port (most reliable for outgoing connections)
        let output = Command::new("lsof")
            .args(&[
                "-n",  // No DNS resolution
                "-P",  // No port name resolution
                "-i",
                &format!("{}@{}:{}", protocol_str, source_ip, source_port),
            ])
            .output();

        if let Ok(output) = output {
            if output.status.success() {
                if let Some(process_info) = Self::parse_lsof_output(&output.stdout) {
                    return Ok(process_info);
                }
            }
        }

        // Try destination port as fallback (for incoming connections)
        let output = Command::new("lsof")
            .args(&[
                "-n",
                "-P",
                "-i",
                &format!("{}@{}:{}", protocol_str, dest_ip, dest_port),
            ])
            .output();

        if let Ok(output) = output {
            if output.status.success() {
                if let Some(process_info) = Self::parse_lsof_output(&output.stdout) {
                    return Ok(process_info);
                }
            }
        }

        // Try just the source port without IP
        let output = Command::new("lsof")
            .args(&[
                "-n",
                "-P",
                "-i",
                &format!("{}:{}", protocol_str, source_port),
            ])
            .output();

        if let Ok(output) = output {
            if output.status.success() {
                if let Some(process_info) = Self::parse_lsof_output(&output.stdout) {
                    return Ok(process_info);
                }
            }
        }

        Err(anyhow!("Could not find process for connection"))
    }

    fn parse_lsof_output(output: &[u8]) -> Option<ProcessInfo> {
        let output_str = str::from_utf8(output).ok()?;

        // lsof output format:
        // COMMAND   PID   USER   FD   TYPE DEVICE SIZE/OFF NODE NAME
        // Chrome  12345  user   123u  IPv4  0x...    0t0  TCP 127.0.0.1:8080->192.168.1.1:443 (ESTABLISHED)

        for line in output_str.lines().skip(1) { // Skip header
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() < 2 {
                continue;
            }

            let command = parts[0];
            if let Ok(pid) = parts[1].parse::<u32>() {
                // Try to get the full path using ps
                let full_path = Self::get_process_path(pid).unwrap_or_else(|_| command.to_string());

                return Some(ProcessInfo {
                    pid,
                    name: command.to_string(),
                    path: full_path,
                    command_line: None,
                });
            }
        }

        None
    }

    fn get_process_path(pid: u32) -> Result<String> {
        let output = Command::new("ps")
            .args(&["-p", &pid.to_string(), "-o", "comm="])
            .output()?;

        if output.status.success() {
            let path = str::from_utf8(&output.stdout)?
                .trim()
                .to_string();
            Ok(path)
        } else {
            Err(anyhow!("Failed to get process path"))
        }
    }
}

impl ProcessMonitorTrait for MacOSProcessMonitor {
    fn start(&mut self) -> Result<()> {
        self.running = true;
        Ok(())
    }

    fn stop(&mut self) -> Result<()> {
        self.running = false;
        Ok(())
    }

    fn get_process_info(&self, pid: u32) -> Result<ProcessInfo> {
        let output = Command::new("ps")
            .args(&["-p", &pid.to_string(), "-o", "comm=,args="])
            .output()?;

        if !output.status.success() {
            return Err(anyhow!("Process not found"));
        }

        let output_str = str::from_utf8(&output.stdout)?.trim();
        let parts: Vec<&str> = output_str.splitn(2, ' ').collect();

        let name = parts.get(0).unwrap_or(&"Unknown").to_string();
        let path = name.clone();
        let command_line = parts.get(1).map(|s| s.to_string());

        Ok(ProcessInfo {
            pid,
            name: name.split('/').last().unwrap_or(&name).to_string(),
            path,
            command_line,
        })
    }

    fn get_process_for_connection(
        &self,
        source_ip: IpAddr,
        source_port: u16,
        dest_ip: IpAddr,
        dest_port: u16,
        protocol: Protocol,
    ) -> Result<ProcessInfo> {
        Self::get_process_for_connection_static(source_ip, source_port, dest_ip, dest_port, protocol)
    }

    fn get_active_processes(&self) -> Result<Vec<ProcessInfo>> {
        // Get all processes with network connections using lsof
        let output = Command::new("lsof")
            .args(&["-n", "-P", "-i", "-F", "pcn"])
            .output()?;

        if !output.status.success() {
            return Ok(Vec::new());
        }

        let mut processes = Vec::new();
        let output_str = str::from_utf8(&output.stdout)?;

        let mut current_pid: Option<u32> = None;
        let mut current_name: Option<String> = None;

        for line in output_str.lines() {
            if line.starts_with('p') {
                // Process ID
                if let Ok(pid) = line[1..].parse::<u32>() {
                    current_pid = Some(pid);
                }
            } else if line.starts_with('c') {
                // Command name
                current_name = Some(line[1..].to_string());
            } else if line.starts_with('n') {
                // Network connection - when we see this, we can create the ProcessInfo
                if let (Some(pid), Some(name)) = (current_pid, current_name.clone()) {
                    let path = Self::get_process_path(pid).unwrap_or_else(|_| name.clone());
                    processes.push(ProcessInfo {
                        pid,
                        name: name.clone(),
                        path,
                        command_line: None,
                    });
                }
                current_pid = None;
                current_name = None;
            }
        }

        // Deduplicate by PID
        processes.sort_by_key(|p| p.pid);
        processes.dedup_by_key(|p| p.pid);

        Ok(processes)
    }

    fn is_running(&self) -> bool {
        self.running
    }
}
