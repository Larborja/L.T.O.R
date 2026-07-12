//! Tor runtime private-alpha local process spawn opt-in scaffold.
//!
//! First guarded local Tor process spawn boundary. Defines structural spawn opt-in without
//! spawning Tor, executing a binary, connecting, observing a live process, parsing output,
//! querying the control port, probing SOCKS, applying CEF proxy settings, or unlocking browsing
//! in CI/default runtime.

use ltor_core::{
    DEFAULT_CEF_PROXY_APPLY_PERFORMED, DEFAULT_CLEARNET_FALLBACK_ALLOWED,
    DEFAULT_PROXY_BYPASS_ALLOWED, DEFAULT_TOR_BINARY_EXECUTED,
    DEFAULT_TOR_BOOTSTRAP_PROGRESS_PARSED, DEFAULT_TOR_CONTROL_PORT_QUERIED,
    DEFAULT_TOR_CONTROL_PORT_USED, DEFAULT_TOR_DNS_LEAK_TEST_PERFORMED,
    DEFAULT_TOR_LAUNCH_NETWORK_VALIDATION_PERFORMED, DEFAULT_TOR_LAUNCH_UNLOCKS_EXTERNAL_BROWSING,
    DEFAULT_TOR_MANUAL_LAUNCH_DNS_LEAK_WARNING_PRESENT,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_PROCESS_SPAWN_OPT_IN_AUTHORIZES_BROWSING,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_PROCESS_SPAWN_OPT_IN_BLOCKED_BY_DEFAULT,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_PROCESS_SPAWN_OPT_IN_CHECK_COMMAND,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_PROCESS_SPAWN_OPT_IN_DECISION,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_PROCESS_SPAWN_OPT_IN_ENABLED,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_PROCESS_SPAWN_OPT_IN_ENABLED_BY_DEFAULT,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_PROCESS_SPAWN_OPT_IN_LIVE_PATH_EXERCISED_IN_CI,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_PROCESS_SPAWN_OPT_IN_LIVE_PATH_REACHABLE_BY_DEFAULT,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_PROCESS_SPAWN_OPT_IN_REQUIRES_BINARY_DETECTION,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_PROCESS_SPAWN_OPT_IN_REQUIRES_EXPLICIT_OPT_IN,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_PROCESS_SPAWN_OPT_IN_REQUIRES_IMPLEMENTATION_GATE,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_PROCESS_SPAWN_OPT_IN_REQUIRES_LAUNCH_COMMAND,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_PROCESS_SPAWN_OPT_IN_REQUIRES_LIVE_SPAWN_PLANNING,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_PROCESS_SPAWN_OPT_IN_REQUIRES_PROCESS_SUPERVISION,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_PROCESS_SPAWN_OPT_IN_SPAWN_FUNCTION_ADDED,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_PROCESS_SPAWN_OPT_IN_SPAWN_FUNCTION_CALLED_IN_CI,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_PROCESS_SPAWN_OPT_IN_SPAWN_FUNCTION_CALLED_IN_DEFAULT,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_PROCESS_SPAWN_OPT_IN_STATE,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_RAW_PATH_EXPOSED, DEFAULT_TOR_PROCESS_ID_ASSIGNED,
    DEFAULT_TOR_PROCESS_OUTPUT_PARSED, DEFAULT_TOR_PROCESS_SPAWNED,
    DEFAULT_TOR_PROCESS_STDERR_STREAMED, DEFAULT_TOR_PROCESS_STDOUT_STREAMED,
    DEFAULT_TOR_READINESS_DERIVED_FROM_LIVE_PROCESS, DEFAULT_TOR_SOCKS_PORT_PROBED,
};

use crate::{
    plan_tor_runtime_private_alpha_live_spawn_implementation_gate, tor_runtime_tests_enabled,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorRuntimePrivateAlphaLocalProcessSpawnOptInState {
    LocalProcessSpawnOptInScaffoldOnly,
    ExplicitOptInRequired,
    SpawnBlockedByDefault,
    ImplementationGateRequired,
    InertInCi,
    NotReadyForBrowsing,
    Unknown,
}

impl TorRuntimePrivateAlphaLocalProcessSpawnOptInState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::LocalProcessSpawnOptInScaffoldOnly => "local_process_spawn_opt_in_scaffold_only",
            Self::ExplicitOptInRequired => "explicit_opt_in_required",
            Self::SpawnBlockedByDefault => "spawn_blocked_by_default",
            Self::ImplementationGateRequired => "implementation_gate_required",
            Self::InertInCi => "inert_in_ci",
            Self::NotReadyForBrowsing => "not_ready_for_browsing",
            Self::Unknown => "unknown",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorRuntimePrivateAlphaLocalProcessSpawnOptInDecision {
    Deny,
    Block,
    LocalProcessSpawnOptInScaffoldOnly,
    ExplicitOptInRequired,
    ImplementationGateRequired,
    NotReadyForBrowsing,
}

impl TorRuntimePrivateAlphaLocalProcessSpawnOptInDecision {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Deny => "deny",
            Self::Block => "block",
            Self::LocalProcessSpawnOptInScaffoldOnly => "local_process_spawn_opt_in_scaffold_only",
            Self::ExplicitOptInRequired => "explicit_opt_in_required",
            Self::ImplementationGateRequired => "implementation_gate_required",
            Self::NotReadyForBrowsing => "not_ready_for_browsing",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorRuntimePrivateAlphaLocalProcessSpawnOptInPlaceholderResult {
    pub state: TorRuntimePrivateAlphaLocalProcessSpawnOptInState,
    pub decision: TorRuntimePrivateAlphaLocalProcessSpawnOptInDecision,
    pub reason_code: &'static str,
    pub user_safe_message: &'static str,
    pub placeholder_only: bool,
    pub raw_path_exposed: bool,
    pub live_path_reachable: bool,
    pub live_path_exercised: bool,
    pub spawn_blocked: bool,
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
    pub spawn_allowed: bool,
    pub external_browsing_unlocked: bool,
    pub cef_proxy_apply_performed: bool,
    pub network_validation_performed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorRuntimePrivateAlphaLocalProcessSpawnOptInDiagnostics {
    pub tor_private_alpha_local_process_spawn_opt_in_enabled: bool,
    pub tor_private_alpha_local_process_spawn_opt_in_enabled_by_default: bool,
    pub tor_private_alpha_local_process_spawn_opt_in_state: &'static str,
    pub tor_private_alpha_local_process_spawn_opt_in_decision: &'static str,
    pub tor_private_alpha_local_process_spawn_opt_in_requires_explicit_opt_in: bool,
    pub tor_private_alpha_local_process_spawn_opt_in_requires_implementation_gate: bool,
    pub tor_private_alpha_local_process_spawn_opt_in_requires_live_spawn_planning: bool,
    pub tor_private_alpha_local_process_spawn_opt_in_requires_binary_detection: bool,
    pub tor_private_alpha_local_process_spawn_opt_in_requires_launch_command: bool,
    pub tor_private_alpha_local_process_spawn_opt_in_requires_process_supervision: bool,
    pub tor_private_alpha_local_process_spawn_opt_in_blocked_by_default: bool,
    pub tor_private_alpha_local_process_spawn_opt_in_live_path_reachable_by_default: bool,
    pub tor_private_alpha_local_process_spawn_opt_in_live_path_exercised_in_ci: bool,
    pub tor_private_alpha_local_process_spawn_opt_in_spawn_function_added: bool,
    pub tor_private_alpha_local_process_spawn_opt_in_spawn_function_called_in_default: bool,
    pub tor_private_alpha_local_process_spawn_opt_in_spawn_function_called_in_ci: bool,
    pub tor_private_alpha_local_process_spawn_opt_in_authorizes_browsing: bool,
    pub tor_private_alpha_local_spawn_raw_path_exposed: bool,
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
    pub tor_upstream_local_process_spawn_opt_in_prerequisites_met: bool,
    pub tor_private_alpha_local_process_spawn_opt_in_check_command: &'static str,
}

/// Manual private-alpha acknowledgement for a future guarded spawn attempt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TorRuntimePrivateAlphaLocalProcessSpawnOptInAttemptRequest {
    pub manual_private_alpha_ack: bool,
}

/// Result of the structural spawn boundary — always blocked in this branch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorRuntimePrivateAlphaLocalProcessSpawnOptInAttemptResult {
    pub spawn_performed: bool,
    pub spawn_blocked: bool,
    pub block_reason_code: &'static str,
    pub user_safe_message: &'static str,
}

impl TorRuntimePrivateAlphaLocalProcessSpawnOptInDiagnostics {
    pub fn scaffold_defaults() -> Self {
        plan_tor_runtime_private_alpha_local_process_spawn_opt_in()
    }

    pub fn is_local_process_spawn_opt_in_inert_by_default(&self) -> bool {
        self.tor_private_alpha_local_process_spawn_opt_in_enabled
            && !self.tor_private_alpha_local_process_spawn_opt_in_enabled_by_default
            && self.tor_private_alpha_local_process_spawn_opt_in_requires_explicit_opt_in
            && self.tor_private_alpha_local_process_spawn_opt_in_requires_implementation_gate
            && self.tor_private_alpha_local_process_spawn_opt_in_requires_live_spawn_planning
            && self.tor_private_alpha_local_process_spawn_opt_in_requires_binary_detection
            && self.tor_private_alpha_local_process_spawn_opt_in_requires_launch_command
            && self.tor_private_alpha_local_process_spawn_opt_in_requires_process_supervision
            && self.tor_private_alpha_local_process_spawn_opt_in_blocked_by_default
            && !self.tor_private_alpha_local_process_spawn_opt_in_live_path_reachable_by_default
            && !self.tor_private_alpha_local_process_spawn_opt_in_live_path_exercised_in_ci
            && self.tor_private_alpha_local_process_spawn_opt_in_spawn_function_added
            && !self.tor_private_alpha_local_process_spawn_opt_in_spawn_function_called_in_default
            && !self.tor_private_alpha_local_process_spawn_opt_in_spawn_function_called_in_ci
            && !self.tor_private_alpha_local_process_spawn_opt_in_authorizes_browsing
            && !self.tor_private_alpha_local_spawn_raw_path_exposed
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
            && self.tor_upstream_local_process_spawn_opt_in_prerequisites_met
    }

    pub fn local_process_spawn_opt_in_blocks_spawn_and_not_ready_for_browsing(&self) -> bool {
        self.tor_upstream_local_process_spawn_opt_in_prerequisites_met
            && self.tor_private_alpha_local_process_spawn_opt_in_blocked_by_default
            && !self.tor_private_alpha_local_process_spawn_opt_in_live_path_reachable_by_default
            && !self.tor_private_alpha_local_process_spawn_opt_in_live_path_exercised_in_ci
            && !self.tor_private_alpha_local_process_spawn_opt_in_authorizes_browsing
            && !self.tor_binary_executed
            && !self.tor_process_spawned
            && (self.tor_private_alpha_local_process_spawn_opt_in_decision
                == "not_ready_for_browsing"
                || self.tor_private_alpha_local_process_spawn_opt_in_decision
                    == "local_process_spawn_opt_in_scaffold_only"
                || self.tor_private_alpha_local_process_spawn_opt_in_decision
                    == "explicit_opt_in_required"
                || self.tor_private_alpha_local_process_spawn_opt_in_decision
                    == "implementation_gate_required")
    }
}

pub struct TorRuntimePrivateAlphaLocalProcessSpawnOptInScaffold;

impl TorRuntimePrivateAlphaLocalProcessSpawnOptInScaffold {
    pub fn evaluate_tor_private_alpha_local_process_spawn_opt_in_placeholder(
    ) -> TorRuntimePrivateAlphaLocalProcessSpawnOptInPlaceholderResult {
        opt_in_scaffold_only_result(
            TorRuntimePrivateAlphaLocalProcessSpawnOptInState::LocalProcessSpawnOptInScaffoldOnly,
            TorRuntimePrivateAlphaLocalProcessSpawnOptInDecision::LocalProcessSpawnOptInScaffoldOnly,
            "tor_private_alpha_local_process_spawn_opt_in_scaffold_only",
            "Private-alpha local process spawn opt-in scaffold is disabled by default.",
        )
    }

    pub fn evaluate_tor_private_alpha_local_process_spawn_opt_in_prerequisites_placeholder(
    ) -> TorRuntimePrivateAlphaLocalProcessSpawnOptInPlaceholderResult {
        opt_in_scaffold_only_result(
            TorRuntimePrivateAlphaLocalProcessSpawnOptInState::ExplicitOptInRequired,
            TorRuntimePrivateAlphaLocalProcessSpawnOptInDecision::ExplicitOptInRequired,
            "tor_private_alpha_local_process_spawn_opt_in_prerequisites_required",
            "Local process spawn opt-in requires explicit private-alpha opt-in and upstream gates.",
        )
    }

    pub fn evaluate_tor_private_alpha_local_process_spawn_opt_in_ci_inertness_placeholder(
    ) -> TorRuntimePrivateAlphaLocalProcessSpawnOptInPlaceholderResult {
        opt_in_scaffold_only_result(
            TorRuntimePrivateAlphaLocalProcessSpawnOptInState::InertInCi,
            TorRuntimePrivateAlphaLocalProcessSpawnOptInDecision::Deny,
            "tor_private_alpha_local_process_spawn_opt_in_inert_in_ci",
            "Local process spawn opt-in remains inert in CI and default runtime.",
        )
    }

    pub fn evaluate_tor_private_alpha_local_process_spawn_opt_in_process_placeholder(
    ) -> TorRuntimePrivateAlphaLocalProcessSpawnOptInPlaceholderResult {
        opt_in_scaffold_only_result(
            TorRuntimePrivateAlphaLocalProcessSpawnOptInState::SpawnBlockedByDefault,
            TorRuntimePrivateAlphaLocalProcessSpawnOptInDecision::NotReadyForBrowsing,
            "tor_private_alpha_local_process_spawn_opt_in_process_denied",
            "Tor process is not spawned by the local process spawn opt-in scaffold.",
        )
    }

    pub fn evaluate_tor_private_alpha_local_process_spawn_opt_in_unlock_placeholder(
    ) -> TorRuntimePrivateAlphaLocalProcessSpawnOptInPlaceholderResult {
        opt_in_scaffold_only_result(
            TorRuntimePrivateAlphaLocalProcessSpawnOptInState::SpawnBlockedByDefault,
            TorRuntimePrivateAlphaLocalProcessSpawnOptInDecision::Deny,
            "tor_private_alpha_local_process_spawn_opt_in_unlock_denied",
            "Local process spawn opt-in does not unlock CEF proxy apply or external browsing.",
        )
    }
}

fn opt_in_scaffold_only_result(
    state: TorRuntimePrivateAlphaLocalProcessSpawnOptInState,
    decision: TorRuntimePrivateAlphaLocalProcessSpawnOptInDecision,
    reason_code: &'static str,
    user_safe_message: &'static str,
) -> TorRuntimePrivateAlphaLocalProcessSpawnOptInPlaceholderResult {
    TorRuntimePrivateAlphaLocalProcessSpawnOptInPlaceholderResult {
        state,
        decision,
        reason_code,
        user_safe_message,
        placeholder_only: true,
        raw_path_exposed: false,
        live_path_reachable: false,
        live_path_exercised: false,
        spawn_blocked: true,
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
        spawn_allowed: false,
        external_browsing_unlocked: false,
        cef_proxy_apply_performed: false,
        network_validation_performed: false,
    }
}

fn derive_opt_in_state(
    explicit_opt_in: bool,
    all_met: bool,
    blocked_by_default: bool,
    implementation_gate_blocks: bool,
) -> TorRuntimePrivateAlphaLocalProcessSpawnOptInState {
    if !all_met {
        return TorRuntimePrivateAlphaLocalProcessSpawnOptInState::NotReadyForBrowsing;
    }
    if !explicit_opt_in {
        return TorRuntimePrivateAlphaLocalProcessSpawnOptInState::LocalProcessSpawnOptInScaffoldOnly;
    }
    if implementation_gate_blocks {
        return TorRuntimePrivateAlphaLocalProcessSpawnOptInState::ImplementationGateRequired;
    }
    if blocked_by_default {
        return TorRuntimePrivateAlphaLocalProcessSpawnOptInState::SpawnBlockedByDefault;
    }
    TorRuntimePrivateAlphaLocalProcessSpawnOptInState::NotReadyForBrowsing
}

fn blocked_attempt_result(
    block_reason_code: &'static str,
    user_safe_message: &'static str,
) -> TorRuntimePrivateAlphaLocalProcessSpawnOptInAttemptResult {
    TorRuntimePrivateAlphaLocalProcessSpawnOptInAttemptResult {
        spawn_performed: false,
        spawn_blocked: true,
        block_reason_code,
        user_safe_message,
    }
}

/// Structural private-alpha local Tor process spawn boundary.
///
/// Never invoked by default runtime, CI, prototype checks, or `plan_*` diagnostics.
/// Always denies without spawning Tor in this branch.
pub fn attempt_tor_private_alpha_local_process_spawn_opt_in(
    request: TorRuntimePrivateAlphaLocalProcessSpawnOptInAttemptRequest,
) -> TorRuntimePrivateAlphaLocalProcessSpawnOptInAttemptResult {
    let diagnostics = plan_tor_runtime_private_alpha_local_process_spawn_opt_in();

    if !request.manual_private_alpha_ack || !tor_runtime_tests_enabled() {
        return blocked_attempt_result(
            "explicit_opt_in_required",
            "Explicit private-alpha opt-in is required before any local Tor process spawn.",
        );
    }

    if !diagnostics.tor_upstream_local_process_spawn_opt_in_prerequisites_met {
        return blocked_attempt_result(
            "implementation_gate_required",
            "Implementation gate and live spawn planning prerequisites are not satisfied.",
        );
    }

    if diagnostics.tor_private_alpha_local_process_spawn_opt_in_blocked_by_default {
        return blocked_attempt_result(
            "spawn_blocked_by_default",
            "Local process spawn remains blocked by default.",
        );
    }

    blocked_attempt_result(
        "local_process_spawn_opt_in_scaffold_only",
        "Structural spawn boundary denies without performing spawn on this branch.",
    )
}

/// Plans private-alpha local process spawn opt-in diagnostics without spawning Tor.
pub fn plan_tor_runtime_private_alpha_local_process_spawn_opt_in(
) -> TorRuntimePrivateAlphaLocalProcessSpawnOptInDiagnostics {
    let implementation_gate = plan_tor_runtime_private_alpha_live_spawn_implementation_gate();

    let implementation_gate_met = implementation_gate
        .tor_upstream_live_spawn_implementation_gate_prerequisites_checked
        && DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_PROCESS_SPAWN_OPT_IN_REQUIRES_IMPLEMENTATION_GATE;
    let live_spawn_planning_met = implementation_gate
        .tor_private_alpha_live_spawn_implementation_gate_requires_live_spawn_planning
        && implementation_gate.tor_upstream_live_spawn_implementation_gate_prerequisites_checked
        && DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_PROCESS_SPAWN_OPT_IN_REQUIRES_LIVE_SPAWN_PLANNING;
    let binary_detection_met = implementation_gate
        .tor_private_alpha_live_spawn_implementation_gate_requires_binary_detection
        && implementation_gate.tor_upstream_live_spawn_implementation_gate_prerequisites_checked
        && DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_PROCESS_SPAWN_OPT_IN_REQUIRES_BINARY_DETECTION;
    let launch_command_met = implementation_gate
        .tor_private_alpha_live_spawn_implementation_gate_requires_launch_command
        && implementation_gate.tor_upstream_live_spawn_implementation_gate_prerequisites_checked
        && DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_PROCESS_SPAWN_OPT_IN_REQUIRES_LAUNCH_COMMAND;
    let process_supervision_met = implementation_gate
        .tor_private_alpha_live_spawn_implementation_gate_requires_process_supervision
        && implementation_gate.tor_upstream_live_spawn_implementation_gate_prerequisites_checked
        && DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_PROCESS_SPAWN_OPT_IN_REQUIRES_PROCESS_SUPERVISION;

    let all_met = implementation_gate_met
        && live_spawn_planning_met
        && binary_detection_met
        && launch_command_met
        && process_supervision_met;

    let explicit_opt_in = tor_runtime_tests_enabled();
    let blocked_by_default =
        DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_PROCESS_SPAWN_OPT_IN_BLOCKED_BY_DEFAULT;
    let implementation_gate_blocks = implementation_gate
        .tor_private_alpha_live_spawn_implementation_gate_blocks_spawn_by_default;
    let state = derive_opt_in_state(
        explicit_opt_in,
        all_met,
        blocked_by_default,
        implementation_gate_blocks,
    );

    TorRuntimePrivateAlphaLocalProcessSpawnOptInDiagnostics {
        tor_private_alpha_local_process_spawn_opt_in_enabled:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_PROCESS_SPAWN_OPT_IN_ENABLED,
        tor_private_alpha_local_process_spawn_opt_in_enabled_by_default:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_PROCESS_SPAWN_OPT_IN_ENABLED_BY_DEFAULT,
        tor_private_alpha_local_process_spawn_opt_in_state: if !explicit_opt_in && all_met {
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_PROCESS_SPAWN_OPT_IN_STATE
        } else {
            state.as_str()
        },
        tor_private_alpha_local_process_spawn_opt_in_decision:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_PROCESS_SPAWN_OPT_IN_DECISION,
        tor_private_alpha_local_process_spawn_opt_in_requires_explicit_opt_in:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_PROCESS_SPAWN_OPT_IN_REQUIRES_EXPLICIT_OPT_IN,
        tor_private_alpha_local_process_spawn_opt_in_requires_implementation_gate:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_PROCESS_SPAWN_OPT_IN_REQUIRES_IMPLEMENTATION_GATE,
        tor_private_alpha_local_process_spawn_opt_in_requires_live_spawn_planning:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_PROCESS_SPAWN_OPT_IN_REQUIRES_LIVE_SPAWN_PLANNING,
        tor_private_alpha_local_process_spawn_opt_in_requires_binary_detection:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_PROCESS_SPAWN_OPT_IN_REQUIRES_BINARY_DETECTION,
        tor_private_alpha_local_process_spawn_opt_in_requires_launch_command:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_PROCESS_SPAWN_OPT_IN_REQUIRES_LAUNCH_COMMAND,
        tor_private_alpha_local_process_spawn_opt_in_requires_process_supervision:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_PROCESS_SPAWN_OPT_IN_REQUIRES_PROCESS_SUPERVISION,
        tor_private_alpha_local_process_spawn_opt_in_blocked_by_default: blocked_by_default,
        tor_private_alpha_local_process_spawn_opt_in_live_path_reachable_by_default:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_PROCESS_SPAWN_OPT_IN_LIVE_PATH_REACHABLE_BY_DEFAULT,
        tor_private_alpha_local_process_spawn_opt_in_live_path_exercised_in_ci:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_PROCESS_SPAWN_OPT_IN_LIVE_PATH_EXERCISED_IN_CI,
        tor_private_alpha_local_process_spawn_opt_in_spawn_function_added:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_PROCESS_SPAWN_OPT_IN_SPAWN_FUNCTION_ADDED,
        tor_private_alpha_local_process_spawn_opt_in_spawn_function_called_in_default:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_PROCESS_SPAWN_OPT_IN_SPAWN_FUNCTION_CALLED_IN_DEFAULT,
        tor_private_alpha_local_process_spawn_opt_in_spawn_function_called_in_ci:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_PROCESS_SPAWN_OPT_IN_SPAWN_FUNCTION_CALLED_IN_CI,
        tor_private_alpha_local_process_spawn_opt_in_authorizes_browsing:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_PROCESS_SPAWN_OPT_IN_AUTHORIZES_BROWSING,
        tor_private_alpha_local_spawn_raw_path_exposed:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_RAW_PATH_EXPOSED,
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
        tor_upstream_local_process_spawn_opt_in_prerequisites_met: all_met,
        tor_private_alpha_local_process_spawn_opt_in_check_command:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_PROCESS_SPAWN_OPT_IN_CHECK_COMMAND,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_env_lock::ClearedTorRuntimeTestEnv;

    #[test]
    fn local_process_spawn_opt_in_remains_inert_by_default() {
        let _env = ClearedTorRuntimeTestEnv::new();

        let opt_in = TorRuntimePrivateAlphaLocalProcessSpawnOptInDiagnostics::scaffold_defaults();
        assert!(opt_in.is_local_process_spawn_opt_in_inert_by_default());
        assert!(opt_in.local_process_spawn_opt_in_blocks_spawn_and_not_ready_for_browsing());
        assert!(!opt_in.tor_private_alpha_local_process_spawn_opt_in_enabled_by_default);
        assert!(opt_in.tor_private_alpha_local_process_spawn_opt_in_requires_explicit_opt_in);
        assert!(opt_in.tor_private_alpha_local_process_spawn_opt_in_requires_implementation_gate);
        assert!(opt_in.tor_private_alpha_local_process_spawn_opt_in_requires_live_spawn_planning);
        assert!(opt_in.tor_private_alpha_local_process_spawn_opt_in_requires_binary_detection);
        assert!(opt_in.tor_private_alpha_local_process_spawn_opt_in_requires_launch_command);
        assert!(opt_in.tor_private_alpha_local_process_spawn_opt_in_requires_process_supervision);
        assert!(opt_in.tor_private_alpha_local_process_spawn_opt_in_blocked_by_default);
        assert!(
            !opt_in.tor_private_alpha_local_process_spawn_opt_in_live_path_reachable_by_default
        );
        assert!(!opt_in.tor_private_alpha_local_process_spawn_opt_in_live_path_exercised_in_ci);
        assert!(opt_in.tor_private_alpha_local_process_spawn_opt_in_spawn_function_added);
        assert!(
            !opt_in.tor_private_alpha_local_process_spawn_opt_in_spawn_function_called_in_default
        );
        assert!(!opt_in.tor_private_alpha_local_process_spawn_opt_in_spawn_function_called_in_ci);
        assert!(!opt_in.tor_private_alpha_local_process_spawn_opt_in_authorizes_browsing);
        assert!(!opt_in.tor_private_alpha_local_spawn_raw_path_exposed);
        assert!(!opt_in.tor_binary_executed);
        assert!(!opt_in.tor_process_spawned);
        assert!(!opt_in.tor_process_id_assigned);
        assert!(!opt_in.tor_process_stdout_streamed);
        assert!(!opt_in.tor_process_stderr_streamed);
        assert!(!opt_in.tor_process_output_parsed);
        assert!(!opt_in.tor_bootstrap_progress_parsed);
        assert!(!opt_in.tor_readiness_derived_from_live_process);
        assert!(!opt_in.tor_control_port_used);
        assert!(!opt_in.tor_control_port_queried);
        assert!(!opt_in.tor_socks_port_probed);
        assert!(!opt_in.cef_proxy_apply_performed);
        assert!(!opt_in.external_browsing_unlocked);
        assert!(opt_in.tor_upstream_local_process_spawn_opt_in_prerequisites_met);
        assert_eq!(
            opt_in.tor_private_alpha_local_process_spawn_opt_in_state,
            "local_process_spawn_opt_in_scaffold_only"
        );
        assert_eq!(
            opt_in.tor_private_alpha_local_process_spawn_opt_in_decision,
            "local_process_spawn_opt_in_scaffold_only"
        );
        assert_eq!(
            opt_in.tor_private_alpha_local_process_spawn_opt_in_check_command,
            "tor-runtime-private-alpha-local-process-spawn-opt-in-check"
        );
    }

    #[test]
    fn placeholder_evaluators_remain_opt_in_scaffold_only_without_spawn() {
        let gate = TorRuntimePrivateAlphaLocalProcessSpawnOptInScaffold::evaluate_tor_private_alpha_local_process_spawn_opt_in_placeholder();
        assert!(!gate.raw_path_exposed);
        assert!(!gate.live_path_reachable);
        assert!(!gate.authorizes_browsing);
        assert!(!gate.spawn_allowed);
        assert!(gate.spawn_blocked);
        assert_eq!(
            gate.state.as_str(),
            "local_process_spawn_opt_in_scaffold_only"
        );

        let prerequisites = TorRuntimePrivateAlphaLocalProcessSpawnOptInScaffold::evaluate_tor_private_alpha_local_process_spawn_opt_in_prerequisites_placeholder();
        assert!(!prerequisites.process_spawned);
        assert_eq!(prerequisites.decision.as_str(), "explicit_opt_in_required");

        let ci = TorRuntimePrivateAlphaLocalProcessSpawnOptInScaffold::evaluate_tor_private_alpha_local_process_spawn_opt_in_ci_inertness_placeholder();
        assert!(!ci.binary_executed);
        assert_eq!(ci.state.as_str(), "inert_in_ci");

        let process = TorRuntimePrivateAlphaLocalProcessSpawnOptInScaffold::evaluate_tor_private_alpha_local_process_spawn_opt_in_process_placeholder();
        assert!(!process.process_id_assigned);
        assert_eq!(process.decision.as_str(), "not_ready_for_browsing");

        let unlock = TorRuntimePrivateAlphaLocalProcessSpawnOptInScaffold::evaluate_tor_private_alpha_local_process_spawn_opt_in_unlock_placeholder();
        assert!(!unlock.external_browsing_unlocked);
        assert!(!unlock.cef_proxy_apply_performed);
    }

    #[test]
    fn spawn_boundary_remains_blocked_when_opted_in() {
        let _env = ClearedTorRuntimeTestEnv::new();
        std::env::set_var("LTOR_RUN_TOR_RUNTIME_TESTS", "1");

        let opt_in = plan_tor_runtime_private_alpha_local_process_spawn_opt_in();
        assert!(opt_in.tor_upstream_local_process_spawn_opt_in_prerequisites_met);
        assert!(opt_in.tor_private_alpha_local_process_spawn_opt_in_blocked_by_default);
        assert!(
            !opt_in.tor_private_alpha_local_process_spawn_opt_in_live_path_reachable_by_default
        );
        assert!(!opt_in.tor_process_spawned);
        assert!(!opt_in.tor_binary_executed);
        assert_eq!(
            opt_in.tor_private_alpha_local_process_spawn_opt_in_decision,
            "local_process_spawn_opt_in_scaffold_only"
        );
        assert_eq!(
            opt_in.tor_private_alpha_local_process_spawn_opt_in_state,
            "implementation_gate_required"
        );

        let attempt = attempt_tor_private_alpha_local_process_spawn_opt_in(
            TorRuntimePrivateAlphaLocalProcessSpawnOptInAttemptRequest {
                manual_private_alpha_ack: true,
            },
        );
        assert!(!attempt.spawn_performed);
        assert!(attempt.spawn_blocked);

        std::env::remove_var("LTOR_RUN_TOR_RUNTIME_TESTS");
    }

    #[test]
    fn spawn_boundary_denies_without_manual_ack() {
        let _env = ClearedTorRuntimeTestEnv::new();

        let attempt = attempt_tor_private_alpha_local_process_spawn_opt_in(
            TorRuntimePrivateAlphaLocalProcessSpawnOptInAttemptRequest {
                manual_private_alpha_ack: false,
            },
        );
        assert!(!attempt.spawn_performed);
        assert!(attempt.spawn_blocked);
        assert_eq!(attempt.block_reason_code, "explicit_opt_in_required");
    }
}
