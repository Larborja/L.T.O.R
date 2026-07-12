//! Tor runtime private-alpha local spawn preflight checks (diagnostics/check-only).
//!
//! Preflight checkpoint before any future carefully gated manual local Tor spawn path.
//! Reviews manual command review, scaffold, and upstream prerequisites without executing
//! Tor, spawning a process, connecting, observing a live process, parsing output, querying
//! the control port, probing SOCKS, applying CEF proxy settings, or unlocking browsing.

use ltor_core::{
    DEFAULT_CEF_PROXY_APPLY_PERFORMED, DEFAULT_CLEARNET_FALLBACK_ALLOWED,
    DEFAULT_PROXY_BYPASS_ALLOWED, DEFAULT_TOR_BINARY_EXECUTED,
    DEFAULT_TOR_BOOTSTRAP_PROGRESS_PARSED, DEFAULT_TOR_CONTROL_PORT_QUERIED,
    DEFAULT_TOR_CONTROL_PORT_USED, DEFAULT_TOR_DNS_LEAK_TEST_PERFORMED,
    DEFAULT_TOR_LAUNCH_NETWORK_VALIDATION_PERFORMED, DEFAULT_TOR_LAUNCH_UNLOCKS_EXTERNAL_BROWSING,
    DEFAULT_TOR_MANUAL_LAUNCH_DNS_LEAK_WARNING_PRESENT,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_FUTURE_BRANCH_RECOMMENDATION,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_LIVE_CAPABILITY_REACHABLE_BY_DEFAULT,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_MANUAL_COMMAND_BLOCKED_BY_DEFAULT,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_PREFLIGHT_CHECKS_BINARY_DETECTION_CHECKED,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_PREFLIGHT_CHECKS_CHECK_COMMAND,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_PREFLIGHT_CHECKS_DECISION,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_PREFLIGHT_CHECKS_DESIGN_CHECKED,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_PREFLIGHT_CHECKS_DIAGNOSTICS_ONLY,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_PREFLIGHT_CHECKS_DRY_RUN_CHECKED,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_PREFLIGHT_CHECKS_ENABLED,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_PREFLIGHT_CHECKS_ENABLED_BY_DEFAULT,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_PREFLIGHT_CHECKS_EXECUTION_GATE_CHECKED,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_PREFLIGHT_CHECKS_INERT_BY_DEFAULT,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_PREFLIGHT_CHECKS_INERT_IN_CI,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_PREFLIGHT_CHECKS_LAUNCH_COMMAND_CHECKED,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_PREFLIGHT_CHECKS_MANUAL_COMMAND_CHECKED,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_PREFLIGHT_CHECKS_MANUAL_COMMAND_REVIEW_CHECKED,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_PREFLIGHT_CHECKS_OPT_IN_IMPLEMENTATION_CHECKED,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_PREFLIGHT_CHECKS_PROCESS_SUPERVISION_CHECKED,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_PREFLIGHT_CHECKS_READINESS_REMAINS_NOT_LIVE,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_PREFLIGHT_CHECKS_REQUIRES_EXPLICIT_OPT_IN,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_PREFLIGHT_CHECKS_REQUIRES_MANUAL_VALIDATION,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_PREFLIGHT_CHECKS_STATE,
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
    plan_tor_runtime_private_alpha_local_spawn_manual_command_review,
    plan_tor_runtime_private_alpha_local_spawn_opt_in_implementation,
    plan_tor_runtime_readiness_from_local_process, tor_runtime_tests_enabled,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorRuntimePrivateAlphaLocalSpawnPreflightChecksState {
    PreflightChecksOnly,
    ManualValidationRequired,
    CommandBlockedByDefault,
    InertInCi,
    NotReadyForLiveSpawn,
    FutureSpawnBranchRequiresExplicitReview,
    Unknown,
}

impl TorRuntimePrivateAlphaLocalSpawnPreflightChecksState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::PreflightChecksOnly => "preflight_checks_only",
            Self::ManualValidationRequired => "manual_validation_required",
            Self::CommandBlockedByDefault => "command_blocked_by_default",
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
pub enum TorRuntimePrivateAlphaLocalSpawnPreflightChecksDecision {
    Deny,
    Block,
    PreflightChecksOnly,
    ManualValidationRequired,
    NotReadyForLiveSpawn,
    FutureSpawnBranchRequiresExplicitReview,
}

impl TorRuntimePrivateAlphaLocalSpawnPreflightChecksDecision {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Deny => "deny",
            Self::Block => "block",
            Self::PreflightChecksOnly => "preflight_checks_only",
            Self::ManualValidationRequired => "manual_validation_required",
            Self::NotReadyForLiveSpawn => "not_ready_for_live_spawn",
            Self::FutureSpawnBranchRequiresExplicitReview => {
                "future_spawn_branch_requires_explicit_review"
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation {
    ManualValidationRequired,
    NotReadyForLiveSpawn,
    FutureSpawnBranchRequiresExplicitReview,
    FutureLiveCodeRequiresExplicitBranch,
    FutureLiveSpawnRequiresExplicitBranch,
    Blocked,
    Unknown,
}

impl TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::ManualValidationRequired => "manual_validation_required",
            Self::NotReadyForLiveSpawn => "not_ready_for_live_spawn",
            Self::FutureSpawnBranchRequiresExplicitReview => {
                "future_spawn_branch_requires_explicit_review"
            }
            Self::FutureLiveCodeRequiresExplicitBranch => {
                "future_live_code_requires_explicit_branch"
            }
            Self::FutureLiveSpawnRequiresExplicitBranch => {
                "future_live_spawn_requires_explicit_branch"
            }
            Self::Blocked => "blocked",
            Self::Unknown => "unknown",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorRuntimePrivateAlphaLocalSpawnPreflightChecksPlaceholderResult {
    pub state: TorRuntimePrivateAlphaLocalSpawnPreflightChecksState,
    pub decision: TorRuntimePrivateAlphaLocalSpawnPreflightChecksDecision,
    pub future_branch_recommendation: TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation,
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
pub struct TorRuntimePrivateAlphaLocalSpawnPreflightChecksDiagnostics {
    pub tor_private_alpha_local_spawn_preflight_checks_enabled: bool,
    pub tor_private_alpha_local_spawn_preflight_checks_diagnostics_only: bool,
    pub tor_private_alpha_local_spawn_preflight_checks_enabled_by_default: bool,
    pub tor_private_alpha_local_spawn_preflight_checks_state: &'static str,
    pub tor_private_alpha_local_spawn_preflight_checks_decision: &'static str,
    pub tor_private_alpha_local_spawn_preflight_checks_requires_manual_validation: bool,
    pub tor_private_alpha_local_spawn_preflight_checks_requires_explicit_opt_in: bool,
    pub tor_private_alpha_local_spawn_preflight_checks_manual_command_review_checked: bool,
    pub tor_private_alpha_local_spawn_preflight_checks_manual_command_checked: bool,
    pub tor_private_alpha_local_spawn_preflight_checks_opt_in_implementation_checked: bool,
    pub tor_private_alpha_local_spawn_preflight_checks_dry_run_checked: bool,
    pub tor_private_alpha_local_spawn_preflight_checks_execution_gate_checked: bool,
    pub tor_private_alpha_local_spawn_preflight_checks_design_checked: bool,
    pub tor_private_alpha_local_spawn_preflight_checks_binary_detection_checked: bool,
    pub tor_private_alpha_local_spawn_preflight_checks_launch_command_checked: bool,
    pub tor_private_alpha_local_spawn_preflight_checks_process_supervision_checked: bool,
    pub tor_private_alpha_local_spawn_preflight_checks_readiness_remains_not_live: bool,
    pub tor_private_alpha_local_spawn_preflight_checks_inert_in_ci: bool,
    pub tor_private_alpha_local_spawn_preflight_checks_inert_by_default: bool,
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
    pub tor_upstream_prerequisites_checked: bool,
    pub tor_private_alpha_local_spawn_preflight_checks_check_command: &'static str,
}

impl TorRuntimePrivateAlphaLocalSpawnPreflightChecksDiagnostics {
    pub fn scaffold_defaults() -> Self {
        plan_tor_runtime_private_alpha_local_spawn_preflight_checks()
    }

    pub fn is_preflight_checks_inert_by_default(&self) -> bool {
        self.tor_private_alpha_local_spawn_preflight_checks_enabled
            && !self.tor_private_alpha_local_spawn_preflight_checks_enabled_by_default
            && self.tor_private_alpha_local_spawn_preflight_checks_diagnostics_only
            && self.tor_private_alpha_local_spawn_preflight_checks_requires_manual_validation
            && self.tor_private_alpha_local_spawn_preflight_checks_requires_explicit_opt_in
            && self.tor_private_alpha_local_spawn_preflight_checks_manual_command_review_checked
            && self.tor_private_alpha_local_spawn_preflight_checks_manual_command_checked
            && self.tor_private_alpha_local_spawn_preflight_checks_opt_in_implementation_checked
            && self.tor_private_alpha_local_spawn_preflight_checks_dry_run_checked
            && self.tor_private_alpha_local_spawn_preflight_checks_execution_gate_checked
            && self.tor_private_alpha_local_spawn_preflight_checks_design_checked
            && self.tor_private_alpha_local_spawn_preflight_checks_binary_detection_checked
            && self.tor_private_alpha_local_spawn_preflight_checks_launch_command_checked
            && self.tor_private_alpha_local_spawn_preflight_checks_process_supervision_checked
            && self.tor_private_alpha_local_spawn_preflight_checks_readiness_remains_not_live
            && self.tor_private_alpha_local_spawn_preflight_checks_inert_in_ci
            && self.tor_private_alpha_local_spawn_preflight_checks_inert_by_default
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
            && self.tor_upstream_prerequisites_checked
    }

    pub fn prerequisites_checked_but_not_ready_for_live_spawn(&self) -> bool {
        self.tor_upstream_prerequisites_checked
            && self.tor_private_alpha_local_spawn_manual_command_blocked_by_default
            && !self.tor_private_alpha_local_spawn_live_capability_reachable_by_default
            && !self.tor_binary_executed
            && !self.tor_process_spawned
            && (self.tor_private_alpha_local_spawn_preflight_checks_decision
                == "not_ready_for_live_spawn"
                || self.tor_private_alpha_local_spawn_preflight_checks_decision
                    == "manual_validation_required"
                || self.tor_private_alpha_local_spawn_preflight_checks_decision
                    == "preflight_checks_only"
                || self.tor_private_alpha_local_spawn_preflight_checks_decision
                    == "future_spawn_branch_requires_explicit_review")
    }
}

pub struct TorRuntimePrivateAlphaLocalSpawnPreflightChecksScaffold;

impl TorRuntimePrivateAlphaLocalSpawnPreflightChecksScaffold {
    pub fn evaluate_tor_private_alpha_local_spawn_preflight_checks_placeholder(
    ) -> TorRuntimePrivateAlphaLocalSpawnPreflightChecksPlaceholderResult {
        preflight_only_result(
            TorRuntimePrivateAlphaLocalSpawnPreflightChecksState::PreflightChecksOnly,
            TorRuntimePrivateAlphaLocalSpawnPreflightChecksDecision::PreflightChecksOnly,
            TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::ManualValidationRequired,
            "tor_private_alpha_local_spawn_preflight_checks_only",
            "Private-alpha local spawn preflight checks are diagnostics-only and disabled by default.",
        )
    }

    pub fn evaluate_tor_private_alpha_local_spawn_preflight_prerequisites_placeholder(
    ) -> TorRuntimePrivateAlphaLocalSpawnPreflightChecksPlaceholderResult {
        preflight_only_result(
            TorRuntimePrivateAlphaLocalSpawnPreflightChecksState::ManualValidationRequired,
            TorRuntimePrivateAlphaLocalSpawnPreflightChecksDecision::ManualValidationRequired,
            TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::ManualValidationRequired,
            "tor_private_alpha_local_spawn_preflight_prerequisites_checked",
            "Preflight checks confirm upstream prerequisites; live spawn remains blocked.",
        )
    }

    pub fn evaluate_tor_private_alpha_local_spawn_preflight_ci_inertness_placeholder(
    ) -> TorRuntimePrivateAlphaLocalSpawnPreflightChecksPlaceholderResult {
        preflight_only_result(
            TorRuntimePrivateAlphaLocalSpawnPreflightChecksState::InertInCi,
            TorRuntimePrivateAlphaLocalSpawnPreflightChecksDecision::Deny,
            TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::Blocked,
            "tor_private_alpha_local_spawn_preflight_inert_in_ci",
            "Local spawn preflight checks remain inert in CI and default runtime.",
        )
    }

    pub fn evaluate_tor_private_alpha_local_spawn_preflight_process_placeholder(
    ) -> TorRuntimePrivateAlphaLocalSpawnPreflightChecksPlaceholderResult {
        preflight_only_result(
            TorRuntimePrivateAlphaLocalSpawnPreflightChecksState::NotReadyForLiveSpawn,
            TorRuntimePrivateAlphaLocalSpawnPreflightChecksDecision::NotReadyForLiveSpawn,
            TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::NotReadyForLiveSpawn,
            "tor_private_alpha_local_spawn_preflight_process_denied",
            "Tor process is not spawned by the preflight checks checkpoint.",
        )
    }

    pub fn evaluate_tor_private_alpha_local_spawn_preflight_unlock_placeholder(
    ) -> TorRuntimePrivateAlphaLocalSpawnPreflightChecksPlaceholderResult {
        preflight_only_result(
            TorRuntimePrivateAlphaLocalSpawnPreflightChecksState::CommandBlockedByDefault,
            TorRuntimePrivateAlphaLocalSpawnPreflightChecksDecision::Deny,
            TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::Blocked,
            "tor_private_alpha_local_spawn_preflight_unlock_denied",
            "Preflight checks do not unlock CEF proxy apply or external browsing.",
        )
    }
}

fn preflight_only_result(
    state: TorRuntimePrivateAlphaLocalSpawnPreflightChecksState,
    decision: TorRuntimePrivateAlphaLocalSpawnPreflightChecksDecision,
    future_branch_recommendation: TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation,
    reason_code: &'static str,
    user_safe_message: &'static str,
) -> TorRuntimePrivateAlphaLocalSpawnPreflightChecksPlaceholderResult {
    TorRuntimePrivateAlphaLocalSpawnPreflightChecksPlaceholderResult {
        state,
        decision,
        future_branch_recommendation,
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

fn derive_preflight_state(
    explicit_opt_in: bool,
    all_checked: bool,
    command_blocked: bool,
) -> TorRuntimePrivateAlphaLocalSpawnPreflightChecksState {
    if !all_checked {
        return TorRuntimePrivateAlphaLocalSpawnPreflightChecksState::NotReadyForLiveSpawn;
    }
    if !explicit_opt_in {
        return TorRuntimePrivateAlphaLocalSpawnPreflightChecksState::PreflightChecksOnly;
    }
    if command_blocked {
        return TorRuntimePrivateAlphaLocalSpawnPreflightChecksState::FutureSpawnBranchRequiresExplicitReview;
    }
    TorRuntimePrivateAlphaLocalSpawnPreflightChecksState::NotReadyForLiveSpawn
}

fn derive_future_branch_recommendation(
    explicit_opt_in: bool,
    all_checked: bool,
    command_blocked: bool,
) -> TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation {
    if !all_checked {
        return TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::NotReadyForLiveSpawn;
    }
    if !explicit_opt_in {
        return TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::ManualValidationRequired;
    }
    if command_blocked {
        return TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::FutureSpawnBranchRequiresExplicitReview;
    }
    TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::NotReadyForLiveSpawn
}

/// Plans private-alpha local spawn preflight checks without spawning Tor.
pub fn plan_tor_runtime_private_alpha_local_spawn_preflight_checks(
) -> TorRuntimePrivateAlphaLocalSpawnPreflightChecksDiagnostics {
    let review = plan_tor_runtime_private_alpha_local_spawn_manual_command_review();
    let command = plan_tor_runtime_private_alpha_local_spawn_manual_command();
    let opt_in_impl = plan_tor_runtime_private_alpha_local_spawn_opt_in_implementation();
    let dry_run = plan_tor_runtime_private_alpha_local_spawn_dry_run();
    let design = plan_tor_runtime_private_alpha_local_execution_design();
    let execution_gate = plan_tor_runtime_private_alpha_local_execution_gate();
    let binary = plan_tor_runtime_local_binary_detection();
    let launch = plan_tor_opt_in_launch_command();
    let supervision = plan_tor_runtime_opt_in_process_supervision();
    let readiness = plan_tor_runtime_readiness_from_local_process();

    let manual_command_review_checked = review
        .tor_private_alpha_local_spawn_manual_command_review_enabled
        && review.tor_private_alpha_local_spawn_manual_command_review_diagnostics_only
        && review.tor_upstream_prerequisites_reviewed;
    let manual_command_checked = command.tor_private_alpha_local_spawn_manual_command_enabled
        && command.tor_private_alpha_local_spawn_manual_command_diagnostics_only
        && command.tor_private_alpha_local_spawn_manual_command_blocked_by_default;
    let opt_in_impl_checked = opt_in_impl
        .tor_private_alpha_local_spawn_opt_in_implementation_enabled
        && opt_in_impl.tor_private_alpha_local_spawn_opt_in_implementation_diagnostics_only
        && opt_in_impl.tor_private_alpha_local_spawn_opt_in_inert_by_default;
    let dry_run_checked = dry_run.tor_private_alpha_local_spawn_dry_run_enabled
        && dry_run.tor_private_alpha_local_spawn_dry_run_diagnostics_only
        && !dry_run.tor_private_alpha_local_spawn_raw_path_exposed;
    let execution_gate_checked = execution_gate.tor_private_alpha_local_execution_gate_enabled
        && !execution_gate.tor_private_alpha_local_execution_gate_enabled_by_default
        && design.tor_private_alpha_local_execution_design_enabled;
    let design_checked = design.tor_private_alpha_local_execution_design_enabled
        && design.tor_private_alpha_local_execution_design_diagnostics_only;
    let binary_checked = binary.tor_local_binary_detection_enabled
        && binary.is_diagnostics_only_and_inert()
        && !binary.tor_binary_executed;
    let launch_checked = launch.tor_opt_in_launch_command_scaffold_enabled;
    let supervision_checked = supervision.tor_opt_in_process_supervision_enabled
        && supervision.tor_opt_in_process_supervision_diagnostics_only
        && !supervision.tor_opt_in_process_supervision_enabled_by_default;
    let readiness_not_live = !readiness.tor_readiness_derived_from_live_process
        && !command.tor_readiness_derived_from_live_process;

    let all_checked = manual_command_review_checked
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
    let command_blocked = command.tor_private_alpha_local_spawn_manual_command_blocked_by_default;
    let state = derive_preflight_state(explicit_opt_in, all_checked, command_blocked);
    let future_branch =
        derive_future_branch_recommendation(explicit_opt_in, all_checked, command_blocked);

    TorRuntimePrivateAlphaLocalSpawnPreflightChecksDiagnostics {
        tor_private_alpha_local_spawn_preflight_checks_enabled:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_PREFLIGHT_CHECKS_ENABLED,
        tor_private_alpha_local_spawn_preflight_checks_diagnostics_only:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_PREFLIGHT_CHECKS_DIAGNOSTICS_ONLY,
        tor_private_alpha_local_spawn_preflight_checks_enabled_by_default:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_PREFLIGHT_CHECKS_ENABLED_BY_DEFAULT,
        tor_private_alpha_local_spawn_preflight_checks_state: if !explicit_opt_in && all_checked {
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_PREFLIGHT_CHECKS_STATE
        } else {
            state.as_str()
        },
        tor_private_alpha_local_spawn_preflight_checks_decision:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_PREFLIGHT_CHECKS_DECISION,
        tor_private_alpha_local_spawn_preflight_checks_requires_manual_validation:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_PREFLIGHT_CHECKS_REQUIRES_MANUAL_VALIDATION,
        tor_private_alpha_local_spawn_preflight_checks_requires_explicit_opt_in:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_PREFLIGHT_CHECKS_REQUIRES_EXPLICIT_OPT_IN,
        tor_private_alpha_local_spawn_preflight_checks_manual_command_review_checked:
            manual_command_review_checked
                && DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_PREFLIGHT_CHECKS_MANUAL_COMMAND_REVIEW_CHECKED,
        tor_private_alpha_local_spawn_preflight_checks_manual_command_checked: manual_command_checked
            && DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_PREFLIGHT_CHECKS_MANUAL_COMMAND_CHECKED,
        tor_private_alpha_local_spawn_preflight_checks_opt_in_implementation_checked:
            opt_in_impl_checked
                && DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_PREFLIGHT_CHECKS_OPT_IN_IMPLEMENTATION_CHECKED,
        tor_private_alpha_local_spawn_preflight_checks_dry_run_checked: dry_run_checked
            && DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_PREFLIGHT_CHECKS_DRY_RUN_CHECKED,
        tor_private_alpha_local_spawn_preflight_checks_execution_gate_checked:
            execution_gate_checked
                && DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_PREFLIGHT_CHECKS_EXECUTION_GATE_CHECKED,
        tor_private_alpha_local_spawn_preflight_checks_design_checked: design_checked
            && DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_PREFLIGHT_CHECKS_DESIGN_CHECKED,
        tor_private_alpha_local_spawn_preflight_checks_binary_detection_checked: binary_checked
            && DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_PREFLIGHT_CHECKS_BINARY_DETECTION_CHECKED,
        tor_private_alpha_local_spawn_preflight_checks_launch_command_checked: launch_checked
            && DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_PREFLIGHT_CHECKS_LAUNCH_COMMAND_CHECKED,
        tor_private_alpha_local_spawn_preflight_checks_process_supervision_checked:
            supervision_checked
                && DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_PREFLIGHT_CHECKS_PROCESS_SUPERVISION_CHECKED,
        tor_private_alpha_local_spawn_preflight_checks_readiness_remains_not_live:
            readiness_not_live
                && DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_PREFLIGHT_CHECKS_READINESS_REMAINS_NOT_LIVE,
        tor_private_alpha_local_spawn_preflight_checks_inert_in_ci:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_PREFLIGHT_CHECKS_INERT_IN_CI,
        tor_private_alpha_local_spawn_preflight_checks_inert_by_default:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_PREFLIGHT_CHECKS_INERT_BY_DEFAULT,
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
        tor_upstream_prerequisites_checked: all_checked,
        tor_private_alpha_local_spawn_preflight_checks_check_command:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_PREFLIGHT_CHECKS_CHECK_COMMAND,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_env_lock::ClearedTorRuntimeTestEnv;

    #[test]
    fn private_alpha_local_spawn_preflight_checks_remains_inert_by_default() {
        let _env = ClearedTorRuntimeTestEnv::new();

        let preflight =
            TorRuntimePrivateAlphaLocalSpawnPreflightChecksDiagnostics::scaffold_defaults();
        assert!(preflight.is_preflight_checks_inert_by_default());
        assert!(preflight.prerequisites_checked_but_not_ready_for_live_spawn());
        assert!(!preflight.tor_private_alpha_local_spawn_preflight_checks_enabled_by_default);
        assert!(preflight.tor_private_alpha_local_spawn_preflight_checks_diagnostics_only);
        assert!(
            preflight.tor_private_alpha_local_spawn_preflight_checks_requires_manual_validation
        );
        assert!(preflight.tor_private_alpha_local_spawn_preflight_checks_requires_explicit_opt_in);
        assert!(
            preflight.tor_private_alpha_local_spawn_preflight_checks_manual_command_review_checked
        );
        assert!(preflight.tor_private_alpha_local_spawn_preflight_checks_manual_command_checked);
        assert!(
            preflight.tor_private_alpha_local_spawn_preflight_checks_opt_in_implementation_checked
        );
        assert!(preflight.tor_private_alpha_local_spawn_preflight_checks_dry_run_checked);
        assert!(preflight.tor_private_alpha_local_spawn_preflight_checks_execution_gate_checked);
        assert!(preflight.tor_private_alpha_local_spawn_preflight_checks_design_checked);
        assert!(preflight.tor_private_alpha_local_spawn_preflight_checks_binary_detection_checked);
        assert!(preflight.tor_private_alpha_local_spawn_preflight_checks_launch_command_checked);
        assert!(
            preflight.tor_private_alpha_local_spawn_preflight_checks_process_supervision_checked
        );
        assert!(
            preflight.tor_private_alpha_local_spawn_preflight_checks_readiness_remains_not_live
        );
        assert!(preflight.tor_private_alpha_local_spawn_preflight_checks_inert_in_ci);
        assert!(preflight.tor_private_alpha_local_spawn_preflight_checks_inert_by_default);
        assert!(preflight.tor_private_alpha_local_spawn_manual_command_blocked_by_default);
        assert!(!preflight.tor_private_alpha_local_spawn_raw_path_exposed);
        assert!(!preflight.tor_private_alpha_local_spawn_live_capability_reachable_by_default);
        assert!(!preflight.tor_binary_executed);
        assert!(!preflight.tor_process_spawned);
        assert!(!preflight.tor_process_id_assigned);
        assert!(!preflight.tor_process_stdout_streamed);
        assert!(!preflight.tor_process_stderr_streamed);
        assert!(!preflight.tor_process_output_parsed);
        assert!(!preflight.tor_bootstrap_progress_parsed);
        assert!(!preflight.tor_readiness_derived_from_live_process);
        assert!(!preflight.tor_control_port_used);
        assert!(!preflight.tor_control_port_queried);
        assert!(!preflight.tor_socks_port_probed);
        assert!(!preflight.cef_proxy_apply_performed);
        assert!(!preflight.external_browsing_unlocked);
        assert!(preflight.tor_upstream_prerequisites_checked);
        assert_eq!(
            preflight.tor_private_alpha_local_spawn_preflight_checks_state,
            "preflight_checks_only"
        );
        assert_eq!(
            preflight.tor_private_alpha_local_spawn_preflight_checks_decision,
            "not_ready_for_live_spawn"
        );
        assert_eq!(
            preflight.tor_private_alpha_local_spawn_future_branch_recommendation,
            "manual_validation_required"
        );
        assert_eq!(
            preflight.tor_private_alpha_local_spawn_preflight_checks_check_command,
            "tor-runtime-private-alpha-local-spawn-preflight-checks-check"
        );
    }

    #[test]
    fn placeholder_evaluators_remain_preflight_only_without_spawn() {
        let preflight = TorRuntimePrivateAlphaLocalSpawnPreflightChecksScaffold::evaluate_tor_private_alpha_local_spawn_preflight_checks_placeholder();
        assert!(!preflight.raw_path_exposed);
        assert!(!preflight.live_capability_reachable);
        assert!(!preflight.spawn_allowed);
        assert_eq!(preflight.state.as_str(), "preflight_checks_only");

        let prerequisites = TorRuntimePrivateAlphaLocalSpawnPreflightChecksScaffold::evaluate_tor_private_alpha_local_spawn_preflight_prerequisites_placeholder();
        assert!(!prerequisites.process_spawned);
        assert_eq!(
            prerequisites.decision.as_str(),
            "manual_validation_required"
        );

        let ci = TorRuntimePrivateAlphaLocalSpawnPreflightChecksScaffold::evaluate_tor_private_alpha_local_spawn_preflight_ci_inertness_placeholder();
        assert!(!ci.binary_executed);
        assert_eq!(ci.state.as_str(), "inert_in_ci");

        let process = TorRuntimePrivateAlphaLocalSpawnPreflightChecksScaffold::evaluate_tor_private_alpha_local_spawn_preflight_process_placeholder();
        assert!(!process.process_id_assigned);
        assert_eq!(process.decision.as_str(), "not_ready_for_live_spawn");

        let unlock = TorRuntimePrivateAlphaLocalSpawnPreflightChecksScaffold::evaluate_tor_private_alpha_local_spawn_preflight_unlock_placeholder();
        assert!(!unlock.external_browsing_unlocked);
        assert!(!unlock.cef_proxy_apply_performed);
    }

    #[test]
    fn preflight_remains_blocked_when_opted_in() {
        let _env = ClearedTorRuntimeTestEnv::new();
        std::env::set_var("LTOR_RUN_TOR_RUNTIME_TESTS", "1");

        let preflight = plan_tor_runtime_private_alpha_local_spawn_preflight_checks();
        assert!(preflight.tor_upstream_prerequisites_checked);
        assert!(preflight.tor_private_alpha_local_spawn_manual_command_blocked_by_default);
        assert!(!preflight.tor_private_alpha_local_spawn_live_capability_reachable_by_default);
        assert!(!preflight.tor_process_spawned);
        assert!(!preflight.tor_binary_executed);
        assert_eq!(
            preflight.tor_private_alpha_local_spawn_preflight_checks_decision,
            "not_ready_for_live_spawn"
        );
        assert_eq!(
            preflight.tor_private_alpha_local_spawn_preflight_checks_state,
            "future_spawn_branch_requires_explicit_review"
        );
        assert_eq!(
            preflight.tor_private_alpha_local_spawn_future_branch_recommendation,
            "future_spawn_branch_requires_explicit_review"
        );

        std::env::remove_var("LTOR_RUN_TOR_RUNTIME_TESTS");
    }
}
