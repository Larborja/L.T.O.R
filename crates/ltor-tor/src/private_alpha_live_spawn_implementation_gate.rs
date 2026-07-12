//! Tor runtime private-alpha live spawn implementation gate (diagnostics/check-only).
//!
//! Final implementation gate before any later branch introduces real local Tor process
//! spawning. Verifies live-spawn planning and all upstream private-alpha gates without
//! spawning Tor, executing a binary, connecting, observing a live process, parsing output,
//! querying the control port, probing SOCKS, applying CEF proxy settings, or unlocking browsing.

use ltor_core::{
    DEFAULT_CEF_PROXY_APPLY_PERFORMED, DEFAULT_CLEARNET_FALLBACK_ALLOWED,
    DEFAULT_PROXY_BYPASS_ALLOWED, DEFAULT_TOR_BINARY_EXECUTED,
    DEFAULT_TOR_BOOTSTRAP_PROGRESS_PARSED, DEFAULT_TOR_CONTROL_PORT_QUERIED,
    DEFAULT_TOR_CONTROL_PORT_USED, DEFAULT_TOR_DNS_LEAK_TEST_PERFORMED,
    DEFAULT_TOR_LAUNCH_NETWORK_VALIDATION_PERFORMED, DEFAULT_TOR_LAUNCH_UNLOCKS_EXTERNAL_BROWSING,
    DEFAULT_TOR_MANUAL_LAUNCH_DNS_LEAK_WARNING_PRESENT,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_IMPLEMENTATION_GATE_AUTHORIZES_LIVE_SPAWN,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_IMPLEMENTATION_GATE_BLOCKS_SPAWN_BY_DEFAULT,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_IMPLEMENTATION_GATE_CHECK_COMMAND,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_IMPLEMENTATION_GATE_DECISION,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_IMPLEMENTATION_GATE_DIAGNOSTICS_ONLY,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_IMPLEMENTATION_GATE_ENABLED,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_IMPLEMENTATION_GATE_ENABLED_BY_DEFAULT,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_IMPLEMENTATION_GATE_LIVE_CODE_ADDED,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_IMPLEMENTATION_GATE_READINESS_REMAINS_NOT_LIVE,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_IMPLEMENTATION_GATE_REQUIRES_ACTUAL_OPT_IN_SCAFFOLD,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_IMPLEMENTATION_GATE_REQUIRES_BINARY_DETECTION,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_IMPLEMENTATION_GATE_REQUIRES_DRY_RUN,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_IMPLEMENTATION_GATE_REQUIRES_EXECUTION_GATE,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_IMPLEMENTATION_GATE_REQUIRES_EXPLICIT_OPT_IN,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_IMPLEMENTATION_GATE_REQUIRES_FINAL_MANUAL_REVIEW,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_IMPLEMENTATION_GATE_REQUIRES_LAUNCH_COMMAND,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_IMPLEMENTATION_GATE_REQUIRES_LIVE_CODE_REVIEW,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_IMPLEMENTATION_GATE_REQUIRES_LIVE_GUARD_REVIEW,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_IMPLEMENTATION_GATE_REQUIRES_LIVE_SPAWN_PLANNING,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_IMPLEMENTATION_GATE_REQUIRES_MANUAL_COMMAND,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_IMPLEMENTATION_GATE_REQUIRES_MANUAL_VALIDATION,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_IMPLEMENTATION_GATE_REQUIRES_PREFLIGHT_CHECKS,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_IMPLEMENTATION_GATE_REQUIRES_PROCESS_SUPERVISION,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_IMPLEMENTATION_GATE_STATE,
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
    plan_tor_runtime_private_alpha_live_spawn_planning, tor_runtime_tests_enabled,
    TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorRuntimePrivateAlphaLiveSpawnImplementationGateState {
    ImplementationGateOnly,
    ManualValidationRequired,
    FutureLiveSpawnRequiresExplicitBranch,
    SpawnBlockedByImplementationGate,
    InertInCi,
    NotReadyForLiveSpawn,
    Unknown,
}

impl TorRuntimePrivateAlphaLiveSpawnImplementationGateState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::ImplementationGateOnly => "implementation_gate_only",
            Self::ManualValidationRequired => "manual_validation_required",
            Self::FutureLiveSpawnRequiresExplicitBranch => {
                "future_live_spawn_requires_explicit_branch"
            }
            Self::SpawnBlockedByImplementationGate => "spawn_blocked_by_implementation_gate",
            Self::InertInCi => "inert_in_ci",
            Self::NotReadyForLiveSpawn => "not_ready_for_live_spawn",
            Self::Unknown => "unknown",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorRuntimePrivateAlphaLiveSpawnImplementationGateDecision {
    Deny,
    Block,
    ImplementationGateOnly,
    ManualValidationRequired,
    FutureLiveSpawnRequiresExplicitBranch,
    NotReadyForLiveSpawn,
}

impl TorRuntimePrivateAlphaLiveSpawnImplementationGateDecision {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Deny => "deny",
            Self::Block => "block",
            Self::ImplementationGateOnly => "implementation_gate_only",
            Self::ManualValidationRequired => "manual_validation_required",
            Self::FutureLiveSpawnRequiresExplicitBranch => {
                "future_live_spawn_requires_explicit_branch"
            }
            Self::NotReadyForLiveSpawn => "not_ready_for_live_spawn",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorRuntimePrivateAlphaLiveSpawnImplementationGatePlaceholderResult {
    pub state: TorRuntimePrivateAlphaLiveSpawnImplementationGateState,
    pub decision: TorRuntimePrivateAlphaLiveSpawnImplementationGateDecision,
    pub future_branch_recommendation: TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation,
    pub reason_code: &'static str,
    pub user_safe_message: &'static str,
    pub placeholder_only: bool,
    pub raw_path_exposed: bool,
    pub live_capability_reachable: bool,
    pub authorizes_live_spawn: bool,
    pub live_code_added: bool,
    pub implementation_gate_blocks_spawn: bool,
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
pub struct TorRuntimePrivateAlphaLiveSpawnImplementationGateDiagnostics {
    pub tor_private_alpha_live_spawn_implementation_gate_enabled: bool,
    pub tor_private_alpha_live_spawn_implementation_gate_diagnostics_only: bool,
    pub tor_private_alpha_live_spawn_implementation_gate_enabled_by_default: bool,
    pub tor_private_alpha_live_spawn_implementation_gate_state: &'static str,
    pub tor_private_alpha_live_spawn_implementation_gate_decision: &'static str,
    pub tor_private_alpha_live_spawn_implementation_gate_requires_manual_validation: bool,
    pub tor_private_alpha_live_spawn_implementation_gate_requires_explicit_opt_in: bool,
    pub tor_private_alpha_live_spawn_implementation_gate_requires_live_spawn_planning: bool,
    pub tor_private_alpha_live_spawn_implementation_gate_requires_live_code_review: bool,
    pub tor_private_alpha_live_spawn_implementation_gate_requires_actual_opt_in_scaffold: bool,
    pub tor_private_alpha_live_spawn_implementation_gate_requires_final_manual_review: bool,
    pub tor_private_alpha_live_spawn_implementation_gate_requires_live_guard_review: bool,
    pub tor_private_alpha_live_spawn_implementation_gate_requires_preflight_checks: bool,
    pub tor_private_alpha_live_spawn_implementation_gate_requires_manual_command: bool,
    pub tor_private_alpha_live_spawn_implementation_gate_requires_dry_run: bool,
    pub tor_private_alpha_live_spawn_implementation_gate_requires_execution_gate: bool,
    pub tor_private_alpha_live_spawn_implementation_gate_requires_binary_detection: bool,
    pub tor_private_alpha_live_spawn_implementation_gate_requires_launch_command: bool,
    pub tor_private_alpha_live_spawn_implementation_gate_requires_process_supervision: bool,
    pub tor_private_alpha_live_spawn_implementation_gate_readiness_remains_not_live: bool,
    pub tor_private_alpha_live_spawn_implementation_gate_authorizes_live_spawn: bool,
    pub tor_private_alpha_live_spawn_implementation_gate_blocks_spawn_by_default: bool,
    pub tor_private_alpha_live_spawn_implementation_gate_live_code_added: bool,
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
    pub tor_upstream_live_spawn_implementation_gate_prerequisites_checked: bool,
    pub tor_private_alpha_live_spawn_implementation_gate_check_command: &'static str,
}

impl TorRuntimePrivateAlphaLiveSpawnImplementationGateDiagnostics {
    pub fn scaffold_defaults() -> Self {
        plan_tor_runtime_private_alpha_live_spawn_implementation_gate()
    }

    pub fn is_live_spawn_implementation_gate_inert_by_default(&self) -> bool {
        self.tor_private_alpha_live_spawn_implementation_gate_enabled
            && !self.tor_private_alpha_live_spawn_implementation_gate_enabled_by_default
            && self.tor_private_alpha_live_spawn_implementation_gate_diagnostics_only
            && self.tor_private_alpha_live_spawn_implementation_gate_requires_manual_validation
            && self.tor_private_alpha_live_spawn_implementation_gate_requires_explicit_opt_in
            && self.tor_private_alpha_live_spawn_implementation_gate_requires_live_spawn_planning
            && self.tor_private_alpha_live_spawn_implementation_gate_requires_live_code_review
            && self.tor_private_alpha_live_spawn_implementation_gate_requires_actual_opt_in_scaffold
            && self.tor_private_alpha_live_spawn_implementation_gate_requires_final_manual_review
            && self.tor_private_alpha_live_spawn_implementation_gate_requires_live_guard_review
            && self.tor_private_alpha_live_spawn_implementation_gate_requires_preflight_checks
            && self.tor_private_alpha_live_spawn_implementation_gate_requires_manual_command
            && self.tor_private_alpha_live_spawn_implementation_gate_requires_dry_run
            && self.tor_private_alpha_live_spawn_implementation_gate_requires_execution_gate
            && self.tor_private_alpha_live_spawn_implementation_gate_requires_binary_detection
            && self.tor_private_alpha_live_spawn_implementation_gate_requires_launch_command
            && self.tor_private_alpha_live_spawn_implementation_gate_requires_process_supervision
            && self.tor_private_alpha_live_spawn_implementation_gate_readiness_remains_not_live
            && self.tor_private_alpha_live_spawn_implementation_gate_blocks_spawn_by_default
            && !self.tor_private_alpha_live_spawn_implementation_gate_authorizes_live_spawn
            && !self.tor_private_alpha_live_spawn_implementation_gate_live_code_added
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
            && self.tor_upstream_live_spawn_implementation_gate_prerequisites_checked
    }

    pub fn live_spawn_implementation_gate_blocks_spawn_and_not_ready_for_live(&self) -> bool {
        self.tor_upstream_live_spawn_implementation_gate_prerequisites_checked
            && self.tor_private_alpha_live_spawn_implementation_gate_blocks_spawn_by_default
            && !self.tor_private_alpha_live_spawn_implementation_gate_authorizes_live_spawn
            && !self.tor_private_alpha_live_spawn_implementation_gate_live_code_added
            && self.tor_private_alpha_local_spawn_live_guard_blocks_spawn_by_default
            && self.tor_private_alpha_local_spawn_manual_command_blocked_by_default
            && !self.tor_private_alpha_local_spawn_live_capability_reachable_by_default
            && !self.tor_binary_executed
            && !self.tor_process_spawned
            && (self.tor_private_alpha_live_spawn_implementation_gate_decision
                == "not_ready_for_live_spawn"
                || self.tor_private_alpha_live_spawn_implementation_gate_decision
                    == "manual_validation_required"
                || self.tor_private_alpha_live_spawn_implementation_gate_decision
                    == "implementation_gate_only"
                || self.tor_private_alpha_live_spawn_implementation_gate_decision
                    == "future_live_spawn_requires_explicit_branch")
    }
}

pub struct TorRuntimePrivateAlphaLiveSpawnImplementationGateScaffold;

impl TorRuntimePrivateAlphaLiveSpawnImplementationGateScaffold {
    pub fn evaluate_tor_private_alpha_live_spawn_implementation_gate_placeholder(
    ) -> TorRuntimePrivateAlphaLiveSpawnImplementationGatePlaceholderResult {
        implementation_gate_only_result(
            TorRuntimePrivateAlphaLiveSpawnImplementationGateState::ImplementationGateOnly,
            TorRuntimePrivateAlphaLiveSpawnImplementationGateDecision::ImplementationGateOnly,
            TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::ManualValidationRequired,
            "tor_private_alpha_live_spawn_implementation_gate_only",
            "Private-alpha live spawn implementation gate is diagnostics-only and disabled by default.",
        )
    }

    pub fn evaluate_tor_private_alpha_live_spawn_implementation_gate_prerequisites_placeholder(
    ) -> TorRuntimePrivateAlphaLiveSpawnImplementationGatePlaceholderResult {
        implementation_gate_only_result(
            TorRuntimePrivateAlphaLiveSpawnImplementationGateState::ManualValidationRequired,
            TorRuntimePrivateAlphaLiveSpawnImplementationGateDecision::ManualValidationRequired,
            TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::ManualValidationRequired,
            "tor_private_alpha_live_spawn_implementation_gate_prerequisites_checked",
            "Implementation gate confirms live spawn planning and upstream prerequisites; spawn remains blocked.",
        )
    }

    pub fn evaluate_tor_private_alpha_live_spawn_implementation_gate_ci_inertness_placeholder(
    ) -> TorRuntimePrivateAlphaLiveSpawnImplementationGatePlaceholderResult {
        implementation_gate_only_result(
            TorRuntimePrivateAlphaLiveSpawnImplementationGateState::InertInCi,
            TorRuntimePrivateAlphaLiveSpawnImplementationGateDecision::Deny,
            TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::Blocked,
            "tor_private_alpha_live_spawn_implementation_gate_inert_in_ci",
            "Live spawn implementation gate remains inert in CI and default runtime.",
        )
    }

    pub fn evaluate_tor_private_alpha_live_spawn_implementation_gate_process_placeholder(
    ) -> TorRuntimePrivateAlphaLiveSpawnImplementationGatePlaceholderResult {
        implementation_gate_only_result(
            TorRuntimePrivateAlphaLiveSpawnImplementationGateState::SpawnBlockedByImplementationGate,
            TorRuntimePrivateAlphaLiveSpawnImplementationGateDecision::NotReadyForLiveSpawn,
            TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::NotReadyForLiveSpawn,
            "tor_private_alpha_live_spawn_implementation_gate_process_denied",
            "Tor process is not spawned by the live spawn implementation gate checkpoint.",
        )
    }

    pub fn evaluate_tor_private_alpha_live_spawn_implementation_gate_unlock_placeholder(
    ) -> TorRuntimePrivateAlphaLiveSpawnImplementationGatePlaceholderResult {
        implementation_gate_only_result(
            TorRuntimePrivateAlphaLiveSpawnImplementationGateState::SpawnBlockedByImplementationGate,
            TorRuntimePrivateAlphaLiveSpawnImplementationGateDecision::Deny,
            TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::Blocked,
            "tor_private_alpha_live_spawn_implementation_gate_unlock_denied",
            "Live spawn implementation gate does not unlock CEF proxy apply or external browsing.",
        )
    }
}

fn implementation_gate_only_result(
    state: TorRuntimePrivateAlphaLiveSpawnImplementationGateState,
    decision: TorRuntimePrivateAlphaLiveSpawnImplementationGateDecision,
    future_branch_recommendation: TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation,
    reason_code: &'static str,
    user_safe_message: &'static str,
) -> TorRuntimePrivateAlphaLiveSpawnImplementationGatePlaceholderResult {
    TorRuntimePrivateAlphaLiveSpawnImplementationGatePlaceholderResult {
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
        implementation_gate_blocks_spawn: true,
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

fn derive_implementation_gate_state(
    explicit_opt_in: bool,
    all_checked: bool,
    implementation_gate_blocks: bool,
    live_guard_blocks: bool,
    command_blocked: bool,
) -> TorRuntimePrivateAlphaLiveSpawnImplementationGateState {
    if !all_checked {
        return TorRuntimePrivateAlphaLiveSpawnImplementationGateState::NotReadyForLiveSpawn;
    }
    if !explicit_opt_in {
        return TorRuntimePrivateAlphaLiveSpawnImplementationGateState::ImplementationGateOnly;
    }
    if implementation_gate_blocks || live_guard_blocks || command_blocked {
        return TorRuntimePrivateAlphaLiveSpawnImplementationGateState::SpawnBlockedByImplementationGate;
    }
    TorRuntimePrivateAlphaLiveSpawnImplementationGateState::NotReadyForLiveSpawn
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

/// Plans private-alpha live spawn implementation gate labels without spawning Tor.
pub fn plan_tor_runtime_private_alpha_live_spawn_implementation_gate(
) -> TorRuntimePrivateAlphaLiveSpawnImplementationGateDiagnostics {
    let planning = plan_tor_runtime_private_alpha_live_spawn_planning();

    let live_spawn_planning_checked = planning
        .tor_upstream_live_spawn_planning_prerequisites_checked
        && DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_IMPLEMENTATION_GATE_REQUIRES_LIVE_SPAWN_PLANNING;
    let live_code_review_checked = planning
        .tor_private_alpha_live_spawn_planning_live_code_review_checked
        && DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_IMPLEMENTATION_GATE_REQUIRES_LIVE_CODE_REVIEW;
    let actual_opt_in_scaffold_checked = planning
        .tor_private_alpha_live_spawn_planning_actual_opt_in_scaffold_checked
        && DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_IMPLEMENTATION_GATE_REQUIRES_ACTUAL_OPT_IN_SCAFFOLD;
    let final_manual_review_checked = planning
        .tor_private_alpha_live_spawn_planning_final_manual_review_checked
        && DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_IMPLEMENTATION_GATE_REQUIRES_FINAL_MANUAL_REVIEW;
    let live_guard_checked = planning.tor_private_alpha_live_spawn_planning_live_guard_checked
        && DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_IMPLEMENTATION_GATE_REQUIRES_LIVE_GUARD_REVIEW;
    let preflight_checked = planning.tor_private_alpha_live_spawn_planning_preflight_checked
        && DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_IMPLEMENTATION_GATE_REQUIRES_PREFLIGHT_CHECKS;
    let manual_command_checked = planning
        .tor_private_alpha_live_spawn_planning_manual_command_checked
        && DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_IMPLEMENTATION_GATE_REQUIRES_MANUAL_COMMAND;
    let dry_run_checked = planning.tor_private_alpha_live_spawn_planning_dry_run_checked
        && DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_IMPLEMENTATION_GATE_REQUIRES_DRY_RUN;
    let execution_gate_checked = planning
        .tor_private_alpha_live_spawn_planning_execution_gate_checked
        && DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_IMPLEMENTATION_GATE_REQUIRES_EXECUTION_GATE;
    let binary_checked = planning.tor_private_alpha_live_spawn_planning_binary_detection_checked
        && DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_IMPLEMENTATION_GATE_REQUIRES_BINARY_DETECTION;
    let launch_checked = planning.tor_private_alpha_live_spawn_planning_launch_command_checked
        && DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_IMPLEMENTATION_GATE_REQUIRES_LAUNCH_COMMAND;
    let supervision_checked = planning
        .tor_private_alpha_live_spawn_planning_process_supervision_checked
        && DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_IMPLEMENTATION_GATE_REQUIRES_PROCESS_SUPERVISION;

    let all_checked = live_spawn_planning_checked
        && live_code_review_checked
        && actual_opt_in_scaffold_checked
        && final_manual_review_checked
        && live_guard_checked
        && preflight_checked
        && manual_command_checked
        && dry_run_checked
        && execution_gate_checked
        && binary_checked
        && launch_checked
        && supervision_checked;

    let explicit_opt_in = tor_runtime_tests_enabled();
    let implementation_gate_blocks =
        DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_IMPLEMENTATION_GATE_BLOCKS_SPAWN_BY_DEFAULT;
    let live_guard_blocks =
        DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_LIVE_GUARD_BLOCKS_SPAWN_BY_DEFAULT;
    let command_blocked = planning.tor_private_alpha_local_spawn_manual_command_blocked_by_default;
    let state = derive_implementation_gate_state(
        explicit_opt_in,
        all_checked,
        implementation_gate_blocks,
        live_guard_blocks,
        command_blocked,
    );
    let future_branch = derive_future_branch_recommendation(
        explicit_opt_in,
        all_checked,
        live_guard_blocks,
        command_blocked,
    );

    TorRuntimePrivateAlphaLiveSpawnImplementationGateDiagnostics {
        tor_private_alpha_live_spawn_implementation_gate_enabled:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_IMPLEMENTATION_GATE_ENABLED,
        tor_private_alpha_live_spawn_implementation_gate_diagnostics_only:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_IMPLEMENTATION_GATE_DIAGNOSTICS_ONLY,
        tor_private_alpha_live_spawn_implementation_gate_enabled_by_default:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_IMPLEMENTATION_GATE_ENABLED_BY_DEFAULT,
        tor_private_alpha_live_spawn_implementation_gate_state: if !explicit_opt_in && all_checked {
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_IMPLEMENTATION_GATE_STATE
        } else {
            state.as_str()
        },
        tor_private_alpha_live_spawn_implementation_gate_decision:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_IMPLEMENTATION_GATE_DECISION,
        tor_private_alpha_live_spawn_implementation_gate_requires_manual_validation:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_IMPLEMENTATION_GATE_REQUIRES_MANUAL_VALIDATION,
        tor_private_alpha_live_spawn_implementation_gate_requires_explicit_opt_in:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_IMPLEMENTATION_GATE_REQUIRES_EXPLICIT_OPT_IN,
        tor_private_alpha_live_spawn_implementation_gate_requires_live_spawn_planning:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_IMPLEMENTATION_GATE_REQUIRES_LIVE_SPAWN_PLANNING,
        tor_private_alpha_live_spawn_implementation_gate_requires_live_code_review:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_IMPLEMENTATION_GATE_REQUIRES_LIVE_CODE_REVIEW,
        tor_private_alpha_live_spawn_implementation_gate_requires_actual_opt_in_scaffold:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_IMPLEMENTATION_GATE_REQUIRES_ACTUAL_OPT_IN_SCAFFOLD,
        tor_private_alpha_live_spawn_implementation_gate_requires_final_manual_review:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_IMPLEMENTATION_GATE_REQUIRES_FINAL_MANUAL_REVIEW,
        tor_private_alpha_live_spawn_implementation_gate_requires_live_guard_review:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_IMPLEMENTATION_GATE_REQUIRES_LIVE_GUARD_REVIEW,
        tor_private_alpha_live_spawn_implementation_gate_requires_preflight_checks:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_IMPLEMENTATION_GATE_REQUIRES_PREFLIGHT_CHECKS,
        tor_private_alpha_live_spawn_implementation_gate_requires_manual_command:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_IMPLEMENTATION_GATE_REQUIRES_MANUAL_COMMAND,
        tor_private_alpha_live_spawn_implementation_gate_requires_dry_run:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_IMPLEMENTATION_GATE_REQUIRES_DRY_RUN,
        tor_private_alpha_live_spawn_implementation_gate_requires_execution_gate:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_IMPLEMENTATION_GATE_REQUIRES_EXECUTION_GATE,
        tor_private_alpha_live_spawn_implementation_gate_requires_binary_detection:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_IMPLEMENTATION_GATE_REQUIRES_BINARY_DETECTION,
        tor_private_alpha_live_spawn_implementation_gate_requires_launch_command:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_IMPLEMENTATION_GATE_REQUIRES_LAUNCH_COMMAND,
        tor_private_alpha_live_spawn_implementation_gate_requires_process_supervision:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_IMPLEMENTATION_GATE_REQUIRES_PROCESS_SUPERVISION,
        tor_private_alpha_live_spawn_implementation_gate_readiness_remains_not_live:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_IMPLEMENTATION_GATE_READINESS_REMAINS_NOT_LIVE,
        tor_private_alpha_live_spawn_implementation_gate_authorizes_live_spawn:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_IMPLEMENTATION_GATE_AUTHORIZES_LIVE_SPAWN,
        tor_private_alpha_live_spawn_implementation_gate_blocks_spawn_by_default:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_IMPLEMENTATION_GATE_BLOCKS_SPAWN_BY_DEFAULT,
        tor_private_alpha_live_spawn_implementation_gate_live_code_added:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_IMPLEMENTATION_GATE_LIVE_CODE_ADDED,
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
        tor_upstream_live_spawn_implementation_gate_prerequisites_checked: all_checked,
        tor_private_alpha_live_spawn_implementation_gate_check_command:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_IMPLEMENTATION_GATE_CHECK_COMMAND,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_env_lock::ClearedTorRuntimeTestEnv;

    #[test]
    fn private_alpha_live_spawn_implementation_gate_remains_inert_by_default() {
        let _env = ClearedTorRuntimeTestEnv::new();

        let gate =
            TorRuntimePrivateAlphaLiveSpawnImplementationGateDiagnostics::scaffold_defaults();
        assert!(gate.is_live_spawn_implementation_gate_inert_by_default());
        assert!(gate.live_spawn_implementation_gate_blocks_spawn_and_not_ready_for_live());
        assert!(!gate.tor_private_alpha_live_spawn_implementation_gate_enabled_by_default);
        assert!(gate.tor_private_alpha_live_spawn_implementation_gate_diagnostics_only);
        assert!(gate.tor_private_alpha_live_spawn_implementation_gate_requires_manual_validation);
        assert!(gate.tor_private_alpha_live_spawn_implementation_gate_requires_explicit_opt_in);
        assert!(gate.tor_private_alpha_live_spawn_implementation_gate_requires_live_spawn_planning);
        assert!(gate.tor_private_alpha_live_spawn_implementation_gate_requires_live_code_review);
        assert!(
            gate.tor_private_alpha_live_spawn_implementation_gate_requires_actual_opt_in_scaffold
        );
        assert!(gate.tor_private_alpha_live_spawn_implementation_gate_requires_final_manual_review);
        assert!(gate.tor_private_alpha_live_spawn_implementation_gate_requires_live_guard_review);
        assert!(gate.tor_private_alpha_live_spawn_implementation_gate_requires_preflight_checks);
        assert!(gate.tor_private_alpha_live_spawn_implementation_gate_requires_manual_command);
        assert!(gate.tor_private_alpha_live_spawn_implementation_gate_requires_dry_run);
        assert!(gate.tor_private_alpha_live_spawn_implementation_gate_requires_execution_gate);
        assert!(gate.tor_private_alpha_live_spawn_implementation_gate_requires_binary_detection);
        assert!(gate.tor_private_alpha_live_spawn_implementation_gate_requires_launch_command);
        assert!(gate.tor_private_alpha_live_spawn_implementation_gate_requires_process_supervision);
        assert!(gate.tor_private_alpha_live_spawn_implementation_gate_readiness_remains_not_live);
        assert!(gate.tor_private_alpha_live_spawn_implementation_gate_blocks_spawn_by_default);
        assert!(!gate.tor_private_alpha_live_spawn_implementation_gate_authorizes_live_spawn);
        assert!(!gate.tor_private_alpha_live_spawn_implementation_gate_live_code_added);
        assert!(gate.tor_private_alpha_local_spawn_live_guard_blocks_spawn_by_default);
        assert!(gate.tor_private_alpha_local_spawn_manual_command_blocked_by_default);
        assert!(!gate.tor_private_alpha_local_spawn_raw_path_exposed);
        assert!(!gate.tor_private_alpha_local_spawn_live_capability_reachable_by_default);
        assert!(!gate.tor_binary_executed);
        assert!(!gate.tor_process_spawned);
        assert!(!gate.tor_process_id_assigned);
        assert!(!gate.tor_process_stdout_streamed);
        assert!(!gate.tor_process_stderr_streamed);
        assert!(!gate.tor_process_output_parsed);
        assert!(!gate.tor_bootstrap_progress_parsed);
        assert!(!gate.tor_readiness_derived_from_live_process);
        assert!(!gate.tor_control_port_used);
        assert!(!gate.tor_control_port_queried);
        assert!(!gate.tor_socks_port_probed);
        assert!(!gate.cef_proxy_apply_performed);
        assert!(!gate.external_browsing_unlocked);
        assert!(gate.tor_upstream_live_spawn_implementation_gate_prerequisites_checked);
        assert_eq!(
            gate.tor_private_alpha_live_spawn_implementation_gate_state,
            "implementation_gate_only"
        );
        assert_eq!(
            gate.tor_private_alpha_live_spawn_implementation_gate_decision,
            "implementation_gate_only"
        );
        assert_eq!(
            gate.tor_private_alpha_local_spawn_future_branch_recommendation,
            "manual_validation_required"
        );
        assert_eq!(
            gate.tor_private_alpha_live_spawn_implementation_gate_check_command,
            "tor-runtime-private-alpha-live-spawn-implementation-gate-check"
        );
    }

    #[test]
    fn placeholder_evaluators_remain_implementation_gate_only_without_spawn() {
        let gate = TorRuntimePrivateAlphaLiveSpawnImplementationGateScaffold::evaluate_tor_private_alpha_live_spawn_implementation_gate_placeholder();
        assert!(!gate.raw_path_exposed);
        assert!(!gate.live_capability_reachable);
        assert!(!gate.authorizes_live_spawn);
        assert!(!gate.live_code_added);
        assert!(!gate.spawn_allowed);
        assert!(gate.implementation_gate_blocks_spawn);
        assert!(gate.live_guard_blocks_spawn);
        assert_eq!(gate.state.as_str(), "implementation_gate_only");

        let prerequisites = TorRuntimePrivateAlphaLiveSpawnImplementationGateScaffold::evaluate_tor_private_alpha_live_spawn_implementation_gate_prerequisites_placeholder();
        assert!(!prerequisites.process_spawned);
        assert_eq!(
            prerequisites.decision.as_str(),
            "manual_validation_required"
        );

        let ci = TorRuntimePrivateAlphaLiveSpawnImplementationGateScaffold::evaluate_tor_private_alpha_live_spawn_implementation_gate_ci_inertness_placeholder();
        assert!(!ci.binary_executed);
        assert_eq!(ci.state.as_str(), "inert_in_ci");

        let process = TorRuntimePrivateAlphaLiveSpawnImplementationGateScaffold::evaluate_tor_private_alpha_live_spawn_implementation_gate_process_placeholder();
        assert!(!process.process_id_assigned);
        assert_eq!(process.decision.as_str(), "not_ready_for_live_spawn");

        let unlock = TorRuntimePrivateAlphaLiveSpawnImplementationGateScaffold::evaluate_tor_private_alpha_live_spawn_implementation_gate_unlock_placeholder();
        assert!(!unlock.external_browsing_unlocked);
        assert!(!unlock.cef_proxy_apply_performed);
    }

    #[test]
    fn live_spawn_implementation_gate_remains_blocked_when_opted_in() {
        let _env = ClearedTorRuntimeTestEnv::new();
        std::env::set_var("LTOR_RUN_TOR_RUNTIME_TESTS", "1");

        let gate = plan_tor_runtime_private_alpha_live_spawn_implementation_gate();
        assert!(gate.tor_upstream_live_spawn_implementation_gate_prerequisites_checked);
        assert!(gate.tor_private_alpha_live_spawn_implementation_gate_blocks_spawn_by_default);
        assert!(!gate.tor_private_alpha_live_spawn_implementation_gate_authorizes_live_spawn);
        assert!(!gate.tor_private_alpha_live_spawn_implementation_gate_live_code_added);
        assert!(gate.tor_private_alpha_local_spawn_live_guard_blocks_spawn_by_default);
        assert!(gate.tor_private_alpha_local_spawn_manual_command_blocked_by_default);
        assert!(!gate.tor_private_alpha_local_spawn_live_capability_reachable_by_default);
        assert!(!gate.tor_process_spawned);
        assert!(!gate.tor_binary_executed);
        assert_eq!(
            gate.tor_private_alpha_live_spawn_implementation_gate_decision,
            "implementation_gate_only"
        );
        assert_eq!(
            gate.tor_private_alpha_live_spawn_implementation_gate_state,
            "spawn_blocked_by_implementation_gate"
        );
        assert_eq!(
            gate.tor_private_alpha_local_spawn_future_branch_recommendation,
            "future_live_spawn_requires_explicit_branch"
        );

        std::env::remove_var("LTOR_RUN_TOR_RUNTIME_TESTS");
    }
}
