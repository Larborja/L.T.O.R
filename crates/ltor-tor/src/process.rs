use crate::{
    NewCircuitRequest, NewCircuitResult, SocksProxyConfig, TorBootstrapStatus, TorError,
    TorResult, TorStatus, TorStatusKind,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TorLaunchMode {
    SystemDaemon,
    AppManaged,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorProcessConfig {
    pub launch_mode: TorLaunchMode,
    pub tor_binary_path: Option<String>,
    pub torrc_path: Option<String>,
    pub socks_proxy: SocksProxyConfig,
}

impl TorProcessConfig {
    pub fn system_default() -> Self {
        Self {
            launch_mode: TorLaunchMode::SystemDaemon,
            tor_binary_path: None,
            torrc_path: None,
            socks_proxy: SocksProxyConfig::default(),
        }
    }

    pub fn app_managed(tor_binary: impl Into<String>, torrc_path: impl Into<String>) -> Self {
        Self {
            launch_mode: TorLaunchMode::AppManaged,
            tor_binary_path: Some(tor_binary.into()),
            torrc_path: Some(torrc_path.into()),
            socks_proxy: SocksProxyConfig::default(),
        }
    }

    pub fn app_managed_without_binary(torrc_path: impl Into<String>) -> Self {
        Self {
            launch_mode: TorLaunchMode::AppManaged,
            tor_binary_path: None,
            torrc_path: Some(torrc_path.into()),
            socks_proxy: SocksProxyConfig::default(),
        }
    }

    pub fn validate_for_start(&self) -> TorResult<()> {
        self.socks_proxy.validate_loopback()?;

        if self.launch_mode == TorLaunchMode::AppManaged
            && self
                .tor_binary_path
                .as_ref()
                .map(|path| path.trim().is_empty())
                .unwrap_or(true)
        {
            return Err(TorError::MissingBinaryPath);
        }

        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TorRuntimeState {
    NotStarted,
    Starting,
    WaitingForBootstrap,
    Ready,
    Stopping,
    Stopped,
    Failed { reason: String },
}

#[derive(Debug, Clone)]
pub struct TorProcessManager {
    config: TorProcessConfig,
    runtime_state: TorRuntimeState,
    bootstrap_status: TorBootstrapStatus,
}

impl TorProcessManager {
    pub fn new(config: TorProcessConfig) -> Self {
        Self {
            config,
            runtime_state: TorRuntimeState::NotStarted,
            bootstrap_status: TorBootstrapStatus::NotStarted,
        }
    }

    pub fn config(&self) -> &TorProcessConfig {
        &self.config
    }

    pub fn status(&self) -> &TorRuntimeState {
        &self.runtime_state
    }

    pub fn bootstrap_status(&self) -> &TorBootstrapStatus {
        &self.bootstrap_status
    }

    pub fn socks_proxy_addr(&self) -> String {
        self.config.socks_proxy.endpoint()
    }

    pub fn start(&mut self) -> TorResult<()> {
        if let Err(error) = self.config.validate_for_start() {
            self.mark_failed(error.to_string());
            return Err(error);
        }

        self.runtime_state = TorRuntimeState::Starting;
        self.bootstrap_status = TorBootstrapStatus::Starting;

        // Placeholder only: this must not spawn Tor until process supervision,
        // bootstrap parsing, and shutdown cleanup are implemented.
        let error = TorError::StartNotImplemented(match self.config.launch_mode {
            TorLaunchMode::SystemDaemon => {
                "probing an existing system Tor daemon is not wired yet".to_string()
            }
            TorLaunchMode::AppManaged => {
                "spawning and supervising an app-managed Tor process is not wired yet".to_string()
            }
        });
        self.mark_failed(error.to_string());
        Err(error)
    }

    pub fn stop(&mut self) -> TorResult<()> {
        self.runtime_state = TorRuntimeState::Stopping;
        self.bootstrap_status = TorBootstrapStatus::NotStarted;
        self.runtime_state = TorRuntimeState::Stopped;
        Ok(())
    }

    pub fn mark_ready_for_tests(&mut self) {
        self.runtime_state = TorRuntimeState::Ready;
        self.bootstrap_status = TorBootstrapStatus::Ready;
    }

    pub fn tor_status(
        &self,
        tor_required: bool,
        clearnet_fallback_allowed: bool,
    ) -> TorStatus {
        TorStatus::from_process_manager(
            &self.runtime_state,
            &self.bootstrap_status,
            &self.config,
            tor_required,
            clearnet_fallback_allowed,
        )
    }

    pub fn is_configured(&self) -> bool {
        match self.config.launch_mode {
            TorLaunchMode::SystemDaemon => true,
            TorLaunchMode::AppManaged => self
                .config
                .tor_binary_path
                .as_ref()
                .map(|path| !path.trim().is_empty())
                .unwrap_or(false),
        }
    }

    pub fn request_new_circuit_placeholder(
        &self,
        request: NewCircuitRequest,
    ) -> NewCircuitResult {
        let _ = request;
        NewCircuitResult::placeholder_not_implemented()
    }

    pub fn status_kind(&self) -> TorStatusKind {
        if !self.is_configured() && matches!(self.runtime_state, TorRuntimeState::NotStarted) {
            return TorStatusKind::NotConfigured;
        }

        self.tor_status(true, false).kind
    }

    fn mark_failed(&mut self, reason: String) {
        self.runtime_state = TorRuntimeState::Failed {
            reason: reason.clone(),
        };
        self.bootstrap_status = TorBootstrapStatus::failed(reason);
    }
}
