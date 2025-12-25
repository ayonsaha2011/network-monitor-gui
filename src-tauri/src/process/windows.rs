use crate::core::packet::{ProcessInfo, Protocol};
use crate::process::base::ProcessMonitorTrait;
use anyhow::{anyhow, Result};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
use windows::Win32::Foundation::ERROR_INSUFFICIENT_BUFFER;
use windows::Win32::NetworkManagement::IpHelper::{
    GetExtendedTcpTable, GetExtendedUdpTable, MIB_TCP6ROW_OWNER_MODULE,
    MIB_TCP6ROW_OWNER_PID, MIB_TCPTABLE_OWNER_MODULE, MIB_TCPTABLE_OWNER_PID,
    MIB_UDPTABLE_OWNER_MODULE, MIB_UDPTABLE_OWNER_PID, TCP_TABLE_OWNER_MODULE_ALL,
    TCP_TABLE_OWNER_PID_ALL, UDP_TABLE_OWNER_MODULE_ALL, UDP_TABLE_OWNER_PID_ALL,
};
use windows::Win32::System::ProcessStatus::{
    GetModuleFileNameExW, GetProcessImageFileNameW, K32GetModuleBaseNameW,
};
use windows::Win32::System::Threading::{OpenProcess, PROCESS_QUERY_INFORMATION, PROCESS_VM_READ};

/// Windows process monitor
pub struct WindowsProcessMonitor {
    running: bool,
}

impl WindowsProcessMonitor {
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
                // Try IPv4 first
                if let (IpAddr::V4(src), IpAddr::V4(dst)) = (source_ip, dest_ip) {
                    if let Ok(pid) = Self::find_tcp4_process(src, source_port, dst, dest_port) {
                        return Self::get_process_info_by_pid(pid);
                    }
                }
                // Try IPv6
                if let (IpAddr::V6(src), IpAddr::V6(dst)) = (source_ip, dest_ip) {
                    if let Ok(pid) = Self::find_tcp6_process(src, source_port, dst, dest_port) {
                        return Self::get_process_info_by_pid(pid);
                    }
                }
            }
            Protocol::Udp => {
                // Try IPv4 first
                if let (IpAddr::V4(src), IpAddr::V4(_)) = (source_ip, dest_ip) {
                    if let Ok(pid) = Self::find_udp4_process(src, source_port) {
                        return Self::get_process_info_by_pid(pid);
                    }
                }
                // Try IPv6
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
        let mut size = 0;
        unsafe {
            // First call to get required buffer size
            let result = GetExtendedTcpTable(
                None,
                &mut size,
                false,
                windows::Win32::NetworkManagement::IpHelper::AF_INET,
                TCP_TABLE_OWNER_PID_ALL,
                0,
            );

            if result != ERROR_INSUFFICIENT_BUFFER.0 {
                return Err(anyhow!("Failed to get TCP table size"));
            }

            // Allocate buffer
            let mut buffer = vec![0u8; size as usize];

            // Second call to get actual data
            let result = GetExtendedTcpTable(
                Some(buffer.as_mut_ptr() as *mut _),
                &mut size,
                false,
                windows::Win32::NetworkManagement::IpHelper::AF_INET,
                TCP_TABLE_OWNER_PID_ALL,
                0,
            );

            if result != 0 {
                return Err(anyhow!("Failed to get TCP table"));
            }

            // Parse the table
            let table = &*(buffer.as_ptr() as *const MIB_TCPTABLE_OWNER_PID);
            let entries = std::slice::from_raw_parts(
                &table.table as *const _ as *const MIB_TCP6ROW_OWNER_PID,
                table.dwNumEntries as usize,
            );

            for entry in entries {
                let entry_src = Ipv4Addr::from(u32::from_be(entry.dwLocalAddr));
                let entry_src_port = u16::from_be(entry.dwLocalPort as u16);
                let entry_dst = Ipv4Addr::from(u32::from_be(entry.dwRemoteAddr));
                let entry_dst_port = u16::from_be(entry.dwRemotePort as u16);

                if entry_src == src
                    && entry_src_port == src_port
                    && entry_dst == dst
                    && entry_dst_port == dst_port
                {
                    return Ok(entry.dwOwningPid);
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
        let mut size = 0;
        unsafe {
            let result = GetExtendedTcpTable(
                None,
                &mut size,
                false,
                windows::Win32::NetworkManagement::IpHelper::AF_INET6,
                TCP_TABLE_OWNER_PID_ALL,
                0,
            );

            if result != ERROR_INSUFFICIENT_BUFFER.0 {
                return Err(anyhow!("Failed to get TCP6 table size"));
            }

            let mut buffer = vec![0u8; size as usize];

            let result = GetExtendedTcpTable(
                Some(buffer.as_mut_ptr() as *mut _),
                &mut size,
                false,
                windows::Win32::NetworkManagement::IpHelper::AF_INET6,
                TCP_TABLE_OWNER_PID_ALL,
                0,
            );

            if result != 0 {
                return Err(anyhow!("Failed to get TCP6 table"));
            }

            let table = &*(buffer.as_ptr() as *const MIB_TCPTABLE_OWNER_PID);
            let entries = std::slice::from_raw_parts(
                &table.table as *const _ as *const MIB_TCP6ROW_OWNER_PID,
                table.dwNumEntries as usize,
            );

            for entry in entries {
                let entry_src = Ipv6Addr::from(entry.ucLocalAddr);
                let entry_src_port = u16::from_be(entry.dwLocalPort as u16);
                let entry_dst = Ipv6Addr::from(entry.ucRemoteAddr);
                let entry_dst_port = u16::from_be(entry.dwRemotePort as u16);

                if entry_src == src
                    && entry_src_port == src_port
                    && entry_dst == dst
                    && entry_dst_port == dst_port
                {
                    return Ok(entry.dwOwningPid);
                }
            }
        }

        Err(anyhow!("TCP6 connection not found"))
    }

    fn find_udp4_process(src: Ipv4Addr, src_port: u16) -> Result<u32> {
        let mut size = 0;
        unsafe {
            let result = GetExtendedUdpTable(
                None,
                &mut size,
                false,
                windows::Win32::NetworkManagement::IpHelper::AF_INET,
                UDP_TABLE_OWNER_PID_ALL,
                0,
            );

            if result != ERROR_INSUFFICIENT_BUFFER.0 {
                return Err(anyhow!("Failed to get UDP table size"));
            }

            let mut buffer = vec![0u8; size as usize];

            let result = GetExtendedUdpTable(
                Some(buffer.as_mut_ptr() as *mut _),
                &mut size,
                false,
                windows::Win32::NetworkManagement::IpHelper::AF_INET,
                UDP_TABLE_OWNER_PID_ALL,
                0,
            );

            if result != 0 {
                return Err(anyhow!("Failed to get UDP table"));
            }

            let table = &*(buffer.as_ptr() as *const MIB_UDPTABLE_OWNER_PID);
            let entries = std::slice::from_raw_parts(
                &table.table as *const _ as *const MIB_TCP6ROW_OWNER_PID,
                table.dwNumEntries as usize,
            );

            for entry in entries {
                let entry_src = Ipv4Addr::from(u32::from_be(entry.dwLocalAddr));
                let entry_src_port = u16::from_be(entry.dwLocalPort as u16);

                if entry_src == src && entry_src_port == src_port {
                    return Ok(entry.dwOwningPid);
                }
            }
        }

        Err(anyhow!("UDP connection not found"))
    }

    fn find_udp6_process(src: Ipv6Addr, src_port: u16) -> Result<u32> {
        let mut size = 0;
        unsafe {
            let result = GetExtendedUdpTable(
                None,
                &mut size,
                false,
                windows::Win32::NetworkManagement::IpHelper::AF_INET6,
                UDP_TABLE_OWNER_PID_ALL,
                0,
            );

            if result != ERROR_INSUFFICIENT_BUFFER.0 {
                return Err(anyhow!("Failed to get UDP6 table size"));
            }

            let mut buffer = vec![0u8; size as usize];

            let result = GetExtendedUdpTable(
                Some(buffer.as_mut_ptr() as *mut _),
                &mut size,
                false,
                windows::Win32::NetworkManagement::IpHelper::AF_INET6,
                UDP_TABLE_OWNER_PID_ALL,
                0,
            );

            if result != 0 {
                return Err(anyhow!("Failed to get UDP6 table"));
            }

            let table = &*(buffer.as_ptr() as *const MIB_UDPTABLE_OWNER_PID);
            let entries = std::slice::from_raw_parts(
                &table.table as *const _ as *const MIB_TCP6ROW_OWNER_PID,
                table.dwNumEntries as usize,
            );

            for entry in entries {
                let entry_src = Ipv6Addr::from(entry.ucLocalAddr);
                let entry_src_port = u16::from_be(entry.dwLocalPort as u16);

                if entry_src == src && entry_src_port == src_port {
                    return Ok(entry.dwOwningPid);
                }
            }
        }

        Err(anyhow!("UDP6 connection not found"))
    }

    fn get_process_info_by_pid(pid: u32) -> Result<ProcessInfo> {
        unsafe {
            let handle = OpenProcess(PROCESS_QUERY_INFORMATION | PROCESS_VM_READ, false, pid)?;

            // Get process name
            let mut name_buffer = [0u16; 260];
            let len = K32GetModuleBaseNameW(handle, None, &mut name_buffer);
            let name = String::from_utf16_lossy(&name_buffer[..len as usize]);

            // Get process path
            let mut path_buffer = [0u16; 260];
            let len = GetModuleFileNameExW(handle, None, &mut path_buffer);
            let path = String::from_utf16_lossy(&path_buffer[..len as usize]);

            Ok(ProcessInfo::new(pid, name, path))
        }
    }
}

impl ProcessMonitorTrait for WindowsProcessMonitor {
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
        // This would require iterating through all TCP/UDP connections
        // and collecting unique PIDs
        Ok(Vec::new())
    }

    fn is_running(&self) -> bool {
        self.running
    }
}
