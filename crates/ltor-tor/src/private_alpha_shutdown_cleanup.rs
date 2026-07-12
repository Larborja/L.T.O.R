//! Tor runtime private-alpha shutdown cleanup scaffold (diagnostics/check-only).
//!
//! Models future local Tor process shutdown and cleanup requirements without creating, owning,
//! killing, terminating, or signaling a real process, querying the control port, deleting runtime
//! directories, applying CEF proxy settings, or unlocking browsing in CI/default runtime.

use ltor_core::{
    DEFAULT_CEF_PROXY_APPLY_PERFORMED, DEFAULT_CLEARNET_FALLBACK_ALLOWED,
    DEFAULT_PROXY_BYPASS_ALLOWED, DEFAULT_TOR_BINARY_EXECUTED,
    DEFAULT_TOR_BOOTSTRAP_PROGRESS_PARSED_FROM_LIVE_OUTPUT, DEFAULT_TOR_CONTROL_PORT_QUERIED,
    DEFAULT_TOR_CONTROL_PORT_USED, DEFAULT_TOR_DNS_LEAK_TEST_PERFORMED,
    DEFAULT_TOR_LAUNCH_NETWORK_VALIDATION_PERFORMED, DEFAULT_TOR_LAUNCH_UNLOCKS_EXTERNAL_BROWSING,
    DEFAULT_TOR_MANUAL_LAUNCH_DNS_LEAK_WARNING_PRESENT,
    DEFAULT_TOR_PRIVATE_ALPHA_SHUTDOWN_CLEANUP_AUTHORIZES_BROWSING,
    DEFAULT_TOR_PRIVATE_ALPHA_SHUTDOWN_CLEANUP_AUTHORIZES_CEF_PROXY_APPLY,
    DEFAULT_TOR_PRIVATE_ALPHA_SHUTDOWN_CLEANUP_AUTHORIZES_READINESS,
    DEFAULT_TOR_PRIVATE_ALPHA_SHUTDOWN_CLEANUP_CACHE_CLEANUP_PERFORMED,
    DEFAULT_TOR_PRIVATE_ALPHA_SHUTDOWN_CLEANUP_CHECK_COMMAND,
    DEFAULT_TOR_PRIVATE_ALPHA_SHUTDOWN_CLEANUP_CONTROL_PORT_SHUTDOWN_ATTEMPTED,
    DEFAULT_TOR_PRIVATE_ALPHA_SHUTDOWN_CLEANUP_DECISION,
    DEFAULT_TOR_PRIVATE_ALPHA_SHUTDOWN_CLEANUP_DIAGNOSTICS_ONLY,
    DEFAULT_TOR_PRIVATE_ALPHA_SHUTDOWN_CLEANUP_ENABLED,
    DEFAULT_TOR_PRIVATE_ALPHA_SHUTDOWN_CLEANUP_ENABLED_BY_DEFAULT,
    DEFAULT_TOR_PRIVATE_ALPHA_SHUTDOWN_CLEANUP_FUTURE_BRANCH_RECOMMENDATION,
    DEFAULT_TOR_PRIVATE_ALPHA_SHUTDOWN_CLEANUP_KILL_ATTEMPTED,
    DEFAULT_TOR_PRIVATE_ALPHA_SHUTDOWN_CLEANUP_KILL_PATH_ACTIVE_BY_DEFAULT,
    DEFAULT_TOR_PRIVATE_ALPHA_SHUTDOWN_CLEANUP_PLANNED_ONLY,
    DEFAULT_TOR_PRIVATE_ALPHA_SHUTDOWN_CLEANUP_PROFILE_CLEANUP_PERFORMED,
    DEFAULT_TOR_PRIVATE_ALPHA_SHUTDOWN_CLEANUP_REAL_HANDLE_CREATED,
    DEFAULT_TOR_PRIVATE_ALPHA_SHUTDOWN_CLEANUP_REAL_HANDLE_EXPOSED,
    DEFAULT_TOR_PRIVATE_ALPHA_SHUTDOWN_CLEANUP_REQUIRES_EXPLICIT_OPT_IN,
    DEFAULT_TOR_PRIVATE_ALPHA_SHUTDOWN_CLEANUP_REQUIRES_FUTURE_LIVE_SPAWN_BRANCH,
    DEFAULT_TOR_PRIVATE_ALPHA_SHUTDOWN_CLEANUP_REQUIRES_IMPLEMENTATION_GATE,
    DEFAULT_TOR_PRIVATE_ALPHA_SHUTDOWN_CLEANUP_REQUIRES_LOCAL_PROCESS_SPAWN_OPT_IN,
    DEFAULT_TOR_PRIVATE_ALPHA_SHUTDOWN_CLEANUP_REQUIRES_PROCESS_HANDLE_LIFECYCLE,
    DEFAULT_TOR_PRIVATE_ALPHA_SHUTDOWN_CLEANUP_REQUIRES_READINESS_FROM_BOOTSTRAP,
    DEFAULT_TOR_PRIVATE_ALPHA_SHUTDOWN_CLEANUP_RESTART_PATH_ACTIVE_BY_DEFAULT,
    DEFAULT_TOR_PRIVATE_ALPHA_SHUTDOWN_CLEANUP_RUNTIME_DIRECTORY_DELETED,
    DEFAULT_TOR_PRIVATE_ALPHA_SHUTDOWN_CLEANUP_SHUTDOWN_PATH_ACTIVE_BY_DEFAULT,
    DEFAULT_TOR_PRIVATE_ALPHA_SHUTDOWN_CLEANUP_SIGNAL_SENT,
    DEFAULT_TOR_PRIVATE_ALPHA_SHUTDOWN_CLEANUP_STATE,
    DEFAULT_TOR_PRIVATE_ALPHA_SHUTDOWN_CLEANUP_WAIT_ATTEMPTED, DEFAULT_TOR_PROCESS_ID_ASSIGNED,
    DEFAULT_TOR_PROCESS_OUTPUT_PARSED, DEFAULT_TOR_PROCESS_SPAWNED,
    DEFAULT_TOR_PROCESS_STDERR_STREAMED, DEFAULT_TOR_PROCESS_STDOUT_STREAMED,
    DEFAULT_TOR_READINESS_DERIVED_FROM_LIVE_OUTPUT,
    DEFAULT_TOR_READINESS_DERIVED_FROM_LIVE_PROCESS, DEFAULT_TOR_SOCKS_PORT_PROBED,
};

use crate::{
    plan_tor_runtime_private_alpha_readiness_from_bootstrap, tor_runtime_tests_enabled,
    TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorRuntimePrivateAlphaShutdownCleanupState {
    ShutdownCleanupScaffoldOnly,
    CleanupPlannedOnly,
    ExplicitOptInRequired,
    FutureLiveSpawnBranchRequired,
    ShutdownPathsInactive,
    NotReadyForBrowsing,
    InertInCi,
    Unknown,
}

impl TorRuntimePrivateAlphaShutdownCleanupState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::ShutdownCleanupScaffoldOnly => "shutdown_cleanup_scaffold_only",
            Self::CleanupPlannedOnly => "cleanup_planned_only",
            Self::ExplicitOptInRequired => "explicit_opt_in_required",
            Self::FutureLiveSpawnBranchRequired => "future_live_spawn_branch_required",
            Self::ShutdownPathsInactive => "shutdown_paths_inactive",
            Self::NotReadyForBrowsing => "not_ready_for_browsing",
            Self::InertInCi => "inert_in_ci",
            Self::Unknown => "unknown",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorRuntimePrivateAlphaShutdownCleanupDecision {
    Deny,
    Block,
    ShutdownCleanupScaffoldOnly,
    CleanupPlannedOnly,
    ExplicitOptInRequired,
    FutureLiveSpawnBranchRequired,
    NotReadyForBrowsing,
}

impl TorRuntimePrivateAlphaShutdownCleanupDecision {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Deny => "deny",
            Self::Block => "block",
            Self::ShutdownCleanupScaffoldOnly => "shutdown_cleanup_scaffold_only",
            Self::CleanupPlannedOnly => "cleanup_planned_only",
            Self::ExplicitOptInRequired => "explicit_opt_in_required",
            Self::FutureLiveSpawnBranchRequired => "future_live_spawn_branch_required",
            Self::NotReadyForBrowsing => "not_ready_for_browsing",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlannedShutdownCleanupLabel {
    CleanupPlannedOnly,
    ShutdownPathsInactive,
}

impl PlannedShutdownCleanupLabel {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::CleanupPlannedOnly => "cleanup_planned_only",
            Self::ShutdownPathsInactive => "shutdown_paths_inactive",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlannedShutdownCleanupEvaluation {
    pub label: PlannedShutdownCleanupLabel,
    pub planned_only: bool,
    pub shutdown_path_active: bool,
    pub kill_path_active: bool,
    pub restart_path_active: bool,
    pub signal_sent: bool,
    pub kill_attempted: bool,
    pub wait_attempted: bool,
    pub control_port_shutdown_attempted: bool,
    pub runtime_directory_deleted: bool,
    pub cache_cleanup_performed: bool,
    pub profile_cleanup_performed: bool,
    pub authorizes_readiness: bool,
    pub authorizes_browsing: bool,
    pub authorizes_cef_proxy_apply: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorRuntimePrivateAlphaShutdownCleanupPlaceholderResult {
    pub state: TorRuntimePrivateAlphaShutdownCleanupState,
    pub decision: TorRuntimePrivateAlphaShutdownCleanupDecision,
    pub future_branch_recommendation: TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation,
    pub reason_code: &'static str,
    pub user_safe_message: &'static str,
    pub placeholder_only: bool,
    pub planned_only: bool,
    pub real_handle_created: bool,
    pub real_handle_exposed: bool,
    pub shutdown_path_active: bool,
    pub kill_path_active: bool,
    pub restart_path_active: bool,
    pub signal_sent: bool,
    pub kill_attempted: bool,
    pub wait_attempted: bool,
    pub control_port_shutdown_attempted: bool,
    pub runtime_directory_deleted: bool,
    pub cache_cleanup_performed: bool,
    pub profile_cleanup_performed: bool,
    pub authorizes_readiness: bool,
    pub authorizes_browsing: bool,
    pub authorizes_cef_proxy_apply: bool,
    pub binary_executed: bool,
    pub process_spawned: bool,
    pub process_id_assigned: bool,
    pub stdout_streamed: bool,
    pub stderr_streamed: bool,
    pub process_output_parsed: bool,
    pub bootstrap_progress_parsed_from_live_output: bool,
    pub readiness_derived_from_live_process: bool,
    pub readiness_derived_from_live_output: bool,
    pub control_port_used: bool,
    pub control_port_queried: bool,
    pub socks_port_probed: bool,
    pub external_browsing_unlocked: bool,
    pub cef_proxy_apply_performed: bool,
    pub network_validation_performed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorRuntimePrivateAlphaShutdownCleanupDiagnostics {
    pub tor_private_alpha_shutdown_cleanup_enabled: bool,
    pub tor_private_alpha_shutdown_cleanup_enabled_by_default: bool,
    pub tor_private_alpha_shutdown_cleanup_diagnostics_only: bool,
    pub tor_private_alpha_shutdown_cleanup_state: &'static str,
    pub tor_private_alpha_shutdown_cleanup_decision: &'static str,
    pub tor_private_alpha_shutdown_cleanup_requires_explicit_opt_in: bool,
    pub tor_private_alpha_shutdown_cleanup_requires_readiness_from_bootstrap: bool,
    pub tor_private_alpha_shutdown_cleanup_requires_process_handle_lifecycle: bool,
    pub tor_private_alpha_shutdown_cleanup_requires_local_process_spawn_opt_in: bool,
    pub tor_private_alpha_shutdown_cleanup_requires_implementation_gate: bool,
    pub tor_private_alpha_shutdown_cleanup_requires_future_live_spawn_branch: bool,
    pub tor_private_alpha_shutdown_cleanup_real_handle_created: bool,
    pub tor_private_alpha_shutdown_cleanup_real_handle_exposed: bool,
    pub tor_private_alpha_shutdown_cleanup_shutdown_path_active_by_default: bool,
    pub tor_private_alpha_shutdown_cleanup_kill_path_active_by_default: bool,
    pub tor_private_alpha_shutdown_cleanup_restart_path_active_by_default: bool,
    pub tor_private_alpha_shutdown_cleanup_signal_sent: bool,
    pub tor_private_alpha_shutdown_cleanup_kill_attempted: bool,
    pub tor_private_alpha_shutdown_cleanup_wait_attempted: bool,
    pub tor_private_alpha_shutdown_cleanup_control_port_shutdown_attempted: bool,
    pub tor_private_alpha_shutdown_cleanup_runtime_directory_deleted: bool,
    pub tor_private_alpha_shutdown_cleanup_cache_cleanup_performed: bool,
    pub tor_private_alpha_shutdown_cleanup_profile_cleanup_performed: bool,
    pub tor_private_alpha_shutdown_cleanup_planned_only: bool,
    pub tor_private_alpha_shutdown_cleanup_authorizes_readiness: bool,
    pub tor_private_alpha_shutdown_cleanup_authorizes_browsing: bool,
    pub tor_private_alpha_shutdown_cleanup_authorizes_cef_proxy_apply: bool,
    pub tor_private_alpha_shutdown_cleanup_future_branch_recommendation: &'static str,
    pub tor_binary_executed: bool,
    pub tor_process_spawned: bool,
    pub tor_process_id_assigned: bool,
    pub tor_process_stdout_streamed: bool,
    pub tor_process_stderr_streamed: bool,
    pub tor_process_output_parsed: bool,
    pub tor_bootstrap_progress_parsed_from_live_output: bool,
    pub tor_readiness_derived_from_live_process: bool,
    pub tor_readiness_derived_from_live_output: bool,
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
    pub tor_upstream_shutdown_cleanup_prerequisites_met: bool,
    pub tor_private_alpha_shutdown_cleanup_check_command: &'static str,
}

impl TorRuntimePrivateAlphaShutdownCleanupDiagnostics {
    pub fn scaffold_defaults() -> Self {
        plan_tor_runtime_private_alpha_shutdown_cleanup()
    }

    pub fn is_shutdown_cleanup_inert_by_default(&self) -> bool {
        self.tor_private_alpha_shutdown_cleanup_enabled
            && !self.tor_private_alpha_shutdown_cleanup_enabled_by_default
            && self.tor_private_alpha_shutdown_cleanup_diagnostics_only
            && self.tor_private_alpha_shutdown_cleanup_requires_explicit_opt_in
            && self.tor_private_alpha_shutdown_cleanup_requires_readiness_from_bootstrap
            && self.tor_private_alpha_shutdown_cleanup_requires_process_handle_lifecycle
            && self.tor_private_alpha_shutdown_cleanup_requires_local_process_spawn_opt_in
            && self.tor_private_alpha_shutdown_cleanup_requires_implementation_gate
            && self.tor_private_alpha_shutdown_cleanup_requires_future_live_spawn_branch
            && !self.tor_private_alpha_shutdown_cleanup_real_handle_created
            && !self.tor_private_alpha_shutdown_cleanup_real_handle_exposed
            && !self.tor_private_alpha_shutdown_cleanup_shutdown_path_active_by_default
            && !self.tor_private_alpha_shutdown_cleanup_kill_path_active_by_default
            && !self.tor_private_alpha_shutdown_cleanup_restart_path_active_by_default
            && !self.tor_private_alpha_shutdown_cleanup_signal_sent
            && !self.tor_private_alpha_shutdown_cleanup_kill_attempted
            && !self.tor_private_alpha_shutdown_cleanup_wait_attempted
            && !self.tor_private_alpha_shutdown_cleanup_control_port_shutdown_attempted
            && !self.tor_private_alpha_shutdown_cleanup_runtime_directory_deleted
            && !self.tor_private_alpha_shutdown_cleanup_cache_cleanup_performed
            && !self.tor_private_alpha_shutdown_cleanup_profile_cleanup_performed
            && self.tor_private_alpha_shutdown_cleanup_planned_only
            && !self.tor_private_alpha_shutdown_cleanup_authorizes_readiness
            && !self.tor_private_alpha_shutdown_cleanup_authorizes_browsing
            && !self.tor_private_alpha_shutdown_cleanup_authorizes_cef_proxy_apply
            && !self.tor_binary_executed
            && !self.tor_process_spawned
            && !self.tor_process_id_assigned
            && !self.tor_process_stdout_streamed
            && !self.tor_process_stderr_streamed
            && !self.tor_process_output_parsed
            && !self.tor_bootstrap_progress_parsed_from_live_output
            && !self.tor_readiness_derived_from_live_process
            && !self.tor_readiness_derived_from_live_output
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
            && self.tor_upstream_shutdown_cleanup_prerequisites_met
    }

    pub fn shutdown_cleanup_blocks_live_shutdown_and_not_ready_for_browsing(&self) -> bool {
        self.tor_upstream_shutdown_cleanup_prerequisites_met
            && self.tor_private_alpha_shutdown_cleanup_planned_only
            && !self.tor_private_alpha_shutdown_cleanup_shutdown_path_active_by_default
            && !self.tor_private_alpha_shutdown_cleanup_kill_path_active_by_default
            && !self.tor_private_alpha_shutdown_cleanup_restart_path_active_by_default
            && !self.tor_private_alpha_shutdown_cleanup_signal_sent
            && !self.tor_private_alpha_shutdown_cleanup_kill_attempted
            && !self.tor_private_alpha_shutdown_cleanup_authorizes_browsing
            && !self.tor_private_alpha_shutdown_cleanup_authorizes_cef_proxy_apply
            && (self.tor_private_alpha_shutdown_cleanup_decision
                == "shutdown_cleanup_scaffold_only"
                || self.tor_private_alpha_shutdown_cleanup_decision == "cleanup_planned_only"
                || self.tor_private_alpha_shutdown_cleanup_decision == "explicit_opt_in_required"
                || self.tor_private_alpha_shutdown_cleanup_decision
                    == "future_live_spawn_branch_required"
                || self.tor_private_alpha_shutdown_cleanup_decision == "not_ready_for_browsing")
    }
}

pub struct TorRuntimePrivateAlphaShutdownCleanupScaffold;

impl TorRuntimePrivateAlphaShutdownCleanupScaffold {
    pub fn evaluate_tor_private_alpha_shutdown_cleanup_placeholder(
    ) -> TorRuntimePrivateAlphaShutdownCleanupPlaceholderResult {
        cleanup_scaffold_only_result(
            TorRuntimePrivateAlphaShutdownCleanupState::ShutdownCleanupScaffoldOnly,
            TorRuntimePrivateAlphaShutdownCleanupDecision::ShutdownCleanupScaffoldOnly,
            TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::ManualValidationRequired,
            "tor_private_alpha_shutdown_cleanup_scaffold_only",
            "Private-alpha shutdown cleanup scaffold is diagnostics-only and disabled by default.",
        )
    }

    pub fn evaluate_tor_private_alpha_shutdown_cleanup_prerequisites_placeholder(
    ) -> TorRuntimePrivateAlphaShutdownCleanupPlaceholderResult {
        cleanup_scaffold_only_result(
            TorRuntimePrivateAlphaShutdownCleanupState::ExplicitOptInRequired,
            TorRuntimePrivateAlphaShutdownCleanupDecision::ExplicitOptInRequired,
            TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::ManualValidationRequired,
            "tor_private_alpha_shutdown_cleanup_prerequisites_required",
            "Shutdown cleanup requires explicit private-alpha opt-in and upstream gates.",
        )
    }

    pub fn evaluate_tor_private_alpha_shutdown_cleanup_ci_inertness_placeholder(
    ) -> TorRuntimePrivateAlphaShutdownCleanupPlaceholderResult {
        cleanup_scaffold_only_result(
            TorRuntimePrivateAlphaShutdownCleanupState::InertInCi,
            TorRuntimePrivateAlphaShutdownCleanupDecision::Deny,
            TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::Blocked,
            "tor_private_alpha_shutdown_cleanup_inert_in_ci",
            "Shutdown cleanup remains inert in CI and default runtime.",
        )
    }

    pub fn evaluate_tor_private_alpha_shutdown_cleanup_process_placeholder(
    ) -> TorRuntimePrivateAlphaShutdownCleanupPlaceholderResult {
        cleanup_scaffold_only_result(
            TorRuntimePrivateAlphaShutdownCleanupState::ShutdownPathsInactive,
            TorRuntimePrivateAlphaShutdownCleanupDecision::CleanupPlannedOnly,
            TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::NotReadyForLiveSpawn,
            "tor_private_alpha_shutdown_cleanup_process_modeled",
            "Shutdown, kill, wait, and restart paths remain inactive; cleanup is planned only.",
        )
    }

    pub fn evaluate_tor_private_alpha_shutdown_cleanup_unlock_placeholder(
    ) -> TorRuntimePrivateAlphaShutdownCleanupPlaceholderResult {
        cleanup_scaffold_only_result(
            TorRuntimePrivateAlphaShutdownCleanupState::NotReadyForBrowsing,
            TorRuntimePrivateAlphaShutdownCleanupDecision::Deny,
            TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::Blocked,
            "tor_private_alpha_shutdown_cleanup_unlock_denied",
            "Shutdown cleanup does not unlock CEF proxy apply, readiness, or external browsing.",
        )
    }
}

fn cleanup_scaffold_only_result(
    state: TorRuntimePrivateAlphaShutdownCleanupState,
    decision: TorRuntimePrivateAlphaShutdownCleanupDecision,
    future_branch_recommendation: TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation,
    reason_code: &'static str,
    user_safe_message: &'static str,
) -> TorRuntimePrivateAlphaShutdownCleanupPlaceholderResult {
    TorRuntimePrivateAlphaShutdownCleanupPlaceholderResult {
        state,
        decision,
        future_branch_recommendation,
        reason_code,
        user_safe_message,
        placeholder_only: true,
        planned_only: true,
        real_handle_created: false,
        real_handle_exposed: false,
        shutdown_path_active: false,
        kill_path_active: false,
        restart_path_active: false,
        signal_sent: false,
        kill_attempted: false,
        wait_attempted: false,
        control_port_shutdown_attempted: false,
        runtime_directory_deleted: false,
        cache_cleanup_performed: false,
        profile_cleanup_performed: false,
        authorizes_readiness: false,
        authorizes_browsing: false,
        authorizes_cef_proxy_apply: false,
        binary_executed: false,
        process_spawned: false,
        process_id_assigned: false,
        stdout_streamed: false,
        stderr_streamed: false,
        process_output_parsed: false,
        bootstrap_progress_parsed_from_live_output: false,
        readiness_derived_from_live_process: false,
        readiness_derived_from_live_output: false,
        control_port_used: false,
        control_port_queried: false,
        socks_port_probed: false,
        external_browsing_unlocked: false,
        cef_proxy_apply_performed: false,
        network_validation_performed: false,
    }
}

fn derive_cleanup_state(
    explicit_opt_in: bool,
    all_met: bool,
    planned_only: bool,
) -> TorRuntimePrivateAlphaShutdownCleanupState {
    if !all_met {
        return TorRuntimePrivateAlphaShutdownCleanupState::ShutdownPathsInactive;
    }
    if !explicit_opt_in {
        return TorRuntimePrivateAlphaShutdownCleanupState::ShutdownCleanupScaffoldOnly;
    }
    if planned_only {
        return TorRuntimePrivateAlphaShutdownCleanupState::FutureLiveSpawnBranchRequired;
    }
    TorRuntimePrivateAlphaShutdownCleanupState::NotReadyForBrowsing
}

fn derive_future_branch_recommendation(
    explicit_opt_in: bool,
    all_met: bool,
    planned_only: bool,
) -> TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation {
    if !all_met {
        return TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::NotReadyForLiveSpawn;
    }
    if !explicit_opt_in {
        return TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::ManualValidationRequired;
    }
    if planned_only {
        return TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::FutureLiveSpawnRequiresExplicitBranch;
    }
    TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::NotReadyForLiveSpawn
}

/// Evaluates planned shutdown cleanup requirements only — no live process interaction.
pub fn evaluate_planned_shutdown_cleanup() -> PlannedShutdownCleanupEvaluation {
    PlannedShutdownCleanupEvaluation {
        label: PlannedShutdownCleanupLabel::CleanupPlannedOnly,
        planned_only: true,
        shutdown_path_active: false,
        kill_path_active: false,
        restart_path_active: false,
        signal_sent: false,
        kill_attempted: false,
        wait_attempted: false,
        control_port_shutdown_attempted: false,
        runtime_directory_deleted: false,
        cache_cleanup_performed: false,
        profile_cleanup_performed: false,
        authorizes_readiness: false,
        authorizes_browsing: false,
        authorizes_cef_proxy_apply: false,
    }
}

/// Plans private-alpha shutdown cleanup labels without performing live shutdown or cleanup.
pub fn plan_tor_runtime_private_alpha_shutdown_cleanup(
) -> TorRuntimePrivateAlphaShutdownCleanupDiagnostics {
    let readiness = plan_tor_runtime_private_alpha_readiness_from_bootstrap();

    let readiness_from_bootstrap_met = readiness
        .tor_upstream_readiness_from_bootstrap_prerequisites_met
        && DEFAULT_TOR_PRIVATE_ALPHA_SHUTDOWN_CLEANUP_REQUIRES_READINESS_FROM_BOOTSTRAP;
    let process_handle_lifecycle_met = readiness
        .tor_private_alpha_readiness_from_bootstrap_requires_process_handle_lifecycle
        && readiness.tor_upstream_readiness_from_bootstrap_prerequisites_met
        && DEFAULT_TOR_PRIVATE_ALPHA_SHUTDOWN_CLEANUP_REQUIRES_PROCESS_HANDLE_LIFECYCLE;
    let local_spawn_opt_in_met = readiness
        .tor_private_alpha_readiness_from_bootstrap_requires_local_process_spawn_opt_in
        && readiness.tor_upstream_readiness_from_bootstrap_prerequisites_met
        && DEFAULT_TOR_PRIVATE_ALPHA_SHUTDOWN_CLEANUP_REQUIRES_LOCAL_PROCESS_SPAWN_OPT_IN;
    let implementation_gate_met = readiness
        .tor_private_alpha_readiness_from_bootstrap_requires_implementation_gate
        && readiness.tor_upstream_readiness_from_bootstrap_prerequisites_met
        && DEFAULT_TOR_PRIVATE_ALPHA_SHUTDOWN_CLEANUP_REQUIRES_IMPLEMENTATION_GATE;
    let future_branch_met =
        DEFAULT_TOR_PRIVATE_ALPHA_SHUTDOWN_CLEANUP_REQUIRES_FUTURE_LIVE_SPAWN_BRANCH;

    let all_met = readiness_from_bootstrap_met
        && process_handle_lifecycle_met
        && local_spawn_opt_in_met
        && implementation_gate_met
        && future_branch_met;

    let explicit_opt_in = tor_runtime_tests_enabled();
    let planned_only = DEFAULT_TOR_PRIVATE_ALPHA_SHUTDOWN_CLEANUP_PLANNED_ONLY;
    let state = derive_cleanup_state(explicit_opt_in, all_met, planned_only);
    let future_branch = derive_future_branch_recommendation(explicit_opt_in, all_met, planned_only);

    TorRuntimePrivateAlphaShutdownCleanupDiagnostics {
        tor_private_alpha_shutdown_cleanup_enabled:
            DEFAULT_TOR_PRIVATE_ALPHA_SHUTDOWN_CLEANUP_ENABLED,
        tor_private_alpha_shutdown_cleanup_enabled_by_default:
            DEFAULT_TOR_PRIVATE_ALPHA_SHUTDOWN_CLEANUP_ENABLED_BY_DEFAULT,
        tor_private_alpha_shutdown_cleanup_diagnostics_only:
            DEFAULT_TOR_PRIVATE_ALPHA_SHUTDOWN_CLEANUP_DIAGNOSTICS_ONLY,
        tor_private_alpha_shutdown_cleanup_state: if !explicit_opt_in && all_met {
            DEFAULT_TOR_PRIVATE_ALPHA_SHUTDOWN_CLEANUP_STATE
        } else {
            state.as_str()
        },
        tor_private_alpha_shutdown_cleanup_decision:
            DEFAULT_TOR_PRIVATE_ALPHA_SHUTDOWN_CLEANUP_DECISION,
        tor_private_alpha_shutdown_cleanup_requires_explicit_opt_in:
            DEFAULT_TOR_PRIVATE_ALPHA_SHUTDOWN_CLEANUP_REQUIRES_EXPLICIT_OPT_IN,
        tor_private_alpha_shutdown_cleanup_requires_readiness_from_bootstrap:
            DEFAULT_TOR_PRIVATE_ALPHA_SHUTDOWN_CLEANUP_REQUIRES_READINESS_FROM_BOOTSTRAP,
        tor_private_alpha_shutdown_cleanup_requires_process_handle_lifecycle:
            DEFAULT_TOR_PRIVATE_ALPHA_SHUTDOWN_CLEANUP_REQUIRES_PROCESS_HANDLE_LIFECYCLE,
        tor_private_alpha_shutdown_cleanup_requires_local_process_spawn_opt_in:
            DEFAULT_TOR_PRIVATE_ALPHA_SHUTDOWN_CLEANUP_REQUIRES_LOCAL_PROCESS_SPAWN_OPT_IN,
        tor_private_alpha_shutdown_cleanup_requires_implementation_gate:
            DEFAULT_TOR_PRIVATE_ALPHA_SHUTDOWN_CLEANUP_REQUIRES_IMPLEMENTATION_GATE,
        tor_private_alpha_shutdown_cleanup_requires_future_live_spawn_branch:
            DEFAULT_TOR_PRIVATE_ALPHA_SHUTDOWN_CLEANUP_REQUIRES_FUTURE_LIVE_SPAWN_BRANCH,
        tor_private_alpha_shutdown_cleanup_real_handle_created:
            DEFAULT_TOR_PRIVATE_ALPHA_SHUTDOWN_CLEANUP_REAL_HANDLE_CREATED,
        tor_private_alpha_shutdown_cleanup_real_handle_exposed:
            DEFAULT_TOR_PRIVATE_ALPHA_SHUTDOWN_CLEANUP_REAL_HANDLE_EXPOSED,
        tor_private_alpha_shutdown_cleanup_shutdown_path_active_by_default:
            DEFAULT_TOR_PRIVATE_ALPHA_SHUTDOWN_CLEANUP_SHUTDOWN_PATH_ACTIVE_BY_DEFAULT,
        tor_private_alpha_shutdown_cleanup_kill_path_active_by_default:
            DEFAULT_TOR_PRIVATE_ALPHA_SHUTDOWN_CLEANUP_KILL_PATH_ACTIVE_BY_DEFAULT,
        tor_private_alpha_shutdown_cleanup_restart_path_active_by_default:
            DEFAULT_TOR_PRIVATE_ALPHA_SHUTDOWN_CLEANUP_RESTART_PATH_ACTIVE_BY_DEFAULT,
        tor_private_alpha_shutdown_cleanup_signal_sent:
            DEFAULT_TOR_PRIVATE_ALPHA_SHUTDOWN_CLEANUP_SIGNAL_SENT,
        tor_private_alpha_shutdown_cleanup_kill_attempted:
            DEFAULT_TOR_PRIVATE_ALPHA_SHUTDOWN_CLEANUP_KILL_ATTEMPTED,
        tor_private_alpha_shutdown_cleanup_wait_attempted:
            DEFAULT_TOR_PRIVATE_ALPHA_SHUTDOWN_CLEANUP_WAIT_ATTEMPTED,
        tor_private_alpha_shutdown_cleanup_control_port_shutdown_attempted:
            DEFAULT_TOR_PRIVATE_ALPHA_SHUTDOWN_CLEANUP_CONTROL_PORT_SHUTDOWN_ATTEMPTED,
        tor_private_alpha_shutdown_cleanup_runtime_directory_deleted:
            DEFAULT_TOR_PRIVATE_ALPHA_SHUTDOWN_CLEANUP_RUNTIME_DIRECTORY_DELETED,
        tor_private_alpha_shutdown_cleanup_cache_cleanup_performed:
            DEFAULT_TOR_PRIVATE_ALPHA_SHUTDOWN_CLEANUP_CACHE_CLEANUP_PERFORMED,
        tor_private_alpha_shutdown_cleanup_profile_cleanup_performed:
            DEFAULT_TOR_PRIVATE_ALPHA_SHUTDOWN_CLEANUP_PROFILE_CLEANUP_PERFORMED,
        tor_private_alpha_shutdown_cleanup_planned_only:
            DEFAULT_TOR_PRIVATE_ALPHA_SHUTDOWN_CLEANUP_PLANNED_ONLY,
        tor_private_alpha_shutdown_cleanup_authorizes_readiness:
            DEFAULT_TOR_PRIVATE_ALPHA_SHUTDOWN_CLEANUP_AUTHORIZES_READINESS,
        tor_private_alpha_shutdown_cleanup_authorizes_browsing:
            DEFAULT_TOR_PRIVATE_ALPHA_SHUTDOWN_CLEANUP_AUTHORIZES_BROWSING,
        tor_private_alpha_shutdown_cleanup_authorizes_cef_proxy_apply:
            DEFAULT_TOR_PRIVATE_ALPHA_SHUTDOWN_CLEANUP_AUTHORIZES_CEF_PROXY_APPLY,
        tor_private_alpha_shutdown_cleanup_future_branch_recommendation: if !explicit_opt_in {
            DEFAULT_TOR_PRIVATE_ALPHA_SHUTDOWN_CLEANUP_FUTURE_BRANCH_RECOMMENDATION
        } else {
            future_branch.as_str()
        },
        tor_binary_executed: DEFAULT_TOR_BINARY_EXECUTED,
        tor_process_spawned: DEFAULT_TOR_PROCESS_SPAWNED,
        tor_process_id_assigned: DEFAULT_TOR_PROCESS_ID_ASSIGNED,
        tor_process_stdout_streamed: DEFAULT_TOR_PROCESS_STDOUT_STREAMED,
        tor_process_stderr_streamed: DEFAULT_TOR_PROCESS_STDERR_STREAMED,
        tor_process_output_parsed: DEFAULT_TOR_PROCESS_OUTPUT_PARSED,
        tor_bootstrap_progress_parsed_from_live_output:
            DEFAULT_TOR_BOOTSTRAP_PROGRESS_PARSED_FROM_LIVE_OUTPUT,
        tor_readiness_derived_from_live_process: DEFAULT_TOR_READINESS_DERIVED_FROM_LIVE_PROCESS,
        tor_readiness_derived_from_live_output: DEFAULT_TOR_READINESS_DERIVED_FROM_LIVE_OUTPUT,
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
        tor_upstream_shutdown_cleanup_prerequisites_met: all_met,
        tor_private_alpha_shutdown_cleanup_check_command:
            DEFAULT_TOR_PRIVATE_ALPHA_SHUTDOWN_CLEANUP_CHECK_COMMAND,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_env_lock::ClearedTorRuntimeTestEnv;

    #[test]
    fn shutdown_cleanup_remains_inert_by_default() {
        let _env = ClearedTorRuntimeTestEnv::new();

        let cleanup = TorRuntimePrivateAlphaShutdownCleanupDiagnostics::scaffold_defaults();
        assert!(cleanup.is_shutdown_cleanup_inert_by_default());
        assert!(cleanup.shutdown_cleanup_blocks_live_shutdown_and_not_ready_for_browsing());
        assert!(!cleanup.tor_private_alpha_shutdown_cleanup_enabled_by_default);
        assert!(cleanup.tor_private_alpha_shutdown_cleanup_diagnostics_only);
        assert!(cleanup.tor_private_alpha_shutdown_cleanup_requires_explicit_opt_in);
        assert!(cleanup.tor_private_alpha_shutdown_cleanup_requires_readiness_from_bootstrap);
        assert!(cleanup.tor_private_alpha_shutdown_cleanup_requires_process_handle_lifecycle);
        assert!(cleanup.tor_private_alpha_shutdown_cleanup_requires_local_process_spawn_opt_in);
        assert!(cleanup.tor_private_alpha_shutdown_cleanup_requires_implementation_gate);
        assert!(cleanup.tor_private_alpha_shutdown_cleanup_requires_future_live_spawn_branch);
        assert!(!cleanup.tor_private_alpha_shutdown_cleanup_real_handle_created);
        assert!(!cleanup.tor_private_alpha_shutdown_cleanup_real_handle_exposed);
        assert!(!cleanup.tor_private_alpha_shutdown_cleanup_shutdown_path_active_by_default);
        assert!(!cleanup.tor_private_alpha_shutdown_cleanup_kill_path_active_by_default);
        assert!(!cleanup.tor_private_alpha_shutdown_cleanup_restart_path_active_by_default);
        assert!(!cleanup.tor_private_alpha_shutdown_cleanup_signal_sent);
        assert!(!cleanup.tor_private_alpha_shutdown_cleanup_kill_attempted);
        assert!(!cleanup.tor_private_alpha_shutdown_cleanup_wait_attempted);
        assert!(!cleanup.tor_private_alpha_shutdown_cleanup_control_port_shutdown_attempted);
        assert!(!cleanup.tor_private_alpha_shutdown_cleanup_runtime_directory_deleted);
        assert!(!cleanup.tor_private_alpha_shutdown_cleanup_cache_cleanup_performed);
        assert!(!cleanup.tor_private_alpha_shutdown_cleanup_profile_cleanup_performed);
        assert!(cleanup.tor_private_alpha_shutdown_cleanup_planned_only);
        assert!(!cleanup.tor_private_alpha_shutdown_cleanup_authorizes_readiness);
        assert!(!cleanup.tor_private_alpha_shutdown_cleanup_authorizes_browsing);
        assert!(!cleanup.tor_private_alpha_shutdown_cleanup_authorizes_cef_proxy_apply);
        assert!(!cleanup.tor_binary_executed);
        assert!(!cleanup.tor_process_spawned);
        assert!(!cleanup.tor_process_id_assigned);
        assert!(!cleanup.tor_process_stdout_streamed);
        assert!(!cleanup.tor_process_stderr_streamed);
        assert!(!cleanup.tor_process_output_parsed);
        assert!(!cleanup.tor_bootstrap_progress_parsed_from_live_output);
        assert!(!cleanup.tor_readiness_derived_from_live_process);
        assert!(!cleanup.tor_readiness_derived_from_live_output);
        assert!(!cleanup.tor_control_port_used);
        assert!(!cleanup.tor_control_port_queried);
        assert!(!cleanup.tor_socks_port_probed);
        assert!(!cleanup.cef_proxy_apply_performed);
        assert!(!cleanup.external_browsing_unlocked);
        assert!(cleanup.tor_upstream_shutdown_cleanup_prerequisites_met);
        assert_eq!(
            cleanup.tor_private_alpha_shutdown_cleanup_state,
            "shutdown_cleanup_scaffold_only"
        );
        assert_eq!(
            cleanup.tor_private_alpha_shutdown_cleanup_decision,
            "shutdown_cleanup_scaffold_only"
        );
        assert_eq!(
            cleanup.tor_private_alpha_shutdown_cleanup_future_branch_recommendation,
            "manual_validation_required"
        );
        assert_eq!(
            cleanup.tor_private_alpha_shutdown_cleanup_check_command,
            "tor-runtime-private-alpha-shutdown-cleanup-check"
        );
    }

    #[test]
    fn evaluate_planned_shutdown_cleanup_remains_planned_only() {
        let planned = evaluate_planned_shutdown_cleanup();
        assert_eq!(
            planned.label,
            PlannedShutdownCleanupLabel::CleanupPlannedOnly
        );
        assert!(planned.planned_only);
        assert!(!planned.shutdown_path_active);
        assert!(!planned.kill_path_active);
        assert!(!planned.restart_path_active);
        assert!(!planned.signal_sent);
        assert!(!planned.kill_attempted);
        assert!(!planned.wait_attempted);
        assert!(!planned.control_port_shutdown_attempted);
        assert!(!planned.runtime_directory_deleted);
        assert!(!planned.cache_cleanup_performed);
        assert!(!planned.profile_cleanup_performed);
        assert!(!planned.authorizes_readiness);
        assert!(!planned.authorizes_browsing);
        assert!(!planned.authorizes_cef_proxy_apply);
    }

    #[test]
    fn placeholder_evaluators_remain_shutdown_cleanup_scaffold_only_without_live_shutdown() {
        let cleanup = TorRuntimePrivateAlphaShutdownCleanupScaffold::evaluate_tor_private_alpha_shutdown_cleanup_placeholder();
        assert!(cleanup.planned_only);
        assert!(!cleanup.real_handle_created);
        assert!(!cleanup.signal_sent);
        assert!(!cleanup.kill_attempted);
        assert_eq!(cleanup.state.as_str(), "shutdown_cleanup_scaffold_only");

        let process = TorRuntimePrivateAlphaShutdownCleanupScaffold::evaluate_tor_private_alpha_shutdown_cleanup_process_placeholder();
        assert!(!process.shutdown_path_active);
        assert!(!process.kill_attempted);
        assert_eq!(process.decision.as_str(), "cleanup_planned_only");

        let unlock = TorRuntimePrivateAlphaShutdownCleanupScaffold::evaluate_tor_private_alpha_shutdown_cleanup_unlock_placeholder();
        assert!(!unlock.authorizes_browsing);
        assert!(!unlock.authorizes_cef_proxy_apply);
    }

    #[test]
    fn shutdown_cleanup_remains_blocked_when_opted_in() {
        let _env = ClearedTorRuntimeTestEnv::new();
        std::env::set_var("LTOR_RUN_TOR_RUNTIME_TESTS", "1");

        let cleanup = plan_tor_runtime_private_alpha_shutdown_cleanup();
        assert!(cleanup.tor_upstream_shutdown_cleanup_prerequisites_met);
        assert!(cleanup.tor_private_alpha_shutdown_cleanup_planned_only);
        assert!(!cleanup.tor_private_alpha_shutdown_cleanup_signal_sent);
        assert!(!cleanup.tor_private_alpha_shutdown_cleanup_kill_attempted);
        assert_eq!(
            cleanup.tor_private_alpha_shutdown_cleanup_decision,
            "shutdown_cleanup_scaffold_only"
        );
        assert_eq!(
            cleanup.tor_private_alpha_shutdown_cleanup_state,
            "future_live_spawn_branch_required"
        );

        std::env::remove_var("LTOR_RUN_TOR_RUNTIME_TESTS");
    }
}
