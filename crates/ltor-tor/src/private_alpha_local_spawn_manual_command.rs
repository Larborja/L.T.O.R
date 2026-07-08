//! Tor runtime private-alpha local spawn manual command (diagnostics/check-only).
//!
//! Models a manual command/planning layer for a future local Tor spawn path without
//! performing live spawn in default runtime or CI. Does **not** execute Tor, spawn a
//! process, connect, observe a live process, parse output, query the control port,
//! probe SOCKS, apply CEF proxy settings, or unlock external browsing.

use ltor_core::{
    DEFAULT_CEF_PROXY_APPLY_PERFORMED, DEFAULT_CLEARNET_FALLBACK_ALLOWED,
    DEFAULT_PROXY_BYPASS_ALLOWED, DEFAULT_TOR_BINARY_EXECUTED,
    DEFAULT_TOR_BOOTSTRAP_PROGRESS_PARSED, DEFAULT_TOR_CONTROL_PORT_QUERIED,
    DEFAULT_TOR_CONTROL_PORT_USED, DEFAULT_TOR_DNS_LEAK_TEST_PERFORMED,
    DEFAULT_TOR_LAUNCH_NETWORK_VALIDATION_PERFORMED, DEFAULT_TOR_LAUNCH_UNLOCKS_EXTERNAL_BROWSING,
    DEFAULT_TOR_MANUAL_LAUNCH_DNS_LEAK_WARNING_PRESENT,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_LIVE_CAPABILITY_REACHABLE_BY_DEFAULT,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_MANUAL_COMMAND_BLOCKED_BY_DEFAULT,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_MANUAL_COMMAND_CHECK_COMMAND,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_MANUAL_COMMAND_DECISION,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_MANUAL_COMMAND_DIAGNOSTICS_ONLY,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_MANUAL_COMMAND_ENABLED,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_MANUAL_COMMAND_ENABLED_BY_DEFAULT,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_MANUAL_COMMAND_INERT_BY_DEFAULT,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_MANUAL_COMMAND_INERT_IN_CI,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_MANUAL_COMMAND_LABEL,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_MANUAL_COMMAND_REQUIRES_BINARY_DETECTION,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_MANUAL_COMMAND_REQUIRES_DRY_RUN,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_MANUAL_COMMAND_REQUIRES_EXECUTION_GATE,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_MANUAL_COMMAND_REQUIRES_EXPLICIT_OPT_IN,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_MANUAL_COMMAND_REQUIRES_LAUNCH_COMMAND,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_MANUAL_COMMAND_REQUIRES_OPT_IN_IMPLEMENTATION,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_MANUAL_COMMAND_REQUIRES_PROCESS_SUPERVISION,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_MANUAL_COMMAND_STATE,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_PLANNED_ARGS_LABEL,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_PLANNED_EXECUTABLE_LABEL,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_RAW_PATH_EXPOSED, DEFAULT_TOR_PROCESS_ID_ASSIGNED,
    DEFAULT_TOR_PROCESS_OUTPUT_PARSED, DEFAULT_TOR_PROCESS_RESTART_POLICY_ACTIVE,
    DEFAULT_TOR_PROCESS_SHUTDOWN_SIGNAL_SENT, DEFAULT_TOR_PROCESS_SPAWNED,
    DEFAULT_TOR_PROCESS_STDERR_STREAMED, DEFAULT_TOR_PROCESS_STDOUT_STREAMED,
    DEFAULT_TOR_READINESS_DERIVED_FROM_LIVE_PROCESS, DEFAULT_TOR_SOCKS_PORT_PROBED,
};

use crate::{
    plan_tor_runtime_private_alpha_local_spawn_dry_run,
    plan_tor_runtime_private_alpha_local_spawn_opt_in_implementation, tor_runtime_tests_enabled,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorRuntimePrivateAlphaLocalSpawnManualCommandState {
    ManualCommandScaffoldOnly,
    ExplicitOptInRequired,
    ManualCommandBlockedByDefault,
    ManualValidationRequired,
    InertInCi,
    Unknown,
}

impl TorRuntimePrivateAlphaLocalSpawnManualCommandState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::ManualCommandScaffoldOnly => "manual_command_scaffold_only",
            Self::ExplicitOptInRequired => "explicit_opt_in_required",
            Self::ManualCommandBlockedByDefault => "manual_command_blocked_by_default",
            Self::ManualValidationRequired => "manual_validation_required",
            Self::InertInCi => "inert_in_ci",
            Self::Unknown => "unknown",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorRuntimePrivateAlphaLocalSpawnManualCommandDecision {
    Deny,
    Block,
    ManualCommandScaffoldOnly,
    RequireExplicitPrivateAlphaOptIn,
    AllowFutureManualCommandOnlyAfterManualValidation,
}

impl TorRuntimePrivateAlphaLocalSpawnManualCommandDecision {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Deny => "deny",
            Self::Block => "block",
            Self::ManualCommandScaffoldOnly => "manual_command_scaffold_only",
            Self::RequireExplicitPrivateAlphaOptIn => "require_explicit_private_alpha_opt_in",
            Self::AllowFutureManualCommandOnlyAfterManualValidation => {
                "allow_future_manual_command_only_after_manual_validation"
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorRuntimePrivateAlphaLocalSpawnManualCommandPlaceholderResult {
    pub state: TorRuntimePrivateAlphaLocalSpawnManualCommandState,
    pub decision: TorRuntimePrivateAlphaLocalSpawnManualCommandDecision,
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
pub struct TorRuntimePrivateAlphaLocalSpawnManualCommandDiagnostics {
    pub tor_private_alpha_local_spawn_manual_command_enabled: bool,
    pub tor_private_alpha_local_spawn_manual_command_diagnostics_only: bool,
    pub tor_private_alpha_local_spawn_manual_command_enabled_by_default: bool,
    pub tor_private_alpha_local_spawn_manual_command_state: &'static str,
    pub tor_private_alpha_local_spawn_manual_command_decision: &'static str,
    pub tor_private_alpha_local_spawn_manual_command_requires_explicit_opt_in: bool,
    pub tor_private_alpha_local_spawn_manual_command_requires_opt_in_implementation: bool,
    pub tor_private_alpha_local_spawn_manual_command_requires_dry_run: bool,
    pub tor_private_alpha_local_spawn_manual_command_requires_execution_gate: bool,
    pub tor_private_alpha_local_spawn_manual_command_requires_binary_detection: bool,
    pub tor_private_alpha_local_spawn_manual_command_requires_launch_command: bool,
    pub tor_private_alpha_local_spawn_manual_command_requires_process_supervision: bool,
    pub tor_private_alpha_local_spawn_manual_command_inert_in_ci: bool,
    pub tor_private_alpha_local_spawn_manual_command_inert_by_default: bool,
    pub tor_private_alpha_local_spawn_manual_command_blocked_by_default: bool,
    pub tor_private_alpha_local_spawn_manual_command_label: &'static str,
    pub tor_private_alpha_local_spawn_planned_executable_label: &'static str,
    pub tor_private_alpha_local_spawn_planned_args_label: &'static str,
    pub tor_private_alpha_local_spawn_raw_path_exposed: bool,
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
    pub tor_opt_in_implementation_prerequisite_met: bool,
    pub tor_dry_run_prerequisite_met: bool,
    pub tor_execution_gate_prerequisite_met: bool,
    pub tor_binary_detection_prerequisite_met: bool,
    pub tor_launch_command_prerequisite_met: bool,
    pub tor_process_supervision_prerequisite_met: bool,
    pub tor_private_alpha_local_spawn_manual_command_check_command: &'static str,
}

impl TorRuntimePrivateAlphaLocalSpawnManualCommandDiagnostics {
    pub fn scaffold_defaults() -> Self {
        plan_tor_runtime_private_alpha_local_spawn_manual_command()
    }

    pub fn is_manual_command_scaffold_inert_by_default(&self) -> bool {
        self.tor_private_alpha_local_spawn_manual_command_enabled
            && !self.tor_private_alpha_local_spawn_manual_command_enabled_by_default
            && self.tor_private_alpha_local_spawn_manual_command_diagnostics_only
            && self.tor_private_alpha_local_spawn_manual_command_requires_explicit_opt_in
            && self.tor_private_alpha_local_spawn_manual_command_requires_opt_in_implementation
            && self.tor_private_alpha_local_spawn_manual_command_requires_dry_run
            && self.tor_private_alpha_local_spawn_manual_command_requires_execution_gate
            && self.tor_private_alpha_local_spawn_manual_command_requires_binary_detection
            && self.tor_private_alpha_local_spawn_manual_command_requires_launch_command
            && self.tor_private_alpha_local_spawn_manual_command_requires_process_supervision
            && self.tor_private_alpha_local_spawn_manual_command_inert_in_ci
            && self.tor_private_alpha_local_spawn_manual_command_inert_by_default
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
    }

    pub fn prerequisites_documented_but_command_blocked(&self) -> bool {
        self.tor_private_alpha_local_spawn_manual_command_requires_opt_in_implementation
            && self.tor_private_alpha_local_spawn_manual_command_requires_dry_run
            && self.tor_private_alpha_local_spawn_manual_command_requires_execution_gate
            && self.tor_private_alpha_local_spawn_manual_command_blocked_by_default
            && !self.tor_binary_executed
            && !self.tor_process_spawned
            && !self.tor_private_alpha_local_spawn_live_capability_reachable_by_default
    }
}

pub struct TorRuntimePrivateAlphaLocalSpawnManualCommandScaffold;

impl TorRuntimePrivateAlphaLocalSpawnManualCommandScaffold {
    pub fn evaluate_tor_private_alpha_local_spawn_manual_command_placeholder(
    ) -> TorRuntimePrivateAlphaLocalSpawnManualCommandPlaceholderResult {
        command_only_result(
            TorRuntimePrivateAlphaLocalSpawnManualCommandState::ManualCommandScaffoldOnly,
            TorRuntimePrivateAlphaLocalSpawnManualCommandDecision::ManualCommandScaffoldOnly,
            "tor_private_alpha_local_spawn_manual_command_scaffold_only",
            "Private-alpha local spawn manual command is a planning scaffold; disabled by default.",
        )
    }

    pub fn evaluate_tor_private_alpha_local_spawn_manual_command_prerequisites_placeholder(
    ) -> TorRuntimePrivateAlphaLocalSpawnManualCommandPlaceholderResult {
        command_only_result(
            TorRuntimePrivateAlphaLocalSpawnManualCommandState::ManualCommandBlockedByDefault,
            TorRuntimePrivateAlphaLocalSpawnManualCommandDecision::Block,
            "tor_private_alpha_local_spawn_manual_command_prerequisites_required",
            "Opt-in implementation, dry-run, execution gate, binary detection, launch command, and supervision are prerequisites.",
        )
    }

    pub fn evaluate_tor_private_alpha_local_spawn_manual_command_ci_inertness_placeholder(
    ) -> TorRuntimePrivateAlphaLocalSpawnManualCommandPlaceholderResult {
        command_only_result(
            TorRuntimePrivateAlphaLocalSpawnManualCommandState::InertInCi,
            TorRuntimePrivateAlphaLocalSpawnManualCommandDecision::Deny,
            "tor_private_alpha_local_spawn_manual_command_inert_in_ci",
            "Local spawn manual command remains inert in CI and default runtime.",
        )
    }

    pub fn evaluate_tor_private_alpha_local_spawn_manual_command_process_placeholder(
    ) -> TorRuntimePrivateAlphaLocalSpawnManualCommandPlaceholderResult {
        command_only_result(
            TorRuntimePrivateAlphaLocalSpawnManualCommandState::ManualCommandBlockedByDefault,
            TorRuntimePrivateAlphaLocalSpawnManualCommandDecision::Deny,
            "tor_private_alpha_local_spawn_manual_command_process_denied",
            "Tor process is not spawned by the manual command scaffold.",
        )
    }

    pub fn evaluate_tor_private_alpha_local_spawn_manual_command_unlock_placeholder(
    ) -> TorRuntimePrivateAlphaLocalSpawnManualCommandPlaceholderResult {
        command_only_result(
            TorRuntimePrivateAlphaLocalSpawnManualCommandState::ManualCommandBlockedByDefault,
            TorRuntimePrivateAlphaLocalSpawnManualCommandDecision::Deny,
            "tor_private_alpha_local_spawn_manual_command_unlock_denied",
            "Manual command scaffold does not unlock CEF proxy apply or external browsing.",
        )
    }
}

fn command_only_result(
    state: TorRuntimePrivateAlphaLocalSpawnManualCommandState,
    decision: TorRuntimePrivateAlphaLocalSpawnManualCommandDecision,
    reason_code: &'static str,
    user_safe_message: &'static str,
) -> TorRuntimePrivateAlphaLocalSpawnManualCommandPlaceholderResult {
    TorRuntimePrivateAlphaLocalSpawnManualCommandPlaceholderResult {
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

fn derive_manual_command_state(
    explicit_opt_in: bool,
    opt_in_impl_met: bool,
    dry_run_met: bool,
    execution_gate_met: bool,
    binary_met: bool,
    launch_met: bool,
    supervision_met: bool,
) -> TorRuntimePrivateAlphaLocalSpawnManualCommandState {
    if !explicit_opt_in {
        return TorRuntimePrivateAlphaLocalSpawnManualCommandState::ManualCommandScaffoldOnly;
    }
    if !opt_in_impl_met || !dry_run_met || !execution_gate_met {
        return TorRuntimePrivateAlphaLocalSpawnManualCommandState::ManualCommandBlockedByDefault;
    }
    if !binary_met || !launch_met || !supervision_met {
        return TorRuntimePrivateAlphaLocalSpawnManualCommandState::ManualCommandBlockedByDefault;
    }
    TorRuntimePrivateAlphaLocalSpawnManualCommandState::ManualValidationRequired
}

fn planned_command_label(
    explicit_opt_in: bool,
    prerequisites_met: bool,
) -> (&'static str, &'static str, &'static str) {
    if !explicit_opt_in || !prerequisites_met {
        return (
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_MANUAL_COMMAND_LABEL,
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_PLANNED_EXECUTABLE_LABEL,
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_PLANNED_ARGS_LABEL,
        );
    }
    (
        "planned_manual_spawn_command_label",
        "planned_local_tor_executable_label",
        "planned_ephemeral_profile_args_label",
    )
}

/// Plans private-alpha local spawn manual command labels without spawning Tor.
pub fn plan_tor_runtime_private_alpha_local_spawn_manual_command(
) -> TorRuntimePrivateAlphaLocalSpawnManualCommandDiagnostics {
    let opt_in_impl = plan_tor_runtime_private_alpha_local_spawn_opt_in_implementation();
    let dry_run = plan_tor_runtime_private_alpha_local_spawn_dry_run();

    let opt_in_impl_met = opt_in_impl.tor_private_alpha_local_spawn_opt_in_implementation_enabled
        && opt_in_impl.tor_private_alpha_local_spawn_opt_in_implementation_diagnostics_only
        && opt_in_impl.tor_private_alpha_local_spawn_opt_in_inert_by_default
        && !opt_in_impl.tor_private_alpha_local_spawn_live_capability_reachable_by_default;
    let dry_run_met = dry_run.tor_private_alpha_local_spawn_dry_run_enabled
        && dry_run.tor_private_alpha_local_spawn_dry_run_diagnostics_only
        && !dry_run.tor_private_alpha_local_spawn_raw_path_exposed;
    let execution_gate_met = dry_run.tor_execution_gate_prerequisite_met;
    let binary_met = dry_run.tor_binary_detection_prerequisite_met;
    let launch_met = dry_run.tor_launch_command_prerequisite_met;
    let supervision_met = dry_run.tor_process_supervision_prerequisite_met;
    let explicit_opt_in = tor_runtime_tests_enabled();
    let prerequisites_met = opt_in_impl_met
        && dry_run_met
        && execution_gate_met
        && binary_met
        && launch_met
        && supervision_met;

    let state = derive_manual_command_state(
        explicit_opt_in,
        opt_in_impl_met,
        dry_run_met,
        execution_gate_met,
        binary_met,
        launch_met,
        supervision_met,
    );

    let (command_label, executable_label, args_label) =
        planned_command_label(explicit_opt_in, prerequisites_met);

    TorRuntimePrivateAlphaLocalSpawnManualCommandDiagnostics {
        tor_private_alpha_local_spawn_manual_command_enabled:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_MANUAL_COMMAND_ENABLED,
        tor_private_alpha_local_spawn_manual_command_diagnostics_only:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_MANUAL_COMMAND_DIAGNOSTICS_ONLY,
        tor_private_alpha_local_spawn_manual_command_enabled_by_default:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_MANUAL_COMMAND_ENABLED_BY_DEFAULT,
        tor_private_alpha_local_spawn_manual_command_state: if !explicit_opt_in {
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_MANUAL_COMMAND_STATE
        } else {
            state.as_str()
        },
        tor_private_alpha_local_spawn_manual_command_decision:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_MANUAL_COMMAND_DECISION,
        tor_private_alpha_local_spawn_manual_command_requires_explicit_opt_in:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_MANUAL_COMMAND_REQUIRES_EXPLICIT_OPT_IN,
        tor_private_alpha_local_spawn_manual_command_requires_opt_in_implementation:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_MANUAL_COMMAND_REQUIRES_OPT_IN_IMPLEMENTATION,
        tor_private_alpha_local_spawn_manual_command_requires_dry_run:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_MANUAL_COMMAND_REQUIRES_DRY_RUN,
        tor_private_alpha_local_spawn_manual_command_requires_execution_gate:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_MANUAL_COMMAND_REQUIRES_EXECUTION_GATE,
        tor_private_alpha_local_spawn_manual_command_requires_binary_detection:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_MANUAL_COMMAND_REQUIRES_BINARY_DETECTION,
        tor_private_alpha_local_spawn_manual_command_requires_launch_command:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_MANUAL_COMMAND_REQUIRES_LAUNCH_COMMAND,
        tor_private_alpha_local_spawn_manual_command_requires_process_supervision:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_MANUAL_COMMAND_REQUIRES_PROCESS_SUPERVISION,
        tor_private_alpha_local_spawn_manual_command_inert_in_ci:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_MANUAL_COMMAND_INERT_IN_CI,
        tor_private_alpha_local_spawn_manual_command_inert_by_default:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_MANUAL_COMMAND_INERT_BY_DEFAULT,
        tor_private_alpha_local_spawn_manual_command_blocked_by_default:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_MANUAL_COMMAND_BLOCKED_BY_DEFAULT,
        tor_private_alpha_local_spawn_manual_command_label: command_label,
        tor_private_alpha_local_spawn_planned_executable_label: executable_label,
        tor_private_alpha_local_spawn_planned_args_label: args_label,
        tor_private_alpha_local_spawn_raw_path_exposed:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_RAW_PATH_EXPOSED,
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
        tor_opt_in_implementation_prerequisite_met: opt_in_impl_met,
        tor_dry_run_prerequisite_met: dry_run_met,
        tor_execution_gate_prerequisite_met: execution_gate_met,
        tor_binary_detection_prerequisite_met: binary_met,
        tor_launch_command_prerequisite_met: launch_met,
        tor_process_supervision_prerequisite_met: supervision_met,
        tor_private_alpha_local_spawn_manual_command_check_command:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_MANUAL_COMMAND_CHECK_COMMAND,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::runtime::BINARY_ENV_VAR;
    use crate::test_env_lock::{env_test_lock, ClearedTorRuntimeTestEnv};

    #[test]
    fn private_alpha_local_spawn_manual_command_remains_inert_by_default() {
        let _env = ClearedTorRuntimeTestEnv::new();

        let command = TorRuntimePrivateAlphaLocalSpawnManualCommandDiagnostics::scaffold_defaults();
        assert!(command.is_manual_command_scaffold_inert_by_default());
        assert!(command.prerequisites_documented_but_command_blocked());
        assert!(!command.tor_private_alpha_local_spawn_manual_command_enabled_by_default);
        assert!(command.tor_private_alpha_local_spawn_manual_command_diagnostics_only);
        assert!(command.tor_private_alpha_local_spawn_manual_command_requires_explicit_opt_in);
        assert!(
            command.tor_private_alpha_local_spawn_manual_command_requires_opt_in_implementation
        );
        assert!(command.tor_private_alpha_local_spawn_manual_command_requires_dry_run);
        assert!(command.tor_private_alpha_local_spawn_manual_command_requires_execution_gate);
        assert!(command.tor_private_alpha_local_spawn_manual_command_requires_binary_detection);
        assert!(command.tor_private_alpha_local_spawn_manual_command_requires_launch_command);
        assert!(command.tor_private_alpha_local_spawn_manual_command_requires_process_supervision);
        assert!(command.tor_private_alpha_local_spawn_manual_command_inert_in_ci);
        assert!(command.tor_private_alpha_local_spawn_manual_command_inert_by_default);
        assert!(command.tor_private_alpha_local_spawn_manual_command_blocked_by_default);
        assert!(!command.tor_private_alpha_local_spawn_raw_path_exposed);
        assert!(!command.tor_private_alpha_local_spawn_live_capability_reachable_by_default);
        assert!(!command.tor_binary_executed);
        assert!(!command.tor_process_spawned);
        assert!(!command.tor_process_id_assigned);
        assert!(!command.tor_process_stdout_streamed);
        assert!(!command.tor_process_stderr_streamed);
        assert!(!command.tor_process_output_parsed);
        assert!(!command.tor_bootstrap_progress_parsed);
        assert!(!command.tor_readiness_derived_from_live_process);
        assert!(!command.tor_control_port_used);
        assert!(!command.tor_control_port_queried);
        assert!(!command.tor_socks_port_probed);
        assert!(!command.cef_proxy_apply_performed);
        assert!(!command.external_browsing_unlocked);
        assert_eq!(
            command.tor_private_alpha_local_spawn_manual_command_state,
            "manual_command_scaffold_only"
        );
        assert_eq!(
            command.tor_private_alpha_local_spawn_manual_command_decision,
            "manual_command_scaffold_only"
        );
        assert_eq!(
            command.tor_private_alpha_local_spawn_manual_command_label,
            "not_planned"
        );
        assert_eq!(
            command.tor_private_alpha_local_spawn_planned_executable_label,
            "not_planned"
        );
        assert_eq!(
            command.tor_private_alpha_local_spawn_planned_args_label,
            "not_planned"
        );
        assert_eq!(
            command.tor_private_alpha_local_spawn_manual_command_check_command,
            "tor-runtime-private-alpha-local-spawn-manual-command-check"
        );
        assert!(!DEFAULT_TOR_PROCESS_RESTART_POLICY_ACTIVE);
        assert!(!DEFAULT_TOR_PROCESS_SHUTDOWN_SIGNAL_SENT);
    }

    #[test]
    fn placeholder_evaluators_remain_command_scaffold_only_without_spawn() {
        let command = TorRuntimePrivateAlphaLocalSpawnManualCommandScaffold::evaluate_tor_private_alpha_local_spawn_manual_command_placeholder();
        assert!(!command.raw_path_exposed);
        assert!(!command.live_capability_reachable);
        assert!(!command.spawn_allowed);
        assert_eq!(
            command.decision,
            TorRuntimePrivateAlphaLocalSpawnManualCommandDecision::ManualCommandScaffoldOnly
        );

        let ci = TorRuntimePrivateAlphaLocalSpawnManualCommandScaffold::evaluate_tor_private_alpha_local_spawn_manual_command_ci_inertness_placeholder();
        assert!(!ci.spawn_allowed);
        assert_eq!(
            ci.state,
            TorRuntimePrivateAlphaLocalSpawnManualCommandState::InertInCi
        );

        let process = TorRuntimePrivateAlphaLocalSpawnManualCommandScaffold::evaluate_tor_private_alpha_local_spawn_manual_command_process_placeholder();
        assert!(!process.process_spawned);
        assert!(!process.process_id_assigned);

        let unlock = TorRuntimePrivateAlphaLocalSpawnManualCommandScaffold::evaluate_tor_private_alpha_local_spawn_manual_command_unlock_placeholder();
        assert!(!unlock.cef_proxy_apply_performed);
        assert!(!unlock.external_browsing_unlocked);
    }

    #[test]
    fn manual_command_blocked_when_prerequisites_met_and_opted_in() {
        let _lock = env_test_lock();
        let original_binary = std::env::var(BINARY_ENV_VAR).ok();
        let temp = std::env::temp_dir().join(format!(
            "ltor-local-spawn-manual-command-{}",
            std::process::id()
        ));
        std::fs::write(&temp, b"").expect("temp file");
        std::env::set_var(BINARY_ENV_VAR, temp.to_string_lossy().as_ref());
        std::env::set_var("LTOR_RUN_TOR_RUNTIME_TESTS", "1");

        let command = plan_tor_runtime_private_alpha_local_spawn_manual_command();

        std::env::remove_var("LTOR_RUN_TOR_RUNTIME_TESTS");
        match original_binary {
            Some(value) => std::env::set_var(BINARY_ENV_VAR, value),
            None => std::env::remove_var(BINARY_ENV_VAR),
        }
        let _ = std::fs::remove_file(temp);

        assert!(command.tor_opt_in_implementation_prerequisite_met);
        assert!(command.tor_dry_run_prerequisite_met);
        assert!(command.tor_execution_gate_prerequisite_met);
        assert!(command.tor_binary_detection_prerequisite_met);
        assert!(command.tor_launch_command_prerequisite_met);
        assert!(command.tor_process_supervision_prerequisite_met);
        assert_eq!(
            command.tor_private_alpha_local_spawn_manual_command_state,
            "manual_validation_required"
        );
        assert_eq!(
            command.tor_private_alpha_local_spawn_manual_command_label,
            "planned_manual_spawn_command_label"
        );
        assert_eq!(
            command.tor_private_alpha_local_spawn_planned_executable_label,
            "planned_local_tor_executable_label"
        );
        assert_eq!(
            command.tor_private_alpha_local_spawn_planned_args_label,
            "planned_ephemeral_profile_args_label"
        );
        assert!(command.tor_private_alpha_local_spawn_manual_command_blocked_by_default);
        assert!(!command.tor_private_alpha_local_spawn_live_capability_reachable_by_default);
        assert!(!command.tor_binary_executed);
        assert!(!command.tor_process_spawned);
    }
}
