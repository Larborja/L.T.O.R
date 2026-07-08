//! Tor runtime private-alpha local spawn actual opt-in scaffold (diagnostics/check-only in default).
//!
//! First actual opt-in spawn scaffold boundary for a future manually gated local Tor spawn path.
//! Defines structure and guards without spawning Tor, executing a binary, connecting, observing a
//! live process, parsing output, querying the control port, probing SOCKS, applying CEF proxy
//! settings, or unlocking browsing in CI/default runtime.

use ltor_core::{
    DEFAULT_CEF_PROXY_APPLY_PERFORMED, DEFAULT_CLEARNET_FALLBACK_ALLOWED,
    DEFAULT_PROXY_BYPASS_ALLOWED, DEFAULT_TOR_BINARY_EXECUTED,
    DEFAULT_TOR_BOOTSTRAP_PROGRESS_PARSED, DEFAULT_TOR_CONTROL_PORT_QUERIED,
    DEFAULT_TOR_CONTROL_PORT_USED, DEFAULT_TOR_DNS_LEAK_TEST_PERFORMED,
    DEFAULT_TOR_LAUNCH_NETWORK_VALIDATION_PERFORMED, DEFAULT_TOR_LAUNCH_UNLOCKS_EXTERNAL_BROWSING,
    DEFAULT_TOR_MANUAL_LAUNCH_DNS_LEAK_WARNING_PRESENT,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_ACTUAL_OPT_IN_INERT_BY_DEFAULT,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_ACTUAL_OPT_IN_INERT_IN_CI,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_ACTUAL_OPT_IN_LIVE_PATH_EXERCISED_IN_CI,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_ACTUAL_OPT_IN_LIVE_PATH_REACHABLE_BY_DEFAULT,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_ACTUAL_OPT_IN_REQUIRES_BINARY_DETECTION,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_ACTUAL_OPT_IN_REQUIRES_DRY_RUN,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_ACTUAL_OPT_IN_REQUIRES_EXECUTION_GATE,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_ACTUAL_OPT_IN_REQUIRES_EXPLICIT_OPT_IN,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_ACTUAL_OPT_IN_REQUIRES_FINAL_MANUAL_REVIEW,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_ACTUAL_OPT_IN_REQUIRES_LAUNCH_COMMAND,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_ACTUAL_OPT_IN_REQUIRES_LIVE_GUARD_REVIEW,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_ACTUAL_OPT_IN_REQUIRES_MANUAL_COMMAND,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_ACTUAL_OPT_IN_REQUIRES_MANUAL_COMMAND_REVIEW,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_ACTUAL_OPT_IN_REQUIRES_OPT_IN_IMPLEMENTATION,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_ACTUAL_OPT_IN_REQUIRES_PREFLIGHT_CHECKS,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_ACTUAL_OPT_IN_REQUIRES_PROCESS_SUPERVISION,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_ACTUAL_OPT_IN_SCAFFOLD_CHECK_COMMAND,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_ACTUAL_OPT_IN_SCAFFOLD_DECISION,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_ACTUAL_OPT_IN_SCAFFOLD_DIAGNOSTICS_ONLY_IN_DEFAULT,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_ACTUAL_OPT_IN_SCAFFOLD_ENABLED,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_ACTUAL_OPT_IN_SCAFFOLD_ENABLED_BY_DEFAULT,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_ACTUAL_OPT_IN_SCAFFOLD_STATE,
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
    plan_tor_runtime_private_alpha_local_spawn_final_manual_review, tor_runtime_tests_enabled,
    TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorRuntimePrivateAlphaLocalSpawnActualOptInScaffoldState {
    ActualOptInScaffoldOnly,
    ExplicitOptInRequired,
    SpawnBlockedByDefault,
    InertInCi,
    NotReadyForLiveSpawn,
    FutureSpawnBranchRequiresExplicitReview,
    Unknown,
}

impl TorRuntimePrivateAlphaLocalSpawnActualOptInScaffoldState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::ActualOptInScaffoldOnly => "actual_opt_in_scaffold_only",
            Self::ExplicitOptInRequired => "explicit_opt_in_required",
            Self::SpawnBlockedByDefault => "spawn_blocked_by_default",
            Self::InertInCi => "inert_in_ci",
            Self::NotReadyForLiveSpawn => "not_ready_for_live_spawn",
            Self::FutureSpawnBranchRequiresExplicitReview => {
                "future_spawn_branch_requires_explicit_review"
            }
            Self::Unknown => "unknown",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorRuntimePrivateAlphaLocalSpawnActualOptInScaffoldDecision {
    Deny,
    Block,
    ActualOptInScaffoldOnly,
    ExplicitOptInRequired,
    NotReadyForLiveSpawn,
    FutureSpawnBranchRequiresExplicitReview,
}

impl TorRuntimePrivateAlphaLocalSpawnActualOptInScaffoldDecision {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Deny => "deny",
            Self::Block => "block",
            Self::ActualOptInScaffoldOnly => "actual_opt_in_scaffold_only",
            Self::ExplicitOptInRequired => "explicit_opt_in_required",
            Self::NotReadyForLiveSpawn => "not_ready_for_live_spawn",
            Self::FutureSpawnBranchRequiresExplicitReview => {
                "future_spawn_branch_requires_explicit_review"
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorRuntimePrivateAlphaLocalSpawnActualOptInScaffoldPlaceholderResult {
    pub state: TorRuntimePrivateAlphaLocalSpawnActualOptInScaffoldState,
    pub decision: TorRuntimePrivateAlphaLocalSpawnActualOptInScaffoldDecision,
    pub future_branch_recommendation: TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation,
    pub reason_code: &'static str,
    pub user_safe_message: &'static str,
    pub placeholder_only: bool,
    pub raw_path_exposed: bool,
    pub live_path_reachable: bool,
    pub live_path_exercised: bool,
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
pub struct TorRuntimePrivateAlphaLocalSpawnActualOptInScaffoldDiagnostics {
    pub tor_private_alpha_local_spawn_actual_opt_in_scaffold_enabled: bool,
    pub tor_private_alpha_local_spawn_actual_opt_in_scaffold_diagnostics_only_in_default: bool,
    pub tor_private_alpha_local_spawn_actual_opt_in_scaffold_enabled_by_default: bool,
    pub tor_private_alpha_local_spawn_actual_opt_in_scaffold_state: &'static str,
    pub tor_private_alpha_local_spawn_actual_opt_in_scaffold_decision: &'static str,
    pub tor_private_alpha_local_spawn_actual_opt_in_requires_explicit_opt_in: bool,
    pub tor_private_alpha_local_spawn_actual_opt_in_requires_final_manual_review: bool,
    pub tor_private_alpha_local_spawn_actual_opt_in_requires_live_guard_review: bool,
    pub tor_private_alpha_local_spawn_actual_opt_in_requires_preflight_checks: bool,
    pub tor_private_alpha_local_spawn_actual_opt_in_requires_manual_command_review: bool,
    pub tor_private_alpha_local_spawn_actual_opt_in_requires_manual_command: bool,
    pub tor_private_alpha_local_spawn_actual_opt_in_requires_opt_in_implementation: bool,
    pub tor_private_alpha_local_spawn_actual_opt_in_requires_dry_run: bool,
    pub tor_private_alpha_local_spawn_actual_opt_in_requires_execution_gate: bool,
    pub tor_private_alpha_local_spawn_actual_opt_in_requires_binary_detection: bool,
    pub tor_private_alpha_local_spawn_actual_opt_in_requires_launch_command: bool,
    pub tor_private_alpha_local_spawn_actual_opt_in_requires_process_supervision: bool,
    pub tor_private_alpha_local_spawn_actual_opt_in_inert_in_ci: bool,
    pub tor_private_alpha_local_spawn_actual_opt_in_inert_by_default: bool,
    pub tor_private_alpha_local_spawn_actual_opt_in_live_path_reachable_by_default: bool,
    pub tor_private_alpha_local_spawn_actual_opt_in_live_path_exercised_in_ci: bool,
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
    pub tor_upstream_actual_opt_in_prerequisites_met: bool,
    pub tor_private_alpha_local_spawn_actual_opt_in_scaffold_check_command: &'static str,
}

impl TorRuntimePrivateAlphaLocalSpawnActualOptInScaffoldDiagnostics {
    pub fn scaffold_defaults() -> Self {
        plan_tor_runtime_private_alpha_local_spawn_actual_opt_in_scaffold()
    }

    pub fn is_actual_opt_in_scaffold_inert_by_default(&self) -> bool {
        self.tor_private_alpha_local_spawn_actual_opt_in_scaffold_enabled
            && !self.tor_private_alpha_local_spawn_actual_opt_in_scaffold_enabled_by_default
            && self.tor_private_alpha_local_spawn_actual_opt_in_scaffold_diagnostics_only_in_default
            && self.tor_private_alpha_local_spawn_actual_opt_in_requires_explicit_opt_in
            && self.tor_private_alpha_local_spawn_actual_opt_in_requires_final_manual_review
            && self.tor_private_alpha_local_spawn_actual_opt_in_requires_live_guard_review
            && self.tor_private_alpha_local_spawn_actual_opt_in_requires_preflight_checks
            && self.tor_private_alpha_local_spawn_actual_opt_in_requires_manual_command_review
            && self.tor_private_alpha_local_spawn_actual_opt_in_requires_manual_command
            && self.tor_private_alpha_local_spawn_actual_opt_in_requires_opt_in_implementation
            && self.tor_private_alpha_local_spawn_actual_opt_in_requires_dry_run
            && self.tor_private_alpha_local_spawn_actual_opt_in_requires_execution_gate
            && self.tor_private_alpha_local_spawn_actual_opt_in_requires_binary_detection
            && self.tor_private_alpha_local_spawn_actual_opt_in_requires_launch_command
            && self.tor_private_alpha_local_spawn_actual_opt_in_requires_process_supervision
            && self.tor_private_alpha_local_spawn_actual_opt_in_inert_in_ci
            && self.tor_private_alpha_local_spawn_actual_opt_in_inert_by_default
            && !self.tor_private_alpha_local_spawn_actual_opt_in_live_path_reachable_by_default
            && !self.tor_private_alpha_local_spawn_actual_opt_in_live_path_exercised_in_ci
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
            && self.tor_upstream_actual_opt_in_prerequisites_met
    }

    pub fn actual_opt_in_blocks_spawn_and_not_ready_for_live(&self) -> bool {
        self.tor_upstream_actual_opt_in_prerequisites_met
            && self.tor_private_alpha_local_spawn_live_guard_blocks_spawn_by_default
            && self.tor_private_alpha_local_spawn_manual_command_blocked_by_default
            && !self.tor_private_alpha_local_spawn_actual_opt_in_live_path_reachable_by_default
            && !self.tor_private_alpha_local_spawn_actual_opt_in_live_path_exercised_in_ci
            && !self.tor_private_alpha_local_spawn_live_capability_reachable_by_default
            && !self.tor_binary_executed
            && !self.tor_process_spawned
            && (self.tor_private_alpha_local_spawn_actual_opt_in_scaffold_decision
                == "not_ready_for_live_spawn"
                || self.tor_private_alpha_local_spawn_actual_opt_in_scaffold_decision
                    == "actual_opt_in_scaffold_only"
                || self.tor_private_alpha_local_spawn_actual_opt_in_scaffold_decision
                    == "explicit_opt_in_required"
                || self.tor_private_alpha_local_spawn_actual_opt_in_scaffold_decision
                    == "future_spawn_branch_requires_explicit_review")
    }
}

pub struct TorRuntimePrivateAlphaLocalSpawnActualOptInScaffold;

impl TorRuntimePrivateAlphaLocalSpawnActualOptInScaffold {
    pub fn evaluate_tor_private_alpha_local_spawn_actual_opt_in_scaffold_placeholder(
    ) -> TorRuntimePrivateAlphaLocalSpawnActualOptInScaffoldPlaceholderResult {
        actual_opt_in_only_result(
            TorRuntimePrivateAlphaLocalSpawnActualOptInScaffoldState::ActualOptInScaffoldOnly,
            TorRuntimePrivateAlphaLocalSpawnActualOptInScaffoldDecision::ActualOptInScaffoldOnly,
            TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::ManualValidationRequired,
            "tor_private_alpha_local_spawn_actual_opt_in_scaffold_only",
            "Private-alpha local spawn actual opt-in scaffold is diagnostics-only and disabled by default.",
        )
    }

    pub fn evaluate_tor_private_alpha_local_spawn_actual_opt_in_prerequisites_placeholder(
    ) -> TorRuntimePrivateAlphaLocalSpawnActualOptInScaffoldPlaceholderResult {
        actual_opt_in_only_result(
            TorRuntimePrivateAlphaLocalSpawnActualOptInScaffoldState::ExplicitOptInRequired,
            TorRuntimePrivateAlphaLocalSpawnActualOptInScaffoldDecision::ExplicitOptInRequired,
            TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::ManualValidationRequired,
            "tor_private_alpha_local_spawn_actual_opt_in_prerequisites_required",
            "Actual opt-in scaffold requires explicit private-alpha opt-in and upstream reviews.",
        )
    }

    pub fn evaluate_tor_private_alpha_local_spawn_actual_opt_in_ci_inertness_placeholder(
    ) -> TorRuntimePrivateAlphaLocalSpawnActualOptInScaffoldPlaceholderResult {
        actual_opt_in_only_result(
            TorRuntimePrivateAlphaLocalSpawnActualOptInScaffoldState::InertInCi,
            TorRuntimePrivateAlphaLocalSpawnActualOptInScaffoldDecision::Deny,
            TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::Blocked,
            "tor_private_alpha_local_spawn_actual_opt_in_inert_in_ci",
            "Actual opt-in scaffold remains inert in CI and default runtime.",
        )
    }

    pub fn evaluate_tor_private_alpha_local_spawn_actual_opt_in_process_placeholder(
    ) -> TorRuntimePrivateAlphaLocalSpawnActualOptInScaffoldPlaceholderResult {
        actual_opt_in_only_result(
            TorRuntimePrivateAlphaLocalSpawnActualOptInScaffoldState::SpawnBlockedByDefault,
            TorRuntimePrivateAlphaLocalSpawnActualOptInScaffoldDecision::NotReadyForLiveSpawn,
            TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::NotReadyForLiveSpawn,
            "tor_private_alpha_local_spawn_actual_opt_in_process_denied",
            "Tor process is not spawned by the actual opt-in scaffold in default runtime or CI.",
        )
    }

    pub fn evaluate_tor_private_alpha_local_spawn_actual_opt_in_unlock_placeholder(
    ) -> TorRuntimePrivateAlphaLocalSpawnActualOptInScaffoldPlaceholderResult {
        actual_opt_in_only_result(
            TorRuntimePrivateAlphaLocalSpawnActualOptInScaffoldState::SpawnBlockedByDefault,
            TorRuntimePrivateAlphaLocalSpawnActualOptInScaffoldDecision::Deny,
            TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::Blocked,
            "tor_private_alpha_local_spawn_actual_opt_in_unlock_denied",
            "Actual opt-in scaffold does not unlock CEF proxy apply or external browsing.",
        )
    }
}

fn actual_opt_in_only_result(
    state: TorRuntimePrivateAlphaLocalSpawnActualOptInScaffoldState,
    decision: TorRuntimePrivateAlphaLocalSpawnActualOptInScaffoldDecision,
    future_branch_recommendation: TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation,
    reason_code: &'static str,
    user_safe_message: &'static str,
) -> TorRuntimePrivateAlphaLocalSpawnActualOptInScaffoldPlaceholderResult {
    TorRuntimePrivateAlphaLocalSpawnActualOptInScaffoldPlaceholderResult {
        state,
        decision,
        future_branch_recommendation,
        reason_code,
        user_safe_message,
        placeholder_only: true,
        raw_path_exposed: false,
        live_path_reachable: false,
        live_path_exercised: false,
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

fn derive_actual_opt_in_state(
    explicit_opt_in: bool,
    all_met: bool,
    live_guard_blocks: bool,
    command_blocked: bool,
) -> TorRuntimePrivateAlphaLocalSpawnActualOptInScaffoldState {
    if !all_met {
        return TorRuntimePrivateAlphaLocalSpawnActualOptInScaffoldState::NotReadyForLiveSpawn;
    }
    if !explicit_opt_in {
        return TorRuntimePrivateAlphaLocalSpawnActualOptInScaffoldState::ActualOptInScaffoldOnly;
    }
    if live_guard_blocks || command_blocked {
        return TorRuntimePrivateAlphaLocalSpawnActualOptInScaffoldState::SpawnBlockedByDefault;
    }
    TorRuntimePrivateAlphaLocalSpawnActualOptInScaffoldState::NotReadyForLiveSpawn
}

fn derive_future_branch_recommendation(
    explicit_opt_in: bool,
    all_met: bool,
    live_guard_blocks: bool,
    command_blocked: bool,
) -> TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation {
    if !all_met {
        return TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::NotReadyForLiveSpawn;
    }
    if !explicit_opt_in {
        return TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::ManualValidationRequired;
    }
    if live_guard_blocks || command_blocked {
        return TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::FutureSpawnBranchRequiresExplicitReview;
    }
    TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::NotReadyForLiveSpawn
}

/// Plans private-alpha local spawn actual opt-in scaffold labels without spawning Tor.
pub fn plan_tor_runtime_private_alpha_local_spawn_actual_opt_in_scaffold(
) -> TorRuntimePrivateAlphaLocalSpawnActualOptInScaffoldDiagnostics {
    let final_review = plan_tor_runtime_private_alpha_local_spawn_final_manual_review();

    let final_manual_review_met = final_review
        .tor_private_alpha_local_spawn_final_manual_review_enabled
        && final_review.tor_private_alpha_local_spawn_final_manual_review_diagnostics_only
        && final_review.tor_upstream_final_manual_review_prerequisites_checked;
    let live_guard_met =
        final_review.tor_private_alpha_local_spawn_final_manual_review_live_guard_checked;
    let preflight_met =
        final_review.tor_private_alpha_local_spawn_final_manual_review_preflight_checked;
    let manual_command_review_met = final_review
        .tor_private_alpha_local_spawn_final_manual_review_manual_command_review_checked;
    let manual_command_met =
        final_review.tor_private_alpha_local_spawn_final_manual_review_manual_command_checked;
    let opt_in_impl_met = final_review
        .tor_private_alpha_local_spawn_final_manual_review_opt_in_implementation_checked;
    let dry_run_met =
        final_review.tor_private_alpha_local_spawn_final_manual_review_dry_run_checked;
    let execution_gate_met =
        final_review.tor_private_alpha_local_spawn_final_manual_review_execution_gate_checked;
    let design_met = final_review.tor_private_alpha_local_spawn_final_manual_review_design_checked;
    let binary_met =
        final_review.tor_private_alpha_local_spawn_final_manual_review_binary_detection_checked;
    let launch_met =
        final_review.tor_private_alpha_local_spawn_final_manual_review_launch_command_checked;
    let supervision_met =
        final_review.tor_private_alpha_local_spawn_final_manual_review_process_supervision_checked;
    let readiness_not_live =
        final_review.tor_private_alpha_local_spawn_final_manual_review_readiness_remains_not_live;

    let all_met = final_manual_review_met
        && live_guard_met
        && preflight_met
        && manual_command_review_met
        && manual_command_met
        && opt_in_impl_met
        && dry_run_met
        && execution_gate_met
        && design_met
        && binary_met
        && launch_met
        && supervision_met
        && readiness_not_live;

    let explicit_opt_in = tor_runtime_tests_enabled();
    let live_guard_blocks =
        DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_LIVE_GUARD_BLOCKS_SPAWN_BY_DEFAULT;
    let command_blocked =
        final_review.tor_private_alpha_local_spawn_manual_command_blocked_by_default;
    let state =
        derive_actual_opt_in_state(explicit_opt_in, all_met, live_guard_blocks, command_blocked);
    let future_branch = derive_future_branch_recommendation(
        explicit_opt_in,
        all_met,
        live_guard_blocks,
        command_blocked,
    );

    TorRuntimePrivateAlphaLocalSpawnActualOptInScaffoldDiagnostics {
        tor_private_alpha_local_spawn_actual_opt_in_scaffold_enabled:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_ACTUAL_OPT_IN_SCAFFOLD_ENABLED,
        tor_private_alpha_local_spawn_actual_opt_in_scaffold_diagnostics_only_in_default:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_ACTUAL_OPT_IN_SCAFFOLD_DIAGNOSTICS_ONLY_IN_DEFAULT,
        tor_private_alpha_local_spawn_actual_opt_in_scaffold_enabled_by_default:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_ACTUAL_OPT_IN_SCAFFOLD_ENABLED_BY_DEFAULT,
        tor_private_alpha_local_spawn_actual_opt_in_scaffold_state: if !explicit_opt_in && all_met {
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_ACTUAL_OPT_IN_SCAFFOLD_STATE
        } else {
            state.as_str()
        },
        tor_private_alpha_local_spawn_actual_opt_in_scaffold_decision:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_ACTUAL_OPT_IN_SCAFFOLD_DECISION,
        tor_private_alpha_local_spawn_actual_opt_in_requires_explicit_opt_in:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_ACTUAL_OPT_IN_REQUIRES_EXPLICIT_OPT_IN,
        tor_private_alpha_local_spawn_actual_opt_in_requires_final_manual_review:
            final_manual_review_met
                && DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_ACTUAL_OPT_IN_REQUIRES_FINAL_MANUAL_REVIEW,
        tor_private_alpha_local_spawn_actual_opt_in_requires_live_guard_review: live_guard_met
            && DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_ACTUAL_OPT_IN_REQUIRES_LIVE_GUARD_REVIEW,
        tor_private_alpha_local_spawn_actual_opt_in_requires_preflight_checks: preflight_met
            && DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_ACTUAL_OPT_IN_REQUIRES_PREFLIGHT_CHECKS,
        tor_private_alpha_local_spawn_actual_opt_in_requires_manual_command_review:
            manual_command_review_met
                && DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_ACTUAL_OPT_IN_REQUIRES_MANUAL_COMMAND_REVIEW,
        tor_private_alpha_local_spawn_actual_opt_in_requires_manual_command: manual_command_met
            && DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_ACTUAL_OPT_IN_REQUIRES_MANUAL_COMMAND,
        tor_private_alpha_local_spawn_actual_opt_in_requires_opt_in_implementation: opt_in_impl_met
            && DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_ACTUAL_OPT_IN_REQUIRES_OPT_IN_IMPLEMENTATION,
        tor_private_alpha_local_spawn_actual_opt_in_requires_dry_run: dry_run_met
            && DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_ACTUAL_OPT_IN_REQUIRES_DRY_RUN,
        tor_private_alpha_local_spawn_actual_opt_in_requires_execution_gate: execution_gate_met
            && DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_ACTUAL_OPT_IN_REQUIRES_EXECUTION_GATE,
        tor_private_alpha_local_spawn_actual_opt_in_requires_binary_detection: binary_met
            && DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_ACTUAL_OPT_IN_REQUIRES_BINARY_DETECTION,
        tor_private_alpha_local_spawn_actual_opt_in_requires_launch_command: launch_met
            && DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_ACTUAL_OPT_IN_REQUIRES_LAUNCH_COMMAND,
        tor_private_alpha_local_spawn_actual_opt_in_requires_process_supervision: supervision_met
            && DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_ACTUAL_OPT_IN_REQUIRES_PROCESS_SUPERVISION,
        tor_private_alpha_local_spawn_actual_opt_in_inert_in_ci:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_ACTUAL_OPT_IN_INERT_IN_CI,
        tor_private_alpha_local_spawn_actual_opt_in_inert_by_default:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_ACTUAL_OPT_IN_INERT_BY_DEFAULT,
        tor_private_alpha_local_spawn_actual_opt_in_live_path_reachable_by_default:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_ACTUAL_OPT_IN_LIVE_PATH_REACHABLE_BY_DEFAULT,
        tor_private_alpha_local_spawn_actual_opt_in_live_path_exercised_in_ci:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_ACTUAL_OPT_IN_LIVE_PATH_EXERCISED_IN_CI,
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
        tor_upstream_actual_opt_in_prerequisites_met: all_met,
        tor_private_alpha_local_spawn_actual_opt_in_scaffold_check_command:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_ACTUAL_OPT_IN_SCAFFOLD_CHECK_COMMAND,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_env_lock::ClearedTorRuntimeTestEnv;

    #[test]
    fn private_alpha_local_spawn_actual_opt_in_scaffold_remains_inert_by_default() {
        let _env = ClearedTorRuntimeTestEnv::new();

        let scaffold =
            TorRuntimePrivateAlphaLocalSpawnActualOptInScaffoldDiagnostics::scaffold_defaults();
        assert!(scaffold.is_actual_opt_in_scaffold_inert_by_default());
        assert!(scaffold.actual_opt_in_blocks_spawn_and_not_ready_for_live());
        assert!(!scaffold.tor_private_alpha_local_spawn_actual_opt_in_scaffold_enabled_by_default);
        assert!(
            scaffold
                .tor_private_alpha_local_spawn_actual_opt_in_scaffold_diagnostics_only_in_default
        );
        assert!(scaffold.tor_private_alpha_local_spawn_actual_opt_in_requires_explicit_opt_in);
        assert!(scaffold.tor_private_alpha_local_spawn_actual_opt_in_requires_final_manual_review);
        assert!(scaffold.tor_private_alpha_local_spawn_actual_opt_in_requires_live_guard_review);
        assert!(scaffold.tor_private_alpha_local_spawn_actual_opt_in_requires_preflight_checks);
        assert!(
            scaffold.tor_private_alpha_local_spawn_actual_opt_in_requires_manual_command_review
        );
        assert!(scaffold.tor_private_alpha_local_spawn_actual_opt_in_requires_manual_command);
        assert!(
            scaffold.tor_private_alpha_local_spawn_actual_opt_in_requires_opt_in_implementation
        );
        assert!(scaffold.tor_private_alpha_local_spawn_actual_opt_in_requires_dry_run);
        assert!(scaffold.tor_private_alpha_local_spawn_actual_opt_in_requires_execution_gate);
        assert!(scaffold.tor_private_alpha_local_spawn_actual_opt_in_requires_binary_detection);
        assert!(scaffold.tor_private_alpha_local_spawn_actual_opt_in_requires_launch_command);
        assert!(scaffold.tor_private_alpha_local_spawn_actual_opt_in_requires_process_supervision);
        assert!(scaffold.tor_private_alpha_local_spawn_actual_opt_in_inert_in_ci);
        assert!(scaffold.tor_private_alpha_local_spawn_actual_opt_in_inert_by_default);
        assert!(
            !scaffold.tor_private_alpha_local_spawn_actual_opt_in_live_path_reachable_by_default
        );
        assert!(!scaffold.tor_private_alpha_local_spawn_actual_opt_in_live_path_exercised_in_ci);
        assert!(scaffold.tor_private_alpha_local_spawn_live_guard_blocks_spawn_by_default);
        assert!(scaffold.tor_private_alpha_local_spawn_manual_command_blocked_by_default);
        assert!(!scaffold.tor_private_alpha_local_spawn_raw_path_exposed);
        assert!(!scaffold.tor_private_alpha_local_spawn_live_capability_reachable_by_default);
        assert!(!scaffold.tor_binary_executed);
        assert!(!scaffold.tor_process_spawned);
        assert!(!scaffold.tor_process_id_assigned);
        assert!(!scaffold.tor_process_stdout_streamed);
        assert!(!scaffold.tor_process_stderr_streamed);
        assert!(!scaffold.tor_process_output_parsed);
        assert!(!scaffold.tor_bootstrap_progress_parsed);
        assert!(!scaffold.tor_readiness_derived_from_live_process);
        assert!(!scaffold.tor_control_port_used);
        assert!(!scaffold.tor_control_port_queried);
        assert!(!scaffold.tor_socks_port_probed);
        assert!(!scaffold.cef_proxy_apply_performed);
        assert!(!scaffold.external_browsing_unlocked);
        assert!(scaffold.tor_upstream_actual_opt_in_prerequisites_met);
        assert_eq!(
            scaffold.tor_private_alpha_local_spawn_actual_opt_in_scaffold_state,
            "actual_opt_in_scaffold_only"
        );
        assert_eq!(
            scaffold.tor_private_alpha_local_spawn_actual_opt_in_scaffold_decision,
            "not_ready_for_live_spawn"
        );
        assert_eq!(
            scaffold.tor_private_alpha_local_spawn_future_branch_recommendation,
            "manual_validation_required"
        );
        assert_eq!(
            scaffold.tor_private_alpha_local_spawn_actual_opt_in_scaffold_check_command,
            "tor-runtime-private-alpha-local-spawn-actual-opt-in-scaffold-check"
        );
    }

    #[test]
    fn placeholder_evaluators_remain_actual_opt_in_only_without_spawn() {
        let scaffold = TorRuntimePrivateAlphaLocalSpawnActualOptInScaffold::evaluate_tor_private_alpha_local_spawn_actual_opt_in_scaffold_placeholder();
        assert!(!scaffold.raw_path_exposed);
        assert!(!scaffold.live_path_reachable);
        assert!(!scaffold.live_path_exercised);
        assert!(!scaffold.spawn_allowed);
        assert!(scaffold.live_guard_blocks_spawn);
        assert_eq!(scaffold.state.as_str(), "actual_opt_in_scaffold_only");

        let prerequisites = TorRuntimePrivateAlphaLocalSpawnActualOptInScaffold::evaluate_tor_private_alpha_local_spawn_actual_opt_in_prerequisites_placeholder();
        assert!(!prerequisites.process_spawned);
        assert_eq!(prerequisites.decision.as_str(), "explicit_opt_in_required");

        let ci = TorRuntimePrivateAlphaLocalSpawnActualOptInScaffold::evaluate_tor_private_alpha_local_spawn_actual_opt_in_ci_inertness_placeholder();
        assert!(!ci.binary_executed);
        assert_eq!(ci.state.as_str(), "inert_in_ci");

        let process = TorRuntimePrivateAlphaLocalSpawnActualOptInScaffold::evaluate_tor_private_alpha_local_spawn_actual_opt_in_process_placeholder();
        assert!(!process.process_id_assigned);
        assert_eq!(process.decision.as_str(), "not_ready_for_live_spawn");

        let unlock = TorRuntimePrivateAlphaLocalSpawnActualOptInScaffold::evaluate_tor_private_alpha_local_spawn_actual_opt_in_unlock_placeholder();
        assert!(!unlock.external_browsing_unlocked);
        assert!(!unlock.cef_proxy_apply_performed);
    }

    #[test]
    fn actual_opt_in_scaffold_remains_blocked_when_opted_in() {
        let _env = ClearedTorRuntimeTestEnv::new();
        std::env::set_var("LTOR_RUN_TOR_RUNTIME_TESTS", "1");

        let scaffold = plan_tor_runtime_private_alpha_local_spawn_actual_opt_in_scaffold();
        assert!(scaffold.tor_upstream_actual_opt_in_prerequisites_met);
        assert!(scaffold.tor_private_alpha_local_spawn_live_guard_blocks_spawn_by_default);
        assert!(scaffold.tor_private_alpha_local_spawn_manual_command_blocked_by_default);
        assert!(
            !scaffold.tor_private_alpha_local_spawn_actual_opt_in_live_path_reachable_by_default
        );
        assert!(!scaffold.tor_private_alpha_local_spawn_actual_opt_in_live_path_exercised_in_ci);
        assert!(!scaffold.tor_private_alpha_local_spawn_live_capability_reachable_by_default);
        assert!(!scaffold.tor_process_spawned);
        assert!(!scaffold.tor_binary_executed);
        assert_eq!(
            scaffold.tor_private_alpha_local_spawn_actual_opt_in_scaffold_decision,
            "not_ready_for_live_spawn"
        );
        assert_eq!(
            scaffold.tor_private_alpha_local_spawn_actual_opt_in_scaffold_state,
            "spawn_blocked_by_default"
        );
        assert_eq!(
            scaffold.tor_private_alpha_local_spawn_future_branch_recommendation,
            "future_spawn_branch_requires_explicit_review"
        );

        std::env::remove_var("LTOR_RUN_TOR_RUNTIME_TESTS");
    }
}
