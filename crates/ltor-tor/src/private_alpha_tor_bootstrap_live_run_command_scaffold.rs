//! Private-alpha Tor bootstrap live-run command scaffold (diagnostics / gated command planning).
//!
//! Provides a repo-supported evaluation surface for a human-attended Tor **daemon** bootstrap run
//! command. Plan mode never spawns Tor. Execute mode delegates to the gated live-run execution
//! scaffold, which remains unreachable from CI/default runtime and is compiled out of test builds.
//! This module itself does **not** call `Command::spawn`, query the control port, probe SOCKS,
//! apply CEF proxy settings, launch the CEF app, or unlock browsing.

use ltor_core::{
    DEFAULT_CEF_PROXY_APPLY_PERFORMED, DEFAULT_CLEARNET_FALLBACK_ALLOWED,
    DEFAULT_PROXY_BYPASS_ALLOWED, DEFAULT_TOR_CONTROL_PORT_QUERIED, DEFAULT_TOR_CONTROL_PORT_USED,
    DEFAULT_TOR_LAUNCH_UNLOCKS_EXTERNAL_BROWSING,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_COMMAND_SCAFFOLD_AUTHORIZES_BROWSING,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_COMMAND_SCAFFOLD_AUTHORIZES_CEF_PROXY_APPLY,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_COMMAND_SCAFFOLD_BOOTSTRAP_ATTEMPT_ENV_VAR,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_COMMAND_SCAFFOLD_CALLED_BY_DEFAULT,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_COMMAND_SCAFFOLD_CALLED_IN_CI,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_COMMAND_SCAFFOLD_CHECK_COMMAND,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_COMMAND_SCAFFOLD_COMPOSES_LIVE_ENABLE,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_COMMAND_SCAFFOLD_DECISION,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_COMMAND_SCAFFOLD_DIAGNOSTICS_ONLY,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_COMMAND_SCAFFOLD_DOC,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_COMMAND_SCAFFOLD_ENABLED,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_COMMAND_SCAFFOLD_ENABLED_BY_DEFAULT,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_COMMAND_SCAFFOLD_EXECUTE_BLOCKER,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_COMMAND_SCAFFOLD_FIXED_COMMAND_SHAPE,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_COMMAND_SCAFFOLD_FUTURE_BRANCH_RECOMMENDATION,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_COMMAND_SCAFFOLD_LIVE_BOOTSTRAP_EXECUTED,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_COMMAND_SCAFFOLD_LIVE_ENABLE_ENV_VAR,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_COMMAND_SCAFFOLD_PUBLIC_RELEASE_READY,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_COMMAND_SCAFFOLD_REQUIRES_BOOTSTRAP_ATTEMPT_GATE,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_COMMAND_SCAFFOLD_REQUIRES_EXPLICIT_OPT_IN,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_COMMAND_SCAFFOLD_REQUIRES_LIVE_ENABLE_GATE,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_COMMAND_SCAFFOLD_REQUIRES_LIVE_SPAWN_EXECUTE,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_COMMAND_SCAFFOLD_REQUIRES_MANUAL_VALIDATION,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_COMMAND_SCAFFOLD_STATE,
    DEFAULT_TOR_SOCKS_PORT_PROBED,
};

use crate::private_alpha_tor_bootstrap_live_enable_scaffold::{
    evaluate_private_alpha_tor_bootstrap_live_enable_plan,
    PrivateAlphaTorBootstrapLiveEnablePlanRequest,
    TorRuntimePrivateAlphaTorBootstrapLiveEnablePlanResult,
};
use crate::private_alpha_tor_daemon_lifecycle_scaffold::{
    planned_private_alpha_tor_daemon_command_shape, PlannedPrivateAlphaTorDaemonCommand,
};
use crate::tor_runtime_tests_enabled;

/// Classification states for the repo-supported bootstrap live-run command.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorRuntimePrivateAlphaTorBootstrapLiveRunCommandState {
    LiveRunCommandNotConfigured,
    LiveRunCommandGatedBlocked,
    LiveRunCommandCiBlocked,
    LiveRunCommandPlanned,
    LiveRunExecuteDelegatedToExecutionScaffold,
    LiveBootstrapNotStarted,
}

impl TorRuntimePrivateAlphaTorBootstrapLiveRunCommandState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::LiveRunCommandNotConfigured => "live_run_command_not_configured",
            Self::LiveRunCommandGatedBlocked => "live_run_command_gated_blocked",
            Self::LiveRunCommandCiBlocked => "live_run_command_ci_blocked",
            Self::LiveRunCommandPlanned => "live_run_command_planned",
            Self::LiveRunExecuteDelegatedToExecutionScaffold => {
                "live_run_execute_delegated_to_execution_scaffold"
            }
            Self::LiveBootstrapNotStarted => "live_bootstrap_not_started",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorRuntimePrivateAlphaTorBootstrapLiveRunCommandScaffoldState {
    LiveRunCommandScaffoldOnly,
    ExplicitOptInRequired,
    LiveSpawnExecuteRequired,
    BootstrapAttemptGateRequired,
    ManualValidationRequired,
    LiveEnableGateRequired,
    LiveEnablePlanIncomplete,
    LiveCommandPlannedExecutionScaffolded,
    NotReadyForBrowsing,
    InertInCi,
}

impl TorRuntimePrivateAlphaTorBootstrapLiveRunCommandScaffoldState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::LiveRunCommandScaffoldOnly => "live_run_command_scaffold_only",
            Self::ExplicitOptInRequired => "explicit_opt_in_required",
            Self::LiveSpawnExecuteRequired => "live_spawn_execute_required",
            Self::BootstrapAttemptGateRequired => "bootstrap_attempt_gate_required",
            Self::ManualValidationRequired => "manual_validation_required",
            Self::LiveEnableGateRequired => "live_enable_gate_required",
            Self::LiveEnablePlanIncomplete => "live_enable_plan_incomplete",
            Self::LiveCommandPlannedExecutionScaffolded => {
                "live_command_planned_execution_scaffolded"
            }
            Self::NotReadyForBrowsing => "not_ready_for_browsing",
            Self::InertInCi => "inert_in_ci",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorRuntimePrivateAlphaTorBootstrapLiveRunCommandScaffoldDecision {
    Deny,
    Block,
    LiveRunCommandScaffoldOnly,
    ExplicitOptInRequired,
    LiveCommandPlannedExecutionScaffolded,
    NotReadyForBrowsing,
    CiBlocked,
}

impl TorRuntimePrivateAlphaTorBootstrapLiveRunCommandScaffoldDecision {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Deny => "deny",
            Self::Block => "block",
            Self::LiveRunCommandScaffoldOnly => "live_run_command_scaffold_only",
            Self::ExplicitOptInRequired => "explicit_opt_in_required",
            Self::LiveCommandPlannedExecutionScaffolded => {
                "live_command_planned_execution_scaffolded"
            }
            Self::NotReadyForBrowsing => "not_ready_for_browsing",
            Self::CiBlocked => "ci_blocked",
        }
    }
}

/// Inputs for planning / blocked-execute evaluation. Never starts Tor here.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PrivateAlphaTorBootstrapLiveRunCommandRequest {
    pub explicit_opt_in: bool,
    pub live_spawn_execute: bool,
    pub bootstrap_attempt_gate: bool,
    pub manual_validation_acknowledged: bool,
    pub live_enable_gate: bool,
    pub ci_environment: bool,
    pub developer_binary_configured: bool,
    pub data_dir_contains_ltor_tor_runtime: bool,
    pub socks_host_is_loopback: bool,
    pub socks_port_is_9050: bool,
    pub control_port_unset: bool,
    pub cef_proxy_apply_env_unset: bool,
    pub owned_child_process_handle_modeled: bool,
    pub data_dir_path_synthetic: String,
    pub developer_binary_path: Option<String>,
}

/// Result of plan or blocked-execute evaluation without live side effects.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorRuntimePrivateAlphaTorBootstrapLiveRunCommandResult {
    pub command_state: TorRuntimePrivateAlphaTorBootstrapLiveRunCommandState,
    pub scaffold_state: TorRuntimePrivateAlphaTorBootstrapLiveRunCommandScaffoldState,
    pub decision: TorRuntimePrivateAlphaTorBootstrapLiveRunCommandScaffoldDecision,
    pub reason_code: &'static str,
    pub user_safe_message: &'static str,
    pub live_command_planned: bool,
    pub live_enable_ready: bool,
    pub execute_attempted: bool,
    pub live_daemon_execution_implemented: bool,
    pub live_bootstrap_started: bool,
    pub live_bootstrap_executed: bool,
    pub live_capture_active: bool,
    pub live_shutdown_active: bool,
    pub live_cleanup_active: bool,
    pub daemon_start_attempted: bool,
    pub process_signal_sent: bool,
    pub data_dir_removal_attempted: bool,
    pub bootstrap_progress_observed: bool,
    pub execution_result_category: Option<&'static str>,
    pub control_port_used: bool,
    pub socks_port_probed: bool,
    pub cef_proxy_apply_performed: bool,
    pub external_browsing_unlocked: bool,
    pub public_release_ready: bool,
    pub bootstrap_confirmed: bool,
    pub planned_command: PlannedPrivateAlphaTorDaemonCommand,
    pub live_enable_plan: TorRuntimePrivateAlphaTorBootstrapLiveEnablePlanResult,
}

/// CI-safe diagnostics for the live-run command scaffold.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorRuntimePrivateAlphaTorBootstrapLiveRunCommandScaffoldDiagnostics {
    pub tor_private_alpha_tor_bootstrap_live_run_command_scaffold_enabled: bool,
    pub tor_private_alpha_tor_bootstrap_live_run_command_scaffold_enabled_by_default: bool,
    pub tor_private_alpha_tor_bootstrap_live_run_command_scaffold_diagnostics_only: bool,
    pub tor_private_alpha_tor_bootstrap_live_run_command_scaffold_state: &'static str,
    pub tor_private_alpha_tor_bootstrap_live_run_command_scaffold_decision: &'static str,
    pub tor_private_alpha_tor_bootstrap_live_run_command_scaffold_command_state: &'static str,
    pub tor_private_alpha_tor_bootstrap_live_run_command_scaffold_requires_explicit_opt_in: bool,
    pub tor_private_alpha_tor_bootstrap_live_run_command_scaffold_requires_bootstrap_attempt_gate:
        bool,
    pub tor_private_alpha_tor_bootstrap_live_run_command_scaffold_requires_manual_validation: bool,
    pub tor_private_alpha_tor_bootstrap_live_run_command_scaffold_requires_live_spawn_execute: bool,
    pub tor_private_alpha_tor_bootstrap_live_run_command_scaffold_requires_live_enable_gate: bool,
    pub tor_private_alpha_tor_bootstrap_live_run_command_scaffold_composes_live_enable: bool,
    pub tor_private_alpha_tor_bootstrap_live_run_command_scaffold_live_bootstrap_executed: bool,
    pub tor_private_alpha_tor_bootstrap_live_run_command_scaffold_execute_blocker: &'static str,
    pub tor_private_alpha_tor_bootstrap_live_run_command_scaffold_fixed_command_shape: &'static str,
    pub tor_private_alpha_tor_bootstrap_live_run_command_scaffold_called_by_default: bool,
    pub tor_private_alpha_tor_bootstrap_live_run_command_scaffold_called_in_ci: bool,
    pub tor_private_alpha_tor_bootstrap_live_run_command_scaffold_authorizes_cef_proxy_apply: bool,
    pub tor_private_alpha_tor_bootstrap_live_run_command_scaffold_authorizes_browsing: bool,
    pub tor_private_alpha_tor_bootstrap_live_run_command_scaffold_public_release_ready: bool,
    pub tor_private_alpha_tor_bootstrap_live_run_command_scaffold_future_branch_recommendation:
        &'static str,
    pub tor_private_alpha_tor_bootstrap_live_run_command_scaffold_bootstrap_attempt_env_var:
        &'static str,
    pub tor_private_alpha_tor_bootstrap_live_run_command_scaffold_live_enable_env_var: &'static str,
    pub tor_private_alpha_tor_bootstrap_live_run_command_scaffold_check_command: &'static str,
    pub tor_private_alpha_tor_bootstrap_live_run_command_scaffold_doc: &'static str,
    pub tor_control_port_used: bool,
    pub tor_control_port_queried: bool,
    pub tor_socks_port_probed: bool,
    pub cef_proxy_apply_performed: bool,
    pub external_browsing_unlocked: bool,
    pub direct_clearnet_fallback_allowed: bool,
    pub proxy_bypass_allowed: bool,
}

impl TorRuntimePrivateAlphaTorBootstrapLiveRunCommandScaffoldDiagnostics {
    pub fn scaffold_defaults() -> Self {
        plan_tor_runtime_private_alpha_tor_bootstrap_live_run_command_scaffold()
    }

    pub fn is_bootstrap_live_run_command_scaffold_inert_by_default(&self) -> bool {
        self.tor_private_alpha_tor_bootstrap_live_run_command_scaffold_enabled
            && !self.tor_private_alpha_tor_bootstrap_live_run_command_scaffold_enabled_by_default
            && self.tor_private_alpha_tor_bootstrap_live_run_command_scaffold_diagnostics_only
            && self
                .tor_private_alpha_tor_bootstrap_live_run_command_scaffold_requires_explicit_opt_in
            && self
                .tor_private_alpha_tor_bootstrap_live_run_command_scaffold_requires_bootstrap_attempt_gate
            && self
                .tor_private_alpha_tor_bootstrap_live_run_command_scaffold_requires_manual_validation
            && self
                .tor_private_alpha_tor_bootstrap_live_run_command_scaffold_requires_live_spawn_execute
            && self
                .tor_private_alpha_tor_bootstrap_live_run_command_scaffold_requires_live_enable_gate
            && self.tor_private_alpha_tor_bootstrap_live_run_command_scaffold_composes_live_enable
            && !self.tor_private_alpha_tor_bootstrap_live_run_command_scaffold_live_bootstrap_executed
            && !self.tor_private_alpha_tor_bootstrap_live_run_command_scaffold_called_by_default
            && !self.tor_private_alpha_tor_bootstrap_live_run_command_scaffold_called_in_ci
            && !self
                .tor_private_alpha_tor_bootstrap_live_run_command_scaffold_authorizes_cef_proxy_apply
            && !self.tor_private_alpha_tor_bootstrap_live_run_command_scaffold_authorizes_browsing
            && !self.tor_private_alpha_tor_bootstrap_live_run_command_scaffold_public_release_ready
            && self.tor_private_alpha_tor_bootstrap_live_run_command_scaffold_execute_blocker
                == "live_run_execution_scaffold_requires_human_attended_gates"
            && !self.tor_control_port_used
            && !self.tor_control_port_queried
            && !self.tor_socks_port_probed
            && !self.cef_proxy_apply_performed
            && !self.external_browsing_unlocked
            && !self.direct_clearnet_fallback_allowed
            && !self.proxy_bypass_allowed
    }
}

fn map_to_live_enable_request(
    request: &PrivateAlphaTorBootstrapLiveRunCommandRequest,
) -> PrivateAlphaTorBootstrapLiveEnablePlanRequest {
    PrivateAlphaTorBootstrapLiveEnablePlanRequest {
        explicit_opt_in: request.explicit_opt_in,
        live_spawn_execute: request.live_spawn_execute,
        bootstrap_attempt_gate: request.bootstrap_attempt_gate,
        manual_validation_acknowledged: request.manual_validation_acknowledged,
        live_enable_gate: request.live_enable_gate,
        ci_environment: request.ci_environment,
        developer_binary_configured: request.developer_binary_configured,
        data_dir_contains_ltor_tor_runtime: request.data_dir_contains_ltor_tor_runtime,
        socks_host_is_loopback: request.socks_host_is_loopback,
        socks_port_is_9050: request.socks_port_is_9050,
        control_port_unset: request.control_port_unset,
        cef_proxy_apply_env_unset: request.cef_proxy_apply_env_unset,
        owned_child_process_handle_modeled: request.owned_child_process_handle_modeled,
        data_dir_path_synthetic: request.data_dir_path_synthetic.clone(),
    }
}

fn base_result(
    command_state: TorRuntimePrivateAlphaTorBootstrapLiveRunCommandState,
    scaffold_state: TorRuntimePrivateAlphaTorBootstrapLiveRunCommandScaffoldState,
    decision: TorRuntimePrivateAlphaTorBootstrapLiveRunCommandScaffoldDecision,
    reason_code: &'static str,
    user_safe_message: &'static str,
    live_command_planned: bool,
    execute_attempted: bool,
    live_enable_plan: TorRuntimePrivateAlphaTorBootstrapLiveEnablePlanResult,
) -> TorRuntimePrivateAlphaTorBootstrapLiveRunCommandResult {
    TorRuntimePrivateAlphaTorBootstrapLiveRunCommandResult {
        command_state,
        scaffold_state,
        decision,
        reason_code,
        user_safe_message,
        live_command_planned,
        live_enable_ready: live_enable_plan.live_enable_ready_for_manual_run,
        execute_attempted,
        live_daemon_execution_implemented: false,
        live_bootstrap_started: false,
        live_bootstrap_executed: false,
        live_capture_active: false,
        live_shutdown_active: false,
        live_cleanup_active: false,
        daemon_start_attempted: false,
        process_signal_sent: false,
        data_dir_removal_attempted: false,
        bootstrap_progress_observed: false,
        execution_result_category: None,
        control_port_used: false,
        socks_port_probed: false,
        cef_proxy_apply_performed: false,
        external_browsing_unlocked: false,
        public_release_ready: false,
        bootstrap_confirmed: false,
        planned_command: planned_private_alpha_tor_daemon_command_shape(),
        live_enable_plan,
    }
}

fn evaluate_gates(
    request: &PrivateAlphaTorBootstrapLiveRunCommandRequest,
) -> TorRuntimePrivateAlphaTorBootstrapLiveRunCommandResult {
    let live_enable_plan =
        evaluate_private_alpha_tor_bootstrap_live_enable_plan(&map_to_live_enable_request(request));

    if request.ci_environment {
        return base_result(
            TorRuntimePrivateAlphaTorBootstrapLiveRunCommandState::LiveRunCommandCiBlocked,
            TorRuntimePrivateAlphaTorBootstrapLiveRunCommandScaffoldState::InertInCi,
            TorRuntimePrivateAlphaTorBootstrapLiveRunCommandScaffoldDecision::CiBlocked,
            "live_run_command_ci_blocked",
            "Bootstrap live-run command remains blocked when CI is set.",
            false,
            false,
            live_enable_plan,
        );
    }
    if !request.explicit_opt_in || !tor_runtime_tests_enabled() {
        return base_result(
            TorRuntimePrivateAlphaTorBootstrapLiveRunCommandState::LiveRunCommandGatedBlocked,
            TorRuntimePrivateAlphaTorBootstrapLiveRunCommandScaffoldState::ExplicitOptInRequired,
            TorRuntimePrivateAlphaTorBootstrapLiveRunCommandScaffoldDecision::ExplicitOptInRequired,
            "explicit_opt_in_required",
            "Bootstrap live-run command requires LTOR_RUN_TOR_RUNTIME_TESTS=1 and explicit opt-in.",
            false,
            false,
            live_enable_plan,
        );
    }
    if !request.live_spawn_execute {
        return base_result(
            TorRuntimePrivateAlphaTorBootstrapLiveRunCommandState::LiveRunCommandGatedBlocked,
            TorRuntimePrivateAlphaTorBootstrapLiveRunCommandScaffoldState::LiveSpawnExecuteRequired,
            TorRuntimePrivateAlphaTorBootstrapLiveRunCommandScaffoldDecision::Block,
            "live_spawn_execute_required",
            "Bootstrap live-run command requires LTOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTE=1.",
            false,
            false,
            live_enable_plan,
        );
    }
    if !request.bootstrap_attempt_gate {
        return base_result(
            TorRuntimePrivateAlphaTorBootstrapLiveRunCommandState::LiveRunCommandGatedBlocked,
            TorRuntimePrivateAlphaTorBootstrapLiveRunCommandScaffoldState::BootstrapAttemptGateRequired,
            TorRuntimePrivateAlphaTorBootstrapLiveRunCommandScaffoldDecision::Block,
            "bootstrap_attempt_gate_required",
            "Bootstrap live-run command requires LTOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_ATTEMPT=1.",
            false,
            false,
            live_enable_plan,
        );
    }
    if !request.manual_validation_acknowledged {
        return base_result(
            TorRuntimePrivateAlphaTorBootstrapLiveRunCommandState::LiveRunCommandGatedBlocked,
            TorRuntimePrivateAlphaTorBootstrapLiveRunCommandScaffoldState::ManualValidationRequired,
            TorRuntimePrivateAlphaTorBootstrapLiveRunCommandScaffoldDecision::Block,
            "manual_validation_required",
            "Manual validation acknowledgement is required before bootstrap live-run command planning.",
            false,
            false,
            live_enable_plan,
        );
    }
    if !request.live_enable_gate {
        return base_result(
            TorRuntimePrivateAlphaTorBootstrapLiveRunCommandState::LiveRunCommandGatedBlocked,
            TorRuntimePrivateAlphaTorBootstrapLiveRunCommandScaffoldState::LiveEnableGateRequired,
            TorRuntimePrivateAlphaTorBootstrapLiveRunCommandScaffoldDecision::Block,
            "live_enable_gate_required",
            "Bootstrap live-run command requires LTOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_ENABLE=1.",
            false,
            false,
            live_enable_plan,
        );
    }
    if !request.control_port_unset {
        return base_result(
            TorRuntimePrivateAlphaTorBootstrapLiveRunCommandState::LiveRunCommandGatedBlocked,
            TorRuntimePrivateAlphaTorBootstrapLiveRunCommandScaffoldState::LiveRunCommandScaffoldOnly,
            TorRuntimePrivateAlphaTorBootstrapLiveRunCommandScaffoldDecision::Deny,
            "control_port_must_remain_unset",
            "LTOR_TOR_CONTROL_PORT must remain unset for the bootstrap live-run command scaffold.",
            false,
            false,
            live_enable_plan,
        );
    }
    if !request.cef_proxy_apply_env_unset {
        return base_result(
            TorRuntimePrivateAlphaTorBootstrapLiveRunCommandState::LiveRunCommandGatedBlocked,
            TorRuntimePrivateAlphaTorBootstrapLiveRunCommandScaffoldState::NotReadyForBrowsing,
            TorRuntimePrivateAlphaTorBootstrapLiveRunCommandScaffoldDecision::NotReadyForBrowsing,
            "cef_proxy_apply_env_must_remain_unset",
            "CEF proxy apply readiness must remain unset during Tor-only bootstrap live-run planning.",
            false,
            false,
            live_enable_plan,
        );
    }
    if !live_enable_plan.live_enable_ready_for_manual_run {
        return base_result(
            TorRuntimePrivateAlphaTorBootstrapLiveRunCommandState::LiveRunCommandNotConfigured,
            TorRuntimePrivateAlphaTorBootstrapLiveRunCommandScaffoldState::LiveEnablePlanIncomplete,
            TorRuntimePrivateAlphaTorBootstrapLiveRunCommandScaffoldDecision::Block,
            "live_enable_plan_incomplete",
            "Bootstrap live-run command requires live-enable ready-for-manual-run composition.",
            false,
            false,
            live_enable_plan,
        );
    }

    base_result(
        TorRuntimePrivateAlphaTorBootstrapLiveRunCommandState::LiveRunCommandPlanned,
        TorRuntimePrivateAlphaTorBootstrapLiveRunCommandScaffoldState::LiveCommandPlannedExecutionScaffolded,
        TorRuntimePrivateAlphaTorBootstrapLiveRunCommandScaffoldDecision::LiveCommandPlannedExecutionScaffolded,
        "live_run_command_planned_execution_scaffolded",
        "Bootstrap live-run command and fixed daemon argv are planned; execute mode delegates to the gated live-run execution scaffold (human-attended only; compiled out of tests).",
        true,
        false,
        live_enable_plan,
    )
}

/// Plans the bootstrap live-run command without attempting execution.
pub fn evaluate_private_alpha_tor_bootstrap_live_run_command_plan(
    request: &PrivateAlphaTorBootstrapLiveRunCommandRequest,
) -> TorRuntimePrivateAlphaTorBootstrapLiveRunCommandResult {
    evaluate_gates(request)
}

/// Evaluate execute mode. Delegates to the gated live-run execution scaffold when gates pass.
/// Tests compile the live daemon path out; CI/default remain unreachable.
pub fn attempt_private_alpha_tor_bootstrap_live_run_command_execute(
    request: &PrivateAlphaTorBootstrapLiveRunCommandRequest,
) -> TorRuntimePrivateAlphaTorBootstrapLiveRunCommandResult {
    let planned = evaluate_gates(request);
    if !planned.live_command_planned {
        return planned;
    }

    let execution = crate::attempt_private_alpha_tor_bootstrap_live_run_execution(
        &crate::PrivateAlphaTorBootstrapLiveRunExecutionRequest {
            explicit_opt_in: request.explicit_opt_in,
            live_spawn_execute: request.live_spawn_execute,
            bootstrap_attempt_gate: request.bootstrap_attempt_gate,
            manual_validation_acknowledged: request.manual_validation_acknowledged,
            live_enable_gate: request.live_enable_gate,
            ci_environment: request.ci_environment,
            developer_binary_configured: request.developer_binary_configured,
            developer_binary_path: request.developer_binary_path.clone(),
            data_dir_contains_ltor_tor_runtime: request.data_dir_contains_ltor_tor_runtime,
            data_dir_path: request.data_dir_path_synthetic.clone(),
            socks_host_is_loopback: request.socks_host_is_loopback,
            socks_port_is_9050: request.socks_port_is_9050,
            control_port_unset: request.control_port_unset,
            cef_proxy_apply_env_unset: request.cef_proxy_apply_env_unset,
            owned_child_process_handle_modeled: request.owned_child_process_handle_modeled,
        },
    );

    TorRuntimePrivateAlphaTorBootstrapLiveRunCommandResult {
        command_state:
            TorRuntimePrivateAlphaTorBootstrapLiveRunCommandState::LiveRunExecuteDelegatedToExecutionScaffold,
        scaffold_state:
            TorRuntimePrivateAlphaTorBootstrapLiveRunCommandScaffoldState::LiveCommandPlannedExecutionScaffolded,
        decision:
            TorRuntimePrivateAlphaTorBootstrapLiveRunCommandScaffoldDecision::LiveCommandPlannedExecutionScaffolded,
        reason_code: execution.reason_code,
        user_safe_message: execution.user_safe_message,
        live_command_planned: true,
        live_enable_ready: planned.live_enable_ready,
        execute_attempted: true,
        live_daemon_execution_implemented: execution.live_daemon_execution_implemented,
        live_bootstrap_started: execution.live_bootstrap_started,
        live_bootstrap_executed: execution.live_bootstrap_executed,
        live_capture_active: execution.live_capture_active,
        live_shutdown_active: execution.live_shutdown_active,
        live_cleanup_active: execution.live_cleanup_active,
        daemon_start_attempted: execution.daemon_start_attempted,
        process_signal_sent: execution.process_signal_sent,
        data_dir_removal_attempted: execution.data_dir_removal_attempted,
        bootstrap_progress_observed: execution.bootstrap_progress_observed,
        execution_result_category: Some(execution.category.as_str()),
        control_port_used: execution.control_port_used,
        socks_port_probed: execution.socks_port_probed,
        cef_proxy_apply_performed: execution.cef_proxy_apply_performed,
        external_browsing_unlocked: execution.external_browsing_unlocked,
        public_release_ready: false,
        bootstrap_confirmed: false,
        planned_command: planned.planned_command,
        live_enable_plan: planned.live_enable_plan,
    }
}

/// Plans diagnostics for the live-run command scaffold. Never executes a live bootstrap run.
pub fn plan_tor_runtime_private_alpha_tor_bootstrap_live_run_command_scaffold(
) -> TorRuntimePrivateAlphaTorBootstrapLiveRunCommandScaffoldDiagnostics {
    TorRuntimePrivateAlphaTorBootstrapLiveRunCommandScaffoldDiagnostics {
        tor_private_alpha_tor_bootstrap_live_run_command_scaffold_enabled:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_COMMAND_SCAFFOLD_ENABLED,
        tor_private_alpha_tor_bootstrap_live_run_command_scaffold_enabled_by_default:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_COMMAND_SCAFFOLD_ENABLED_BY_DEFAULT,
        tor_private_alpha_tor_bootstrap_live_run_command_scaffold_diagnostics_only:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_COMMAND_SCAFFOLD_DIAGNOSTICS_ONLY,
        tor_private_alpha_tor_bootstrap_live_run_command_scaffold_state:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_COMMAND_SCAFFOLD_STATE,
        tor_private_alpha_tor_bootstrap_live_run_command_scaffold_decision:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_COMMAND_SCAFFOLD_DECISION,
        tor_private_alpha_tor_bootstrap_live_run_command_scaffold_command_state:
            TorRuntimePrivateAlphaTorBootstrapLiveRunCommandState::LiveBootstrapNotStarted.as_str(),
        tor_private_alpha_tor_bootstrap_live_run_command_scaffold_requires_explicit_opt_in:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_COMMAND_SCAFFOLD_REQUIRES_EXPLICIT_OPT_IN,
        tor_private_alpha_tor_bootstrap_live_run_command_scaffold_requires_bootstrap_attempt_gate:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_COMMAND_SCAFFOLD_REQUIRES_BOOTSTRAP_ATTEMPT_GATE,
        tor_private_alpha_tor_bootstrap_live_run_command_scaffold_requires_manual_validation:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_COMMAND_SCAFFOLD_REQUIRES_MANUAL_VALIDATION,
        tor_private_alpha_tor_bootstrap_live_run_command_scaffold_requires_live_spawn_execute:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_COMMAND_SCAFFOLD_REQUIRES_LIVE_SPAWN_EXECUTE,
        tor_private_alpha_tor_bootstrap_live_run_command_scaffold_requires_live_enable_gate:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_COMMAND_SCAFFOLD_REQUIRES_LIVE_ENABLE_GATE,
        tor_private_alpha_tor_bootstrap_live_run_command_scaffold_composes_live_enable:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_COMMAND_SCAFFOLD_COMPOSES_LIVE_ENABLE,
        tor_private_alpha_tor_bootstrap_live_run_command_scaffold_live_bootstrap_executed:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_COMMAND_SCAFFOLD_LIVE_BOOTSTRAP_EXECUTED,
        tor_private_alpha_tor_bootstrap_live_run_command_scaffold_execute_blocker:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_COMMAND_SCAFFOLD_EXECUTE_BLOCKER,
        tor_private_alpha_tor_bootstrap_live_run_command_scaffold_fixed_command_shape:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_COMMAND_SCAFFOLD_FIXED_COMMAND_SHAPE,
        tor_private_alpha_tor_bootstrap_live_run_command_scaffold_called_by_default:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_COMMAND_SCAFFOLD_CALLED_BY_DEFAULT,
        tor_private_alpha_tor_bootstrap_live_run_command_scaffold_called_in_ci:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_COMMAND_SCAFFOLD_CALLED_IN_CI,
        tor_private_alpha_tor_bootstrap_live_run_command_scaffold_authorizes_cef_proxy_apply:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_COMMAND_SCAFFOLD_AUTHORIZES_CEF_PROXY_APPLY,
        tor_private_alpha_tor_bootstrap_live_run_command_scaffold_authorizes_browsing:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_COMMAND_SCAFFOLD_AUTHORIZES_BROWSING,
        tor_private_alpha_tor_bootstrap_live_run_command_scaffold_public_release_ready:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_COMMAND_SCAFFOLD_PUBLIC_RELEASE_READY,
        tor_private_alpha_tor_bootstrap_live_run_command_scaffold_future_branch_recommendation:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_COMMAND_SCAFFOLD_FUTURE_BRANCH_RECOMMENDATION,
        tor_private_alpha_tor_bootstrap_live_run_command_scaffold_bootstrap_attempt_env_var:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_COMMAND_SCAFFOLD_BOOTSTRAP_ATTEMPT_ENV_VAR,
        tor_private_alpha_tor_bootstrap_live_run_command_scaffold_live_enable_env_var:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_COMMAND_SCAFFOLD_LIVE_ENABLE_ENV_VAR,
        tor_private_alpha_tor_bootstrap_live_run_command_scaffold_check_command:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_COMMAND_SCAFFOLD_CHECK_COMMAND,
        tor_private_alpha_tor_bootstrap_live_run_command_scaffold_doc:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_COMMAND_SCAFFOLD_DOC,
        tor_control_port_used: DEFAULT_TOR_CONTROL_PORT_USED,
        tor_control_port_queried: DEFAULT_TOR_CONTROL_PORT_QUERIED,
        tor_socks_port_probed: DEFAULT_TOR_SOCKS_PORT_PROBED,
        cef_proxy_apply_performed: DEFAULT_CEF_PROXY_APPLY_PERFORMED,
        external_browsing_unlocked: DEFAULT_TOR_LAUNCH_UNLOCKS_EXTERNAL_BROWSING,
        direct_clearnet_fallback_allowed: DEFAULT_CLEARNET_FALLBACK_ALLOWED,
        proxy_bypass_allowed: DEFAULT_PROXY_BYPASS_ALLOWED,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::private_alpha_tor_daemon_lifecycle_scaffold::{
        socks_host_is_required_loopback, socks_port_is_required,
    };
    use crate::private_alpha_tor_daemon_shutdown_cleanup_scaffold::FAKE_NON_LIVE_APPROVED_TEMP_DATA_DIR_SAMPLE;
    use crate::test_env_lock::ClearedTorRuntimeTestEnv;

    fn all_gates_request() -> PrivateAlphaTorBootstrapLiveRunCommandRequest {
        PrivateAlphaTorBootstrapLiveRunCommandRequest {
            explicit_opt_in: true,
            live_spawn_execute: true,
            bootstrap_attempt_gate: true,
            manual_validation_acknowledged: true,
            live_enable_gate: true,
            ci_environment: false,
            developer_binary_configured: true,
            data_dir_contains_ltor_tor_runtime: true,
            socks_host_is_loopback: socks_host_is_required_loopback("127.0.0.1"),
            socks_port_is_9050: socks_port_is_required("9050"),
            control_port_unset: true,
            cef_proxy_apply_env_unset: true,
            owned_child_process_handle_modeled: true,
            data_dir_path_synthetic: FAKE_NON_LIVE_APPROVED_TEMP_DATA_DIR_SAMPLE.to_string(),
            developer_binary_path: Some("/opt/homebrew/bin/tor".to_string()),
        }
    }

    fn set_all_gate_env_vars() {
        std::env::remove_var("CI");
        std::env::remove_var("LTOR_TOR_BINARY");
        std::env::remove_var("LTOR_TOR_DATA_DIR");
        std::env::remove_var("LTOR_TOR_SOCKS_HOST");
        std::env::remove_var("LTOR_TOR_SOCKS_PORT");
        std::env::remove_var("LTOR_TOR_CONTROL_PORT");
        std::env::remove_var("LTOR_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS");
        std::env::set_var("LTOR_RUN_TOR_RUNTIME_TESTS", "1");
        std::env::set_var("LTOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTE", "1");
        std::env::set_var("LTOR_PRIVATE_ALPHA_MANUAL_VALIDATION_ACKNOWLEDGED", "1");
        std::env::set_var("LTOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_ATTEMPT", "1");
        std::env::set_var("LTOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_ENABLE", "1");
    }

    #[test]
    fn live_run_command_scaffold_remains_inert_by_default() {
        let _env = ClearedTorRuntimeTestEnv::new();
        let diagnostics = plan_tor_runtime_private_alpha_tor_bootstrap_live_run_command_scaffold();
        assert!(diagnostics.is_bootstrap_live_run_command_scaffold_inert_by_default());
        assert_eq!(
            diagnostics.tor_private_alpha_tor_bootstrap_live_run_command_scaffold_command_state,
            "live_bootstrap_not_started"
        );
        assert!(!diagnostics.tor_control_port_used);
        assert!(!diagnostics.tor_socks_port_probed);
        assert!(!diagnostics.cef_proxy_apply_performed);
        assert!(!diagnostics.external_browsing_unlocked);
    }

    #[test]
    fn default_missing_gates_block_plan() {
        let _env = ClearedTorRuntimeTestEnv::new();
        let result =
            evaluate_private_alpha_tor_bootstrap_live_run_command_plan(&all_gates_request());
        assert!(!result.live_command_planned);
        assert!(!result.daemon_start_attempted);
        assert_eq!(result.reason_code, "explicit_opt_in_required");
    }

    #[test]
    fn ci_environment_blocks_plan() {
        let _env = ClearedTorRuntimeTestEnv::new();
        std::env::remove_var("CI");
        std::env::set_var("LTOR_RUN_TOR_RUNTIME_TESTS", "1");
        let mut request = all_gates_request();
        request.ci_environment = true;
        let result = evaluate_private_alpha_tor_bootstrap_live_run_command_plan(&request);
        assert!(!result.live_command_planned);
        assert_eq!(result.reason_code, "live_run_command_ci_blocked");
        std::env::remove_var("LTOR_RUN_TOR_RUNTIME_TESTS");
    }

    #[test]
    fn missing_live_enable_gate_blocks() {
        let _env = ClearedTorRuntimeTestEnv::new();
        std::env::remove_var("CI");
        std::env::set_var("LTOR_RUN_TOR_RUNTIME_TESTS", "1");
        let mut request = all_gates_request();
        request.live_enable_gate = false;
        let result = evaluate_private_alpha_tor_bootstrap_live_run_command_plan(&request);
        assert!(!result.live_command_planned);
        assert_eq!(result.reason_code, "live_enable_gate_required");
        std::env::remove_var("LTOR_RUN_TOR_RUNTIME_TESTS");
    }

    #[test]
    fn all_gates_reach_live_command_planned_without_spawning() {
        let _env = ClearedTorRuntimeTestEnv::new();
        std::env::remove_var("CI");
        std::env::set_var("LTOR_RUN_TOR_RUNTIME_TESTS", "1");
        let result =
            evaluate_private_alpha_tor_bootstrap_live_run_command_plan(&all_gates_request());
        assert!(result.live_command_planned);
        assert!(result.live_enable_ready);
        assert!(!result.execute_attempted);
        assert!(!result.live_daemon_execution_implemented);
        assert!(!result.daemon_start_attempted);
        assert!(!result.live_bootstrap_started);
        assert!(!result.control_port_used);
        assert!(!result.socks_port_probed);
        assert!(!result.cef_proxy_apply_performed);
        assert!(!result.external_browsing_unlocked);
        assert!(!result.bootstrap_confirmed);
        assert_eq!(result.command_state.as_str(), "live_run_command_planned");
        assert_eq!(
            result.planned_command.socks_port_value_placeholder,
            "127.0.0.1:9050"
        );
        assert!(!result.planned_command.control_port_arg_planned);
        assert!(!result.planned_command.shell_invocation_planned);
        std::env::remove_var("LTOR_RUN_TOR_RUNTIME_TESTS");
    }

    #[test]
    fn execute_delegates_to_execution_scaffold_compiled_out_in_tests() {
        let _env = ClearedTorRuntimeTestEnv::new();
        set_all_gate_env_vars();
        let result =
            attempt_private_alpha_tor_bootstrap_live_run_command_execute(&all_gates_request());
        assert!(result.live_command_planned);
        assert!(result.execute_attempted);
        assert!(result.live_daemon_execution_implemented);
        assert!(!result.daemon_start_attempted);
        assert!(!result.live_bootstrap_started);
        assert!(!result.data_dir_removal_attempted);
        assert_eq!(
            result.reason_code,
            "live_daemon_execution_compiled_out_of_test_builds"
        );
        assert_eq!(
            result.command_state.as_str(),
            "live_run_execute_delegated_to_execution_scaffold"
        );
        assert_eq!(result.execution_result_category, Some("fail_blocked"));
    }

    #[test]
    fn state_labels_are_stable() {
        assert_eq!(
            TorRuntimePrivateAlphaTorBootstrapLiveRunCommandState::LiveRunCommandNotConfigured
                .as_str(),
            "live_run_command_not_configured"
        );
        assert_eq!(
            TorRuntimePrivateAlphaTorBootstrapLiveRunCommandState::LiveRunCommandGatedBlocked
                .as_str(),
            "live_run_command_gated_blocked"
        );
        assert_eq!(
            TorRuntimePrivateAlphaTorBootstrapLiveRunCommandState::LiveRunCommandCiBlocked.as_str(),
            "live_run_command_ci_blocked"
        );
        assert_eq!(
            TorRuntimePrivateAlphaTorBootstrapLiveRunCommandState::LiveRunCommandPlanned.as_str(),
            "live_run_command_planned"
        );
        assert_eq!(
            TorRuntimePrivateAlphaTorBootstrapLiveRunCommandState::LiveRunExecuteDelegatedToExecutionScaffold
                .as_str(),
            "live_run_execute_delegated_to_execution_scaffold"
        );
        assert_eq!(
            TorRuntimePrivateAlphaTorBootstrapLiveRunCommandState::LiveBootstrapNotStarted.as_str(),
            "live_bootstrap_not_started"
        );
    }
}
