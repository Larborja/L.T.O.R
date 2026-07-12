//! Tor runtime private-alpha process handle lifecycle scaffold (diagnostics/check-only).
//!
//! Models future local Tor process handle ownership and cleanup without creating a real handle,
//! spawning Tor, executing a binary, supervising, restarting, shutting down, killing, connecting,
//! parsing output, querying the control port, probing SOCKS, applying CEF proxy settings, or
//! unlocking browsing in CI/default runtime.

use ltor_core::{
    DEFAULT_CEF_PROXY_APPLY_PERFORMED, DEFAULT_CLEARNET_FALLBACK_ALLOWED,
    DEFAULT_PROXY_BYPASS_ALLOWED, DEFAULT_TOR_BINARY_EXECUTED,
    DEFAULT_TOR_BOOTSTRAP_PROGRESS_PARSED, DEFAULT_TOR_CONTROL_PORT_QUERIED,
    DEFAULT_TOR_CONTROL_PORT_USED, DEFAULT_TOR_DNS_LEAK_TEST_PERFORMED,
    DEFAULT_TOR_LAUNCH_NETWORK_VALIDATION_PERFORMED, DEFAULT_TOR_LAUNCH_UNLOCKS_EXTERNAL_BROWSING,
    DEFAULT_TOR_MANUAL_LAUNCH_DNS_LEAK_WARNING_PRESENT,
    DEFAULT_TOR_PRIVATE_ALPHA_PROCESS_HANDLE_LIFECYCLE_AUTHORIZES_BROWSING,
    DEFAULT_TOR_PRIVATE_ALPHA_PROCESS_HANDLE_LIFECYCLE_BLOCKS_PROCESS_OWNERSHIP_BY_DEFAULT,
    DEFAULT_TOR_PRIVATE_ALPHA_PROCESS_HANDLE_LIFECYCLE_CHECK_COMMAND,
    DEFAULT_TOR_PRIVATE_ALPHA_PROCESS_HANDLE_LIFECYCLE_DECISION,
    DEFAULT_TOR_PRIVATE_ALPHA_PROCESS_HANDLE_LIFECYCLE_DIAGNOSTICS_ONLY,
    DEFAULT_TOR_PRIVATE_ALPHA_PROCESS_HANDLE_LIFECYCLE_ENABLED,
    DEFAULT_TOR_PRIVATE_ALPHA_PROCESS_HANDLE_LIFECYCLE_ENABLED_BY_DEFAULT,
    DEFAULT_TOR_PRIVATE_ALPHA_PROCESS_HANDLE_LIFECYCLE_FUTURE_BRANCH_RECOMMENDATION,
    DEFAULT_TOR_PRIVATE_ALPHA_PROCESS_HANDLE_LIFECYCLE_KILL_PATH_ACTIVE,
    DEFAULT_TOR_PRIVATE_ALPHA_PROCESS_HANDLE_LIFECYCLE_REAL_HANDLE_CREATED,
    DEFAULT_TOR_PRIVATE_ALPHA_PROCESS_HANDLE_LIFECYCLE_REAL_HANDLE_EXPOSED,
    DEFAULT_TOR_PRIVATE_ALPHA_PROCESS_HANDLE_LIFECYCLE_REQUIRES_EXPLICIT_OPT_IN,
    DEFAULT_TOR_PRIVATE_ALPHA_PROCESS_HANDLE_LIFECYCLE_REQUIRES_FUTURE_LIVE_SPAWN_BRANCH,
    DEFAULT_TOR_PRIVATE_ALPHA_PROCESS_HANDLE_LIFECYCLE_REQUIRES_IMPLEMENTATION_GATE,
    DEFAULT_TOR_PRIVATE_ALPHA_PROCESS_HANDLE_LIFECYCLE_REQUIRES_LOCAL_PROCESS_SPAWN_OPT_IN,
    DEFAULT_TOR_PRIVATE_ALPHA_PROCESS_HANDLE_LIFECYCLE_REQUIRES_PROCESS_SUPERVISION,
    DEFAULT_TOR_PRIVATE_ALPHA_PROCESS_HANDLE_LIFECYCLE_RESTART_PATH_ACTIVE,
    DEFAULT_TOR_PRIVATE_ALPHA_PROCESS_HANDLE_LIFECYCLE_SHUTDOWN_PATH_ACTIVE,
    DEFAULT_TOR_PRIVATE_ALPHA_PROCESS_HANDLE_LIFECYCLE_STATE, DEFAULT_TOR_PROCESS_ID_ASSIGNED,
    DEFAULT_TOR_PROCESS_OUTPUT_PARSED, DEFAULT_TOR_PROCESS_SPAWNED,
    DEFAULT_TOR_PROCESS_STDERR_STREAMED, DEFAULT_TOR_PROCESS_STDOUT_STREAMED,
    DEFAULT_TOR_READINESS_DERIVED_FROM_LIVE_PROCESS, DEFAULT_TOR_SOCKS_PORT_PROBED,
};

use crate::{
    plan_tor_runtime_private_alpha_local_process_spawn_opt_in, tor_runtime_tests_enabled,
    TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorRuntimePrivateAlphaProcessHandleLifecycleState {
    ProcessHandleLifecycleScaffoldOnly,
    ProcessOwnershipBlockedByDefault,
    ExplicitOptInRequired,
    FutureLiveSpawnBranchRequired,
    InertInCi,
    NotReadyForBrowsing,
    Unknown,
}

impl TorRuntimePrivateAlphaProcessHandleLifecycleState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::ProcessHandleLifecycleScaffoldOnly => "process_handle_lifecycle_scaffold_only",
            Self::ProcessOwnershipBlockedByDefault => "process_ownership_blocked_by_default",
            Self::ExplicitOptInRequired => "explicit_opt_in_required",
            Self::FutureLiveSpawnBranchRequired => "future_live_spawn_branch_required",
            Self::InertInCi => "inert_in_ci",
            Self::NotReadyForBrowsing => "not_ready_for_browsing",
            Self::Unknown => "unknown",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorRuntimePrivateAlphaProcessHandleLifecycleDecision {
    Deny,
    Block,
    ProcessHandleLifecycleScaffoldOnly,
    ExplicitOptInRequired,
    FutureLiveSpawnBranchRequired,
    NotReadyForBrowsing,
}

impl TorRuntimePrivateAlphaProcessHandleLifecycleDecision {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Deny => "deny",
            Self::Block => "block",
            Self::ProcessHandleLifecycleScaffoldOnly => "process_handle_lifecycle_scaffold_only",
            Self::ExplicitOptInRequired => "explicit_opt_in_required",
            Self::FutureLiveSpawnBranchRequired => "future_live_spawn_branch_required",
            Self::NotReadyForBrowsing => "not_ready_for_browsing",
        }
    }
}

/// Planned lifecycle phase labels only — never wraps a real OS process handle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorRuntimePrivateAlphaProcessHandleLifecyclePlannedPhase {
    ScaffoldOnly,
    Unowned,
    SpawnPending,
    Running,
    RestartPending,
    ShutdownPending,
    Terminated,
}

impl TorRuntimePrivateAlphaProcessHandleLifecyclePlannedPhase {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::ScaffoldOnly => "scaffold_only",
            Self::Unowned => "unowned",
            Self::SpawnPending => "spawn_pending",
            Self::Running => "running",
            Self::RestartPending => "restart_pending",
            Self::ShutdownPending => "shutdown_pending",
            Self::Terminated => "terminated",
        }
    }
}

/// Placeholder for a future Tor process handle — never wraps a real OS child process.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TorRuntimePrivateAlphaProcessHandleLifecyclePlaceholderHandle {
    pub placeholder_only: bool,
    pub planned_phase: TorRuntimePrivateAlphaProcessHandleLifecyclePlannedPhase,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorRuntimePrivateAlphaProcessHandleLifecyclePlaceholderResult {
    pub state: TorRuntimePrivateAlphaProcessHandleLifecycleState,
    pub decision: TorRuntimePrivateAlphaProcessHandleLifecycleDecision,
    pub future_branch_recommendation: TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation,
    pub planned_phase: TorRuntimePrivateAlphaProcessHandleLifecyclePlannedPhase,
    pub reason_code: &'static str,
    pub user_safe_message: &'static str,
    pub placeholder_only: bool,
    pub real_handle_created: bool,
    pub real_handle_exposed: bool,
    pub ownership_blocked: bool,
    pub restart_path_active: bool,
    pub shutdown_path_active: bool,
    pub kill_path_active: bool,
    pub authorizes_browsing: bool,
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
    pub external_browsing_unlocked: bool,
    pub cef_proxy_apply_performed: bool,
    pub network_validation_performed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorRuntimePrivateAlphaProcessHandleLifecycleDiagnostics {
    pub tor_private_alpha_process_handle_lifecycle_enabled: bool,
    pub tor_private_alpha_process_handle_lifecycle_enabled_by_default: bool,
    pub tor_private_alpha_process_handle_lifecycle_diagnostics_only: bool,
    pub tor_private_alpha_process_handle_lifecycle_state: &'static str,
    pub tor_private_alpha_process_handle_lifecycle_decision: &'static str,
    pub tor_private_alpha_process_handle_lifecycle_requires_explicit_opt_in: bool,
    pub tor_private_alpha_process_handle_lifecycle_requires_local_process_spawn_opt_in: bool,
    pub tor_private_alpha_process_handle_lifecycle_requires_implementation_gate: bool,
    pub tor_private_alpha_process_handle_lifecycle_requires_process_supervision: bool,
    pub tor_private_alpha_process_handle_lifecycle_requires_future_live_spawn_branch: bool,
    pub tor_private_alpha_process_handle_lifecycle_blocks_process_ownership_by_default: bool,
    pub tor_private_alpha_process_handle_lifecycle_real_handle_created: bool,
    pub tor_private_alpha_process_handle_lifecycle_real_handle_exposed: bool,
    pub tor_private_alpha_process_handle_lifecycle_restart_path_active: bool,
    pub tor_private_alpha_process_handle_lifecycle_shutdown_path_active: bool,
    pub tor_private_alpha_process_handle_lifecycle_kill_path_active: bool,
    pub tor_private_alpha_process_handle_lifecycle_authorizes_browsing: bool,
    pub tor_private_alpha_process_handle_lifecycle_future_branch_recommendation: &'static str,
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
    pub tor_upstream_process_handle_lifecycle_prerequisites_met: bool,
    pub tor_private_alpha_process_handle_lifecycle_check_command: &'static str,
}

impl TorRuntimePrivateAlphaProcessHandleLifecycleDiagnostics {
    pub fn scaffold_defaults() -> Self {
        plan_tor_runtime_private_alpha_process_handle_lifecycle()
    }

    pub fn is_process_handle_lifecycle_inert_by_default(&self) -> bool {
        self.tor_private_alpha_process_handle_lifecycle_enabled
            && !self.tor_private_alpha_process_handle_lifecycle_enabled_by_default
            && self.tor_private_alpha_process_handle_lifecycle_diagnostics_only
            && self.tor_private_alpha_process_handle_lifecycle_requires_explicit_opt_in
            && self.tor_private_alpha_process_handle_lifecycle_requires_local_process_spawn_opt_in
            && self.tor_private_alpha_process_handle_lifecycle_requires_implementation_gate
            && self.tor_private_alpha_process_handle_lifecycle_requires_process_supervision
            && self.tor_private_alpha_process_handle_lifecycle_requires_future_live_spawn_branch
            && self.tor_private_alpha_process_handle_lifecycle_blocks_process_ownership_by_default
            && !self.tor_private_alpha_process_handle_lifecycle_real_handle_created
            && !self.tor_private_alpha_process_handle_lifecycle_real_handle_exposed
            && !self.tor_private_alpha_process_handle_lifecycle_restart_path_active
            && !self.tor_private_alpha_process_handle_lifecycle_shutdown_path_active
            && !self.tor_private_alpha_process_handle_lifecycle_kill_path_active
            && !self.tor_private_alpha_process_handle_lifecycle_authorizes_browsing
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
            && self.tor_upstream_process_handle_lifecycle_prerequisites_met
    }

    pub fn process_handle_lifecycle_blocks_ownership_and_not_ready_for_browsing(&self) -> bool {
        self.tor_upstream_process_handle_lifecycle_prerequisites_met
            && self.tor_private_alpha_process_handle_lifecycle_blocks_process_ownership_by_default
            && !self.tor_private_alpha_process_handle_lifecycle_real_handle_created
            && !self.tor_private_alpha_process_handle_lifecycle_authorizes_browsing
            && !self.tor_binary_executed
            && !self.tor_process_spawned
            && (self.tor_private_alpha_process_handle_lifecycle_decision
                == "not_ready_for_browsing"
                || self.tor_private_alpha_process_handle_lifecycle_decision
                    == "process_handle_lifecycle_scaffold_only"
                || self.tor_private_alpha_process_handle_lifecycle_decision
                    == "explicit_opt_in_required"
                || self.tor_private_alpha_process_handle_lifecycle_decision
                    == "future_live_spawn_branch_required")
    }
}

pub struct TorRuntimePrivateAlphaProcessHandleLifecycleScaffold;

impl TorRuntimePrivateAlphaProcessHandleLifecycleScaffold {
    pub fn evaluate_tor_private_alpha_process_handle_lifecycle_placeholder(
    ) -> TorRuntimePrivateAlphaProcessHandleLifecyclePlaceholderResult {
        lifecycle_scaffold_only_result(
            TorRuntimePrivateAlphaProcessHandleLifecycleState::ProcessHandleLifecycleScaffoldOnly,
            TorRuntimePrivateAlphaProcessHandleLifecycleDecision::ProcessHandleLifecycleScaffoldOnly,
            TorRuntimePrivateAlphaProcessHandleLifecyclePlannedPhase::ScaffoldOnly,
            TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::ManualValidationRequired,
            "tor_private_alpha_process_handle_lifecycle_scaffold_only",
            "Private-alpha process handle lifecycle scaffold is diagnostics-only and disabled by default.",
        )
    }

    pub fn evaluate_tor_private_alpha_process_handle_lifecycle_prerequisites_placeholder(
    ) -> TorRuntimePrivateAlphaProcessHandleLifecyclePlaceholderResult {
        lifecycle_scaffold_only_result(
            TorRuntimePrivateAlphaProcessHandleLifecycleState::ExplicitOptInRequired,
            TorRuntimePrivateAlphaProcessHandleLifecycleDecision::ExplicitOptInRequired,
            TorRuntimePrivateAlphaProcessHandleLifecyclePlannedPhase::Unowned,
            TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::ManualValidationRequired,
            "tor_private_alpha_process_handle_lifecycle_prerequisites_required",
            "Process handle lifecycle requires explicit private-alpha opt-in and upstream gates.",
        )
    }

    pub fn evaluate_tor_private_alpha_process_handle_lifecycle_ci_inertness_placeholder(
    ) -> TorRuntimePrivateAlphaProcessHandleLifecyclePlaceholderResult {
        lifecycle_scaffold_only_result(
            TorRuntimePrivateAlphaProcessHandleLifecycleState::InertInCi,
            TorRuntimePrivateAlphaProcessHandleLifecycleDecision::Deny,
            TorRuntimePrivateAlphaProcessHandleLifecyclePlannedPhase::ScaffoldOnly,
            TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::Blocked,
            "tor_private_alpha_process_handle_lifecycle_inert_in_ci",
            "Process handle lifecycle remains inert in CI and default runtime.",
        )
    }

    pub fn evaluate_tor_private_alpha_process_handle_lifecycle_process_placeholder(
    ) -> TorRuntimePrivateAlphaProcessHandleLifecyclePlaceholderResult {
        lifecycle_scaffold_only_result(
            TorRuntimePrivateAlphaProcessHandleLifecycleState::ProcessOwnershipBlockedByDefault,
            TorRuntimePrivateAlphaProcessHandleLifecycleDecision::NotReadyForBrowsing,
            TorRuntimePrivateAlphaProcessHandleLifecyclePlannedPhase::Unowned,
            TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::NotReadyForLiveSpawn,
            "tor_private_alpha_process_handle_lifecycle_process_denied",
            "No real Tor process handle is created by the lifecycle scaffold.",
        )
    }

    pub fn evaluate_tor_private_alpha_process_handle_lifecycle_unlock_placeholder(
    ) -> TorRuntimePrivateAlphaProcessHandleLifecyclePlaceholderResult {
        lifecycle_scaffold_only_result(
            TorRuntimePrivateAlphaProcessHandleLifecycleState::ProcessOwnershipBlockedByDefault,
            TorRuntimePrivateAlphaProcessHandleLifecycleDecision::Deny,
            TorRuntimePrivateAlphaProcessHandleLifecyclePlannedPhase::Unowned,
            TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::Blocked,
            "tor_private_alpha_process_handle_lifecycle_unlock_denied",
            "Process handle lifecycle does not unlock CEF proxy apply or external browsing.",
        )
    }
}

fn lifecycle_scaffold_only_result(
    state: TorRuntimePrivateAlphaProcessHandleLifecycleState,
    decision: TorRuntimePrivateAlphaProcessHandleLifecycleDecision,
    planned_phase: TorRuntimePrivateAlphaProcessHandleLifecyclePlannedPhase,
    future_branch_recommendation: TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation,
    reason_code: &'static str,
    user_safe_message: &'static str,
) -> TorRuntimePrivateAlphaProcessHandleLifecyclePlaceholderResult {
    TorRuntimePrivateAlphaProcessHandleLifecyclePlaceholderResult {
        state,
        decision,
        future_branch_recommendation,
        planned_phase,
        reason_code,
        user_safe_message,
        placeholder_only: true,
        real_handle_created: false,
        real_handle_exposed: false,
        ownership_blocked: true,
        restart_path_active: false,
        shutdown_path_active: false,
        kill_path_active: false,
        authorizes_browsing: false,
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
        external_browsing_unlocked: false,
        cef_proxy_apply_performed: false,
        network_validation_performed: false,
    }
}

fn derive_lifecycle_state(
    explicit_opt_in: bool,
    all_met: bool,
    ownership_blocked: bool,
) -> TorRuntimePrivateAlphaProcessHandleLifecycleState {
    if !all_met {
        return TorRuntimePrivateAlphaProcessHandleLifecycleState::NotReadyForBrowsing;
    }
    if !explicit_opt_in {
        return TorRuntimePrivateAlphaProcessHandleLifecycleState::ProcessHandleLifecycleScaffoldOnly;
    }
    if ownership_blocked {
        return TorRuntimePrivateAlphaProcessHandleLifecycleState::FutureLiveSpawnBranchRequired;
    }
    TorRuntimePrivateAlphaProcessHandleLifecycleState::NotReadyForBrowsing
}

fn derive_future_branch_recommendation(
    explicit_opt_in: bool,
    all_met: bool,
    ownership_blocked: bool,
) -> TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation {
    if !all_met {
        return TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::NotReadyForLiveSpawn;
    }
    if !explicit_opt_in {
        return TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::ManualValidationRequired;
    }
    if ownership_blocked {
        return TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::FutureLiveSpawnRequiresExplicitBranch;
    }
    TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::NotReadyForLiveSpawn
}

/// Returns a placeholder handle that never wraps a real OS process.
pub fn placeholder_tor_private_alpha_process_handle_lifecycle_handle(
) -> TorRuntimePrivateAlphaProcessHandleLifecyclePlaceholderHandle {
    TorRuntimePrivateAlphaProcessHandleLifecyclePlaceholderHandle {
        placeholder_only: true,
        planned_phase: TorRuntimePrivateAlphaProcessHandleLifecyclePlannedPhase::ScaffoldOnly,
    }
}

/// Plans private-alpha process handle lifecycle labels without creating a real handle.
pub fn plan_tor_runtime_private_alpha_process_handle_lifecycle(
) -> TorRuntimePrivateAlphaProcessHandleLifecycleDiagnostics {
    let spawn_opt_in = plan_tor_runtime_private_alpha_local_process_spawn_opt_in();

    let local_spawn_opt_in_met = spawn_opt_in
        .tor_upstream_local_process_spawn_opt_in_prerequisites_met
        && DEFAULT_TOR_PRIVATE_ALPHA_PROCESS_HANDLE_LIFECYCLE_REQUIRES_LOCAL_PROCESS_SPAWN_OPT_IN;
    let implementation_gate_met = spawn_opt_in
        .tor_private_alpha_local_process_spawn_opt_in_requires_implementation_gate
        && spawn_opt_in.tor_upstream_local_process_spawn_opt_in_prerequisites_met
        && DEFAULT_TOR_PRIVATE_ALPHA_PROCESS_HANDLE_LIFECYCLE_REQUIRES_IMPLEMENTATION_GATE;
    let process_supervision_met = spawn_opt_in
        .tor_private_alpha_local_process_spawn_opt_in_requires_process_supervision
        && spawn_opt_in.tor_upstream_local_process_spawn_opt_in_prerequisites_met
        && DEFAULT_TOR_PRIVATE_ALPHA_PROCESS_HANDLE_LIFECYCLE_REQUIRES_PROCESS_SUPERVISION;
    let future_branch_met =
        DEFAULT_TOR_PRIVATE_ALPHA_PROCESS_HANDLE_LIFECYCLE_REQUIRES_FUTURE_LIVE_SPAWN_BRANCH;

    let all_met = local_spawn_opt_in_met
        && implementation_gate_met
        && process_supervision_met
        && future_branch_met;

    let explicit_opt_in = tor_runtime_tests_enabled();
    let ownership_blocked =
        DEFAULT_TOR_PRIVATE_ALPHA_PROCESS_HANDLE_LIFECYCLE_BLOCKS_PROCESS_OWNERSHIP_BY_DEFAULT;
    let state = derive_lifecycle_state(explicit_opt_in, all_met, ownership_blocked);
    let future_branch =
        derive_future_branch_recommendation(explicit_opt_in, all_met, ownership_blocked);

    TorRuntimePrivateAlphaProcessHandleLifecycleDiagnostics {
        tor_private_alpha_process_handle_lifecycle_enabled:
            DEFAULT_TOR_PRIVATE_ALPHA_PROCESS_HANDLE_LIFECYCLE_ENABLED,
        tor_private_alpha_process_handle_lifecycle_enabled_by_default:
            DEFAULT_TOR_PRIVATE_ALPHA_PROCESS_HANDLE_LIFECYCLE_ENABLED_BY_DEFAULT,
        tor_private_alpha_process_handle_lifecycle_diagnostics_only:
            DEFAULT_TOR_PRIVATE_ALPHA_PROCESS_HANDLE_LIFECYCLE_DIAGNOSTICS_ONLY,
        tor_private_alpha_process_handle_lifecycle_state: if !explicit_opt_in && all_met {
            DEFAULT_TOR_PRIVATE_ALPHA_PROCESS_HANDLE_LIFECYCLE_STATE
        } else {
            state.as_str()
        },
        tor_private_alpha_process_handle_lifecycle_decision:
            DEFAULT_TOR_PRIVATE_ALPHA_PROCESS_HANDLE_LIFECYCLE_DECISION,
        tor_private_alpha_process_handle_lifecycle_requires_explicit_opt_in:
            DEFAULT_TOR_PRIVATE_ALPHA_PROCESS_HANDLE_LIFECYCLE_REQUIRES_EXPLICIT_OPT_IN,
        tor_private_alpha_process_handle_lifecycle_requires_local_process_spawn_opt_in:
            DEFAULT_TOR_PRIVATE_ALPHA_PROCESS_HANDLE_LIFECYCLE_REQUIRES_LOCAL_PROCESS_SPAWN_OPT_IN,
        tor_private_alpha_process_handle_lifecycle_requires_implementation_gate:
            DEFAULT_TOR_PRIVATE_ALPHA_PROCESS_HANDLE_LIFECYCLE_REQUIRES_IMPLEMENTATION_GATE,
        tor_private_alpha_process_handle_lifecycle_requires_process_supervision:
            DEFAULT_TOR_PRIVATE_ALPHA_PROCESS_HANDLE_LIFECYCLE_REQUIRES_PROCESS_SUPERVISION,
        tor_private_alpha_process_handle_lifecycle_requires_future_live_spawn_branch:
            DEFAULT_TOR_PRIVATE_ALPHA_PROCESS_HANDLE_LIFECYCLE_REQUIRES_FUTURE_LIVE_SPAWN_BRANCH,
        tor_private_alpha_process_handle_lifecycle_blocks_process_ownership_by_default:
            ownership_blocked,
        tor_private_alpha_process_handle_lifecycle_real_handle_created:
            DEFAULT_TOR_PRIVATE_ALPHA_PROCESS_HANDLE_LIFECYCLE_REAL_HANDLE_CREATED,
        tor_private_alpha_process_handle_lifecycle_real_handle_exposed:
            DEFAULT_TOR_PRIVATE_ALPHA_PROCESS_HANDLE_LIFECYCLE_REAL_HANDLE_EXPOSED,
        tor_private_alpha_process_handle_lifecycle_restart_path_active:
            DEFAULT_TOR_PRIVATE_ALPHA_PROCESS_HANDLE_LIFECYCLE_RESTART_PATH_ACTIVE,
        tor_private_alpha_process_handle_lifecycle_shutdown_path_active:
            DEFAULT_TOR_PRIVATE_ALPHA_PROCESS_HANDLE_LIFECYCLE_SHUTDOWN_PATH_ACTIVE,
        tor_private_alpha_process_handle_lifecycle_kill_path_active:
            DEFAULT_TOR_PRIVATE_ALPHA_PROCESS_HANDLE_LIFECYCLE_KILL_PATH_ACTIVE,
        tor_private_alpha_process_handle_lifecycle_authorizes_browsing:
            DEFAULT_TOR_PRIVATE_ALPHA_PROCESS_HANDLE_LIFECYCLE_AUTHORIZES_BROWSING,
        tor_private_alpha_process_handle_lifecycle_future_branch_recommendation: if !explicit_opt_in
        {
            DEFAULT_TOR_PRIVATE_ALPHA_PROCESS_HANDLE_LIFECYCLE_FUTURE_BRANCH_RECOMMENDATION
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
        tor_upstream_process_handle_lifecycle_prerequisites_met: all_met,
        tor_private_alpha_process_handle_lifecycle_check_command:
            DEFAULT_TOR_PRIVATE_ALPHA_PROCESS_HANDLE_LIFECYCLE_CHECK_COMMAND,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_env_lock::ClearedTorRuntimeTestEnv;

    #[test]
    fn process_handle_lifecycle_remains_inert_by_default() {
        let _env = ClearedTorRuntimeTestEnv::new();

        let lifecycle =
            TorRuntimePrivateAlphaProcessHandleLifecycleDiagnostics::scaffold_defaults();
        assert!(lifecycle.is_process_handle_lifecycle_inert_by_default());
        assert!(lifecycle.process_handle_lifecycle_blocks_ownership_and_not_ready_for_browsing());
        assert!(!lifecycle.tor_private_alpha_process_handle_lifecycle_enabled_by_default);
        assert!(lifecycle.tor_private_alpha_process_handle_lifecycle_diagnostics_only);
        assert!(lifecycle.tor_private_alpha_process_handle_lifecycle_requires_explicit_opt_in);
        assert!(
            lifecycle
                .tor_private_alpha_process_handle_lifecycle_requires_local_process_spawn_opt_in
        );
        assert!(lifecycle.tor_private_alpha_process_handle_lifecycle_requires_implementation_gate);
        assert!(lifecycle.tor_private_alpha_process_handle_lifecycle_requires_process_supervision);
        assert!(
            lifecycle.tor_private_alpha_process_handle_lifecycle_requires_future_live_spawn_branch
        );
        assert!(
            lifecycle
                .tor_private_alpha_process_handle_lifecycle_blocks_process_ownership_by_default
        );
        assert!(!lifecycle.tor_private_alpha_process_handle_lifecycle_real_handle_created);
        assert!(!lifecycle.tor_private_alpha_process_handle_lifecycle_real_handle_exposed);
        assert!(!lifecycle.tor_private_alpha_process_handle_lifecycle_restart_path_active);
        assert!(!lifecycle.tor_private_alpha_process_handle_lifecycle_shutdown_path_active);
        assert!(!lifecycle.tor_private_alpha_process_handle_lifecycle_kill_path_active);
        assert!(!lifecycle.tor_private_alpha_process_handle_lifecycle_authorizes_browsing);
        assert!(!lifecycle.tor_binary_executed);
        assert!(!lifecycle.tor_process_spawned);
        assert!(!lifecycle.tor_process_id_assigned);
        assert!(!lifecycle.tor_process_stdout_streamed);
        assert!(!lifecycle.tor_process_stderr_streamed);
        assert!(!lifecycle.tor_process_output_parsed);
        assert!(!lifecycle.tor_bootstrap_progress_parsed);
        assert!(!lifecycle.tor_readiness_derived_from_live_process);
        assert!(!lifecycle.tor_control_port_used);
        assert!(!lifecycle.tor_control_port_queried);
        assert!(!lifecycle.tor_socks_port_probed);
        assert!(!lifecycle.cef_proxy_apply_performed);
        assert!(!lifecycle.external_browsing_unlocked);
        assert!(lifecycle.tor_upstream_process_handle_lifecycle_prerequisites_met);
        assert_eq!(
            lifecycle.tor_private_alpha_process_handle_lifecycle_state,
            "process_handle_lifecycle_scaffold_only"
        );
        assert_eq!(
            lifecycle.tor_private_alpha_process_handle_lifecycle_decision,
            "process_handle_lifecycle_scaffold_only"
        );
        assert_eq!(
            lifecycle.tor_private_alpha_process_handle_lifecycle_future_branch_recommendation,
            "manual_validation_required"
        );
        assert_eq!(
            lifecycle.tor_private_alpha_process_handle_lifecycle_check_command,
            "tor-runtime-private-alpha-process-handle-lifecycle-check"
        );

        let handle = placeholder_tor_private_alpha_process_handle_lifecycle_handle();
        assert!(handle.placeholder_only);
        assert_eq!(handle.planned_phase.as_str(), "scaffold_only");
    }

    #[test]
    fn placeholder_evaluators_remain_lifecycle_scaffold_only_without_handle() {
        let lifecycle = TorRuntimePrivateAlphaProcessHandleLifecycleScaffold::evaluate_tor_private_alpha_process_handle_lifecycle_placeholder();
        assert!(!lifecycle.real_handle_created);
        assert!(!lifecycle.real_handle_exposed);
        assert!(lifecycle.ownership_blocked);
        assert!(!lifecycle.process_spawned);
        assert_eq!(
            lifecycle.state.as_str(),
            "process_handle_lifecycle_scaffold_only"
        );

        let prerequisites = TorRuntimePrivateAlphaProcessHandleLifecycleScaffold::evaluate_tor_private_alpha_process_handle_lifecycle_prerequisites_placeholder();
        assert_eq!(prerequisites.decision.as_str(), "explicit_opt_in_required");

        let ci = TorRuntimePrivateAlphaProcessHandleLifecycleScaffold::evaluate_tor_private_alpha_process_handle_lifecycle_ci_inertness_placeholder();
        assert_eq!(ci.state.as_str(), "inert_in_ci");

        let process = TorRuntimePrivateAlphaProcessHandleLifecycleScaffold::evaluate_tor_private_alpha_process_handle_lifecycle_process_placeholder();
        assert!(!process.process_id_assigned);
        assert!(!process.restart_path_active);
        assert!(!process.shutdown_path_active);
        assert!(!process.kill_path_active);

        let unlock = TorRuntimePrivateAlphaProcessHandleLifecycleScaffold::evaluate_tor_private_alpha_process_handle_lifecycle_unlock_placeholder();
        assert!(!unlock.external_browsing_unlocked);
        assert!(!unlock.cef_proxy_apply_performed);
    }

    #[test]
    fn process_handle_lifecycle_remains_blocked_when_opted_in() {
        let _env = ClearedTorRuntimeTestEnv::new();
        std::env::set_var("LTOR_RUN_TOR_RUNTIME_TESTS", "1");

        let lifecycle = plan_tor_runtime_private_alpha_process_handle_lifecycle();
        assert!(lifecycle.tor_upstream_process_handle_lifecycle_prerequisites_met);
        assert!(
            lifecycle
                .tor_private_alpha_process_handle_lifecycle_blocks_process_ownership_by_default
        );
        assert!(!lifecycle.tor_private_alpha_process_handle_lifecycle_real_handle_created);
        assert!(!lifecycle.tor_process_spawned);
        assert!(!lifecycle.tor_binary_executed);
        assert_eq!(
            lifecycle.tor_private_alpha_process_handle_lifecycle_decision,
            "process_handle_lifecycle_scaffold_only"
        );
        assert_eq!(
            lifecycle.tor_private_alpha_process_handle_lifecycle_state,
            "future_live_spawn_branch_required"
        );
        assert_eq!(
            lifecycle.tor_private_alpha_process_handle_lifecycle_future_branch_recommendation,
            "future_live_spawn_requires_explicit_branch"
        );

        std::env::remove_var("LTOR_RUN_TOR_RUNTIME_TESTS");
    }
}
