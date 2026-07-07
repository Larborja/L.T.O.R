//! Local Tor binary detection (diagnostics/check-only).
//!
//! Labels whether a Tor binary path is configured for future private-alpha manual
//! validation. Does **not** execute Tor, probe versions, spawn processes, connect,
//! use the control port, apply CEF proxy settings, or unlock external browsing.

use std::path::Path;

use ltor_core::{
    DEFAULT_CEF_PROXY_APPLY_PERFORMED, DEFAULT_TOR_BINARY_BUNDLED, DEFAULT_TOR_BINARY_EXECUTED,
    DEFAULT_TOR_BINARY_PATH_REQUIRED_BY_DEFAULT, DEFAULT_TOR_BINARY_VERSION_PROBED_BY_EXECUTION,
    DEFAULT_TOR_CONNECT_ATTEMPTED, DEFAULT_TOR_CONTROL_PORT_USED,
    DEFAULT_TOR_LAUNCH_NETWORK_VALIDATION_PERFORMED, DEFAULT_TOR_LAUNCH_UNLOCKS_EXTERNAL_BROWSING,
    DEFAULT_TOR_LOCAL_BINARY_DETECTION_CHECK_COMMAND,
    DEFAULT_TOR_LOCAL_BINARY_DETECTION_DIAGNOSTICS_ONLY,
    DEFAULT_TOR_LOCAL_BINARY_DETECTION_ENABLED, DEFAULT_TOR_MANUAL_VALIDATION_REQUIRED,
    DEFAULT_TOR_OPT_IN_LAUNCH_BINARY_ENV_LABEL, DEFAULT_TOR_OPT_IN_LAUNCH_ENV_GATE_LABEL,
    DEFAULT_TOR_SPAWN_ATTEMPTED,
};

use crate::{detect_passive_tor_configuration, safe_tor_binary_path_label, TorRuntimeEnvConfig};

/// Local Tor binary detection lifecycle state (label only; no execution).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorRuntimeLocalBinaryDetectionState {
    NotConfigured,
    ConfiguredLabelOnly,
    Missing,
    PresentLabelOnly,
    InvalidLabelOnly,
    ManualValidationRequired,
    Unknown,
}

impl TorRuntimeLocalBinaryDetectionState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::NotConfigured => "not_configured",
            Self::ConfiguredLabelOnly => "configured_label_only",
            Self::Missing => "missing",
            Self::PresentLabelOnly => "present_label_only",
            Self::InvalidLabelOnly => "invalid_label_only",
            Self::ManualValidationRequired => "manual_validation_required",
            Self::Unknown => "unknown",
        }
    }
}

/// Local Tor binary detection decision for placeholder evaluation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorRuntimeLocalBinaryDetectionDecision {
    Deny,
    Block,
    LabelOnly,
    ManualValidationRequired,
    AllowFutureLaunchOnlyWithExplicitPrivateAlphaOptIn,
}

impl TorRuntimeLocalBinaryDetectionDecision {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Deny => "deny",
            Self::Block => "block",
            Self::LabelOnly => "label_only",
            Self::ManualValidationRequired => "manual_validation_required",
            Self::AllowFutureLaunchOnlyWithExplicitPrivateAlphaOptIn => {
                "allow_future_launch_only_with_explicit_private_alpha_opt_in"
            }
        }
    }
}

/// Result from placeholder local Tor binary detection evaluation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorRuntimeLocalBinaryDetectionPlaceholderResult {
    pub state: TorRuntimeLocalBinaryDetectionState,
    pub decision: TorRuntimeLocalBinaryDetectionDecision,
    pub reason_code: &'static str,
    pub user_safe_message: &'static str,
    pub placeholder_only: bool,
    pub binary_executed: bool,
    pub spawn_allowed: bool,
    pub connect_allowed: bool,
    pub external_browsing_unlocked: bool,
    pub cef_proxy_apply_allowed: bool,
    pub network_validation_performed: bool,
}

/// CI-safe local Tor binary detection diagnostics (no execution, spawn, or network).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorRuntimeLocalBinaryDetectionDiagnostics {
    pub tor_local_binary_detection_enabled: bool,
    pub tor_local_binary_detection_diagnostics_only: bool,
    pub tor_local_binary_detection_state: &'static str,
    pub tor_binary_bundled: bool,
    pub tor_binary_path_required_by_default: bool,
    pub tor_binary_path_configured: bool,
    pub tor_binary_path_source: &'static str,
    pub tor_binary_path_label: &'static str,
    pub tor_binary_exists_checked: bool,
    pub tor_binary_executed: bool,
    pub tor_binary_version_probed_by_execution: bool,
    pub tor_spawn_attempted: bool,
    pub tor_connect_attempted: bool,
    pub tor_control_port_used: bool,
    pub network_validation_performed: bool,
    pub cef_proxy_apply_performed: bool,
    pub external_browsing_unlocked: bool,
    pub manual_validation_required: bool,
    pub tor_binary_env_label: &'static str,
    pub tor_runtime_tests_env_label: &'static str,
    pub tor_local_binary_detection_check_command: &'static str,
}

impl TorRuntimeLocalBinaryDetectionDiagnostics {
    pub fn scaffold_defaults() -> Self {
        plan_tor_runtime_local_binary_detection()
    }

    pub fn is_diagnostics_only_and_inert(&self) -> bool {
        self.tor_local_binary_detection_enabled
            && self.tor_local_binary_detection_diagnostics_only
            && !self.tor_binary_bundled
            && !self.tor_binary_path_required_by_default
            && !self.tor_binary_executed
            && !self.tor_binary_version_probed_by_execution
            && !self.tor_spawn_attempted
            && !self.tor_connect_attempted
            && !self.tor_control_port_used
            && !self.network_validation_performed
            && !self.cef_proxy_apply_performed
            && !self.external_browsing_unlocked
            && self.manual_validation_required
    }

    pub fn path_label_only_without_execution(&self) -> bool {
        !self.tor_binary_executed
            && !self.tor_binary_version_probed_by_execution
            && !self.tor_spawn_attempted
    }
}

pub struct TorRuntimeLocalBinaryDetectionScaffold;

impl TorRuntimeLocalBinaryDetectionScaffold {
    pub fn evaluate_tor_runtime_local_binary_detection_placeholder(
    ) -> TorRuntimeLocalBinaryDetectionPlaceholderResult {
        label_only_result(
            TorRuntimeLocalBinaryDetectionState::ManualValidationRequired,
            TorRuntimeLocalBinaryDetectionDecision::LabelOnly,
            "tor_local_binary_detection_diagnostics_only",
            "Local Tor binary detection is diagnostics-only; Tor is not executed.",
        )
    }

    pub fn evaluate_tor_binary_path_label_placeholder(
    ) -> TorRuntimeLocalBinaryDetectionPlaceholderResult {
        label_only_result(
            TorRuntimeLocalBinaryDetectionState::ConfiguredLabelOnly,
            TorRuntimeLocalBinaryDetectionDecision::LabelOnly,
            "tor_binary_path_label_only",
            "Configured Tor binary path is reported as a safe label only.",
        )
    }

    pub fn evaluate_tor_binary_exists_check_placeholder(
    ) -> TorRuntimeLocalBinaryDetectionPlaceholderResult {
        label_only_result(
            TorRuntimeLocalBinaryDetectionState::NotConfigured,
            TorRuntimeLocalBinaryDetectionDecision::LabelOnly,
            "tor_binary_exists_passive_check_only",
            "Passive file existence check only; Tor binary is not executed.",
        )
    }

    pub fn evaluate_tor_binary_no_execution_placeholder(
    ) -> TorRuntimeLocalBinaryDetectionPlaceholderResult {
        label_only_result(
            TorRuntimeLocalBinaryDetectionState::ManualValidationRequired,
            TorRuntimeLocalBinaryDetectionDecision::Deny,
            "tor_binary_execution_denied",
            "Tor binary is not executed and version is not probed by execution.",
        )
    }

    pub fn evaluate_tor_binary_no_spawn_connect_placeholder(
    ) -> TorRuntimeLocalBinaryDetectionPlaceholderResult {
        label_only_result(
            TorRuntimeLocalBinaryDetectionState::ManualValidationRequired,
            TorRuntimeLocalBinaryDetectionDecision::Block,
            "tor_binary_no_spawn_or_connect",
            "Local binary detection does not spawn Tor or connect to Tor.",
        )
    }
}

fn label_only_result(
    state: TorRuntimeLocalBinaryDetectionState,
    decision: TorRuntimeLocalBinaryDetectionDecision,
    reason_code: &'static str,
    user_safe_message: &'static str,
) -> TorRuntimeLocalBinaryDetectionPlaceholderResult {
    TorRuntimeLocalBinaryDetectionPlaceholderResult {
        state,
        decision,
        reason_code,
        user_safe_message,
        placeholder_only: true,
        binary_executed: false,
        spawn_allowed: false,
        connect_allowed: false,
        external_browsing_unlocked: false,
        cef_proxy_apply_allowed: false,
        network_validation_performed: false,
    }
}

fn derive_detection_state(
    env: &TorRuntimeEnvConfig,
    label: &str,
) -> TorRuntimeLocalBinaryDetectionState {
    match env.binary_path.as_deref() {
        None => TorRuntimeLocalBinaryDetectionState::NotConfigured,
        Some(path) => {
            let candidate = Path::new(path);
            if candidate.is_file() {
                TorRuntimeLocalBinaryDetectionState::PresentLabelOnly
            } else if candidate.exists() && candidate.is_dir() {
                TorRuntimeLocalBinaryDetectionState::InvalidLabelOnly
            } else if label == "configured_missing" {
                TorRuntimeLocalBinaryDetectionState::Missing
            } else {
                TorRuntimeLocalBinaryDetectionState::ConfiguredLabelOnly
            }
        }
    }
}

fn tor_binary_path_source(env: &TorRuntimeEnvConfig) -> &'static str {
    if env.binary_path.is_some() {
        "env"
    } else {
        "none"
    }
}

/// Plans local Tor binary detection labels without executing or spawning Tor.
pub fn plan_tor_runtime_local_binary_detection() -> TorRuntimeLocalBinaryDetectionDiagnostics {
    let env = TorRuntimeEnvConfig::from_env();
    let passive = detect_passive_tor_configuration();
    let label = safe_tor_binary_path_label(&env);
    let state = derive_detection_state(&env, label);
    let exists_checked = env.binary_path.is_some();

    TorRuntimeLocalBinaryDetectionDiagnostics {
        tor_local_binary_detection_enabled: DEFAULT_TOR_LOCAL_BINARY_DETECTION_ENABLED,
        tor_local_binary_detection_diagnostics_only:
            DEFAULT_TOR_LOCAL_BINARY_DETECTION_DIAGNOSTICS_ONLY,
        tor_local_binary_detection_state: state.as_str(),
        tor_binary_bundled: DEFAULT_TOR_BINARY_BUNDLED,
        tor_binary_path_required_by_default: DEFAULT_TOR_BINARY_PATH_REQUIRED_BY_DEFAULT,
        tor_binary_path_configured: passive.tor_binary_configured,
        tor_binary_path_source: tor_binary_path_source(&env),
        tor_binary_path_label: label,
        tor_binary_exists_checked: exists_checked,
        tor_binary_executed: DEFAULT_TOR_BINARY_EXECUTED,
        tor_binary_version_probed_by_execution: DEFAULT_TOR_BINARY_VERSION_PROBED_BY_EXECUTION,
        tor_spawn_attempted: DEFAULT_TOR_SPAWN_ATTEMPTED,
        tor_connect_attempted: DEFAULT_TOR_CONNECT_ATTEMPTED,
        tor_control_port_used: DEFAULT_TOR_CONTROL_PORT_USED,
        network_validation_performed: DEFAULT_TOR_LAUNCH_NETWORK_VALIDATION_PERFORMED,
        cef_proxy_apply_performed: DEFAULT_CEF_PROXY_APPLY_PERFORMED,
        external_browsing_unlocked: DEFAULT_TOR_LAUNCH_UNLOCKS_EXTERNAL_BROWSING,
        manual_validation_required: DEFAULT_TOR_MANUAL_VALIDATION_REQUIRED,
        tor_binary_env_label: DEFAULT_TOR_OPT_IN_LAUNCH_BINARY_ENV_LABEL,
        tor_runtime_tests_env_label: DEFAULT_TOR_OPT_IN_LAUNCH_ENV_GATE_LABEL,
        tor_local_binary_detection_check_command: DEFAULT_TOR_LOCAL_BINARY_DETECTION_CHECK_COMMAND,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::runtime::BINARY_ENV_VAR;
    use crate::test_env_lock::env_test_lock;

    #[test]
    fn local_binary_detection_remains_inert_by_default() {
        if std::env::var(BINARY_ENV_VAR).is_ok() {
            return;
        }

        let detection = TorRuntimeLocalBinaryDetectionDiagnostics::scaffold_defaults();
        assert!(detection.is_diagnostics_only_and_inert());
        assert!(detection.path_label_only_without_execution());
        assert!(!detection.tor_binary_bundled);
        assert!(!detection.tor_binary_path_required_by_default);
        assert!(!detection.tor_binary_path_configured);
        assert!(!detection.tor_binary_executed);
        assert!(!detection.tor_binary_version_probed_by_execution);
        assert!(!detection.tor_spawn_attempted);
        assert!(!detection.tor_connect_attempted);
        assert!(!detection.tor_control_port_used);
        assert!(!detection.cef_proxy_apply_performed);
        assert!(!detection.external_browsing_unlocked);
        assert_eq!(detection.tor_binary_path_label, "not_configured");
        assert_eq!(detection.tor_local_binary_detection_state, "not_configured");
        assert_eq!(
            detection.tor_local_binary_detection_check_command,
            "tor-runtime-local-binary-detection-check"
        );
    }

    #[test]
    fn configured_missing_path_uses_safe_label_without_leak() {
        let _lock = env_test_lock();
        let original = std::env::var(BINARY_ENV_VAR).ok();
        let path = format!("/tmp/ltor-local-binary-missing-{}", std::process::id());
        std::env::set_var(BINARY_ENV_VAR, &path);
        let detection = plan_tor_runtime_local_binary_detection();
        match original {
            Some(value) => std::env::set_var(BINARY_ENV_VAR, value),
            None => std::env::remove_var(BINARY_ENV_VAR),
        }

        assert!(detection.tor_binary_path_configured);
        assert!(detection.tor_binary_exists_checked);
        assert_eq!(detection.tor_binary_path_label, "configured_missing");
        assert_eq!(detection.tor_local_binary_detection_state, "missing");
        assert_eq!(detection.tor_binary_path_source, "env");
        assert!(!detection.tor_binary_path_label.contains('/'));
    }

    #[test]
    fn present_label_only_when_file_exists() {
        let _lock = env_test_lock();
        let original = std::env::var(BINARY_ENV_VAR).ok();
        let temp =
            std::env::temp_dir().join(format!("ltor-local-binary-present-{}", std::process::id()));
        std::fs::write(&temp, b"").expect("temp file");
        std::env::set_var(BINARY_ENV_VAR, temp.to_string_lossy().as_ref());
        let detection = plan_tor_runtime_local_binary_detection();
        match original {
            Some(value) => std::env::set_var(BINARY_ENV_VAR, value),
            None => std::env::remove_var(BINARY_ENV_VAR),
        }
        let _ = std::fs::remove_file(temp);

        assert!(detection.tor_binary_path_configured);
        assert_eq!(detection.tor_binary_path_label, "detected");
        assert_eq!(
            detection.tor_local_binary_detection_state,
            "present_label_only"
        );
        assert!(!detection.tor_binary_executed);
    }

    #[test]
    fn placeholder_evaluators_remain_label_only() {
        let detection =
            TorRuntimeLocalBinaryDetectionScaffold::evaluate_tor_runtime_local_binary_detection_placeholder(
            );
        assert!(!detection.binary_executed);
        assert!(!detection.spawn_allowed);
        assert_eq!(
            detection.decision,
            TorRuntimeLocalBinaryDetectionDecision::LabelOnly
        );

        let no_exec =
            TorRuntimeLocalBinaryDetectionScaffold::evaluate_tor_binary_no_execution_placeholder();
        assert!(!no_exec.binary_executed);
        assert_eq!(
            no_exec.decision,
            TorRuntimeLocalBinaryDetectionDecision::Deny
        );

        let no_spawn =
            TorRuntimeLocalBinaryDetectionScaffold::evaluate_tor_binary_no_spawn_connect_placeholder(
            );
        assert!(!no_spawn.spawn_allowed);
        assert!(!no_spawn.connect_allowed);
    }
}
