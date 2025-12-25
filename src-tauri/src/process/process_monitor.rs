use crate::core::packet::{ProcessInfo, Protocol};
use crate::process::base::ProcessMonitorTrait;
use anyhow::Result;
use std::net::IpAddr;

#[cfg(windows)]
use crate::process::windows::WindowsProcessMonitor;

#[cfg(target_os = "macos")]
use crate::process::macos::MacOSProcessMonitor;

#[cfg(target_os = "linux")]
use crate::process::linux::LinuxProcessMonitor;

/// Process monitor that uses platform-specific implementation
pub struct ProcessMonitor {
    #[cfg(windows)]
    inner: WindowsProcessMonitor,

    #[cfg(target_os = "macos")]
    inner: MacOSProcessMonitor,

    #[cfg(target_os = "linux")]
    inner: LinuxProcessMonitor,

    #[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
    inner: DummyProcessMonitor,
}

impl ProcessMonitor {
    pub fn new() -> Self {
        #[cfg(windows)]
        {
            Self {
                inner: WindowsProcessMonitor::new(),
            }
        }

        #[cfg(target_os = "macos")]
        {
            Self {
                inner: MacOSProcessMonitor::new(),
            }
        }

        #[cfg(target_os = "linux")]
        {
            Self {
                inner: LinuxProcessMonitor::new(),
            }
        }

        #[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
        {
            Self {
                inner: DummyProcessMonitor::new(),
            }
        }
    }

    /// Static method to get process for a connection
    pub fn get_process_for_connection(
        source_ip: IpAddr,
        source_port: u16,
        dest_ip: IpAddr,
        dest_port: u16,
        protocol: Protocol,
    ) -> Result<ProcessInfo> {
        #[cfg(windows)]
        {
            WindowsProcessMonitor::get_process_for_connection_static(
                source_ip, source_port, dest_ip, dest_port, protocol,
            )
        }

        #[cfg(target_os = "macos")]
        {
            MacOSProcessMonitor::get_process_for_connection_static(
                source_ip, source_port, dest_ip, dest_port, protocol,
            )
        }

        #[cfg(target_os = "linux")]
        {
            LinuxProcessMonitor::get_process_for_connection_static(
                source_ip, source_port, dest_ip, dest_port, protocol,
            )
        }

        #[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
        {
            Err(anyhow::anyhow!("Unsupported platform"))
        }
    }
}

impl ProcessMonitorTrait for ProcessMonitor {
    fn start(&mut self) -> Result<()> {
        self.inner.start()
    }

    fn stop(&mut self) -> Result<()> {
        self.inner.stop()
    }

    fn get_process_info(&self, pid: u32) -> Result<ProcessInfo> {
        self.inner.get_process_info(pid)
    }

    fn get_process_for_connection(
        &self,
        source_ip: IpAddr,
        source_port: u16,
        dest_ip: IpAddr,
        dest_port: u16,
        protocol: Protocol,
    ) -> Result<ProcessInfo> {
        self.inner
            .get_process_for_connection(source_ip, source_port, dest_ip, dest_port, protocol)
    }

    fn get_active_processes(&self) -> Result<Vec<ProcessInfo>> {
        self.inner.get_active_processes()
    }

    fn is_running(&self) -> bool {
        self.inner.is_running()
    }
}

/// Dummy process monitor for unsupported platforms
#[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
pub struct DummyProcessMonitor;

#[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
impl DummyProcessMonitor {
    pub fn new() -> Self {
        Self
    }
}

#[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
impl ProcessMonitorTrait for DummyProcessMonitor {
    fn start(&mut self) -> Result<()> {
        Ok(())
    }

    fn stop(&mut self) -> Result<()> {
        Ok(())
    }

    fn get_process_info(&self, _pid: u32) -> Result<ProcessInfo> {
        Err(anyhow::anyhow!("Not supported on this platform"))
    }

    fn get_process_for_connection(
        &self,
        _source_ip: IpAddr,
        _source_port: u16,
        _dest_ip: IpAddr,
        _dest_port: u16,
        _protocol: Protocol,
    ) -> Result<ProcessInfo> {
        Err(anyhow::anyhow!("Not supported on this platform"))
    }

    fn get_active_processes(&self) -> Result<Vec<ProcessInfo>> {
        Ok(Vec::new())
    }

    fn is_running(&self) -> bool {
        false
    }
}
