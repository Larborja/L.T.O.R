//! Private-alpha Tor daemon shutdown/cleanup scaffold (diagnostics/planning only).
//!
//! Plans future shutdown of a repo-owned child Tor daemon and cleanup of an approved temp
//! `LTOR_TOR_DATA_DIR` containing `ltor-tor-runtime`. This module does **not** spawn Tor,
//! send signals, kill processes, delete directories, query the control port, probe SOCKS,
//! apply CEF proxy settings, launch the CEF app, or unlock browsing. Tests use synthetic
//! states and path strings only.

use ltor_core::{
    DEFAULT_CEF_PROXY_APPLY_PERFORMED, DEFAULT_CLEARNET_FALLBACK_ALLOWED,
    DEFAULT_PROXY_BYPASS_ALLOWED, DEFAULT_TOR_CONTROL_PORT_QUERIED, DEFAULT_TOR_CONTROL_PORT_USED,
    DEFAULT_TOR_LAUNCH_UNLOCKS_EXTERNAL_BROWSING,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_SHUTDOWN_CLEANUP_SCAFFOLD_AUTHORIZES_BROWSING,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_SHUTDOWN_CLEANUP_SCAFFOLD_AUTHORIZES_CEF_PROXY_APPLY,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_SHUTDOWN_CLEANUP_SCAFFOLD_BOOTSTRAP_ATTEMPT_ENV_VAR,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_SHUTDOWN_CLEANUP_SCAFFOLD_CALLED_BY_DEFAULT,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_SHUTDOWN_CLEANUP_SCAFFOLD_CALLED_IN_CI,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_SHUTDOWN_CLEANUP_SCAFFOLD_CHECK_COMMAND,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_SHUTDOWN_CLEANUP_SCAFFOLD_DECISION,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_SHUTDOWN_CLEANUP_SCAFFOLD_DIAGNOSTICS_ONLY,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_SHUTDOWN_CLEANUP_SCAFFOLD_DOC,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_SHUTDOWN_CLEANUP_SCAFFOLD_ENABLED,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_SHUTDOWN_CLEANUP_SCAFFOLD_ENABLED_BY_DEFAULT,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_SHUTDOWN_CLEANUP_SCAFFOLD_FUTURE_BRANCH_RECOMMENDATION,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_SHUTDOWN_CLEANUP_SCAFFOLD_LIVE_CLEANUP_ACTIVE,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_SHUTDOWN_CLEANUP_SCAFFOLD_LIVE_SHUTDOWN_ACTIVE,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_SHUTDOWN_CLEANUP_SCAFFOLD_MAX_INSPECTION_DEPTH,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_SHUTDOWN_CLEANUP_SCAFFOLD_MAX_LISTED_ENTRIES,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_SHUTDOWN_CLEANUP_SCAFFOLD_PUBLIC_RELEASE_READY,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_SHUTDOWN_CLEANUP_SCAFFOLD_REQUIRED_DATA_DIR_MARKER,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_SHUTDOWN_CLEANUP_SCAFFOLD_REQUIRES_APPROVED_TEMP_DATA_DIR,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_SHUTDOWN_CLEANUP_SCAFFOLD_REQUIRES_BOOTSTRAP_ATTEMPT_GATE,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_SHUTDOWN_CLEANUP_SCAFFOLD_REQUIRES_EXPLICIT_OPT_IN,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_SHUTDOWN_CLEANUP_SCAFFOLD_REQUIRES_LIVE_SPAWN_EXECUTE,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_SHUTDOWN_CLEANUP_SCAFFOLD_REQUIRES_MANUAL_VALIDATION,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_SHUTDOWN_CLEANUP_SCAFFOLD_STATE,
    DEFAULT_TOR_SOCKS_PORT_PROBED,
};

use crate::tor_runtime_tests_enabled;

/// Synthetic approved temp data-dir path label for docs/tests only — not a live directory.
pub const FAKE_NON_LIVE_APPROVED_TEMP_DATA_DIR_SAMPLE: &str =
    "/tmp/ltor-tor-runtime.FAKE_NON_LIVE_SAMPLE";

/// Synthetic rejected home/project path label for docs/tests only.
pub const FAKE_NON_LIVE_REJECTED_HOME_DATA_DIR_SAMPLE: &str =
    "/Users/example/Documents/LTOR/ltor-browser-code";

/// Shutdown classification states for a future repo-owned child Tor daemon.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorRuntimePrivateAlphaTorDaemonShutdownState {
    ShutdownNotConfigured,
    ShutdownGatedBlocked,
    ShutdownPlanned,
    ShutdownNotRequested,
    BoundedWaitPlanned,
    TerminateIfNeededPlanned,
    ProcessExitNotConfirmed,
}

impl TorRuntimePrivateAlphaTorDaemonShutdownState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::ShutdownNotConfigured => "shutdown_not_configured",
            Self::ShutdownGatedBlocked => "shutdown_gated_blocked",
            Self::ShutdownPlanned => "shutdown_planned",
            Self::ShutdownNotRequested => "shutdown_not_requested",
            Self::BoundedWaitPlanned => "bounded_wait_planned",
            Self::TerminateIfNeededPlanned => "terminate_if_needed_planned",
            Self::ProcessExitNotConfirmed => "process_exit_not_confirmed",
        }
    }
}

/// Cleanup classification states for a future approved temp data directory.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorRuntimePrivateAlphaTorDaemonCleanupState {
    CleanupNotConfigured,
    CleanupPlanned,
    DataDirInspectionPlanned,
    DataDirRemovalPlanned,
    CleanupNotAttempted,
}

impl TorRuntimePrivateAlphaTorDaemonCleanupState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::CleanupNotConfigured => "cleanup_not_configured",
            Self::CleanupPlanned => "cleanup_planned",
            Self::DataDirInspectionPlanned => "data_dir_inspection_planned",
            Self::DataDirRemovalPlanned => "data_dir_removal_planned",
            Self::CleanupNotAttempted => "cleanup_not_attempted",
        }
    }
}

/// High-level scaffold state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorRuntimePrivateAlphaTorDaemonShutdownCleanupScaffoldState {
    ShutdownCleanupScaffoldOnly,
    ExplicitOptInRequired,
    BootstrapAttemptGateRequired,
    ManualValidationRequired,
    LiveSpawnExecuteRequired,
    ApprovedTempDataDirRequired,
    ShutdownCleanupPlannedLiveBlocked,
    NotReadyForBrowsing,
    InertInCi,
}

impl TorRuntimePrivateAlphaTorDaemonShutdownCleanupScaffoldState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::ShutdownCleanupScaffoldOnly => "shutdown_cleanup_scaffold_only",
            Self::ExplicitOptInRequired => "explicit_opt_in_required",
            Self::BootstrapAttemptGateRequired => "bootstrap_attempt_gate_required",
            Self::ManualValidationRequired => "manual_validation_required",
            Self::LiveSpawnExecuteRequired => "live_spawn_execute_required",
            Self::ApprovedTempDataDirRequired => "approved_temp_data_dir_required",
            Self::ShutdownCleanupPlannedLiveBlocked => "shutdown_cleanup_planned_live_blocked",
            Self::NotReadyForBrowsing => "not_ready_for_browsing",
            Self::InertInCi => "inert_in_ci",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorRuntimePrivateAlphaTorDaemonShutdownCleanupScaffoldDecision {
    Deny,
    Block,
    ShutdownCleanupScaffoldOnly,
    ExplicitOptInRequired,
    ShutdownCleanupPlannedLiveBlocked,
    NotReadyForBrowsing,
}

impl TorRuntimePrivateAlphaTorDaemonShutdownCleanupScaffoldDecision {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Deny => "deny",
            Self::Block => "block",
            Self::ShutdownCleanupScaffoldOnly => "shutdown_cleanup_scaffold_only",
            Self::ExplicitOptInRequired => "explicit_opt_in_required",
            Self::ShutdownCleanupPlannedLiveBlocked => "shutdown_cleanup_planned_live_blocked",
            Self::NotReadyForBrowsing => "not_ready_for_browsing",
        }
    }
}

/// Inputs used only to *plan* future shutdown/cleanup. Never acts on OS processes or files.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PrivateAlphaTorDaemonShutdownCleanupPlanRequest {
    pub explicit_opt_in: bool,
    pub live_spawn_execute: bool,
    pub bootstrap_attempt_gate: bool,
    pub manual_validation_acknowledged: bool,
    pub control_port_unset: bool,
    pub cef_proxy_apply_env_unset: bool,
    pub owned_child_process_handle_modeled: bool,
    pub data_dir_path_synthetic: String,
}

/// Result of evaluating a shutdown/cleanup plan without live actions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorRuntimePrivateAlphaTorDaemonShutdownCleanupPlanResult {
    pub shutdown_state: TorRuntimePrivateAlphaTorDaemonShutdownState,
    pub cleanup_state: TorRuntimePrivateAlphaTorDaemonCleanupState,
    pub scaffold_state: TorRuntimePrivateAlphaTorDaemonShutdownCleanupScaffoldState,
    pub decision: TorRuntimePrivateAlphaTorDaemonShutdownCleanupScaffoldDecision,
    pub reason_code: &'static str,
    pub user_safe_message: &'static str,
    pub shutdown_planned: bool,
    pub cleanup_planned: bool,
    pub live_shutdown_active: bool,
    pub live_cleanup_active: bool,
    pub process_signal_sent: bool,
    pub arbitrary_pid_kill_allowed: bool,
    pub system_tor_kill_allowed: bool,
    pub data_dir_removal_attempted: bool,
    pub control_port_used: bool,
    pub socks_port_probed: bool,
    pub cef_proxy_apply_performed: bool,
    pub external_browsing_unlocked: bool,
    pub public_release_ready: bool,
}

/// Synthetic path-policy result — string checks only; no filesystem access.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrivateAlphaTorDaemonCleanupDataDirPolicyResult {
    pub approved_for_future_cleanup_planning: bool,
    pub contains_required_marker: bool,
    pub looks_like_temp_directory: bool,
    pub rejected_as_home_project_or_binary_path: bool,
    pub max_inspection_depth: usize,
    pub max_listed_entries: usize,
    pub reason_code: &'static str,
}

/// CI-safe diagnostics for the shutdown/cleanup scaffold.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorRuntimePrivateAlphaTorDaemonShutdownCleanupScaffoldDiagnostics {
    pub tor_private_alpha_tor_daemon_shutdown_cleanup_scaffold_enabled: bool,
    pub tor_private_alpha_tor_daemon_shutdown_cleanup_scaffold_enabled_by_default: bool,
    pub tor_private_alpha_tor_daemon_shutdown_cleanup_scaffold_diagnostics_only: bool,
    pub tor_private_alpha_tor_daemon_shutdown_cleanup_scaffold_state: &'static str,
    pub tor_private_alpha_tor_daemon_shutdown_cleanup_scaffold_decision: &'static str,
    pub tor_private_alpha_tor_daemon_shutdown_cleanup_scaffold_shutdown_state: &'static str,
    pub tor_private_alpha_tor_daemon_shutdown_cleanup_scaffold_cleanup_state: &'static str,
    pub tor_private_alpha_tor_daemon_shutdown_cleanup_scaffold_requires_explicit_opt_in: bool,
    pub tor_private_alpha_tor_daemon_shutdown_cleanup_scaffold_requires_bootstrap_attempt_gate:
        bool,
    pub tor_private_alpha_tor_daemon_shutdown_cleanup_scaffold_requires_manual_validation: bool,
    pub tor_private_alpha_tor_daemon_shutdown_cleanup_scaffold_requires_live_spawn_execute: bool,
    pub tor_private_alpha_tor_daemon_shutdown_cleanup_scaffold_requires_approved_temp_data_dir:
        bool,
    pub tor_private_alpha_tor_daemon_shutdown_cleanup_scaffold_live_shutdown_active: bool,
    pub tor_private_alpha_tor_daemon_shutdown_cleanup_scaffold_live_cleanup_active: bool,
    pub tor_private_alpha_tor_daemon_shutdown_cleanup_scaffold_max_inspection_depth: usize,
    pub tor_private_alpha_tor_daemon_shutdown_cleanup_scaffold_max_listed_entries: usize,
    pub tor_private_alpha_tor_daemon_shutdown_cleanup_scaffold_called_by_default: bool,
    pub tor_private_alpha_tor_daemon_shutdown_cleanup_scaffold_called_in_ci: bool,
    pub tor_private_alpha_tor_daemon_shutdown_cleanup_scaffold_authorizes_cef_proxy_apply: bool,
    pub tor_private_alpha_tor_daemon_shutdown_cleanup_scaffold_authorizes_browsing: bool,
    pub tor_private_alpha_tor_daemon_shutdown_cleanup_scaffold_public_release_ready: bool,
    pub tor_private_alpha_tor_daemon_shutdown_cleanup_scaffold_future_branch_recommendation:
        &'static str,
    pub tor_private_alpha_tor_daemon_shutdown_cleanup_scaffold_bootstrap_attempt_env_var:
        &'static str,
    pub tor_private_alpha_tor_daemon_shutdown_cleanup_scaffold_check_command: &'static str,
    pub tor_private_alpha_tor_daemon_shutdown_cleanup_scaffold_doc: &'static str,
    pub tor_control_port_used: bool,
    pub tor_control_port_queried: bool,
    pub tor_socks_port_probed: bool,
    pub cef_proxy_apply_performed: bool,
    pub external_browsing_unlocked: bool,
    pub direct_clearnet_fallback_allowed: bool,
    pub proxy_bypass_allowed: bool,
}

impl TorRuntimePrivateAlphaTorDaemonShutdownCleanupScaffoldDiagnostics {
    pub fn scaffold_defaults() -> Self {
        plan_tor_runtime_private_alpha_tor_daemon_shutdown_cleanup_scaffold()
    }

    pub fn is_shutdown_cleanup_scaffold_inert_by_default(&self) -> bool {
        self.tor_private_alpha_tor_daemon_shutdown_cleanup_scaffold_enabled
            && !self.tor_private_alpha_tor_daemon_shutdown_cleanup_scaffold_enabled_by_default
            && self.tor_private_alpha_tor_daemon_shutdown_cleanup_scaffold_diagnostics_only
            && self.tor_private_alpha_tor_daemon_shutdown_cleanup_scaffold_requires_explicit_opt_in
            && self
                .tor_private_alpha_tor_daemon_shutdown_cleanup_scaffold_requires_bootstrap_attempt_gate
            && self
                .tor_private_alpha_tor_daemon_shutdown_cleanup_scaffold_requires_manual_validation
            && self
                .tor_private_alpha_tor_daemon_shutdown_cleanup_scaffold_requires_live_spawn_execute
            && self
                .tor_private_alpha_tor_daemon_shutdown_cleanup_scaffold_requires_approved_temp_data_dir
            && !self.tor_private_alpha_tor_daemon_shutdown_cleanup_scaffold_live_shutdown_active
            && !self.tor_private_alpha_tor_daemon_shutdown_cleanup_scaffold_live_cleanup_active
            && !self.tor_private_alpha_tor_daemon_shutdown_cleanup_scaffold_called_by_default
            && !self.tor_private_alpha_tor_daemon_shutdown_cleanup_scaffold_called_in_ci
            && !self
                .tor_private_alpha_tor_daemon_shutdown_cleanup_scaffold_authorizes_cef_proxy_apply
            && !self.tor_private_alpha_tor_daemon_shutdown_cleanup_scaffold_authorizes_browsing
            && !self.tor_private_alpha_tor_daemon_shutdown_cleanup_scaffold_public_release_ready
            && !self.tor_control_port_used
            && !self.tor_control_port_queried
            && !self.tor_socks_port_probed
            && !self.cef_proxy_apply_performed
            && !self.external_browsing_unlocked
            && !self.direct_clearnet_fallback_allowed
            && !self.proxy_bypass_allowed
    }
}

fn blocked_plan_result(
    shutdown_state: TorRuntimePrivateAlphaTorDaemonShutdownState,
    cleanup_state: TorRuntimePrivateAlphaTorDaemonCleanupState,
    scaffold_state: TorRuntimePrivateAlphaTorDaemonShutdownCleanupScaffoldState,
    decision: TorRuntimePrivateAlphaTorDaemonShutdownCleanupScaffoldDecision,
    reason_code: &'static str,
    user_safe_message: &'static str,
    shutdown_planned: bool,
    cleanup_planned: bool,
) -> TorRuntimePrivateAlphaTorDaemonShutdownCleanupPlanResult {
    TorRuntimePrivateAlphaTorDaemonShutdownCleanupPlanResult {
        shutdown_state,
        cleanup_state,
        scaffold_state,
        decision,
        reason_code,
        user_safe_message,
        shutdown_planned,
        cleanup_planned,
        live_shutdown_active: false,
        live_cleanup_active: false,
        process_signal_sent: false,
        arbitrary_pid_kill_allowed: false,
        system_tor_kill_allowed: false,
        data_dir_removal_attempted: false,
        control_port_used: false,
        socks_port_probed: false,
        cef_proxy_apply_performed: false,
        external_browsing_unlocked: false,
        public_release_ready: false,
    }
}

fn looks_like_temp_directory(path: &str) -> bool {
    let lower = path.to_ascii_lowercase();
    lower.contains("/tmp/")
        || lower.starts_with("/tmp")
        || lower.contains("/var/folders/")
        || lower.contains("/temp/")
        || lower.contains("\\temp\\")
        || lower.contains("tmpdir")
}

fn looks_like_forbidden_cleanup_path(path: &str) -> bool {
    let lower = path.to_ascii_lowercase();
    if path == "/" || path.is_empty() || path == "~" {
        return true;
    }
    if lower.contains("ltor-browser-code") {
        return true;
    }
    if lower.contains("ltor-local-prereqs") {
        return true;
    }
    if lower.contains("chromium embedded") || lower.contains("/cef") || lower.contains("libcef") {
        return true;
    }
    // Reject bare home or Documents roots that are not also temp-marked.
    if (lower.contains("/users/") || lower.contains("/home/")) && !looks_like_temp_directory(path) {
        return true;
    }
    false
}

/// String-only policy check for a future approved temp data dir. Does not touch the filesystem.
pub fn evaluate_private_alpha_tor_daemon_cleanup_data_dir_policy(
    synthetic_path: &str,
) -> PrivateAlphaTorDaemonCleanupDataDirPolicyResult {
    let marker =
        DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_SHUTDOWN_CLEANUP_SCAFFOLD_REQUIRED_DATA_DIR_MARKER;
    let contains_required_marker = synthetic_path.contains(marker);
    let looks_like_temp = looks_like_temp_directory(synthetic_path);
    let rejected = looks_like_forbidden_cleanup_path(synthetic_path);
    let approved = contains_required_marker && looks_like_temp && !rejected;

    let reason_code = if approved {
        "approved_temp_data_dir_for_cleanup_planning"
    } else if rejected {
        "forbidden_cleanup_path"
    } else if !contains_required_marker {
        "required_data_dir_marker_missing"
    } else if !looks_like_temp {
        "temp_directory_marker_missing"
    } else {
        "data_dir_not_approved"
    };

    PrivateAlphaTorDaemonCleanupDataDirPolicyResult {
        approved_for_future_cleanup_planning: approved,
        contains_required_marker,
        looks_like_temp_directory: looks_like_temp,
        rejected_as_home_project_or_binary_path: rejected,
        max_inspection_depth:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_SHUTDOWN_CLEANUP_SCAFFOLD_MAX_INSPECTION_DEPTH,
        max_listed_entries:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_SHUTDOWN_CLEANUP_SCAFFOLD_MAX_LISTED_ENTRIES,
        reason_code,
    }
}

/// Evaluates whether shutdown/cleanup may be *planned*. Never performs live shutdown/cleanup.
pub fn evaluate_private_alpha_tor_daemon_shutdown_cleanup_plan(
    request: &PrivateAlphaTorDaemonShutdownCleanupPlanRequest,
) -> TorRuntimePrivateAlphaTorDaemonShutdownCleanupPlanResult {
    if !request.explicit_opt_in || !tor_runtime_tests_enabled() {
        return blocked_plan_result(
            TorRuntimePrivateAlphaTorDaemonShutdownState::ShutdownGatedBlocked,
            TorRuntimePrivateAlphaTorDaemonCleanupState::CleanupNotAttempted,
            TorRuntimePrivateAlphaTorDaemonShutdownCleanupScaffoldState::ExplicitOptInRequired,
            TorRuntimePrivateAlphaTorDaemonShutdownCleanupScaffoldDecision::ExplicitOptInRequired,
            "explicit_opt_in_required",
            "Shutdown/cleanup planning requires LTOR_RUN_TOR_RUNTIME_TESTS=1 and explicit opt-in.",
            false,
            false,
        );
    }
    if !request.live_spawn_execute {
        return blocked_plan_result(
            TorRuntimePrivateAlphaTorDaemonShutdownState::ShutdownGatedBlocked,
            TorRuntimePrivateAlphaTorDaemonCleanupState::CleanupNotAttempted,
            TorRuntimePrivateAlphaTorDaemonShutdownCleanupScaffoldState::LiveSpawnExecuteRequired,
            TorRuntimePrivateAlphaTorDaemonShutdownCleanupScaffoldDecision::Block,
            "live_spawn_execute_required",
            "Shutdown/cleanup planning requires LTOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTE=1.",
            false,
            false,
        );
    }
    if !request.bootstrap_attempt_gate {
        return blocked_plan_result(
            TorRuntimePrivateAlphaTorDaemonShutdownState::ShutdownGatedBlocked,
            TorRuntimePrivateAlphaTorDaemonCleanupState::CleanupNotAttempted,
            TorRuntimePrivateAlphaTorDaemonShutdownCleanupScaffoldState::BootstrapAttemptGateRequired,
            TorRuntimePrivateAlphaTorDaemonShutdownCleanupScaffoldDecision::Block,
            "bootstrap_attempt_gate_required",
            "Shutdown/cleanup planning requires LTOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_ATTEMPT=1.",
            false,
            false,
        );
    }
    if !request.manual_validation_acknowledged {
        return blocked_plan_result(
            TorRuntimePrivateAlphaTorDaemonShutdownState::ShutdownGatedBlocked,
            TorRuntimePrivateAlphaTorDaemonCleanupState::CleanupNotAttempted,
            TorRuntimePrivateAlphaTorDaemonShutdownCleanupScaffoldState::ManualValidationRequired,
            TorRuntimePrivateAlphaTorDaemonShutdownCleanupScaffoldDecision::Block,
            "manual_validation_required",
            "Manual validation acknowledgement is required before shutdown/cleanup planning.",
            false,
            false,
        );
    }
    if !request.control_port_unset {
        return blocked_plan_result(
            TorRuntimePrivateAlphaTorDaemonShutdownState::ShutdownGatedBlocked,
            TorRuntimePrivateAlphaTorDaemonCleanupState::CleanupNotAttempted,
            TorRuntimePrivateAlphaTorDaemonShutdownCleanupScaffoldState::ShutdownCleanupScaffoldOnly,
            TorRuntimePrivateAlphaTorDaemonShutdownCleanupScaffoldDecision::Deny,
            "control_port_must_remain_unset",
            "LTOR_TOR_CONTROL_PORT must remain unset for the default shutdown/cleanup scaffold.",
            false,
            false,
        );
    }
    if !request.cef_proxy_apply_env_unset {
        return blocked_plan_result(
            TorRuntimePrivateAlphaTorDaemonShutdownState::ShutdownGatedBlocked,
            TorRuntimePrivateAlphaTorDaemonCleanupState::CleanupNotAttempted,
            TorRuntimePrivateAlphaTorDaemonShutdownCleanupScaffoldState::NotReadyForBrowsing,
            TorRuntimePrivateAlphaTorDaemonShutdownCleanupScaffoldDecision::NotReadyForBrowsing,
            "cef_proxy_apply_env_must_remain_unset",
            "CEF proxy apply readiness must remain unset during Tor-only shutdown/cleanup planning.",
            false,
            false,
        );
    }
    if !request.owned_child_process_handle_modeled {
        return blocked_plan_result(
            TorRuntimePrivateAlphaTorDaemonShutdownState::ShutdownNotConfigured,
            TorRuntimePrivateAlphaTorDaemonCleanupState::CleanupNotConfigured,
            TorRuntimePrivateAlphaTorDaemonShutdownCleanupScaffoldState::ShutdownCleanupScaffoldOnly,
            TorRuntimePrivateAlphaTorDaemonShutdownCleanupScaffoldDecision::Block,
            "owned_child_process_handle_required",
            "Shutdown planning models only a future repo-owned child-process handle; no arbitrary PID kill.",
            false,
            false,
        );
    }

    let data_dir_policy =
        evaluate_private_alpha_tor_daemon_cleanup_data_dir_policy(&request.data_dir_path_synthetic);
    if !data_dir_policy.approved_for_future_cleanup_planning {
        return blocked_plan_result(
            TorRuntimePrivateAlphaTorDaemonShutdownState::ShutdownPlanned,
            TorRuntimePrivateAlphaTorDaemonCleanupState::CleanupNotConfigured,
            TorRuntimePrivateAlphaTorDaemonShutdownCleanupScaffoldState::ApprovedTempDataDirRequired,
            TorRuntimePrivateAlphaTorDaemonShutdownCleanupScaffoldDecision::Block,
            data_dir_policy.reason_code,
            "Cleanup planning requires an approved temp LTOR_TOR_DATA_DIR containing ltor-tor-runtime.",
            true,
            false,
        );
    }

    // All gates satisfied for *planning* only. Live shutdown/cleanup remain blocked.
    blocked_plan_result(
        TorRuntimePrivateAlphaTorDaemonShutdownState::ShutdownPlanned,
        TorRuntimePrivateAlphaTorDaemonCleanupState::CleanupPlanned,
        TorRuntimePrivateAlphaTorDaemonShutdownCleanupScaffoldState::ShutdownCleanupPlannedLiveBlocked,
        TorRuntimePrivateAlphaTorDaemonShutdownCleanupScaffoldDecision::ShutdownCleanupPlannedLiveBlocked,
        "shutdown_cleanup_planned_live_blocked",
        "Shutdown/cleanup sequence is planned; live process signals and data-dir removal remain blocked.",
        true,
        true,
    )
}

/// Plans shutdown/cleanup scaffold diagnostics. Never performs live shutdown/cleanup.
pub fn plan_tor_runtime_private_alpha_tor_daemon_shutdown_cleanup_scaffold(
) -> TorRuntimePrivateAlphaTorDaemonShutdownCleanupScaffoldDiagnostics {
    TorRuntimePrivateAlphaTorDaemonShutdownCleanupScaffoldDiagnostics {
        tor_private_alpha_tor_daemon_shutdown_cleanup_scaffold_enabled:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_SHUTDOWN_CLEANUP_SCAFFOLD_ENABLED,
        tor_private_alpha_tor_daemon_shutdown_cleanup_scaffold_enabled_by_default:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_SHUTDOWN_CLEANUP_SCAFFOLD_ENABLED_BY_DEFAULT,
        tor_private_alpha_tor_daemon_shutdown_cleanup_scaffold_diagnostics_only:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_SHUTDOWN_CLEANUP_SCAFFOLD_DIAGNOSTICS_ONLY,
        tor_private_alpha_tor_daemon_shutdown_cleanup_scaffold_state:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_SHUTDOWN_CLEANUP_SCAFFOLD_STATE,
        tor_private_alpha_tor_daemon_shutdown_cleanup_scaffold_decision:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_SHUTDOWN_CLEANUP_SCAFFOLD_DECISION,
        tor_private_alpha_tor_daemon_shutdown_cleanup_scaffold_shutdown_state:
            TorRuntimePrivateAlphaTorDaemonShutdownState::ShutdownNotRequested.as_str(),
        tor_private_alpha_tor_daemon_shutdown_cleanup_scaffold_cleanup_state:
            TorRuntimePrivateAlphaTorDaemonCleanupState::CleanupNotAttempted.as_str(),
        tor_private_alpha_tor_daemon_shutdown_cleanup_scaffold_requires_explicit_opt_in:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_SHUTDOWN_CLEANUP_SCAFFOLD_REQUIRES_EXPLICIT_OPT_IN,
        tor_private_alpha_tor_daemon_shutdown_cleanup_scaffold_requires_bootstrap_attempt_gate:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_SHUTDOWN_CLEANUP_SCAFFOLD_REQUIRES_BOOTSTRAP_ATTEMPT_GATE,
        tor_private_alpha_tor_daemon_shutdown_cleanup_scaffold_requires_manual_validation:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_SHUTDOWN_CLEANUP_SCAFFOLD_REQUIRES_MANUAL_VALIDATION,
        tor_private_alpha_tor_daemon_shutdown_cleanup_scaffold_requires_live_spawn_execute:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_SHUTDOWN_CLEANUP_SCAFFOLD_REQUIRES_LIVE_SPAWN_EXECUTE,
        tor_private_alpha_tor_daemon_shutdown_cleanup_scaffold_requires_approved_temp_data_dir:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_SHUTDOWN_CLEANUP_SCAFFOLD_REQUIRES_APPROVED_TEMP_DATA_DIR,
        tor_private_alpha_tor_daemon_shutdown_cleanup_scaffold_live_shutdown_active:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_SHUTDOWN_CLEANUP_SCAFFOLD_LIVE_SHUTDOWN_ACTIVE,
        tor_private_alpha_tor_daemon_shutdown_cleanup_scaffold_live_cleanup_active:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_SHUTDOWN_CLEANUP_SCAFFOLD_LIVE_CLEANUP_ACTIVE,
        tor_private_alpha_tor_daemon_shutdown_cleanup_scaffold_max_inspection_depth:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_SHUTDOWN_CLEANUP_SCAFFOLD_MAX_INSPECTION_DEPTH,
        tor_private_alpha_tor_daemon_shutdown_cleanup_scaffold_max_listed_entries:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_SHUTDOWN_CLEANUP_SCAFFOLD_MAX_LISTED_ENTRIES,
        tor_private_alpha_tor_daemon_shutdown_cleanup_scaffold_called_by_default:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_SHUTDOWN_CLEANUP_SCAFFOLD_CALLED_BY_DEFAULT,
        tor_private_alpha_tor_daemon_shutdown_cleanup_scaffold_called_in_ci:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_SHUTDOWN_CLEANUP_SCAFFOLD_CALLED_IN_CI,
        tor_private_alpha_tor_daemon_shutdown_cleanup_scaffold_authorizes_cef_proxy_apply:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_SHUTDOWN_CLEANUP_SCAFFOLD_AUTHORIZES_CEF_PROXY_APPLY,
        tor_private_alpha_tor_daemon_shutdown_cleanup_scaffold_authorizes_browsing:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_SHUTDOWN_CLEANUP_SCAFFOLD_AUTHORIZES_BROWSING,
        tor_private_alpha_tor_daemon_shutdown_cleanup_scaffold_public_release_ready:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_SHUTDOWN_CLEANUP_SCAFFOLD_PUBLIC_RELEASE_READY,
        tor_private_alpha_tor_daemon_shutdown_cleanup_scaffold_future_branch_recommendation:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_SHUTDOWN_CLEANUP_SCAFFOLD_FUTURE_BRANCH_RECOMMENDATION,
        tor_private_alpha_tor_daemon_shutdown_cleanup_scaffold_bootstrap_attempt_env_var:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_SHUTDOWN_CLEANUP_SCAFFOLD_BOOTSTRAP_ATTEMPT_ENV_VAR,
        tor_private_alpha_tor_daemon_shutdown_cleanup_scaffold_check_command:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_SHUTDOWN_CLEANUP_SCAFFOLD_CHECK_COMMAND,
        tor_private_alpha_tor_daemon_shutdown_cleanup_scaffold_doc:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_SHUTDOWN_CLEANUP_SCAFFOLD_DOC,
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

    fn all_gates_request() -> PrivateAlphaTorDaemonShutdownCleanupPlanRequest {
        PrivateAlphaTorDaemonShutdownCleanupPlanRequest {
            explicit_opt_in: true,
            live_spawn_execute: true,
            bootstrap_attempt_gate: true,
            manual_validation_acknowledged: true,
            control_port_unset: true,
            cef_proxy_apply_env_unset: true,
            owned_child_process_handle_modeled: true,
            data_dir_path_synthetic: FAKE_NON_LIVE_APPROVED_TEMP_DATA_DIR_SAMPLE.to_string(),
        }
    }

    #[test]
    fn shutdown_cleanup_scaffold_remains_inert_by_default() {
        let _env = ClearedTorRuntimeTestEnv::new();
        let diagnostics = plan_tor_runtime_private_alpha_tor_daemon_shutdown_cleanup_scaffold();
        assert!(diagnostics.is_shutdown_cleanup_scaffold_inert_by_default());
        assert!(
            !diagnostics
                .tor_private_alpha_tor_daemon_shutdown_cleanup_scaffold_live_shutdown_active
        );
        assert!(
            !diagnostics.tor_private_alpha_tor_daemon_shutdown_cleanup_scaffold_live_cleanup_active
        );
        assert_eq!(
            diagnostics.tor_private_alpha_tor_daemon_shutdown_cleanup_scaffold_shutdown_state,
            "shutdown_not_requested"
        );
        assert_eq!(
            diagnostics.tor_private_alpha_tor_daemon_shutdown_cleanup_scaffold_cleanup_state,
            "cleanup_not_attempted"
        );
        assert!(!diagnostics.tor_control_port_used);
        assert!(!diagnostics.cef_proxy_apply_performed);
        assert!(!diagnostics.external_browsing_unlocked);
    }

    #[test]
    fn missing_gates_block_shutdown_cleanup_plan() {
        let _env = ClearedTorRuntimeTestEnv::new();
        let result = evaluate_private_alpha_tor_daemon_shutdown_cleanup_plan(&all_gates_request());
        assert!(!result.shutdown_planned);
        assert!(!result.cleanup_planned);
        assert!(!result.live_shutdown_active);
        assert_eq!(result.reason_code, "explicit_opt_in_required");
    }

    #[test]
    fn all_gates_plan_shutdown_cleanup_but_do_not_activate_live_actions() {
        let _env = ClearedTorRuntimeTestEnv::new();
        std::env::set_var("LTOR_RUN_TOR_RUNTIME_TESTS", "1");
        let result = evaluate_private_alpha_tor_daemon_shutdown_cleanup_plan(&all_gates_request());
        assert!(result.shutdown_planned);
        assert!(result.cleanup_planned);
        assert!(!result.live_shutdown_active);
        assert!(!result.live_cleanup_active);
        assert!(!result.process_signal_sent);
        assert!(!result.arbitrary_pid_kill_allowed);
        assert!(!result.system_tor_kill_allowed);
        assert!(!result.data_dir_removal_attempted);
        assert_eq!(result.shutdown_state.as_str(), "shutdown_planned");
        assert_eq!(result.cleanup_state.as_str(), "cleanup_planned");
        assert_eq!(result.reason_code, "shutdown_cleanup_planned_live_blocked");
        std::env::remove_var("LTOR_RUN_TOR_RUNTIME_TESTS");
    }

    #[test]
    fn forbidden_data_dir_blocks_cleanup_planning() {
        let _env = ClearedTorRuntimeTestEnv::new();
        std::env::set_var("LTOR_RUN_TOR_RUNTIME_TESTS", "1");
        let mut request = all_gates_request();
        request.data_dir_path_synthetic = FAKE_NON_LIVE_REJECTED_HOME_DATA_DIR_SAMPLE.to_string();
        let result = evaluate_private_alpha_tor_daemon_shutdown_cleanup_plan(&request);
        assert!(result.shutdown_planned);
        assert!(!result.cleanup_planned);
        assert!(!result.live_cleanup_active);
        assert_eq!(result.reason_code, "forbidden_cleanup_path");
        std::env::remove_var("LTOR_RUN_TOR_RUNTIME_TESTS");
    }

    #[test]
    fn approved_temp_data_dir_policy_accepts_synthetic_tmp_marker_path() {
        let policy = evaluate_private_alpha_tor_daemon_cleanup_data_dir_policy(
            FAKE_NON_LIVE_APPROVED_TEMP_DATA_DIR_SAMPLE,
        );
        assert!(policy.approved_for_future_cleanup_planning);
        assert!(policy.contains_required_marker);
        assert!(policy.looks_like_temp_directory);
        assert!(!policy.rejected_as_home_project_or_binary_path);
        assert_eq!(policy.max_inspection_depth, 2);
        assert_eq!(policy.max_listed_entries, 32);
    }

    #[test]
    fn data_dir_policy_rejects_repo_home_binary_and_cef_paths() {
        for path in [
            FAKE_NON_LIVE_REJECTED_HOME_DATA_DIR_SAMPLE,
            "/Users/example/Developer/ltor-local-prereqs/tor/tor/tor",
            "/Applications/Chromium Embedded Framework.framework",
            "/",
            "/tmp/other-runtime-without-marker",
        ] {
            let policy = evaluate_private_alpha_tor_daemon_cleanup_data_dir_policy(path);
            assert!(
                !policy.approved_for_future_cleanup_planning,
                "path should be rejected: {path}"
            );
        }
    }

    #[test]
    fn control_port_set_is_denied_when_opt_in_present() {
        let _env = ClearedTorRuntimeTestEnv::new();
        std::env::set_var("LTOR_RUN_TOR_RUNTIME_TESTS", "1");
        let mut request = all_gates_request();
        request.control_port_unset = false;
        let result = evaluate_private_alpha_tor_daemon_shutdown_cleanup_plan(&request);
        assert_eq!(result.reason_code, "control_port_must_remain_unset");
        assert!(!result.live_shutdown_active);
        assert!(!result.control_port_used);
        std::env::remove_var("LTOR_RUN_TOR_RUNTIME_TESTS");
    }

    #[test]
    fn shutdown_and_cleanup_state_labels_are_stable() {
        assert_eq!(
            TorRuntimePrivateAlphaTorDaemonShutdownState::ShutdownNotConfigured.as_str(),
            "shutdown_not_configured"
        );
        assert_eq!(
            TorRuntimePrivateAlphaTorDaemonShutdownState::ShutdownGatedBlocked.as_str(),
            "shutdown_gated_blocked"
        );
        assert_eq!(
            TorRuntimePrivateAlphaTorDaemonShutdownState::ShutdownPlanned.as_str(),
            "shutdown_planned"
        );
        assert_eq!(
            TorRuntimePrivateAlphaTorDaemonShutdownState::ShutdownNotRequested.as_str(),
            "shutdown_not_requested"
        );
        assert_eq!(
            TorRuntimePrivateAlphaTorDaemonShutdownState::BoundedWaitPlanned.as_str(),
            "bounded_wait_planned"
        );
        assert_eq!(
            TorRuntimePrivateAlphaTorDaemonShutdownState::TerminateIfNeededPlanned.as_str(),
            "terminate_if_needed_planned"
        );
        assert_eq!(
            TorRuntimePrivateAlphaTorDaemonShutdownState::ProcessExitNotConfirmed.as_str(),
            "process_exit_not_confirmed"
        );
        assert_eq!(
            TorRuntimePrivateAlphaTorDaemonCleanupState::CleanupNotConfigured.as_str(),
            "cleanup_not_configured"
        );
        assert_eq!(
            TorRuntimePrivateAlphaTorDaemonCleanupState::CleanupPlanned.as_str(),
            "cleanup_planned"
        );
        assert_eq!(
            TorRuntimePrivateAlphaTorDaemonCleanupState::DataDirInspectionPlanned.as_str(),
            "data_dir_inspection_planned"
        );
        assert_eq!(
            TorRuntimePrivateAlphaTorDaemonCleanupState::DataDirRemovalPlanned.as_str(),
            "data_dir_removal_planned"
        );
        assert_eq!(
            TorRuntimePrivateAlphaTorDaemonCleanupState::CleanupNotAttempted.as_str(),
            "cleanup_not_attempted"
        );
    }
}
