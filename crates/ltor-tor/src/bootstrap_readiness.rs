//! Tor bootstrap readiness scaffold — planning labels only (no control port, no network).
//!
//! Models how Tor bootstrap status will be interpreted when live supervision exists.
//! Does **not** connect to the Tor control port, spawn Tor, or make network calls.

use ltor_core::{
    DEFAULT_BROWSING_LOCKED_UNTIL_TOR_READY, DEFAULT_CLEARNET_FALLBACK_ALLOWED,
    DEFAULT_TOR_BOOTSTRAP_CHECK_MODE, DEFAULT_TOR_BOOTSTRAP_VERIFIED,
    DEFAULT_TOR_BROWSING_UNLOCKED_BY_BOOTSTRAP, DEFAULT_TOR_CONTROL_AUTH_ATTEMPTED,
    DEFAULT_TOR_CONTROL_CONNECTION_ATTEMPTED,
};

use crate::{TorBootstrapStatus, TorDetectionDiagnostics};

/// Bootstrap readiness check mode for normal validation — scaffold only.
pub const BOOTSTRAP_CHECK_MODE_SCAFFOLD_ONLY: &str = "scaffold_only";

/// Tor bootstrap readiness state labels for future control-port monitoring.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorBootstrapReadinessState {
    BootstrapNotChecked,
    ControlPortNotConfigured,
    ControlConnectionDeferred,
    BootstrapStatusUnknown,
    BootstrapInProgress,
    BootstrapComplete,
    BootstrapFailed,
}

impl TorBootstrapReadinessState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::BootstrapNotChecked => "bootstrap_not_checked",
            Self::ControlPortNotConfigured => "control_port_not_configured",
            Self::ControlConnectionDeferred => "control_connection_deferred",
            Self::BootstrapStatusUnknown => "bootstrap_status_unknown",
            Self::BootstrapInProgress => "bootstrap_in_progress",
            Self::BootstrapComplete => "bootstrap_complete",
            Self::BootstrapFailed => "bootstrap_failed",
        }
    }

    pub fn percent_label(self) -> &'static str {
        match self {
            Self::BootstrapNotChecked | Self::ControlPortNotConfigured => "not_checked",
            Self::ControlConnectionDeferred | Self::BootstrapStatusUnknown => "unknown",
            Self::BootstrapInProgress => "in_progress",
            Self::BootstrapComplete => "complete_unverified",
            Self::BootstrapFailed => "failed",
        }
    }
}

/// Bootstrap readiness diagnostics (scaffold — not verified in normal validation).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorBootstrapReadinessDiagnostics {
    pub state: TorBootstrapReadinessState,
    pub tor_bootstrap_check_mode: &'static str,
    pub tor_control_connection_attempted: bool,
    pub tor_control_auth_attempted: bool,
    pub tor_bootstrap_percent_label: &'static str,
    pub tor_bootstrap_status_label: &'static str,
    pub tor_bootstrap_verified: bool,
    pub tor_browsing_unlocked_by_bootstrap: bool,
    pub browsing_locked_until_tor_ready: bool,
    pub external_browsing_allowed: bool,
    pub clearnet_fallback_allowed: bool,
}

impl TorBootstrapReadinessDiagnostics {
    pub fn scaffold_defaults() -> Self {
        resolve_passive_bootstrap_readiness(&TorDetectionDiagnostics::passive_defaults())
    }

    pub fn does_not_connect_or_verify(&self) -> bool {
        !self.tor_control_connection_attempted
            && !self.tor_control_auth_attempted
            && !self.tor_bootstrap_verified
            && !self.tor_browsing_unlocked_by_bootstrap
            && self.tor_bootstrap_check_mode == BOOTSTRAP_CHECK_MODE_SCAFFOLD_ONLY
    }

    pub fn keeps_browsing_locked(&self) -> bool {
        self.browsing_locked_until_tor_ready
            && !self.external_browsing_allowed
            && !self.clearnet_fallback_allowed
            && !self.tor_browsing_unlocked_by_bootstrap
    }
}

/// Passive bootstrap readiness from detection only (no control port connection).
pub fn resolve_passive_bootstrap_readiness(
    detection: &TorDetectionDiagnostics,
) -> TorBootstrapReadinessDiagnostics {
    let state = passive_readiness_state_from_detection(detection);
    readiness_diagnostics_for_state(state)
}

/// Maps live bootstrap status vocabulary for future wiring (scaffold mapping tests).
pub fn readiness_state_from_bootstrap_status(
    status: &TorBootstrapStatus,
) -> TorBootstrapReadinessState {
    match status {
        TorBootstrapStatus::NotStarted | TorBootstrapStatus::Starting => {
            TorBootstrapReadinessState::BootstrapNotChecked
        }
        TorBootstrapStatus::Bootstrapping { .. } => TorBootstrapReadinessState::BootstrapInProgress,
        TorBootstrapStatus::Ready => TorBootstrapReadinessState::BootstrapComplete,
        TorBootstrapStatus::Failed { .. } => TorBootstrapReadinessState::BootstrapFailed,
    }
}

/// Maps supervision-aligned bootstrap labels for planning (does not verify bootstrap).
pub fn readiness_state_from_supervision_bootstrap_label(label: &str) -> TorBootstrapReadinessState {
    match label {
        "bootstrap_in_progress" => TorBootstrapReadinessState::BootstrapInProgress,
        "bootstrap_complete" => TorBootstrapReadinessState::BootstrapComplete,
        "failed" => TorBootstrapReadinessState::BootstrapFailed,
        "control_connection_deferred" => TorBootstrapReadinessState::ControlConnectionDeferred,
        "control_port_not_configured" => TorBootstrapReadinessState::ControlPortNotConfigured,
        "bootstrap_status_unknown" => TorBootstrapReadinessState::BootstrapStatusUnknown,
        _ => TorBootstrapReadinessState::BootstrapNotChecked,
    }
}

fn passive_readiness_state_from_detection(
    detection: &TorDetectionDiagnostics,
) -> TorBootstrapReadinessState {
    if !detection.tor_control_port_configured {
        if detection.tor_binary_configured {
            return TorBootstrapReadinessState::ControlPortNotConfigured;
        }
        return TorBootstrapReadinessState::BootstrapNotChecked;
    }

    TorBootstrapReadinessState::ControlConnectionDeferred
}

fn readiness_diagnostics_for_state(
    state: TorBootstrapReadinessState,
) -> TorBootstrapReadinessDiagnostics {
    TorBootstrapReadinessDiagnostics {
        state,
        tor_bootstrap_check_mode: DEFAULT_TOR_BOOTSTRAP_CHECK_MODE,
        tor_control_connection_attempted: DEFAULT_TOR_CONTROL_CONNECTION_ATTEMPTED,
        tor_control_auth_attempted: DEFAULT_TOR_CONTROL_AUTH_ATTEMPTED,
        tor_bootstrap_percent_label: state.percent_label(),
        tor_bootstrap_status_label: state.as_str(),
        tor_bootstrap_verified: DEFAULT_TOR_BOOTSTRAP_VERIFIED,
        tor_browsing_unlocked_by_bootstrap: DEFAULT_TOR_BROWSING_UNLOCKED_BY_BOOTSTRAP,
        browsing_locked_until_tor_ready: DEFAULT_BROWSING_LOCKED_UNTIL_TOR_READY,
        external_browsing_allowed: false,
        clearnet_fallback_allowed: DEFAULT_CLEARNET_FALLBACK_ALLOWED,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::runtime::{BINARY_ENV_VAR, CONTROL_PORT_ENV_VAR};
    use std::sync::{Mutex, MutexGuard};

    fn env_test_lock() -> MutexGuard<'static, ()> {
        static LOCK: Mutex<()> = Mutex::new(());
        LOCK.lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    #[test]
    fn scaffold_defaults_do_not_connect_or_unlock() {
        let diagnostics = TorBootstrapReadinessDiagnostics::scaffold_defaults();
        assert!(diagnostics.does_not_connect_or_verify());
        assert!(diagnostics.keeps_browsing_locked());
        assert_eq!(diagnostics.tor_bootstrap_check_mode, "scaffold_only");
        assert!(!diagnostics.tor_control_connection_attempted);
        assert!(!diagnostics.tor_control_auth_attempted);
        assert!(!diagnostics.tor_bootstrap_verified);
        assert!(!diagnostics.tor_browsing_unlocked_by_bootstrap);
    }

    #[test]
    fn default_passive_state_is_bootstrap_not_checked() {
        let _lock = env_test_lock();
        if std::env::var(BINARY_ENV_VAR).is_ok() || std::env::var(CONTROL_PORT_ENV_VAR).is_ok() {
            return;
        }

        let detection = TorDetectionDiagnostics::passive_defaults();
        let readiness = resolve_passive_bootstrap_readiness(&detection);
        assert_eq!(
            readiness.state,
            TorBootstrapReadinessState::BootstrapNotChecked
        );
        assert_eq!(
            readiness.tor_bootstrap_status_label,
            "bootstrap_not_checked"
        );
        assert_eq!(readiness.tor_bootstrap_percent_label, "not_checked");
    }

    #[test]
    fn binary_without_control_port_maps_to_control_port_not_configured() {
        use crate::detect_passive_tor_configuration;

        let _lock = env_test_lock();
        let prior_binary = std::env::var(BINARY_ENV_VAR).ok();
        let prior_control = std::env::var(CONTROL_PORT_ENV_VAR).ok();
        let path = format!("/tmp/ltor-bootstrap-readiness-{}", std::process::id());
        std::env::set_var(BINARY_ENV_VAR, &path);
        std::env::remove_var(CONTROL_PORT_ENV_VAR);
        let detection = detect_passive_tor_configuration();
        match prior_binary {
            Some(value) => std::env::set_var(BINARY_ENV_VAR, value),
            None => std::env::remove_var(BINARY_ENV_VAR),
        }
        match prior_control {
            Some(value) => std::env::set_var(CONTROL_PORT_ENV_VAR, value),
            None => std::env::remove_var(CONTROL_PORT_ENV_VAR),
        }

        if detection.tor_control_port_configured {
            return;
        }

        let readiness = resolve_passive_bootstrap_readiness(&detection);
        assert_eq!(
            readiness.state,
            TorBootstrapReadinessState::ControlPortNotConfigured
        );
        assert_eq!(
            readiness.tor_bootstrap_status_label,
            "control_port_not_configured"
        );
    }

    #[test]
    fn control_port_env_maps_to_control_connection_deferred() {
        use crate::detect_passive_tor_configuration;

        let _lock = env_test_lock();
        let prior = std::env::var(CONTROL_PORT_ENV_VAR).ok();
        std::env::set_var(CONTROL_PORT_ENV_VAR, "9051");
        let detection = detect_passive_tor_configuration();
        match prior {
            Some(value) => std::env::set_var(CONTROL_PORT_ENV_VAR, value),
            None => std::env::remove_var(CONTROL_PORT_ENV_VAR),
        }

        if !detection.tor_control_port_configured {
            return;
        }

        let readiness = resolve_passive_bootstrap_readiness(&detection);
        assert_eq!(
            readiness.state,
            TorBootstrapReadinessState::ControlConnectionDeferred
        );
        assert_eq!(
            readiness.tor_bootstrap_status_label,
            "control_connection_deferred"
        );
        assert_eq!(readiness.tor_bootstrap_percent_label, "unknown");
        assert!(!readiness.tor_control_connection_attempted);
    }

    #[test]
    fn bootstrap_status_mapping_covers_all_variants() {
        assert_eq!(
            readiness_state_from_bootstrap_status(&TorBootstrapStatus::NotStarted),
            TorBootstrapReadinessState::BootstrapNotChecked
        );
        assert_eq!(
            readiness_state_from_bootstrap_status(&TorBootstrapStatus::Bootstrapping {
                progress: 42,
                summary: "loading".to_string(),
            }),
            TorBootstrapReadinessState::BootstrapInProgress
        );
        assert_eq!(
            readiness_state_from_bootstrap_status(&TorBootstrapStatus::Ready),
            TorBootstrapReadinessState::BootstrapComplete
        );
        assert_eq!(
            readiness_state_from_bootstrap_status(&TorBootstrapStatus::failed("test")),
            TorBootstrapReadinessState::BootstrapFailed
        );
    }

    #[test]
    fn all_readiness_states_have_stable_labels() {
        for state in [
            TorBootstrapReadinessState::BootstrapNotChecked,
            TorBootstrapReadinessState::ControlPortNotConfigured,
            TorBootstrapReadinessState::ControlConnectionDeferred,
            TorBootstrapReadinessState::BootstrapStatusUnknown,
            TorBootstrapReadinessState::BootstrapInProgress,
            TorBootstrapReadinessState::BootstrapComplete,
            TorBootstrapReadinessState::BootstrapFailed,
        ] {
            assert!(!state.as_str().is_empty());
            assert!(!state.percent_label().is_empty());
        }
    }

    #[test]
    fn complete_state_does_not_verify_or_unlock_in_scaffold() {
        let readiness =
            readiness_diagnostics_for_state(TorBootstrapReadinessState::BootstrapComplete);
        assert!(!readiness.tor_bootstrap_verified);
        assert!(!readiness.tor_browsing_unlocked_by_bootstrap);
        assert!(readiness.browsing_locked_until_tor_ready);
        assert!(!readiness.external_browsing_allowed);
    }
}
