//! Tor runtime private-alpha local spawn final manual review (diagnostics/check-only).
//!
//! Final manual review checkpoint consolidating live-guard review and all upstream
//! prerequisites before any later explicitly gated manual local Tor spawn path. Does not
//! authorize live spawn, execute Tor, spawn a process, connect, observe a live process,
//! parse output, query the control port, probe SOCKS, apply CEF proxy settings, or unlock
//! browsing.

use ltor_core::{
    DEFAULT_CEF_PROXY_APPLY_PERFORMED, DEFAULT_CLEARNET_FALLBACK_ALLOWED,
    DEFAULT_PROXY_BYPASS_ALLOWED, DEFAULT_TOR_BINARY_EXECUTED,
    DEFAULT_TOR_BOOTSTRAP_PROGRESS_PARSED, DEFAULT_TOR_CONTROL_PORT_QUERIED,
    DEFAULT_TOR_CONTROL_PORT_USED, DEFAULT_TOR_DNS_LEAK_TEST_PERFORMED,
    DEFAULT_TOR_LAUNCH_NETWORK_VALIDATION_PERFORMED, DEFAULT_TOR_LAUNCH_UNLOCKS_EXTERNAL_BROWSING,
    DEFAULT_TOR_MANUAL_LAUNCH_DNS_LEAK_WARNING_PRESENT,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_FINAL_MANUAL_REVIEW_BINARY_DETECTION_CHECKED,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_FINAL_MANUAL_REVIEW_CHECK_COMMAND,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_FINAL_MANUAL_REVIEW_DECISION,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_FINAL_MANUAL_REVIEW_DESIGN_CHECKED,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_FINAL_MANUAL_REVIEW_DIAGNOSTICS_ONLY,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_FINAL_MANUAL_REVIEW_DRY_RUN_CHECKED,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_FINAL_MANUAL_REVIEW_ENABLED,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_FINAL_MANUAL_REVIEW_ENABLED_BY_DEFAULT,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_FINAL_MANUAL_REVIEW_EXECUTION_GATE_CHECKED,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_FINAL_MANUAL_REVIEW_INERT_BY_DEFAULT,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_FINAL_MANUAL_REVIEW_INERT_IN_CI,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_FINAL_MANUAL_REVIEW_LAUNCH_COMMAND_CHECKED,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_FINAL_MANUAL_REVIEW_LIVE_GUARD_CHECKED,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_FINAL_MANUAL_REVIEW_MANUAL_COMMAND_CHECKED,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_FINAL_MANUAL_REVIEW_MANUAL_COMMAND_REVIEW_CHECKED,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_FINAL_MANUAL_REVIEW_OPT_IN_IMPLEMENTATION_CHECKED,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_FINAL_MANUAL_REVIEW_PREFLIGHT_CHECKED,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_FINAL_MANUAL_REVIEW_PROCESS_SUPERVISION_CHECKED,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_FINAL_MANUAL_REVIEW_READINESS_REMAINS_NOT_LIVE,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_FINAL_MANUAL_REVIEW_REQUIRES_EXPLICIT_OPT_IN,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_FINAL_MANUAL_REVIEW_REQUIRES_MANUAL_VALIDATION,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_FINAL_MANUAL_REVIEW_STATE,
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
    plan_tor_runtime_private_alpha_local_spawn_live_guard_review, tor_runtime_tests_enabled,
    TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorRuntimePrivateAlphaLocalSpawnFinalManualReviewState {
    FinalManualReviewOnly,
    ManualValidationRequired,
    SpawnBlockedByLiveGuard,
    InertInCi,
    NotReadyForLiveSpawn,
    FutureSpawnBranchRequiresExplicitReview,
    Unknown,
}

impl TorRuntimePrivateAlphaLocalSpawnFinalManualReviewState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::FinalManualReviewOnly => "final_manual_review_only",
            Self::ManualValidationRequired => "manual_validation_required",
            Self::SpawnBlockedByLiveGuard => "spawn_blocked_by_live_guard",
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
pub enum TorRuntimePrivateAlphaLocalSpawnFinalManualReviewDecision {
    Deny,
    Block,
    FinalManualReviewOnly,
    ManualValidationRequired,
    NotReadyForLiveSpawn,
    FutureSpawnBranchRequiresExplicitReview,
}

impl TorRuntimePrivateAlphaLocalSpawnFinalManualReviewDecision {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Deny => "deny",
            Self::Block => "block",
            Self::FinalManualReviewOnly => "final_manual_review_only",
            Self::ManualValidationRequired => "manual_validation_required",
            Self::NotReadyForLiveSpawn => "not_ready_for_live_spawn",
            Self::FutureSpawnBranchRequiresExplicitReview => {
                "future_spawn_branch_requires_explicit_review"
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorRuntimePrivateAlphaLocalSpawnFinalManualReviewPlaceholderResult {
    pub state: TorRuntimePrivateAlphaLocalSpawnFinalManualReviewState,
    pub decision: TorRuntimePrivateAlphaLocalSpawnFinalManualReviewDecision,
    pub future_branch_recommendation: TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation,
    pub reason_code: &'static str,
    pub user_safe_message: &'static str,
    pub placeholder_only: bool,
    pub raw_path_exposed: bool,
    pub live_capability_reachable: bool,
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
pub struct TorRuntimePrivateAlphaLocalSpawnFinalManualReviewDiagnostics {
    pub tor_private_alpha_local_spawn_final_manual_review_enabled: bool,
    pub tor_private_alpha_local_spawn_final_manual_review_diagnostics_only: bool,
    pub tor_private_alpha_local_spawn_final_manual_review_enabled_by_default: bool,
    pub tor_private_alpha_local_spawn_final_manual_review_state: &'static str,
    pub tor_private_alpha_local_spawn_final_manual_review_decision: &'static str,
    pub tor_private_alpha_local_spawn_final_manual_review_requires_manual_validation: bool,
    pub tor_private_alpha_local_spawn_final_manual_review_requires_explicit_opt_in: bool,
    pub tor_private_alpha_local_spawn_final_manual_review_live_guard_checked: bool,
    pub tor_private_alpha_local_spawn_final_manual_review_preflight_checked: bool,
    pub tor_private_alpha_local_spawn_final_manual_review_manual_command_review_checked: bool,
    pub tor_private_alpha_local_spawn_final_manual_review_manual_command_checked: bool,
    pub tor_private_alpha_local_spawn_final_manual_review_opt_in_implementation_checked: bool,
    pub tor_private_alpha_local_spawn_final_manual_review_dry_run_checked: bool,
    pub tor_private_alpha_local_spawn_final_manual_review_execution_gate_checked: bool,
    pub tor_private_alpha_local_spawn_final_manual_review_design_checked: bool,
    pub tor_private_alpha_local_spawn_final_manual_review_binary_detection_checked: bool,
    pub tor_private_alpha_local_spawn_final_manual_review_launch_command_checked: bool,
    pub tor_private_alpha_local_spawn_final_manual_review_process_supervision_checked: bool,
    pub tor_private_alpha_local_spawn_final_manual_review_readiness_remains_not_live: bool,
    pub tor_private_alpha_local_spawn_final_manual_review_inert_in_ci: bool,
    pub tor_private_alpha_local_spawn_final_manual_review_inert_by_default: bool,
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
    pub tor_upstream_final_manual_review_prerequisites_checked: bool,
    pub tor_private_alpha_local_spawn_final_manual_review_check_command: &'static str,
}

impl TorRuntimePrivateAlphaLocalSpawnFinalManualReviewDiagnostics {
    pub fn scaffold_defaults() -> Self {
        plan_tor_runtime_private_alpha_local_spawn_final_manual_review()
    }

    pub fn is_final_manual_review_inert_by_default(&self) -> bool {
        self.tor_private_alpha_local_spawn_final_manual_review_enabled
            && !self.tor_private_alpha_local_spawn_final_manual_review_enabled_by_default
            && self.tor_private_alpha_local_spawn_final_manual_review_diagnostics_only
            && self.tor_private_alpha_local_spawn_final_manual_review_requires_manual_validation
            && self.tor_private_alpha_local_spawn_final_manual_review_requires_explicit_opt_in
            && self.tor_private_alpha_local_spawn_final_manual_review_live_guard_checked
            && self.tor_private_alpha_local_spawn_final_manual_review_preflight_checked
            && self.tor_private_alpha_local_spawn_final_manual_review_manual_command_review_checked
            && self.tor_private_alpha_local_spawn_final_manual_review_manual_command_checked
            && self.tor_private_alpha_local_spawn_final_manual_review_opt_in_implementation_checked
            && self.tor_private_alpha_local_spawn_final_manual_review_dry_run_checked
            && self.tor_private_alpha_local_spawn_final_manual_review_execution_gate_checked
            && self.tor_private_alpha_local_spawn_final_manual_review_design_checked
            && self.tor_private_alpha_local_spawn_final_manual_review_binary_detection_checked
            && self.tor_private_alpha_local_spawn_final_manual_review_launch_command_checked
            && self.tor_private_alpha_local_spawn_final_manual_review_process_supervision_checked
            && self.tor_private_alpha_local_spawn_final_manual_review_readiness_remains_not_live
            && self.tor_private_alpha_local_spawn_final_manual_review_inert_in_ci
            && self.tor_private_alpha_local_spawn_final_manual_review_inert_by_default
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
            && self.tor_upstream_final_manual_review_prerequisites_checked
    }

    pub fn final_review_blocks_spawn_and_not_ready_for_live(&self) -> bool {
        self.tor_upstream_final_manual_review_prerequisites_checked
            && self.tor_private_alpha_local_spawn_live_guard_blocks_spawn_by_default
            && self.tor_private_alpha_local_spawn_manual_command_blocked_by_default
            && !self.tor_private_alpha_local_spawn_live_capability_reachable_by_default
            && !self.tor_binary_executed
            && !self.tor_process_spawned
            && (self.tor_private_alpha_local_spawn_final_manual_review_decision
                == "not_ready_for_live_spawn"
                || self.tor_private_alpha_local_spawn_final_manual_review_decision
                    == "manual_validation_required"
                || self.tor_private_alpha_local_spawn_final_manual_review_decision
                    == "final_manual_review_only"
                || self.tor_private_alpha_local_spawn_final_manual_review_decision
                    == "future_spawn_branch_requires_explicit_review")
    }
}

pub struct TorRuntimePrivateAlphaLocalSpawnFinalManualReviewScaffold;

impl TorRuntimePrivateAlphaLocalSpawnFinalManualReviewScaffold {
    pub fn evaluate_tor_private_alpha_local_spawn_final_manual_review_placeholder(
    ) -> TorRuntimePrivateAlphaLocalSpawnFinalManualReviewPlaceholderResult {
        final_manual_review_only_result(
            TorRuntimePrivateAlphaLocalSpawnFinalManualReviewState::FinalManualReviewOnly,
            TorRuntimePrivateAlphaLocalSpawnFinalManualReviewDecision::FinalManualReviewOnly,
            TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::ManualValidationRequired,
            "tor_private_alpha_local_spawn_final_manual_review_only",
            "Private-alpha local spawn final manual review is diagnostics-only and disabled by default.",
        )
    }

    pub fn evaluate_tor_private_alpha_local_spawn_final_manual_review_prerequisites_placeholder(
    ) -> TorRuntimePrivateAlphaLocalSpawnFinalManualReviewPlaceholderResult {
        final_manual_review_only_result(
            TorRuntimePrivateAlphaLocalSpawnFinalManualReviewState::ManualValidationRequired,
            TorRuntimePrivateAlphaLocalSpawnFinalManualReviewDecision::ManualValidationRequired,
            TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::ManualValidationRequired,
            "tor_private_alpha_local_spawn_final_manual_review_prerequisites_checked",
            "Final manual review confirms upstream prerequisites; spawn remains blocked.",
        )
    }

    pub fn evaluate_tor_private_alpha_local_spawn_final_manual_review_ci_inertness_placeholder(
    ) -> TorRuntimePrivateAlphaLocalSpawnFinalManualReviewPlaceholderResult {
        final_manual_review_only_result(
            TorRuntimePrivateAlphaLocalSpawnFinalManualReviewState::InertInCi,
            TorRuntimePrivateAlphaLocalSpawnFinalManualReviewDecision::Deny,
            TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::Blocked,
            "tor_private_alpha_local_spawn_final_manual_review_inert_in_ci",
            "Local spawn final manual review remains inert in CI and default runtime.",
        )
    }

    pub fn evaluate_tor_private_alpha_local_spawn_final_manual_review_process_placeholder(
    ) -> TorRuntimePrivateAlphaLocalSpawnFinalManualReviewPlaceholderResult {
        final_manual_review_only_result(
            TorRuntimePrivateAlphaLocalSpawnFinalManualReviewState::SpawnBlockedByLiveGuard,
            TorRuntimePrivateAlphaLocalSpawnFinalManualReviewDecision::NotReadyForLiveSpawn,
            TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::NotReadyForLiveSpawn,
            "tor_private_alpha_local_spawn_final_manual_review_process_denied",
            "Tor process is not spawned by the final manual review checkpoint.",
        )
    }

    pub fn evaluate_tor_private_alpha_local_spawn_final_manual_review_unlock_placeholder(
    ) -> TorRuntimePrivateAlphaLocalSpawnFinalManualReviewPlaceholderResult {
        final_manual_review_only_result(
            TorRuntimePrivateAlphaLocalSpawnFinalManualReviewState::SpawnBlockedByLiveGuard,
            TorRuntimePrivateAlphaLocalSpawnFinalManualReviewDecision::Deny,
            TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::Blocked,
            "tor_private_alpha_local_spawn_final_manual_review_unlock_denied",
            "Final manual review does not unlock CEF proxy apply or external browsing.",
        )
    }
}

fn final_manual_review_only_result(
    state: TorRuntimePrivateAlphaLocalSpawnFinalManualReviewState,
    decision: TorRuntimePrivateAlphaLocalSpawnFinalManualReviewDecision,
    future_branch_recommendation: TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation,
    reason_code: &'static str,
    user_safe_message: &'static str,
) -> TorRuntimePrivateAlphaLocalSpawnFinalManualReviewPlaceholderResult {
    TorRuntimePrivateAlphaLocalSpawnFinalManualReviewPlaceholderResult {
        state,
        decision,
        future_branch_recommendation,
        reason_code,
        user_safe_message,
        placeholder_only: true,
        raw_path_exposed: false,
        live_capability_reachable: false,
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

fn derive_final_manual_review_state(
    explicit_opt_in: bool,
    all_checked: bool,
    live_guard_blocks: bool,
    command_blocked: bool,
) -> TorRuntimePrivateAlphaLocalSpawnFinalManualReviewState {
    if !all_checked {
        return TorRuntimePrivateAlphaLocalSpawnFinalManualReviewState::NotReadyForLiveSpawn;
    }
    if !explicit_opt_in {
        return TorRuntimePrivateAlphaLocalSpawnFinalManualReviewState::FinalManualReviewOnly;
    }
    if live_guard_blocks || command_blocked {
        return TorRuntimePrivateAlphaLocalSpawnFinalManualReviewState::SpawnBlockedByLiveGuard;
    }
    TorRuntimePrivateAlphaLocalSpawnFinalManualReviewState::NotReadyForLiveSpawn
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
        return TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::FutureSpawnBranchRequiresExplicitReview;
    }
    TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::NotReadyForLiveSpawn
}

/// Plans private-alpha local spawn final manual review labels without spawning Tor.
pub fn plan_tor_runtime_private_alpha_local_spawn_final_manual_review(
) -> TorRuntimePrivateAlphaLocalSpawnFinalManualReviewDiagnostics {
    let live_guard = plan_tor_runtime_private_alpha_local_spawn_live_guard_review();

    let live_guard_checked = live_guard.tor_private_alpha_local_spawn_live_guard_review_enabled
        && live_guard.tor_private_alpha_local_spawn_live_guard_review_diagnostics_only
        && live_guard.tor_upstream_live_guard_prerequisites_checked;
    let preflight_checked =
        live_guard.tor_private_alpha_local_spawn_live_guard_review_preflight_checked;
    let manual_command_review_checked =
        live_guard.tor_private_alpha_local_spawn_live_guard_review_manual_command_review_checked;
    let manual_command_checked =
        live_guard.tor_private_alpha_local_spawn_live_guard_review_manual_command_checked;
    let opt_in_impl_checked =
        live_guard.tor_private_alpha_local_spawn_live_guard_review_opt_in_implementation_checked;
    let dry_run_checked =
        live_guard.tor_private_alpha_local_spawn_live_guard_review_dry_run_checked;
    let execution_gate_checked =
        live_guard.tor_private_alpha_local_spawn_live_guard_review_execution_gate_checked;
    let design_checked = live_guard.tor_private_alpha_local_spawn_live_guard_review_design_checked;
    let binary_checked =
        live_guard.tor_private_alpha_local_spawn_live_guard_review_binary_detection_checked;
    let launch_checked =
        live_guard.tor_private_alpha_local_spawn_live_guard_review_launch_command_checked;
    let supervision_checked =
        live_guard.tor_private_alpha_local_spawn_live_guard_review_process_supervision_checked;
    let readiness_not_live =
        live_guard.tor_private_alpha_local_spawn_live_guard_review_readiness_remains_not_live;

    let all_checked = live_guard_checked
        && preflight_checked
        && manual_command_review_checked
        && manual_command_checked
        && opt_in_impl_checked
        && dry_run_checked
        && execution_gate_checked
        && design_checked
        && binary_checked
        && launch_checked
        && supervision_checked
        && readiness_not_live;

    let explicit_opt_in = tor_runtime_tests_enabled();
    let live_guard_blocks =
        DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_LIVE_GUARD_BLOCKS_SPAWN_BY_DEFAULT;
    let command_blocked =
        live_guard.tor_private_alpha_local_spawn_manual_command_blocked_by_default;
    let state = derive_final_manual_review_state(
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

    TorRuntimePrivateAlphaLocalSpawnFinalManualReviewDiagnostics {
        tor_private_alpha_local_spawn_final_manual_review_enabled:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_FINAL_MANUAL_REVIEW_ENABLED,
        tor_private_alpha_local_spawn_final_manual_review_diagnostics_only:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_FINAL_MANUAL_REVIEW_DIAGNOSTICS_ONLY,
        tor_private_alpha_local_spawn_final_manual_review_enabled_by_default:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_FINAL_MANUAL_REVIEW_ENABLED_BY_DEFAULT,
        tor_private_alpha_local_spawn_final_manual_review_state: if !explicit_opt_in && all_checked {
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_FINAL_MANUAL_REVIEW_STATE
        } else {
            state.as_str()
        },
        tor_private_alpha_local_spawn_final_manual_review_decision:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_FINAL_MANUAL_REVIEW_DECISION,
        tor_private_alpha_local_spawn_final_manual_review_requires_manual_validation:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_FINAL_MANUAL_REVIEW_REQUIRES_MANUAL_VALIDATION,
        tor_private_alpha_local_spawn_final_manual_review_requires_explicit_opt_in:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_FINAL_MANUAL_REVIEW_REQUIRES_EXPLICIT_OPT_IN,
        tor_private_alpha_local_spawn_final_manual_review_live_guard_checked: live_guard_checked
            && DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_FINAL_MANUAL_REVIEW_LIVE_GUARD_CHECKED,
        tor_private_alpha_local_spawn_final_manual_review_preflight_checked: preflight_checked
            && DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_FINAL_MANUAL_REVIEW_PREFLIGHT_CHECKED,
        tor_private_alpha_local_spawn_final_manual_review_manual_command_review_checked:
            manual_command_review_checked
                && DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_FINAL_MANUAL_REVIEW_MANUAL_COMMAND_REVIEW_CHECKED,
        tor_private_alpha_local_spawn_final_manual_review_manual_command_checked:
            manual_command_checked
                && DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_FINAL_MANUAL_REVIEW_MANUAL_COMMAND_CHECKED,
        tor_private_alpha_local_spawn_final_manual_review_opt_in_implementation_checked:
            opt_in_impl_checked
                && DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_FINAL_MANUAL_REVIEW_OPT_IN_IMPLEMENTATION_CHECKED,
        tor_private_alpha_local_spawn_final_manual_review_dry_run_checked: dry_run_checked
            && DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_FINAL_MANUAL_REVIEW_DRY_RUN_CHECKED,
        tor_private_alpha_local_spawn_final_manual_review_execution_gate_checked:
            execution_gate_checked
                && DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_FINAL_MANUAL_REVIEW_EXECUTION_GATE_CHECKED,
        tor_private_alpha_local_spawn_final_manual_review_design_checked: design_checked
            && DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_FINAL_MANUAL_REVIEW_DESIGN_CHECKED,
        tor_private_alpha_local_spawn_final_manual_review_binary_detection_checked: binary_checked
            && DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_FINAL_MANUAL_REVIEW_BINARY_DETECTION_CHECKED,
        tor_private_alpha_local_spawn_final_manual_review_launch_command_checked: launch_checked
            && DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_FINAL_MANUAL_REVIEW_LAUNCH_COMMAND_CHECKED,
        tor_private_alpha_local_spawn_final_manual_review_process_supervision_checked:
            supervision_checked
                && DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_FINAL_MANUAL_REVIEW_PROCESS_SUPERVISION_CHECKED,
        tor_private_alpha_local_spawn_final_manual_review_readiness_remains_not_live:
            readiness_not_live
                && DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_FINAL_MANUAL_REVIEW_READINESS_REMAINS_NOT_LIVE,
        tor_private_alpha_local_spawn_final_manual_review_inert_in_ci:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_FINAL_MANUAL_REVIEW_INERT_IN_CI,
        tor_private_alpha_local_spawn_final_manual_review_inert_by_default:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_FINAL_MANUAL_REVIEW_INERT_BY_DEFAULT,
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
        tor_upstream_final_manual_review_prerequisites_checked: all_checked,
        tor_private_alpha_local_spawn_final_manual_review_check_command:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_FINAL_MANUAL_REVIEW_CHECK_COMMAND,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_env_lock::ClearedTorRuntimeTestEnv;

    #[test]
    fn private_alpha_local_spawn_final_manual_review_remains_inert_by_default() {
        let _env = ClearedTorRuntimeTestEnv::new();

        let final_review =
            TorRuntimePrivateAlphaLocalSpawnFinalManualReviewDiagnostics::scaffold_defaults();
        assert!(final_review.is_final_manual_review_inert_by_default());
        assert!(final_review.final_review_blocks_spawn_and_not_ready_for_live());
        assert!(!final_review.tor_private_alpha_local_spawn_final_manual_review_enabled_by_default);
        assert!(final_review.tor_private_alpha_local_spawn_final_manual_review_diagnostics_only);
        assert!(
            final_review
                .tor_private_alpha_local_spawn_final_manual_review_requires_manual_validation
        );
        assert!(
            final_review.tor_private_alpha_local_spawn_final_manual_review_requires_explicit_opt_in
        );
        assert!(final_review.tor_private_alpha_local_spawn_final_manual_review_live_guard_checked);
        assert!(final_review.tor_private_alpha_local_spawn_final_manual_review_preflight_checked);
        assert!(
            final_review
                .tor_private_alpha_local_spawn_final_manual_review_manual_command_review_checked
        );
        assert!(
            final_review.tor_private_alpha_local_spawn_final_manual_review_manual_command_checked
        );
        assert!(
            final_review
                .tor_private_alpha_local_spawn_final_manual_review_opt_in_implementation_checked
        );
        assert!(final_review.tor_private_alpha_local_spawn_final_manual_review_dry_run_checked);
        assert!(
            final_review.tor_private_alpha_local_spawn_final_manual_review_execution_gate_checked
        );
        assert!(final_review.tor_private_alpha_local_spawn_final_manual_review_design_checked);
        assert!(
            final_review.tor_private_alpha_local_spawn_final_manual_review_binary_detection_checked
        );
        assert!(
            final_review.tor_private_alpha_local_spawn_final_manual_review_launch_command_checked
        );
        assert!(
            final_review
                .tor_private_alpha_local_spawn_final_manual_review_process_supervision_checked
        );
        assert!(
            final_review
                .tor_private_alpha_local_spawn_final_manual_review_readiness_remains_not_live
        );
        assert!(final_review.tor_private_alpha_local_spawn_final_manual_review_inert_in_ci);
        assert!(final_review.tor_private_alpha_local_spawn_final_manual_review_inert_by_default);
        assert!(final_review.tor_private_alpha_local_spawn_live_guard_blocks_spawn_by_default);
        assert!(final_review.tor_private_alpha_local_spawn_manual_command_blocked_by_default);
        assert!(!final_review.tor_private_alpha_local_spawn_raw_path_exposed);
        assert!(!final_review.tor_private_alpha_local_spawn_live_capability_reachable_by_default);
        assert!(!final_review.tor_binary_executed);
        assert!(!final_review.tor_process_spawned);
        assert!(!final_review.tor_process_id_assigned);
        assert!(!final_review.tor_process_stdout_streamed);
        assert!(!final_review.tor_process_stderr_streamed);
        assert!(!final_review.tor_process_output_parsed);
        assert!(!final_review.tor_bootstrap_progress_parsed);
        assert!(!final_review.tor_readiness_derived_from_live_process);
        assert!(!final_review.tor_control_port_used);
        assert!(!final_review.tor_control_port_queried);
        assert!(!final_review.tor_socks_port_probed);
        assert!(!final_review.cef_proxy_apply_performed);
        assert!(!final_review.external_browsing_unlocked);
        assert!(final_review.tor_upstream_final_manual_review_prerequisites_checked);
        assert_eq!(
            final_review.tor_private_alpha_local_spawn_final_manual_review_state,
            "final_manual_review_only"
        );
        assert_eq!(
            final_review.tor_private_alpha_local_spawn_final_manual_review_decision,
            "not_ready_for_live_spawn"
        );
        assert_eq!(
            final_review.tor_private_alpha_local_spawn_future_branch_recommendation,
            "manual_validation_required"
        );
        assert_eq!(
            final_review.tor_private_alpha_local_spawn_final_manual_review_check_command,
            "tor-runtime-private-alpha-local-spawn-final-manual-review-check"
        );
    }

    #[test]
    fn placeholder_evaluators_remain_final_manual_review_only_without_spawn() {
        let final_review = TorRuntimePrivateAlphaLocalSpawnFinalManualReviewScaffold::evaluate_tor_private_alpha_local_spawn_final_manual_review_placeholder();
        assert!(!final_review.raw_path_exposed);
        assert!(!final_review.live_capability_reachable);
        assert!(!final_review.spawn_allowed);
        assert!(final_review.live_guard_blocks_spawn);
        assert_eq!(final_review.state.as_str(), "final_manual_review_only");

        let prerequisites = TorRuntimePrivateAlphaLocalSpawnFinalManualReviewScaffold::evaluate_tor_private_alpha_local_spawn_final_manual_review_prerequisites_placeholder();
        assert!(!prerequisites.process_spawned);
        assert_eq!(
            prerequisites.decision.as_str(),
            "manual_validation_required"
        );

        let ci = TorRuntimePrivateAlphaLocalSpawnFinalManualReviewScaffold::evaluate_tor_private_alpha_local_spawn_final_manual_review_ci_inertness_placeholder();
        assert!(!ci.binary_executed);
        assert_eq!(ci.state.as_str(), "inert_in_ci");

        let process = TorRuntimePrivateAlphaLocalSpawnFinalManualReviewScaffold::evaluate_tor_private_alpha_local_spawn_final_manual_review_process_placeholder();
        assert!(!process.process_id_assigned);
        assert_eq!(process.decision.as_str(), "not_ready_for_live_spawn");

        let unlock = TorRuntimePrivateAlphaLocalSpawnFinalManualReviewScaffold::evaluate_tor_private_alpha_local_spawn_final_manual_review_unlock_placeholder();
        assert!(!unlock.external_browsing_unlocked);
        assert!(!unlock.cef_proxy_apply_performed);
    }

    #[test]
    fn final_manual_review_remains_blocked_when_opted_in() {
        let _env = ClearedTorRuntimeTestEnv::new();
        std::env::set_var("LTOR_RUN_TOR_RUNTIME_TESTS", "1");

        let final_review = plan_tor_runtime_private_alpha_local_spawn_final_manual_review();
        assert!(final_review.tor_upstream_final_manual_review_prerequisites_checked);
        assert!(final_review.tor_private_alpha_local_spawn_live_guard_blocks_spawn_by_default);
        assert!(final_review.tor_private_alpha_local_spawn_manual_command_blocked_by_default);
        assert!(!final_review.tor_private_alpha_local_spawn_live_capability_reachable_by_default);
        assert!(!final_review.tor_process_spawned);
        assert!(!final_review.tor_binary_executed);
        assert_eq!(
            final_review.tor_private_alpha_local_spawn_final_manual_review_decision,
            "not_ready_for_live_spawn"
        );
        assert_eq!(
            final_review.tor_private_alpha_local_spawn_final_manual_review_state,
            "spawn_blocked_by_live_guard"
        );
        assert_eq!(
            final_review.tor_private_alpha_local_spawn_future_branch_recommendation,
            "future_spawn_branch_requires_explicit_review"
        );

        std::env::remove_var("LTOR_RUN_TOR_RUNTIME_TESTS");
    }
}
