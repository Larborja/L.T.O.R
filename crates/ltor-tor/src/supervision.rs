//! Tor runtime supervision plan — lifecycle states, browsing gates, and scaffold diagnostics.
//!
//! Planning and documentation only. Does **not** spawn Tor, open network sockets, or
//! claim that Tor browsing is active.

use ltor_core::{
    DEFAULT_BROWSING_LOCKED_UNTIL_TOR_READY, DEFAULT_CLEARNET_FALLBACK_ALLOWED,
    DEFAULT_TOR_BINARY_BUNDLED, DEFAULT_TOR_BOOTSTRAP_VERIFIED,
    DEFAULT_TOR_LAUNCH_IN_NORMAL_VALIDATION, DEFAULT_TOR_SUPERVISION_MODE,
};

use crate::{
    detect_passive_tor_configuration, resolve_passive_bootstrap_readiness,
    safe_tor_binary_path_label, tor_runtime_tests_enabled, TorBootstrapReadinessDiagnostics,
    TorDetectionDiagnostics, TorProcessConfig, TorProcessManager, TorRuntimeEnvConfig,
    TorRuntimeState, TorStatus, TorStatusKind,
};

/// Tor supervision lifecycle state for future process management.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorSupervisionState {
    NotConfigured,
    TorBinaryMissing,
    TorConfigDetected,
    LaunchDeferred,
    Launching,
    BootstrapInProgress,
    BootstrapComplete,
    Failed,
    Stopped,
}

impl TorSupervisionState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::NotConfigured => "not_configured",
            Self::TorBinaryMissing => "tor_binary_missing",
            Self::TorConfigDetected => "tor_config_detected",
            Self::LaunchDeferred => "launch_deferred",
            Self::Launching => "launching",
            Self::BootstrapInProgress => "bootstrap_in_progress",
            Self::BootstrapComplete => "bootstrap_complete",
            Self::Failed => "failed",
            Self::Stopped => "stopped",
        }
    }

    pub fn display_label(self) -> &'static str {
        match self {
            Self::NotConfigured => "Not configured",
            Self::TorBinaryMissing => "Tor binary missing",
            Self::TorConfigDetected => "Tor config detected",
            Self::LaunchDeferred => "Launch deferred",
            Self::Launching => "Launching",
            Self::BootstrapInProgress => "Bootstrap in progress",
            Self::BootstrapComplete => "Bootstrap complete",
            Self::Failed => "Failed",
            Self::Stopped => "Stopped",
        }
    }

    /// Browsing gate for this supervision state under default L.T.O.R policy.
    pub fn browsing_gate(self) -> TorBrowsingGateDecision {
        match self {
            Self::BootstrapComplete => TorBrowsingGateDecision {
                browsing_locked: false,
                external_browsing_allowed: false,
                clearnet_fallback_allowed: false,
                reason_code: "tor_bootstrap_complete_cef_proxy_pending",
                user_safe_message:
                    "Tor bootstrap is complete in planning only; CEF proxy enforcement is not wired yet.",
            },
            Self::Failed => TorBrowsingGateDecision {
                browsing_locked: true,
                external_browsing_allowed: false,
                clearnet_fallback_allowed: false,
                reason_code: "tor_supervision_failed",
                user_safe_message:
                    "Tor supervision failed. Browsing remains locked. No clearnet fallback.",
            },
            _ => TorBrowsingGateDecision {
                browsing_locked: true,
                external_browsing_allowed: false,
                clearnet_fallback_allowed: false,
                reason_code: "tor_not_ready",
                user_safe_message:
                    "Browsing remains locked until Tor is verified ready. External browsing is disabled.",
            },
        }
    }

    pub fn allows_external_browsing(self) -> bool {
        self.browsing_gate().external_browsing_allowed
    }

    pub fn browsing_locked(self) -> bool {
        self.browsing_gate().browsing_locked
    }
}

/// Browsing gate decision derived from Tor supervision state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorBrowsingGateDecision {
    pub browsing_locked: bool,
    pub external_browsing_allowed: bool,
    pub clearnet_fallback_allowed: bool,
    pub reason_code: &'static str,
    pub user_safe_message: &'static str,
}

/// Scaffold diagnostics surfaced to native bridge, CEF runtime, and docs checks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorSupervisionDiagnostics {
    pub tor_supervision_enabled: &'static str,
    pub tor_launch_in_normal_validation: bool,
    pub tor_binary_bundled: bool,
    pub tor_bootstrap_verified: bool,
    pub browsing_locked_until_tor_ready: bool,
    pub clearnet_fallback_allowed: bool,
    pub supervision_state: TorSupervisionState,
    pub external_browsing_allowed: bool,
    pub detection: TorDetectionDiagnostics,
    pub bootstrap_readiness: TorBootstrapReadinessDiagnostics,
}

impl TorSupervisionDiagnostics {
    pub fn scaffold_defaults() -> Self {
        let state = TorSupervisionState::NotConfigured;
        let gate = state.browsing_gate();
        let detection = detect_passive_tor_configuration();
        Self {
            tor_supervision_enabled: DEFAULT_TOR_SUPERVISION_MODE,
            tor_launch_in_normal_validation: DEFAULT_TOR_LAUNCH_IN_NORMAL_VALIDATION,
            tor_binary_bundled: DEFAULT_TOR_BINARY_BUNDLED,
            tor_bootstrap_verified: DEFAULT_TOR_BOOTSTRAP_VERIFIED,
            browsing_locked_until_tor_ready: DEFAULT_BROWSING_LOCKED_UNTIL_TOR_READY,
            clearnet_fallback_allowed: DEFAULT_CLEARNET_FALLBACK_ALLOWED,
            supervision_state: state,
            external_browsing_allowed: gate.external_browsing_allowed,
            detection: detection.clone(),
            bootstrap_readiness: resolve_passive_bootstrap_readiness(&detection),
        }
    }

    pub fn from_supervision_state(state: TorSupervisionState) -> Self {
        let gate = state.browsing_gate();
        let mut diagnostics = Self::scaffold_defaults();
        diagnostics.supervision_state = state;
        diagnostics.external_browsing_allowed = gate.external_browsing_allowed;
        diagnostics.browsing_locked_until_tor_ready =
            gate.browsing_locked || DEFAULT_BROWSING_LOCKED_UNTIL_TOR_READY;
        diagnostics.tor_bootstrap_verified =
            state == TorSupervisionState::BootstrapComplete && DEFAULT_TOR_BOOTSTRAP_VERIFIED;
        diagnostics.detection = detect_passive_tor_configuration();
        diagnostics.bootstrap_readiness =
            resolve_passive_bootstrap_readiness(&diagnostics.detection);
        diagnostics
    }

    pub fn does_not_claim_tor_browsing_active(&self) -> bool {
        self.tor_supervision_enabled == "scaffold_only"
            && !self.tor_launch_in_normal_validation
            && !self.tor_binary_bundled
            && !self.tor_bootstrap_verified
            && self.detection.does_not_launch_or_connect()
            && self.bootstrap_readiness.does_not_connect_or_verify()
    }
}

/// Maps high-level Tor status to the supervision lifecycle vocabulary.
pub fn supervision_state_from_tor_status(status: &TorStatus) -> TorSupervisionState {
    match status.kind {
        TorStatusKind::NotConfigured => TorSupervisionState::NotConfigured,
        TorStatusKind::Stopped => TorSupervisionState::Stopped,
        TorStatusKind::Starting => TorSupervisionState::Launching,
        TorStatusKind::Bootstrapping => TorSupervisionState::BootstrapInProgress,
        TorStatusKind::Ready => TorSupervisionState::BootstrapComplete,
        TorStatusKind::Failed => TorSupervisionState::Failed,
        TorStatusKind::Stopping => TorSupervisionState::LaunchDeferred,
    }
}

/// Resolves supervision state from process manager and optional runtime env (no spawn).
pub fn supervision_state_from_manager(manager: &TorProcessManager) -> TorSupervisionState {
    let env = TorRuntimeEnvConfig::from_env();
    let binary_label = safe_tor_binary_path_label(&env);

    if binary_label == "configured_missing" {
        return TorSupervisionState::TorBinaryMissing;
    }

    if binary_label == "detected" && !tor_runtime_tests_enabled() {
        return TorSupervisionState::TorConfigDetected;
    }

    if !tor_runtime_tests_enabled() {
        return supervision_state_from_runtime_state(
            manager.status(),
            manager.bootstrap_status(),
            manager.config(),
        );
    }

    match manager.status() {
        TorRuntimeState::NotStarted => {
            if binary_label == "detected" {
                TorSupervisionState::LaunchDeferred
            } else {
                supervision_state_from_runtime_state(
                    manager.status(),
                    manager.bootstrap_status(),
                    manager.config(),
                )
            }
        }
        other => supervision_state_from_runtime_state(
            other,
            manager.bootstrap_status(),
            manager.config(),
        ),
    }
}

pub fn supervision_diagnostics_from_manager(
    manager: &TorProcessManager,
) -> TorSupervisionDiagnostics {
    let state = supervision_state_from_manager(manager);
    TorSupervisionDiagnostics::from_supervision_state(state)
}

fn supervision_state_from_runtime_state(
    runtime_state: &TorRuntimeState,
    bootstrap_status: &crate::TorBootstrapStatus,
    config: &TorProcessConfig,
) -> TorSupervisionState {
    let status =
        TorStatus::from_process_manager(runtime_state, bootstrap_status, config, true, false);
    supervision_state_from_tor_status(&status)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::runtime::BINARY_ENV_VAR;
    use crate::test_env_lock::env_test_lock;
    use crate::{TorLaunchMode, TorProcessConfig, TorProcessManager};

    #[test]
    fn scaffold_defaults_match_policy() {
        let diagnostics = TorSupervisionDiagnostics::scaffold_defaults();

        assert_eq!(diagnostics.tor_supervision_enabled, "scaffold_only");
        assert!(!diagnostics.tor_launch_in_normal_validation);
        assert!(!diagnostics.tor_binary_bundled);
        assert!(!diagnostics.tor_bootstrap_verified);
        assert!(diagnostics.browsing_locked_until_tor_ready);
        assert!(!diagnostics.clearnet_fallback_allowed);
        assert!(!diagnostics.external_browsing_allowed);
        assert_eq!(
            diagnostics.supervision_state,
            TorSupervisionState::NotConfigured
        );
        assert!(diagnostics.does_not_claim_tor_browsing_active());
        assert!(diagnostics.detection.does_not_launch_or_connect());
        assert!(diagnostics.bootstrap_readiness.does_not_connect_or_verify());
        assert!(diagnostics.bootstrap_readiness.keeps_browsing_locked());
        assert_eq!(
            diagnostics.bootstrap_readiness.tor_bootstrap_check_mode,
            "scaffold_only"
        );
    }

    #[test]
    fn all_supervision_states_have_stable_string_labels() {
        for state in [
            TorSupervisionState::NotConfigured,
            TorSupervisionState::TorBinaryMissing,
            TorSupervisionState::TorConfigDetected,
            TorSupervisionState::LaunchDeferred,
            TorSupervisionState::Launching,
            TorSupervisionState::BootstrapInProgress,
            TorSupervisionState::BootstrapComplete,
            TorSupervisionState::Failed,
            TorSupervisionState::Stopped,
        ] {
            assert!(!state.as_str().is_empty());
            assert!(!state.display_label().is_empty());
        }
    }

    #[test]
    fn browsing_locked_until_bootstrap_complete_placeholder() {
        for state in [
            TorSupervisionState::NotConfigured,
            TorSupervisionState::TorBinaryMissing,
            TorSupervisionState::TorConfigDetected,
            TorSupervisionState::LaunchDeferred,
            TorSupervisionState::Launching,
            TorSupervisionState::BootstrapInProgress,
            TorSupervisionState::Failed,
            TorSupervisionState::Stopped,
        ] {
            let gate = state.browsing_gate();
            assert!(gate.browsing_locked, "expected locked for {state:?}");
            assert!(!gate.external_browsing_allowed);
            assert!(!gate.clearnet_fallback_allowed);
        }

        let complete = TorSupervisionState::BootstrapComplete.browsing_gate();
        assert!(!complete.browsing_locked);
        assert!(!complete.external_browsing_allowed);
        assert!(!complete.clearnet_fallback_allowed);
    }

    #[test]
    fn system_daemon_manager_defaults_to_stopped_not_configured_path() {
        let _lock = env_test_lock();
        let prior_binary = std::env::var(BINARY_ENV_VAR).ok();
        std::env::remove_var(BINARY_ENV_VAR);
        let manager = TorProcessManager::new(TorProcessConfig::system_default());
        let state = supervision_state_from_manager(&manager);
        match prior_binary {
            Some(value) => std::env::set_var(BINARY_ENV_VAR, value),
            None => std::env::remove_var(BINARY_ENV_VAR),
        }
        assert_eq!(state, TorSupervisionState::Stopped);
    }

    #[test]
    fn app_managed_without_binary_maps_to_not_configured() {
        let _lock = env_test_lock();
        let prior_binary = std::env::var(BINARY_ENV_VAR).ok();
        std::env::remove_var(BINARY_ENV_VAR);
        let manager = TorProcessManager::new(TorProcessConfig::app_managed_without_binary(
            "configs/tor/torrc",
        ));
        let state = supervision_state_from_manager(&manager);
        match prior_binary {
            Some(value) => std::env::set_var(BINARY_ENV_VAR, value),
            None => std::env::remove_var(BINARY_ENV_VAR),
        }
        assert_eq!(state, TorSupervisionState::NotConfigured);
    }

    #[test]
    fn gate_messages_avoid_anonymity_claims() {
        for state in [
            TorSupervisionState::NotConfigured,
            TorSupervisionState::BootstrapComplete,
            TorSupervisionState::Failed,
        ] {
            let message = state.browsing_gate().user_safe_message.to_ascii_lowercase();
            assert!(!message.contains("guaranteed anonymous"));
            assert!(!message.contains("untraceable"));
        }
    }
}
