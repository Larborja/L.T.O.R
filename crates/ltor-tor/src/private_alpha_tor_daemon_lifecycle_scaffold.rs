//! Private-alpha Tor daemon lifecycle scaffold (diagnostics/planning only).
//!
//! Plans a future Tor *network daemon* lifecycle after the minimal gated `tor --version` spawn.
//! This module does **not** spawn Tor, start a daemon, capture live output, shut down a process,
//! clean up a live data directory, query the control port, probe SOCKS, apply CEF proxy settings,
//! launch the CEF app, or unlock browsing.

use ltor_core::{
    DEFAULT_CEF_PROXY_APPLY_PERFORMED, DEFAULT_CLEARNET_FALLBACK_ALLOWED,
    DEFAULT_PROXY_BYPASS_ALLOWED, DEFAULT_TOR_CONTROL_PORT_QUERIED, DEFAULT_TOR_CONTROL_PORT_USED,
    DEFAULT_TOR_LAUNCH_UNLOCKS_EXTERNAL_BROWSING,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_LIFECYCLE_SCAFFOLD_AUTHORIZES_BROWSING,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_LIFECYCLE_SCAFFOLD_AUTHORIZES_CEF_PROXY_APPLY,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_LIFECYCLE_SCAFFOLD_BOOTSTRAP_ATTEMPT_ENV_VAR,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_LIFECYCLE_SCAFFOLD_CALLED_BY_DEFAULT,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_LIFECYCLE_SCAFFOLD_CALLED_IN_CI,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_LIFECYCLE_SCAFFOLD_CHECK_COMMAND,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_LIFECYCLE_SCAFFOLD_CLEANUP_ATTEMPTED,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_LIFECYCLE_SCAFFOLD_CONTROL_PORT_DISABLED_BY_DEFAULT,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_LIFECYCLE_SCAFFOLD_DAEMON_START_ATTEMPTED,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_LIFECYCLE_SCAFFOLD_DECISION,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_LIFECYCLE_SCAFFOLD_DIAGNOSTICS_ONLY,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_LIFECYCLE_SCAFFOLD_DOC,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_LIFECYCLE_SCAFFOLD_ENABLED,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_LIFECYCLE_SCAFFOLD_ENABLED_BY_DEFAULT,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_LIFECYCLE_SCAFFOLD_FUTURE_BRANCH_RECOMMENDATION,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_LIFECYCLE_SCAFFOLD_OUTPUT_CAPTURE_ACTIVE,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_LIFECYCLE_SCAFFOLD_PLANNED_DATA_DIRECTORY_ARG,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_LIFECYCLE_SCAFFOLD_PLANNED_SOCKS_PORT_ARG,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_LIFECYCLE_SCAFFOLD_PUBLIC_RELEASE_READY,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_LIFECYCLE_SCAFFOLD_REQUIRES_APPROVED_DATA_DIR,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_LIFECYCLE_SCAFFOLD_REQUIRES_BOOTSTRAP_ATTEMPT_GATE,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_LIFECYCLE_SCAFFOLD_REQUIRES_DEVELOPER_BINARY,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_LIFECYCLE_SCAFFOLD_REQUIRES_EXPLICIT_OPT_IN,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_LIFECYCLE_SCAFFOLD_REQUIRES_LOOPBACK_SOCKS,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_LIFECYCLE_SCAFFOLD_REQUIRES_MANUAL_VALIDATION,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_LIFECYCLE_SCAFFOLD_SHUTDOWN_REQUESTED,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_LIFECYCLE_SCAFFOLD_STATE, DEFAULT_TOR_SOCKS_PORT_PROBED,
};

use crate::tor_runtime_tests_enabled;

const REQUIRED_SOCKS_HOST: &str = "127.0.0.1";
const REQUIRED_SOCKS_PORT: &str = "9050";
const REQUIRED_DATA_DIR_MARKER: &str = "ltor-tor-runtime";

/// Planned lifecycle stage labels for private-alpha Tor daemon work.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorRuntimePrivateAlphaTorDaemonLifecycleStage {
    NotConfigured,
    GatedBlocked,
    CommandPlanned,
    DaemonStartNotAttempted,
    OutputCaptureNotActive,
    ShutdownNotRequested,
    CleanupNotAttempted,
}

impl TorRuntimePrivateAlphaTorDaemonLifecycleStage {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::NotConfigured => "not_configured",
            Self::GatedBlocked => "gated_blocked",
            Self::CommandPlanned => "command_planned",
            Self::DaemonStartNotAttempted => "daemon_start_not_attempted",
            Self::OutputCaptureNotActive => "output_capture_not_active",
            Self::ShutdownNotRequested => "shutdown_not_requested",
            Self::CleanupNotAttempted => "cleanup_not_attempted",
        }
    }
}

/// High-level scaffold state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorRuntimePrivateAlphaTorDaemonLifecycleScaffoldState {
    DaemonLifecycleScaffoldOnly,
    ExplicitOptInRequired,
    BootstrapAttemptGateRequired,
    ManualValidationRequired,
    CommandPlannedDaemonStartBlocked,
    NotReadyForBrowsing,
    InertInCi,
}

impl TorRuntimePrivateAlphaTorDaemonLifecycleScaffoldState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::DaemonLifecycleScaffoldOnly => "daemon_lifecycle_scaffold_only",
            Self::ExplicitOptInRequired => "explicit_opt_in_required",
            Self::BootstrapAttemptGateRequired => "bootstrap_attempt_gate_required",
            Self::ManualValidationRequired => "manual_validation_required",
            Self::CommandPlannedDaemonStartBlocked => "command_planned_daemon_start_blocked",
            Self::NotReadyForBrowsing => "not_ready_for_browsing",
            Self::InertInCi => "inert_in_ci",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorRuntimePrivateAlphaTorDaemonLifecycleScaffoldDecision {
    Deny,
    Block,
    DaemonLifecycleScaffoldOnly,
    ExplicitOptInRequired,
    CommandPlannedDaemonStartBlocked,
    NotReadyForBrowsing,
}

impl TorRuntimePrivateAlphaTorDaemonLifecycleScaffoldDecision {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Deny => "deny",
            Self::Block => "block",
            Self::DaemonLifecycleScaffoldOnly => "daemon_lifecycle_scaffold_only",
            Self::ExplicitOptInRequired => "explicit_opt_in_required",
            Self::CommandPlannedDaemonStartBlocked => "command_planned_daemon_start_blocked",
            Self::NotReadyForBrowsing => "not_ready_for_browsing",
        }
    }
}

/// Inputs used only to *plan* a future daemon command. Never executed by this module.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PrivateAlphaTorDaemonLifecyclePlanRequest {
    pub explicit_opt_in: bool,
    pub bootstrap_attempt_gate: bool,
    pub manual_validation_acknowledged: bool,
    pub developer_binary_configured: bool,
    pub data_dir_contains_ltor_tor_runtime: bool,
    pub socks_host_is_loopback: bool,
    pub socks_port_is_9050: bool,
    pub control_port_unset: bool,
    pub cef_proxy_apply_env_unset: bool,
}

/// Planned argv shape for a future non-shell Tor daemon start (never spawned here).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlannedPrivateAlphaTorDaemonCommand {
    pub data_directory_arg: &'static str,
    pub data_directory_value_placeholder: &'static str,
    pub socks_port_arg: &'static str,
    pub socks_port_value_placeholder: &'static str,
    pub control_port_arg_planned: bool,
    pub shell_invocation_planned: bool,
    pub cef_involved: bool,
    pub browser_involved: bool,
}

/// Result of evaluating a plan request without starting a daemon.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorRuntimePrivateAlphaTorDaemonLifecyclePlanResult {
    pub stage: TorRuntimePrivateAlphaTorDaemonLifecycleStage,
    pub state: TorRuntimePrivateAlphaTorDaemonLifecycleScaffoldState,
    pub decision: TorRuntimePrivateAlphaTorDaemonLifecycleScaffoldDecision,
    pub reason_code: &'static str,
    pub user_safe_message: &'static str,
    pub command_planned: bool,
    pub daemon_start_attempted: bool,
    pub output_capture_active: bool,
    pub shutdown_requested: bool,
    pub cleanup_attempted: bool,
    pub control_port_used: bool,
    pub socks_port_probed: bool,
    pub cef_proxy_apply_performed: bool,
    pub external_browsing_unlocked: bool,
    pub public_release_ready: bool,
    pub planned_command: Option<PlannedPrivateAlphaTorDaemonCommand>,
}

/// CI-safe diagnostics for the daemon lifecycle scaffold.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorRuntimePrivateAlphaTorDaemonLifecycleScaffoldDiagnostics {
    pub tor_private_alpha_tor_daemon_lifecycle_scaffold_enabled: bool,
    pub tor_private_alpha_tor_daemon_lifecycle_scaffold_enabled_by_default: bool,
    pub tor_private_alpha_tor_daemon_lifecycle_scaffold_diagnostics_only: bool,
    pub tor_private_alpha_tor_daemon_lifecycle_scaffold_state: &'static str,
    pub tor_private_alpha_tor_daemon_lifecycle_scaffold_decision: &'static str,
    pub tor_private_alpha_tor_daemon_lifecycle_scaffold_stage: &'static str,
    pub tor_private_alpha_tor_daemon_lifecycle_scaffold_requires_explicit_opt_in: bool,
    pub tor_private_alpha_tor_daemon_lifecycle_scaffold_requires_bootstrap_attempt_gate: bool,
    pub tor_private_alpha_tor_daemon_lifecycle_scaffold_requires_manual_validation: bool,
    pub tor_private_alpha_tor_daemon_lifecycle_scaffold_requires_developer_binary: bool,
    pub tor_private_alpha_tor_daemon_lifecycle_scaffold_requires_approved_data_dir: bool,
    pub tor_private_alpha_tor_daemon_lifecycle_scaffold_requires_loopback_socks: bool,
    pub tor_private_alpha_tor_daemon_lifecycle_scaffold_control_port_disabled_by_default: bool,
    pub tor_private_alpha_tor_daemon_lifecycle_scaffold_command_planned_shape_documented: bool,
    pub tor_private_alpha_tor_daemon_lifecycle_scaffold_daemon_start_attempted: bool,
    pub tor_private_alpha_tor_daemon_lifecycle_scaffold_output_capture_active: bool,
    pub tor_private_alpha_tor_daemon_lifecycle_scaffold_shutdown_requested: bool,
    pub tor_private_alpha_tor_daemon_lifecycle_scaffold_cleanup_attempted: bool,
    pub tor_private_alpha_tor_daemon_lifecycle_scaffold_called_by_default: bool,
    pub tor_private_alpha_tor_daemon_lifecycle_scaffold_called_in_ci: bool,
    pub tor_private_alpha_tor_daemon_lifecycle_scaffold_authorizes_cef_proxy_apply: bool,
    pub tor_private_alpha_tor_daemon_lifecycle_scaffold_authorizes_browsing: bool,
    pub tor_private_alpha_tor_daemon_lifecycle_scaffold_public_release_ready: bool,
    pub tor_private_alpha_tor_daemon_lifecycle_scaffold_future_branch_recommendation: &'static str,
    pub tor_private_alpha_tor_daemon_lifecycle_scaffold_bootstrap_attempt_env_var: &'static str,
    pub tor_private_alpha_tor_daemon_lifecycle_scaffold_check_command: &'static str,
    pub tor_private_alpha_tor_daemon_lifecycle_scaffold_doc: &'static str,
    pub tor_control_port_used: bool,
    pub tor_control_port_queried: bool,
    pub tor_socks_port_probed: bool,
    pub cef_proxy_apply_performed: bool,
    pub external_browsing_unlocked: bool,
    pub direct_clearnet_fallback_allowed: bool,
    pub proxy_bypass_allowed: bool,
}

impl TorRuntimePrivateAlphaTorDaemonLifecycleScaffoldDiagnostics {
    pub fn scaffold_defaults() -> Self {
        plan_tor_runtime_private_alpha_tor_daemon_lifecycle_scaffold()
    }

    pub fn is_daemon_lifecycle_scaffold_inert_by_default(&self) -> bool {
        self.tor_private_alpha_tor_daemon_lifecycle_scaffold_enabled
            && !self.tor_private_alpha_tor_daemon_lifecycle_scaffold_enabled_by_default
            && self.tor_private_alpha_tor_daemon_lifecycle_scaffold_diagnostics_only
            && self.tor_private_alpha_tor_daemon_lifecycle_scaffold_requires_explicit_opt_in
            && self.tor_private_alpha_tor_daemon_lifecycle_scaffold_requires_bootstrap_attempt_gate
            && self.tor_private_alpha_tor_daemon_lifecycle_scaffold_requires_manual_validation
            && self.tor_private_alpha_tor_daemon_lifecycle_scaffold_control_port_disabled_by_default
            && !self.tor_private_alpha_tor_daemon_lifecycle_scaffold_daemon_start_attempted
            && !self.tor_private_alpha_tor_daemon_lifecycle_scaffold_output_capture_active
            && !self.tor_private_alpha_tor_daemon_lifecycle_scaffold_shutdown_requested
            && !self.tor_private_alpha_tor_daemon_lifecycle_scaffold_cleanup_attempted
            && !self.tor_private_alpha_tor_daemon_lifecycle_scaffold_called_by_default
            && !self.tor_private_alpha_tor_daemon_lifecycle_scaffold_called_in_ci
            && !self.tor_private_alpha_tor_daemon_lifecycle_scaffold_authorizes_cef_proxy_apply
            && !self.tor_private_alpha_tor_daemon_lifecycle_scaffold_authorizes_browsing
            && !self.tor_private_alpha_tor_daemon_lifecycle_scaffold_public_release_ready
            && !self.tor_control_port_used
            && !self.tor_control_port_queried
            && !self.tor_socks_port_probed
            && !self.cef_proxy_apply_performed
            && !self.external_browsing_unlocked
            && !self.direct_clearnet_fallback_allowed
            && !self.proxy_bypass_allowed
    }
}

/// Fixed planned command shape for a future daemon start. Never executed here.
pub fn planned_private_alpha_tor_daemon_command_shape() -> PlannedPrivateAlphaTorDaemonCommand {
    PlannedPrivateAlphaTorDaemonCommand {
        data_directory_arg:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_LIFECYCLE_SCAFFOLD_PLANNED_DATA_DIRECTORY_ARG,
        data_directory_value_placeholder: "<approved_temp_dir_containing_ltor-tor-runtime>",
        socks_port_arg:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_LIFECYCLE_SCAFFOLD_PLANNED_SOCKS_PORT_ARG,
        socks_port_value_placeholder: "127.0.0.1:9050",
        control_port_arg_planned: false,
        shell_invocation_planned: false,
        cef_involved: false,
        browser_involved: false,
    }
}

fn blocked_plan_result(
    stage: TorRuntimePrivateAlphaTorDaemonLifecycleStage,
    state: TorRuntimePrivateAlphaTorDaemonLifecycleScaffoldState,
    decision: TorRuntimePrivateAlphaTorDaemonLifecycleScaffoldDecision,
    reason_code: &'static str,
    user_safe_message: &'static str,
    command_planned: bool,
) -> TorRuntimePrivateAlphaTorDaemonLifecyclePlanResult {
    TorRuntimePrivateAlphaTorDaemonLifecyclePlanResult {
        stage,
        state,
        decision,
        reason_code,
        user_safe_message,
        command_planned,
        daemon_start_attempted: false,
        output_capture_active: false,
        shutdown_requested: false,
        cleanup_attempted: false,
        control_port_used: false,
        socks_port_probed: false,
        cef_proxy_apply_performed: false,
        external_browsing_unlocked: false,
        public_release_ready: false,
        planned_command: if command_planned {
            Some(planned_private_alpha_tor_daemon_command_shape())
        } else {
            None
        },
    }
}

/// Evaluates whether a daemon lifecycle *plan* may advance. Never starts a daemon.
pub fn evaluate_private_alpha_tor_daemon_lifecycle_plan(
    request: &PrivateAlphaTorDaemonLifecyclePlanRequest,
) -> TorRuntimePrivateAlphaTorDaemonLifecyclePlanResult {
    if !request.explicit_opt_in || !tor_runtime_tests_enabled() {
        return blocked_plan_result(
            TorRuntimePrivateAlphaTorDaemonLifecycleStage::GatedBlocked,
            TorRuntimePrivateAlphaTorDaemonLifecycleScaffoldState::ExplicitOptInRequired,
            TorRuntimePrivateAlphaTorDaemonLifecycleScaffoldDecision::ExplicitOptInRequired,
            "explicit_opt_in_required",
            "Daemon lifecycle planning requires LTOR_RUN_TOR_RUNTIME_TESTS=1 and explicit opt-in.",
            false,
        );
    }
    if !request.bootstrap_attempt_gate {
        return blocked_plan_result(
            TorRuntimePrivateAlphaTorDaemonLifecycleStage::GatedBlocked,
            TorRuntimePrivateAlphaTorDaemonLifecycleScaffoldState::BootstrapAttemptGateRequired,
            TorRuntimePrivateAlphaTorDaemonLifecycleScaffoldDecision::Block,
            "bootstrap_attempt_gate_required",
            "Daemon lifecycle planning requires LTOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_ATTEMPT=1.",
            false,
        );
    }
    if !request.manual_validation_acknowledged {
        return blocked_plan_result(
            TorRuntimePrivateAlphaTorDaemonLifecycleStage::GatedBlocked,
            TorRuntimePrivateAlphaTorDaemonLifecycleScaffoldState::ManualValidationRequired,
            TorRuntimePrivateAlphaTorDaemonLifecycleScaffoldDecision::Block,
            "manual_validation_required",
            "Manual validation acknowledgement is required before daemon command planning.",
            false,
        );
    }
    if !request.developer_binary_configured {
        return blocked_plan_result(
            TorRuntimePrivateAlphaTorDaemonLifecycleStage::NotConfigured,
            TorRuntimePrivateAlphaTorDaemonLifecycleScaffoldState::DaemonLifecycleScaffoldOnly,
            TorRuntimePrivateAlphaTorDaemonLifecycleScaffoldDecision::Block,
            "developer_binary_required",
            "A developer-supplied Tor binary must be configured before planning a daemon command.",
            false,
        );
    }
    if !request.data_dir_contains_ltor_tor_runtime {
        return blocked_plan_result(
            TorRuntimePrivateAlphaTorDaemonLifecycleStage::NotConfigured,
            TorRuntimePrivateAlphaTorDaemonLifecycleScaffoldState::DaemonLifecycleScaffoldOnly,
            TorRuntimePrivateAlphaTorDaemonLifecycleScaffoldDecision::Block,
            "approved_data_dir_required",
            "LTOR_TOR_DATA_DIR must be an approved temp path containing ltor-tor-runtime.",
            false,
        );
    }
    if !request.socks_host_is_loopback || !request.socks_port_is_9050 {
        return blocked_plan_result(
            TorRuntimePrivateAlphaTorDaemonLifecycleStage::NotConfigured,
            TorRuntimePrivateAlphaTorDaemonLifecycleScaffoldState::DaemonLifecycleScaffoldOnly,
            TorRuntimePrivateAlphaTorDaemonLifecycleScaffoldDecision::Block,
            "loopback_socks_required",
            "Daemon planning requires LTOR_TOR_SOCKS_HOST=127.0.0.1 and LTOR_TOR_SOCKS_PORT=9050.",
            false,
        );
    }
    if !request.control_port_unset {
        return blocked_plan_result(
            TorRuntimePrivateAlphaTorDaemonLifecycleStage::GatedBlocked,
            TorRuntimePrivateAlphaTorDaemonLifecycleScaffoldState::DaemonLifecycleScaffoldOnly,
            TorRuntimePrivateAlphaTorDaemonLifecycleScaffoldDecision::Deny,
            "control_port_must_remain_unset",
            "LTOR_TOR_CONTROL_PORT must remain unset for the default daemon lifecycle scaffold.",
            false,
        );
    }
    if !request.cef_proxy_apply_env_unset {
        return blocked_plan_result(
            TorRuntimePrivateAlphaTorDaemonLifecycleStage::GatedBlocked,
            TorRuntimePrivateAlphaTorDaemonLifecycleScaffoldState::NotReadyForBrowsing,
            TorRuntimePrivateAlphaTorDaemonLifecycleScaffoldDecision::NotReadyForBrowsing,
            "cef_proxy_apply_env_must_remain_unset",
            "CEF proxy apply readiness must remain unset during Tor-only daemon lifecycle planning.",
            false,
        );
    }

    // All gates satisfied for *planning* only. Daemon start remains blocked on this scaffold branch.
    blocked_plan_result(
        TorRuntimePrivateAlphaTorDaemonLifecycleStage::CommandPlanned,
        TorRuntimePrivateAlphaTorDaemonLifecycleScaffoldState::CommandPlannedDaemonStartBlocked,
        TorRuntimePrivateAlphaTorDaemonLifecycleScaffoldDecision::CommandPlannedDaemonStartBlocked,
        "command_planned_daemon_start_blocked",
        "Daemon command shape is planned; live daemon start remains blocked on this scaffold.",
        true,
    )
}

/// Helper for tests/docs: check whether a data-dir string contains the approved marker.
pub fn data_dir_contains_approved_marker(data_dir: &str) -> bool {
    data_dir.contains(REQUIRED_DATA_DIR_MARKER)
}

/// Helper for tests/docs: loopback socks host check.
pub fn socks_host_is_required_loopback(host: &str) -> bool {
    host == REQUIRED_SOCKS_HOST
}

/// Helper for tests/docs: required socks port check.
pub fn socks_port_is_required(port: &str) -> bool {
    port == REQUIRED_SOCKS_PORT
}

/// Returns true when the dedicated bootstrap attempt env var is set to `1`.
pub fn private_alpha_tor_bootstrap_attempt_enabled() -> bool {
    std::env::var(DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_LIFECYCLE_SCAFFOLD_BOOTSTRAP_ATTEMPT_ENV_VAR)
        .map(|value| value == "1")
        .unwrap_or(false)
}

/// Plans daemon lifecycle scaffold diagnostics. Never starts a daemon.
pub fn plan_tor_runtime_private_alpha_tor_daemon_lifecycle_scaffold(
) -> TorRuntimePrivateAlphaTorDaemonLifecycleScaffoldDiagnostics {
    let explicit_opt_in = tor_runtime_tests_enabled();
    let state = if !explicit_opt_in {
        TorRuntimePrivateAlphaTorDaemonLifecycleScaffoldState::DaemonLifecycleScaffoldOnly
    } else {
        TorRuntimePrivateAlphaTorDaemonLifecycleScaffoldState::CommandPlannedDaemonStartBlocked
    };

    TorRuntimePrivateAlphaTorDaemonLifecycleScaffoldDiagnostics {
        tor_private_alpha_tor_daemon_lifecycle_scaffold_enabled:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_LIFECYCLE_SCAFFOLD_ENABLED,
        tor_private_alpha_tor_daemon_lifecycle_scaffold_enabled_by_default:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_LIFECYCLE_SCAFFOLD_ENABLED_BY_DEFAULT,
        tor_private_alpha_tor_daemon_lifecycle_scaffold_diagnostics_only:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_LIFECYCLE_SCAFFOLD_DIAGNOSTICS_ONLY,
        tor_private_alpha_tor_daemon_lifecycle_scaffold_state: if !explicit_opt_in {
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_LIFECYCLE_SCAFFOLD_STATE
        } else {
            state.as_str()
        },
        tor_private_alpha_tor_daemon_lifecycle_scaffold_decision:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_LIFECYCLE_SCAFFOLD_DECISION,
        tor_private_alpha_tor_daemon_lifecycle_scaffold_stage:
            TorRuntimePrivateAlphaTorDaemonLifecycleStage::DaemonStartNotAttempted.as_str(),
        tor_private_alpha_tor_daemon_lifecycle_scaffold_requires_explicit_opt_in:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_LIFECYCLE_SCAFFOLD_REQUIRES_EXPLICIT_OPT_IN,
        tor_private_alpha_tor_daemon_lifecycle_scaffold_requires_bootstrap_attempt_gate:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_LIFECYCLE_SCAFFOLD_REQUIRES_BOOTSTRAP_ATTEMPT_GATE,
        tor_private_alpha_tor_daemon_lifecycle_scaffold_requires_manual_validation:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_LIFECYCLE_SCAFFOLD_REQUIRES_MANUAL_VALIDATION,
        tor_private_alpha_tor_daemon_lifecycle_scaffold_requires_developer_binary:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_LIFECYCLE_SCAFFOLD_REQUIRES_DEVELOPER_BINARY,
        tor_private_alpha_tor_daemon_lifecycle_scaffold_requires_approved_data_dir:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_LIFECYCLE_SCAFFOLD_REQUIRES_APPROVED_DATA_DIR,
        tor_private_alpha_tor_daemon_lifecycle_scaffold_requires_loopback_socks:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_LIFECYCLE_SCAFFOLD_REQUIRES_LOOPBACK_SOCKS,
        tor_private_alpha_tor_daemon_lifecycle_scaffold_control_port_disabled_by_default:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_LIFECYCLE_SCAFFOLD_CONTROL_PORT_DISABLED_BY_DEFAULT,
        tor_private_alpha_tor_daemon_lifecycle_scaffold_command_planned_shape_documented: true,
        tor_private_alpha_tor_daemon_lifecycle_scaffold_daemon_start_attempted:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_LIFECYCLE_SCAFFOLD_DAEMON_START_ATTEMPTED,
        tor_private_alpha_tor_daemon_lifecycle_scaffold_output_capture_active:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_LIFECYCLE_SCAFFOLD_OUTPUT_CAPTURE_ACTIVE,
        tor_private_alpha_tor_daemon_lifecycle_scaffold_shutdown_requested:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_LIFECYCLE_SCAFFOLD_SHUTDOWN_REQUESTED,
        tor_private_alpha_tor_daemon_lifecycle_scaffold_cleanup_attempted:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_LIFECYCLE_SCAFFOLD_CLEANUP_ATTEMPTED,
        tor_private_alpha_tor_daemon_lifecycle_scaffold_called_by_default:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_LIFECYCLE_SCAFFOLD_CALLED_BY_DEFAULT,
        tor_private_alpha_tor_daemon_lifecycle_scaffold_called_in_ci:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_LIFECYCLE_SCAFFOLD_CALLED_IN_CI,
        tor_private_alpha_tor_daemon_lifecycle_scaffold_authorizes_cef_proxy_apply:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_LIFECYCLE_SCAFFOLD_AUTHORIZES_CEF_PROXY_APPLY,
        tor_private_alpha_tor_daemon_lifecycle_scaffold_authorizes_browsing:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_LIFECYCLE_SCAFFOLD_AUTHORIZES_BROWSING,
        tor_private_alpha_tor_daemon_lifecycle_scaffold_public_release_ready:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_LIFECYCLE_SCAFFOLD_PUBLIC_RELEASE_READY,
        tor_private_alpha_tor_daemon_lifecycle_scaffold_future_branch_recommendation:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_LIFECYCLE_SCAFFOLD_FUTURE_BRANCH_RECOMMENDATION,
        tor_private_alpha_tor_daemon_lifecycle_scaffold_bootstrap_attempt_env_var:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_LIFECYCLE_SCAFFOLD_BOOTSTRAP_ATTEMPT_ENV_VAR,
        tor_private_alpha_tor_daemon_lifecycle_scaffold_check_command:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_LIFECYCLE_SCAFFOLD_CHECK_COMMAND,
        tor_private_alpha_tor_daemon_lifecycle_scaffold_doc:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_LIFECYCLE_SCAFFOLD_DOC,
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

    fn all_gates_request() -> PrivateAlphaTorDaemonLifecyclePlanRequest {
        PrivateAlphaTorDaemonLifecyclePlanRequest {
            explicit_opt_in: true,
            bootstrap_attempt_gate: true,
            manual_validation_acknowledged: true,
            developer_binary_configured: true,
            data_dir_contains_ltor_tor_runtime: true,
            socks_host_is_loopback: true,
            socks_port_is_9050: true,
            control_port_unset: true,
            cef_proxy_apply_env_unset: true,
        }
    }

    #[test]
    fn daemon_lifecycle_scaffold_remains_inert_by_default() {
        let _env = ClearedTorRuntimeTestEnv::new();
        std::env::remove_var(
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_LIFECYCLE_SCAFFOLD_BOOTSTRAP_ATTEMPT_ENV_VAR,
        );

        let diagnostics = plan_tor_runtime_private_alpha_tor_daemon_lifecycle_scaffold();
        assert!(diagnostics.is_daemon_lifecycle_scaffold_inert_by_default());
        assert!(
            !diagnostics.tor_private_alpha_tor_daemon_lifecycle_scaffold_daemon_start_attempted
        );
        assert!(!diagnostics.tor_private_alpha_tor_daemon_lifecycle_scaffold_output_capture_active);
        assert!(!diagnostics.tor_private_alpha_tor_daemon_lifecycle_scaffold_shutdown_requested);
        assert!(!diagnostics.tor_private_alpha_tor_daemon_lifecycle_scaffold_cleanup_attempted);
        assert!(!diagnostics.tor_control_port_used);
        assert!(!diagnostics.tor_socks_port_probed);
        assert!(!diagnostics.cef_proxy_apply_performed);
        assert!(!diagnostics.external_browsing_unlocked);
        assert!(!diagnostics.tor_private_alpha_tor_daemon_lifecycle_scaffold_called_in_ci);
        assert_eq!(
            diagnostics.tor_private_alpha_tor_daemon_lifecycle_scaffold_bootstrap_attempt_env_var,
            "LTOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_ATTEMPT"
        );
        assert!(!private_alpha_tor_bootstrap_attempt_enabled());
    }

    #[test]
    fn missing_gates_block_daemon_plan() {
        let _env = ClearedTorRuntimeTestEnv::new();
        let mut request = all_gates_request();
        request.bootstrap_attempt_gate = false;
        // Even with explicit_opt_in true in the request, tor_runtime_tests_enabled is false
        // under ClearedTorRuntimeTestEnv, so the first gate is explicit_opt_in_required.
        let result = evaluate_private_alpha_tor_daemon_lifecycle_plan(&request);
        assert!(!result.daemon_start_attempted);
        assert!(!result.command_planned);
        assert_eq!(result.reason_code, "explicit_opt_in_required");
    }

    #[test]
    fn control_port_set_is_denied_when_opt_in_present() {
        let _env = ClearedTorRuntimeTestEnv::new();
        std::env::set_var("LTOR_RUN_TOR_RUNTIME_TESTS", "1");
        let mut request = all_gates_request();
        request.control_port_unset = false;
        let result = evaluate_private_alpha_tor_daemon_lifecycle_plan(&request);
        assert_eq!(result.reason_code, "control_port_must_remain_unset");
        assert!(!result.daemon_start_attempted);
        assert!(!result.control_port_used);
        std::env::remove_var("LTOR_RUN_TOR_RUNTIME_TESTS");
    }

    #[test]
    fn cef_proxy_apply_env_set_is_rejected_when_opt_in_present() {
        let _env = ClearedTorRuntimeTestEnv::new();
        std::env::set_var("LTOR_RUN_TOR_RUNTIME_TESTS", "1");
        let mut request = all_gates_request();
        request.cef_proxy_apply_env_unset = false;
        let result = evaluate_private_alpha_tor_daemon_lifecycle_plan(&request);
        assert_eq!(result.reason_code, "cef_proxy_apply_env_must_remain_unset");
        assert!(!result.cef_proxy_apply_performed);
        assert!(!result.external_browsing_unlocked);
        std::env::remove_var("LTOR_RUN_TOR_RUNTIME_TESTS");
    }

    #[test]
    fn all_gates_plan_command_but_do_not_start_daemon() {
        let _env = ClearedTorRuntimeTestEnv::new();
        std::env::set_var("LTOR_RUN_TOR_RUNTIME_TESTS", "1");
        let result = evaluate_private_alpha_tor_daemon_lifecycle_plan(&all_gates_request());
        assert!(result.command_planned);
        assert!(!result.daemon_start_attempted);
        assert!(!result.output_capture_active);
        assert!(!result.shutdown_requested);
        assert!(!result.cleanup_attempted);
        assert_eq!(result.stage.as_str(), "command_planned");
        assert_eq!(result.reason_code, "command_planned_daemon_start_blocked");
        let planned = result.planned_command.expect("planned command");
        assert_eq!(planned.data_directory_arg, "--DataDirectory");
        assert_eq!(planned.socks_port_arg, "--SocksPort");
        assert_eq!(planned.socks_port_value_placeholder, "127.0.0.1:9050");
        assert!(!planned.control_port_arg_planned);
        assert!(!planned.shell_invocation_planned);
        assert!(!planned.cef_involved);
        assert!(!planned.browser_involved);
        std::env::remove_var("LTOR_RUN_TOR_RUNTIME_TESTS");
    }

    #[test]
    fn planned_command_shape_is_fixed_and_non_shell() {
        let planned = planned_private_alpha_tor_daemon_command_shape();
        assert_eq!(planned.data_directory_arg, "--DataDirectory");
        assert_eq!(planned.socks_port_arg, "--SocksPort");
        assert!(!planned.control_port_arg_planned);
        assert!(!planned.shell_invocation_planned);
    }

    #[test]
    fn data_dir_and_socks_helpers() {
        assert!(data_dir_contains_approved_marker(
            "/tmp/ltor-tor-runtime.abc"
        ));
        assert!(!data_dir_contains_approved_marker("/tmp/other"));
        assert!(socks_host_is_required_loopback("127.0.0.1"));
        assert!(!socks_host_is_required_loopback("0.0.0.0"));
        assert!(socks_port_is_required("9050"));
        assert!(!socks_port_is_required("9051"));
    }

    #[test]
    fn lifecycle_stage_labels_are_stable() {
        assert_eq!(
            TorRuntimePrivateAlphaTorDaemonLifecycleStage::NotConfigured.as_str(),
            "not_configured"
        );
        assert_eq!(
            TorRuntimePrivateAlphaTorDaemonLifecycleStage::GatedBlocked.as_str(),
            "gated_blocked"
        );
        assert_eq!(
            TorRuntimePrivateAlphaTorDaemonLifecycleStage::CommandPlanned.as_str(),
            "command_planned"
        );
        assert_eq!(
            TorRuntimePrivateAlphaTorDaemonLifecycleStage::DaemonStartNotAttempted.as_str(),
            "daemon_start_not_attempted"
        );
        assert_eq!(
            TorRuntimePrivateAlphaTorDaemonLifecycleStage::OutputCaptureNotActive.as_str(),
            "output_capture_not_active"
        );
        assert_eq!(
            TorRuntimePrivateAlphaTorDaemonLifecycleStage::ShutdownNotRequested.as_str(),
            "shutdown_not_requested"
        );
        assert_eq!(
            TorRuntimePrivateAlphaTorDaemonLifecycleStage::CleanupNotAttempted.as_str(),
            "cleanup_not_attempted"
        );
    }
}
