use crate::{
    SocksProxyConfig, TorBootstrapStatus, TorLaunchMode, TorProcessConfig, TorRuntimeState,
};

/// High-level Tor lifecycle state exposed to the shell and UI.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TorStatusKind {
    NotConfigured,
    Stopped,
    Starting,
    Bootstrapping,
    Ready,
    Failed,
    Stopping,
}

impl TorStatusKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::NotConfigured => "not_configured",
            Self::Stopped => "stopped",
            Self::Starting => "starting",
            Self::Bootstrapping => "bootstrapping",
            Self::Ready => "ready",
            Self::Failed => "failed",
            Self::Stopping => "stopping",
        }
    }

    pub fn display_label(&self) -> &'static str {
        match self {
            Self::NotConfigured => "Not configured",
            Self::Stopped => "Stopped",
            Self::Starting => "Starting",
            Self::Bootstrapping => "Bootstrapping",
            Self::Ready => "Ready",
            Self::Failed => "Failed",
            Self::Stopping => "Stopping",
        }
    }
}

/// Bootstrap progress placeholder for Tor control-port integration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorBootstrapProgress {
    pub percent: u8,
    pub phase: String,
    pub safe_message: String,
}

impl TorBootstrapProgress {
    pub fn placeholder(percent: u8, phase: impl Into<String>) -> Self {
        let phase = phase.into();
        Self {
            percent,
            phase: phase.clone(),
            safe_message: sanitize_user_message(&format!(
                "Tor bootstrap in progress ({percent}%): {phase}"
            )),
        }
    }

    pub fn idle() -> Self {
        Self {
            percent: 0,
            phase: "idle".to_string(),
            safe_message: "Tor has not started bootstrapping yet.".to_string(),
        }
    }
}

/// User-facing Tor status message with path and secret redaction.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorStatusMessage {
    message: String,
}

impl TorStatusMessage {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: sanitize_user_message(&message.into()),
        }
    }

    pub fn as_str(&self) -> &str {
        &self.message
    }

    pub fn does_not_claim_guaranteed_anonymity(&self) -> bool {
        let lower = self.message.to_ascii_lowercase();
        !lower.contains("guaranteed anonymous")
            && !lower.contains("untraceable")
            && !lower.contains("guarantee anonymity")
    }
}

/// Safe Tor status error surfaced to the shell and UI.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorStatusError {
    pub code: String,
    pub user_safe_message: String,
}

impl TorStatusError {
    pub fn new(code: impl Into<String>, user_safe_message: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            user_safe_message: sanitize_user_message(&user_safe_message.into()),
        }
    }

    pub fn from_reason(code: impl Into<String>, reason: impl Into<String>) -> Self {
        Self::new(code, sanitize_user_message(&reason.into()))
    }
}

/// Unified Tor runtime status for native bridge and UI consumers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorStatus {
    pub kind: TorStatusKind,
    pub bootstrap: TorBootstrapProgress,
    pub message: TorStatusMessage,
    pub error: Option<TorStatusError>,
    pub socks_proxy: SocksProxyConfig,
    pub tor_required: bool,
    pub clearnet_fallback_allowed: bool,
}

impl TorStatus {
    pub fn default_placeholder() -> Self {
        Self {
            kind: TorStatusKind::NotConfigured,
            bootstrap: TorBootstrapProgress::idle(),
            message: TorStatusMessage::new(
                "Tor is not configured yet. Browsing remains locked until Tor is ready.",
            ),
            error: None,
            socks_proxy: SocksProxyConfig::default(),
            tor_required: true,
            clearnet_fallback_allowed: false,
        }
    }

    pub fn from_process_manager(
        runtime_state: &TorRuntimeState,
        bootstrap_status: &TorBootstrapStatus,
        config: &TorProcessConfig,
        tor_required: bool,
        clearnet_fallback_allowed: bool,
    ) -> Self {
        let socks_proxy = config.socks_proxy.clone();
        let (kind, bootstrap, message, error) = if is_not_configured(config, runtime_state) {
            (
                TorStatusKind::NotConfigured,
                TorBootstrapProgress::idle(),
                TorStatusMessage::new(
                    "Tor is not configured yet. Browsing remains locked until Tor is ready.",
                ),
                None,
            )
        } else {
            map_runtime_state(runtime_state, bootstrap_status)
        };

        Self {
            kind,
            bootstrap,
            message,
            error,
            socks_proxy,
            tor_required,
            clearnet_fallback_allowed,
        }
    }

    pub fn can_browse(&self) -> bool {
        if !self.tor_required {
            return true;
        }

        if self.clearnet_fallback_allowed {
            return true;
        }

        self.kind == TorStatusKind::Ready
    }

    pub fn user_safe_message(&self) -> &str {
        if let Some(error) = &self.error {
            return &error.user_safe_message;
        }

        self.message.as_str()
    }

    pub fn error_message(&self) -> Option<&str> {
        self.error
            .as_ref()
            .map(|error| error.user_safe_message.as_str())
    }
}

fn is_not_configured(config: &TorProcessConfig, runtime_state: &TorRuntimeState) -> bool {
    if !matches!(runtime_state, TorRuntimeState::NotStarted) {
        return false;
    }

    match config.launch_mode {
        TorLaunchMode::SystemDaemon => false,
        TorLaunchMode::AppManaged => config
            .tor_binary_path
            .as_ref()
            .map(|path| path.trim().is_empty())
            .unwrap_or(true),
    }
}

fn map_runtime_state(
    runtime_state: &TorRuntimeState,
    bootstrap_status: &TorBootstrapStatus,
) -> (
    TorStatusKind,
    TorBootstrapProgress,
    TorStatusMessage,
    Option<TorStatusError>,
) {
    match runtime_state {
        TorRuntimeState::NotStarted => (
            TorStatusKind::Stopped,
            TorBootstrapProgress::idle(),
            TorStatusMessage::new("Tor is stopped. Browsing remains locked until Tor is ready."),
            None,
        ),
        TorRuntimeState::Starting => (
            TorStatusKind::Starting,
            TorBootstrapProgress::placeholder(0, "starting"),
            TorStatusMessage::new("Tor is starting. Browsing remains locked until Tor is ready."),
            None,
        ),
        TorRuntimeState::WaitingForBootstrap => match bootstrap_status {
            TorBootstrapStatus::Bootstrapping { progress, summary } => (
                TorStatusKind::Bootstrapping,
                TorBootstrapProgress::placeholder(*progress, summary),
                TorStatusMessage::new(format!(
                    "Tor is bootstrapping ({progress}%). Browsing remains locked until Tor is ready."
                )),
                None,
            ),
            _ => (
                TorStatusKind::Bootstrapping,
                TorBootstrapProgress::placeholder(0, "waiting_for_bootstrap"),
                TorStatusMessage::new(
                    "Tor is bootstrapping. Browsing remains locked until Tor is ready.",
                ),
                None,
            ),
        },
        TorRuntimeState::Ready => (
            TorStatusKind::Ready,
            TorBootstrapProgress {
                percent: 100,
                phase: "ready".to_string(),
                safe_message: "Tor is ready for browsing through the configured SOCKS proxy."
                    .to_string(),
            },
            TorStatusMessage::new(
                "Tor is ready. Browsing may proceed once CEF proxy enforcement is implemented.",
            ),
            None,
        ),
        TorRuntimeState::Stopping => (
            TorStatusKind::Stopping,
            TorBootstrapProgress::idle(),
            TorStatusMessage::new("Tor is stopping. Browsing is locked."),
            None,
        ),
        TorRuntimeState::Stopped => (
            TorStatusKind::Stopped,
            TorBootstrapProgress::idle(),
            TorStatusMessage::new("Tor is stopped. Browsing remains locked until Tor is ready."),
            None,
        ),
        TorRuntimeState::Failed { reason } => {
            let error = TorStatusError::from_reason("tor_runtime_failed", reason);
            (
                TorStatusKind::Failed,
                TorBootstrapProgress::idle(),
                TorStatusMessage::new(error.user_safe_message.clone()),
                Some(error),
            )
        }
    }
}

/// Redacts absolute paths and common secret markers from user-facing strings.
pub fn sanitize_user_message(input: &str) -> String {
    let mut output = String::with_capacity(input.len());
    let mut index = 0;
    let bytes = input.as_bytes();

    while index < bytes.len() {
        if bytes[index] == b'/' || bytes[index] == b'\\' {
            output.push_str("[path]");
            while index < bytes.len()
                && (bytes[index] == b'/'
                    || bytes[index] == b'\\'
                    || bytes[index].is_ascii_alphanumeric()
                    || bytes[index] == b'.'
                    || bytes[index] == b'_'
                    || bytes[index] == b'-')
            {
                index += 1;
            }
            continue;
        }

        if input[index..].starts_with("password=") || input[index..].starts_with("token=") {
            output.push_str("[redacted]");
            while index < bytes.len() && bytes[index] != b' ' {
                index += 1;
            }
            continue;
        }

        output.push(input[index..].chars().next().unwrap());
        index += input[index..].chars().next().unwrap().len_utf8();
    }

    output
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{TorLaunchMode, TorProcessConfig, TorProcessManager};

    #[test]
    fn default_placeholder_is_not_configured_and_blocks_browsing() {
        let status = TorStatus::default_placeholder();

        assert_eq!(status.kind, TorStatusKind::NotConfigured);
        assert!(!status.can_browse());
        assert!(status.error.is_none());
    }

    #[test]
    fn can_browse_false_before_ready_under_default_policy() {
        for kind in [
            TorStatusKind::NotConfigured,
            TorStatusKind::Stopped,
            TorStatusKind::Starting,
            TorStatusKind::Bootstrapping,
            TorStatusKind::Failed,
            TorStatusKind::Stopping,
        ] {
            let kind_debug = format!("{kind:?}");
            let status = TorStatus {
                kind,
                bootstrap: TorBootstrapProgress::idle(),
                message: TorStatusMessage::new("placeholder"),
                error: None,
                socks_proxy: SocksProxyConfig::default(),
                tor_required: true,
                clearnet_fallback_allowed: false,
            };

            assert!(
                !status.can_browse(),
                "expected browsing blocked for {kind_debug}"
            );
        }
    }

    #[test]
    fn can_browse_true_only_when_ready_under_default_policy() {
        let status = TorStatus {
            kind: TorStatusKind::Ready,
            bootstrap: TorBootstrapProgress::placeholder(100, "ready"),
            message: TorStatusMessage::new("Tor is ready."),
            error: None,
            socks_proxy: SocksProxyConfig::default(),
            tor_required: true,
            clearnet_fallback_allowed: false,
        };

        assert!(status.can_browse());
    }

    #[test]
    fn failed_status_exposes_safe_error_message() {
        let mut manager = TorProcessManager::new(TorProcessConfig::system_default());
        let _ = manager.start();

        let status = TorStatus::from_process_manager(
            manager.status(),
            manager.bootstrap_status(),
            manager.config(),
            true,
            false,
        );

        assert_eq!(status.kind, TorStatusKind::Failed);
        assert!(!status.can_browse());
        assert!(status.error.is_some());
        let message = status.user_safe_message();
        assert!(!message.contains('/'));
        assert!(status.message.does_not_claim_guaranteed_anonymity());
    }

    #[test]
    fn sanitize_user_message_redacts_absolute_paths() {
        let sanitized = sanitize_user_message(
            "startup failed for /Users/example/.tor/data because password=secret",
        );

        assert!(!sanitized.contains("/Users"));
        assert!(sanitized.contains("[path]"));
        assert!(sanitized.contains("[redacted]"));
    }

    #[test]
    fn status_messages_do_not_claim_guaranteed_anonymity() {
        let status = TorStatus::default_placeholder();
        assert!(status.message.does_not_claim_guaranteed_anonymity());

        let ready = TorStatus::from_process_manager(
            &TorRuntimeState::Ready,
            &TorBootstrapStatus::Ready,
            &TorProcessConfig::system_default(),
            true,
            false,
        );
        assert!(ready.message.does_not_claim_guaranteed_anonymity());
    }

    #[test]
    fn manager_maps_to_stopped_by_default() {
        let manager = TorProcessManager::new(TorProcessConfig::system_default());
        let status = TorStatus::from_process_manager(
            manager.status(),
            manager.bootstrap_status(),
            manager.config(),
            true,
            false,
        );

        assert_eq!(status.kind, TorStatusKind::Stopped);
        assert!(!status.can_browse());
    }

    #[test]
    fn app_managed_without_binary_maps_to_not_configured() {
        let config = TorProcessConfig::app_managed_without_binary("configs/tor/torrc");
        let status = TorStatus::from_process_manager(
            &TorRuntimeState::NotStarted,
            &TorBootstrapStatus::NotStarted,
            &config,
            true,
            false,
        );

        assert_eq!(status.kind, TorStatusKind::NotConfigured);
        assert!(!status.can_browse());
    }
}
