//! Tor runtime manual launch dry-run report (diagnostics/check-only).
//!
//! Consolidates existing Tor launch planning labels into one reviewable dry-run report
//! for future private-alpha manual validation. Does **not** execute Tor, spawn a process,
//! connect, observe a live process, query the control port, probe SOCKS, apply CEF proxy
//! settings, or unlock external browsing.

use ltor_core::{
    DEFAULT_CEF_PROXY_APPLY_BLOCKED_UNTIL_TOR_READY, DEFAULT_CEF_PROXY_APPLY_PERFORMED,
    DEFAULT_CLEARNET_FALLBACK_ALLOWED, DEFAULT_EXTERNAL_NAVIGATION_BLOCKED_UNTIL_TOR_READY,
    DEFAULT_PROXY_BYPASS_ALLOWED, DEFAULT_TOR_BINARY_BUNDLED, DEFAULT_TOR_BINARY_EXECUTED,
    DEFAULT_TOR_BOOTSTRAP_PROGRESS_PARSED, DEFAULT_TOR_CONNECT_ATTEMPTED,
    DEFAULT_TOR_CONTROL_PORT_QUERIED, DEFAULT_TOR_CONTROL_PORT_USED,
    DEFAULT_TOR_DNS_LEAK_TEST_PERFORMED, DEFAULT_TOR_LAUNCH_NETWORK_VALIDATION_PERFORMED,
    DEFAULT_TOR_LAUNCH_UNLOCKS_EXTERNAL_BROWSING, DEFAULT_TOR_MANUAL_LAUNCH_ALLOWED_BY_DEFAULT,
    DEFAULT_TOR_MANUAL_LAUNCH_DNS_LEAK_WARNING_PRESENT,
    DEFAULT_TOR_MANUAL_LAUNCH_DRY_RUN_COMPLETED,
    DEFAULT_TOR_MANUAL_LAUNCH_DRY_RUN_REPORT_CHECK_COMMAND,
    DEFAULT_TOR_MANUAL_LAUNCH_DRY_RUN_REPORT_DECISION,
    DEFAULT_TOR_MANUAL_LAUNCH_DRY_RUN_REPORT_DIAGNOSTICS_ONLY,
    DEFAULT_TOR_MANUAL_LAUNCH_DRY_RUN_REPORT_ENABLED,
    DEFAULT_TOR_MANUAL_LAUNCH_DRY_RUN_REPORT_ENABLED_BY_DEFAULT,
    DEFAULT_TOR_MANUAL_LAUNCH_DRY_RUN_REPORT_STATE, DEFAULT_TOR_MANUAL_LAUNCH_EXECUTION_PERFORMED,
    DEFAULT_TOR_MANUAL_LAUNCH_REQUIRES_BINARY_DETECTION,
    DEFAULT_TOR_MANUAL_LAUNCH_REQUIRES_EXECUTION_GATE,
    DEFAULT_TOR_MANUAL_LAUNCH_REQUIRES_EXPLICIT_OPT_IN,
    DEFAULT_TOR_MANUAL_LAUNCH_REQUIRES_LAUNCH_COMMAND,
    DEFAULT_TOR_MANUAL_LAUNCH_REQUIRES_MANUAL_VALIDATION,
    DEFAULT_TOR_MANUAL_LAUNCH_REQUIRES_PROCESS_SUPERVISION, DEFAULT_TOR_MANUAL_VALIDATION_REQUIRED,
    DEFAULT_TOR_PROCESS_ID_ASSIGNED, DEFAULT_TOR_PROCESS_OUTPUT_PARSED,
    DEFAULT_TOR_PROCESS_SPAWNED, DEFAULT_TOR_PROCESS_STDERR_STREAMED,
    DEFAULT_TOR_PROCESS_STDOUT_STREAMED, DEFAULT_TOR_READINESS_DERIVED_FROM_LIVE_PROCESS,
    DEFAULT_TOR_SOCKS_PORT_PROBED,
};

use crate::{
    plan_tor_opt_in_launch_command, plan_tor_runtime_local_binary_detection,
    plan_tor_runtime_opt_in_launch_execution_gate, plan_tor_runtime_opt_in_process_supervision,
    plan_tor_runtime_readiness_from_local_process, tor_runtime_tests_enabled,
};

/// Tor manual launch dry-run report lifecycle state (report only; no execution).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorRuntimeManualLaunchDryRunReportState {
    Disabled,
    DryRunOnly,
    ExplicitOptInRequired,
    PrerequisitesIncomplete,
    ManualValidationRequired,
    ExecutionBlockedByDefault,
    Unknown,
}

impl TorRuntimeManualLaunchDryRunReportState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Disabled => "disabled",
            Self::DryRunOnly => "dry_run_only",
            Self::ExplicitOptInRequired => "explicit_opt_in_required",
            Self::PrerequisitesIncomplete => "prerequisites_incomplete",
            Self::ManualValidationRequired => "manual_validation_required",
            Self::ExecutionBlockedByDefault => "execution_blocked_by_default",
            Self::Unknown => "unknown",
        }
    }
}

/// Tor manual launch dry-run report decision for placeholder evaluation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorRuntimeManualLaunchDryRunReportDecision {
    Deny,
    Block,
    DryRunReportOnly,
    RequireExplicitPrivateAlphaOptIn,
    AllowFutureManualLaunchOnlyAfterAllGates,
}

impl TorRuntimeManualLaunchDryRunReportDecision {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Deny => "deny",
            Self::Block => "block",
            Self::DryRunReportOnly => "dry_run_report_only",
            Self::RequireExplicitPrivateAlphaOptIn => "require_explicit_private_alpha_opt_in",
            Self::AllowFutureManualLaunchOnlyAfterAllGates => {
                "allow_future_manual_launch_only_after_all_gates"
            }
        }
    }
}

/// Result from placeholder Tor manual launch dry-run report evaluation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorRuntimeManualLaunchDryRunReportPlaceholderResult {
    pub state: TorRuntimeManualLaunchDryRunReportState,
    pub decision: TorRuntimeManualLaunchDryRunReportDecision,
    pub reason_code: &'static str,
    pub user_safe_message: &'static str,
    pub placeholder_only: bool,
    pub dry_run_completed: bool,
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

/// CI-safe Tor manual launch dry-run report diagnostics (no execution, spawn, or network).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorRuntimeManualLaunchDryRunReportDiagnostics {
    pub tor_manual_launch_dry_run_report_enabled: bool,
    pub tor_manual_launch_dry_run_report_diagnostics_only: bool,
    pub tor_manual_launch_dry_run_report_enabled_by_default: bool,
    pub tor_manual_launch_dry_run_report_state: &'static str,
    pub tor_manual_launch_dry_run_report_decision: &'static str,
    pub tor_manual_launch_requires_explicit_opt_in: bool,
    pub tor_manual_launch_requires_binary_detection: bool,
    pub tor_manual_launch_requires_launch_command: bool,
    pub tor_manual_launch_requires_process_supervision: bool,
    pub tor_manual_launch_requires_execution_gate: bool,
    pub tor_manual_launch_requires_manual_validation: bool,
    pub tor_manual_launch_allowed_by_default: bool,
    pub tor_manual_launch_dry_run_completed: bool,
    pub tor_manual_launch_execution_performed: bool,
    pub tor_binary_path_label: &'static str,
    pub tor_local_binary_detection_status: &'static str,
    pub tor_launch_command_planning_status: &'static str,
    pub tor_process_supervision_planning_status: &'static str,
    pub tor_launch_execution_gate_status: &'static str,
    pub tor_readiness_from_local_process_status: &'static str,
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
    pub manual_validation_required: bool,
    pub tor_manual_launch_dry_run_report_check_command: &'static str,
}

impl TorRuntimeManualLaunchDryRunReportDiagnostics {
    pub fn scaffold_defaults() -> Self {
        plan_tor_runtime_manual_launch_dry_run_report()
    }

    pub fn is_dry_run_only_and_inert(&self) -> bool {
        self.tor_manual_launch_dry_run_report_enabled
            && self.tor_manual_launch_dry_run_report_diagnostics_only
            && !self.tor_manual_launch_dry_run_report_enabled_by_default
            && self.tor_manual_launch_requires_explicit_opt_in
            && self.tor_manual_launch_requires_binary_detection
            && self.tor_manual_launch_requires_launch_command
            && self.tor_manual_launch_requires_process_supervision
            && self.tor_manual_launch_requires_execution_gate
            && self.tor_manual_launch_requires_manual_validation
            && !self.tor_manual_launch_allowed_by_default
            && self.tor_manual_launch_dry_run_completed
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
            && self.manual_validation_required
    }

    pub fn consolidates_planning_labels_without_execution(&self) -> bool {
        !self.tor_binary_path_label.is_empty()
            && !self.tor_local_binary_detection_status.is_empty()
            && !self.tor_launch_command_planning_status.is_empty()
            && !self.tor_process_supervision_planning_status.is_empty()
            && !self.tor_launch_execution_gate_status.is_empty()
            && !self.tor_readiness_from_local_process_status.is_empty()
            && !self.tor_manual_launch_execution_performed
    }
}

pub struct TorRuntimeManualLaunchDryRunReportScaffold;

impl TorRuntimeManualLaunchDryRunReportScaffold {
    pub fn evaluate_tor_manual_launch_dry_run_placeholder(
    ) -> TorRuntimeManualLaunchDryRunReportPlaceholderResult {
        dry_run_result(
            TorRuntimeManualLaunchDryRunReportState::DryRunOnly,
            TorRuntimeManualLaunchDryRunReportDecision::DryRunReportOnly,
            "tor_manual_launch_dry_run_report_only",
            "Tor manual launch dry-run report is diagnostics-only and disabled by default.",
        )
    }

    pub fn evaluate_tor_manual_launch_prerequisites_placeholder(
    ) -> TorRuntimeManualLaunchDryRunReportPlaceholderResult {
        dry_run_result(
            TorRuntimeManualLaunchDryRunReportState::PrerequisitesIncomplete,
            TorRuntimeManualLaunchDryRunReportDecision::RequireExplicitPrivateAlphaOptIn,
            "tor_manual_launch_prerequisites_required",
            "Binary detection, launch command, supervision, and execution gate are prerequisites.",
        )
    }

    pub fn evaluate_tor_manual_launch_execution_placeholder(
    ) -> TorRuntimeManualLaunchDryRunReportPlaceholderResult {
        dry_run_result(
            TorRuntimeManualLaunchDryRunReportState::ExecutionBlockedByDefault,
            TorRuntimeManualLaunchDryRunReportDecision::Deny,
            "tor_manual_launch_execution_denied",
            "Tor manual launch execution is not performed by the dry-run report.",
        )
    }

    pub fn evaluate_tor_manual_launch_readiness_placeholder(
    ) -> TorRuntimeManualLaunchDryRunReportPlaceholderResult {
        dry_run_result(
            TorRuntimeManualLaunchDryRunReportState::ManualValidationRequired,
            TorRuntimeManualLaunchDryRunReportDecision::Block,
            "tor_manual_launch_readiness_not_live",
            "Readiness-from-local-process remains not live; manual validation required.",
        )
    }

    pub fn evaluate_tor_manual_launch_proxy_unlock_placeholder(
    ) -> TorRuntimeManualLaunchDryRunReportPlaceholderResult {
        dry_run_result(
            TorRuntimeManualLaunchDryRunReportState::DryRunOnly,
            TorRuntimeManualLaunchDryRunReportDecision::Deny,
            "tor_manual_launch_proxy_unlock_denied",
            "CEF proxy apply remains locked until Tor readiness.",
        )
    }

    pub fn evaluate_tor_manual_launch_external_unlock_placeholder(
    ) -> TorRuntimeManualLaunchDryRunReportPlaceholderResult {
        dry_run_result(
            TorRuntimeManualLaunchDryRunReportState::DryRunOnly,
            TorRuntimeManualLaunchDryRunReportDecision::Deny,
            "tor_manual_launch_external_unlock_denied",
            "External browsing remains locked until Tor readiness.",
        )
    }
}

fn dry_run_result(
    state: TorRuntimeManualLaunchDryRunReportState,
    decision: TorRuntimeManualLaunchDryRunReportDecision,
    reason_code: &'static str,
    user_safe_message: &'static str,
) -> TorRuntimeManualLaunchDryRunReportPlaceholderResult {
    TorRuntimeManualLaunchDryRunReportPlaceholderResult {
        state,
        decision,
        reason_code,
        user_safe_message,
        placeholder_only: true,
        dry_run_completed: true,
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

fn derive_report_state(
    explicit_opt_in: bool,
    binary_met: bool,
    launch_met: bool,
    supervision_met: bool,
    execution_gate_met: bool,
    readiness_not_live: bool,
) -> TorRuntimeManualLaunchDryRunReportState {
    if !explicit_opt_in {
        return TorRuntimeManualLaunchDryRunReportState::ExplicitOptInRequired;
    }
    if !binary_met || !launch_met || !supervision_met || !execution_gate_met {
        return TorRuntimeManualLaunchDryRunReportState::PrerequisitesIncomplete;
    }
    if readiness_not_live {
        return TorRuntimeManualLaunchDryRunReportState::ManualValidationRequired;
    }
    TorRuntimeManualLaunchDryRunReportState::ExecutionBlockedByDefault
}

/// Plans Tor manual launch dry-run report labels without executing or spawning Tor.
pub fn plan_tor_runtime_manual_launch_dry_run_report(
) -> TorRuntimeManualLaunchDryRunReportDiagnostics {
    let binary = plan_tor_runtime_local_binary_detection();
    let command = plan_tor_opt_in_launch_command();
    let supervision = plan_tor_runtime_opt_in_process_supervision();
    let execution_gate = plan_tor_runtime_opt_in_launch_execution_gate();
    let readiness = plan_tor_runtime_readiness_from_local_process();

    let binary_met =
        binary.tor_local_binary_detection_enabled && binary.tor_binary_path_label == "detected";
    let launch_met = command.tor_opt_in_launch_command_scaffold_enabled;
    let supervision_met = supervision.tor_opt_in_process_supervision_state == "supervision_planned";
    let execution_gate_met = execution_gate.tor_launch_execution_requires_manual_validation
        && !execution_gate.tor_launch_execution_allowed_by_default;
    let readiness_not_live = !readiness.tor_readiness_derived_from_live_process
        && readiness.tor_readiness_label == "not_ready";
    let explicit_opt_in = tor_runtime_tests_enabled();

    let state = derive_report_state(
        explicit_opt_in,
        binary_met,
        launch_met,
        supervision_met,
        execution_gate_met,
        readiness_not_live,
    );

    TorRuntimeManualLaunchDryRunReportDiagnostics {
        tor_manual_launch_dry_run_report_enabled: DEFAULT_TOR_MANUAL_LAUNCH_DRY_RUN_REPORT_ENABLED,
        tor_manual_launch_dry_run_report_diagnostics_only:
            DEFAULT_TOR_MANUAL_LAUNCH_DRY_RUN_REPORT_DIAGNOSTICS_ONLY,
        tor_manual_launch_dry_run_report_enabled_by_default:
            DEFAULT_TOR_MANUAL_LAUNCH_DRY_RUN_REPORT_ENABLED_BY_DEFAULT,
        tor_manual_launch_dry_run_report_state: if !explicit_opt_in {
            DEFAULT_TOR_MANUAL_LAUNCH_DRY_RUN_REPORT_STATE
        } else {
            state.as_str()
        },
        tor_manual_launch_dry_run_report_decision:
            DEFAULT_TOR_MANUAL_LAUNCH_DRY_RUN_REPORT_DECISION,
        tor_manual_launch_requires_explicit_opt_in:
            DEFAULT_TOR_MANUAL_LAUNCH_REQUIRES_EXPLICIT_OPT_IN,
        tor_manual_launch_requires_binary_detection:
            DEFAULT_TOR_MANUAL_LAUNCH_REQUIRES_BINARY_DETECTION,
        tor_manual_launch_requires_launch_command:
            DEFAULT_TOR_MANUAL_LAUNCH_REQUIRES_LAUNCH_COMMAND,
        tor_manual_launch_requires_process_supervision:
            DEFAULT_TOR_MANUAL_LAUNCH_REQUIRES_PROCESS_SUPERVISION,
        tor_manual_launch_requires_execution_gate:
            DEFAULT_TOR_MANUAL_LAUNCH_REQUIRES_EXECUTION_GATE,
        tor_manual_launch_requires_manual_validation:
            DEFAULT_TOR_MANUAL_LAUNCH_REQUIRES_MANUAL_VALIDATION,
        tor_manual_launch_allowed_by_default: DEFAULT_TOR_MANUAL_LAUNCH_ALLOWED_BY_DEFAULT,
        tor_manual_launch_dry_run_completed: DEFAULT_TOR_MANUAL_LAUNCH_DRY_RUN_COMPLETED,
        tor_manual_launch_execution_performed: DEFAULT_TOR_MANUAL_LAUNCH_EXECUTION_PERFORMED,
        tor_binary_path_label: binary.tor_binary_path_label,
        tor_local_binary_detection_status: binary.tor_local_binary_detection_state,
        tor_launch_command_planning_status: command.tor_opt_in_launch_command_state,
        tor_process_supervision_planning_status: supervision.tor_opt_in_process_supervision_state,
        tor_launch_execution_gate_status: execution_gate.tor_opt_in_launch_execution_gate_state,
        tor_readiness_from_local_process_status: readiness.tor_readiness_from_local_process_state,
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
        manual_validation_required: DEFAULT_TOR_MANUAL_VALIDATION_REQUIRED,
        tor_manual_launch_dry_run_report_check_command:
            DEFAULT_TOR_MANUAL_LAUNCH_DRY_RUN_REPORT_CHECK_COMMAND,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::runtime::BINARY_ENV_VAR;
    use crate::test_env_lock::env_test_lock;

    #[test]
    fn manual_launch_dry_run_report_remains_inert_by_default() {
        if std::env::var(BINARY_ENV_VAR).is_ok() {
            return;
        }

        let report = TorRuntimeManualLaunchDryRunReportDiagnostics::scaffold_defaults();
        assert!(report.is_dry_run_only_and_inert());
        assert!(report.consolidates_planning_labels_without_execution());
        assert!(!report.tor_manual_launch_dry_run_report_enabled_by_default);
        assert!(report.tor_manual_launch_dry_run_report_diagnostics_only);
        assert!(report.tor_manual_launch_requires_explicit_opt_in);
        assert!(report.tor_manual_launch_requires_binary_detection);
        assert!(report.tor_manual_launch_requires_launch_command);
        assert!(report.tor_manual_launch_requires_process_supervision);
        assert!(report.tor_manual_launch_requires_execution_gate);
        assert!(report.tor_manual_launch_requires_manual_validation);
        assert!(!report.tor_manual_launch_allowed_by_default);
        assert!(report.tor_manual_launch_dry_run_completed);
        assert!(!report.tor_manual_launch_execution_performed);
        assert!(!report.tor_binary_executed);
        assert!(!report.tor_process_spawned);
        assert!(!report.tor_process_id_assigned);
        assert!(!report.tor_readiness_derived_from_live_process);
        assert!(!report.cef_proxy_apply_performed);
        assert!(report.cef_proxy_apply_locked_until_tor_ready);
        assert!(!report.external_browsing_unlocked);
        assert!(report.external_browsing_locked_until_tor_ready);
        assert!(!report.direct_clearnet_fallback_allowed);
        assert!(!report.proxy_bypass_allowed);
        assert!(report.dns_leak_warning_present);
        assert_eq!(
            report.tor_manual_launch_dry_run_report_state,
            "dry_run_only"
        );
        assert_eq!(
            report.tor_manual_launch_dry_run_report_decision,
            "dry_run_report_only"
        );
        assert_eq!(
            report.tor_manual_launch_dry_run_report_check_command,
            "tor-runtime-manual-launch-dry-run-report-check"
        );
        assert!(!DEFAULT_TOR_BINARY_BUNDLED);
        assert!(!DEFAULT_TOR_CONNECT_ATTEMPTED);
    }

    #[test]
    fn placeholder_evaluators_remain_dry_run_only_without_execution() {
        let dry_run =
            TorRuntimeManualLaunchDryRunReportScaffold::evaluate_tor_manual_launch_dry_run_placeholder(
            );
        assert!(dry_run.dry_run_completed);
        assert!(!dry_run.execution_performed);
        assert_eq!(
            dry_run.decision,
            TorRuntimeManualLaunchDryRunReportDecision::DryRunReportOnly
        );

        let execution =
            TorRuntimeManualLaunchDryRunReportScaffold::evaluate_tor_manual_launch_execution_placeholder(
            );
        assert!(!execution.execution_performed);
        assert!(!execution.binary_executed);
        assert!(!execution.process_spawned);

        let proxy =
            TorRuntimeManualLaunchDryRunReportScaffold::evaluate_tor_manual_launch_proxy_unlock_placeholder(
            );
        assert!(!proxy.cef_proxy_apply_performed);

        let external =
            TorRuntimeManualLaunchDryRunReportScaffold::evaluate_tor_manual_launch_external_unlock_placeholder(
            );
        assert!(!external.external_browsing_unlocked);
        assert!(!external.clearnet_fallback_allowed);
        assert!(!external.bypass_allowed);
    }

    #[test]
    fn report_consolidates_prerequisites_when_opted_in() {
        let _lock = env_test_lock();
        let original_binary = std::env::var(BINARY_ENV_VAR).ok();
        let temp =
            std::env::temp_dir().join(format!("ltor-manual-launch-dry-run-{}", std::process::id()));
        std::fs::write(&temp, b"").expect("temp file");
        std::env::set_var(BINARY_ENV_VAR, temp.to_string_lossy().as_ref());
        std::env::set_var("LTOR_RUN_TOR_RUNTIME_TESTS", "1");

        let report = plan_tor_runtime_manual_launch_dry_run_report();

        std::env::remove_var("LTOR_RUN_TOR_RUNTIME_TESTS");
        match original_binary {
            Some(value) => std::env::set_var(BINARY_ENV_VAR, value),
            None => std::env::remove_var(BINARY_ENV_VAR),
        }
        let _ = std::fs::remove_file(temp);

        assert_eq!(report.tor_binary_path_label, "detected");
        assert_eq!(
            report.tor_process_supervision_planning_status,
            "supervision_planned"
        );
        assert_eq!(
            report.tor_manual_launch_dry_run_report_state,
            "manual_validation_required"
        );
        assert!(!report.tor_manual_launch_execution_performed);
        assert!(report.consolidates_planning_labels_without_execution());
    }
}
