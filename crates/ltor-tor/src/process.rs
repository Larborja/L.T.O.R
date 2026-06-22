use ltor_core::LtorResult;

use crate::{SocksProxyConfig, TorBootstrapStatus};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TorLaunchMode {
    SystemDaemon,
    AppManaged,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorProcessConfig {
    pub launch_mode: TorLaunchMode,
    pub tor_binary: Option<String>,
    pub torrc_path: Option<String>,
    pub socks_proxy: SocksProxyConfig,
}

impl TorProcessConfig {
    pub fn system_default() -> Self {
        Self {
            launch_mode: TorLaunchMode::SystemDaemon,
            tor_binary: None,
            torrc_path: None,
            socks_proxy: SocksProxyConfig::default(),
        }
    }

    pub fn app_managed(tor_binary: impl Into<String>, torrc_path: impl Into<String>) -> Self {
        Self {
            launch_mode: TorLaunchMode::AppManaged,
            tor_binary: Some(tor_binary.into()),
            torrc_path: Some(torrc_path.into()),
            socks_proxy: SocksProxyConfig::default(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct TorProcessManager {
    config: TorProcessConfig,
    status: TorBootstrapStatus,
}

impl TorProcessManager {
    pub fn new(config: TorProcessConfig) -> Self {
        Self {
            config,
            status: TorBootstrapStatus::NotStarted,
        }
    }

    pub fn config(&self) -> &TorProcessConfig {
        &self.config
    }

    pub fn status(&self) -> &TorBootstrapStatus {
        &self.status
    }

    pub fn start_placeholder(&mut self) -> LtorResult<TorBootstrapStatus> {
        self.config.socks_proxy.validate_loopback()?;

        // Placeholder only: this must not spawn Tor until process supervision,
        // bootstrap parsing, and shutdown cleanup are implemented.
        self.status = TorBootstrapStatus::Starting;
        Ok(self.status.clone())
    }

    pub fn mark_ready_for_tests(&mut self) {
        self.status = TorBootstrapStatus::Ready;
    }

    pub fn stop_placeholder(&mut self) {
        self.status = TorBootstrapStatus::NotStarted;
    }
}
