//! Tor runtime manual launch opt-in wire-up (diagnostics/check-only).
//!
//! Wires the structure for a future local/manual Tor launch path behind explicit
//! private-alpha opt-in. Connects existing diagnostic gates into one opt-in launch
//! planning path. Does **not** execute Tor, spawn a process, connect, observe a live
//! process, query the control port, probe SOCKS, apply CEF proxy settings, or unlock
//! external browsing.

use ltor_core::{
    DEFAULT_CEF_PROXY_APPLY_BLOCKED_UNTIL_TOR_READY, DEFAULT_CEF_PROXY_APPLY_PERFORMED,
    DEFAULT_CLEARNET_FALLBACK_ALLOWED, DEFAULT_EXTERNAL_NAVIGATION_BLOCKED_UNTIL_TOR_READY,
    DEFAULT_PROXY_BYPASS_ALLOWED, DEFAULT_TOR_BINARY_BUNDLED, DEFAULT_TOR_BINARY_EXECUTED,
    DEFAULT_TOR_BOOTSTRAP_PROGRESS_PARSED, DEFAULT_TOR_CONNECT_ATTEMPTED,
    DEFAULT_TOR_CONTROL_PORT_QUERIED, DEFAULT_TOR_CONTROL_PORT_USED,
    DEFAULT_TOR_DNS_LEAK_TEST_PERFORMED, DEFAULT_TOR_LAUNCH_NETWORK_VALIDATION_PERFORMED,
    DEFAULT_TOR_LAUNCH_UNLOCKS_EXTERNAL_BROWSING, DEFAULT_TOR_MANUAL_LAUNCH_ALLOWED_BY_DEFAULT,
    DEFAULT_TOR_MANUAL_LAUNCH_DNS_LEAK_WARNING_PRESENT,
    DEFAULT_TOR_MANUAL_LAUNCH_EXECUTION_PERFORMED,
    DEFAULT_TOR_MANUAL_LAUNCH_EXPLICIT_OPT_IN_REQUIRED,
    DEFAULT_TOR_MANUAL_LAUNCH_OPT_IN_WIRE_UP_CHECK_COMMAND,
    DEFAULT_TOR_MANUAL_LAUNCH_OPT_IN_WIRE_UP_DECISION,
    DEFAULT_TOR_MANUAL_LAUNCH_OPT_IN_WIRE_UP_DIAGNOSTICS_ONLY,
    DEFAULT_TOR_MANUAL_LAUNCH_OPT_IN_WIRE_UP_ENABLED,
    DEFAULT_TOR_MANUAL_LAUNCH_OPT_IN_WIRE_UP_ENABLED_BY_DEFAULT,
    DEFAULT_TOR_MANUAL_LAUNCH_OPT_IN_WIRE_UP_STATE, DEFAULT_TOR_PROCESS_ID_ASSIGNED,
    DEFAULT_TOR_PROCESS_OUTPUT_PARSED, DEFAULT_TOR_PROCESS_SPAWNED,
    DEFAULT_TOR_PROCESS_STDERR_STREAMED, DEFAULT_TOR_PROCESS_STDOUT_STREAMED,
    DEFAULT_TOR_READINESS_DERIVED_FROM_LIVE_PROCESS, DEFAULT_TOR_SOCKS_PORT_PROBED,
};

use crate::{
    plan_tor_opt_in_launch_command, plan_tor_runtime_local_binary_detection,
    plan_tor_runtime_manual_launch_dry_run_report, plan_tor_runtime_opt_in_launch_execution_gate,
    plan_tor_runtime_opt_in_process_supervision, plan_tor_runtime_readiness_from_local_process,
    tor_runtime_tests_enabled,
};

/// Tor manual launch opt-in wire-up lifecycle state (planning only; no execution).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorRuntimeManualLaunchOptInWireUpState {
    Disabled,
    ExplicitOptInRequired,
    WireUpPlanned,
    PrerequisitesIncomplete,
    ManualValidationRequired,
    ExecutionBlockedByDefault,
    Unknown,
}

impl TorRuntimeManualLaunchOptInWireUpState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Disabled => "disabled",
            Self::ExplicitOptInRequired => "explicit_opt_in_required",
            Self::WireUpPlanned => "wire_up_planned",
            Self::PrerequisitesIncomplete => "prerequisites_incomplete",
            Self::ManualValidationRequired => "manual_validation_required",
            Self::ExecutionBlockedByDefault => "execution_blocked_by_default",
            Self::Unknown => "unknown",
        }
    }
}

/// Tor manual launch opt-in wire-up decision for placeholder evaluation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorRuntimeManualLaunchOptInWireUpDecision {
    Deny,
    Block,
    WireUpOnly,
    RequireExplicitPrivateAlphaOptIn,
    AllowFutureManualLaunchOnlyAfterAllGates,
}

impl TorRuntimeManualLaunchOptInWireUpDecision {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Deny => "deny",
            Self::Block => "block",
            Self::WireUpOnly => "wire_up_only",
            Self::RequireExplicitPrivateAlphaOptIn => "require_explicit_private_alpha_opt_in",
            Self::AllowFutureManualLaunchOnlyAfterAllGates => {
                "allow_future_manual_launch_only_after_all_gates"
            }
        }
    }
}

/// Result from placeholder Tor manual launch opt-in wire-up evaluation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorRuntimeManualLaunchOptInWireUpPlaceholderResult {
    pub state: TorRuntimeManualLaunchOptInWireUpState,
    pub decision: TorRuntimeManualLaunchOptInWireUpDecision,
    pub reason_code: &'static str,
    pub user_safe_message: &'static str,
    pub placeholder_only: bool,
    pub wire_up_connected: bool,
    pub execution_performed: bool,
    pub binary_executed: bool,
    pub process_spawned: bool,
    pub readiness_derived_from_live_process: bool,
    pub cef_proxy_apply_performed: bool,
    pub external_browsing_unlocked: bool,
    pub clearnet_fallback_allowed: bool,
    pub bypass_allowed: bool,
    pub network_validation_performed: bool,
}

/// CI-safe Tor manual launch opt-in wire-up diagnostics (no execution, spawn, or network).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorRuntimeManualLaunchOptInWireUpDiagnostics {
    pub tor_manual_launch_opt_in_wire_up_enabled: bool,
    pub tor_manual_launch_opt_in_wire_up_diagnostics_only: bool,
    pub tor_manual_launch_opt_in_wire_up_enabled_by_default: bool,
    pub tor_manual_launch_opt_in_wire_up_state: &'static str,
    pub tor_manual_launch_opt_in_wire_up_decision: &'static str,
    pub tor_manual_launch_explicit_opt_in_required: bool,
    pub tor_manual_launch_binary_detection_connected: bool,
    pub tor_manual_launch_command_planning_connected: bool,
    pub tor_manual_launch_process_supervision_connected: bool,
    pub tor_manual_launch_readiness_from_local_process_connected: bool,
    pub tor_manual_launch_execution_gate_connected: bool,
    pub tor_manual_launch_dry_run_report_connected: bool,
    pub tor_manual_launch_allowed_by_default: bool,
    pub tor_manual_launch_execution_performed: bool,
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
    pub dns_leak_warning_present: bool,
    pub cef_proxy_apply_performed: bool,
    pub cef_proxy_apply_locked_until_tor_ready: bool,
    pub external_browsing_unlocked: bool,
    pub external_browsing_locked_until_tor_ready: bool,
    pub direct_clearnet_fallback_allowed: bool,
    pub proxy_bypass_allowed: bool,
    pub tor_manual_launch_opt_in_wire_up_check_command: &'static str,
}

impl TorRuntimeManualLaunchOptInWireUpDiagnostics {
    pub fn scaffold_defaults() -> Self {
        plan_tor_runtime_manual_launch_opt_in_wire_up()
    }

    pub fn is_wire_up_only_and_inert(&self) -> bool {
        self.tor_manual_launch_opt_in_wire_up_enabled
            && self.tor_manual_launch_opt_in_wire_up_diagnostics_only
            && !self.tor_manual_launch_opt_in_wire_up_enabled_by_default
            && self.tor_manual_launch_explicit_opt_in_required
            && self.tor_manual_launch_binary_detection_connected
            && self.tor_manual_launch_command_planning_connected
            && self.tor_manual_launch_process_supervision_connected
            && self.tor_manual_launch_readiness_from_local_process_connected
            && self.tor_manual_launch_execution_gate_connected
            && self.tor_manual_launch_dry_run_report_connected
            && !self.tor_manual_launch_allowed_by_default
            && !self.tor_manual_launch_execution_performed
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
            && self.dns_leak_warning_present
            && !self.cef_proxy_apply_performed
            && self.cef_proxy_apply_locked_until_tor_ready
            && !self.external_browsing_unlocked
            && self.external_browsing_locked_until_tor_ready
            && !self.direct_clearnet_fallback_allowed
            && !self.proxy_bypass_allowed
    }

    pub fn all_gates_connected_without_execution(&self) -> bool {
        self.tor_manual_launch_binary_detection_connected
            && self.tor_manual_launch_command_planning_connected
            && self.tor_manual_launch_process_supervision_connected
            && self.tor_manual_launch_readiness_from_local_process_connected
            && self.tor_manual_launch_execution_gate_connected
            && self.tor_manual_launch_dry_run_report_connected
            && !self.tor_manual_launch_execution_performed
    }
}

pub struct TorRuntimeManualLaunchOptInWireUpScaffold;

impl TorRuntimeManualLaunchOptInWireUpScaffold {
    pub fn evaluate_tor_manual_launch_opt_in_wire_up_placeholder(
    ) -> TorRuntimeManualLaunchOptInWireUpPlaceholderResult {
        wire_up_result(
            TorRuntimeManualLaunchOptInWireUpState::ExplicitOptInRequired,
            TorRuntimeManualLaunchOptInWireUpDecision::WireUpOnly,
            "tor_manual_launch_opt_in_wire_up_disabled_by_default",
            "Tor manual launch opt-in wire-up is scaffold-only and disabled by default.",
        )
    }

    pub fn evaluate_tor_manual_launch_wire_up_prerequisites_placeholder(
    ) -> TorRuntimeManualLaunchOptInWireUpPlaceholderResult {
        wire_up_result(
            TorRuntimeManualLaunchOptInWireUpState::PrerequisitesIncomplete,
            TorRuntimeManualLaunchOptInWireUpDecision::RequireExplicitPrivateAlphaOptIn,
            "tor_manual_launch_wire_up_prerequisites_required",
            "Binary detection, launch command, supervision, execution gate, and dry-run report are wired as labels only.",
        )
    }

    pub fn evaluate_tor_manual_launch_wire_up_execution_placeholder(
    ) -> TorRuntimeManualLaunchOptInWireUpPlaceholderResult {
        wire_up_result(
            TorRuntimeManualLaunchOptInWireUpState::ExecutionBlockedByDefault,
            TorRuntimeManualLaunchOptInWireUpDecision::Deny,
            "tor_manual_launch_wire_up_execution_denied",
            "Tor manual launch execution is not performed by the opt-in wire-up scaffold.",
        )
    }

    pub fn evaluate_tor_manual_launch_wire_up_readiness_placeholder(
    ) -> TorRuntimeManualLaunchOptInWireUpPlaceholderResult {
        wire_up_result(
            TorRuntimeManualLaunchOptInWireUpState::ManualValidationRequired,
            TorRuntimeManualLaunchOptInWireUpDecision::Block,
            "tor_manual_launch_wire_up_readiness_not_live",
            "Readiness-from-local-process remains not live; manual validation required.",
        )
    }

    pub fn evaluate_tor_manual_launch_wire_up_proxy_unlock_placeholder(
    ) -> TorRuntimeManualLaunchOptInWireUpPlaceholderResult {
        wire_up_result(
            TorRuntimeManualLaunchOptInWireUpState::WireUpPlanned,
            TorRuntimeManualLaunchOptInWireUpDecision::Deny,
            "tor_manual_launch_wire_up_proxy_unlock_denied",
            "CEF proxy apply remains locked until Tor readiness.",
        )
    }

    pub fn evaluate_tor_manual_launch_wire_up_external_unlock_placeholder(
    ) -> TorRuntimeManualLaunchOptInWireUpPlaceholderResult {
        wire_up_result(
            TorRuntimeManualLaunchOptInWireUpState::WireUpPlanned,
            TorRuntimeManualLaunchOptInWireUpDecision::Deny,
            "tor_manual_launch_wire_up_external_unlock_denied",
            "External browsing remains locked until Tor readiness.",
        )
    }
}

fn wire_up_result(
    state: TorRuntimeManualLaunchOptInWireUpState,
    decision: TorRuntimeManualLaunchOptInWireUpDecision,
    reason_code: &'static str,
    user_safe_message: &'static str,
) -> TorRuntimeManualLaunchOptInWireUpPlaceholderResult {
    TorRuntimeManualLaunchOptInWireUpPlaceholderResult {
        state,
        decision,
        reason_code,
        user_safe_message,
        placeholder_only: true,
        wire_up_connected: true,
        execution_performed: false,
        binary_executed: false,
        process_spawned: false,
        readiness_derived_from_live_process: false,
        cef_proxy_apply_performed: false,
        external_browsing_unlocked: false,
        clearnet_fallback_allowed: false,
        bypass_allowed: false,
        network_validation_performed: false,
    }
}

fn derive_wire_up_state(
    explicit_opt_in: bool,
    all_connected: bool,
    prerequisites_met: bool,
    readiness_not_live: bool,
) -> TorRuntimeManualLaunchOptInWireUpState {
    if !explicit_opt_in {
        return TorRuntimeManualLaunchOptInWireUpState::ExplicitOptInRequired;
    }
    if !all_connected || !prerequisites_met {
        return TorRuntimeManualLaunchOptInWireUpState::PrerequisitesIncomplete;
    }
    if readiness_not_live {
        return TorRuntimeManualLaunchOptInWireUpState::ManualValidationRequired;
    }
    TorRuntimeManualLaunchOptInWireUpState::WireUpPlanned
}

/// Plans Tor manual launch opt-in wire-up labels without executing or spawning Tor.
pub fn plan_tor_runtime_manual_launch_opt_in_wire_up(
) -> TorRuntimeManualLaunchOptInWireUpDiagnostics {
    let binary = plan_tor_runtime_local_binary_detection();
    let command = plan_tor_opt_in_launch_command();
    let supervision = plan_tor_runtime_opt_in_process_supervision();
    let readiness = plan_tor_runtime_readiness_from_local_process();
    let execution_gate = plan_tor_runtime_opt_in_launch_execution_gate();
    let dry_run = plan_tor_runtime_manual_launch_dry_run_report();

    let binary_connected = binary.tor_local_binary_detection_enabled;
    let command_connected = command.tor_opt_in_launch_command_scaffold_enabled;
    let supervision_connected = supervision.tor_opt_in_process_supervision_enabled;
    let readiness_connected = readiness.tor_readiness_from_local_process_enabled;
    let execution_gate_connected = execution_gate.tor_opt_in_launch_execution_gate_enabled;
    let dry_run_connected = dry_run.tor_manual_launch_dry_run_report_enabled;

    let all_connected = binary_connected
        && command_connected
        && supervision_connected
        && readiness_connected
        && execution_gate_connected
        && dry_run_connected;

    let binary_met =
        binary.tor_local_binary_detection_enabled && binary.tor_binary_path_label == "detected";
    let launch_met = command.tor_opt_in_launch_command_scaffold_enabled;
    let supervision_met = supervision.tor_opt_in_process_supervision_state == "supervision_planned";
    let prerequisites_met = binary_met && launch_met && supervision_met;
    let readiness_not_live = !readiness.tor_readiness_derived_from_live_process
        && readiness.tor_readiness_label == "not_ready";
    let explicit_opt_in = tor_runtime_tests_enabled();

    let state = derive_wire_up_state(
        explicit_opt_in,
        all_connected,
        prerequisites_met,
        readiness_not_live,
    );

    TorRuntimeManualLaunchOptInWireUpDiagnostics {
        tor_manual_launch_opt_in_wire_up_enabled: DEFAULT_TOR_MANUAL_LAUNCH_OPT_IN_WIRE_UP_ENABLED,
        tor_manual_launch_opt_in_wire_up_diagnostics_only:
            DEFAULT_TOR_MANUAL_LAUNCH_OPT_IN_WIRE_UP_DIAGNOSTICS_ONLY,
        tor_manual_launch_opt_in_wire_up_enabled_by_default:
            DEFAULT_TOR_MANUAL_LAUNCH_OPT_IN_WIRE_UP_ENABLED_BY_DEFAULT,
        tor_manual_launch_opt_in_wire_up_state: if !explicit_opt_in {
            DEFAULT_TOR_MANUAL_LAUNCH_OPT_IN_WIRE_UP_STATE
        } else {
            state.as_str()
        },
        tor_manual_launch_opt_in_wire_up_decision:
            DEFAULT_TOR_MANUAL_LAUNCH_OPT_IN_WIRE_UP_DECISION,
        tor_manual_launch_explicit_opt_in_required:
            DEFAULT_TOR_MANUAL_LAUNCH_EXPLICIT_OPT_IN_REQUIRED,
        tor_manual_launch_binary_detection_connected: binary_connected,
        tor_manual_launch_command_planning_connected: command_connected,
        tor_manual_launch_process_supervision_connected: supervision_connected,
        tor_manual_launch_readiness_from_local_process_connected: readiness_connected,
        tor_manual_launch_execution_gate_connected: execution_gate_connected,
        tor_manual_launch_dry_run_report_connected: dry_run_connected,
        tor_manual_launch_allowed_by_default: DEFAULT_TOR_MANUAL_LAUNCH_ALLOWED_BY_DEFAULT,
        tor_manual_launch_execution_performed: DEFAULT_TOR_MANUAL_LAUNCH_EXECUTION_PERFORMED,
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
        dns_leak_warning_present: DEFAULT_TOR_MANUAL_LAUNCH_DNS_LEAK_WARNING_PRESENT,
        cef_proxy_apply_performed: DEFAULT_CEF_PROXY_APPLY_PERFORMED,
        cef_proxy_apply_locked_until_tor_ready: DEFAULT_CEF_PROXY_APPLY_BLOCKED_UNTIL_TOR_READY,
        external_browsing_unlocked: DEFAULT_TOR_LAUNCH_UNLOCKS_EXTERNAL_BROWSING,
        external_browsing_locked_until_tor_ready:
            DEFAULT_EXTERNAL_NAVIGATION_BLOCKED_UNTIL_TOR_READY,
        direct_clearnet_fallback_allowed: DEFAULT_CLEARNET_FALLBACK_ALLOWED,
        proxy_bypass_allowed: DEFAULT_PROXY_BYPASS_ALLOWED,
        tor_manual_launch_opt_in_wire_up_check_command:
            DEFAULT_TOR_MANUAL_LAUNCH_OPT_IN_WIRE_UP_CHECK_COMMAND,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::runtime::BINARY_ENV_VAR;
    use crate::test_env_lock::env_test_lock;

    #[test]
    fn manual_launch_opt_in_wire_up_remains_inert_by_default() {
        if std::env::var(BINARY_ENV_VAR).is_ok() {
            return;
        }

        let wire_up = TorRuntimeManualLaunchOptInWireUpDiagnostics::scaffold_defaults();
        assert!(wire_up.is_wire_up_only_and_inert());
        assert!(wire_up.all_gates_connected_without_execution());
        assert!(!wire_up.tor_manual_launch_opt_in_wire_up_enabled_by_default);
        assert!(wire_up.tor_manual_launch_opt_in_wire_up_diagnostics_only);
        assert!(wire_up.tor_manual_launch_explicit_opt_in_required);
        assert!(wire_up.tor_manual_launch_binary_detection_connected);
        assert!(wire_up.tor_manual_launch_command_planning_connected);
        assert!(wire_up.tor_manual_launch_process_supervision_connected);
        assert!(wire_up.tor_manual_launch_readiness_from_local_process_connected);
        assert!(wire_up.tor_manual_launch_execution_gate_connected);
        assert!(wire_up.tor_manual_launch_dry_run_report_connected);
        assert!(!wire_up.tor_manual_launch_allowed_by_default);
        assert!(!wire_up.tor_manual_launch_execution_performed);
        assert!(!wire_up.tor_binary_executed);
        assert!(!wire_up.tor_process_spawned);
        assert!(!wire_up.tor_readiness_derived_from_live_process);
        assert!(!wire_up.cef_proxy_apply_performed);
        assert!(wire_up.cef_proxy_apply_locked_until_tor_ready);
        assert!(!wire_up.external_browsing_unlocked);
        assert!(wire_up.external_browsing_locked_until_tor_ready);
        assert!(!wire_up.direct_clearnet_fallback_allowed);
        assert!(!wire_up.proxy_bypass_allowed);
        assert!(wire_up.dns_leak_warning_present);
        assert_eq!(
            wire_up.tor_manual_launch_opt_in_wire_up_state,
            "explicit_opt_in_required"
        );
        assert_eq!(
            wire_up.tor_manual_launch_opt_in_wire_up_decision,
            "wire_up_only"
        );
        assert_eq!(
            wire_up.tor_manual_launch_opt_in_wire_up_check_command,
            "tor-runtime-manual-launch-opt-in-wire-up-check"
        );
        assert!(!DEFAULT_TOR_BINARY_BUNDLED);
        assert!(!DEFAULT_TOR_CONNECT_ATTEMPTED);
    }

    #[test]
    fn placeholder_evaluators_remain_wire_up_only_without_execution() {
        let wire_up =
            TorRuntimeManualLaunchOptInWireUpScaffold::evaluate_tor_manual_launch_opt_in_wire_up_placeholder(
            );
        assert!(wire_up.wire_up_connected);
        assert!(!wire_up.execution_performed);
        assert_eq!(
            wire_up.decision,
            TorRuntimeManualLaunchOptInWireUpDecision::WireUpOnly
        );

        let execution =
            TorRuntimeManualLaunchOptInWireUpScaffold::evaluate_tor_manual_launch_wire_up_execution_placeholder(
            );
        assert!(!execution.execution_performed);
        assert!(!execution.binary_executed);
        assert!(!execution.process_spawned);

        let proxy =
            TorRuntimeManualLaunchOptInWireUpScaffold::evaluate_tor_manual_launch_wire_up_proxy_unlock_placeholder(
            );
        assert!(!proxy.cef_proxy_apply_performed);

        let external =
            TorRuntimeManualLaunchOptInWireUpScaffold::evaluate_tor_manual_launch_wire_up_external_unlock_placeholder(
            );
        assert!(!external.external_browsing_unlocked);
        assert!(!external.clearnet_fallback_allowed);
        assert!(!external.bypass_allowed);
    }

    #[test]
    fn wire_up_planned_when_gates_connected_and_opted_in() {
        let _lock = env_test_lock();
        let original_binary = std::env::var(BINARY_ENV_VAR).ok();
        let temp =
            std::env::temp_dir().join(format!("ltor-wire-up-present-{}", std::process::id()));
        std::fs::write(&temp, b"").expect("temp file");
        std::env::set_var(BINARY_ENV_VAR, temp.to_string_lossy().as_ref());
        std::env::set_var("LTOR_RUN_TOR_RUNTIME_TESTS", "1");

        let wire_up = plan_tor_runtime_manual_launch_opt_in_wire_up();

        std::env::remove_var("LTOR_RUN_TOR_RUNTIME_TESTS");
        match original_binary {
            Some(value) => std::env::set_var(BINARY_ENV_VAR, value),
            None => std::env::remove_var(BINARY_ENV_VAR),
        }
        let _ = std::fs::remove_file(temp);

        assert!(wire_up.all_gates_connected_without_execution());
        assert_eq!(
            wire_up.tor_manual_launch_opt_in_wire_up_state,
            "manual_validation_required"
        );
        assert!(!wire_up.tor_manual_launch_execution_performed);
    }
}
