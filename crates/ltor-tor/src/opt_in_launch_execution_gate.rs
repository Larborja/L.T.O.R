//! Opt-in Tor launch execution gate (diagnostics/check-only).
//!
//! Models the final explicit execution gate required before any future local/manual Tor
//! launch can occur. Does **not** launch Tor, execute Tor, spawn a process, connect,
//! query the control port, probe SOCKS, parse process output, apply CEF proxy settings,
//! or unlock external browsing.

use ltor_core::{
    DEFAULT_CEF_PROXY_APPLY_PERFORMED, DEFAULT_TOR_BINARY_BUNDLED, DEFAULT_TOR_BINARY_EXECUTED,
    DEFAULT_TOR_BOOTSTRAP_PROGRESS_PARSED, DEFAULT_TOR_CONNECT_ATTEMPTED,
    DEFAULT_TOR_CONTROL_PORT_QUERIED, DEFAULT_TOR_CONTROL_PORT_USED,
    DEFAULT_TOR_DNS_LEAK_TEST_PERFORMED, DEFAULT_TOR_LAUNCH_EXECUTION_ALLOWED_BY_DEFAULT,
    DEFAULT_TOR_LAUNCH_EXECUTION_REQUIRES_BINARY_DETECTION,
    DEFAULT_TOR_LAUNCH_EXECUTION_REQUIRES_EXPLICIT_OPT_IN,
    DEFAULT_TOR_LAUNCH_EXECUTION_REQUIRES_LAUNCH_COMMAND,
    DEFAULT_TOR_LAUNCH_EXECUTION_REQUIRES_MANUAL_VALIDATION,
    DEFAULT_TOR_LAUNCH_EXECUTION_REQUIRES_PROCESS_SUPERVISION,
    DEFAULT_TOR_LAUNCH_NETWORK_VALIDATION_PERFORMED, DEFAULT_TOR_LAUNCH_UNLOCKS_EXTERNAL_BROWSING,
    DEFAULT_TOR_MANUAL_VALIDATION_REQUIRED, DEFAULT_TOR_OPT_IN_LAUNCH_EXECUTION_GATE_CHECK_COMMAND,
    DEFAULT_TOR_OPT_IN_LAUNCH_EXECUTION_GATE_DECISION,
    DEFAULT_TOR_OPT_IN_LAUNCH_EXECUTION_GATE_DIAGNOSTICS_ONLY,
    DEFAULT_TOR_OPT_IN_LAUNCH_EXECUTION_GATE_ENABLED,
    DEFAULT_TOR_OPT_IN_LAUNCH_EXECUTION_GATE_ENABLED_BY_DEFAULT,
    DEFAULT_TOR_OPT_IN_LAUNCH_EXECUTION_GATE_STATE, DEFAULT_TOR_PROCESS_ID_ASSIGNED,
    DEFAULT_TOR_PROCESS_OUTPUT_PARSED, DEFAULT_TOR_PROCESS_SPAWNED,
    DEFAULT_TOR_PROCESS_STDERR_STREAMED, DEFAULT_TOR_PROCESS_STDOUT_STREAMED,
    DEFAULT_TOR_READINESS_DERIVED_FROM_LIVE_PROCESS, DEFAULT_TOR_SOCKS_PORT_PROBED,
};

use crate::{
    plan_tor_opt_in_launch_command, plan_tor_runtime_local_binary_detection,
    plan_tor_runtime_opt_in_process_supervision, plan_tor_runtime_readiness_from_local_process,
    tor_runtime_tests_enabled,
};

/// Opt-in Tor launch execution gate lifecycle state (planning only; no execution).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorRuntimeOptInLaunchExecutionGateState {
    Disabled,
    ExplicitOptInRequired,
    BinaryDetectionRequired,
    LaunchCommandRequired,
    ProcessSupervisionRequired,
    ManualValidationRequired,
    ExecutionBlockedByDefault,
    Unknown,
}

impl TorRuntimeOptInLaunchExecutionGateState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Disabled => "disabled",
            Self::ExplicitOptInRequired => "explicit_opt_in_required",
            Self::BinaryDetectionRequired => "binary_detection_required",
            Self::LaunchCommandRequired => "launch_command_required",
            Self::ProcessSupervisionRequired => "process_supervision_required",
            Self::ManualValidationRequired => "manual_validation_required",
            Self::ExecutionBlockedByDefault => "execution_blocked_by_default",
            Self::Unknown => "unknown",
        }
    }
}

/// Opt-in Tor launch execution gate decision for placeholder evaluation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorRuntimeOptInLaunchExecutionGateDecision {
    Deny,
    Block,
    DiagnosticsOnly,
    RequireExplicitPrivateAlphaOptIn,
    AllowFutureExecutionOnlyAfterAllManualGates,
}

impl TorRuntimeOptInLaunchExecutionGateDecision {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Deny => "deny",
            Self::Block => "block",
            Self::DiagnosticsOnly => "diagnostics_only",
            Self::RequireExplicitPrivateAlphaOptIn => "require_explicit_private_alpha_opt_in",
            Self::AllowFutureExecutionOnlyAfterAllManualGates => {
                "allow_future_execution_only_after_all_manual_gates"
            }
        }
    }
}

/// Result from placeholder Tor launch execution gate evaluation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorRuntimeOptInLaunchExecutionGatePlaceholderResult {
    pub state: TorRuntimeOptInLaunchExecutionGateState,
    pub decision: TorRuntimeOptInLaunchExecutionGateDecision,
    pub reason_code: &'static str,
    pub user_safe_message: &'static str,
    pub placeholder_only: bool,
    pub binary_executed: bool,
    pub process_spawned: bool,
    pub process_id_assigned: bool,
    pub stdout_streamed: bool,
    pub stderr_streamed: bool,
    pub process_output_parsed: bool,
    pub bootstrap_progress_parsed: bool,
    pub readiness_derived_from_live_process: bool,
    pub control_port_used: bool,
    pub control_port_queried: bool,
    pub socks_port_probed: bool,
    pub execution_allowed: bool,
    pub external_browsing_unlocked: bool,
    pub cef_proxy_apply_performed: bool,
    pub network_validation_performed: bool,
}

/// CI-safe opt-in Tor launch execution gate diagnostics (no execution, spawn, or network).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorRuntimeOptInLaunchExecutionGateDiagnostics {
    pub tor_opt_in_launch_execution_gate_enabled: bool,
    pub tor_opt_in_launch_execution_gate_diagnostics_only: bool,
    pub tor_opt_in_launch_execution_gate_enabled_by_default: bool,
    pub tor_opt_in_launch_execution_gate_state: &'static str,
    pub tor_opt_in_launch_execution_gate_decision: &'static str,
    pub tor_launch_execution_requires_explicit_opt_in: bool,
    pub tor_launch_execution_requires_binary_detection: bool,
    pub tor_launch_execution_requires_launch_command: bool,
    pub tor_launch_execution_requires_process_supervision: bool,
    pub tor_launch_execution_requires_manual_validation: bool,
    pub tor_launch_execution_allowed_by_default: bool,
    pub tor_binary_executed: bool,
    pub tor_process_spawned: bool,
    pub tor_process_id_assigned: bool,
    pub tor_process_stdout_streamed: bool,
    pub tor_process_stderr_streamed: bool,
    pub tor_process_output_parsed: bool,
    pub tor_bootstrap_progress_parsed: bool,
    pub tor_readiness_derived_from_live_process: bool,
    pub tor_control_port_used: bool,
    pub tor_control_port_queried: bool,
    pub tor_socks_port_probed: bool,
    pub network_validation_performed: bool,
    pub dns_leak_test_performed: bool,
    pub cef_proxy_apply_performed: bool,
    pub external_browsing_unlocked: bool,
    pub manual_validation_required: bool,
    pub tor_binary_detection_prerequisite_met: bool,
    pub tor_launch_command_prerequisite_met: bool,
    pub tor_process_supervision_prerequisite_met: bool,
    pub tor_readiness_from_local_process_not_live: bool,
    pub tor_opt_in_launch_execution_gate_check_command: &'static str,
}

impl TorRuntimeOptInLaunchExecutionGateDiagnostics {
    pub fn scaffold_defaults() -> Self {
        plan_tor_runtime_opt_in_launch_execution_gate()
    }

    pub fn is_disabled_and_inert_by_default(&self) -> bool {
        self.tor_opt_in_launch_execution_gate_enabled
            && !self.tor_opt_in_launch_execution_gate_enabled_by_default
            && self.tor_opt_in_launch_execution_gate_diagnostics_only
            && self.tor_launch_execution_requires_explicit_opt_in
            && self.tor_launch_execution_requires_binary_detection
            && self.tor_launch_execution_requires_launch_command
            && self.tor_launch_execution_requires_process_supervision
            && self.tor_launch_execution_requires_manual_validation
            && !self.tor_launch_execution_allowed_by_default
            && !self.tor_binary_executed
            && !self.tor_process_spawned
            && !self.tor_process_id_assigned
            && !self.tor_process_stdout_streamed
            && !self.tor_process_stderr_streamed
            && !self.tor_process_output_parsed
            && !self.tor_bootstrap_progress_parsed
            && !self.tor_readiness_derived_from_live_process
            && !self.tor_control_port_used
            && !self.tor_control_port_queried
            && !self.tor_socks_port_probed
            && !self.network_validation_performed
            && !self.dns_leak_test_performed
            && !self.cef_proxy_apply_performed
            && !self.external_browsing_unlocked
            && self.manual_validation_required
            && self.tor_readiness_from_local_process_not_live
    }

    pub fn prerequisites_documented_but_execution_blocked(&self) -> bool {
        self.tor_launch_execution_requires_binary_detection
            && self.tor_launch_execution_requires_launch_command
            && self.tor_launch_execution_requires_process_supervision
            && !self.tor_launch_execution_allowed_by_default
            && !self.tor_binary_executed
            && !self.tor_process_spawned
    }
}

pub struct TorRuntimeOptInLaunchExecutionGateScaffold;

impl TorRuntimeOptInLaunchExecutionGateScaffold {
    pub fn evaluate_tor_launch_execution_gate_placeholder(
    ) -> TorRuntimeOptInLaunchExecutionGatePlaceholderResult {
        gate_only_result(
            TorRuntimeOptInLaunchExecutionGateState::ExplicitOptInRequired,
            TorRuntimeOptInLaunchExecutionGateDecision::RequireExplicitPrivateAlphaOptIn,
            "tor_launch_execution_gate_disabled_by_default",
            "Opt-in Tor launch execution gate is scaffold-only and disabled by default.",
        )
    }

    pub fn evaluate_tor_launch_execution_prerequisites_placeholder(
    ) -> TorRuntimeOptInLaunchExecutionGatePlaceholderResult {
        gate_only_result(
            TorRuntimeOptInLaunchExecutionGateState::ProcessSupervisionRequired,
            TorRuntimeOptInLaunchExecutionGateDecision::DiagnosticsOnly,
            "tor_launch_execution_prerequisites_required",
            "Binary detection, launch command planning, and process supervision are prerequisites.",
        )
    }

    pub fn evaluate_tor_launch_execution_binary_placeholder(
    ) -> TorRuntimeOptInLaunchExecutionGatePlaceholderResult {
        gate_only_result(
            TorRuntimeOptInLaunchExecutionGateState::ManualValidationRequired,
            TorRuntimeOptInLaunchExecutionGateDecision::Deny,
            "tor_binary_execution_denied",
            "Tor binary is not executed by the launch execution gate scaffold.",
        )
    }

    pub fn evaluate_tor_launch_execution_process_placeholder(
    ) -> TorRuntimeOptInLaunchExecutionGatePlaceholderResult {
        gate_only_result(
            TorRuntimeOptInLaunchExecutionGateState::ExecutionBlockedByDefault,
            TorRuntimeOptInLaunchExecutionGateDecision::Deny,
            "tor_process_spawn_denied",
            "Tor process is not spawned by the launch execution gate scaffold.",
        )
    }

    pub fn evaluate_tor_launch_execution_control_port_placeholder(
    ) -> TorRuntimeOptInLaunchExecutionGatePlaceholderResult {
        gate_only_result(
            TorRuntimeOptInLaunchExecutionGateState::ManualValidationRequired,
            TorRuntimeOptInLaunchExecutionGateDecision::Block,
            "tor_control_port_query_denied",
            "Tor control port is not used or queried by the launch execution gate scaffold.",
        )
    }

    pub fn evaluate_tor_launch_execution_unlock_placeholder(
    ) -> TorRuntimeOptInLaunchExecutionGatePlaceholderResult {
        gate_only_result(
            TorRuntimeOptInLaunchExecutionGateState::ExecutionBlockedByDefault,
            TorRuntimeOptInLaunchExecutionGateDecision::Deny,
            "tor_launch_execution_unlock_denied",
            "Launch execution does not unlock CEF proxy apply or external browsing.",
        )
    }
}

fn gate_only_result(
    state: TorRuntimeOptInLaunchExecutionGateState,
    decision: TorRuntimeOptInLaunchExecutionGateDecision,
    reason_code: &'static str,
    user_safe_message: &'static str,
) -> TorRuntimeOptInLaunchExecutionGatePlaceholderResult {
    TorRuntimeOptInLaunchExecutionGatePlaceholderResult {
        state,
        decision,
        reason_code,
        user_safe_message,
        placeholder_only: true,
        binary_executed: false,
        process_spawned: false,
        process_id_assigned: false,
        stdout_streamed: false,
        stderr_streamed: false,
        process_output_parsed: false,
        bootstrap_progress_parsed: false,
        readiness_derived_from_live_process: false,
        control_port_used: false,
        control_port_queried: false,
        socks_port_probed: false,
        execution_allowed: false,
        external_browsing_unlocked: false,
        cef_proxy_apply_performed: false,
        network_validation_performed: false,
    }
}

fn derive_gate_state(
    explicit_opt_in: bool,
    binary_met: bool,
    launch_met: bool,
    supervision_met: bool,
    readiness_not_live: bool,
) -> TorRuntimeOptInLaunchExecutionGateState {
    if !explicit_opt_in {
        return TorRuntimeOptInLaunchExecutionGateState::ExplicitOptInRequired;
    }
    if !binary_met {
        return TorRuntimeOptInLaunchExecutionGateState::BinaryDetectionRequired;
    }
    if !launch_met {
        return TorRuntimeOptInLaunchExecutionGateState::LaunchCommandRequired;
    }
    if !supervision_met {
        return TorRuntimeOptInLaunchExecutionGateState::ProcessSupervisionRequired;
    }
    if readiness_not_live {
        return TorRuntimeOptInLaunchExecutionGateState::ManualValidationRequired;
    }
    TorRuntimeOptInLaunchExecutionGateState::ExecutionBlockedByDefault
}

/// Plans opt-in Tor launch execution gate labels without executing or spawning Tor.
pub fn plan_tor_runtime_opt_in_launch_execution_gate(
) -> TorRuntimeOptInLaunchExecutionGateDiagnostics {
    let binary = plan_tor_runtime_local_binary_detection();
    let command = plan_tor_opt_in_launch_command();
    let supervision = plan_tor_runtime_opt_in_process_supervision();
    let readiness = plan_tor_runtime_readiness_from_local_process();

    let binary_met =
        binary.tor_local_binary_detection_enabled && binary.tor_binary_path_label == "detected";
    let launch_met = command.tor_opt_in_launch_command_scaffold_enabled;
    let supervision_met = supervision.tor_opt_in_process_supervision_state == "supervision_planned";
    let readiness_not_live = !readiness.tor_readiness_derived_from_live_process
        && readiness.tor_readiness_label == "not_ready";
    let explicit_opt_in = tor_runtime_tests_enabled();

    let state = derive_gate_state(
        explicit_opt_in,
        binary_met,
        launch_met,
        supervision_met,
        readiness_not_live,
    );

    TorRuntimeOptInLaunchExecutionGateDiagnostics {
        tor_opt_in_launch_execution_gate_enabled: DEFAULT_TOR_OPT_IN_LAUNCH_EXECUTION_GATE_ENABLED,
        tor_opt_in_launch_execution_gate_diagnostics_only:
            DEFAULT_TOR_OPT_IN_LAUNCH_EXECUTION_GATE_DIAGNOSTICS_ONLY,
        tor_opt_in_launch_execution_gate_enabled_by_default:
            DEFAULT_TOR_OPT_IN_LAUNCH_EXECUTION_GATE_ENABLED_BY_DEFAULT,
        tor_opt_in_launch_execution_gate_state: if !explicit_opt_in {
            DEFAULT_TOR_OPT_IN_LAUNCH_EXECUTION_GATE_STATE
        } else {
            state.as_str()
        },
        tor_opt_in_launch_execution_gate_decision:
            DEFAULT_TOR_OPT_IN_LAUNCH_EXECUTION_GATE_DECISION,
        tor_launch_execution_requires_explicit_opt_in:
            DEFAULT_TOR_LAUNCH_EXECUTION_REQUIRES_EXPLICIT_OPT_IN,
        tor_launch_execution_requires_binary_detection:
            DEFAULT_TOR_LAUNCH_EXECUTION_REQUIRES_BINARY_DETECTION,
        tor_launch_execution_requires_launch_command:
            DEFAULT_TOR_LAUNCH_EXECUTION_REQUIRES_LAUNCH_COMMAND,
        tor_launch_execution_requires_process_supervision:
            DEFAULT_TOR_LAUNCH_EXECUTION_REQUIRES_PROCESS_SUPERVISION,
        tor_launch_execution_requires_manual_validation:
            DEFAULT_TOR_LAUNCH_EXECUTION_REQUIRES_MANUAL_VALIDATION,
        tor_launch_execution_allowed_by_default: DEFAULT_TOR_LAUNCH_EXECUTION_ALLOWED_BY_DEFAULT,
        tor_binary_executed: DEFAULT_TOR_BINARY_EXECUTED,
        tor_process_spawned: DEFAULT_TOR_PROCESS_SPAWNED,
        tor_process_id_assigned: DEFAULT_TOR_PROCESS_ID_ASSIGNED,
        tor_process_stdout_streamed: DEFAULT_TOR_PROCESS_STDOUT_STREAMED,
        tor_process_stderr_streamed: DEFAULT_TOR_PROCESS_STDERR_STREAMED,
        tor_process_output_parsed: DEFAULT_TOR_PROCESS_OUTPUT_PARSED,
        tor_bootstrap_progress_parsed: DEFAULT_TOR_BOOTSTRAP_PROGRESS_PARSED,
        tor_readiness_derived_from_live_process: DEFAULT_TOR_READINESS_DERIVED_FROM_LIVE_PROCESS,
        tor_control_port_used: DEFAULT_TOR_CONTROL_PORT_USED,
        tor_control_port_queried: DEFAULT_TOR_CONTROL_PORT_QUERIED,
        tor_socks_port_probed: DEFAULT_TOR_SOCKS_PORT_PROBED,
        network_validation_performed: DEFAULT_TOR_LAUNCH_NETWORK_VALIDATION_PERFORMED,
        dns_leak_test_performed: DEFAULT_TOR_DNS_LEAK_TEST_PERFORMED,
        cef_proxy_apply_performed: DEFAULT_CEF_PROXY_APPLY_PERFORMED,
        external_browsing_unlocked: DEFAULT_TOR_LAUNCH_UNLOCKS_EXTERNAL_BROWSING,
        manual_validation_required: DEFAULT_TOR_MANUAL_VALIDATION_REQUIRED,
        tor_binary_detection_prerequisite_met: binary_met,
        tor_launch_command_prerequisite_met: launch_met,
        tor_process_supervision_prerequisite_met: supervision_met,
        tor_readiness_from_local_process_not_live: readiness_not_live,
        tor_opt_in_launch_execution_gate_check_command:
            DEFAULT_TOR_OPT_IN_LAUNCH_EXECUTION_GATE_CHECK_COMMAND,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::runtime::BINARY_ENV_VAR;
    use crate::test_env_lock::env_test_lock;

    #[test]
    fn opt_in_launch_execution_gate_remains_disabled_and_inert_by_default() {
        if std::env::var(BINARY_ENV_VAR).is_ok() {
            return;
        }

        let gate = TorRuntimeOptInLaunchExecutionGateDiagnostics::scaffold_defaults();
        assert!(gate.is_disabled_and_inert_by_default());
        assert!(gate.prerequisites_documented_but_execution_blocked());
        assert!(!gate.tor_opt_in_launch_execution_gate_enabled_by_default);
        assert!(gate.tor_opt_in_launch_execution_gate_diagnostics_only);
        assert!(gate.tor_launch_execution_requires_explicit_opt_in);
        assert!(gate.tor_launch_execution_requires_binary_detection);
        assert!(gate.tor_launch_execution_requires_launch_command);
        assert!(gate.tor_launch_execution_requires_process_supervision);
        assert!(gate.tor_launch_execution_requires_manual_validation);
        assert!(!gate.tor_launch_execution_allowed_by_default);
        assert!(!gate.tor_binary_executed);
        assert!(!gate.tor_process_spawned);
        assert!(!gate.tor_process_id_assigned);
        assert!(!gate.tor_process_stdout_streamed);
        assert!(!gate.tor_process_stderr_streamed);
        assert!(!gate.tor_process_output_parsed);
        assert!(!gate.tor_bootstrap_progress_parsed);
        assert!(!gate.tor_readiness_derived_from_live_process);
        assert!(!gate.tor_control_port_used);
        assert!(!gate.tor_control_port_queried);
        assert!(!gate.tor_socks_port_probed);
        assert!(!gate.cef_proxy_apply_performed);
        assert!(!gate.external_browsing_unlocked);
        assert!(gate.tor_readiness_from_local_process_not_live);
        assert_eq!(
            gate.tor_opt_in_launch_execution_gate_state,
            "explicit_opt_in_required"
        );
        assert_eq!(
            gate.tor_opt_in_launch_execution_gate_decision,
            "require_explicit_private_alpha_opt_in"
        );
        assert_eq!(
            gate.tor_opt_in_launch_execution_gate_check_command,
            "tor-runtime-opt-in-launch-execution-gate-check"
        );
        assert!(!DEFAULT_TOR_BINARY_BUNDLED);
        assert!(!DEFAULT_TOR_CONNECT_ATTEMPTED);
    }

    #[test]
    fn placeholder_evaluators_remain_gate_only_without_execution() {
        let gate =
            TorRuntimeOptInLaunchExecutionGateScaffold::evaluate_tor_launch_execution_gate_placeholder(
            );
        assert!(!gate.binary_executed);
        assert!(!gate.execution_allowed);
        assert_eq!(
            gate.decision,
            TorRuntimeOptInLaunchExecutionGateDecision::RequireExplicitPrivateAlphaOptIn
        );

        let binary =
            TorRuntimeOptInLaunchExecutionGateScaffold::evaluate_tor_launch_execution_binary_placeholder(
            );
        assert!(!binary.binary_executed);
        assert_eq!(
            binary.decision,
            TorRuntimeOptInLaunchExecutionGateDecision::Deny
        );

        let process =
            TorRuntimeOptInLaunchExecutionGateScaffold::evaluate_tor_launch_execution_process_placeholder(
            );
        assert!(!process.process_spawned);
        assert!(!process.process_id_assigned);

        let control =
            TorRuntimeOptInLaunchExecutionGateScaffold::evaluate_tor_launch_execution_control_port_placeholder(
            );
        assert!(!control.control_port_used);
        assert!(!control.control_port_queried);
        assert!(!control.socks_port_probed);

        let unlock =
            TorRuntimeOptInLaunchExecutionGateScaffold::evaluate_tor_launch_execution_unlock_placeholder(
            );
        assert!(!unlock.cef_proxy_apply_performed);
        assert!(!unlock.external_browsing_unlocked);
    }

    #[test]
    fn execution_blocked_when_prerequisites_met_and_opted_in() {
        let _lock = env_test_lock();
        let original_binary = std::env::var(BINARY_ENV_VAR).ok();
        let temp =
            std::env::temp_dir().join(format!("ltor-exec-gate-present-{}", std::process::id()));
        std::fs::write(&temp, b"").expect("temp file");
        std::env::set_var(BINARY_ENV_VAR, temp.to_string_lossy().as_ref());
        std::env::set_var("LTOR_RUN_TOR_RUNTIME_TESTS", "1");

        let gate = plan_tor_runtime_opt_in_launch_execution_gate();

        std::env::remove_var("LTOR_RUN_TOR_RUNTIME_TESTS");
        match original_binary {
            Some(value) => std::env::set_var(BINARY_ENV_VAR, value),
            None => std::env::remove_var(BINARY_ENV_VAR),
        }
        let _ = std::fs::remove_file(temp);

        assert!(gate.tor_binary_detection_prerequisite_met);
        assert!(gate.tor_launch_command_prerequisite_met);
        assert!(gate.tor_process_supervision_prerequisite_met);
        assert!(gate.tor_readiness_from_local_process_not_live);
        assert_eq!(
            gate.tor_opt_in_launch_execution_gate_state,
            "manual_validation_required"
        );
        assert!(!gate.tor_launch_execution_allowed_by_default);
        assert!(!gate.tor_binary_executed);
        assert!(!gate.tor_process_spawned);
    }
}
