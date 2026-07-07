//! Tor runtime private-alpha local spawn opt-in implementation boundary (diagnostics/check-only).
//!
//! Introduces the first explicitly gated implementation boundary for local Tor spawning
//! without performing live spawn in default runtime or CI. Does **not** execute Tor, spawn
//! a process, connect, observe a live process, parse output, query the control port, probe
//! SOCKS, apply CEF proxy settings, or unlock external browsing.

use ltor_core::{
    DEFAULT_CEF_PROXY_APPLY_PERFORMED, DEFAULT_CLEARNET_FALLBACK_ALLOWED,
    DEFAULT_PROXY_BYPASS_ALLOWED, DEFAULT_TOR_BINARY_EXECUTED,
    DEFAULT_TOR_BOOTSTRAP_PROGRESS_PARSED, DEFAULT_TOR_CONTROL_PORT_QUERIED,
    DEFAULT_TOR_CONTROL_PORT_USED, DEFAULT_TOR_DNS_LEAK_TEST_PERFORMED,
    DEFAULT_TOR_LAUNCH_NETWORK_VALIDATION_PERFORMED, DEFAULT_TOR_LAUNCH_UNLOCKS_EXTERNAL_BROWSING,
    DEFAULT_TOR_MANUAL_LAUNCH_DNS_LEAK_WARNING_PRESENT,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_LIVE_CAPABILITY_ADDED,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_LIVE_CAPABILITY_REACHABLE_BY_DEFAULT,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_OPT_IN_IMPLEMENTATION_CHECK_COMMAND,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_OPT_IN_IMPLEMENTATION_DECISION,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_OPT_IN_IMPLEMENTATION_DIAGNOSTICS_ONLY,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_OPT_IN_IMPLEMENTATION_ENABLED,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_OPT_IN_IMPLEMENTATION_ENABLED_BY_DEFAULT,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_OPT_IN_IMPLEMENTATION_STATE,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_OPT_IN_INERT_BY_DEFAULT,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_OPT_IN_INERT_IN_CI,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_OPT_IN_REQUIRES_BINARY_DETECTION,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_OPT_IN_REQUIRES_DRY_RUN,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_OPT_IN_REQUIRES_EXECUTION_GATE,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_OPT_IN_REQUIRES_EXPLICIT_OPT_IN,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_OPT_IN_REQUIRES_LAUNCH_COMMAND,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_OPT_IN_REQUIRES_PROCESS_SUPERVISION,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_RAW_PATH_EXPOSED, DEFAULT_TOR_PROCESS_ID_ASSIGNED,
    DEFAULT_TOR_PROCESS_OUTPUT_PARSED, DEFAULT_TOR_PROCESS_RESTART_POLICY_ACTIVE,
    DEFAULT_TOR_PROCESS_SHUTDOWN_SIGNAL_SENT, DEFAULT_TOR_PROCESS_SPAWNED,
    DEFAULT_TOR_PROCESS_STDERR_STREAMED, DEFAULT_TOR_PROCESS_STDOUT_STREAMED,
    DEFAULT_TOR_READINESS_DERIVED_FROM_LIVE_PROCESS, DEFAULT_TOR_SOCKS_PORT_PROBED,
};

use crate::{
    plan_tor_runtime_private_alpha_local_execution_gate,
    plan_tor_runtime_private_alpha_local_spawn_dry_run, tor_runtime_tests_enabled,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorRuntimePrivateAlphaLocalSpawnOptInImplementationState {
    ImplementationBoundaryOnly,
    ExplicitOptInRequired,
    SpawnBlockedByDefault,
    ManualValidationRequired,
    InertInCi,
    Unknown,
}

impl TorRuntimePrivateAlphaLocalSpawnOptInImplementationState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::ImplementationBoundaryOnly => "implementation_boundary_only",
            Self::ExplicitOptInRequired => "explicit_opt_in_required",
            Self::SpawnBlockedByDefault => "spawn_blocked_by_default",
            Self::ManualValidationRequired => "manual_validation_required",
            Self::InertInCi => "inert_in_ci",
            Self::Unknown => "unknown",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorRuntimePrivateAlphaLocalSpawnOptInImplementationDecision {
    Deny,
    Block,
    ImplementationBoundaryOnly,
    RequireExplicitPrivateAlphaOptIn,
    AllowFutureSpawnOnlyAfterManualValidation,
}

impl TorRuntimePrivateAlphaLocalSpawnOptInImplementationDecision {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Deny => "deny",
            Self::Block => "block",
            Self::ImplementationBoundaryOnly => "implementation_boundary_only",
            Self::RequireExplicitPrivateAlphaOptIn => "require_explicit_private_alpha_opt_in",
            Self::AllowFutureSpawnOnlyAfterManualValidation => {
                "allow_future_spawn_only_after_manual_validation"
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorRuntimePrivateAlphaLocalSpawnOptInImplementationPlaceholderResult {
    pub state: TorRuntimePrivateAlphaLocalSpawnOptInImplementationState,
    pub decision: TorRuntimePrivateAlphaLocalSpawnOptInImplementationDecision,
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
pub struct TorRuntimePrivateAlphaLocalSpawnOptInImplementationDiagnostics {
    pub tor_private_alpha_local_spawn_opt_in_implementation_enabled: bool,
    pub tor_private_alpha_local_spawn_opt_in_implementation_diagnostics_only: bool,
    pub tor_private_alpha_local_spawn_opt_in_implementation_enabled_by_default: bool,
    pub tor_private_alpha_local_spawn_opt_in_implementation_state: &'static str,
    pub tor_private_alpha_local_spawn_opt_in_implementation_decision: &'static str,
    pub tor_private_alpha_local_spawn_opt_in_requires_explicit_opt_in: bool,
    pub tor_private_alpha_local_spawn_opt_in_requires_execution_gate: bool,
    pub tor_private_alpha_local_spawn_opt_in_requires_dry_run: bool,
    pub tor_private_alpha_local_spawn_opt_in_requires_binary_detection: bool,
    pub tor_private_alpha_local_spawn_opt_in_requires_launch_command: bool,
    pub tor_private_alpha_local_spawn_opt_in_requires_process_supervision: bool,
    pub tor_private_alpha_local_spawn_opt_in_inert_in_ci: bool,
    pub tor_private_alpha_local_spawn_opt_in_inert_by_default: bool,
    pub tor_private_alpha_local_spawn_raw_path_exposed: bool,
    pub tor_private_alpha_local_spawn_live_capability_added: bool,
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
    pub tor_dry_run_prerequisite_met: bool,
    pub tor_execution_gate_prerequisite_met: bool,
    pub tor_binary_detection_prerequisite_met: bool,
    pub tor_launch_command_prerequisite_met: bool,
    pub tor_process_supervision_prerequisite_met: bool,
    pub tor_private_alpha_local_spawn_opt_in_implementation_check_command: &'static str,
}

impl TorRuntimePrivateAlphaLocalSpawnOptInImplementationDiagnostics {
    pub fn scaffold_defaults() -> Self {
        plan_tor_runtime_private_alpha_local_spawn_opt_in_implementation()
    }

    pub fn is_implementation_boundary_inert_by_default(&self) -> bool {
        self.tor_private_alpha_local_spawn_opt_in_implementation_enabled
            && !self.tor_private_alpha_local_spawn_opt_in_implementation_enabled_by_default
            && self.tor_private_alpha_local_spawn_opt_in_implementation_diagnostics_only
            && self.tor_private_alpha_local_spawn_opt_in_requires_explicit_opt_in
            && self.tor_private_alpha_local_spawn_opt_in_requires_execution_gate
            && self.tor_private_alpha_local_spawn_opt_in_requires_dry_run
            && self.tor_private_alpha_local_spawn_opt_in_requires_binary_detection
            && self.tor_private_alpha_local_spawn_opt_in_requires_launch_command
            && self.tor_private_alpha_local_spawn_opt_in_requires_process_supervision
            && self.tor_private_alpha_local_spawn_opt_in_inert_in_ci
            && self.tor_private_alpha_local_spawn_opt_in_inert_by_default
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
    }

    pub fn prerequisites_documented_but_spawn_blocked(&self) -> bool {
        self.tor_private_alpha_local_spawn_opt_in_requires_dry_run
            && self.tor_private_alpha_local_spawn_opt_in_requires_execution_gate
            && !self.tor_binary_executed
            && !self.tor_process_spawned
            && !self.tor_private_alpha_local_spawn_live_capability_reachable_by_default
    }
}

pub struct TorRuntimePrivateAlphaLocalSpawnOptInImplementationScaffold;

impl TorRuntimePrivateAlphaLocalSpawnOptInImplementationScaffold {
    pub fn evaluate_tor_private_alpha_local_spawn_opt_in_implementation_placeholder(
    ) -> TorRuntimePrivateAlphaLocalSpawnOptInImplementationPlaceholderResult {
        boundary_only_result(
            TorRuntimePrivateAlphaLocalSpawnOptInImplementationState::ImplementationBoundaryOnly,
            TorRuntimePrivateAlphaLocalSpawnOptInImplementationDecision::ImplementationBoundaryOnly,
            "tor_private_alpha_local_spawn_opt_in_implementation_boundary_only",
            "Private-alpha local spawn opt-in implementation is a boundary scaffold; disabled by default.",
        )
    }

    pub fn evaluate_tor_private_alpha_local_spawn_opt_in_prerequisites_placeholder(
    ) -> TorRuntimePrivateAlphaLocalSpawnOptInImplementationPlaceholderResult {
        boundary_only_result(
            TorRuntimePrivateAlphaLocalSpawnOptInImplementationState::SpawnBlockedByDefault,
            TorRuntimePrivateAlphaLocalSpawnOptInImplementationDecision::Block,
            "tor_private_alpha_local_spawn_opt_in_prerequisites_required",
            "Dry-run, execution gate, binary detection, launch command, and supervision are prerequisites.",
        )
    }

    pub fn evaluate_tor_private_alpha_local_spawn_opt_in_ci_inertness_placeholder(
    ) -> TorRuntimePrivateAlphaLocalSpawnOptInImplementationPlaceholderResult {
        boundary_only_result(
            TorRuntimePrivateAlphaLocalSpawnOptInImplementationState::InertInCi,
            TorRuntimePrivateAlphaLocalSpawnOptInImplementationDecision::Deny,
            "tor_private_alpha_local_spawn_opt_in_inert_in_ci",
            "Local spawn opt-in implementation remains inert in CI and default runtime.",
        )
    }

    pub fn evaluate_tor_private_alpha_local_spawn_opt_in_process_placeholder(
    ) -> TorRuntimePrivateAlphaLocalSpawnOptInImplementationPlaceholderResult {
        boundary_only_result(
            TorRuntimePrivateAlphaLocalSpawnOptInImplementationState::SpawnBlockedByDefault,
            TorRuntimePrivateAlphaLocalSpawnOptInImplementationDecision::Deny,
            "tor_private_alpha_local_spawn_process_denied",
            "Tor process is not spawned by the opt-in implementation boundary scaffold.",
        )
    }

    pub fn evaluate_tor_private_alpha_local_spawn_opt_in_unlock_placeholder(
    ) -> TorRuntimePrivateAlphaLocalSpawnOptInImplementationPlaceholderResult {
        boundary_only_result(
            TorRuntimePrivateAlphaLocalSpawnOptInImplementationState::SpawnBlockedByDefault,
            TorRuntimePrivateAlphaLocalSpawnOptInImplementationDecision::Deny,
            "tor_private_alpha_local_spawn_opt_in_unlock_denied",
            "Opt-in implementation boundary does not unlock CEF proxy apply or external browsing.",
        )
    }
}

fn boundary_only_result(
    state: TorRuntimePrivateAlphaLocalSpawnOptInImplementationState,
    decision: TorRuntimePrivateAlphaLocalSpawnOptInImplementationDecision,
    reason_code: &'static str,
    user_safe_message: &'static str,
) -> TorRuntimePrivateAlphaLocalSpawnOptInImplementationPlaceholderResult {
    TorRuntimePrivateAlphaLocalSpawnOptInImplementationPlaceholderResult {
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

fn dry_run_prerequisite_met(
    dry_run: &crate::TorRuntimePrivateAlphaLocalSpawnDryRunDiagnostics,
) -> bool {
    dry_run.tor_private_alpha_local_spawn_dry_run_enabled
        && dry_run.tor_private_alpha_local_spawn_dry_run_diagnostics_only
        && dry_run.tor_execution_gate_prerequisite_met
        && dry_run.tor_binary_detection_prerequisite_met
        && dry_run.tor_launch_command_prerequisite_met
        && dry_run.tor_process_supervision_prerequisite_met
        && !dry_run.tor_private_alpha_local_spawn_raw_path_exposed
}

fn derive_implementation_state(
    explicit_opt_in: bool,
    dry_run_met: bool,
    execution_gate_met: bool,
    binary_met: bool,
    launch_met: bool,
    supervision_met: bool,
) -> TorRuntimePrivateAlphaLocalSpawnOptInImplementationState {
    if !explicit_opt_in {
        return TorRuntimePrivateAlphaLocalSpawnOptInImplementationState::ImplementationBoundaryOnly;
    }
    if !execution_gate_met || !dry_run_met {
        return TorRuntimePrivateAlphaLocalSpawnOptInImplementationState::SpawnBlockedByDefault;
    }
    if !binary_met || !launch_met || !supervision_met {
        return TorRuntimePrivateAlphaLocalSpawnOptInImplementationState::SpawnBlockedByDefault;
    }
    TorRuntimePrivateAlphaLocalSpawnOptInImplementationState::ManualValidationRequired
}

/// Plans private-alpha local spawn opt-in implementation boundary without spawning Tor.
pub fn plan_tor_runtime_private_alpha_local_spawn_opt_in_implementation(
) -> TorRuntimePrivateAlphaLocalSpawnOptInImplementationDiagnostics {
    let gate = plan_tor_runtime_private_alpha_local_execution_gate();
    let dry_run = plan_tor_runtime_private_alpha_local_spawn_dry_run();

    let execution_gate_met = gate.tor_local_execution_design_reviewed
        && gate.tor_binary_detection_prerequisite_met
        && gate.tor_launch_command_prerequisite_met
        && gate.tor_process_supervision_prerequisite_met;
    let dry_run_met = dry_run_prerequisite_met(&dry_run);
    let binary_met = dry_run.tor_binary_detection_prerequisite_met;
    let launch_met = dry_run.tor_launch_command_prerequisite_met;
    let supervision_met = dry_run.tor_process_supervision_prerequisite_met;
    let explicit_opt_in = tor_runtime_tests_enabled();

    let state = derive_implementation_state(
        explicit_opt_in,
        dry_run_met,
        execution_gate_met,
        binary_met,
        launch_met,
        supervision_met,
    );

    TorRuntimePrivateAlphaLocalSpawnOptInImplementationDiagnostics {
        tor_private_alpha_local_spawn_opt_in_implementation_enabled:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_OPT_IN_IMPLEMENTATION_ENABLED,
        tor_private_alpha_local_spawn_opt_in_implementation_diagnostics_only:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_OPT_IN_IMPLEMENTATION_DIAGNOSTICS_ONLY,
        tor_private_alpha_local_spawn_opt_in_implementation_enabled_by_default:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_OPT_IN_IMPLEMENTATION_ENABLED_BY_DEFAULT,
        tor_private_alpha_local_spawn_opt_in_implementation_state: if !explicit_opt_in {
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_OPT_IN_IMPLEMENTATION_STATE
        } else {
            state.as_str()
        },
        tor_private_alpha_local_spawn_opt_in_implementation_decision:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_OPT_IN_IMPLEMENTATION_DECISION,
        tor_private_alpha_local_spawn_opt_in_requires_explicit_opt_in:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_OPT_IN_REQUIRES_EXPLICIT_OPT_IN,
        tor_private_alpha_local_spawn_opt_in_requires_execution_gate:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_OPT_IN_REQUIRES_EXECUTION_GATE,
        tor_private_alpha_local_spawn_opt_in_requires_dry_run:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_OPT_IN_REQUIRES_DRY_RUN,
        tor_private_alpha_local_spawn_opt_in_requires_binary_detection:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_OPT_IN_REQUIRES_BINARY_DETECTION,
        tor_private_alpha_local_spawn_opt_in_requires_launch_command:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_OPT_IN_REQUIRES_LAUNCH_COMMAND,
        tor_private_alpha_local_spawn_opt_in_requires_process_supervision:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_OPT_IN_REQUIRES_PROCESS_SUPERVISION,
        tor_private_alpha_local_spawn_opt_in_inert_in_ci:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_OPT_IN_INERT_IN_CI,
        tor_private_alpha_local_spawn_opt_in_inert_by_default:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_OPT_IN_INERT_BY_DEFAULT,
        tor_private_alpha_local_spawn_raw_path_exposed:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_RAW_PATH_EXPOSED,
        tor_private_alpha_local_spawn_live_capability_added:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_LIVE_CAPABILITY_ADDED,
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
        tor_dry_run_prerequisite_met: dry_run_met,
        tor_execution_gate_prerequisite_met: execution_gate_met,
        tor_binary_detection_prerequisite_met: binary_met,
        tor_launch_command_prerequisite_met: launch_met,
        tor_process_supervision_prerequisite_met: supervision_met,
        tor_private_alpha_local_spawn_opt_in_implementation_check_command:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_OPT_IN_IMPLEMENTATION_CHECK_COMMAND,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::runtime::BINARY_ENV_VAR;
    use crate::test_env_lock::{env_test_lock, ClearedTorRuntimeTestEnv};

    #[test]
    fn private_alpha_local_spawn_opt_in_implementation_remains_inert_by_default() {
        let _env = ClearedTorRuntimeTestEnv::new();

        let implementation =
            TorRuntimePrivateAlphaLocalSpawnOptInImplementationDiagnostics::scaffold_defaults();
        assert!(implementation.is_implementation_boundary_inert_by_default());
        assert!(implementation.prerequisites_documented_but_spawn_blocked());
        assert!(
            !implementation.tor_private_alpha_local_spawn_opt_in_implementation_enabled_by_default
        );
        assert!(
            implementation.tor_private_alpha_local_spawn_opt_in_implementation_diagnostics_only
        );
        assert!(implementation.tor_private_alpha_local_spawn_opt_in_requires_explicit_opt_in);
        assert!(implementation.tor_private_alpha_local_spawn_opt_in_requires_execution_gate);
        assert!(implementation.tor_private_alpha_local_spawn_opt_in_requires_dry_run);
        assert!(implementation.tor_private_alpha_local_spawn_opt_in_requires_binary_detection);
        assert!(implementation.tor_private_alpha_local_spawn_opt_in_requires_launch_command);
        assert!(implementation.tor_private_alpha_local_spawn_opt_in_requires_process_supervision);
        assert!(implementation.tor_private_alpha_local_spawn_opt_in_inert_in_ci);
        assert!(implementation.tor_private_alpha_local_spawn_opt_in_inert_by_default);
        assert!(!implementation.tor_private_alpha_local_spawn_raw_path_exposed);
        assert!(implementation.tor_private_alpha_local_spawn_live_capability_added);
        assert!(!implementation.tor_private_alpha_local_spawn_live_capability_reachable_by_default);
        assert!(!implementation.tor_binary_executed);
        assert!(!implementation.tor_process_spawned);
        assert!(!implementation.tor_process_id_assigned);
        assert!(!implementation.tor_process_stdout_streamed);
        assert!(!implementation.tor_process_stderr_streamed);
        assert!(!implementation.tor_process_output_parsed);
        assert!(!implementation.tor_bootstrap_progress_parsed);
        assert!(!implementation.tor_readiness_derived_from_live_process);
        assert!(!implementation.tor_control_port_used);
        assert!(!implementation.tor_control_port_queried);
        assert!(!implementation.tor_socks_port_probed);
        assert!(!implementation.cef_proxy_apply_performed);
        assert!(!implementation.external_browsing_unlocked);
        assert_eq!(
            implementation.tor_private_alpha_local_spawn_opt_in_implementation_state,
            "implementation_boundary_only"
        );
        assert_eq!(
            implementation.tor_private_alpha_local_spawn_opt_in_implementation_decision,
            "implementation_boundary_only"
        );
        assert_eq!(
            implementation.tor_private_alpha_local_spawn_opt_in_implementation_check_command,
            "tor-runtime-private-alpha-local-spawn-opt-in-implementation-check"
        );
        assert!(!DEFAULT_TOR_PROCESS_RESTART_POLICY_ACTIVE);
        assert!(!DEFAULT_TOR_PROCESS_SHUTDOWN_SIGNAL_SENT);
    }

    #[test]
    fn placeholder_evaluators_remain_boundary_only_without_spawn() {
        let implementation = TorRuntimePrivateAlphaLocalSpawnOptInImplementationScaffold::evaluate_tor_private_alpha_local_spawn_opt_in_implementation_placeholder();
        assert!(!implementation.raw_path_exposed);
        assert!(!implementation.live_capability_reachable);
        assert!(!implementation.spawn_allowed);
        assert_eq!(
            implementation.decision,
            TorRuntimePrivateAlphaLocalSpawnOptInImplementationDecision::ImplementationBoundaryOnly
        );

        let ci = TorRuntimePrivateAlphaLocalSpawnOptInImplementationScaffold::evaluate_tor_private_alpha_local_spawn_opt_in_ci_inertness_placeholder();
        assert!(!ci.spawn_allowed);
        assert_eq!(
            ci.state,
            TorRuntimePrivateAlphaLocalSpawnOptInImplementationState::InertInCi
        );

        let process = TorRuntimePrivateAlphaLocalSpawnOptInImplementationScaffold::evaluate_tor_private_alpha_local_spawn_opt_in_process_placeholder();
        assert!(!process.process_spawned);
        assert!(!process.process_id_assigned);

        let unlock = TorRuntimePrivateAlphaLocalSpawnOptInImplementationScaffold::evaluate_tor_private_alpha_local_spawn_opt_in_unlock_placeholder();
        assert!(!unlock.cef_proxy_apply_performed);
        assert!(!unlock.external_browsing_unlocked);
    }

    #[test]
    fn spawn_blocked_when_prerequisites_met_and_opted_in() {
        let _lock = env_test_lock();
        let original_binary = std::env::var(BINARY_ENV_VAR).ok();
        let temp = std::env::temp_dir().join(format!(
            "ltor-local-spawn-opt-in-impl-{}",
            std::process::id()
        ));
        std::fs::write(&temp, b"").expect("temp file");
        std::env::set_var(BINARY_ENV_VAR, temp.to_string_lossy().as_ref());
        std::env::set_var("LTOR_RUN_TOR_RUNTIME_TESTS", "1");

        let implementation = plan_tor_runtime_private_alpha_local_spawn_opt_in_implementation();

        std::env::remove_var("LTOR_RUN_TOR_RUNTIME_TESTS");
        match original_binary {
            Some(value) => std::env::set_var(BINARY_ENV_VAR, value),
            None => std::env::remove_var(BINARY_ENV_VAR),
        }
        let _ = std::fs::remove_file(temp);

        assert!(implementation.tor_dry_run_prerequisite_met);
        assert!(implementation.tor_execution_gate_prerequisite_met);
        assert!(implementation.tor_binary_detection_prerequisite_met);
        assert!(implementation.tor_launch_command_prerequisite_met);
        assert!(implementation.tor_process_supervision_prerequisite_met);
        assert_eq!(
            implementation.tor_private_alpha_local_spawn_opt_in_implementation_state,
            "manual_validation_required"
        );
        assert!(!implementation.tor_private_alpha_local_spawn_live_capability_reachable_by_default);
        assert!(!implementation.tor_binary_executed);
        assert!(!implementation.tor_process_spawned);
    }
}
