//! Tor readiness from local process (diagnostics/check-only).
//!
//! Models how readiness could later be derived from a future supervised local Tor
//! process. Does **not** launch Tor, execute Tor, observe a live process, parse
//! process output, connect, query the control port, probe SOCKS, apply CEF proxy
//! settings, or unlock external browsing.

use ltor_core::{
    DEFAULT_CEF_PROXY_APPLY_UNLOCKED_BY_READINESS, DEFAULT_EXTERNAL_BROWSING_UNLOCKED_BY_READINESS,
    DEFAULT_TOR_BOOTSTRAP_PROGRESS_PARSED, DEFAULT_TOR_CONTROL_PORT_QUERIED,
    DEFAULT_TOR_DNS_LEAK_TEST_PERFORMED, DEFAULT_TOR_LAUNCH_NETWORK_VALIDATION_PERFORMED,
    DEFAULT_TOR_LIVE_PROCESS_OBSERVED, DEFAULT_TOR_MANUAL_VALIDATION_REQUIRED,
    DEFAULT_TOR_PROCESS_OUTPUT_PARSED, DEFAULT_TOR_READINESS_CURRENT_STATE,
    DEFAULT_TOR_READINESS_DERIVED_FROM_LIVE_PROCESS,
    DEFAULT_TOR_READINESS_FROM_LOCAL_PROCESS_CHECK_COMMAND,
    DEFAULT_TOR_READINESS_FROM_LOCAL_PROCESS_DECISION,
    DEFAULT_TOR_READINESS_FROM_LOCAL_PROCESS_DIAGNOSTICS_ONLY,
    DEFAULT_TOR_READINESS_FROM_LOCAL_PROCESS_ENABLED,
    DEFAULT_TOR_READINESS_FROM_LOCAL_PROCESS_ENABLED_BY_DEFAULT,
    DEFAULT_TOR_READINESS_FROM_LOCAL_PROCESS_REQUIRES_BINARY_DETECTION,
    DEFAULT_TOR_READINESS_FROM_LOCAL_PROCESS_REQUIRES_EXPLICIT_OPT_IN,
    DEFAULT_TOR_READINESS_FROM_LOCAL_PROCESS_REQUIRES_LAUNCH_COMMAND,
    DEFAULT_TOR_READINESS_FROM_LOCAL_PROCESS_REQUIRES_PROCESS_SUPERVISION,
    DEFAULT_TOR_READINESS_FROM_LOCAL_PROCESS_STATE, DEFAULT_TOR_READINESS_LABEL,
    DEFAULT_TOR_SOCKS_PORT_PROBED,
};

use crate::{
    plan_tor_opt_in_launch_command, plan_tor_runtime_local_binary_detection,
    plan_tor_runtime_opt_in_process_supervision, tor_runtime_tests_enabled,
};

/// Tor readiness-from-local-process lifecycle state (label only; no live process).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorRuntimeReadinessFromLocalProcessState {
    Disabled,
    NotReady,
    SupervisionRequired,
    LiveProcessRequired,
    ManualValidationRequired,
    ReadyLabelOnly,
    Unknown,
}

impl TorRuntimeReadinessFromLocalProcessState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Disabled => "disabled",
            Self::NotReady => "not_ready",
            Self::SupervisionRequired => "supervision_required",
            Self::LiveProcessRequired => "live_process_required",
            Self::ManualValidationRequired => "manual_validation_required",
            Self::ReadyLabelOnly => "ready_label_only",
            Self::Unknown => "unknown",
        }
    }
}

/// Tor readiness-from-local-process decision for placeholder evaluation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorRuntimeReadinessFromLocalProcessDecision {
    Deny,
    Block,
    LabelOnly,
    RequireExplicitPrivateAlphaOptIn,
    AllowFutureReadinessOnlyWithSupervisedProcess,
}

impl TorRuntimeReadinessFromLocalProcessDecision {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Deny => "deny",
            Self::Block => "block",
            Self::LabelOnly => "label_only",
            Self::RequireExplicitPrivateAlphaOptIn => "require_explicit_private_alpha_opt_in",
            Self::AllowFutureReadinessOnlyWithSupervisedProcess => {
                "allow_future_readiness_only_with_supervised_process"
            }
        }
    }
}

/// Result from placeholder Tor readiness-from-local-process evaluation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorRuntimeReadinessFromLocalProcessPlaceholderResult {
    pub state: TorRuntimeReadinessFromLocalProcessState,
    pub decision: TorRuntimeReadinessFromLocalProcessDecision,
    pub reason_code: &'static str,
    pub user_safe_message: &'static str,
    pub placeholder_only: bool,
    pub live_process_observed: bool,
    pub process_output_parsed: bool,
    pub bootstrap_progress_parsed: bool,
    pub control_port_queried: bool,
    pub socks_port_probed: bool,
    pub readiness_derived_from_live_process: bool,
    pub cef_proxy_apply_unlocked: bool,
    pub external_browsing_unlocked: bool,
    pub network_validation_performed: bool,
}

/// CI-safe Tor readiness-from-local-process diagnostics (no live process or network).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorRuntimeReadinessFromLocalProcessDiagnostics {
    pub tor_readiness_from_local_process_enabled: bool,
    pub tor_readiness_from_local_process_diagnostics_only: bool,
    pub tor_readiness_from_local_process_enabled_by_default: bool,
    pub tor_readiness_from_local_process_state: &'static str,
    pub tor_readiness_from_local_process_decision: &'static str,
    pub tor_readiness_from_local_process_requires_explicit_opt_in: bool,
    pub tor_readiness_from_local_process_requires_process_supervision: bool,
    pub tor_readiness_from_local_process_requires_binary_detection: bool,
    pub tor_readiness_from_local_process_requires_launch_command: bool,
    pub tor_live_process_observed: bool,
    pub tor_process_output_parsed: bool,
    pub tor_bootstrap_progress_parsed: bool,
    pub tor_control_port_queried: bool,
    pub tor_socks_port_probed: bool,
    pub tor_readiness_label: &'static str,
    pub tor_readiness_derived_from_live_process: bool,
    pub network_validation_performed: bool,
    pub dns_leak_test_performed: bool,
    pub cef_proxy_apply_unlocked_by_readiness: bool,
    pub external_browsing_unlocked_by_readiness: bool,
    pub manual_validation_required: bool,
    pub tor_readiness_from_local_process_check_command: &'static str,
}

impl TorRuntimeReadinessFromLocalProcessDiagnostics {
    pub fn scaffold_defaults() -> Self {
        plan_tor_runtime_readiness_from_local_process()
    }

    pub fn is_disabled_and_inert_by_default(&self) -> bool {
        self.tor_readiness_from_local_process_enabled
            && !self.tor_readiness_from_local_process_enabled_by_default
            && self.tor_readiness_from_local_process_diagnostics_only
            && self.tor_readiness_from_local_process_requires_explicit_opt_in
            && self.tor_readiness_from_local_process_requires_process_supervision
            && self.tor_readiness_from_local_process_requires_binary_detection
            && self.tor_readiness_from_local_process_requires_launch_command
            && !self.tor_live_process_observed
            && !self.tor_process_output_parsed
            && !self.tor_bootstrap_progress_parsed
            && !self.tor_control_port_queried
            && !self.tor_socks_port_probed
            && !self.tor_readiness_derived_from_live_process
            && !self.network_validation_performed
            && !self.dns_leak_test_performed
            && !self.cef_proxy_apply_unlocked_by_readiness
            && !self.external_browsing_unlocked_by_readiness
            && self.manual_validation_required
            && self.tor_readiness_label == DEFAULT_TOR_READINESS_CURRENT_STATE
    }

    pub fn does_not_unlock_proxy_or_browsing(&self) -> bool {
        !self.cef_proxy_apply_unlocked_by_readiness
            && !self.external_browsing_unlocked_by_readiness
            && !self.tor_readiness_derived_from_live_process
    }
}

pub struct TorRuntimeReadinessFromLocalProcessScaffold;

impl TorRuntimeReadinessFromLocalProcessScaffold {
    pub fn evaluate_tor_readiness_from_local_process_placeholder(
    ) -> TorRuntimeReadinessFromLocalProcessPlaceholderResult {
        label_only_result(
            TorRuntimeReadinessFromLocalProcessState::NotReady,
            TorRuntimeReadinessFromLocalProcessDecision::RequireExplicitPrivateAlphaOptIn,
            "tor_readiness_from_local_process_not_live",
            "Tor readiness-from-local-process is diagnostics-only and not live by default.",
        )
    }

    pub fn evaluate_tor_live_process_observation_placeholder(
    ) -> TorRuntimeReadinessFromLocalProcessPlaceholderResult {
        label_only_result(
            TorRuntimeReadinessFromLocalProcessState::LiveProcessRequired,
            TorRuntimeReadinessFromLocalProcessDecision::Deny,
            "tor_live_process_not_observed",
            "No live Tor process is observed by the readiness scaffold.",
        )
    }

    pub fn evaluate_tor_bootstrap_parse_placeholder(
    ) -> TorRuntimeReadinessFromLocalProcessPlaceholderResult {
        label_only_result(
            TorRuntimeReadinessFromLocalProcessState::ManualValidationRequired,
            TorRuntimeReadinessFromLocalProcessDecision::Deny,
            "tor_bootstrap_parse_not_performed",
            "Bootstrap progress is not parsed from process output.",
        )
    }

    pub fn evaluate_tor_control_port_query_placeholder(
    ) -> TorRuntimeReadinessFromLocalProcessPlaceholderResult {
        label_only_result(
            TorRuntimeReadinessFromLocalProcessState::ManualValidationRequired,
            TorRuntimeReadinessFromLocalProcessDecision::Block,
            "tor_control_port_query_denied",
            "Tor control port is not queried by the readiness scaffold.",
        )
    }

    pub fn evaluate_tor_socks_probe_placeholder(
    ) -> TorRuntimeReadinessFromLocalProcessPlaceholderResult {
        label_only_result(
            TorRuntimeReadinessFromLocalProcessState::ManualValidationRequired,
            TorRuntimeReadinessFromLocalProcessDecision::Block,
            "tor_socks_probe_denied",
            "SOCKS port is not probed by the readiness scaffold.",
        )
    }

    pub fn evaluate_tor_readiness_unlock_placeholder(
    ) -> TorRuntimeReadinessFromLocalProcessPlaceholderResult {
        label_only_result(
            TorRuntimeReadinessFromLocalProcessState::NotReady,
            TorRuntimeReadinessFromLocalProcessDecision::Deny,
            "tor_readiness_unlock_denied",
            "Readiness does not unlock CEF proxy apply or external browsing.",
        )
    }
}

fn label_only_result(
    state: TorRuntimeReadinessFromLocalProcessState,
    decision: TorRuntimeReadinessFromLocalProcessDecision,
    reason_code: &'static str,
    user_safe_message: &'static str,
) -> TorRuntimeReadinessFromLocalProcessPlaceholderResult {
    TorRuntimeReadinessFromLocalProcessPlaceholderResult {
        state,
        decision,
        reason_code,
        user_safe_message,
        placeholder_only: true,
        live_process_observed: false,
        process_output_parsed: false,
        bootstrap_progress_parsed: false,
        control_port_queried: false,
        socks_port_probed: false,
        readiness_derived_from_live_process: false,
        cef_proxy_apply_unlocked: false,
        external_browsing_unlocked: false,
        network_validation_performed: false,
    }
}

fn derive_readiness_state(
    explicit_opt_in: bool,
    binary_met: bool,
    launch_met: bool,
    supervision_planned: bool,
) -> TorRuntimeReadinessFromLocalProcessState {
    if !explicit_opt_in {
        return TorRuntimeReadinessFromLocalProcessState::NotReady;
    }
    if !binary_met || !launch_met || !supervision_planned {
        return TorRuntimeReadinessFromLocalProcessState::SupervisionRequired;
    }
    TorRuntimeReadinessFromLocalProcessState::LiveProcessRequired
}

/// Plans Tor readiness-from-local-process labels without observing or spawning Tor.
pub fn plan_tor_runtime_readiness_from_local_process(
) -> TorRuntimeReadinessFromLocalProcessDiagnostics {
    let binary = plan_tor_runtime_local_binary_detection();
    let command = plan_tor_opt_in_launch_command();
    let supervision = plan_tor_runtime_opt_in_process_supervision();

    let binary_met =
        binary.tor_local_binary_detection_enabled && binary.tor_binary_path_label == "detected";
    let launch_met = command.tor_opt_in_launch_command_scaffold_enabled;
    let supervision_planned =
        supervision.tor_opt_in_process_supervision_state == "supervision_planned";
    let explicit_opt_in = tor_runtime_tests_enabled();

    let state =
        derive_readiness_state(explicit_opt_in, binary_met, launch_met, supervision_planned);

    TorRuntimeReadinessFromLocalProcessDiagnostics {
        tor_readiness_from_local_process_enabled: DEFAULT_TOR_READINESS_FROM_LOCAL_PROCESS_ENABLED,
        tor_readiness_from_local_process_diagnostics_only:
            DEFAULT_TOR_READINESS_FROM_LOCAL_PROCESS_DIAGNOSTICS_ONLY,
        tor_readiness_from_local_process_enabled_by_default:
            DEFAULT_TOR_READINESS_FROM_LOCAL_PROCESS_ENABLED_BY_DEFAULT,
        tor_readiness_from_local_process_state: if !explicit_opt_in {
            DEFAULT_TOR_READINESS_FROM_LOCAL_PROCESS_STATE
        } else {
            state.as_str()
        },
        tor_readiness_from_local_process_decision:
            DEFAULT_TOR_READINESS_FROM_LOCAL_PROCESS_DECISION,
        tor_readiness_from_local_process_requires_explicit_opt_in:
            DEFAULT_TOR_READINESS_FROM_LOCAL_PROCESS_REQUIRES_EXPLICIT_OPT_IN,
        tor_readiness_from_local_process_requires_process_supervision:
            DEFAULT_TOR_READINESS_FROM_LOCAL_PROCESS_REQUIRES_PROCESS_SUPERVISION,
        tor_readiness_from_local_process_requires_binary_detection:
            DEFAULT_TOR_READINESS_FROM_LOCAL_PROCESS_REQUIRES_BINARY_DETECTION,
        tor_readiness_from_local_process_requires_launch_command:
            DEFAULT_TOR_READINESS_FROM_LOCAL_PROCESS_REQUIRES_LAUNCH_COMMAND,
        tor_live_process_observed: DEFAULT_TOR_LIVE_PROCESS_OBSERVED,
        tor_process_output_parsed: DEFAULT_TOR_PROCESS_OUTPUT_PARSED,
        tor_bootstrap_progress_parsed: DEFAULT_TOR_BOOTSTRAP_PROGRESS_PARSED,
        tor_control_port_queried: DEFAULT_TOR_CONTROL_PORT_QUERIED,
        tor_socks_port_probed: DEFAULT_TOR_SOCKS_PORT_PROBED,
        tor_readiness_label: DEFAULT_TOR_READINESS_LABEL,
        tor_readiness_derived_from_live_process: DEFAULT_TOR_READINESS_DERIVED_FROM_LIVE_PROCESS,
        network_validation_performed: DEFAULT_TOR_LAUNCH_NETWORK_VALIDATION_PERFORMED,
        dns_leak_test_performed: DEFAULT_TOR_DNS_LEAK_TEST_PERFORMED,
        cef_proxy_apply_unlocked_by_readiness: DEFAULT_CEF_PROXY_APPLY_UNLOCKED_BY_READINESS,
        external_browsing_unlocked_by_readiness: DEFAULT_EXTERNAL_BROWSING_UNLOCKED_BY_READINESS,
        manual_validation_required: DEFAULT_TOR_MANUAL_VALIDATION_REQUIRED,
        tor_readiness_from_local_process_check_command:
            DEFAULT_TOR_READINESS_FROM_LOCAL_PROCESS_CHECK_COMMAND,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::runtime::BINARY_ENV_VAR;
    use crate::test_env_lock::env_test_lock;

    use crate::test_env_lock::ClearedTorRuntimeTestEnv;

    #[test]
    fn readiness_from_local_process_remains_not_live_by_default() {
        let _env = ClearedTorRuntimeTestEnv::new();

        let readiness = TorRuntimeReadinessFromLocalProcessDiagnostics::scaffold_defaults();
        assert!(readiness.is_disabled_and_inert_by_default());
        assert!(readiness.does_not_unlock_proxy_or_browsing());
        assert!(!readiness.tor_readiness_from_local_process_enabled_by_default);
        assert!(readiness.tor_readiness_from_local_process_diagnostics_only);
        assert!(readiness.tor_readiness_from_local_process_requires_explicit_opt_in);
        assert!(readiness.tor_readiness_from_local_process_requires_process_supervision);
        assert!(readiness.tor_readiness_from_local_process_requires_binary_detection);
        assert!(readiness.tor_readiness_from_local_process_requires_launch_command);
        assert!(!readiness.tor_live_process_observed);
        assert!(!readiness.tor_process_output_parsed);
        assert!(!readiness.tor_bootstrap_progress_parsed);
        assert!(!readiness.tor_control_port_queried);
        assert!(!readiness.tor_socks_port_probed);
        assert!(!readiness.tor_readiness_derived_from_live_process);
        assert!(!readiness.cef_proxy_apply_unlocked_by_readiness);
        assert!(!readiness.external_browsing_unlocked_by_readiness);
        assert_eq!(readiness.tor_readiness_label, "not_ready");
        assert_eq!(
            readiness.tor_readiness_from_local_process_state,
            "not_ready"
        );
        assert_eq!(
            readiness.tor_readiness_from_local_process_decision,
            "require_explicit_private_alpha_opt_in"
        );
        assert_eq!(
            readiness.tor_readiness_from_local_process_check_command,
            "tor-runtime-readiness-from-local-process-check"
        );
    }

    #[test]
    fn placeholder_evaluators_remain_label_only_without_live_process() {
        let readiness =
            TorRuntimeReadinessFromLocalProcessScaffold::evaluate_tor_readiness_from_local_process_placeholder(
            );
        assert!(!readiness.live_process_observed);
        assert!(!readiness.readiness_derived_from_live_process);
        assert_eq!(
            readiness.decision,
            TorRuntimeReadinessFromLocalProcessDecision::RequireExplicitPrivateAlphaOptIn
        );

        let observation =
            TorRuntimeReadinessFromLocalProcessScaffold::evaluate_tor_live_process_observation_placeholder(
            );
        assert!(!observation.live_process_observed);

        let bootstrap =
            TorRuntimeReadinessFromLocalProcessScaffold::evaluate_tor_bootstrap_parse_placeholder();
        assert!(!bootstrap.bootstrap_progress_parsed);

        let control =
            TorRuntimeReadinessFromLocalProcessScaffold::evaluate_tor_control_port_query_placeholder(
            );
        assert!(!control.control_port_queried);

        let socks =
            TorRuntimeReadinessFromLocalProcessScaffold::evaluate_tor_socks_probe_placeholder();
        assert!(!socks.socks_port_probed);

        let unlock =
            TorRuntimeReadinessFromLocalProcessScaffold::evaluate_tor_readiness_unlock_placeholder(
            );
        assert!(!unlock.cef_proxy_apply_unlocked);
        assert!(!unlock.external_browsing_unlocked);
    }

    #[test]
    fn live_process_required_when_prerequisites_met_and_opted_in() {
        let _lock = env_test_lock();
        let original_binary = std::env::var(BINARY_ENV_VAR).ok();
        let temp = std::env::temp_dir().join(format!(
            "ltor-readiness-from-process-{}",
            std::process::id()
        ));
        std::fs::write(&temp, b"").expect("temp file");
        std::env::set_var(BINARY_ENV_VAR, temp.to_string_lossy().as_ref());
        std::env::set_var("LTOR_RUN_TOR_RUNTIME_TESTS", "1");

        let readiness = plan_tor_runtime_readiness_from_local_process();

        std::env::remove_var("LTOR_RUN_TOR_RUNTIME_TESTS");
        match original_binary {
            Some(value) => std::env::set_var(BINARY_ENV_VAR, value),
            None => std::env::remove_var(BINARY_ENV_VAR),
        }
        let _ = std::fs::remove_file(temp);

        assert_eq!(
            readiness.tor_readiness_from_local_process_state,
            "live_process_required"
        );
        assert_eq!(readiness.tor_readiness_label, "not_ready");
        assert!(!readiness.tor_live_process_observed);
        assert!(!readiness.tor_readiness_derived_from_live_process);
    }
}
