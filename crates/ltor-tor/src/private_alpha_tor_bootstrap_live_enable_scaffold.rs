//! Private-alpha Tor bootstrap live-enable scaffold (diagnostics/planning only).
//!
//! Evaluates whether a future human-attended bootstrap harness run may be considered
//! *live-enable ready*. This module does **not** spawn Tor, start a daemon, capture live output,
//! send signals, kill processes, delete directories, query the control port, probe SOCKS, apply CEF
//! proxy settings, launch the CEF app, or unlock browsing. Even when all gates pass, the bootstrap
//! attempt is **not** executed automatically.

use ltor_core::{
    DEFAULT_CEF_PROXY_APPLY_PERFORMED, DEFAULT_CLEARNET_FALLBACK_ALLOWED,
    DEFAULT_PROXY_BYPASS_ALLOWED, DEFAULT_TOR_CONTROL_PORT_QUERIED, DEFAULT_TOR_CONTROL_PORT_USED,
    DEFAULT_TOR_LAUNCH_UNLOCKS_EXTERNAL_BROWSING,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_ENABLE_SCAFFOLD_AUTHORIZES_BROWSING,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_ENABLE_SCAFFOLD_AUTHORIZES_CEF_PROXY_APPLY,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_ENABLE_SCAFFOLD_BOOTSTRAP_ATTEMPT_ENV_VAR,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_ENABLE_SCAFFOLD_CALLED_BY_DEFAULT,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_ENABLE_SCAFFOLD_CALLED_IN_CI,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_ENABLE_SCAFFOLD_CHECK_COMMAND,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_ENABLE_SCAFFOLD_COMPOSES_HARNESS,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_ENABLE_SCAFFOLD_DECISION,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_ENABLE_SCAFFOLD_DIAGNOSTICS_ONLY,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_ENABLE_SCAFFOLD_DOC,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_ENABLE_SCAFFOLD_ENABLED,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_ENABLE_SCAFFOLD_ENABLED_BY_DEFAULT,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_ENABLE_SCAFFOLD_FUTURE_BRANCH_RECOMMENDATION,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_ENABLE_SCAFFOLD_LIVE_BOOTSTRAP_EXECUTED,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_ENABLE_SCAFFOLD_LIVE_ENABLE_ENV_VAR,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_ENABLE_SCAFFOLD_LIVE_ENABLE_EXECUTED,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_ENABLE_SCAFFOLD_PUBLIC_RELEASE_READY,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_ENABLE_SCAFFOLD_REQUIRES_BOOTSTRAP_ATTEMPT_GATE,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_ENABLE_SCAFFOLD_REQUIRES_EXPLICIT_OPT_IN,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_ENABLE_SCAFFOLD_REQUIRES_LIVE_ENABLE_GATE,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_ENABLE_SCAFFOLD_REQUIRES_LIVE_SPAWN_EXECUTE,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_ENABLE_SCAFFOLD_REQUIRES_MANUAL_VALIDATION,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_ENABLE_SCAFFOLD_STATE,
    DEFAULT_TOR_SOCKS_PORT_PROBED,
};

use crate::private_alpha_tor_bootstrap_attempt_harness_scaffold::{
    evaluate_private_alpha_tor_bootstrap_attempt_harness_plan,
    PrivateAlphaTorBootstrapAttemptHarnessPlanRequest,
    TorRuntimePrivateAlphaTorBootstrapAttemptHarnessPlanResult,
};
use crate::private_alpha_tor_daemon_lifecycle_scaffold::{
    socks_host_is_required_loopback, socks_port_is_required,
};
use crate::private_alpha_tor_daemon_shutdown_cleanup_scaffold::FAKE_NON_LIVE_APPROVED_TEMP_DATA_DIR_SAMPLE;
use crate::tor_runtime_tests_enabled;

/// Live-enable classification states for a future human-attended bootstrap run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorRuntimePrivateAlphaTorBootstrapLiveEnableState {
    LiveEnableNotConfigured,
    LiveEnableGatedBlocked,
    LiveEnablePlanned,
    LiveEnableReadyForManualRun,
    LiveEnableCiBlocked,
    LiveBootstrapNotStarted,
}

impl TorRuntimePrivateAlphaTorBootstrapLiveEnableState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::LiveEnableNotConfigured => "live_enable_not_configured",
            Self::LiveEnableGatedBlocked => "live_enable_gated_blocked",
            Self::LiveEnablePlanned => "live_enable_planned",
            Self::LiveEnableReadyForManualRun => "live_enable_ready_for_manual_run",
            Self::LiveEnableCiBlocked => "live_enable_ci_blocked",
            Self::LiveBootstrapNotStarted => "live_bootstrap_not_started",
        }
    }
}

/// High-level scaffold state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorRuntimePrivateAlphaTorBootstrapLiveEnableScaffoldState {
    LiveEnableScaffoldOnly,
    ExplicitOptInRequired,
    LiveSpawnExecuteRequired,
    BootstrapAttemptGateRequired,
    ManualValidationRequired,
    LiveEnableGateRequired,
    HarnessPlanIncomplete,
    LiveEnablePlannedReadyNotExecuted,
    NotReadyForBrowsing,
    InertInCi,
}

impl TorRuntimePrivateAlphaTorBootstrapLiveEnableScaffoldState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::LiveEnableScaffoldOnly => "live_enable_scaffold_only",
            Self::ExplicitOptInRequired => "explicit_opt_in_required",
            Self::LiveSpawnExecuteRequired => "live_spawn_execute_required",
            Self::BootstrapAttemptGateRequired => "bootstrap_attempt_gate_required",
            Self::ManualValidationRequired => "manual_validation_required",
            Self::LiveEnableGateRequired => "live_enable_gate_required",
            Self::HarnessPlanIncomplete => "harness_plan_incomplete",
            Self::LiveEnablePlannedReadyNotExecuted => "live_enable_planned_ready_not_executed",
            Self::NotReadyForBrowsing => "not_ready_for_browsing",
            Self::InertInCi => "inert_in_ci",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorRuntimePrivateAlphaTorBootstrapLiveEnableScaffoldDecision {
    Deny,
    Block,
    LiveEnableScaffoldOnly,
    ExplicitOptInRequired,
    LiveEnableReadyForManualRunNotExecuted,
    NotReadyForBrowsing,
    CiBlocked,
}

impl TorRuntimePrivateAlphaTorBootstrapLiveEnableScaffoldDecision {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Deny => "deny",
            Self::Block => "block",
            Self::LiveEnableScaffoldOnly => "live_enable_scaffold_only",
            Self::ExplicitOptInRequired => "explicit_opt_in_required",
            Self::LiveEnableReadyForManualRunNotExecuted => {
                "live_enable_ready_for_manual_run_not_executed"
            }
            Self::NotReadyForBrowsing => "not_ready_for_browsing",
            Self::CiBlocked => "ci_blocked",
        }
    }
}

/// Inputs used only to *evaluate* future live-enable readiness. Never executes a bootstrap run.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PrivateAlphaTorBootstrapLiveEnablePlanRequest {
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
}

/// Result of evaluating live-enable readiness without live side effects.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorRuntimePrivateAlphaTorBootstrapLiveEnablePlanResult {
    pub live_enable_state: TorRuntimePrivateAlphaTorBootstrapLiveEnableState,
    pub scaffold_state: TorRuntimePrivateAlphaTorBootstrapLiveEnableScaffoldState,
    pub decision: TorRuntimePrivateAlphaTorBootstrapLiveEnableScaffoldDecision,
    pub reason_code: &'static str,
    pub user_safe_message: &'static str,
    pub live_enable_planned: bool,
    pub live_enable_ready_for_manual_run: bool,
    pub harness_composed: bool,
    pub live_enable_executed: bool,
    pub live_bootstrap_started: bool,
    pub live_bootstrap_executed: bool,
    pub live_capture_active: bool,
    pub live_shutdown_active: bool,
    pub live_cleanup_active: bool,
    pub daemon_start_attempted: bool,
    pub process_signal_sent: bool,
    pub data_dir_removal_attempted: bool,
    pub control_port_used: bool,
    pub socks_port_probed: bool,
    pub cef_proxy_apply_performed: bool,
    pub external_browsing_unlocked: bool,
    pub public_release_ready: bool,
    pub bootstrap_confirmed: bool,
    pub harness_plan: TorRuntimePrivateAlphaTorBootstrapAttemptHarnessPlanResult,
}

/// CI-safe diagnostics for the bootstrap live-enable scaffold.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorRuntimePrivateAlphaTorBootstrapLiveEnableScaffoldDiagnostics {
    pub tor_private_alpha_tor_bootstrap_live_enable_scaffold_enabled: bool,
    pub tor_private_alpha_tor_bootstrap_live_enable_scaffold_enabled_by_default: bool,
    pub tor_private_alpha_tor_bootstrap_live_enable_scaffold_diagnostics_only: bool,
    pub tor_private_alpha_tor_bootstrap_live_enable_scaffold_state: &'static str,
    pub tor_private_alpha_tor_bootstrap_live_enable_scaffold_decision: &'static str,
    pub tor_private_alpha_tor_bootstrap_live_enable_scaffold_live_enable_state: &'static str,
    pub tor_private_alpha_tor_bootstrap_live_enable_scaffold_requires_explicit_opt_in: bool,
    pub tor_private_alpha_tor_bootstrap_live_enable_scaffold_requires_bootstrap_attempt_gate: bool,
    pub tor_private_alpha_tor_bootstrap_live_enable_scaffold_requires_manual_validation: bool,
    pub tor_private_alpha_tor_bootstrap_live_enable_scaffold_requires_live_spawn_execute: bool,
    pub tor_private_alpha_tor_bootstrap_live_enable_scaffold_requires_live_enable_gate: bool,
    pub tor_private_alpha_tor_bootstrap_live_enable_scaffold_composes_harness: bool,
    pub tor_private_alpha_tor_bootstrap_live_enable_scaffold_live_enable_executed: bool,
    pub tor_private_alpha_tor_bootstrap_live_enable_scaffold_live_bootstrap_executed: bool,
    pub tor_private_alpha_tor_bootstrap_live_enable_scaffold_called_by_default: bool,
    pub tor_private_alpha_tor_bootstrap_live_enable_scaffold_called_in_ci: bool,
    pub tor_private_alpha_tor_bootstrap_live_enable_scaffold_authorizes_cef_proxy_apply: bool,
    pub tor_private_alpha_tor_bootstrap_live_enable_scaffold_authorizes_browsing: bool,
    pub tor_private_alpha_tor_bootstrap_live_enable_scaffold_public_release_ready: bool,
    pub tor_private_alpha_tor_bootstrap_live_enable_scaffold_future_branch_recommendation:
        &'static str,
    pub tor_private_alpha_tor_bootstrap_live_enable_scaffold_bootstrap_attempt_env_var:
        &'static str,
    pub tor_private_alpha_tor_bootstrap_live_enable_scaffold_live_enable_env_var: &'static str,
    pub tor_private_alpha_tor_bootstrap_live_enable_scaffold_check_command: &'static str,
    pub tor_private_alpha_tor_bootstrap_live_enable_scaffold_doc: &'static str,
    pub tor_control_port_used: bool,
    pub tor_control_port_queried: bool,
    pub tor_socks_port_probed: bool,
    pub cef_proxy_apply_performed: bool,
    pub external_browsing_unlocked: bool,
    pub direct_clearnet_fallback_allowed: bool,
    pub proxy_bypass_allowed: bool,
}

impl TorRuntimePrivateAlphaTorBootstrapLiveEnableScaffoldDiagnostics {
    pub fn scaffold_defaults() -> Self {
        plan_tor_runtime_private_alpha_tor_bootstrap_live_enable_scaffold()
    }

    pub fn is_bootstrap_live_enable_scaffold_inert_by_default(&self) -> bool {
        self.tor_private_alpha_tor_bootstrap_live_enable_scaffold_enabled
            && !self.tor_private_alpha_tor_bootstrap_live_enable_scaffold_enabled_by_default
            && self.tor_private_alpha_tor_bootstrap_live_enable_scaffold_diagnostics_only
            && self.tor_private_alpha_tor_bootstrap_live_enable_scaffold_requires_explicit_opt_in
            && self
                .tor_private_alpha_tor_bootstrap_live_enable_scaffold_requires_bootstrap_attempt_gate
            && self.tor_private_alpha_tor_bootstrap_live_enable_scaffold_requires_manual_validation
            && self
                .tor_private_alpha_tor_bootstrap_live_enable_scaffold_requires_live_spawn_execute
            && self.tor_private_alpha_tor_bootstrap_live_enable_scaffold_requires_live_enable_gate
            && self.tor_private_alpha_tor_bootstrap_live_enable_scaffold_composes_harness
            && !self.tor_private_alpha_tor_bootstrap_live_enable_scaffold_live_enable_executed
            && !self.tor_private_alpha_tor_bootstrap_live_enable_scaffold_live_bootstrap_executed
            && !self.tor_private_alpha_tor_bootstrap_live_enable_scaffold_called_by_default
            && !self.tor_private_alpha_tor_bootstrap_live_enable_scaffold_called_in_ci
            && !self.tor_private_alpha_tor_bootstrap_live_enable_scaffold_authorizes_cef_proxy_apply
            && !self.tor_private_alpha_tor_bootstrap_live_enable_scaffold_authorizes_browsing
            && !self.tor_private_alpha_tor_bootstrap_live_enable_scaffold_public_release_ready
            && !self.tor_control_port_used
            && !self.tor_control_port_queried
            && !self.tor_socks_port_probed
            && !self.cef_proxy_apply_performed
            && !self.external_browsing_unlocked
            && !self.direct_clearnet_fallback_allowed
            && !self.proxy_bypass_allowed
    }
}

fn map_to_harness_request(
    request: &PrivateAlphaTorBootstrapLiveEnablePlanRequest,
) -> PrivateAlphaTorBootstrapAttemptHarnessPlanRequest {
    PrivateAlphaTorBootstrapAttemptHarnessPlanRequest {
        explicit_opt_in: request.explicit_opt_in,
        live_spawn_execute: request.live_spawn_execute,
        bootstrap_attempt_gate: request.bootstrap_attempt_gate,
        manual_validation_acknowledged: request.manual_validation_acknowledged,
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

fn blocked_live_enable_result(
    live_enable_state: TorRuntimePrivateAlphaTorBootstrapLiveEnableState,
    scaffold_state: TorRuntimePrivateAlphaTorBootstrapLiveEnableScaffoldState,
    decision: TorRuntimePrivateAlphaTorBootstrapLiveEnableScaffoldDecision,
    reason_code: &'static str,
    user_safe_message: &'static str,
    live_enable_planned: bool,
    live_enable_ready_for_manual_run: bool,
    harness_plan: TorRuntimePrivateAlphaTorBootstrapAttemptHarnessPlanResult,
) -> TorRuntimePrivateAlphaTorBootstrapLiveEnablePlanResult {
    TorRuntimePrivateAlphaTorBootstrapLiveEnablePlanResult {
        live_enable_state,
        scaffold_state,
        decision,
        reason_code,
        user_safe_message,
        live_enable_planned,
        live_enable_ready_for_manual_run,
        harness_composed: harness_plan.harness_planned,
        live_enable_executed: false,
        live_bootstrap_started: false,
        live_bootstrap_executed: false,
        live_capture_active: false,
        live_shutdown_active: false,
        live_cleanup_active: false,
        daemon_start_attempted: false,
        process_signal_sent: false,
        data_dir_removal_attempted: false,
        control_port_used: false,
        socks_port_probed: false,
        cef_proxy_apply_performed: false,
        external_browsing_unlocked: false,
        public_release_ready: false,
        bootstrap_confirmed: false,
        harness_plan,
    }
}

/// Evaluates live-enable readiness for a future manual bootstrap harness run.
/// Never starts Tor or executes a live bootstrap attempt.
pub fn evaluate_private_alpha_tor_bootstrap_live_enable_plan(
    request: &PrivateAlphaTorBootstrapLiveEnablePlanRequest,
) -> TorRuntimePrivateAlphaTorBootstrapLiveEnablePlanResult {
    let harness_plan =
        evaluate_private_alpha_tor_bootstrap_attempt_harness_plan(&map_to_harness_request(request));

    if request.ci_environment {
        return blocked_live_enable_result(
            TorRuntimePrivateAlphaTorBootstrapLiveEnableState::LiveEnableCiBlocked,
            TorRuntimePrivateAlphaTorBootstrapLiveEnableScaffoldState::InertInCi,
            TorRuntimePrivateAlphaTorBootstrapLiveEnableScaffoldDecision::CiBlocked,
            "live_enable_ci_blocked",
            "Bootstrap live-enable remains blocked when CI is set.",
            false,
            false,
            harness_plan,
        );
    }
    if !request.explicit_opt_in || !tor_runtime_tests_enabled() {
        return blocked_live_enable_result(
            TorRuntimePrivateAlphaTorBootstrapLiveEnableState::LiveEnableGatedBlocked,
            TorRuntimePrivateAlphaTorBootstrapLiveEnableScaffoldState::ExplicitOptInRequired,
            TorRuntimePrivateAlphaTorBootstrapLiveEnableScaffoldDecision::ExplicitOptInRequired,
            "explicit_opt_in_required",
            "Bootstrap live-enable requires LTOR_RUN_TOR_RUNTIME_TESTS=1 and explicit opt-in.",
            false,
            false,
            harness_plan,
        );
    }
    if !request.live_spawn_execute {
        return blocked_live_enable_result(
            TorRuntimePrivateAlphaTorBootstrapLiveEnableState::LiveEnableGatedBlocked,
            TorRuntimePrivateAlphaTorBootstrapLiveEnableScaffoldState::LiveSpawnExecuteRequired,
            TorRuntimePrivateAlphaTorBootstrapLiveEnableScaffoldDecision::Block,
            "live_spawn_execute_required",
            "Bootstrap live-enable requires LTOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTE=1.",
            false,
            false,
            harness_plan,
        );
    }
    if !request.bootstrap_attempt_gate {
        return blocked_live_enable_result(
            TorRuntimePrivateAlphaTorBootstrapLiveEnableState::LiveEnableGatedBlocked,
            TorRuntimePrivateAlphaTorBootstrapLiveEnableScaffoldState::BootstrapAttemptGateRequired,
            TorRuntimePrivateAlphaTorBootstrapLiveEnableScaffoldDecision::Block,
            "bootstrap_attempt_gate_required",
            "Bootstrap live-enable requires LTOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_ATTEMPT=1.",
            false,
            false,
            harness_plan,
        );
    }
    if !request.manual_validation_acknowledged {
        return blocked_live_enable_result(
            TorRuntimePrivateAlphaTorBootstrapLiveEnableState::LiveEnableGatedBlocked,
            TorRuntimePrivateAlphaTorBootstrapLiveEnableScaffoldState::ManualValidationRequired,
            TorRuntimePrivateAlphaTorBootstrapLiveEnableScaffoldDecision::Block,
            "manual_validation_required",
            "Manual validation acknowledgement is required before live-enable evaluation.",
            false,
            false,
            harness_plan,
        );
    }
    if !request.live_enable_gate {
        return blocked_live_enable_result(
            TorRuntimePrivateAlphaTorBootstrapLiveEnableState::LiveEnableGatedBlocked,
            TorRuntimePrivateAlphaTorBootstrapLiveEnableScaffoldState::LiveEnableGateRequired,
            TorRuntimePrivateAlphaTorBootstrapLiveEnableScaffoldDecision::Block,
            "live_enable_gate_required",
            "Bootstrap live-enable requires LTOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_ENABLE=1.",
            false,
            false,
            harness_plan,
        );
    }
    if !request.control_port_unset {
        return blocked_live_enable_result(
            TorRuntimePrivateAlphaTorBootstrapLiveEnableState::LiveEnableGatedBlocked,
            TorRuntimePrivateAlphaTorBootstrapLiveEnableScaffoldState::LiveEnableScaffoldOnly,
            TorRuntimePrivateAlphaTorBootstrapLiveEnableScaffoldDecision::Deny,
            "control_port_must_remain_unset",
            "LTOR_TOR_CONTROL_PORT must remain unset for default bootstrap live-enable.",
            false,
            false,
            harness_plan,
        );
    }
    if !request.cef_proxy_apply_env_unset {
        return blocked_live_enable_result(
            TorRuntimePrivateAlphaTorBootstrapLiveEnableState::LiveEnableGatedBlocked,
            TorRuntimePrivateAlphaTorBootstrapLiveEnableScaffoldState::NotReadyForBrowsing,
            TorRuntimePrivateAlphaTorBootstrapLiveEnableScaffoldDecision::NotReadyForBrowsing,
            "cef_proxy_apply_env_must_remain_unset",
            "CEF proxy apply readiness must remain unset during Tor-only live-enable evaluation.",
            false,
            false,
            harness_plan,
        );
    }
    if !harness_plan.harness_planned {
        return blocked_live_enable_result(
            TorRuntimePrivateAlphaTorBootstrapLiveEnableState::LiveEnableNotConfigured,
            TorRuntimePrivateAlphaTorBootstrapLiveEnableScaffoldState::HarnessPlanIncomplete,
            TorRuntimePrivateAlphaTorBootstrapLiveEnableScaffoldDecision::Block,
            "harness_plan_incomplete",
            "Live-enable requires a successful composed bootstrap harness plan.",
            false,
            false,
            harness_plan,
        );
    }

    // All gates pass and harness is planned. Live bootstrap remains not started / not executed.
    blocked_live_enable_result(
        TorRuntimePrivateAlphaTorBootstrapLiveEnableState::LiveEnableReadyForManualRun,
        TorRuntimePrivateAlphaTorBootstrapLiveEnableScaffoldState::LiveEnablePlannedReadyNotExecuted,
        TorRuntimePrivateAlphaTorBootstrapLiveEnableScaffoldDecision::LiveEnableReadyForManualRunNotExecuted,
        "live_enable_ready_for_manual_run_not_executed",
        "Live-enable gates and harness composition are ready for a future human-attended manual run; bootstrap is not executed automatically.",
        true,
        true,
        harness_plan,
    )
}

/// Plans bootstrap live-enable diagnostics. Never performs a live enable or bootstrap run.
pub fn plan_tor_runtime_private_alpha_tor_bootstrap_live_enable_scaffold(
) -> TorRuntimePrivateAlphaTorBootstrapLiveEnableScaffoldDiagnostics {
    TorRuntimePrivateAlphaTorBootstrapLiveEnableScaffoldDiagnostics {
        tor_private_alpha_tor_bootstrap_live_enable_scaffold_enabled:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_ENABLE_SCAFFOLD_ENABLED,
        tor_private_alpha_tor_bootstrap_live_enable_scaffold_enabled_by_default:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_ENABLE_SCAFFOLD_ENABLED_BY_DEFAULT,
        tor_private_alpha_tor_bootstrap_live_enable_scaffold_diagnostics_only:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_ENABLE_SCAFFOLD_DIAGNOSTICS_ONLY,
        tor_private_alpha_tor_bootstrap_live_enable_scaffold_state:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_ENABLE_SCAFFOLD_STATE,
        tor_private_alpha_tor_bootstrap_live_enable_scaffold_decision:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_ENABLE_SCAFFOLD_DECISION,
        tor_private_alpha_tor_bootstrap_live_enable_scaffold_live_enable_state:
            TorRuntimePrivateAlphaTorBootstrapLiveEnableState::LiveBootstrapNotStarted.as_str(),
        tor_private_alpha_tor_bootstrap_live_enable_scaffold_requires_explicit_opt_in:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_ENABLE_SCAFFOLD_REQUIRES_EXPLICIT_OPT_IN,
        tor_private_alpha_tor_bootstrap_live_enable_scaffold_requires_bootstrap_attempt_gate:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_ENABLE_SCAFFOLD_REQUIRES_BOOTSTRAP_ATTEMPT_GATE,
        tor_private_alpha_tor_bootstrap_live_enable_scaffold_requires_manual_validation:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_ENABLE_SCAFFOLD_REQUIRES_MANUAL_VALIDATION,
        tor_private_alpha_tor_bootstrap_live_enable_scaffold_requires_live_spawn_execute:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_ENABLE_SCAFFOLD_REQUIRES_LIVE_SPAWN_EXECUTE,
        tor_private_alpha_tor_bootstrap_live_enable_scaffold_requires_live_enable_gate:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_ENABLE_SCAFFOLD_REQUIRES_LIVE_ENABLE_GATE,
        tor_private_alpha_tor_bootstrap_live_enable_scaffold_composes_harness:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_ENABLE_SCAFFOLD_COMPOSES_HARNESS,
        tor_private_alpha_tor_bootstrap_live_enable_scaffold_live_enable_executed:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_ENABLE_SCAFFOLD_LIVE_ENABLE_EXECUTED,
        tor_private_alpha_tor_bootstrap_live_enable_scaffold_live_bootstrap_executed:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_ENABLE_SCAFFOLD_LIVE_BOOTSTRAP_EXECUTED,
        tor_private_alpha_tor_bootstrap_live_enable_scaffold_called_by_default:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_ENABLE_SCAFFOLD_CALLED_BY_DEFAULT,
        tor_private_alpha_tor_bootstrap_live_enable_scaffold_called_in_ci:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_ENABLE_SCAFFOLD_CALLED_IN_CI,
        tor_private_alpha_tor_bootstrap_live_enable_scaffold_authorizes_cef_proxy_apply:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_ENABLE_SCAFFOLD_AUTHORIZES_CEF_PROXY_APPLY,
        tor_private_alpha_tor_bootstrap_live_enable_scaffold_authorizes_browsing:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_ENABLE_SCAFFOLD_AUTHORIZES_BROWSING,
        tor_private_alpha_tor_bootstrap_live_enable_scaffold_public_release_ready:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_ENABLE_SCAFFOLD_PUBLIC_RELEASE_READY,
        tor_private_alpha_tor_bootstrap_live_enable_scaffold_future_branch_recommendation:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_ENABLE_SCAFFOLD_FUTURE_BRANCH_RECOMMENDATION,
        tor_private_alpha_tor_bootstrap_live_enable_scaffold_bootstrap_attempt_env_var:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_ENABLE_SCAFFOLD_BOOTSTRAP_ATTEMPT_ENV_VAR,
        tor_private_alpha_tor_bootstrap_live_enable_scaffold_live_enable_env_var:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_ENABLE_SCAFFOLD_LIVE_ENABLE_ENV_VAR,
        tor_private_alpha_tor_bootstrap_live_enable_scaffold_check_command:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_ENABLE_SCAFFOLD_CHECK_COMMAND,
        tor_private_alpha_tor_bootstrap_live_enable_scaffold_doc:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_ENABLE_SCAFFOLD_DOC,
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
    use crate::test_env_lock::ClearedTorRuntimeTestEnv;

    fn all_gates_request() -> PrivateAlphaTorBootstrapLiveEnablePlanRequest {
        PrivateAlphaTorBootstrapLiveEnablePlanRequest {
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
        }
    }

    #[test]
    fn live_enable_scaffold_remains_inert_by_default() {
        let _env = ClearedTorRuntimeTestEnv::new();
        let diagnostics = plan_tor_runtime_private_alpha_tor_bootstrap_live_enable_scaffold();
        assert!(diagnostics.is_bootstrap_live_enable_scaffold_inert_by_default());
        assert_eq!(
            diagnostics.tor_private_alpha_tor_bootstrap_live_enable_scaffold_live_enable_state,
            "live_bootstrap_not_started"
        );
        assert!(!diagnostics.tor_control_port_used);
        assert!(!diagnostics.tor_socks_port_probed);
        assert!(!diagnostics.cef_proxy_apply_performed);
        assert!(!diagnostics.external_browsing_unlocked);
        assert!(
            !diagnostics.tor_private_alpha_tor_bootstrap_live_enable_scaffold_live_enable_executed
        );
        assert!(
            !diagnostics
                .tor_private_alpha_tor_bootstrap_live_enable_scaffold_live_bootstrap_executed
        );
    }

    #[test]
    fn default_missing_gates_block_live_enable() {
        let _env = ClearedTorRuntimeTestEnv::new();
        let result = evaluate_private_alpha_tor_bootstrap_live_enable_plan(&all_gates_request());
        assert!(!result.live_enable_ready_for_manual_run);
        assert!(!result.live_enable_executed);
        assert!(!result.live_bootstrap_started);
        assert_eq!(result.reason_code, "explicit_opt_in_required");
    }

    #[test]
    fn missing_live_enable_gate_blocks() {
        let _env = ClearedTorRuntimeTestEnv::new();
        std::env::set_var("LTOR_RUN_TOR_RUNTIME_TESTS", "1");
        let mut request = all_gates_request();
        request.live_enable_gate = false;
        let result = evaluate_private_alpha_tor_bootstrap_live_enable_plan(&request);
        assert!(!result.live_enable_ready_for_manual_run);
        assert!(!result.live_enable_executed);
        assert!(!result.live_bootstrap_started);
        assert_eq!(result.reason_code, "live_enable_gate_required");
        assert_eq!(
            result.live_enable_state.as_str(),
            "live_enable_gated_blocked"
        );
        std::env::remove_var("LTOR_RUN_TOR_RUNTIME_TESTS");
    }

    #[test]
    fn ci_environment_blocks_live_enable() {
        let _env = ClearedTorRuntimeTestEnv::new();
        std::env::set_var("LTOR_RUN_TOR_RUNTIME_TESTS", "1");
        let mut request = all_gates_request();
        request.ci_environment = true;
        let result = evaluate_private_alpha_tor_bootstrap_live_enable_plan(&request);
        assert!(!result.live_enable_ready_for_manual_run);
        assert!(!result.live_enable_executed);
        assert!(!result.live_bootstrap_started);
        assert_eq!(result.reason_code, "live_enable_ci_blocked");
        assert_eq!(result.live_enable_state.as_str(), "live_enable_ci_blocked");
        std::env::remove_var("LTOR_RUN_TOR_RUNTIME_TESTS");
    }

    #[test]
    fn all_gates_reach_ready_for_manual_run_without_auto_running() {
        let _env = ClearedTorRuntimeTestEnv::new();
        std::env::set_var("LTOR_RUN_TOR_RUNTIME_TESTS", "1");
        let result = evaluate_private_alpha_tor_bootstrap_live_enable_plan(&all_gates_request());
        assert!(result.live_enable_planned);
        assert!(result.live_enable_ready_for_manual_run);
        assert!(result.harness_composed);
        assert!(result.harness_plan.harness_planned);
        assert!(result.harness_plan.daemon_lifecycle_composed);
        assert!(result.harness_plan.output_capture_composed);
        assert!(result.harness_plan.shutdown_cleanup_composed);
        assert!(!result.live_enable_executed);
        assert!(!result.live_bootstrap_started);
        assert!(!result.live_bootstrap_executed);
        assert!(!result.live_capture_active);
        assert!(!result.live_shutdown_active);
        assert!(!result.live_cleanup_active);
        assert!(!result.daemon_start_attempted);
        assert!(!result.process_signal_sent);
        assert!(!result.data_dir_removal_attempted);
        assert!(!result.control_port_used);
        assert!(!result.socks_port_probed);
        assert!(!result.cef_proxy_apply_performed);
        assert!(!result.external_browsing_unlocked);
        assert!(!result.bootstrap_confirmed);
        assert_eq!(
            result.live_enable_state.as_str(),
            "live_enable_ready_for_manual_run"
        );
        assert_eq!(
            result.reason_code,
            "live_enable_ready_for_manual_run_not_executed"
        );
        // live_enable_planned is also a named state for documentation/progression.
        assert_eq!(
            TorRuntimePrivateAlphaTorBootstrapLiveEnableState::LiveEnablePlanned.as_str(),
            "live_enable_planned"
        );
        std::env::remove_var("LTOR_RUN_TOR_RUNTIME_TESTS");
    }

    #[test]
    fn incomplete_harness_blocks_ready_state() {
        let _env = ClearedTorRuntimeTestEnv::new();
        std::env::set_var("LTOR_RUN_TOR_RUNTIME_TESTS", "1");
        let mut request = all_gates_request();
        request.developer_binary_configured = false;
        request.data_dir_contains_ltor_tor_runtime = false;
        request.data_dir_path_synthetic = "/tmp/other".to_string();
        let result = evaluate_private_alpha_tor_bootstrap_live_enable_plan(&request);
        assert!(!result.live_enable_ready_for_manual_run);
        assert!(!result.live_bootstrap_started);
        assert_eq!(result.reason_code, "harness_plan_incomplete");
        assert_eq!(
            result.live_enable_state.as_str(),
            "live_enable_not_configured"
        );
        std::env::remove_var("LTOR_RUN_TOR_RUNTIME_TESTS");
    }

    #[test]
    fn live_enable_state_labels_are_stable() {
        assert_eq!(
            TorRuntimePrivateAlphaTorBootstrapLiveEnableState::LiveEnableNotConfigured.as_str(),
            "live_enable_not_configured"
        );
        assert_eq!(
            TorRuntimePrivateAlphaTorBootstrapLiveEnableState::LiveEnableGatedBlocked.as_str(),
            "live_enable_gated_blocked"
        );
        assert_eq!(
            TorRuntimePrivateAlphaTorBootstrapLiveEnableState::LiveEnablePlanned.as_str(),
            "live_enable_planned"
        );
        assert_eq!(
            TorRuntimePrivateAlphaTorBootstrapLiveEnableState::LiveEnableReadyForManualRun.as_str(),
            "live_enable_ready_for_manual_run"
        );
        assert_eq!(
            TorRuntimePrivateAlphaTorBootstrapLiveEnableState::LiveEnableCiBlocked.as_str(),
            "live_enable_ci_blocked"
        );
        assert_eq!(
            TorRuntimePrivateAlphaTorBootstrapLiveEnableState::LiveBootstrapNotStarted.as_str(),
            "live_bootstrap_not_started"
        );
    }
}
