//! Tor runtime private-alpha local execution gate (diagnostics/check-only).
//!
//! Models the final explicit gate before any future live local Tor execution.
//! Does **not** execute Tor, spawn a process, connect, observe a live process, parse
//! output, query the control port, probe SOCKS, apply CEF proxy settings, or unlock
//! external browsing.

use ltor_core::{
    DEFAULT_CEF_PROXY_APPLY_PERFORMED, DEFAULT_CLEARNET_FALLBACK_ALLOWED,
    DEFAULT_PROXY_BYPASS_ALLOWED, DEFAULT_TOR_BINARY_BUNDLED, DEFAULT_TOR_BINARY_EXECUTED,
    DEFAULT_TOR_BOOTSTRAP_PROGRESS_PARSED, DEFAULT_TOR_CONNECT_ATTEMPTED,
    DEFAULT_TOR_CONTROL_PORT_QUERIED, DEFAULT_TOR_CONTROL_PORT_USED,
    DEFAULT_TOR_DNS_LEAK_TEST_PERFORMED, DEFAULT_TOR_LAUNCH_NETWORK_VALIDATION_PERFORMED,
    DEFAULT_TOR_LAUNCH_UNLOCKS_EXTERNAL_BROWSING,
    DEFAULT_TOR_MANUAL_LAUNCH_DNS_LEAK_WARNING_PRESENT,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_EXECUTION_ALLOWED_BY_DEFAULT,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_EXECUTION_GATE_CHECK_COMMAND,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_EXECUTION_GATE_DECISION,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_EXECUTION_GATE_DIAGNOSTICS_ONLY,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_EXECUTION_GATE_ENABLED,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_EXECUTION_GATE_ENABLED_BY_DEFAULT,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_EXECUTION_GATE_REQUIRES_BINARY_DETECTION,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_EXECUTION_GATE_REQUIRES_DESIGN_REVIEW,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_EXECUTION_GATE_REQUIRES_EXPLICIT_OPT_IN,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_EXECUTION_GATE_REQUIRES_LAUNCH_COMMAND,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_EXECUTION_GATE_REQUIRES_PROCESS_SUPERVISION,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_EXECUTION_GATE_STATE,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_EXECUTION_PERFORMED, DEFAULT_TOR_PROCESS_ID_ASSIGNED,
    DEFAULT_TOR_PROCESS_OUTPUT_PARSED, DEFAULT_TOR_PROCESS_RESTART_POLICY_ACTIVE,
    DEFAULT_TOR_PROCESS_SHUTDOWN_SIGNAL_SENT, DEFAULT_TOR_PROCESS_SPAWNED,
    DEFAULT_TOR_PROCESS_STDERR_STREAMED, DEFAULT_TOR_PROCESS_STDOUT_STREAMED,
    DEFAULT_TOR_READINESS_DERIVED_FROM_LIVE_PROCESS, DEFAULT_TOR_SOCKS_PORT_PROBED,
};

use crate::{
    plan_tor_opt_in_launch_command, plan_tor_runtime_local_binary_detection,
    plan_tor_runtime_opt_in_process_supervision,
    plan_tor_runtime_private_alpha_local_execution_design,
    plan_tor_runtime_readiness_from_local_process, tor_runtime_tests_enabled,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorRuntimePrivateAlphaLocalExecutionGateState {
    Disabled,
    ExplicitOptInRequired,
    DesignReviewRequired,
    PrerequisitesRequired,
    ManualValidationRequired,
    ExecutionBlockedByDefault,
    Unknown,
}

impl TorRuntimePrivateAlphaLocalExecutionGateState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Disabled => "disabled",
            Self::ExplicitOptInRequired => "explicit_opt_in_required",
            Self::DesignReviewRequired => "design_review_required",
            Self::PrerequisitesRequired => "prerequisites_required",
            Self::ManualValidationRequired => "manual_validation_required",
            Self::ExecutionBlockedByDefault => "execution_blocked_by_default",
            Self::Unknown => "unknown",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorRuntimePrivateAlphaLocalExecutionGateDecision {
    Deny,
    Block,
    DiagnosticsOnly,
    RequireExplicitPrivateAlphaOptIn,
    AllowFutureLocalExecutionOnlyAfterManualValidation,
}

impl TorRuntimePrivateAlphaLocalExecutionGateDecision {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Deny => "deny",
            Self::Block => "block",
            Self::DiagnosticsOnly => "diagnostics_only",
            Self::RequireExplicitPrivateAlphaOptIn => "require_explicit_private_alpha_opt_in",
            Self::AllowFutureLocalExecutionOnlyAfterManualValidation => {
                "allow_future_local_execution_only_after_manual_validation"
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorRuntimePrivateAlphaLocalExecutionGatePlaceholderResult {
    pub state: TorRuntimePrivateAlphaLocalExecutionGateState,
    pub decision: TorRuntimePrivateAlphaLocalExecutionGateDecision,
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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorRuntimePrivateAlphaLocalExecutionGateDiagnostics {
    pub tor_private_alpha_local_execution_gate_enabled: bool,
    pub tor_private_alpha_local_execution_gate_diagnostics_only: bool,
    pub tor_private_alpha_local_execution_gate_enabled_by_default: bool,
    pub tor_private_alpha_local_execution_gate_state: &'static str,
    pub tor_private_alpha_local_execution_gate_decision: &'static str,
    pub tor_private_alpha_local_execution_gate_requires_explicit_opt_in: bool,
    pub tor_private_alpha_local_execution_gate_requires_design_review: bool,
    pub tor_private_alpha_local_execution_gate_requires_binary_detection: bool,
    pub tor_private_alpha_local_execution_gate_requires_launch_command: bool,
    pub tor_private_alpha_local_execution_gate_requires_process_supervision: bool,
    pub tor_private_alpha_local_execution_allowed_by_default: bool,
    pub tor_private_alpha_local_execution_performed: bool,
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
    pub direct_clearnet_fallback_allowed: bool,
    pub proxy_bypass_allowed: bool,
    pub dns_leak_warning_present: bool,
    pub tor_local_execution_design_reviewed: bool,
    pub tor_binary_detection_prerequisite_met: bool,
    pub tor_launch_command_prerequisite_met: bool,
    pub tor_process_supervision_prerequisite_met: bool,
    pub tor_readiness_from_local_process_not_live: bool,
    pub tor_private_alpha_local_execution_gate_check_command: &'static str,
}

impl TorRuntimePrivateAlphaLocalExecutionGateDiagnostics {
    pub fn scaffold_defaults() -> Self {
        plan_tor_runtime_private_alpha_local_execution_gate()
    }

    pub fn is_disabled_and_inert_by_default(&self) -> bool {
        self.tor_private_alpha_local_execution_gate_enabled
            && !self.tor_private_alpha_local_execution_gate_enabled_by_default
            && self.tor_private_alpha_local_execution_gate_diagnostics_only
            && self.tor_private_alpha_local_execution_gate_requires_explicit_opt_in
            && self.tor_private_alpha_local_execution_gate_requires_design_review
            && self.tor_private_alpha_local_execution_gate_requires_binary_detection
            && self.tor_private_alpha_local_execution_gate_requires_launch_command
            && self.tor_private_alpha_local_execution_gate_requires_process_supervision
            && !self.tor_private_alpha_local_execution_allowed_by_default
            && !self.tor_private_alpha_local_execution_performed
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
            && !self.direct_clearnet_fallback_allowed
            && !self.proxy_bypass_allowed
            && self.dns_leak_warning_present
            && self.tor_local_execution_design_reviewed
            && self.tor_readiness_from_local_process_not_live
    }

    pub fn prerequisites_documented_but_execution_blocked(&self) -> bool {
        self.tor_private_alpha_local_execution_gate_requires_binary_detection
            && self.tor_private_alpha_local_execution_gate_requires_launch_command
            && self.tor_private_alpha_local_execution_gate_requires_process_supervision
            && !self.tor_private_alpha_local_execution_allowed_by_default
            && !self.tor_private_alpha_local_execution_performed
            && !self.tor_binary_executed
            && !self.tor_process_spawned
    }
}

pub struct TorRuntimePrivateAlphaLocalExecutionGateScaffold;

impl TorRuntimePrivateAlphaLocalExecutionGateScaffold {
    pub fn evaluate_tor_private_alpha_local_execution_gate_placeholder(
    ) -> TorRuntimePrivateAlphaLocalExecutionGatePlaceholderResult {
        gate_only_result(
            TorRuntimePrivateAlphaLocalExecutionGateState::ExplicitOptInRequired,
            TorRuntimePrivateAlphaLocalExecutionGateDecision::RequireExplicitPrivateAlphaOptIn,
            "tor_private_alpha_local_execution_gate_disabled_by_default",
            "Private-alpha local execution gate is scaffold-only and disabled by default.",
        )
    }

    pub fn evaluate_tor_private_alpha_local_execution_prerequisites_placeholder(
    ) -> TorRuntimePrivateAlphaLocalExecutionGatePlaceholderResult {
        gate_only_result(
            TorRuntimePrivateAlphaLocalExecutionGateState::PrerequisitesRequired,
            TorRuntimePrivateAlphaLocalExecutionGateDecision::DiagnosticsOnly,
            "tor_private_alpha_local_execution_prerequisites_required",
            "Design review, binary detection, launch command, and process supervision are prerequisites.",
        )
    }

    pub fn evaluate_tor_private_alpha_local_execution_binary_placeholder(
    ) -> TorRuntimePrivateAlphaLocalExecutionGatePlaceholderResult {
        gate_only_result(
            TorRuntimePrivateAlphaLocalExecutionGateState::ManualValidationRequired,
            TorRuntimePrivateAlphaLocalExecutionGateDecision::Deny,
            "tor_binary_execution_denied",
            "Tor binary is not executed by the local execution gate scaffold.",
        )
    }

    pub fn evaluate_tor_private_alpha_local_execution_process_placeholder(
    ) -> TorRuntimePrivateAlphaLocalExecutionGatePlaceholderResult {
        gate_only_result(
            TorRuntimePrivateAlphaLocalExecutionGateState::ExecutionBlockedByDefault,
            TorRuntimePrivateAlphaLocalExecutionGateDecision::Deny,
            "tor_process_spawn_denied",
            "Tor process is not spawned by the local execution gate scaffold.",
        )
    }

    pub fn evaluate_tor_private_alpha_local_execution_unlock_placeholder(
    ) -> TorRuntimePrivateAlphaLocalExecutionGatePlaceholderResult {
        gate_only_result(
            TorRuntimePrivateAlphaLocalExecutionGateState::ExecutionBlockedByDefault,
            TorRuntimePrivateAlphaLocalExecutionGateDecision::Deny,
            "tor_private_alpha_local_execution_unlock_denied",
            "Local execution gate does not unlock CEF proxy apply or external browsing.",
        )
    }
}

fn gate_only_result(
    state: TorRuntimePrivateAlphaLocalExecutionGateState,
    decision: TorRuntimePrivateAlphaLocalExecutionGateDecision,
    reason_code: &'static str,
    user_safe_message: &'static str,
) -> TorRuntimePrivateAlphaLocalExecutionGatePlaceholderResult {
    TorRuntimePrivateAlphaLocalExecutionGatePlaceholderResult {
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

fn design_review_met(
    design: &crate::TorRuntimePrivateAlphaLocalExecutionDesignDiagnostics,
) -> bool {
    design.tor_private_alpha_local_execution_design_prerequisites_documented
        && design.tor_private_alpha_local_execution_design_env_gates_documented
        && design.tor_private_alpha_local_execution_design_process_supervision_documented
        && design.tor_private_alpha_local_execution_design_shutdown_plan_documented
        && design.tor_private_alpha_local_execution_design_failure_modes_documented
        && design.tor_private_alpha_local_execution_design_rollback_plan_documented
        && design.tor_private_alpha_local_execution_design_validation_checklist_documented
}

fn derive_gate_state(
    explicit_opt_in: bool,
    design_met: bool,
    binary_met: bool,
    launch_met: bool,
    supervision_met: bool,
    readiness_not_live: bool,
) -> TorRuntimePrivateAlphaLocalExecutionGateState {
    if !explicit_opt_in {
        return TorRuntimePrivateAlphaLocalExecutionGateState::ExplicitOptInRequired;
    }
    if !design_met {
        return TorRuntimePrivateAlphaLocalExecutionGateState::DesignReviewRequired;
    }
    if !binary_met || !launch_met || !supervision_met {
        return TorRuntimePrivateAlphaLocalExecutionGateState::PrerequisitesRequired;
    }
    if readiness_not_live {
        return TorRuntimePrivateAlphaLocalExecutionGateState::ManualValidationRequired;
    }
    TorRuntimePrivateAlphaLocalExecutionGateState::ExecutionBlockedByDefault
}

/// Plans private-alpha local execution gate labels without executing or spawning Tor.
pub fn plan_tor_runtime_private_alpha_local_execution_gate(
) -> TorRuntimePrivateAlphaLocalExecutionGateDiagnostics {
    let design = plan_tor_runtime_private_alpha_local_execution_design();
    let binary = plan_tor_runtime_local_binary_detection();
    let command = plan_tor_opt_in_launch_command();
    let supervision = plan_tor_runtime_opt_in_process_supervision();
    let readiness = plan_tor_runtime_readiness_from_local_process();

    let design_met = design_review_met(&design);
    let binary_met =
        binary.tor_local_binary_detection_enabled && binary.tor_binary_path_label == "detected";
    let launch_met = command.tor_opt_in_launch_command_scaffold_enabled;
    let supervision_met = supervision.tor_opt_in_process_supervision_state == "supervision_planned";
    let readiness_not_live = !readiness.tor_readiness_derived_from_live_process
        && readiness.tor_readiness_label == "not_ready";
    let explicit_opt_in = tor_runtime_tests_enabled();

    let state = derive_gate_state(
        explicit_opt_in,
        design_met,
        binary_met,
        launch_met,
        supervision_met,
        readiness_not_live,
    );

    TorRuntimePrivateAlphaLocalExecutionGateDiagnostics {
        tor_private_alpha_local_execution_gate_enabled:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_EXECUTION_GATE_ENABLED,
        tor_private_alpha_local_execution_gate_diagnostics_only:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_EXECUTION_GATE_DIAGNOSTICS_ONLY,
        tor_private_alpha_local_execution_gate_enabled_by_default:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_EXECUTION_GATE_ENABLED_BY_DEFAULT,
        tor_private_alpha_local_execution_gate_state: if !explicit_opt_in {
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_EXECUTION_GATE_STATE
        } else {
            state.as_str()
        },
        tor_private_alpha_local_execution_gate_decision:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_EXECUTION_GATE_DECISION,
        tor_private_alpha_local_execution_gate_requires_explicit_opt_in:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_EXECUTION_GATE_REQUIRES_EXPLICIT_OPT_IN,
        tor_private_alpha_local_execution_gate_requires_design_review:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_EXECUTION_GATE_REQUIRES_DESIGN_REVIEW,
        tor_private_alpha_local_execution_gate_requires_binary_detection:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_EXECUTION_GATE_REQUIRES_BINARY_DETECTION,
        tor_private_alpha_local_execution_gate_requires_launch_command:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_EXECUTION_GATE_REQUIRES_LAUNCH_COMMAND,
        tor_private_alpha_local_execution_gate_requires_process_supervision:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_EXECUTION_GATE_REQUIRES_PROCESS_SUPERVISION,
        tor_private_alpha_local_execution_allowed_by_default:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_EXECUTION_ALLOWED_BY_DEFAULT,
        tor_private_alpha_local_execution_performed:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_EXECUTION_PERFORMED,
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
        direct_clearnet_fallback_allowed: DEFAULT_CLEARNET_FALLBACK_ALLOWED,
        proxy_bypass_allowed: DEFAULT_PROXY_BYPASS_ALLOWED,
        dns_leak_warning_present: DEFAULT_TOR_MANUAL_LAUNCH_DNS_LEAK_WARNING_PRESENT,
        tor_local_execution_design_reviewed: design_met,
        tor_binary_detection_prerequisite_met: binary_met,
        tor_launch_command_prerequisite_met: launch_met,
        tor_process_supervision_prerequisite_met: supervision_met,
        tor_readiness_from_local_process_not_live: readiness_not_live,
        tor_private_alpha_local_execution_gate_check_command:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_EXECUTION_GATE_CHECK_COMMAND,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::runtime::BINARY_ENV_VAR;
    use crate::test_env_lock::env_test_lock;

    #[test]
    fn private_alpha_local_execution_gate_remains_disabled_and_inert_by_default() {
        let _lock = env_test_lock();
        let original_tests = std::env::var("LTOR_RUN_TOR_RUNTIME_TESTS").ok();
        let original_binary = std::env::var(BINARY_ENV_VAR).ok();
        std::env::remove_var("LTOR_RUN_TOR_RUNTIME_TESTS");
        std::env::remove_var(BINARY_ENV_VAR);

        let gate = TorRuntimePrivateAlphaLocalExecutionGateDiagnostics::scaffold_defaults();
        assert!(gate.is_disabled_and_inert_by_default());
        assert!(gate.prerequisites_documented_but_execution_blocked());
        assert!(!gate.tor_private_alpha_local_execution_gate_enabled_by_default);
        assert!(gate.tor_private_alpha_local_execution_gate_diagnostics_only);
        assert!(gate.tor_private_alpha_local_execution_gate_requires_explicit_opt_in);
        assert!(gate.tor_private_alpha_local_execution_gate_requires_design_review);
        assert!(gate.tor_private_alpha_local_execution_gate_requires_binary_detection);
        assert!(gate.tor_private_alpha_local_execution_gate_requires_launch_command);
        assert!(gate.tor_private_alpha_local_execution_gate_requires_process_supervision);
        assert!(!gate.tor_private_alpha_local_execution_allowed_by_default);
        assert!(!gate.tor_private_alpha_local_execution_performed);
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
        assert!(gate.tor_local_execution_design_reviewed);
        assert!(gate.tor_readiness_from_local_process_not_live);
        assert_eq!(
            gate.tor_private_alpha_local_execution_gate_state,
            "explicit_opt_in_required"
        );
        assert_eq!(
            gate.tor_private_alpha_local_execution_gate_decision,
            "require_explicit_private_alpha_opt_in"
        );
        assert_eq!(
            gate.tor_private_alpha_local_execution_gate_check_command,
            "tor-runtime-private-alpha-local-execution-gate-check"
        );
        assert!(!DEFAULT_TOR_BINARY_BUNDLED);
        assert!(!DEFAULT_TOR_CONNECT_ATTEMPTED);
        assert!(!DEFAULT_TOR_PROCESS_RESTART_POLICY_ACTIVE);
        assert!(!DEFAULT_TOR_PROCESS_SHUTDOWN_SIGNAL_SENT);

        match original_tests {
            Some(value) => std::env::set_var("LTOR_RUN_TOR_RUNTIME_TESTS", value),
            None => std::env::remove_var("LTOR_RUN_TOR_RUNTIME_TESTS"),
        }
        match original_binary {
            Some(value) => std::env::set_var(BINARY_ENV_VAR, value),
            None => std::env::remove_var(BINARY_ENV_VAR),
        }
    }

    #[test]
    fn placeholder_evaluators_remain_gate_only_without_execution() {
        let gate = TorRuntimePrivateAlphaLocalExecutionGateScaffold::evaluate_tor_private_alpha_local_execution_gate_placeholder();
        assert!(!gate.binary_executed);
        assert!(!gate.execution_allowed);
        assert_eq!(
            gate.decision,
            TorRuntimePrivateAlphaLocalExecutionGateDecision::RequireExplicitPrivateAlphaOptIn
        );

        let binary =
            TorRuntimePrivateAlphaLocalExecutionGateScaffold::evaluate_tor_private_alpha_local_execution_binary_placeholder();
        assert!(!binary.binary_executed);
        assert_eq!(
            binary.decision,
            TorRuntimePrivateAlphaLocalExecutionGateDecision::Deny
        );

        let process =
            TorRuntimePrivateAlphaLocalExecutionGateScaffold::evaluate_tor_private_alpha_local_execution_process_placeholder();
        assert!(!process.process_spawned);
        assert!(!process.process_id_assigned);

        let unlock =
            TorRuntimePrivateAlphaLocalExecutionGateScaffold::evaluate_tor_private_alpha_local_execution_unlock_placeholder();
        assert!(!unlock.cef_proxy_apply_performed);
        assert!(!unlock.external_browsing_unlocked);
    }

    #[test]
    fn execution_blocked_when_prerequisites_met_and_opted_in() {
        let _lock = env_test_lock();
        let original_binary = std::env::var(BINARY_ENV_VAR).ok();
        let temp =
            std::env::temp_dir().join(format!("ltor-local-exec-gate-{}", std::process::id()));
        std::fs::write(&temp, b"").expect("temp file");
        std::env::set_var(BINARY_ENV_VAR, temp.to_string_lossy().as_ref());
        std::env::set_var("LTOR_RUN_TOR_RUNTIME_TESTS", "1");

        let gate = plan_tor_runtime_private_alpha_local_execution_gate();

        std::env::remove_var("LTOR_RUN_TOR_RUNTIME_TESTS");
        match original_binary {
            Some(value) => std::env::set_var(BINARY_ENV_VAR, value),
            None => std::env::remove_var(BINARY_ENV_VAR),
        }
        let _ = std::fs::remove_file(temp);

        assert!(gate.tor_local_execution_design_reviewed);
        assert!(gate.tor_binary_detection_prerequisite_met);
        assert!(gate.tor_launch_command_prerequisite_met);
        assert!(gate.tor_process_supervision_prerequisite_met);
        assert!(gate.tor_readiness_from_local_process_not_live);
        assert_eq!(
            gate.tor_private_alpha_local_execution_gate_state,
            "manual_validation_required"
        );
        assert!(!gate.tor_private_alpha_local_execution_allowed_by_default);
        assert!(!gate.tor_private_alpha_local_execution_performed);
        assert!(!gate.tor_binary_executed);
        assert!(!gate.tor_process_spawned);
    }
}
