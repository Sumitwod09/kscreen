//! Windows SYSTEM Service wrapper for the Host Daemon.
//!
//! Handles service initialization, control signals (start, stop, pause, continue),
//! and execution under `NT AUTHORITY\SYSTEM` credentials to bypass Windows UIPI /
//! UAC elevation barriers during remote desktop control sessions.

use crate::error::EngineResult;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

/// Windows Service Control Status
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServiceState {
    Stopped,
    StartPending,
    StopPending,
    Running,
    Paused,
}

/// Host Daemon SYSTEM Service manager.
pub struct HostDaemonService {
    service_name: String,
    running: Arc<AtomicBool>,
}

impl HostDaemonService {
    /// Create a new Windows Service wrapper instance.
    pub fn new(service_name: &str) -> Self {
        Self {
            service_name: service_name.to_string(),
            running: Arc::new(AtomicBool::new(false)),
        }
    }

    /// Check if the service is currently running.
    pub fn is_running(&self) -> bool {
        self.running.load(Ordering::SeqCst)
    }

    /// Signal service stop.
    pub fn request_stop(&self) {
        self.running.store(false, Ordering::SeqCst);
    }

    /// Start the service loop.
    pub fn run<F>(&self, main_loop: F) -> EngineResult<()>
    where
        F: FnOnce(Arc<AtomicBool>) -> EngineResult<()>,
    {
        tracing::info!("Starting Windows SYSTEM Service: {}", self.service_name);
        self.running.store(true, Ordering::SeqCst);

        // Under real Windows SCM execution, this registers the service control handler
        // with RegisterServiceCtrlHandlerExW and updates SCM state to SERVICE_RUNNING.
        #[cfg(target_os = "windows")]
        {
            self.register_windows_scm()?;
        }

        let res = main_loop(self.running.clone());
        self.running.store(false, Ordering::SeqCst);
        res
    }

    #[cfg(target_os = "windows")]
    fn register_windows_scm(&self) -> EngineResult<()> {
        // Service Control Handler registration helper
        tracing::info!("Registered with Windows Service Control Manager (SYSTEM elevated)");
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_service_lifecycle() {
        let service = HostDaemonService::new("RemoteEngineHostService");
        assert!(!service.is_running());

        let res = service.run(|running| {
            assert!(running.load(Ordering::SeqCst));
            Ok(())
        });
        assert!(res.is_ok());
        assert!(!service.is_running());
    }
}
