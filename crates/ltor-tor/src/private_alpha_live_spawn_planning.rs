//! Tor runtime private-alpha live spawn planning (diagnostics/check-only).
//!
//! Planning checkpoint that captures live spawn requirements before any later branch introduces
//! a real live spawn implementation. Plans the actual opt-in scaffold, the live code review, and
//! all upstream guards without spawning Tor, executing a binary, connecting, observing a live
//! process, parsing output, querying the control port, probing SOCKS, applying CEF proxy
//! settings, or unlocking browsing.

use ltor_core::{
    DEFAULT_CEF_PROXY_APPLY_PERFORMED, DEFAULT_CLEARNET_FALLBACK_ALLOWED,
    DEFAULT_PROXY_BYPASS_ALLOWED, DEFAULT_TOR_BINARY_EXECUTED,
    DEFAULT_TOR_BOOTSTRAP_PROGRESS_PARSED, DEFAULT_TOR_CONTROL_PORT_QUERIED,
    DEFAULT_TOR_CONTROL_PORT_USED, DEFAULT_TOR_DNS_LEAK_TEST_PERFORMED,
    DEFAULT_TOR_LAUNCH_NETWORK_VALIDATION_PERFORMED, DEFAULT_TOR_LAUNCH_UNLOCKS_EXTERNAL_BROWSING,
    DEFAULT_TOR_MANUAL_LAUNCH_DNS_LEAK_WARNING_PRESENT,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_PLANNING_ACTUAL_OPT_IN_SCAFFOLD_CHECKED,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_PLANNING_AUTHORIZES_LIVE_SPAWN,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_PLANNING_BINARY_DETECTION_CHECKED,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_PLANNING_CHECK_COMMAND,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_PLANNING_DECISION,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_PLANNING_DIAGNOSTICS_ONLY,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_PLANNING_DRY_RUN_CHECKED,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_PLANNING_ENABLED,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_PLANNING_ENABLED_BY_DEFAULT,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_PLANNING_EXECUTION_GATE_CHECKED,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_PLANNING_FAILURE_HANDLING_DOCUMENTED,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_PLANNING_FINAL_MANUAL_REVIEW_CHECKED,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_PLANNING_LAUNCH_COMMAND_CHECKED,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_PLANNING_LIVE_CODE_ADDED,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_PLANNING_LIVE_CODE_REVIEW_CHECKED,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_PLANNING_LIVE_GUARD_CHECKED,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_PLANNING_LOCAL_EXECUTION_DESIGN_CHECKED,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_PLANNING_MANUAL_COMMAND_CHECKED,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_PLANNING_MANUAL_COMMAND_REVIEW_CHECKED,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_PLANNING_MANUAL_VALIDATION_DOCUMENTED,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_PLANNING_OPT_IN_IMPLEMENTATION_CHECKED,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_PLANNING_PREFLIGHT_CHECKED,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_PLANNING_PROCESS_SUPERVISION_CHECKED,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_PLANNING_REQUIREMENTS_DOCUMENTED,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_PLANNING_REQUIRES_EXPLICIT_FUTURE_BRANCH,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_PLANNING_REQUIRES_EXPLICIT_OPT_IN,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_PLANNING_REQUIRES_MANUAL_VALIDATION,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_PLANNING_ROLLBACK_DOCUMENTED,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_PLANNING_SHUTDOWN_CLEANUP_DOCUMENTED,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_PLANNING_STATE,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_FUTURE_BRANCH_RECOMMENDATION,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_LIVE_CAPABILITY_REACHABLE_BY_DEFAULT,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_LIVE_GUARD_BLOCKS_SPAWN_BY_DEFAULT,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_MANUAL_COMMAND_BLOCKED_BY_DEFAULT,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_RAW_PATH_EXPOSED, DEFAULT_TOR_PROCESS_ID_ASSIGNED,
    DEFAULT_TOR_PROCESS_OUTPUT_PARSED, DEFAULT_TOR_PROCESS_SPAWNED,
    DEFAULT_TOR_PROCESS_STDERR_STREAMED, DEFAULT_TOR_PROCESS_STDOUT_STREAMED,
    DEFAULT_TOR_READINESS_DERIVED_FROM_LIVE_PROCESS, DEFAULT_TOR_SOCKS_PORT_PROBED,
};

use crate::{
    plan_tor_runtime_private_alpha_local_spawn_live_code_review, tor_runtime_tests_enabled,
    TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorRuntimePrivateAlphaLiveSpawnPlanningState {
    LiveSpawnPlanningOnly,
    ManualValidationRequired,
    FutureLiveSpawnRequiresExplicitBranch,
    SpawnBlockedByLiveGuard,
    InertInCi,
    NotReadyForLiveSpawn,
    Unknown,
}

impl TorRuntimePrivateAlphaLiveSpawnPlanningState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::LiveSpawnPlanningOnly => "live_spawn_planning_only",
            Self::ManualValidationRequired => "manual_validation_required",
            Self::FutureLiveSpawnRequiresExplicitBranch => {
                "future_live_spawn_requires_explicit_branch"
            }
            Self::SpawnBlockedByLiveGuard => "spawn_blocked_by_live_guard",
            Self::InertInCi => "inert_in_ci",
            Self::NotReadyForLiveSpawn => "not_ready_for_live_spawn",
            Self::Unknown => "unknown",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorRuntimePrivateAlphaLiveSpawnPlanningDecision {
    Deny,
    Block,
    LiveSpawnPlanningOnly,
    ManualValidationRequired,
    FutureLiveSpawnRequiresExplicitBranch,
    NotReadyForLiveSpawn,
}

impl TorRuntimePrivateAlphaLiveSpawnPlanningDecision {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Deny => "deny",
            Self::Block => "block",
            Self::LiveSpawnPlanningOnly => "live_spawn_planning_only",
            Self::ManualValidationRequired => "manual_validation_required",
            Self::FutureLiveSpawnRequiresExplicitBranch => {
                "future_live_spawn_requires_explicit_branch"
            }
            Self::NotReadyForLiveSpawn => "not_ready_for_live_spawn",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorRuntimePrivateAlphaLiveSpawnPlanningPlaceholderResult {
    pub state: TorRuntimePrivateAlphaLiveSpawnPlanningState,
    pub decision: TorRuntimePrivateAlphaLiveSpawnPlanningDecision,
    pub future_branch_recommendation: TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation,
    pub reason_code: &'static str,
    pub user_safe_message: &'static str,
    pub placeholder_only: bool,
    pub raw_path_exposed: bool,
    pub live_capability_reachable: bool,
    pub authorizes_live_spawn: bool,
    pub live_code_added: bool,
    pub live_guard_blocks_spawn: bool,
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
pub struct TorRuntimePrivateAlphaLiveSpawnPlanningDiagnostics {
    pub tor_private_alpha_live_spawn_planning_enabled: bool,
    pub tor_private_alpha_live_spawn_planning_diagnostics_only: bool,
    pub tor_private_alpha_live_spawn_planning_enabled_by_default: bool,
    pub tor_private_alpha_live_spawn_planning_state: &'static str,
    pub tor_private_alpha_live_spawn_planning_decision: &'static str,
    pub tor_private_alpha_live_spawn_planning_requires_manual_validation: bool,
    pub tor_private_alpha_live_spawn_planning_requires_explicit_opt_in: bool,
    pub tor_private_alpha_live_spawn_planning_requires_explicit_future_branch: bool,
    pub tor_private_alpha_live_spawn_planning_live_code_review_checked: bool,
    pub tor_private_alpha_live_spawn_planning_actual_opt_in_scaffold_checked: bool,
    pub tor_private_alpha_live_spawn_planning_final_manual_review_checked: bool,
    pub tor_private_alpha_live_spawn_planning_live_guard_checked: bool,
    pub tor_private_alpha_live_spawn_planning_preflight_checked: bool,
    pub tor_private_alpha_live_spawn_planning_manual_command_review_checked: bool,
    pub tor_private_alpha_live_spawn_planning_manual_command_checked: bool,
    pub tor_private_alpha_live_spawn_planning_opt_in_implementation_checked: bool,
    pub tor_private_alpha_live_spawn_planning_dry_run_checked: bool,
    pub tor_private_alpha_live_spawn_planning_execution_gate_checked: bool,
    pub tor_private_alpha_live_spawn_planning_local_execution_design_checked: bool,
    pub tor_private_alpha_live_spawn_planning_binary_detection_checked: bool,
    pub tor_private_alpha_live_spawn_planning_launch_command_checked: bool,
    pub tor_private_alpha_live_spawn_planning_process_supervision_checked: bool,
    pub tor_private_alpha_live_spawn_planning_requirements_documented: bool,
    pub tor_private_alpha_live_spawn_planning_failure_handling_documented: bool,
    pub tor_private_alpha_live_spawn_planning_shutdown_cleanup_documented: bool,
    pub tor_private_alpha_live_spawn_planning_rollback_documented: bool,
    pub tor_private_alpha_live_spawn_planning_manual_validation_documented: bool,
    pub tor_private_alpha_live_spawn_planning_authorizes_live_spawn: bool,
    pub tor_private_alpha_live_spawn_planning_live_code_added: bool,
    pub tor_private_alpha_local_spawn_live_guard_blocks_spawn_by_default: bool,
    pub tor_private_alpha_local_spawn_manual_command_blocked_by_default: bool,
    pub tor_private_alpha_local_spawn_raw_path_exposed: bool,
    pub tor_private_alpha_local_spawn_live_capability_reachable_by_default: bool,
    pub tor_private_alpha_local_spawn_future_branch_recommendation: &'static str,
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
    pub tor_upstream_live_spawn_planning_prerequisites_checked: bool,
    pub tor_private_alpha_live_spawn_planning_check_command: &'static str,
}

impl TorRuntimePrivateAlphaLiveSpawnPlanningDiagnostics {
    pub fn scaffold_defaults() -> Self {
        plan_tor_runtime_private_alpha_live_spawn_planning()
    }

    pub fn is_live_spawn_planning_inert_by_default(&self) -> bool {
        self.tor_private_alpha_live_spawn_planning_enabled
            && !self.tor_private_alpha_live_spawn_planning_enabled_by_default
            && self.tor_private_alpha_live_spawn_planning_diagnostics_only
            && self.tor_private_alpha_live_spawn_planning_requires_manual_validation
            && self.tor_private_alpha_live_spawn_planning_requires_explicit_opt_in
            && self.tor_private_alpha_live_spawn_planning_requires_explicit_future_branch
            && self.tor_private_alpha_live_spawn_planning_live_code_review_checked
            && self.tor_private_alpha_live_spawn_planning_actual_opt_in_scaffold_checked
            && self.tor_private_alpha_live_spawn_planning_final_manual_review_checked
            && self.tor_private_alpha_live_spawn_planning_live_guard_checked
            && self.tor_private_alpha_live_spawn_planning_preflight_checked
            && self.tor_private_alpha_live_spawn_planning_manual_command_review_checked
            && self.tor_private_alpha_live_spawn_planning_manual_command_checked
            && self.tor_private_alpha_live_spawn_planning_opt_in_implementation_checked
            && self.tor_private_alpha_live_spawn_planning_dry_run_checked
            && self.tor_private_alpha_live_spawn_planning_execution_gate_checked
            && self.tor_private_alpha_live_spawn_planning_local_execution_design_checked
            && self.tor_private_alpha_live_spawn_planning_binary_detection_checked
            && self.tor_private_alpha_live_spawn_planning_launch_command_checked
            && self.tor_private_alpha_live_spawn_planning_process_supervision_checked
            && self.tor_private_alpha_live_spawn_planning_requirements_documented
            && self.tor_private_alpha_live_spawn_planning_failure_handling_documented
            && self.tor_private_alpha_live_spawn_planning_shutdown_cleanup_documented
            && self.tor_private_alpha_live_spawn_planning_rollback_documented
            && self.tor_private_alpha_live_spawn_planning_manual_validation_documented
            && !self.tor_private_alpha_live_spawn_planning_authorizes_live_spawn
            && !self.tor_private_alpha_live_spawn_planning_live_code_added
            && self.tor_private_alpha_local_spawn_live_guard_blocks_spawn_by_default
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
            && self.tor_upstream_live_spawn_planning_prerequisites_checked
    }

    pub fn live_spawn_planning_blocks_spawn_and_not_ready_for_live(&self) -> bool {
        self.tor_upstream_live_spawn_planning_prerequisites_checked
            && !self.tor_private_alpha_live_spawn_planning_authorizes_live_spawn
            && !self.tor_private_alpha_live_spawn_planning_live_code_added
            && self.tor_private_alpha_local_spawn_live_guard_blocks_spawn_by_default
            && self.tor_private_alpha_local_spawn_manual_command_blocked_by_default
            && !self.tor_private_alpha_local_spawn_live_capability_reachable_by_default
            && !self.tor_binary_executed
            && !self.tor_process_spawned
            && (self.tor_private_alpha_live_spawn_planning_decision == "not_ready_for_live_spawn"
                || self.tor_private_alpha_live_spawn_planning_decision
                    == "manual_validation_required"
                || self.tor_private_alpha_live_spawn_planning_decision
                    == "live_spawn_planning_only"
                || self.tor_private_alpha_live_spawn_planning_decision
                    == "future_live_spawn_requires_explicit_branch")
    }
}

pub struct TorRuntimePrivateAlphaLiveSpawnPlanningScaffold;

impl TorRuntimePrivateAlphaLiveSpawnPlanningScaffold {
    pub fn evaluate_tor_private_alpha_live_spawn_planning_placeholder(
    ) -> TorRuntimePrivateAlphaLiveSpawnPlanningPlaceholderResult {
        live_spawn_planning_only_result(
            TorRuntimePrivateAlphaLiveSpawnPlanningState::LiveSpawnPlanningOnly,
            TorRuntimePrivateAlphaLiveSpawnPlanningDecision::LiveSpawnPlanningOnly,
            TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::ManualValidationRequired,
            "tor_private_alpha_live_spawn_planning_only",
            "Private-alpha live spawn planning is diagnostics-only and disabled by default.",
        )
    }

    pub fn evaluate_tor_private_alpha_live_spawn_planning_prerequisites_placeholder(
    ) -> TorRuntimePrivateAlphaLiveSpawnPlanningPlaceholderResult {
        live_spawn_planning_only_result(
            TorRuntimePrivateAlphaLiveSpawnPlanningState::ManualValidationRequired,
            TorRuntimePrivateAlphaLiveSpawnPlanningDecision::ManualValidationRequired,
            TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::ManualValidationRequired,
            "tor_private_alpha_live_spawn_planning_prerequisites_checked",
            "Live spawn planning confirms upstream prerequisites; spawn remains blocked.",
        )
    }

    pub fn evaluate_tor_private_alpha_live_spawn_planning_ci_inertness_placeholder(
    ) -> TorRuntimePrivateAlphaLiveSpawnPlanningPlaceholderResult {
        live_spawn_planning_only_result(
            TorRuntimePrivateAlphaLiveSpawnPlanningState::InertInCi,
            TorRuntimePrivateAlphaLiveSpawnPlanningDecision::Deny,
            TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::Blocked,
            "tor_private_alpha_live_spawn_planning_inert_in_ci",
            "Live spawn planning remains inert in CI and default runtime.",
        )
    }

    pub fn evaluate_tor_private_alpha_live_spawn_planning_process_placeholder(
    ) -> TorRuntimePrivateAlphaLiveSpawnPlanningPlaceholderResult {
        live_spawn_planning_only_result(
            TorRuntimePrivateAlphaLiveSpawnPlanningState::SpawnBlockedByLiveGuard,
            TorRuntimePrivateAlphaLiveSpawnPlanningDecision::NotReadyForLiveSpawn,
            TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::NotReadyForLiveSpawn,
            "tor_private_alpha_live_spawn_planning_process_denied",
            "Tor process is not spawned by the live spawn planning checkpoint.",
        )
    }

    pub fn evaluate_tor_private_alpha_live_spawn_planning_unlock_placeholder(
    ) -> TorRuntimePrivateAlphaLiveSpawnPlanningPlaceholderResult {
        live_spawn_planning_only_result(
            TorRuntimePrivateAlphaLiveSpawnPlanningState::SpawnBlockedByLiveGuard,
            TorRuntimePrivateAlphaLiveSpawnPlanningDecision::Deny,
            TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::Blocked,
            "tor_private_alpha_live_spawn_planning_unlock_denied",
            "Live spawn planning does not unlock CEF proxy apply or external browsing.",
        )
    }
}

fn live_spawn_planning_only_result(
    state: TorRuntimePrivateAlphaLiveSpawnPlanningState,
    decision: TorRuntimePrivateAlphaLiveSpawnPlanningDecision,
    future_branch_recommendation: TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation,
    reason_code: &'static str,
    user_safe_message: &'static str,
) -> TorRuntimePrivateAlphaLiveSpawnPlanningPlaceholderResult {
    TorRuntimePrivateAlphaLiveSpawnPlanningPlaceholderResult {
        state,
        decision,
        future_branch_recommendation,
        reason_code,
        user_safe_message,
        placeholder_only: true,
        raw_path_exposed: false,
        live_capability_reachable: false,
        authorizes_live_spawn: false,
        live_code_added: false,
        live_guard_blocks_spawn: true,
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

fn derive_live_spawn_planning_state(
    explicit_opt_in: bool,
    all_checked: bool,
    live_guard_blocks: bool,
    command_blocked: bool,
) -> TorRuntimePrivateAlphaLiveSpawnPlanningState {
    if !all_checked {
        return TorRuntimePrivateAlphaLiveSpawnPlanningState::NotReadyForLiveSpawn;
    }
    if !explicit_opt_in {
        return TorRuntimePrivateAlphaLiveSpawnPlanningState::LiveSpawnPlanningOnly;
    }
    if live_guard_blocks || command_blocked {
        return TorRuntimePrivateAlphaLiveSpawnPlanningState::SpawnBlockedByLiveGuard;
    }
    TorRuntimePrivateAlphaLiveSpawnPlanningState::NotReadyForLiveSpawn
}

fn derive_future_branch_recommendation(
    explicit_opt_in: bool,
    all_checked: bool,
    live_guard_blocks: bool,
    command_blocked: bool,
) -> TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation {
    if !all_checked {
        return TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::NotReadyForLiveSpawn;
    }
    if !explicit_opt_in {
        return TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::ManualValidationRequired;
    }
    if live_guard_blocks || command_blocked {
        return TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::FutureLiveSpawnRequiresExplicitBranch;
    }
    TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::NotReadyForLiveSpawn
}

/// Plans private-alpha live spawn planning labels without spawning Tor.
pub fn plan_tor_runtime_private_alpha_live_spawn_planning(
) -> TorRuntimePrivateAlphaLiveSpawnPlanningDiagnostics {
    let live_code_review = plan_tor_runtime_private_alpha_local_spawn_live_code_review();

    let live_code_review_checked = live_code_review
        .tor_upstream_live_code_review_prerequisites_checked
        && DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_PLANNING_LIVE_CODE_REVIEW_CHECKED;
    let actual_opt_in_scaffold_checked = live_code_review
        .tor_private_alpha_local_spawn_live_code_review_actual_opt_in_scaffold_checked
        && DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_PLANNING_ACTUAL_OPT_IN_SCAFFOLD_CHECKED;
    let final_manual_review_checked = live_code_review
        .tor_private_alpha_local_spawn_live_code_review_final_manual_review_checked
        && DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_PLANNING_FINAL_MANUAL_REVIEW_CHECKED;
    let live_guard_checked = live_code_review
        .tor_private_alpha_local_spawn_live_code_review_live_guard_checked
        && DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_PLANNING_LIVE_GUARD_CHECKED;
    let preflight_checked = live_code_review
        .tor_private_alpha_local_spawn_live_code_review_preflight_checked
        && DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_PLANNING_PREFLIGHT_CHECKED;
    let manual_command_review_checked = live_code_review
        .tor_private_alpha_local_spawn_live_code_review_manual_command_review_checked
        && DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_PLANNING_MANUAL_COMMAND_REVIEW_CHECKED;
    let manual_command_checked = live_code_review
        .tor_private_alpha_local_spawn_live_code_review_manual_command_checked
        && DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_PLANNING_MANUAL_COMMAND_CHECKED;
    let opt_in_impl_checked = live_code_review
        .tor_private_alpha_local_spawn_live_code_review_opt_in_implementation_checked
        && DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_PLANNING_OPT_IN_IMPLEMENTATION_CHECKED;
    let dry_run_checked = live_code_review
        .tor_private_alpha_local_spawn_live_code_review_dry_run_checked
        && DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_PLANNING_DRY_RUN_CHECKED;
    let execution_gate_checked = live_code_review
        .tor_private_alpha_local_spawn_live_code_review_execution_gate_checked
        && DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_PLANNING_EXECUTION_GATE_CHECKED;
    let local_execution_design_checked = live_code_review
        .tor_private_alpha_local_spawn_live_code_review_design_checked
        && DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_PLANNING_LOCAL_EXECUTION_DESIGN_CHECKED;
    let binary_checked = live_code_review
        .tor_private_alpha_local_spawn_live_code_review_binary_detection_checked
        && DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_PLANNING_BINARY_DETECTION_CHECKED;
    let launch_checked = live_code_review
        .tor_private_alpha_local_spawn_live_code_review_launch_command_checked
        && DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_PLANNING_LAUNCH_COMMAND_CHECKED;
    let supervision_checked = live_code_review
        .tor_private_alpha_local_spawn_live_code_review_process_supervision_checked
        && DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_PLANNING_PROCESS_SUPERVISION_CHECKED;
    let requirements_documented =
        DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_PLANNING_REQUIREMENTS_DOCUMENTED;
    let failure_handling_documented =
        DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_PLANNING_FAILURE_HANDLING_DOCUMENTED;
    let shutdown_cleanup_documented =
        DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_PLANNING_SHUTDOWN_CLEANUP_DOCUMENTED;
    let rollback_documented = DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_PLANNING_ROLLBACK_DOCUMENTED;
    let manual_validation_documented =
        DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_PLANNING_MANUAL_VALIDATION_DOCUMENTED;

    let all_checked = live_code_review_checked
        && actual_opt_in_scaffold_checked
        && final_manual_review_checked
        && live_guard_checked
        && preflight_checked
        && manual_command_review_checked
        && manual_command_checked
        && opt_in_impl_checked
        && dry_run_checked
        && execution_gate_checked
        && local_execution_design_checked
        && binary_checked
        && launch_checked
        && supervision_checked
        && requirements_documented
        && failure_handling_documented
        && shutdown_cleanup_documented
        && rollback_documented
        && manual_validation_documented;

    let explicit_opt_in = tor_runtime_tests_enabled();
    let live_guard_blocks =
        DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_LIVE_GUARD_BLOCKS_SPAWN_BY_DEFAULT;
    let command_blocked =
        live_code_review.tor_private_alpha_local_spawn_manual_command_blocked_by_default;
    let state = derive_live_spawn_planning_state(
        explicit_opt_in,
        all_checked,
        live_guard_blocks,
        command_blocked,
    );
    let future_branch = derive_future_branch_recommendation(
        explicit_opt_in,
        all_checked,
        live_guard_blocks,
        command_blocked,
    );

    TorRuntimePrivateAlphaLiveSpawnPlanningDiagnostics {
        tor_private_alpha_live_spawn_planning_enabled:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_PLANNING_ENABLED,
        tor_private_alpha_live_spawn_planning_diagnostics_only:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_PLANNING_DIAGNOSTICS_ONLY,
        tor_private_alpha_live_spawn_planning_enabled_by_default:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_PLANNING_ENABLED_BY_DEFAULT,
        tor_private_alpha_live_spawn_planning_state: if !explicit_opt_in && all_checked {
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_PLANNING_STATE
        } else {
            state.as_str()
        },
        tor_private_alpha_live_spawn_planning_decision:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_PLANNING_DECISION,
        tor_private_alpha_live_spawn_planning_requires_manual_validation:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_PLANNING_REQUIRES_MANUAL_VALIDATION,
        tor_private_alpha_live_spawn_planning_requires_explicit_opt_in:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_PLANNING_REQUIRES_EXPLICIT_OPT_IN,
        tor_private_alpha_live_spawn_planning_requires_explicit_future_branch:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_PLANNING_REQUIRES_EXPLICIT_FUTURE_BRANCH,
        tor_private_alpha_live_spawn_planning_live_code_review_checked: live_code_review_checked,
        tor_private_alpha_live_spawn_planning_actual_opt_in_scaffold_checked:
            actual_opt_in_scaffold_checked,
        tor_private_alpha_live_spawn_planning_final_manual_review_checked:
            final_manual_review_checked,
        tor_private_alpha_live_spawn_planning_live_guard_checked: live_guard_checked,
        tor_private_alpha_live_spawn_planning_preflight_checked: preflight_checked,
        tor_private_alpha_live_spawn_planning_manual_command_review_checked:
            manual_command_review_checked,
        tor_private_alpha_live_spawn_planning_manual_command_checked: manual_command_checked,
        tor_private_alpha_live_spawn_planning_opt_in_implementation_checked: opt_in_impl_checked,
        tor_private_alpha_live_spawn_planning_dry_run_checked: dry_run_checked,
        tor_private_alpha_live_spawn_planning_execution_gate_checked: execution_gate_checked,
        tor_private_alpha_live_spawn_planning_local_execution_design_checked:
            local_execution_design_checked,
        tor_private_alpha_live_spawn_planning_binary_detection_checked: binary_checked,
        tor_private_alpha_live_spawn_planning_launch_command_checked: launch_checked,
        tor_private_alpha_live_spawn_planning_process_supervision_checked: supervision_checked,
        tor_private_alpha_live_spawn_planning_requirements_documented: requirements_documented,
        tor_private_alpha_live_spawn_planning_failure_handling_documented:
            failure_handling_documented,
        tor_private_alpha_live_spawn_planning_shutdown_cleanup_documented:
            shutdown_cleanup_documented,
        tor_private_alpha_live_spawn_planning_rollback_documented: rollback_documented,
        tor_private_alpha_live_spawn_planning_manual_validation_documented:
            manual_validation_documented,
        tor_private_alpha_live_spawn_planning_authorizes_live_spawn:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_PLANNING_AUTHORIZES_LIVE_SPAWN,
        tor_private_alpha_live_spawn_planning_live_code_added:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_PLANNING_LIVE_CODE_ADDED,
        tor_private_alpha_local_spawn_live_guard_blocks_spawn_by_default: live_guard_blocks,
        tor_private_alpha_local_spawn_manual_command_blocked_by_default:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_MANUAL_COMMAND_BLOCKED_BY_DEFAULT,
        tor_private_alpha_local_spawn_raw_path_exposed:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_RAW_PATH_EXPOSED,
        tor_private_alpha_local_spawn_live_capability_reachable_by_default:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_LIVE_CAPABILITY_REACHABLE_BY_DEFAULT,
        tor_private_alpha_local_spawn_future_branch_recommendation: if !explicit_opt_in {
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_FUTURE_BRANCH_RECOMMENDATION
        } else {
            future_branch.as_str()
        },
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
        tor_upstream_live_spawn_planning_prerequisites_checked: all_checked,
        tor_private_alpha_live_spawn_planning_check_command:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_PLANNING_CHECK_COMMAND,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_env_lock::ClearedTorRuntimeTestEnv;

    #[test]
    fn private_alpha_live_spawn_planning_remains_inert_by_default() {
        let _env = ClearedTorRuntimeTestEnv::new();

        let planning = TorRuntimePrivateAlphaLiveSpawnPlanningDiagnostics::scaffold_defaults();
        assert!(planning.is_live_spawn_planning_inert_by_default());
        assert!(planning.live_spawn_planning_blocks_spawn_and_not_ready_for_live());
        assert!(!planning.tor_private_alpha_live_spawn_planning_enabled_by_default);
        assert!(planning.tor_private_alpha_live_spawn_planning_diagnostics_only);
        assert!(planning.tor_private_alpha_live_spawn_planning_requires_manual_validation);
        assert!(planning.tor_private_alpha_live_spawn_planning_requires_explicit_opt_in);
        assert!(planning.tor_private_alpha_live_spawn_planning_requires_explicit_future_branch);
        assert!(planning.tor_private_alpha_live_spawn_planning_live_code_review_checked);
        assert!(planning.tor_private_alpha_live_spawn_planning_actual_opt_in_scaffold_checked);
        assert!(planning.tor_private_alpha_live_spawn_planning_final_manual_review_checked);
        assert!(planning.tor_private_alpha_live_spawn_planning_live_guard_checked);
        assert!(planning.tor_private_alpha_live_spawn_planning_preflight_checked);
        assert!(planning.tor_private_alpha_live_spawn_planning_manual_command_review_checked);
        assert!(planning.tor_private_alpha_live_spawn_planning_manual_command_checked);
        assert!(planning.tor_private_alpha_live_spawn_planning_opt_in_implementation_checked);
        assert!(planning.tor_private_alpha_live_spawn_planning_dry_run_checked);
        assert!(planning.tor_private_alpha_live_spawn_planning_execution_gate_checked);
        assert!(planning.tor_private_alpha_live_spawn_planning_local_execution_design_checked);
        assert!(planning.tor_private_alpha_live_spawn_planning_binary_detection_checked);
        assert!(planning.tor_private_alpha_live_spawn_planning_launch_command_checked);
        assert!(planning.tor_private_alpha_live_spawn_planning_process_supervision_checked);
        assert!(planning.tor_private_alpha_live_spawn_planning_requirements_documented);
        assert!(planning.tor_private_alpha_live_spawn_planning_failure_handling_documented);
        assert!(planning.tor_private_alpha_live_spawn_planning_shutdown_cleanup_documented);
        assert!(planning.tor_private_alpha_live_spawn_planning_rollback_documented);
        assert!(planning.tor_private_alpha_live_spawn_planning_manual_validation_documented);
        assert!(!planning.tor_private_alpha_live_spawn_planning_authorizes_live_spawn);
        assert!(!planning.tor_private_alpha_live_spawn_planning_live_code_added);
        assert!(planning.tor_private_alpha_local_spawn_live_guard_blocks_spawn_by_default);
        assert!(planning.tor_private_alpha_local_spawn_manual_command_blocked_by_default);
        assert!(!planning.tor_private_alpha_local_spawn_raw_path_exposed);
        assert!(!planning.tor_private_alpha_local_spawn_live_capability_reachable_by_default);
        assert!(!planning.tor_binary_executed);
        assert!(!planning.tor_process_spawned);
        assert!(!planning.tor_process_id_assigned);
        assert!(!planning.tor_process_stdout_streamed);
        assert!(!planning.tor_process_stderr_streamed);
        assert!(!planning.tor_process_output_parsed);
        assert!(!planning.tor_bootstrap_progress_parsed);
        assert!(!planning.tor_readiness_derived_from_live_process);
        assert!(!planning.tor_control_port_used);
        assert!(!planning.tor_control_port_queried);
        assert!(!planning.tor_socks_port_probed);
        assert!(!planning.cef_proxy_apply_performed);
        assert!(!planning.external_browsing_unlocked);
        assert!(planning.tor_upstream_live_spawn_planning_prerequisites_checked);
        assert_eq!(
            planning.tor_private_alpha_live_spawn_planning_state,
            "live_spawn_planning_only"
        );
        assert_eq!(
            planning.tor_private_alpha_live_spawn_planning_decision,
            "live_spawn_planning_only"
        );
        assert_eq!(
            planning.tor_private_alpha_local_spawn_future_branch_recommendation,
            "manual_validation_required"
        );
        assert_eq!(
            planning.tor_private_alpha_live_spawn_planning_check_command,
            "tor-runtime-private-alpha-live-spawn-planning-check"
        );
    }

    #[test]
    fn placeholder_evaluators_remain_live_spawn_planning_only_without_spawn() {
        let planning = TorRuntimePrivateAlphaLiveSpawnPlanningScaffold::evaluate_tor_private_alpha_live_spawn_planning_placeholder();
        assert!(!planning.raw_path_exposed);
        assert!(!planning.live_capability_reachable);
        assert!(!planning.authorizes_live_spawn);
        assert!(!planning.live_code_added);
        assert!(!planning.spawn_allowed);
        assert!(planning.live_guard_blocks_spawn);
        assert_eq!(planning.state.as_str(), "live_spawn_planning_only");

        let prerequisites = TorRuntimePrivateAlphaLiveSpawnPlanningScaffold::evaluate_tor_private_alpha_live_spawn_planning_prerequisites_placeholder();
        assert!(!prerequisites.process_spawned);
        assert_eq!(
            prerequisites.decision.as_str(),
            "manual_validation_required"
        );

        let ci = TorRuntimePrivateAlphaLiveSpawnPlanningScaffold::evaluate_tor_private_alpha_live_spawn_planning_ci_inertness_placeholder();
        assert!(!ci.binary_executed);
        assert_eq!(ci.state.as_str(), "inert_in_ci");

        let process = TorRuntimePrivateAlphaLiveSpawnPlanningScaffold::evaluate_tor_private_alpha_live_spawn_planning_process_placeholder();
        assert!(!process.process_id_assigned);
        assert_eq!(process.decision.as_str(), "not_ready_for_live_spawn");

        let unlock = TorRuntimePrivateAlphaLiveSpawnPlanningScaffold::evaluate_tor_private_alpha_live_spawn_planning_unlock_placeholder();
        assert!(!unlock.external_browsing_unlocked);
        assert!(!unlock.cef_proxy_apply_performed);
    }

    #[test]
    fn live_spawn_planning_remains_blocked_when_opted_in() {
        let _env = ClearedTorRuntimeTestEnv::new();
        std::env::set_var("LTOR_RUN_TOR_RUNTIME_TESTS", "1");

        let planning = plan_tor_runtime_private_alpha_live_spawn_planning();
        assert!(planning.tor_upstream_live_spawn_planning_prerequisites_checked);
        assert!(!planning.tor_private_alpha_live_spawn_planning_authorizes_live_spawn);
        assert!(!planning.tor_private_alpha_live_spawn_planning_live_code_added);
        assert!(planning.tor_private_alpha_local_spawn_live_guard_blocks_spawn_by_default);
        assert!(planning.tor_private_alpha_local_spawn_manual_command_blocked_by_default);
        assert!(!planning.tor_private_alpha_local_spawn_live_capability_reachable_by_default);
        assert!(!planning.tor_process_spawned);
        assert!(!planning.tor_binary_executed);
        assert_eq!(
            planning.tor_private_alpha_live_spawn_planning_decision,
            "live_spawn_planning_only"
        );
        assert_eq!(
            planning.tor_private_alpha_live_spawn_planning_state,
            "spawn_blocked_by_live_guard"
        );
        assert_eq!(
            planning.tor_private_alpha_local_spawn_future_branch_recommendation,
            "future_live_spawn_requires_explicit_branch"
        );

        std::env::remove_var("LTOR_RUN_TOR_RUNTIME_TESTS");
    }
}
