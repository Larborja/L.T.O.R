//! Tor runtime private-alpha local spawn dry-run (diagnostics/check-only).
//!
//! Models exactly what a future local Tor process spawn would do without executing or
//! spawning Tor. Does **not** connect, observe a live process, parse output, query the
//! control port, probe SOCKS, apply CEF proxy settings, or unlock external browsing.

use ltor_core::{
    DEFAULT_CEF_PROXY_APPLY_PERFORMED, DEFAULT_CLEARNET_FALLBACK_ALLOWED,
    DEFAULT_PROXY_BYPASS_ALLOWED, DEFAULT_TOR_BINARY_EXECUTED,
    DEFAULT_TOR_BOOTSTRAP_PROGRESS_PARSED, DEFAULT_TOR_CONTROL_PORT_QUERIED,
    DEFAULT_TOR_CONTROL_PORT_USED, DEFAULT_TOR_DNS_LEAK_TEST_PERFORMED,
    DEFAULT_TOR_LAUNCH_NETWORK_VALIDATION_PERFORMED, DEFAULT_TOR_LAUNCH_UNLOCKS_EXTERNAL_BROWSING,
    DEFAULT_TOR_MANUAL_LAUNCH_DNS_LEAK_WARNING_PRESENT,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_DRY_RUN_CHECK_COMMAND,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_DRY_RUN_DECISION,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_DRY_RUN_DIAGNOSTICS_ONLY,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_DRY_RUN_ENABLED,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_DRY_RUN_ENABLED_BY_DEFAULT,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_DRY_RUN_STATE,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_PLANNED_ARGS_LABEL,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_PLANNED_EXECUTABLE_LABEL,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_RAW_PATH_EXPOSED,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_REQUIRES_BINARY_DETECTION,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_REQUIRES_EXECUTION_GATE,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_REQUIRES_EXPLICIT_OPT_IN,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_REQUIRES_LAUNCH_COMMAND,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_REQUIRES_PROCESS_SUPERVISION,
    DEFAULT_TOR_PROCESS_ID_ASSIGNED, DEFAULT_TOR_PROCESS_OUTPUT_PARSED,
    DEFAULT_TOR_PROCESS_RESTART_POLICY_ACTIVE, DEFAULT_TOR_PROCESS_SHUTDOWN_SIGNAL_SENT,
    DEFAULT_TOR_PROCESS_SPAWNED, DEFAULT_TOR_PROCESS_STDERR_STREAMED,
    DEFAULT_TOR_PROCESS_STDOUT_STREAMED, DEFAULT_TOR_READINESS_DERIVED_FROM_LIVE_PROCESS,
    DEFAULT_TOR_SOCKS_PORT_PROBED,
};

use crate::{
    plan_tor_opt_in_launch_command, plan_tor_runtime_local_binary_detection,
    plan_tor_runtime_opt_in_process_supervision,
    plan_tor_runtime_private_alpha_local_execution_gate, tor_runtime_tests_enabled,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorRuntimePrivateAlphaLocalSpawnDryRunState {
    DryRunOnly,
    ExplicitOptInRequired,
    ExecutionGateRequired,
    SpawnBlockedByDefault,
    ManualValidationRequired,
    Unknown,
}

impl TorRuntimePrivateAlphaLocalSpawnDryRunState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::DryRunOnly => "dry_run_only",
            Self::ExplicitOptInRequired => "explicit_opt_in_required",
            Self::ExecutionGateRequired => "execution_gate_required",
            Self::SpawnBlockedByDefault => "spawn_blocked_by_default",
            Self::ManualValidationRequired => "manual_validation_required",
            Self::Unknown => "unknown",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorRuntimePrivateAlphaLocalSpawnDryRunDecision {
    Deny,
    Block,
    DiagnosticsOnly,
    RequireExplicitPrivateAlphaOptIn,
    AllowFutureSpawnOnlyAfterManualValidation,
}

impl TorRuntimePrivateAlphaLocalSpawnDryRunDecision {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Deny => "deny",
            Self::Block => "block",
            Self::DiagnosticsOnly => "diagnostics_only",
            Self::RequireExplicitPrivateAlphaOptIn => "require_explicit_private_alpha_opt_in",
            Self::AllowFutureSpawnOnlyAfterManualValidation => {
                "allow_future_spawn_only_after_manual_validation"
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorRuntimePrivateAlphaLocalSpawnDryRunPlaceholderResult {
    pub state: TorRuntimePrivateAlphaLocalSpawnDryRunState,
    pub decision: TorRuntimePrivateAlphaLocalSpawnDryRunDecision,
    pub reason_code: &'static str,
    pub user_safe_message: &'static str,
    pub placeholder_only: bool,
    pub raw_path_exposed: bool,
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
pub struct TorRuntimePrivateAlphaLocalSpawnDryRunDiagnostics {
    pub tor_private_alpha_local_spawn_dry_run_enabled: bool,
    pub tor_private_alpha_local_spawn_dry_run_diagnostics_only: bool,
    pub tor_private_alpha_local_spawn_dry_run_enabled_by_default: bool,
    pub tor_private_alpha_local_spawn_dry_run_state: &'static str,
    pub tor_private_alpha_local_spawn_dry_run_decision: &'static str,
    pub tor_private_alpha_local_spawn_requires_explicit_opt_in: bool,
    pub tor_private_alpha_local_spawn_requires_execution_gate: bool,
    pub tor_private_alpha_local_spawn_requires_binary_detection: bool,
    pub tor_private_alpha_local_spawn_requires_launch_command: bool,
    pub tor_private_alpha_local_spawn_requires_process_supervision: bool,
    pub tor_private_alpha_local_spawn_planned_executable_label: &'static str,
    pub tor_private_alpha_local_spawn_planned_args_label: &'static str,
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
    pub tor_execution_gate_prerequisite_met: bool,
    pub tor_binary_detection_prerequisite_met: bool,
    pub tor_launch_command_prerequisite_met: bool,
    pub tor_process_supervision_prerequisite_met: bool,
    pub tor_private_alpha_local_spawn_dry_run_check_command: &'static str,
}

impl TorRuntimePrivateAlphaLocalSpawnDryRunDiagnostics {
    pub fn scaffold_defaults() -> Self {
        plan_tor_runtime_private_alpha_local_spawn_dry_run()
    }

    pub fn is_dry_run_only_and_inert_by_default(&self) -> bool {
        self.tor_private_alpha_local_spawn_dry_run_enabled
            && !self.tor_private_alpha_local_spawn_dry_run_enabled_by_default
            && self.tor_private_alpha_local_spawn_dry_run_diagnostics_only
            && self.tor_private_alpha_local_spawn_requires_explicit_opt_in
            && self.tor_private_alpha_local_spawn_requires_execution_gate
            && self.tor_private_alpha_local_spawn_requires_binary_detection
            && self.tor_private_alpha_local_spawn_requires_launch_command
            && self.tor_private_alpha_local_spawn_requires_process_supervision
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
            && label_has_no_raw_path(self.tor_private_alpha_local_spawn_planned_executable_label)
            && label_has_no_raw_path(self.tor_private_alpha_local_spawn_planned_args_label)
    }

    pub fn prerequisites_documented_but_spawn_blocked(&self) -> bool {
        self.tor_private_alpha_local_spawn_requires_binary_detection
            && self.tor_private_alpha_local_spawn_requires_launch_command
            && self.tor_private_alpha_local_spawn_requires_process_supervision
            && !self.tor_binary_executed
            && !self.tor_process_spawned
    }
}

pub struct TorRuntimePrivateAlphaLocalSpawnDryRunScaffold;

impl TorRuntimePrivateAlphaLocalSpawnDryRunScaffold {
    pub fn evaluate_tor_private_alpha_local_spawn_dry_run_placeholder(
    ) -> TorRuntimePrivateAlphaLocalSpawnDryRunPlaceholderResult {
        dry_run_only_result(
            TorRuntimePrivateAlphaLocalSpawnDryRunState::DryRunOnly,
            TorRuntimePrivateAlphaLocalSpawnDryRunDecision::DiagnosticsOnly,
            "tor_private_alpha_local_spawn_dry_run_only",
            "Private-alpha local spawn dry-run is scaffold-only and disabled by default.",
        )
    }

    pub fn evaluate_tor_private_alpha_local_spawn_prerequisites_placeholder(
    ) -> TorRuntimePrivateAlphaLocalSpawnDryRunPlaceholderResult {
        dry_run_only_result(
            TorRuntimePrivateAlphaLocalSpawnDryRunState::ExecutionGateRequired,
            TorRuntimePrivateAlphaLocalSpawnDryRunDecision::DiagnosticsOnly,
            "tor_private_alpha_local_spawn_prerequisites_required",
            "Execution gate, binary detection, launch command, and supervision are prerequisites.",
        )
    }

    pub fn evaluate_tor_private_alpha_local_spawn_command_placeholder(
    ) -> TorRuntimePrivateAlphaLocalSpawnDryRunPlaceholderResult {
        dry_run_only_result(
            TorRuntimePrivateAlphaLocalSpawnDryRunState::SpawnBlockedByDefault,
            TorRuntimePrivateAlphaLocalSpawnDryRunDecision::Block,
            "tor_private_alpha_local_spawn_command_labels_only",
            "Planned executable and args are label-only; no raw paths are exposed.",
        )
    }

    pub fn evaluate_tor_private_alpha_local_spawn_process_placeholder(
    ) -> TorRuntimePrivateAlphaLocalSpawnDryRunPlaceholderResult {
        dry_run_only_result(
            TorRuntimePrivateAlphaLocalSpawnDryRunState::SpawnBlockedByDefault,
            TorRuntimePrivateAlphaLocalSpawnDryRunDecision::Deny,
            "tor_private_alpha_local_spawn_process_denied",
            "Tor process is not spawned by the local spawn dry-run scaffold.",
        )
    }

    pub fn evaluate_tor_private_alpha_local_spawn_unlock_placeholder(
    ) -> TorRuntimePrivateAlphaLocalSpawnDryRunPlaceholderResult {
        dry_run_only_result(
            TorRuntimePrivateAlphaLocalSpawnDryRunState::SpawnBlockedByDefault,
            TorRuntimePrivateAlphaLocalSpawnDryRunDecision::Deny,
            "tor_private_alpha_local_spawn_unlock_denied",
            "Local spawn dry-run does not unlock CEF proxy apply or external browsing.",
        )
    }
}

fn dry_run_only_result(
    state: TorRuntimePrivateAlphaLocalSpawnDryRunState,
    decision: TorRuntimePrivateAlphaLocalSpawnDryRunDecision,
    reason_code: &'static str,
    user_safe_message: &'static str,
) -> TorRuntimePrivateAlphaLocalSpawnDryRunPlaceholderResult {
    TorRuntimePrivateAlphaLocalSpawnDryRunPlaceholderResult {
        state,
        decision,
        reason_code,
        user_safe_message,
        placeholder_only: true,
        raw_path_exposed: false,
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

fn label_has_no_raw_path(label: &str) -> bool {
    !label.contains('/')
        && !label.contains('\\')
        && !label.contains("..")
        && !label.starts_with('~')
}

fn execution_gate_prerequisites_met(
    gate: &crate::TorRuntimePrivateAlphaLocalExecutionGateDiagnostics,
) -> bool {
    gate.tor_local_execution_design_reviewed
        && gate.tor_binary_detection_prerequisite_met
        && gate.tor_launch_command_prerequisite_met
        && gate.tor_process_supervision_prerequisite_met
}

fn planned_executable_label(binary_met: bool, explicit_opt_in: bool) -> &'static str {
    if !explicit_opt_in {
        return DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_PLANNED_EXECUTABLE_LABEL;
    }
    if binary_met {
        "planned_local_tor_executable_label"
    } else {
        "binary_detection_required"
    }
}

fn planned_args_label(binary_met: bool, launch_met: bool, explicit_opt_in: bool) -> &'static str {
    if !explicit_opt_in {
        return DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_PLANNED_ARGS_LABEL;
    }
    if !binary_met {
        return "binary_detection_required";
    }
    if launch_met {
        "planned_ephemeral_profile_args_label"
    } else {
        "launch_command_required"
    }
}

fn derive_spawn_state(
    explicit_opt_in: bool,
    execution_gate_met: bool,
    binary_met: bool,
    launch_met: bool,
    supervision_met: bool,
) -> TorRuntimePrivateAlphaLocalSpawnDryRunState {
    if !explicit_opt_in {
        return TorRuntimePrivateAlphaLocalSpawnDryRunState::DryRunOnly;
    }
    if !execution_gate_met {
        return TorRuntimePrivateAlphaLocalSpawnDryRunState::ExecutionGateRequired;
    }
    if !binary_met || !launch_met || !supervision_met {
        return TorRuntimePrivateAlphaLocalSpawnDryRunState::SpawnBlockedByDefault;
    }
    TorRuntimePrivateAlphaLocalSpawnDryRunState::ManualValidationRequired
}

/// Plans private-alpha local spawn dry-run labels without executing or spawning Tor.
pub fn plan_tor_runtime_private_alpha_local_spawn_dry_run(
) -> TorRuntimePrivateAlphaLocalSpawnDryRunDiagnostics {
    let gate = plan_tor_runtime_private_alpha_local_execution_gate();
    let binary = plan_tor_runtime_local_binary_detection();
    let command = plan_tor_opt_in_launch_command();
    let supervision = plan_tor_runtime_opt_in_process_supervision();

    let execution_gate_met = execution_gate_prerequisites_met(&gate);
    let binary_met =
        binary.tor_local_binary_detection_enabled && binary.tor_binary_path_label == "detected";
    let launch_met = command.tor_opt_in_launch_command_scaffold_enabled;
    let supervision_met = supervision.tor_opt_in_process_supervision_state == "supervision_planned";
    let explicit_opt_in = tor_runtime_tests_enabled();

    let state = derive_spawn_state(
        explicit_opt_in,
        execution_gate_met,
        binary_met,
        launch_met,
        supervision_met,
    );

    let executable_label = planned_executable_label(binary_met, explicit_opt_in);
    let args_label = planned_args_label(binary_met, launch_met, explicit_opt_in);

    TorRuntimePrivateAlphaLocalSpawnDryRunDiagnostics {
        tor_private_alpha_local_spawn_dry_run_enabled:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_DRY_RUN_ENABLED,
        tor_private_alpha_local_spawn_dry_run_diagnostics_only:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_DRY_RUN_DIAGNOSTICS_ONLY,
        tor_private_alpha_local_spawn_dry_run_enabled_by_default:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_DRY_RUN_ENABLED_BY_DEFAULT,
        tor_private_alpha_local_spawn_dry_run_state: if !explicit_opt_in {
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_DRY_RUN_STATE
        } else {
            state.as_str()
        },
        tor_private_alpha_local_spawn_dry_run_decision:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_DRY_RUN_DECISION,
        tor_private_alpha_local_spawn_requires_explicit_opt_in:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_REQUIRES_EXPLICIT_OPT_IN,
        tor_private_alpha_local_spawn_requires_execution_gate:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_REQUIRES_EXECUTION_GATE,
        tor_private_alpha_local_spawn_requires_binary_detection:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_REQUIRES_BINARY_DETECTION,
        tor_private_alpha_local_spawn_requires_launch_command:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_REQUIRES_LAUNCH_COMMAND,
        tor_private_alpha_local_spawn_requires_process_supervision:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_REQUIRES_PROCESS_SUPERVISION,
        tor_private_alpha_local_spawn_planned_executable_label: executable_label,
        tor_private_alpha_local_spawn_planned_args_label: args_label,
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
        tor_execution_gate_prerequisite_met: execution_gate_met,
        tor_binary_detection_prerequisite_met: binary_met,
        tor_launch_command_prerequisite_met: launch_met,
        tor_process_supervision_prerequisite_met: supervision_met,
        tor_private_alpha_local_spawn_dry_run_check_command:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_SPAWN_DRY_RUN_CHECK_COMMAND,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::runtime::BINARY_ENV_VAR;
    use crate::test_env_lock::{env_test_lock, ClearedTorRuntimeTestEnv};

    #[test]
    fn private_alpha_local_spawn_dry_run_remains_inert_by_default() {
        let _env = ClearedTorRuntimeTestEnv::new();

        let dry_run = TorRuntimePrivateAlphaLocalSpawnDryRunDiagnostics::scaffold_defaults();
        assert!(dry_run.is_dry_run_only_and_inert_by_default());
        assert!(dry_run.prerequisites_documented_but_spawn_blocked());
        assert!(!dry_run.tor_private_alpha_local_spawn_dry_run_enabled_by_default);
        assert!(dry_run.tor_private_alpha_local_spawn_dry_run_diagnostics_only);
        assert!(dry_run.tor_private_alpha_local_spawn_requires_explicit_opt_in);
        assert!(dry_run.tor_private_alpha_local_spawn_requires_execution_gate);
        assert!(dry_run.tor_private_alpha_local_spawn_requires_binary_detection);
        assert!(dry_run.tor_private_alpha_local_spawn_requires_launch_command);
        assert!(dry_run.tor_private_alpha_local_spawn_requires_process_supervision);
        assert!(!dry_run.tor_private_alpha_local_spawn_raw_path_exposed);
        assert!(!dry_run.tor_binary_executed);
        assert!(!dry_run.tor_process_spawned);
        assert!(!dry_run.tor_process_id_assigned);
        assert!(!dry_run.tor_process_stdout_streamed);
        assert!(!dry_run.tor_process_stderr_streamed);
        assert!(!dry_run.tor_process_output_parsed);
        assert!(!dry_run.tor_bootstrap_progress_parsed);
        assert!(!dry_run.tor_readiness_derived_from_live_process);
        assert!(!dry_run.tor_control_port_used);
        assert!(!dry_run.tor_control_port_queried);
        assert!(!dry_run.tor_socks_port_probed);
        assert!(!dry_run.cef_proxy_apply_performed);
        assert!(!dry_run.external_browsing_unlocked);
        assert_eq!(
            dry_run.tor_private_alpha_local_spawn_dry_run_state,
            "dry_run_only"
        );
        assert_eq!(
            dry_run.tor_private_alpha_local_spawn_dry_run_decision,
            "diagnostics_only"
        );
        assert_eq!(
            dry_run.tor_private_alpha_local_spawn_planned_executable_label,
            "not_planned"
        );
        assert_eq!(
            dry_run.tor_private_alpha_local_spawn_planned_args_label,
            "not_planned"
        );
        assert_eq!(
            dry_run.tor_private_alpha_local_spawn_dry_run_check_command,
            "tor-runtime-private-alpha-local-spawn-dry-run-check"
        );
        assert!(!DEFAULT_TOR_PROCESS_RESTART_POLICY_ACTIVE);
        assert!(!DEFAULT_TOR_PROCESS_SHUTDOWN_SIGNAL_SENT);
    }

    #[test]
    fn placeholder_evaluators_remain_dry_run_only_without_spawn() {
        let dry_run =
            TorRuntimePrivateAlphaLocalSpawnDryRunScaffold::evaluate_tor_private_alpha_local_spawn_dry_run_placeholder(
            );
        assert!(!dry_run.raw_path_exposed);
        assert!(!dry_run.spawn_allowed);
        assert_eq!(
            dry_run.decision,
            TorRuntimePrivateAlphaLocalSpawnDryRunDecision::DiagnosticsOnly
        );

        let command =
            TorRuntimePrivateAlphaLocalSpawnDryRunScaffold::evaluate_tor_private_alpha_local_spawn_command_placeholder(
            );
        assert!(!command.raw_path_exposed);
        assert_eq!(
            command.decision,
            TorRuntimePrivateAlphaLocalSpawnDryRunDecision::Block
        );

        let process =
            TorRuntimePrivateAlphaLocalSpawnDryRunScaffold::evaluate_tor_private_alpha_local_spawn_process_placeholder(
            );
        assert!(!process.process_spawned);
        assert!(!process.process_id_assigned);

        let unlock =
            TorRuntimePrivateAlphaLocalSpawnDryRunScaffold::evaluate_tor_private_alpha_local_spawn_unlock_placeholder(
            );
        assert!(!unlock.cef_proxy_apply_performed);
        assert!(!unlock.external_browsing_unlocked);
    }

    #[test]
    fn spawn_labels_planned_when_prerequisites_met_and_opted_in() {
        let _lock = env_test_lock();
        let original_binary = std::env::var(BINARY_ENV_VAR).ok();
        let temp =
            std::env::temp_dir().join(format!("ltor-local-spawn-dry-run-{}", std::process::id()));
        std::fs::write(&temp, b"").expect("temp file");
        std::env::set_var(BINARY_ENV_VAR, temp.to_string_lossy().as_ref());
        std::env::set_var("LTOR_RUN_TOR_RUNTIME_TESTS", "1");

        let dry_run = plan_tor_runtime_private_alpha_local_spawn_dry_run();

        std::env::remove_var("LTOR_RUN_TOR_RUNTIME_TESTS");
        match original_binary {
            Some(value) => std::env::set_var(BINARY_ENV_VAR, value),
            None => std::env::remove_var(BINARY_ENV_VAR),
        }
        let _ = std::fs::remove_file(temp);

        assert!(dry_run.tor_execution_gate_prerequisite_met);
        assert!(dry_run.tor_binary_detection_prerequisite_met);
        assert!(dry_run.tor_launch_command_prerequisite_met);
        assert!(dry_run.tor_process_supervision_prerequisite_met);
        assert_eq!(
            dry_run.tor_private_alpha_local_spawn_dry_run_state,
            "manual_validation_required"
        );
        assert_eq!(
            dry_run.tor_private_alpha_local_spawn_planned_executable_label,
            "planned_local_tor_executable_label"
        );
        assert_eq!(
            dry_run.tor_private_alpha_local_spawn_planned_args_label,
            "planned_ephemeral_profile_args_label"
        );
        assert!(!dry_run.tor_private_alpha_local_spawn_raw_path_exposed);
        assert!(label_has_no_raw_path(
            dry_run.tor_private_alpha_local_spawn_planned_executable_label
        ));
        assert!(label_has_no_raw_path(
            dry_run.tor_private_alpha_local_spawn_planned_args_label
        ));
        assert!(!dry_run.tor_binary_executed);
        assert!(!dry_run.tor_process_spawned);
    }
}
