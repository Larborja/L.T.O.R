//! Private-alpha Tor bootstrap attempt harness scaffold (diagnostics/planning only).
//!
//! Composes the daemon lifecycle, output-capture, and shutdown/cleanup planning scaffolds into
//! one future bootstrap-attempt plan/evaluation. This module does **not** spawn Tor, attach to
//! live process output, send signals, kill processes, delete directories, query the control port,
//! probe SOCKS, apply CEF proxy settings, launch the CEF app, or unlock browsing.

use ltor_core::{
    DEFAULT_CEF_PROXY_APPLY_PERFORMED, DEFAULT_CLEARNET_FALLBACK_ALLOWED,
    DEFAULT_PROXY_BYPASS_ALLOWED, DEFAULT_TOR_CONTROL_PORT_QUERIED, DEFAULT_TOR_CONTROL_PORT_USED,
    DEFAULT_TOR_LAUNCH_UNLOCKS_EXTERNAL_BROWSING,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_ATTEMPT_HARNESS_SCAFFOLD_AUTHORIZES_BROWSING,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_ATTEMPT_HARNESS_SCAFFOLD_AUTHORIZES_CEF_PROXY_APPLY,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_ATTEMPT_HARNESS_SCAFFOLD_BOOTSTRAP_ATTEMPT_ENV_VAR,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_ATTEMPT_HARNESS_SCAFFOLD_CALLED_BY_DEFAULT,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_ATTEMPT_HARNESS_SCAFFOLD_CALLED_IN_CI,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_ATTEMPT_HARNESS_SCAFFOLD_CHECK_COMMAND,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_ATTEMPT_HARNESS_SCAFFOLD_COMPOSES_DAEMON_LIFECYCLE,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_ATTEMPT_HARNESS_SCAFFOLD_COMPOSES_OUTPUT_CAPTURE,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_ATTEMPT_HARNESS_SCAFFOLD_COMPOSES_SHUTDOWN_CLEANUP,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_ATTEMPT_HARNESS_SCAFFOLD_DECISION,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_ATTEMPT_HARNESS_SCAFFOLD_DIAGNOSTICS_ONLY,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_ATTEMPT_HARNESS_SCAFFOLD_DOC,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_ATTEMPT_HARNESS_SCAFFOLD_ENABLED,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_ATTEMPT_HARNESS_SCAFFOLD_ENABLED_BY_DEFAULT,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_ATTEMPT_HARNESS_SCAFFOLD_FUTURE_BRANCH_RECOMMENDATION,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_ATTEMPT_HARNESS_SCAFFOLD_LIVE_BOOTSTRAP_ATTEMPTED,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_ATTEMPT_HARNESS_SCAFFOLD_LIVE_CAPTURE_ACTIVE,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_ATTEMPT_HARNESS_SCAFFOLD_LIVE_CLEANUP_ACTIVE,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_ATTEMPT_HARNESS_SCAFFOLD_LIVE_SHUTDOWN_ACTIVE,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_ATTEMPT_HARNESS_SCAFFOLD_PUBLIC_RELEASE_READY,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_ATTEMPT_HARNESS_SCAFFOLD_REQUIRES_BOOTSTRAP_ATTEMPT_GATE,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_ATTEMPT_HARNESS_SCAFFOLD_REQUIRES_EXPLICIT_OPT_IN,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_ATTEMPT_HARNESS_SCAFFOLD_REQUIRES_LIVE_SPAWN_EXECUTE,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_ATTEMPT_HARNESS_SCAFFOLD_REQUIRES_MANUAL_VALIDATION,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_ATTEMPT_HARNESS_SCAFFOLD_STATE,
    DEFAULT_TOR_SOCKS_PORT_PROBED,
};

use crate::private_alpha_tor_bootstrap_output_capture_scaffold::{
    evaluate_private_alpha_tor_bootstrap_output_capture_plan,
    PrivateAlphaTorBootstrapOutputCapturePlanRequest,
    TorRuntimePrivateAlphaTorBootstrapOutputCapturePlanResult,
};
use crate::private_alpha_tor_daemon_lifecycle_scaffold::{
    data_dir_contains_approved_marker, evaluate_private_alpha_tor_daemon_lifecycle_plan,
    socks_host_is_required_loopback, socks_port_is_required,
    PrivateAlphaTorDaemonLifecyclePlanRequest, TorRuntimePrivateAlphaTorDaemonLifecyclePlanResult,
};
use crate::private_alpha_tor_daemon_shutdown_cleanup_scaffold::{
    evaluate_private_alpha_tor_daemon_shutdown_cleanup_plan,
    PrivateAlphaTorDaemonShutdownCleanupPlanRequest,
    TorRuntimePrivateAlphaTorDaemonShutdownCleanupPlanResult,
    FAKE_NON_LIVE_APPROVED_TEMP_DATA_DIR_SAMPLE,
};
use crate::tor_runtime_tests_enabled;

/// Harness classification states for a future composed bootstrap attempt plan.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorRuntimePrivateAlphaTorBootstrapAttemptHarnessState {
    BootstrapHarnessNotConfigured,
    BootstrapHarnessGatedBlocked,
    BootstrapHarnessPlanned,
    DaemonLifecycleComposed,
    OutputCaptureComposed,
    ShutdownCleanupComposed,
    LiveBootstrapAttemptNotStarted,
    LiveBootstrapAttemptBlocked,
    BootstrapNotConfirmed,
}

impl TorRuntimePrivateAlphaTorBootstrapAttemptHarnessState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::BootstrapHarnessNotConfigured => "bootstrap_harness_not_configured",
            Self::BootstrapHarnessGatedBlocked => "bootstrap_harness_gated_blocked",
            Self::BootstrapHarnessPlanned => "bootstrap_harness_planned",
            Self::DaemonLifecycleComposed => "daemon_lifecycle_composed",
            Self::OutputCaptureComposed => "output_capture_composed",
            Self::ShutdownCleanupComposed => "shutdown_cleanup_composed",
            Self::LiveBootstrapAttemptNotStarted => "live_bootstrap_attempt_not_started",
            Self::LiveBootstrapAttemptBlocked => "live_bootstrap_attempt_blocked",
            Self::BootstrapNotConfirmed => "bootstrap_not_confirmed",
        }
    }
}

/// High-level scaffold state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorRuntimePrivateAlphaTorBootstrapAttemptHarnessScaffoldState {
    BootstrapAttemptHarnessScaffoldOnly,
    ExplicitOptInRequired,
    BootstrapAttemptGateRequired,
    ManualValidationRequired,
    LiveSpawnExecuteRequired,
    ComponentPlanBlocked,
    BootstrapHarnessPlannedLiveBlocked,
    NotReadyForBrowsing,
    InertInCi,
}

impl TorRuntimePrivateAlphaTorBootstrapAttemptHarnessScaffoldState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::BootstrapAttemptHarnessScaffoldOnly => "bootstrap_attempt_harness_scaffold_only",
            Self::ExplicitOptInRequired => "explicit_opt_in_required",
            Self::BootstrapAttemptGateRequired => "bootstrap_attempt_gate_required",
            Self::ManualValidationRequired => "manual_validation_required",
            Self::LiveSpawnExecuteRequired => "live_spawn_execute_required",
            Self::ComponentPlanBlocked => "component_plan_blocked",
            Self::BootstrapHarnessPlannedLiveBlocked => "bootstrap_harness_planned_live_blocked",
            Self::NotReadyForBrowsing => "not_ready_for_browsing",
            Self::InertInCi => "inert_in_ci",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorRuntimePrivateAlphaTorBootstrapAttemptHarnessScaffoldDecision {
    Deny,
    Block,
    BootstrapAttemptHarnessScaffoldOnly,
    ExplicitOptInRequired,
    BootstrapHarnessPlannedLiveBlocked,
    NotReadyForBrowsing,
}

impl TorRuntimePrivateAlphaTorBootstrapAttemptHarnessScaffoldDecision {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Deny => "deny",
            Self::Block => "block",
            Self::BootstrapAttemptHarnessScaffoldOnly => "bootstrap_attempt_harness_scaffold_only",
            Self::ExplicitOptInRequired => "explicit_opt_in_required",
            Self::BootstrapHarnessPlannedLiveBlocked => "bootstrap_harness_planned_live_blocked",
            Self::NotReadyForBrowsing => "not_ready_for_browsing",
        }
    }
}

/// Inputs used only to *plan* a composed future bootstrap attempt. Never executed live here.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PrivateAlphaTorBootstrapAttemptHarnessPlanRequest {
    pub explicit_opt_in: bool,
    pub live_spawn_execute: bool,
    pub bootstrap_attempt_gate: bool,
    pub manual_validation_acknowledged: bool,
    pub developer_binary_configured: bool,
    pub data_dir_contains_ltor_tor_runtime: bool,
    pub socks_host_is_loopback: bool,
    pub socks_port_is_9050: bool,
    pub control_port_unset: bool,
    pub cef_proxy_apply_env_unset: bool,
    pub owned_child_process_handle_modeled: bool,
    pub data_dir_path_synthetic: String,
}

/// Result of evaluating the composed harness plan without live side effects.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorRuntimePrivateAlphaTorBootstrapAttemptHarnessPlanResult {
    pub harness_state: TorRuntimePrivateAlphaTorBootstrapAttemptHarnessState,
    pub scaffold_state: TorRuntimePrivateAlphaTorBootstrapAttemptHarnessScaffoldState,
    pub decision: TorRuntimePrivateAlphaTorBootstrapAttemptHarnessScaffoldDecision,
    pub reason_code: &'static str,
    pub user_safe_message: &'static str,
    pub harness_planned: bool,
    pub daemon_lifecycle_composed: bool,
    pub output_capture_composed: bool,
    pub shutdown_cleanup_composed: bool,
    pub live_bootstrap_attempted: bool,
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
    pub lifecycle_plan: TorRuntimePrivateAlphaTorDaemonLifecyclePlanResult,
    pub output_capture_plan: TorRuntimePrivateAlphaTorBootstrapOutputCapturePlanResult,
    pub shutdown_cleanup_plan: TorRuntimePrivateAlphaTorDaemonShutdownCleanupPlanResult,
}

/// CI-safe diagnostics for the bootstrap attempt harness scaffold.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorRuntimePrivateAlphaTorBootstrapAttemptHarnessScaffoldDiagnostics {
    pub tor_private_alpha_tor_bootstrap_attempt_harness_scaffold_enabled: bool,
    pub tor_private_alpha_tor_bootstrap_attempt_harness_scaffold_enabled_by_default: bool,
    pub tor_private_alpha_tor_bootstrap_attempt_harness_scaffold_diagnostics_only: bool,
    pub tor_private_alpha_tor_bootstrap_attempt_harness_scaffold_state: &'static str,
    pub tor_private_alpha_tor_bootstrap_attempt_harness_scaffold_decision: &'static str,
    pub tor_private_alpha_tor_bootstrap_attempt_harness_scaffold_harness_state: &'static str,
    pub tor_private_alpha_tor_bootstrap_attempt_harness_scaffold_requires_explicit_opt_in: bool,
    pub tor_private_alpha_tor_bootstrap_attempt_harness_scaffold_requires_bootstrap_attempt_gate:
        bool,
    pub tor_private_alpha_tor_bootstrap_attempt_harness_scaffold_requires_manual_validation: bool,
    pub tor_private_alpha_tor_bootstrap_attempt_harness_scaffold_requires_live_spawn_execute: bool,
    pub tor_private_alpha_tor_bootstrap_attempt_harness_scaffold_composes_daemon_lifecycle: bool,
    pub tor_private_alpha_tor_bootstrap_attempt_harness_scaffold_composes_output_capture: bool,
    pub tor_private_alpha_tor_bootstrap_attempt_harness_scaffold_composes_shutdown_cleanup: bool,
    pub tor_private_alpha_tor_bootstrap_attempt_harness_scaffold_live_bootstrap_attempted: bool,
    pub tor_private_alpha_tor_bootstrap_attempt_harness_scaffold_live_capture_active: bool,
    pub tor_private_alpha_tor_bootstrap_attempt_harness_scaffold_live_shutdown_active: bool,
    pub tor_private_alpha_tor_bootstrap_attempt_harness_scaffold_live_cleanup_active: bool,
    pub tor_private_alpha_tor_bootstrap_attempt_harness_scaffold_called_by_default: bool,
    pub tor_private_alpha_tor_bootstrap_attempt_harness_scaffold_called_in_ci: bool,
    pub tor_private_alpha_tor_bootstrap_attempt_harness_scaffold_authorizes_cef_proxy_apply: bool,
    pub tor_private_alpha_tor_bootstrap_attempt_harness_scaffold_authorizes_browsing: bool,
    pub tor_private_alpha_tor_bootstrap_attempt_harness_scaffold_public_release_ready: bool,
    pub tor_private_alpha_tor_bootstrap_attempt_harness_scaffold_future_branch_recommendation:
        &'static str,
    pub tor_private_alpha_tor_bootstrap_attempt_harness_scaffold_bootstrap_attempt_env_var:
        &'static str,
    pub tor_private_alpha_tor_bootstrap_attempt_harness_scaffold_check_command: &'static str,
    pub tor_private_alpha_tor_bootstrap_attempt_harness_scaffold_doc: &'static str,
    pub tor_control_port_used: bool,
    pub tor_control_port_queried: bool,
    pub tor_socks_port_probed: bool,
    pub cef_proxy_apply_performed: bool,
    pub external_browsing_unlocked: bool,
    pub direct_clearnet_fallback_allowed: bool,
    pub proxy_bypass_allowed: bool,
}

impl TorRuntimePrivateAlphaTorBootstrapAttemptHarnessScaffoldDiagnostics {
    pub fn scaffold_defaults() -> Self {
        plan_tor_runtime_private_alpha_tor_bootstrap_attempt_harness_scaffold()
    }

    pub fn is_bootstrap_attempt_harness_scaffold_inert_by_default(&self) -> bool {
        self.tor_private_alpha_tor_bootstrap_attempt_harness_scaffold_enabled
            && !self.tor_private_alpha_tor_bootstrap_attempt_harness_scaffold_enabled_by_default
            && self.tor_private_alpha_tor_bootstrap_attempt_harness_scaffold_diagnostics_only
            && self.tor_private_alpha_tor_bootstrap_attempt_harness_scaffold_requires_explicit_opt_in
            && self
                .tor_private_alpha_tor_bootstrap_attempt_harness_scaffold_requires_bootstrap_attempt_gate
            && self
                .tor_private_alpha_tor_bootstrap_attempt_harness_scaffold_requires_manual_validation
            && self
                .tor_private_alpha_tor_bootstrap_attempt_harness_scaffold_requires_live_spawn_execute
            && self
                .tor_private_alpha_tor_bootstrap_attempt_harness_scaffold_composes_daemon_lifecycle
            && self.tor_private_alpha_tor_bootstrap_attempt_harness_scaffold_composes_output_capture
            && self
                .tor_private_alpha_tor_bootstrap_attempt_harness_scaffold_composes_shutdown_cleanup
            && !self
                .tor_private_alpha_tor_bootstrap_attempt_harness_scaffold_live_bootstrap_attempted
            && !self.tor_private_alpha_tor_bootstrap_attempt_harness_scaffold_live_capture_active
            && !self.tor_private_alpha_tor_bootstrap_attempt_harness_scaffold_live_shutdown_active
            && !self.tor_private_alpha_tor_bootstrap_attempt_harness_scaffold_live_cleanup_active
            && !self.tor_private_alpha_tor_bootstrap_attempt_harness_scaffold_called_by_default
            && !self.tor_private_alpha_tor_bootstrap_attempt_harness_scaffold_called_in_ci
            && !self
                .tor_private_alpha_tor_bootstrap_attempt_harness_scaffold_authorizes_cef_proxy_apply
            && !self.tor_private_alpha_tor_bootstrap_attempt_harness_scaffold_authorizes_browsing
            && !self.tor_private_alpha_tor_bootstrap_attempt_harness_scaffold_public_release_ready
            && !self.tor_control_port_used
            && !self.tor_control_port_queried
            && !self.tor_socks_port_probed
            && !self.cef_proxy_apply_performed
            && !self.external_browsing_unlocked
            && !self.direct_clearnet_fallback_allowed
            && !self.proxy_bypass_allowed
    }
}

fn blocked_harness_result(
    harness_state: TorRuntimePrivateAlphaTorBootstrapAttemptHarnessState,
    scaffold_state: TorRuntimePrivateAlphaTorBootstrapAttemptHarnessScaffoldState,
    decision: TorRuntimePrivateAlphaTorBootstrapAttemptHarnessScaffoldDecision,
    reason_code: &'static str,
    user_safe_message: &'static str,
    harness_planned: bool,
    lifecycle_plan: TorRuntimePrivateAlphaTorDaemonLifecyclePlanResult,
    output_capture_plan: TorRuntimePrivateAlphaTorBootstrapOutputCapturePlanResult,
    shutdown_cleanup_plan: TorRuntimePrivateAlphaTorDaemonShutdownCleanupPlanResult,
) -> TorRuntimePrivateAlphaTorBootstrapAttemptHarnessPlanResult {
    TorRuntimePrivateAlphaTorBootstrapAttemptHarnessPlanResult {
        harness_state,
        scaffold_state,
        decision,
        reason_code,
        user_safe_message,
        harness_planned,
        daemon_lifecycle_composed: harness_planned && lifecycle_plan.command_planned,
        output_capture_composed: harness_planned && output_capture_plan.capture_planned,
        shutdown_cleanup_composed: harness_planned && shutdown_cleanup_plan.shutdown_planned,
        live_bootstrap_attempted: false,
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
        lifecycle_plan,
        output_capture_plan,
        shutdown_cleanup_plan,
    }
}

fn map_to_component_requests(
    request: &PrivateAlphaTorBootstrapAttemptHarnessPlanRequest,
) -> (
    PrivateAlphaTorDaemonLifecyclePlanRequest,
    PrivateAlphaTorBootstrapOutputCapturePlanRequest,
    PrivateAlphaTorDaemonShutdownCleanupPlanRequest,
) {
    let lifecycle = PrivateAlphaTorDaemonLifecyclePlanRequest {
        explicit_opt_in: request.explicit_opt_in,
        bootstrap_attempt_gate: request.bootstrap_attempt_gate,
        manual_validation_acknowledged: request.manual_validation_acknowledged,
        developer_binary_configured: request.developer_binary_configured,
        data_dir_contains_ltor_tor_runtime: request.data_dir_contains_ltor_tor_runtime
            || data_dir_contains_approved_marker(&request.data_dir_path_synthetic),
        socks_host_is_loopback: request.socks_host_is_loopback,
        socks_port_is_9050: request.socks_port_is_9050,
        control_port_unset: request.control_port_unset,
        cef_proxy_apply_env_unset: request.cef_proxy_apply_env_unset,
    };
    let output = PrivateAlphaTorBootstrapOutputCapturePlanRequest {
        explicit_opt_in: request.explicit_opt_in,
        live_spawn_execute: request.live_spawn_execute,
        bootstrap_attempt_gate: request.bootstrap_attempt_gate,
        manual_validation_acknowledged: request.manual_validation_acknowledged,
        control_port_unset: request.control_port_unset,
        cef_proxy_apply_env_unset: request.cef_proxy_apply_env_unset,
    };
    let shutdown = PrivateAlphaTorDaemonShutdownCleanupPlanRequest {
        explicit_opt_in: request.explicit_opt_in,
        live_spawn_execute: request.live_spawn_execute,
        bootstrap_attempt_gate: request.bootstrap_attempt_gate,
        manual_validation_acknowledged: request.manual_validation_acknowledged,
        control_port_unset: request.control_port_unset,
        cef_proxy_apply_env_unset: request.cef_proxy_apply_env_unset,
        owned_child_process_handle_modeled: request.owned_child_process_handle_modeled,
        data_dir_path_synthetic: request.data_dir_path_synthetic.clone(),
    };
    (lifecycle, output, shutdown)
}

/// Evaluates the composed bootstrap attempt harness plan. Never starts a live attempt.
pub fn evaluate_private_alpha_tor_bootstrap_attempt_harness_plan(
    request: &PrivateAlphaTorBootstrapAttemptHarnessPlanRequest,
) -> TorRuntimePrivateAlphaTorBootstrapAttemptHarnessPlanResult {
    let (lifecycle_req, output_req, shutdown_req) = map_to_component_requests(request);
    let lifecycle_plan = evaluate_private_alpha_tor_daemon_lifecycle_plan(&lifecycle_req);
    let output_capture_plan = evaluate_private_alpha_tor_bootstrap_output_capture_plan(&output_req);
    let shutdown_cleanup_plan =
        evaluate_private_alpha_tor_daemon_shutdown_cleanup_plan(&shutdown_req);

    if !request.explicit_opt_in || !tor_runtime_tests_enabled() {
        return blocked_harness_result(
            TorRuntimePrivateAlphaTorBootstrapAttemptHarnessState::BootstrapHarnessGatedBlocked,
            TorRuntimePrivateAlphaTorBootstrapAttemptHarnessScaffoldState::ExplicitOptInRequired,
            TorRuntimePrivateAlphaTorBootstrapAttemptHarnessScaffoldDecision::ExplicitOptInRequired,
            "explicit_opt_in_required",
            "Bootstrap harness planning requires LTOR_RUN_TOR_RUNTIME_TESTS=1 and explicit opt-in.",
            false,
            lifecycle_plan,
            output_capture_plan,
            shutdown_cleanup_plan,
        );
    }
    if !request.live_spawn_execute {
        return blocked_harness_result(
            TorRuntimePrivateAlphaTorBootstrapAttemptHarnessState::BootstrapHarnessGatedBlocked,
            TorRuntimePrivateAlphaTorBootstrapAttemptHarnessScaffoldState::LiveSpawnExecuteRequired,
            TorRuntimePrivateAlphaTorBootstrapAttemptHarnessScaffoldDecision::Block,
            "live_spawn_execute_required",
            "Bootstrap harness planning requires LTOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTE=1.",
            false,
            lifecycle_plan,
            output_capture_plan,
            shutdown_cleanup_plan,
        );
    }
    if !request.bootstrap_attempt_gate {
        return blocked_harness_result(
            TorRuntimePrivateAlphaTorBootstrapAttemptHarnessState::BootstrapHarnessGatedBlocked,
            TorRuntimePrivateAlphaTorBootstrapAttemptHarnessScaffoldState::BootstrapAttemptGateRequired,
            TorRuntimePrivateAlphaTorBootstrapAttemptHarnessScaffoldDecision::Block,
            "bootstrap_attempt_gate_required",
            "Bootstrap harness planning requires LTOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_ATTEMPT=1.",
            false,
            lifecycle_plan,
            output_capture_plan,
            shutdown_cleanup_plan,
        );
    }
    if !request.manual_validation_acknowledged {
        return blocked_harness_result(
            TorRuntimePrivateAlphaTorBootstrapAttemptHarnessState::BootstrapHarnessGatedBlocked,
            TorRuntimePrivateAlphaTorBootstrapAttemptHarnessScaffoldState::ManualValidationRequired,
            TorRuntimePrivateAlphaTorBootstrapAttemptHarnessScaffoldDecision::Block,
            "manual_validation_required",
            "Manual validation acknowledgement is required before harness planning.",
            false,
            lifecycle_plan,
            output_capture_plan,
            shutdown_cleanup_plan,
        );
    }
    if !request.control_port_unset {
        return blocked_harness_result(
            TorRuntimePrivateAlphaTorBootstrapAttemptHarnessState::BootstrapHarnessGatedBlocked,
            TorRuntimePrivateAlphaTorBootstrapAttemptHarnessScaffoldState::BootstrapAttemptHarnessScaffoldOnly,
            TorRuntimePrivateAlphaTorBootstrapAttemptHarnessScaffoldDecision::Deny,
            "control_port_must_remain_unset",
            "LTOR_TOR_CONTROL_PORT must remain unset for the default bootstrap harness scaffold.",
            false,
            lifecycle_plan,
            output_capture_plan,
            shutdown_cleanup_plan,
        );
    }
    if !request.cef_proxy_apply_env_unset {
        return blocked_harness_result(
            TorRuntimePrivateAlphaTorBootstrapAttemptHarnessState::BootstrapHarnessGatedBlocked,
            TorRuntimePrivateAlphaTorBootstrapAttemptHarnessScaffoldState::NotReadyForBrowsing,
            TorRuntimePrivateAlphaTorBootstrapAttemptHarnessScaffoldDecision::NotReadyForBrowsing,
            "cef_proxy_apply_env_must_remain_unset",
            "CEF proxy apply readiness must remain unset during Tor-only harness planning.",
            false,
            lifecycle_plan,
            output_capture_plan,
            shutdown_cleanup_plan,
        );
    }

    let components_ready = lifecycle_plan.command_planned
        && output_capture_plan.capture_planned
        && shutdown_cleanup_plan.shutdown_planned
        && shutdown_cleanup_plan.cleanup_planned;
    if !components_ready {
        return blocked_harness_result(
            TorRuntimePrivateAlphaTorBootstrapAttemptHarnessState::BootstrapHarnessNotConfigured,
            TorRuntimePrivateAlphaTorBootstrapAttemptHarnessScaffoldState::ComponentPlanBlocked,
            TorRuntimePrivateAlphaTorBootstrapAttemptHarnessScaffoldDecision::Block,
            "component_plans_incomplete",
            "Harness composition requires successful daemon lifecycle, output-capture, and shutdown/cleanup plans.",
            false,
            lifecycle_plan,
            output_capture_plan,
            shutdown_cleanup_plan,
        );
    }

    // All composed plans succeeded for *planning* only. Live bootstrap remains blocked.
    blocked_harness_result(
        TorRuntimePrivateAlphaTorBootstrapAttemptHarnessState::BootstrapHarnessPlanned,
        TorRuntimePrivateAlphaTorBootstrapAttemptHarnessScaffoldState::BootstrapHarnessPlannedLiveBlocked,
        TorRuntimePrivateAlphaTorBootstrapAttemptHarnessScaffoldDecision::BootstrapHarnessPlannedLiveBlocked,
        "bootstrap_harness_planned_live_blocked",
        "Bootstrap harness composed lifecycle, output-capture, and shutdown/cleanup plans; live attempt remains blocked.",
        true,
        lifecycle_plan,
        output_capture_plan,
        shutdown_cleanup_plan,
    )
}

/// Plans bootstrap attempt harness diagnostics. Never performs a live attempt.
pub fn plan_tor_runtime_private_alpha_tor_bootstrap_attempt_harness_scaffold(
) -> TorRuntimePrivateAlphaTorBootstrapAttemptHarnessScaffoldDiagnostics {
    TorRuntimePrivateAlphaTorBootstrapAttemptHarnessScaffoldDiagnostics {
        tor_private_alpha_tor_bootstrap_attempt_harness_scaffold_enabled:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_ATTEMPT_HARNESS_SCAFFOLD_ENABLED,
        tor_private_alpha_tor_bootstrap_attempt_harness_scaffold_enabled_by_default:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_ATTEMPT_HARNESS_SCAFFOLD_ENABLED_BY_DEFAULT,
        tor_private_alpha_tor_bootstrap_attempt_harness_scaffold_diagnostics_only:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_ATTEMPT_HARNESS_SCAFFOLD_DIAGNOSTICS_ONLY,
        tor_private_alpha_tor_bootstrap_attempt_harness_scaffold_state:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_ATTEMPT_HARNESS_SCAFFOLD_STATE,
        tor_private_alpha_tor_bootstrap_attempt_harness_scaffold_decision:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_ATTEMPT_HARNESS_SCAFFOLD_DECISION,
        tor_private_alpha_tor_bootstrap_attempt_harness_scaffold_harness_state:
            TorRuntimePrivateAlphaTorBootstrapAttemptHarnessState::LiveBootstrapAttemptNotStarted
                .as_str(),
        tor_private_alpha_tor_bootstrap_attempt_harness_scaffold_requires_explicit_opt_in:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_ATTEMPT_HARNESS_SCAFFOLD_REQUIRES_EXPLICIT_OPT_IN,
        tor_private_alpha_tor_bootstrap_attempt_harness_scaffold_requires_bootstrap_attempt_gate:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_ATTEMPT_HARNESS_SCAFFOLD_REQUIRES_BOOTSTRAP_ATTEMPT_GATE,
        tor_private_alpha_tor_bootstrap_attempt_harness_scaffold_requires_manual_validation:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_ATTEMPT_HARNESS_SCAFFOLD_REQUIRES_MANUAL_VALIDATION,
        tor_private_alpha_tor_bootstrap_attempt_harness_scaffold_requires_live_spawn_execute:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_ATTEMPT_HARNESS_SCAFFOLD_REQUIRES_LIVE_SPAWN_EXECUTE,
        tor_private_alpha_tor_bootstrap_attempt_harness_scaffold_composes_daemon_lifecycle:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_ATTEMPT_HARNESS_SCAFFOLD_COMPOSES_DAEMON_LIFECYCLE,
        tor_private_alpha_tor_bootstrap_attempt_harness_scaffold_composes_output_capture:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_ATTEMPT_HARNESS_SCAFFOLD_COMPOSES_OUTPUT_CAPTURE,
        tor_private_alpha_tor_bootstrap_attempt_harness_scaffold_composes_shutdown_cleanup:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_ATTEMPT_HARNESS_SCAFFOLD_COMPOSES_SHUTDOWN_CLEANUP,
        tor_private_alpha_tor_bootstrap_attempt_harness_scaffold_live_bootstrap_attempted:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_ATTEMPT_HARNESS_SCAFFOLD_LIVE_BOOTSTRAP_ATTEMPTED,
        tor_private_alpha_tor_bootstrap_attempt_harness_scaffold_live_capture_active:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_ATTEMPT_HARNESS_SCAFFOLD_LIVE_CAPTURE_ACTIVE,
        tor_private_alpha_tor_bootstrap_attempt_harness_scaffold_live_shutdown_active:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_ATTEMPT_HARNESS_SCAFFOLD_LIVE_SHUTDOWN_ACTIVE,
        tor_private_alpha_tor_bootstrap_attempt_harness_scaffold_live_cleanup_active:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_ATTEMPT_HARNESS_SCAFFOLD_LIVE_CLEANUP_ACTIVE,
        tor_private_alpha_tor_bootstrap_attempt_harness_scaffold_called_by_default:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_ATTEMPT_HARNESS_SCAFFOLD_CALLED_BY_DEFAULT,
        tor_private_alpha_tor_bootstrap_attempt_harness_scaffold_called_in_ci:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_ATTEMPT_HARNESS_SCAFFOLD_CALLED_IN_CI,
        tor_private_alpha_tor_bootstrap_attempt_harness_scaffold_authorizes_cef_proxy_apply:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_ATTEMPT_HARNESS_SCAFFOLD_AUTHORIZES_CEF_PROXY_APPLY,
        tor_private_alpha_tor_bootstrap_attempt_harness_scaffold_authorizes_browsing:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_ATTEMPT_HARNESS_SCAFFOLD_AUTHORIZES_BROWSING,
        tor_private_alpha_tor_bootstrap_attempt_harness_scaffold_public_release_ready:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_ATTEMPT_HARNESS_SCAFFOLD_PUBLIC_RELEASE_READY,
        tor_private_alpha_tor_bootstrap_attempt_harness_scaffold_future_branch_recommendation:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_ATTEMPT_HARNESS_SCAFFOLD_FUTURE_BRANCH_RECOMMENDATION,
        tor_private_alpha_tor_bootstrap_attempt_harness_scaffold_bootstrap_attempt_env_var:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_ATTEMPT_HARNESS_SCAFFOLD_BOOTSTRAP_ATTEMPT_ENV_VAR,
        tor_private_alpha_tor_bootstrap_attempt_harness_scaffold_check_command:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_ATTEMPT_HARNESS_SCAFFOLD_CHECK_COMMAND,
        tor_private_alpha_tor_bootstrap_attempt_harness_scaffold_doc:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_ATTEMPT_HARNESS_SCAFFOLD_DOC,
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

    fn all_gates_request() -> PrivateAlphaTorBootstrapAttemptHarnessPlanRequest {
        PrivateAlphaTorBootstrapAttemptHarnessPlanRequest {
            explicit_opt_in: true,
            live_spawn_execute: true,
            bootstrap_attempt_gate: true,
            manual_validation_acknowledged: true,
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
    fn harness_scaffold_remains_inert_by_default() {
        let _env = ClearedTorRuntimeTestEnv::new();
        let diagnostics = plan_tor_runtime_private_alpha_tor_bootstrap_attempt_harness_scaffold();
        assert!(diagnostics.is_bootstrap_attempt_harness_scaffold_inert_by_default());
        assert_eq!(
            diagnostics.tor_private_alpha_tor_bootstrap_attempt_harness_scaffold_harness_state,
            "live_bootstrap_attempt_not_started"
        );
        assert!(!diagnostics.tor_control_port_used);
        assert!(!diagnostics.tor_socks_port_probed);
        assert!(!diagnostics.cef_proxy_apply_performed);
        assert!(!diagnostics.external_browsing_unlocked);
    }

    #[test]
    fn missing_gates_block_harness_plan() {
        let _env = ClearedTorRuntimeTestEnv::new();
        let result =
            evaluate_private_alpha_tor_bootstrap_attempt_harness_plan(&all_gates_request());
        assert!(!result.harness_planned);
        assert!(!result.live_bootstrap_attempted);
        assert_eq!(result.reason_code, "explicit_opt_in_required");
    }

    #[test]
    fn all_gates_compose_plans_but_keep_live_attempt_blocked() {
        let _env = ClearedTorRuntimeTestEnv::new();
        std::env::set_var("LTOR_RUN_TOR_RUNTIME_TESTS", "1");
        let result =
            evaluate_private_alpha_tor_bootstrap_attempt_harness_plan(&all_gates_request());
        assert!(result.harness_planned);
        assert!(result.daemon_lifecycle_composed);
        assert!(result.output_capture_composed);
        assert!(result.shutdown_cleanup_composed);
        assert!(result.lifecycle_plan.command_planned);
        assert!(!result.lifecycle_plan.daemon_start_attempted);
        assert!(result.output_capture_plan.capture_planned);
        assert!(!result.output_capture_plan.live_capture_active);
        assert!(result.shutdown_cleanup_plan.shutdown_planned);
        assert!(result.shutdown_cleanup_plan.cleanup_planned);
        assert!(!result.shutdown_cleanup_plan.live_shutdown_active);
        assert!(!result.shutdown_cleanup_plan.live_cleanup_active);
        assert!(!result.live_bootstrap_attempted);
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
        assert_eq!(result.harness_state.as_str(), "bootstrap_harness_planned");
        assert_eq!(result.reason_code, "bootstrap_harness_planned_live_blocked");
        std::env::remove_var("LTOR_RUN_TOR_RUNTIME_TESTS");
    }

    #[test]
    fn incomplete_component_blocks_composition() {
        let _env = ClearedTorRuntimeTestEnv::new();
        std::env::set_var("LTOR_RUN_TOR_RUNTIME_TESTS", "1");
        let mut request = all_gates_request();
        request.developer_binary_configured = false;
        request.data_dir_contains_ltor_tor_runtime = false;
        request.data_dir_path_synthetic = "/tmp/other".to_string();
        let result = evaluate_private_alpha_tor_bootstrap_attempt_harness_plan(&request);
        assert!(!result.harness_planned);
        assert!(!result.live_bootstrap_attempted);
        assert_eq!(result.reason_code, "component_plans_incomplete");
        std::env::remove_var("LTOR_RUN_TOR_RUNTIME_TESTS");
    }

    #[test]
    fn control_port_set_is_denied() {
        let _env = ClearedTorRuntimeTestEnv::new();
        std::env::set_var("LTOR_RUN_TOR_RUNTIME_TESTS", "1");
        let mut request = all_gates_request();
        request.control_port_unset = false;
        let result = evaluate_private_alpha_tor_bootstrap_attempt_harness_plan(&request);
        assert_eq!(result.reason_code, "control_port_must_remain_unset");
        assert!(!result.control_port_used);
        assert!(!result.live_bootstrap_attempted);
        std::env::remove_var("LTOR_RUN_TOR_RUNTIME_TESTS");
    }

    #[test]
    fn harness_state_labels_are_stable() {
        assert_eq!(
            TorRuntimePrivateAlphaTorBootstrapAttemptHarnessState::BootstrapHarnessNotConfigured
                .as_str(),
            "bootstrap_harness_not_configured"
        );
        assert_eq!(
            TorRuntimePrivateAlphaTorBootstrapAttemptHarnessState::BootstrapHarnessGatedBlocked
                .as_str(),
            "bootstrap_harness_gated_blocked"
        );
        assert_eq!(
            TorRuntimePrivateAlphaTorBootstrapAttemptHarnessState::BootstrapHarnessPlanned.as_str(),
            "bootstrap_harness_planned"
        );
        assert_eq!(
            TorRuntimePrivateAlphaTorBootstrapAttemptHarnessState::DaemonLifecycleComposed.as_str(),
            "daemon_lifecycle_composed"
        );
        assert_eq!(
            TorRuntimePrivateAlphaTorBootstrapAttemptHarnessState::OutputCaptureComposed.as_str(),
            "output_capture_composed"
        );
        assert_eq!(
            TorRuntimePrivateAlphaTorBootstrapAttemptHarnessState::ShutdownCleanupComposed.as_str(),
            "shutdown_cleanup_composed"
        );
        assert_eq!(
            TorRuntimePrivateAlphaTorBootstrapAttemptHarnessState::LiveBootstrapAttemptNotStarted
                .as_str(),
            "live_bootstrap_attempt_not_started"
        );
        assert_eq!(
            TorRuntimePrivateAlphaTorBootstrapAttemptHarnessState::LiveBootstrapAttemptBlocked
                .as_str(),
            "live_bootstrap_attempt_blocked"
        );
        assert_eq!(
            TorRuntimePrivateAlphaTorBootstrapAttemptHarnessState::BootstrapNotConfirmed.as_str(),
            "bootstrap_not_confirmed"
        );
    }
}
