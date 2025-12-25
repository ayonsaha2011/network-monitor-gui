use crate::core::packet::{ProcessInfo, Protocol};
use crate::process::base::ProcessMonitorTrait;
use anyhow::{anyhow, Result};
use nix::sys::socket::{SockaddrIn, SockaddrIn6, SockaddrStorage};
use std::fs;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
use std::path::Path;

/// Linux process monitor
pub struct LinuxProcessMonitor {
    running: bool,
}

impl LinuxProcessMonitor {
    pub fn new() -> Self {
        Self { running: false }
    }

    /// Static method to get process for a connection
    pub fn get_process_for_connection_static(
        source_ip: IpAddr,
        source_port: u16,
        dest_ip: IpAddr,
        dest_port: u16,
        protocol: Protocol,
    ) -> Result<ProcessInfo> {
        match protocol {
            Protocol::Tcp => {
                if let (IpAddr::V4(src), IpAddr::V4(dst)) = (source_ip, dest_ip) {
                    if let Ok(pid) = Self::find_tcp4_process(src, source_port, dst, dest_port) {
                        return Self::get_process_info_by_pid(pid);
                    }
                }
                if let (IpAddr::V6(src), IpAddr::V6(dst)) = (source_ip, dest_ip) {
                    if let Ok(pid) = Self::find_tcp6_process(src, source_port, dst, dest_port) {
                        return Self::get_process_info_by_pid(pid);
                    }
                }
            }
            Protocol::Udp => {
                if let (IpAddr::V4(src), IpAddr::V4(_)) = (source_ip, dest_ip) {
                    if let Ok(pid) = Self::find_udp4_process(src, source_port) {
                        return Self::get_process_info_by_pid(pid);
                    }
                }
                if let (IpAddr::V6(src), IpAddr::V6(_)) = (source_ip, dest_ip) {
                    if let Ok(pid) = Self::find_udp6_process(src, source_port) {
                        return Self::get_process_info_by_pid(pid);
                    }
                }
            }
            _ => {}
        }

        Err(anyhow!("Process not found for connection"))
    }

    fn find_tcp4_process(
        src: Ipv4Addr,
        src_port: u16,
        dst: Ipv4Addr,
        dst_port: u16,
    ) -> Result<u32> {
        let content = fs::read_to_string("/proc/net/tcp")?;

        for line in content.lines().skip(1) {
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() < 10 {
                continue;
            }

            // Parse local address:port
            let local_parts: Vec<&str> = parts[1].split(':').collect();
            if local_parts.len() != 2 {
                continue;
            }
            let local_ip = u32::from_str_radix(local_parts[0], 16).unwrap_or(0);
            let local_ip = Ipv4Addr::from(local_ip.to_be());
            let local_port = u16::from_str_radix(local_parts[1], 16).unwrap_or(0);

            // Parse remote address:port
            let remote_parts: Vec<&str> = parts[2].split(':').collect();
            if remote_parts.len() != 2 {
                continue;
            }
            let remote_ip = u32::from_str_radix(remote_parts[0], 16).unwrap_or(0);
            let remote_ip = Ipv4Addr::from(remote_ip.to_be());
            let remote_port = u16::from_str_radix(remote_parts[1], 16).unwrap_or(0);

            // Get inode
            let inode = parts[9].parse::<u32>().unwrap_or(0);

            if local_ip == src && local_port == src_port && remote_ip == dst && remote_port == dst_port {
                // Find process by inode
                if let Ok(pid) = Self::find_pid_by_inode(inode) {
                    return Ok(pid);
                }
            }
        }

        Err(anyhow!("TCP connection not found"))
    }

    fn find_tcp6_process(
        src: Ipv6Addr,
        src_port: u16,
        dst: Ipv6Addr,
        dst_port: u16,
    ) -> Result<u32> {
        let content = fs::read_to_string("/proc/net/tcp6")?;

        for line in content.lines().skip(1) {
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() < 10 {
                continue;
            }

            // Parse local address:port (IPv6 is in a different format)
            let local_parts: Vec<&str> = parts[1].split(':').collect();
            if local_parts.len() != 2 {
                continue;
            }
            let local_ip = Self::parse_ipv6_hex(&local_parts[0])?;
            let local_port = u16::from_str_radix(local_parts[1], 16).unwrap_or(0);

            // Parse remote address:port
            let remote_parts: Vec<&str> = parts[2].split(':').collect();
            if remote_parts.len() != 2 {
                continue;
            }
            let remote_ip = Self::parse_ipv6_hex(&remote_parts[0])?;
            let remote_port = u16::from_str_radix(remote_parts[1], 16).unwrap_or(0);

            // Get inode
            let inode = parts[9].parse::<u32>().unwrap_or(0);

            if local_ip == src && local_port == src_port && remote_ip == dst && remote_port == dst_port {
                if let Ok(pid) = Self::find_pid_by_inode(inode) {
                    return Ok(pid);
                }
            }
        }

        Err(anyhow!("TCP6 connection not found"))
    }

    fn find_udp4_process(src: Ipv4Addr, src_port: u16) -> Result<u32> {
        let content = fs::read_to_string("/proc/net/udp")?;

        for line in content.lines().skip(1) {
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() < 10 {
                continue;
            }

            let local_parts: Vec<&str> = parts[1].split(':').collect();
            if local_parts.len() != 2 {
                continue;
            }
            let local_ip = u32::from_str_radix(local_parts[0], 16).unwrap_or(0);
            let local_ip = Ipv4Addr::from(local_ip.to_be());
            let local_port = u16::from_str_radix(local_parts[1], 16).unwrap_or(0);

            let inode = parts[9].parse::<u32>().unwrap_or(0);

            if local_ip == src && local_port == src_port {
                if let Ok(pid) = Self::find_pid_by_inode(inode) {
                    return Ok(pid);
                }
            }
        }

        Err(anyhow!("UDP connection not found"))
    }

    fn find_udp6_process(src: Ipv6Addr, src_port: u16) -> Result<u32> {
        let content = fs::read_to_string("/proc/net/udp6")?;

        for line in content.lines().skip(1) {
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() < 10 {
                continue;
            }

            let local_parts: Vec<&str> = parts[1].split(':').collect();
            if local_parts.len() != 2 {
                continue;
            }
            let local_ip = Self::parse_ipv6_hex(&local_parts[0])?;
            let local_port = u16::from_str_radix(local_parts[1], 16).unwrap_or(0);

            let inode = parts[9].parse::<u32>().unwrap_or(0);

            if local_ip == src && local_port == src_port {
                if let Ok(pid) = Self::find_pid_by_inode(inode) {
                    return Ok(pid);
                }
            }
        }

        Err(anyhow!("UDP6 connection not found"))
    }

    fn parse_ipv6_hex(hex: &str) -> Result<Ipv6Addr> {
        // IPv6 in /proc/net/tcp6 is stored as 32 hex digits
        let hex = hex.trim_start_matches("0000000000000000FFFF0000");
        let hex = format!("{:0>32}", hex);
        
        let mut octets = [0u8; 16];
        for i in 0..16 {
            let start = i * 2;
            let end = start + 2;
            if end <= hex.len() {
                octets[i] = u8::from_str_radix(&hex[start..end], 16).unwrap_or(0);
            }
        }
        
        Ok(Ipv6Addr::from(octets))
    }

    fn find_pid_by_inode(inode: u32) -> Result<u32> {
        let proc_path = Path::new("/proc");

        for entry in fs::read_dir(proc_path)? {
            let entry = entry?;
            let pid_str = entry.file_name().to_string_lossy().to_string();
            
            if let Ok(pid) = pid_str.parse::<u32>() {
                let fd_path = entry.path().join("fd");
                if let Ok(entries) = fs::read_dir(&fd_path) {
                    for fd_entry in entries {
                        if let Ok(link) = fs::read_link(fd_entry.path().join(fd_entry.file_name())) {
                            let link_str = link.to_string_lossy();
                            if link_str.contains(&format!("socket:[{}]", inode)) {
                                return Ok(pid);
                            }
                        }
                    }
                }
            }
        }

        Err(anyhow!("PID not found for inode {}", inode))
    }

    fn get_process_info_by_pid(pid: u32) -> Result<ProcessInfo> {
        let pid_path = Path::new("/proc").join(pid.to_string());

        // Read comm for process name
        let comm_path = pid_path.join("comm");
        let name = fs::read_to_string(&comm_path)
            .unwrap_or_else(|_| "unknown".to_string())
            .trim()
            .to_string();

        // Read cmdline for full path
        let cmdline_path = pid_path.join("cmdline");
        let path = if let Ok(cmdline) = fs::read_to_string(&cmdline_path) {
            cmdline
                .split('\0')
                .next()
                .unwrap_or(&name)
                .to_string()
        } else {
            name.clone()
        };

        // Read exe for actual executable path
        let exe_path = pid_path.join("exe");
        let exe_path = fs::read_link(&exe_path)
            .ok()
            .and_then(|p| p.to_str().map(|s| s.to_string()))
            .unwrap_or_else(|| path.clone());

        Ok(ProcessInfo::new(pid, name, exe_path))
    }
}

impl ProcessMonitorTrait for LinuxProcessMonitor {
    fn start(&mut self) -> Result<()> {
        self.running = true;
        Ok(())
    }

    fn stop(&mut self) -> Result<()> {
        self.running = false;
        Ok(())
    }

    fn get_process_info(&self, pid: u32) -> Result<ProcessInfo> {
        Self::get_process_info_by_pid(pid)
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
        // Collect all PIDs from /proc
        let mut processes = Vec::new();
        let proc_path = Path::new("/proc");

        if let Ok(entries) = fs::read_dir(proc_path) {
            for entry in entries {
                if let Ok(pid_str) = entry.file_name().to_string_lossy().parse::<u32>() {
                    if let Ok(process) = Self::get_process_info_by_pid(pid_str) {
                        processes.push(process);
                    }
                }
            }
        }

        Ok(processes)
    }

    fn is_running(&self) -> bool {
        self.running
    }
}
