//! Tor runtime private-alpha local spawn manual command review (diagnostics/check-only).
//!
//! Review checkpoint for the manual command scaffold and upstream prerequisites before any
//! future carefully gated manual spawn path. Does **not** execute Tor, spawn a process,
//! connect, observe a live process, parse output, query the control port, probe SOCKS,
//! apply CEF proxy settings, or unlock external browsing.

use ltor_core::{
    DEFAULT_CEF_PROXY_APPLY_PERFORMED, DEFAULT_CLEARNET_FALLBACK_ALLOWED,
    DEFAULT_PROXY_BYPASS_ALLOWED, DEFAULT_TOR_BINARY_EXECUTED,
    DEFAULT_TOR_BOOTSTRAP_PROGRESS_PARSED, DEFAULT_TOR_CONTROL_PORT_QUERIED,
    DEFAULT_TOR_CONTROL_PORT_USED, DEFAULT_TOR_DNS_LEAK_TEST_PERFORMED,
    DEFAULT_TOR_LAUNCH_NETWORK_VALIDATION_PERFORMED, DEFAULT_TOR_LAUNCH_UNLOCKS_EXTERNAL_BROWSING,
    DEFAULT_TOR_MANUAL_LAUNCH_DNS_LEAK_WARNING_PRESENT,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_LIVE_CAPABILITY_REACHABLE_BY_DEFAULT,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_MANUAL_COMMAND_BLOCKED_BY_DEFAULT,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_MANUAL_COMMAND_REVIEW_BINARY_DETECTION_REVIEWED,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_MANUAL_COMMAND_REVIEW_CHECK_COMMAND,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_MANUAL_COMMAND_REVIEW_DECISION,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_MANUAL_COMMAND_REVIEW_DIAGNOSTICS_ONLY,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_MANUAL_COMMAND_REVIEW_DRY_RUN_REVIEWED,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_MANUAL_COMMAND_REVIEW_ENABLED,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_MANUAL_COMMAND_REVIEW_ENABLED_BY_DEFAULT,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_MANUAL_COMMAND_REVIEW_EXECUTION_GATE_REVIEWED,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_MANUAL_COMMAND_REVIEW_INERT_BY_DEFAULT,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_MANUAL_COMMAND_REVIEW_INERT_IN_CI,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_MANUAL_COMMAND_REVIEW_LAUNCH_COMMAND_REVIEWED,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_MANUAL_COMMAND_REVIEW_OPT_IN_IMPLEMENTATION_REVIEWED,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_MANUAL_COMMAND_REVIEW_PROCESS_SUPERVISION_REVIEWED,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_MANUAL_COMMAND_REVIEW_READINESS_REMAINS_NOT_LIVE,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_MANUAL_COMMAND_REVIEW_REQUIRES_MANUAL_VALIDATION,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_MANUAL_COMMAND_REVIEW_SCAFFOLD_REVIEWED,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_MANUAL_COMMAND_REVIEW_STATE,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_RAW_PATH_EXPOSED, DEFAULT_TOR_PROCESS_ID_ASSIGNED,
    DEFAULT_TOR_PROCESS_OUTPUT_PARSED, DEFAULT_TOR_PROCESS_SPAWNED,
    DEFAULT_TOR_PROCESS_STDERR_STREAMED, DEFAULT_TOR_PROCESS_STDOUT_STREAMED,
    DEFAULT_TOR_READINESS_DERIVED_FROM_LIVE_PROCESS, DEFAULT_TOR_SOCKS_PORT_PROBED,
};

use crate::{
    plan_tor_opt_in_launch_command, plan_tor_runtime_local_binary_detection,
    plan_tor_runtime_opt_in_process_supervision,
    plan_tor_runtime_private_alpha_local_execution_design,
    plan_tor_runtime_private_alpha_local_execution_gate,
    plan_tor_runtime_private_alpha_local_spawn_dry_run,
    plan_tor_runtime_private_alpha_local_spawn_manual_command,
    plan_tor_runtime_private_alpha_local_spawn_opt_in_implementation,
    plan_tor_runtime_readiness_from_local_process, tor_runtime_tests_enabled,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorRuntimePrivateAlphaLocalSpawnManualCommandReviewState {
    ManualCommandReviewOnly,
    ManualValidationRequired,
    CommandBlockedByDefault,
    InertInCi,
    NotReadyForLiveSpawn,
    Unknown,
}

impl TorRuntimePrivateAlphaLocalSpawnManualCommandReviewState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::ManualCommandReviewOnly => "manual_command_review_only",
            Self::ManualValidationRequired => "manual_validation_required",
            Self::CommandBlockedByDefault => "command_blocked_by_default",
            Self::InertInCi => "inert_in_ci",
            Self::NotReadyForLiveSpawn => "not_ready_for_live_spawn",
            Self::Unknown => "unknown",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorRuntimePrivateAlphaLocalSpawnManualCommandReviewDecision {
    Deny,
    Block,
    ManualCommandReviewOnly,
    ManualValidationRequired,
    NotReadyForLiveSpawn,
    AllowFutureManualSpawnBranchOnlyAfterReview,
}

impl TorRuntimePrivateAlphaLocalSpawnManualCommandReviewDecision {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Deny => "deny",
            Self::Block => "block",
            Self::ManualCommandReviewOnly => "manual_command_review_only",
            Self::ManualValidationRequired => "manual_validation_required",
            Self::NotReadyForLiveSpawn => "not_ready_for_live_spawn",
            Self::AllowFutureManualSpawnBranchOnlyAfterReview => {
                "allow_future_manual_spawn_branch_only_after_review"
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorRuntimePrivateAlphaLocalSpawnManualCommandReviewPlaceholderResult {
    pub state: TorRuntimePrivateAlphaLocalSpawnManualCommandReviewState,
    pub decision: TorRuntimePrivateAlphaLocalSpawnManualCommandReviewDecision,
    pub reason_code: &'static str,
    pub user_safe_message: &'static str,
    pub placeholder_only: bool,
    pub raw_path_exposed: bool,
    pub live_capability_reachable: bool,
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
    pub spawn_allowed: bool,
    pub external_browsing_unlocked: bool,
    pub cef_proxy_apply_performed: bool,
    pub network_validation_performed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorRuntimePrivateAlphaLocalSpawnManualCommandReviewDiagnostics {
    pub tor_private_alpha_local_spawn_manual_command_review_enabled: bool,
    pub tor_private_alpha_local_spawn_manual_command_review_diagnostics_only: bool,
    pub tor_private_alpha_local_spawn_manual_command_review_enabled_by_default: bool,
    pub tor_private_alpha_local_spawn_manual_command_review_state: &'static str,
    pub tor_private_alpha_local_spawn_manual_command_review_decision: &'static str,
    pub tor_private_alpha_local_spawn_manual_command_review_requires_manual_validation: bool,
    pub tor_private_alpha_local_spawn_manual_command_review_scaffold_reviewed: bool,
    pub tor_private_alpha_local_spawn_manual_command_review_opt_in_implementation_reviewed: bool,
    pub tor_private_alpha_local_spawn_manual_command_review_dry_run_reviewed: bool,
    pub tor_private_alpha_local_spawn_manual_command_review_execution_gate_reviewed: bool,
    pub tor_private_alpha_local_spawn_manual_command_review_binary_detection_reviewed: bool,
    pub tor_private_alpha_local_spawn_manual_command_review_launch_command_reviewed: bool,
    pub tor_private_alpha_local_spawn_manual_command_review_process_supervision_reviewed: bool,
    pub tor_private_alpha_local_spawn_manual_command_review_readiness_remains_not_live: bool,
    pub tor_private_alpha_local_spawn_manual_command_review_inert_in_ci: bool,
    pub tor_private_alpha_local_spawn_manual_command_review_inert_by_default: bool,
    pub tor_private_alpha_local_spawn_manual_command_blocked_by_default: bool,
    pub tor_private_alpha_local_spawn_raw_path_exposed: bool,
    pub tor_private_alpha_local_spawn_live_capability_reachable_by_default: bool,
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
    pub tor_upstream_prerequisites_reviewed: bool,
    pub tor_private_alpha_local_spawn_manual_command_review_check_command: &'static str,
}

impl TorRuntimePrivateAlphaLocalSpawnManualCommandReviewDiagnostics {
    pub fn scaffold_defaults() -> Self {
        plan_tor_runtime_private_alpha_local_spawn_manual_command_review()
    }

    pub fn is_manual_command_review_inert_by_default(&self) -> bool {
        self.tor_private_alpha_local_spawn_manual_command_review_enabled
            && !self.tor_private_alpha_local_spawn_manual_command_review_enabled_by_default
            && self.tor_private_alpha_local_spawn_manual_command_review_diagnostics_only
            && self.tor_private_alpha_local_spawn_manual_command_review_requires_manual_validation
            && self.tor_private_alpha_local_spawn_manual_command_review_scaffold_reviewed
            && self
                .tor_private_alpha_local_spawn_manual_command_review_opt_in_implementation_reviewed
            && self.tor_private_alpha_local_spawn_manual_command_review_dry_run_reviewed
            && self.tor_private_alpha_local_spawn_manual_command_review_execution_gate_reviewed
            && self.tor_private_alpha_local_spawn_manual_command_review_binary_detection_reviewed
            && self.tor_private_alpha_local_spawn_manual_command_review_launch_command_reviewed
            && self.tor_private_alpha_local_spawn_manual_command_review_process_supervision_reviewed
            && self.tor_private_alpha_local_spawn_manual_command_review_readiness_remains_not_live
            && self.tor_private_alpha_local_spawn_manual_command_review_inert_in_ci
            && self.tor_private_alpha_local_spawn_manual_command_review_inert_by_default
            && self.tor_private_alpha_local_spawn_manual_command_blocked_by_default
            && !self.tor_private_alpha_local_spawn_raw_path_exposed
            && !self.tor_private_alpha_local_spawn_live_capability_reachable_by_default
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
            && self.tor_upstream_prerequisites_reviewed
    }

    pub fn prerequisites_reviewed_but_not_ready_for_live_spawn(&self) -> bool {
        self.tor_upstream_prerequisites_reviewed
            && self.tor_private_alpha_local_spawn_manual_command_blocked_by_default
            && !self.tor_private_alpha_local_spawn_live_capability_reachable_by_default
            && !self.tor_binary_executed
            && !self.tor_process_spawned
            && (self.tor_private_alpha_local_spawn_manual_command_review_decision
                == "not_ready_for_live_spawn"
                || self.tor_private_alpha_local_spawn_manual_command_review_decision
                    == "manual_validation_required"
                || self.tor_private_alpha_local_spawn_manual_command_review_decision
                    == "manual_command_review_only")
    }
}

pub struct TorRuntimePrivateAlphaLocalSpawnManualCommandReviewScaffold;

impl TorRuntimePrivateAlphaLocalSpawnManualCommandReviewScaffold {
    pub fn evaluate_tor_private_alpha_local_spawn_manual_command_review_placeholder(
    ) -> TorRuntimePrivateAlphaLocalSpawnManualCommandReviewPlaceholderResult {
        review_only_result(
            TorRuntimePrivateAlphaLocalSpawnManualCommandReviewState::ManualCommandReviewOnly,
            TorRuntimePrivateAlphaLocalSpawnManualCommandReviewDecision::ManualCommandReviewOnly,
            "tor_private_alpha_local_spawn_manual_command_review_only",
            "Private-alpha local spawn manual command review is diagnostics-only and disabled by default.",
        )
    }

    pub fn evaluate_tor_private_alpha_local_spawn_manual_command_review_prerequisites_placeholder(
    ) -> TorRuntimePrivateAlphaLocalSpawnManualCommandReviewPlaceholderResult {
        review_only_result(
            TorRuntimePrivateAlphaLocalSpawnManualCommandReviewState::ManualValidationRequired,
            TorRuntimePrivateAlphaLocalSpawnManualCommandReviewDecision::ManualValidationRequired,
            "tor_private_alpha_local_spawn_manual_command_review_prerequisites_reviewed",
            "Manual command scaffold and upstream prerequisites are reviewed; live spawn remains blocked.",
        )
    }

    pub fn evaluate_tor_private_alpha_local_spawn_manual_command_review_ci_inertness_placeholder(
    ) -> TorRuntimePrivateAlphaLocalSpawnManualCommandReviewPlaceholderResult {
        review_only_result(
            TorRuntimePrivateAlphaLocalSpawnManualCommandReviewState::InertInCi,
            TorRuntimePrivateAlphaLocalSpawnManualCommandReviewDecision::Deny,
            "tor_private_alpha_local_spawn_manual_command_review_inert_in_ci",
            "Local spawn manual command review remains inert in CI and default runtime.",
        )
    }

    pub fn evaluate_tor_private_alpha_local_spawn_manual_command_review_process_placeholder(
    ) -> TorRuntimePrivateAlphaLocalSpawnManualCommandReviewPlaceholderResult {
        review_only_result(
            TorRuntimePrivateAlphaLocalSpawnManualCommandReviewState::NotReadyForLiveSpawn,
            TorRuntimePrivateAlphaLocalSpawnManualCommandReviewDecision::NotReadyForLiveSpawn,
            "tor_private_alpha_local_spawn_manual_command_review_process_denied",
            "Tor process is not spawned by the manual command review checkpoint.",
        )
    }

    pub fn evaluate_tor_private_alpha_local_spawn_manual_command_review_unlock_placeholder(
    ) -> TorRuntimePrivateAlphaLocalSpawnManualCommandReviewPlaceholderResult {
        review_only_result(
            TorRuntimePrivateAlphaLocalSpawnManualCommandReviewState::CommandBlockedByDefault,
            TorRuntimePrivateAlphaLocalSpawnManualCommandReviewDecision::Deny,
            "tor_private_alpha_local_spawn_manual_command_review_unlock_denied",
            "Manual command review does not unlock CEF proxy apply or external browsing.",
        )
    }
}

fn review_only_result(
    state: TorRuntimePrivateAlphaLocalSpawnManualCommandReviewState,
    decision: TorRuntimePrivateAlphaLocalSpawnManualCommandReviewDecision,
    reason_code: &'static str,
    user_safe_message: &'static str,
) -> TorRuntimePrivateAlphaLocalSpawnManualCommandReviewPlaceholderResult {
    TorRuntimePrivateAlphaLocalSpawnManualCommandReviewPlaceholderResult {
        state,
        decision,
        reason_code,
        user_safe_message,
        placeholder_only: true,
        raw_path_exposed: false,
        live_capability_reachable: false,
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
        spawn_allowed: false,
        external_browsing_unlocked: false,
        cef_proxy_apply_performed: false,
        network_validation_performed: false,
    }
}

fn derive_review_state(
    explicit_opt_in: bool,
    upstream_reviewed: bool,
    command_blocked: bool,
) -> TorRuntimePrivateAlphaLocalSpawnManualCommandReviewState {
    if !upstream_reviewed {
        return TorRuntimePrivateAlphaLocalSpawnManualCommandReviewState::NotReadyForLiveSpawn;
    }
    if !explicit_opt_in {
        return TorRuntimePrivateAlphaLocalSpawnManualCommandReviewState::ManualCommandReviewOnly;
    }
    if command_blocked {
        return TorRuntimePrivateAlphaLocalSpawnManualCommandReviewState::ManualValidationRequired;
    }
    TorRuntimePrivateAlphaLocalSpawnManualCommandReviewState::NotReadyForLiveSpawn
}

/// Plans private-alpha local spawn manual command review labels without spawning Tor.
pub fn plan_tor_runtime_private_alpha_local_spawn_manual_command_review(
) -> TorRuntimePrivateAlphaLocalSpawnManualCommandReviewDiagnostics {
    let command = plan_tor_runtime_private_alpha_local_spawn_manual_command();
    let opt_in_impl = plan_tor_runtime_private_alpha_local_spawn_opt_in_implementation();
    let dry_run = plan_tor_runtime_private_alpha_local_spawn_dry_run();
    let design = plan_tor_runtime_private_alpha_local_execution_design();
    let execution_gate = plan_tor_runtime_private_alpha_local_execution_gate();
    let binary = plan_tor_runtime_local_binary_detection();
    let launch = plan_tor_opt_in_launch_command();
    let supervision = plan_tor_runtime_opt_in_process_supervision();
    let readiness = plan_tor_runtime_readiness_from_local_process();

    // Review "reviewed" flags mean scaffold presence/inertness — not live readiness (binary
    // detection remains label-only and must not require LTOR_TOR_BINARY for review defaults).
    let scaffold_reviewed = command.tor_private_alpha_local_spawn_manual_command_enabled
        && command.tor_private_alpha_local_spawn_manual_command_diagnostics_only
        && command.tor_private_alpha_local_spawn_manual_command_blocked_by_default;
    let opt_in_impl_reviewed = opt_in_impl
        .tor_private_alpha_local_spawn_opt_in_implementation_enabled
        && opt_in_impl.tor_private_alpha_local_spawn_opt_in_implementation_diagnostics_only
        && opt_in_impl.tor_private_alpha_local_spawn_opt_in_inert_by_default;
    let dry_run_reviewed = dry_run.tor_private_alpha_local_spawn_dry_run_enabled
        && dry_run.tor_private_alpha_local_spawn_dry_run_diagnostics_only
        && !dry_run.tor_private_alpha_local_spawn_raw_path_exposed;
    let execution_gate_reviewed = execution_gate.tor_private_alpha_local_execution_gate_enabled
        && !execution_gate.tor_private_alpha_local_execution_gate_enabled_by_default
        && design.tor_private_alpha_local_execution_design_enabled;
    let binary_reviewed = binary.tor_local_binary_detection_enabled
        && binary.is_diagnostics_only_and_inert()
        && !binary.tor_binary_executed;
    let launch_reviewed = launch.tor_opt_in_launch_command_scaffold_enabled;
    let supervision_reviewed = supervision.tor_opt_in_process_supervision_enabled
        && supervision.tor_opt_in_process_supervision_diagnostics_only
        && !supervision.tor_opt_in_process_supervision_enabled_by_default;
    let readiness_not_live = !readiness.tor_readiness_derived_from_live_process
        && !command.tor_readiness_derived_from_live_process;
    let design_reviewed = design.tor_private_alpha_local_execution_design_enabled
        && design.tor_private_alpha_local_execution_design_diagnostics_only;

    let upstream_reviewed = scaffold_reviewed
        && opt_in_impl_reviewed
        && dry_run_reviewed
        && execution_gate_reviewed
        && binary_reviewed
        && launch_reviewed
        && supervision_reviewed
        && readiness_not_live
        && design_reviewed;

    let explicit_opt_in = tor_runtime_tests_enabled();
    let command_blocked = command.tor_private_alpha_local_spawn_manual_command_blocked_by_default;
    let state = derive_review_state(explicit_opt_in, upstream_reviewed, command_blocked);

    TorRuntimePrivateAlphaLocalSpawnManualCommandReviewDiagnostics {
        tor_private_alpha_local_spawn_manual_command_review_enabled:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_MANUAL_COMMAND_REVIEW_ENABLED,
        tor_private_alpha_local_spawn_manual_command_review_diagnostics_only:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_MANUAL_COMMAND_REVIEW_DIAGNOSTICS_ONLY,
        tor_private_alpha_local_spawn_manual_command_review_enabled_by_default:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_MANUAL_COMMAND_REVIEW_ENABLED_BY_DEFAULT,
        tor_private_alpha_local_spawn_manual_command_review_state: if !explicit_opt_in
            && upstream_reviewed
        {
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_MANUAL_COMMAND_REVIEW_STATE
        } else {
            state.as_str()
        },
        tor_private_alpha_local_spawn_manual_command_review_decision:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_MANUAL_COMMAND_REVIEW_DECISION,
        tor_private_alpha_local_spawn_manual_command_review_requires_manual_validation:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_MANUAL_COMMAND_REVIEW_REQUIRES_MANUAL_VALIDATION,
        tor_private_alpha_local_spawn_manual_command_review_scaffold_reviewed: scaffold_reviewed
            && DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_MANUAL_COMMAND_REVIEW_SCAFFOLD_REVIEWED,
        tor_private_alpha_local_spawn_manual_command_review_opt_in_implementation_reviewed:
            opt_in_impl_reviewed
                && DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_MANUAL_COMMAND_REVIEW_OPT_IN_IMPLEMENTATION_REVIEWED,
        tor_private_alpha_local_spawn_manual_command_review_dry_run_reviewed: dry_run_reviewed
            && DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_MANUAL_COMMAND_REVIEW_DRY_RUN_REVIEWED,
        tor_private_alpha_local_spawn_manual_command_review_execution_gate_reviewed:
            execution_gate_reviewed
                && DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_MANUAL_COMMAND_REVIEW_EXECUTION_GATE_REVIEWED,
        tor_private_alpha_local_spawn_manual_command_review_binary_detection_reviewed:
            binary_reviewed
                && DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_MANUAL_COMMAND_REVIEW_BINARY_DETECTION_REVIEWED,
        tor_private_alpha_local_spawn_manual_command_review_launch_command_reviewed: launch_reviewed
            && DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_MANUAL_COMMAND_REVIEW_LAUNCH_COMMAND_REVIEWED,
        tor_private_alpha_local_spawn_manual_command_review_process_supervision_reviewed:
            supervision_reviewed
                && DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_MANUAL_COMMAND_REVIEW_PROCESS_SUPERVISION_REVIEWED,
        tor_private_alpha_local_spawn_manual_command_review_readiness_remains_not_live:
            readiness_not_live
                && DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_MANUAL_COMMAND_REVIEW_READINESS_REMAINS_NOT_LIVE,
        tor_private_alpha_local_spawn_manual_command_review_inert_in_ci:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_MANUAL_COMMAND_REVIEW_INERT_IN_CI,
        tor_private_alpha_local_spawn_manual_command_review_inert_by_default:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_MANUAL_COMMAND_REVIEW_INERT_BY_DEFAULT,
        tor_private_alpha_local_spawn_manual_command_blocked_by_default:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_MANUAL_COMMAND_BLOCKED_BY_DEFAULT,
        tor_private_alpha_local_spawn_raw_path_exposed:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_RAW_PATH_EXPOSED,
        tor_private_alpha_local_spawn_live_capability_reachable_by_default:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_LIVE_CAPABILITY_REACHABLE_BY_DEFAULT,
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
        tor_local_execution_design_reviewed: design_reviewed,
        tor_upstream_prerequisites_reviewed: upstream_reviewed,
        tor_private_alpha_local_spawn_manual_command_review_check_command:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_MANUAL_COMMAND_REVIEW_CHECK_COMMAND,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_env_lock::ClearedTorRuntimeTestEnv;

    #[test]
    fn private_alpha_local_spawn_manual_command_review_remains_inert_by_default() {
        let _env = ClearedTorRuntimeTestEnv::new();

        let review =
            TorRuntimePrivateAlphaLocalSpawnManualCommandReviewDiagnostics::scaffold_defaults();
        assert!(review.is_manual_command_review_inert_by_default());
        assert!(review.prerequisites_reviewed_but_not_ready_for_live_spawn());
        assert!(!review.tor_private_alpha_local_spawn_manual_command_review_enabled_by_default);
        assert!(review.tor_private_alpha_local_spawn_manual_command_review_diagnostics_only);
        assert!(
            review.tor_private_alpha_local_spawn_manual_command_review_requires_manual_validation
        );
        assert!(review.tor_private_alpha_local_spawn_manual_command_review_scaffold_reviewed);
        assert!(
            review
                .tor_private_alpha_local_spawn_manual_command_review_opt_in_implementation_reviewed
        );
        assert!(review.tor_private_alpha_local_spawn_manual_command_review_dry_run_reviewed);
        assert!(review.tor_private_alpha_local_spawn_manual_command_review_execution_gate_reviewed);
        assert!(
            review.tor_private_alpha_local_spawn_manual_command_review_binary_detection_reviewed
        );
        assert!(review.tor_private_alpha_local_spawn_manual_command_review_launch_command_reviewed);
        assert!(
            review.tor_private_alpha_local_spawn_manual_command_review_process_supervision_reviewed
        );
        assert!(
            review.tor_private_alpha_local_spawn_manual_command_review_readiness_remains_not_live
        );
        assert!(review.tor_private_alpha_local_spawn_manual_command_review_inert_in_ci);
        assert!(review.tor_private_alpha_local_spawn_manual_command_review_inert_by_default);
        assert!(review.tor_private_alpha_local_spawn_manual_command_blocked_by_default);
        assert!(!review.tor_private_alpha_local_spawn_raw_path_exposed);
        assert!(!review.tor_private_alpha_local_spawn_live_capability_reachable_by_default);
        assert!(!review.tor_binary_executed);
        assert!(!review.tor_process_spawned);
        assert!(!review.tor_process_id_assigned);
        assert!(!review.tor_process_stdout_streamed);
        assert!(!review.tor_process_stderr_streamed);
        assert!(!review.tor_process_output_parsed);
        assert!(!review.tor_bootstrap_progress_parsed);
        assert!(!review.tor_readiness_derived_from_live_process);
        assert!(!review.tor_control_port_used);
        assert!(!review.tor_control_port_queried);
        assert!(!review.tor_socks_port_probed);
        assert!(!review.cef_proxy_apply_performed);
        assert!(!review.external_browsing_unlocked);
        assert!(review.tor_local_execution_design_reviewed);
        assert!(review.tor_upstream_prerequisites_reviewed);
        assert_eq!(
            review.tor_private_alpha_local_spawn_manual_command_review_state,
            "manual_command_review_only"
        );
        assert_eq!(
            review.tor_private_alpha_local_spawn_manual_command_review_decision,
            "not_ready_for_live_spawn"
        );
        assert_eq!(
            review.tor_private_alpha_local_spawn_manual_command_review_check_command,
            "tor-runtime-private-alpha-local-spawn-manual-command-review-check"
        );
    }

    #[test]
    fn placeholder_evaluators_remain_review_only_without_spawn() {
        let review = TorRuntimePrivateAlphaLocalSpawnManualCommandReviewScaffold::evaluate_tor_private_alpha_local_spawn_manual_command_review_placeholder();
        assert!(!review.raw_path_exposed);
        assert!(!review.live_capability_reachable);
        assert!(!review.spawn_allowed);
        assert_eq!(review.state.as_str(), "manual_command_review_only");

        let prerequisites = TorRuntimePrivateAlphaLocalSpawnManualCommandReviewScaffold::evaluate_tor_private_alpha_local_spawn_manual_command_review_prerequisites_placeholder();
        assert!(!prerequisites.process_spawned);
        assert_eq!(
            prerequisites.decision.as_str(),
            "manual_validation_required"
        );

        let ci = TorRuntimePrivateAlphaLocalSpawnManualCommandReviewScaffold::evaluate_tor_private_alpha_local_spawn_manual_command_review_ci_inertness_placeholder();
        assert!(!ci.binary_executed);
        assert_eq!(ci.state.as_str(), "inert_in_ci");

        let process = TorRuntimePrivateAlphaLocalSpawnManualCommandReviewScaffold::evaluate_tor_private_alpha_local_spawn_manual_command_review_process_placeholder();
        assert!(!process.process_id_assigned);
        assert_eq!(process.decision.as_str(), "not_ready_for_live_spawn");

        let unlock = TorRuntimePrivateAlphaLocalSpawnManualCommandReviewScaffold::evaluate_tor_private_alpha_local_spawn_manual_command_review_unlock_placeholder();
        assert!(!unlock.external_browsing_unlocked);
        assert!(!unlock.cef_proxy_apply_performed);
    }

    #[test]
    fn review_remains_blocked_when_opted_in() {
        let _env = ClearedTorRuntimeTestEnv::new();
        std::env::set_var("LTOR_RUN_TOR_RUNTIME_TESTS", "1");

        let review = plan_tor_runtime_private_alpha_local_spawn_manual_command_review();
        assert!(review.tor_upstream_prerequisites_reviewed);
        assert!(review.tor_private_alpha_local_spawn_manual_command_blocked_by_default);
        assert!(!review.tor_private_alpha_local_spawn_live_capability_reachable_by_default);
        assert!(!review.tor_process_spawned);
        assert!(!review.tor_binary_executed);
        assert_eq!(
            review.tor_private_alpha_local_spawn_manual_command_review_decision,
            "not_ready_for_live_spawn"
        );
        assert_eq!(
            review.tor_private_alpha_local_spawn_manual_command_review_state,
            "manual_validation_required"
        );

        std::env::remove_var("LTOR_RUN_TOR_RUNTIME_TESTS");
    }
}
