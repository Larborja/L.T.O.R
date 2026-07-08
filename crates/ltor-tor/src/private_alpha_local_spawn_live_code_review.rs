//! Tor runtime private-alpha local spawn live code review (diagnostics/check-only).
//!
//! Review checkpoint for readiness before any later branch introduces real live spawn code.
//! Reviews actual opt-in scaffold and all upstream guards without spawning Tor, executing a
//! binary, connecting, observing a live process, parsing output, querying the control port,
//! probing SOCKS, applying CEF proxy settings, or unlocking browsing.

use ltor_core::{
    DEFAULT_CEF_PROXY_APPLY_PERFORMED, DEFAULT_CLEARNET_FALLBACK_ALLOWED,
    DEFAULT_PROXY_BYPASS_ALLOWED, DEFAULT_TOR_BINARY_EXECUTED,
    DEFAULT_TOR_BOOTSTRAP_PROGRESS_PARSED, DEFAULT_TOR_CONTROL_PORT_QUERIED,
    DEFAULT_TOR_CONTROL_PORT_USED, DEFAULT_TOR_DNS_LEAK_TEST_PERFORMED,
    DEFAULT_TOR_LAUNCH_NETWORK_VALIDATION_PERFORMED, DEFAULT_TOR_LAUNCH_UNLOCKS_EXTERNAL_BROWSING,
    DEFAULT_TOR_MANUAL_LAUNCH_DNS_LEAK_WARNING_PRESENT,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_FUTURE_BRANCH_RECOMMENDATION,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_LIVE_CAPABILITY_REACHABLE_BY_DEFAULT,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_LIVE_CODE_REVIEW_ACTUAL_OPT_IN_SCAFFOLD_CHECKED,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_LIVE_CODE_REVIEW_AUTHORIZES_LIVE_SPAWN,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_LIVE_CODE_REVIEW_BINARY_DETECTION_CHECKED,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_LIVE_CODE_REVIEW_CHECK_COMMAND,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_LIVE_CODE_REVIEW_DECISION,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_LIVE_CODE_REVIEW_DESIGN_CHECKED,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_LIVE_CODE_REVIEW_DIAGNOSTICS_ONLY,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_LIVE_CODE_REVIEW_DRY_RUN_CHECKED,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_LIVE_CODE_REVIEW_ENABLED,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_LIVE_CODE_REVIEW_ENABLED_BY_DEFAULT,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_LIVE_CODE_REVIEW_EXECUTION_GATE_CHECKED,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_LIVE_CODE_REVIEW_FINAL_MANUAL_REVIEW_CHECKED,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_LIVE_CODE_REVIEW_INERT_BY_DEFAULT,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_LIVE_CODE_REVIEW_INERT_IN_CI,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_LIVE_CODE_REVIEW_LAUNCH_COMMAND_CHECKED,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_LIVE_CODE_REVIEW_LIVE_CODE_ADDED,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_LIVE_CODE_REVIEW_LIVE_GUARD_CHECKED,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_LIVE_CODE_REVIEW_MANUAL_COMMAND_CHECKED,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_LIVE_CODE_REVIEW_MANUAL_COMMAND_REVIEW_CHECKED,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_LIVE_CODE_REVIEW_OPT_IN_IMPLEMENTATION_CHECKED,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_LIVE_CODE_REVIEW_PREFLIGHT_CHECKED,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_LIVE_CODE_REVIEW_PROCESS_SUPERVISION_CHECKED,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_LIVE_CODE_REVIEW_READINESS_REMAINS_NOT_LIVE,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_LIVE_CODE_REVIEW_REQUIRES_EXPLICIT_FUTURE_BRANCH,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_LIVE_CODE_REVIEW_REQUIRES_EXPLICIT_OPT_IN,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_LIVE_CODE_REVIEW_REQUIRES_MANUAL_VALIDATION,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_LIVE_CODE_REVIEW_STATE,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_LIVE_GUARD_BLOCKS_SPAWN_BY_DEFAULT,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_MANUAL_COMMAND_BLOCKED_BY_DEFAULT,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_RAW_PATH_EXPOSED, DEFAULT_TOR_PROCESS_ID_ASSIGNED,
    DEFAULT_TOR_PROCESS_OUTPUT_PARSED, DEFAULT_TOR_PROCESS_SPAWNED,
    DEFAULT_TOR_PROCESS_STDERR_STREAMED, DEFAULT_TOR_PROCESS_STDOUT_STREAMED,
    DEFAULT_TOR_READINESS_DERIVED_FROM_LIVE_PROCESS, DEFAULT_TOR_SOCKS_PORT_PROBED,
};

use crate::{
    plan_tor_runtime_private_alpha_local_spawn_actual_opt_in_scaffold,
    plan_tor_runtime_private_alpha_local_spawn_final_manual_review, tor_runtime_tests_enabled,
    TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorRuntimePrivateAlphaLocalSpawnLiveCodeReviewState {
    LiveCodeReviewOnly,
    ManualValidationRequired,
    FutureLiveCodeRequiresExplicitBranch,
    SpawnBlockedByLiveGuard,
    InertInCi,
    NotReadyForLiveSpawn,
    Unknown,
}

impl TorRuntimePrivateAlphaLocalSpawnLiveCodeReviewState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::LiveCodeReviewOnly => "live_code_review_only",
            Self::ManualValidationRequired => "manual_validation_required",
            Self::FutureLiveCodeRequiresExplicitBranch => {
                "future_live_code_requires_explicit_branch"
            }
            Self::SpawnBlockedByLiveGuard => "spawn_blocked_by_live_guard",
            Self::InertInCi => "inert_in_ci",
            Self::NotReadyForLiveSpawn => "not_ready_for_live_spawn",
            Self::Unknown => "unknown",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorRuntimePrivateAlphaLocalSpawnLiveCodeReviewDecision {
    Deny,
    Block,
    LiveCodeReviewOnly,
    ManualValidationRequired,
    FutureLiveCodeRequiresExplicitBranch,
    NotReadyForLiveSpawn,
}

impl TorRuntimePrivateAlphaLocalSpawnLiveCodeReviewDecision {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Deny => "deny",
            Self::Block => "block",
            Self::LiveCodeReviewOnly => "live_code_review_only",
            Self::ManualValidationRequired => "manual_validation_required",
            Self::FutureLiveCodeRequiresExplicitBranch => {
                "future_live_code_requires_explicit_branch"
            }
            Self::NotReadyForLiveSpawn => "not_ready_for_live_spawn",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorRuntimePrivateAlphaLocalSpawnLiveCodeReviewPlaceholderResult {
    pub state: TorRuntimePrivateAlphaLocalSpawnLiveCodeReviewState,
    pub decision: TorRuntimePrivateAlphaLocalSpawnLiveCodeReviewDecision,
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
pub struct TorRuntimePrivateAlphaLocalSpawnLiveCodeReviewDiagnostics {
    pub tor_private_alpha_local_spawn_live_code_review_enabled: bool,
    pub tor_private_alpha_local_spawn_live_code_review_diagnostics_only: bool,
    pub tor_private_alpha_local_spawn_live_code_review_enabled_by_default: bool,
    pub tor_private_alpha_local_spawn_live_code_review_state: &'static str,
    pub tor_private_alpha_local_spawn_live_code_review_decision: &'static str,
    pub tor_private_alpha_local_spawn_live_code_review_requires_manual_validation: bool,
    pub tor_private_alpha_local_spawn_live_code_review_requires_explicit_opt_in: bool,
    pub tor_private_alpha_local_spawn_live_code_review_requires_explicit_future_branch: bool,
    pub tor_private_alpha_local_spawn_live_code_review_actual_opt_in_scaffold_checked: bool,
    pub tor_private_alpha_local_spawn_live_code_review_final_manual_review_checked: bool,
    pub tor_private_alpha_local_spawn_live_code_review_live_guard_checked: bool,
    pub tor_private_alpha_local_spawn_live_code_review_preflight_checked: bool,
    pub tor_private_alpha_local_spawn_live_code_review_manual_command_review_checked: bool,
    pub tor_private_alpha_local_spawn_live_code_review_manual_command_checked: bool,
    pub tor_private_alpha_local_spawn_live_code_review_opt_in_implementation_checked: bool,
    pub tor_private_alpha_local_spawn_live_code_review_dry_run_checked: bool,
    pub tor_private_alpha_local_spawn_live_code_review_execution_gate_checked: bool,
    pub tor_private_alpha_local_spawn_live_code_review_design_checked: bool,
    pub tor_private_alpha_local_spawn_live_code_review_binary_detection_checked: bool,
    pub tor_private_alpha_local_spawn_live_code_review_launch_command_checked: bool,
    pub tor_private_alpha_local_spawn_live_code_review_process_supervision_checked: bool,
    pub tor_private_alpha_local_spawn_live_code_review_readiness_remains_not_live: bool,
    pub tor_private_alpha_local_spawn_live_code_review_inert_in_ci: bool,
    pub tor_private_alpha_local_spawn_live_code_review_inert_by_default: bool,
    pub tor_private_alpha_local_spawn_live_code_review_authorizes_live_spawn: bool,
    pub tor_private_alpha_local_spawn_live_code_review_live_code_added: bool,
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
    pub tor_upstream_live_code_review_prerequisites_checked: bool,
    pub tor_private_alpha_local_spawn_live_code_review_check_command: &'static str,
}

impl TorRuntimePrivateAlphaLocalSpawnLiveCodeReviewDiagnostics {
    pub fn scaffold_defaults() -> Self {
        plan_tor_runtime_private_alpha_local_spawn_live_code_review()
    }

    pub fn is_live_code_review_inert_by_default(&self) -> bool {
        self.tor_private_alpha_local_spawn_live_code_review_enabled
            && !self.tor_private_alpha_local_spawn_live_code_review_enabled_by_default
            && self.tor_private_alpha_local_spawn_live_code_review_diagnostics_only
            && self.tor_private_alpha_local_spawn_live_code_review_requires_manual_validation
            && self.tor_private_alpha_local_spawn_live_code_review_requires_explicit_opt_in
            && self.tor_private_alpha_local_spawn_live_code_review_requires_explicit_future_branch
            && self.tor_private_alpha_local_spawn_live_code_review_actual_opt_in_scaffold_checked
            && self.tor_private_alpha_local_spawn_live_code_review_final_manual_review_checked
            && self.tor_private_alpha_local_spawn_live_code_review_live_guard_checked
            && self.tor_private_alpha_local_spawn_live_code_review_preflight_checked
            && self.tor_private_alpha_local_spawn_live_code_review_manual_command_review_checked
            && self.tor_private_alpha_local_spawn_live_code_review_manual_command_checked
            && self.tor_private_alpha_local_spawn_live_code_review_opt_in_implementation_checked
            && self.tor_private_alpha_local_spawn_live_code_review_dry_run_checked
            && self.tor_private_alpha_local_spawn_live_code_review_execution_gate_checked
            && self.tor_private_alpha_local_spawn_live_code_review_design_checked
            && self.tor_private_alpha_local_spawn_live_code_review_binary_detection_checked
            && self.tor_private_alpha_local_spawn_live_code_review_launch_command_checked
            && self.tor_private_alpha_local_spawn_live_code_review_process_supervision_checked
            && self.tor_private_alpha_local_spawn_live_code_review_readiness_remains_not_live
            && self.tor_private_alpha_local_spawn_live_code_review_inert_in_ci
            && self.tor_private_alpha_local_spawn_live_code_review_inert_by_default
            && !self.tor_private_alpha_local_spawn_live_code_review_authorizes_live_spawn
            && !self.tor_private_alpha_local_spawn_live_code_review_live_code_added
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
            && self.tor_upstream_live_code_review_prerequisites_checked
    }

    pub fn live_code_review_blocks_spawn_and_not_ready_for_live(&self) -> bool {
        self.tor_upstream_live_code_review_prerequisites_checked
            && !self.tor_private_alpha_local_spawn_live_code_review_authorizes_live_spawn
            && !self.tor_private_alpha_local_spawn_live_code_review_live_code_added
            && self.tor_private_alpha_local_spawn_live_guard_blocks_spawn_by_default
            && self.tor_private_alpha_local_spawn_manual_command_blocked_by_default
            && !self.tor_private_alpha_local_spawn_live_capability_reachable_by_default
            && !self.tor_binary_executed
            && !self.tor_process_spawned
            && (self.tor_private_alpha_local_spawn_live_code_review_decision
                == "not_ready_for_live_spawn"
                || self.tor_private_alpha_local_spawn_live_code_review_decision
                    == "manual_validation_required"
                || self.tor_private_alpha_local_spawn_live_code_review_decision
                    == "live_code_review_only"
                || self.tor_private_alpha_local_spawn_live_code_review_decision
                    == "future_live_code_requires_explicit_branch")
    }
}

pub struct TorRuntimePrivateAlphaLocalSpawnLiveCodeReviewScaffold;

impl TorRuntimePrivateAlphaLocalSpawnLiveCodeReviewScaffold {
    pub fn evaluate_tor_private_alpha_local_spawn_live_code_review_placeholder(
    ) -> TorRuntimePrivateAlphaLocalSpawnLiveCodeReviewPlaceholderResult {
        live_code_review_only_result(
            TorRuntimePrivateAlphaLocalSpawnLiveCodeReviewState::LiveCodeReviewOnly,
            TorRuntimePrivateAlphaLocalSpawnLiveCodeReviewDecision::LiveCodeReviewOnly,
            TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::ManualValidationRequired,
            "tor_private_alpha_local_spawn_live_code_review_only",
            "Private-alpha local spawn live code review is diagnostics-only and disabled by default.",
        )
    }

    pub fn evaluate_tor_private_alpha_local_spawn_live_code_review_prerequisites_placeholder(
    ) -> TorRuntimePrivateAlphaLocalSpawnLiveCodeReviewPlaceholderResult {
        live_code_review_only_result(
            TorRuntimePrivateAlphaLocalSpawnLiveCodeReviewState::ManualValidationRequired,
            TorRuntimePrivateAlphaLocalSpawnLiveCodeReviewDecision::ManualValidationRequired,
            TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::ManualValidationRequired,
            "tor_private_alpha_local_spawn_live_code_review_prerequisites_checked",
            "Live code review confirms upstream prerequisites; spawn remains blocked.",
        )
    }

    pub fn evaluate_tor_private_alpha_local_spawn_live_code_review_ci_inertness_placeholder(
    ) -> TorRuntimePrivateAlphaLocalSpawnLiveCodeReviewPlaceholderResult {
        live_code_review_only_result(
            TorRuntimePrivateAlphaLocalSpawnLiveCodeReviewState::InertInCi,
            TorRuntimePrivateAlphaLocalSpawnLiveCodeReviewDecision::Deny,
            TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::Blocked,
            "tor_private_alpha_local_spawn_live_code_review_inert_in_ci",
            "Live code review remains inert in CI and default runtime.",
        )
    }

    pub fn evaluate_tor_private_alpha_local_spawn_live_code_review_process_placeholder(
    ) -> TorRuntimePrivateAlphaLocalSpawnLiveCodeReviewPlaceholderResult {
        live_code_review_only_result(
            TorRuntimePrivateAlphaLocalSpawnLiveCodeReviewState::SpawnBlockedByLiveGuard,
            TorRuntimePrivateAlphaLocalSpawnLiveCodeReviewDecision::NotReadyForLiveSpawn,
            TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::NotReadyForLiveSpawn,
            "tor_private_alpha_local_spawn_live_code_review_process_denied",
            "Tor process is not spawned by the live code review checkpoint.",
        )
    }

    pub fn evaluate_tor_private_alpha_local_spawn_live_code_review_unlock_placeholder(
    ) -> TorRuntimePrivateAlphaLocalSpawnLiveCodeReviewPlaceholderResult {
        live_code_review_only_result(
            TorRuntimePrivateAlphaLocalSpawnLiveCodeReviewState::SpawnBlockedByLiveGuard,
            TorRuntimePrivateAlphaLocalSpawnLiveCodeReviewDecision::Deny,
            TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::Blocked,
            "tor_private_alpha_local_spawn_live_code_review_unlock_denied",
            "Live code review does not unlock CEF proxy apply or external browsing.",
        )
    }
}

fn live_code_review_only_result(
    state: TorRuntimePrivateAlphaLocalSpawnLiveCodeReviewState,
    decision: TorRuntimePrivateAlphaLocalSpawnLiveCodeReviewDecision,
    future_branch_recommendation: TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation,
    reason_code: &'static str,
    user_safe_message: &'static str,
) -> TorRuntimePrivateAlphaLocalSpawnLiveCodeReviewPlaceholderResult {
    TorRuntimePrivateAlphaLocalSpawnLiveCodeReviewPlaceholderResult {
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

fn derive_live_code_review_state(
    explicit_opt_in: bool,
    all_checked: bool,
    live_guard_blocks: bool,
    command_blocked: bool,
) -> TorRuntimePrivateAlphaLocalSpawnLiveCodeReviewState {
    if !all_checked {
        return TorRuntimePrivateAlphaLocalSpawnLiveCodeReviewState::NotReadyForLiveSpawn;
    }
    if !explicit_opt_in {
        return TorRuntimePrivateAlphaLocalSpawnLiveCodeReviewState::LiveCodeReviewOnly;
    }
    if live_guard_blocks || command_blocked {
        return TorRuntimePrivateAlphaLocalSpawnLiveCodeReviewState::SpawnBlockedByLiveGuard;
    }
    TorRuntimePrivateAlphaLocalSpawnLiveCodeReviewState::NotReadyForLiveSpawn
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
        return TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::FutureLiveCodeRequiresExplicitBranch;
    }
    TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::NotReadyForLiveSpawn
}

/// Plans private-alpha local spawn live code review labels without spawning Tor.
pub fn plan_tor_runtime_private_alpha_local_spawn_live_code_review(
) -> TorRuntimePrivateAlphaLocalSpawnLiveCodeReviewDiagnostics {
    let actual_opt_in = plan_tor_runtime_private_alpha_local_spawn_actual_opt_in_scaffold();
    let final_review = plan_tor_runtime_private_alpha_local_spawn_final_manual_review();

    let actual_opt_in_scaffold_checked = actual_opt_in
        .tor_private_alpha_local_spawn_actual_opt_in_scaffold_enabled
        && actual_opt_in
            .tor_private_alpha_local_spawn_actual_opt_in_scaffold_diagnostics_only_in_default
        && actual_opt_in.tor_upstream_actual_opt_in_prerequisites_met;
    let final_manual_review_checked =
        actual_opt_in.tor_private_alpha_local_spawn_actual_opt_in_requires_final_manual_review;
    let live_guard_checked =
        actual_opt_in.tor_private_alpha_local_spawn_actual_opt_in_requires_live_guard_review;
    let preflight_checked =
        actual_opt_in.tor_private_alpha_local_spawn_actual_opt_in_requires_preflight_checks;
    let manual_command_review_checked =
        actual_opt_in.tor_private_alpha_local_spawn_actual_opt_in_requires_manual_command_review;
    let manual_command_checked =
        actual_opt_in.tor_private_alpha_local_spawn_actual_opt_in_requires_manual_command;
    let opt_in_impl_checked =
        actual_opt_in.tor_private_alpha_local_spawn_actual_opt_in_requires_opt_in_implementation;
    let dry_run_checked =
        actual_opt_in.tor_private_alpha_local_spawn_actual_opt_in_requires_dry_run;
    let execution_gate_checked =
        actual_opt_in.tor_private_alpha_local_spawn_actual_opt_in_requires_execution_gate;
    let design_checked =
        final_review.tor_private_alpha_local_spawn_final_manual_review_design_checked;
    let binary_checked =
        actual_opt_in.tor_private_alpha_local_spawn_actual_opt_in_requires_binary_detection;
    let launch_checked =
        actual_opt_in.tor_private_alpha_local_spawn_actual_opt_in_requires_launch_command;
    let supervision_checked =
        actual_opt_in.tor_private_alpha_local_spawn_actual_opt_in_requires_process_supervision;
    let readiness_not_live =
        final_review.tor_private_alpha_local_spawn_final_manual_review_readiness_remains_not_live;

    let all_checked = actual_opt_in_scaffold_checked
        && final_manual_review_checked
        && live_guard_checked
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
        actual_opt_in.tor_private_alpha_local_spawn_manual_command_blocked_by_default;
    let state = derive_live_code_review_state(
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

    TorRuntimePrivateAlphaLocalSpawnLiveCodeReviewDiagnostics {
        tor_private_alpha_local_spawn_live_code_review_enabled:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_LIVE_CODE_REVIEW_ENABLED,
        tor_private_alpha_local_spawn_live_code_review_diagnostics_only:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_LIVE_CODE_REVIEW_DIAGNOSTICS_ONLY,
        tor_private_alpha_local_spawn_live_code_review_enabled_by_default:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_LIVE_CODE_REVIEW_ENABLED_BY_DEFAULT,
        tor_private_alpha_local_spawn_live_code_review_state: if !explicit_opt_in && all_checked {
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_LIVE_CODE_REVIEW_STATE
        } else {
            state.as_str()
        },
        tor_private_alpha_local_spawn_live_code_review_decision:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_LIVE_CODE_REVIEW_DECISION,
        tor_private_alpha_local_spawn_live_code_review_requires_manual_validation:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_LIVE_CODE_REVIEW_REQUIRES_MANUAL_VALIDATION,
        tor_private_alpha_local_spawn_live_code_review_requires_explicit_opt_in:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_LIVE_CODE_REVIEW_REQUIRES_EXPLICIT_OPT_IN,
        tor_private_alpha_local_spawn_live_code_review_requires_explicit_future_branch:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_LIVE_CODE_REVIEW_REQUIRES_EXPLICIT_FUTURE_BRANCH,
        tor_private_alpha_local_spawn_live_code_review_actual_opt_in_scaffold_checked:
            actual_opt_in_scaffold_checked
                && DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_LIVE_CODE_REVIEW_ACTUAL_OPT_IN_SCAFFOLD_CHECKED,
        tor_private_alpha_local_spawn_live_code_review_final_manual_review_checked:
            final_manual_review_checked
                && DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_LIVE_CODE_REVIEW_FINAL_MANUAL_REVIEW_CHECKED,
        tor_private_alpha_local_spawn_live_code_review_live_guard_checked: live_guard_checked
            && DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_LIVE_CODE_REVIEW_LIVE_GUARD_CHECKED,
        tor_private_alpha_local_spawn_live_code_review_preflight_checked: preflight_checked
            && DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_LIVE_CODE_REVIEW_PREFLIGHT_CHECKED,
        tor_private_alpha_local_spawn_live_code_review_manual_command_review_checked:
            manual_command_review_checked
                && DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_LIVE_CODE_REVIEW_MANUAL_COMMAND_REVIEW_CHECKED,
        tor_private_alpha_local_spawn_live_code_review_manual_command_checked: manual_command_checked
            && DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_LIVE_CODE_REVIEW_MANUAL_COMMAND_CHECKED,
        tor_private_alpha_local_spawn_live_code_review_opt_in_implementation_checked:
            opt_in_impl_checked
                && DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_LIVE_CODE_REVIEW_OPT_IN_IMPLEMENTATION_CHECKED,
        tor_private_alpha_local_spawn_live_code_review_dry_run_checked: dry_run_checked
            && DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_LIVE_CODE_REVIEW_DRY_RUN_CHECKED,
        tor_private_alpha_local_spawn_live_code_review_execution_gate_checked: execution_gate_checked
            && DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_LIVE_CODE_REVIEW_EXECUTION_GATE_CHECKED,
        tor_private_alpha_local_spawn_live_code_review_design_checked: design_checked
            && DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_LIVE_CODE_REVIEW_DESIGN_CHECKED,
        tor_private_alpha_local_spawn_live_code_review_binary_detection_checked: binary_checked
            && DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_LIVE_CODE_REVIEW_BINARY_DETECTION_CHECKED,
        tor_private_alpha_local_spawn_live_code_review_launch_command_checked: launch_checked
            && DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_LIVE_CODE_REVIEW_LAUNCH_COMMAND_CHECKED,
        tor_private_alpha_local_spawn_live_code_review_process_supervision_checked:
            supervision_checked
                && DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_LIVE_CODE_REVIEW_PROCESS_SUPERVISION_CHECKED,
        tor_private_alpha_local_spawn_live_code_review_readiness_remains_not_live: readiness_not_live
            && DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_LIVE_CODE_REVIEW_READINESS_REMAINS_NOT_LIVE,
        tor_private_alpha_local_spawn_live_code_review_inert_in_ci:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_LIVE_CODE_REVIEW_INERT_IN_CI,
        tor_private_alpha_local_spawn_live_code_review_inert_by_default:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_LIVE_CODE_REVIEW_INERT_BY_DEFAULT,
        tor_private_alpha_local_spawn_live_code_review_authorizes_live_spawn:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_LIVE_CODE_REVIEW_AUTHORIZES_LIVE_SPAWN,
        tor_private_alpha_local_spawn_live_code_review_live_code_added:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_LIVE_CODE_REVIEW_LIVE_CODE_ADDED,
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
        tor_upstream_live_code_review_prerequisites_checked: all_checked,
        tor_private_alpha_local_spawn_live_code_review_check_command:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_LIVE_CODE_REVIEW_CHECK_COMMAND,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_env_lock::ClearedTorRuntimeTestEnv;

    #[test]
    fn private_alpha_local_spawn_live_code_review_remains_inert_by_default() {
        let _env = ClearedTorRuntimeTestEnv::new();

        let live_code_review =
            TorRuntimePrivateAlphaLocalSpawnLiveCodeReviewDiagnostics::scaffold_defaults();
        assert!(live_code_review.is_live_code_review_inert_by_default());
        assert!(live_code_review.live_code_review_blocks_spawn_and_not_ready_for_live());
        assert!(
            !live_code_review.tor_private_alpha_local_spawn_live_code_review_enabled_by_default
        );
        assert!(live_code_review.tor_private_alpha_local_spawn_live_code_review_diagnostics_only);
        assert!(
            live_code_review
                .tor_private_alpha_local_spawn_live_code_review_requires_manual_validation
        );
        assert!(
            live_code_review
                .tor_private_alpha_local_spawn_live_code_review_requires_explicit_opt_in
        );
        assert!(
            live_code_review
                .tor_private_alpha_local_spawn_live_code_review_requires_explicit_future_branch
        );
        assert!(
            live_code_review
                .tor_private_alpha_local_spawn_live_code_review_actual_opt_in_scaffold_checked
        );
        assert!(
            live_code_review
                .tor_private_alpha_local_spawn_live_code_review_final_manual_review_checked
        );
        assert!(live_code_review.tor_private_alpha_local_spawn_live_code_review_live_guard_checked);
        assert!(live_code_review.tor_private_alpha_local_spawn_live_code_review_preflight_checked);
        assert!(
            live_code_review
                .tor_private_alpha_local_spawn_live_code_review_manual_command_review_checked
        );
        assert!(
            live_code_review.tor_private_alpha_local_spawn_live_code_review_manual_command_checked
        );
        assert!(
            live_code_review
                .tor_private_alpha_local_spawn_live_code_review_opt_in_implementation_checked
        );
        assert!(live_code_review.tor_private_alpha_local_spawn_live_code_review_dry_run_checked);
        assert!(
            live_code_review.tor_private_alpha_local_spawn_live_code_review_execution_gate_checked
        );
        assert!(live_code_review.tor_private_alpha_local_spawn_live_code_review_design_checked);
        assert!(
            live_code_review
                .tor_private_alpha_local_spawn_live_code_review_binary_detection_checked
        );
        assert!(
            live_code_review.tor_private_alpha_local_spawn_live_code_review_launch_command_checked
        );
        assert!(
            live_code_review
                .tor_private_alpha_local_spawn_live_code_review_process_supervision_checked
        );
        assert!(
            live_code_review
                .tor_private_alpha_local_spawn_live_code_review_readiness_remains_not_live
        );
        assert!(live_code_review.tor_private_alpha_local_spawn_live_code_review_inert_in_ci);
        assert!(live_code_review.tor_private_alpha_local_spawn_live_code_review_inert_by_default);
        assert!(
            !live_code_review.tor_private_alpha_local_spawn_live_code_review_authorizes_live_spawn
        );
        assert!(!live_code_review.tor_private_alpha_local_spawn_live_code_review_live_code_added);
        assert!(live_code_review.tor_private_alpha_local_spawn_live_guard_blocks_spawn_by_default);
        assert!(live_code_review.tor_private_alpha_local_spawn_manual_command_blocked_by_default);
        assert!(!live_code_review.tor_private_alpha_local_spawn_raw_path_exposed);
        assert!(
            !live_code_review.tor_private_alpha_local_spawn_live_capability_reachable_by_default
        );
        assert!(!live_code_review.tor_binary_executed);
        assert!(!live_code_review.tor_process_spawned);
        assert!(!live_code_review.tor_process_id_assigned);
        assert!(!live_code_review.tor_process_stdout_streamed);
        assert!(!live_code_review.tor_process_stderr_streamed);
        assert!(!live_code_review.tor_process_output_parsed);
        assert!(!live_code_review.tor_bootstrap_progress_parsed);
        assert!(!live_code_review.tor_readiness_derived_from_live_process);
        assert!(!live_code_review.tor_control_port_used);
        assert!(!live_code_review.tor_control_port_queried);
        assert!(!live_code_review.tor_socks_port_probed);
        assert!(!live_code_review.cef_proxy_apply_performed);
        assert!(!live_code_review.external_browsing_unlocked);
        assert!(live_code_review.tor_upstream_live_code_review_prerequisites_checked);
        assert_eq!(
            live_code_review.tor_private_alpha_local_spawn_live_code_review_state,
            "live_code_review_only"
        );
        assert_eq!(
            live_code_review.tor_private_alpha_local_spawn_live_code_review_decision,
            "not_ready_for_live_spawn"
        );
        assert_eq!(
            live_code_review.tor_private_alpha_local_spawn_future_branch_recommendation,
            "manual_validation_required"
        );
        assert_eq!(
            live_code_review.tor_private_alpha_local_spawn_live_code_review_check_command,
            "tor-runtime-private-alpha-local-spawn-live-code-review-check"
        );
    }

    #[test]
    fn placeholder_evaluators_remain_live_code_review_only_without_spawn() {
        let live_code_review = TorRuntimePrivateAlphaLocalSpawnLiveCodeReviewScaffold::evaluate_tor_private_alpha_local_spawn_live_code_review_placeholder();
        assert!(!live_code_review.raw_path_exposed);
        assert!(!live_code_review.live_capability_reachable);
        assert!(!live_code_review.authorizes_live_spawn);
        assert!(!live_code_review.live_code_added);
        assert!(!live_code_review.spawn_allowed);
        assert!(live_code_review.live_guard_blocks_spawn);
        assert_eq!(live_code_review.state.as_str(), "live_code_review_only");

        let prerequisites = TorRuntimePrivateAlphaLocalSpawnLiveCodeReviewScaffold::evaluate_tor_private_alpha_local_spawn_live_code_review_prerequisites_placeholder();
        assert!(!prerequisites.process_spawned);
        assert_eq!(
            prerequisites.decision.as_str(),
            "manual_validation_required"
        );

        let ci = TorRuntimePrivateAlphaLocalSpawnLiveCodeReviewScaffold::evaluate_tor_private_alpha_local_spawn_live_code_review_ci_inertness_placeholder();
        assert!(!ci.binary_executed);
        assert_eq!(ci.state.as_str(), "inert_in_ci");

        let process = TorRuntimePrivateAlphaLocalSpawnLiveCodeReviewScaffold::evaluate_tor_private_alpha_local_spawn_live_code_review_process_placeholder();
        assert!(!process.process_id_assigned);
        assert_eq!(process.decision.as_str(), "not_ready_for_live_spawn");

        let unlock = TorRuntimePrivateAlphaLocalSpawnLiveCodeReviewScaffold::evaluate_tor_private_alpha_local_spawn_live_code_review_unlock_placeholder();
        assert!(!unlock.external_browsing_unlocked);
        assert!(!unlock.cef_proxy_apply_performed);
    }

    #[test]
    fn live_code_review_remains_blocked_when_opted_in() {
        let _env = ClearedTorRuntimeTestEnv::new();
        std::env::set_var("LTOR_RUN_TOR_RUNTIME_TESTS", "1");

        let live_code_review = plan_tor_runtime_private_alpha_local_spawn_live_code_review();
        assert!(live_code_review.tor_upstream_live_code_review_prerequisites_checked);
        assert!(
            !live_code_review.tor_private_alpha_local_spawn_live_code_review_authorizes_live_spawn
        );
        assert!(!live_code_review.tor_private_alpha_local_spawn_live_code_review_live_code_added);
        assert!(live_code_review.tor_private_alpha_local_spawn_live_guard_blocks_spawn_by_default);
        assert!(live_code_review.tor_private_alpha_local_spawn_manual_command_blocked_by_default);
        assert!(
            !live_code_review.tor_private_alpha_local_spawn_live_capability_reachable_by_default
        );
        assert!(!live_code_review.tor_process_spawned);
        assert!(!live_code_review.tor_binary_executed);
        assert_eq!(
            live_code_review.tor_private_alpha_local_spawn_live_code_review_decision,
            "not_ready_for_live_spawn"
        );
        assert_eq!(
            live_code_review.tor_private_alpha_local_spawn_live_code_review_state,
            "spawn_blocked_by_live_guard"
        );
        assert_eq!(
            live_code_review.tor_private_alpha_local_spawn_future_branch_recommendation,
            "future_live_code_requires_explicit_branch"
        );

        std::env::remove_var("LTOR_RUN_TOR_RUNTIME_TESTS");
    }
}
