//! Tor runtime private-alpha live shutdown cleanup (planner is diagnostics/check-only).
//!
//! Models the first gated private-alpha shutdown cleanup path after live spawn, process handle
//! capture, sanitized output capture, and diagnostic bootstrap readiness. The planner does not
//! send shutdown signals, kill or wait on processes, delete directories, inspect live processes,
//! spawn, connect, or apply proxy. The explicit cleanup function may model placeholder cleanup
//! labels only after a captured process handle is supplied — never arbitrary PIDs. CI, default
//! runtime, prototype checks, and normal validation remain inert.

use ltor_core::{
    DEFAULT_CEF_PROXY_APPLY_PERFORMED, DEFAULT_CLEARNET_FALLBACK_ALLOWED,
    DEFAULT_PROXY_BYPASS_ALLOWED, DEFAULT_TOR_CONTROL_PORT_QUERIED, DEFAULT_TOR_CONTROL_PORT_USED,
    DEFAULT_TOR_DNS_LEAK_TEST_PERFORMED, DEFAULT_TOR_LAUNCH_NETWORK_VALIDATION_PERFORMED,
    DEFAULT_TOR_LAUNCH_UNLOCKS_EXTERNAL_BROWSING,
    DEFAULT_TOR_MANUAL_LAUNCH_DNS_LEAK_WARNING_PRESENT,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SHUTDOWN_CLEANUP_ARBITRARY_PID_SHUTDOWN_ALLOWED,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SHUTDOWN_CLEANUP_AUTHORIZES_BROWSING,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SHUTDOWN_CLEANUP_AUTHORIZES_CEF_PROXY_APPLY,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SHUTDOWN_CLEANUP_BLOCKED_WITHOUT_CAPTURED_HANDLE,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SHUTDOWN_CLEANUP_BLOCKED_WITHOUT_MANUAL_ENV,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SHUTDOWN_CLEANUP_CAPTURED_PROCESS_HANDLE_REQUIRED,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SHUTDOWN_CLEANUP_CHECK_COMMAND,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SHUTDOWN_CLEANUP_DECISION,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SHUTDOWN_CLEANUP_DIAGNOSTICS_ONLY,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SHUTDOWN_CLEANUP_DOES_NOT_PROVE_ANONYMITY,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SHUTDOWN_CLEANUP_ENABLED_BY_DEFAULT,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SHUTDOWN_CLEANUP_ENV_EXPOSED,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SHUTDOWN_CLEANUP_FUNCTION_ADDED,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SHUTDOWN_CLEANUP_FUNCTION_CALLED_BY_DEFAULT,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SHUTDOWN_CLEANUP_FUNCTION_CALLED_IN_CI,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SHUTDOWN_CLEANUP_NEXT_STEP_RECOMMENDATION,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SHUTDOWN_CLEANUP_OPT_IN_REQUIRED,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SHUTDOWN_CLEANUP_PERFORMED_IN_CI_OR_DEFAULT,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SHUTDOWN_CLEANUP_PRIVATE_PATHS_EXPOSED,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SHUTDOWN_CLEANUP_PUBLIC_RELEASE_READY,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SHUTDOWN_CLEANUP_RAW_BINARY_PATH_EXPOSED,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SHUTDOWN_CLEANUP_RAW_OUTPUT_EXPOSED,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SHUTDOWN_CLEANUP_RAW_PROCESS_ID_EXPOSED,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SHUTDOWN_CLEANUP_RAW_PROCESS_INTERNALS_EXPOSED,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SHUTDOWN_CLEANUP_REQUIRES_LIVE_BOOTSTRAP_READINESS,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SHUTDOWN_CLEANUP_REQUIRES_LIVE_OUTPUT_CAPTURE,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SHUTDOWN_CLEANUP_REQUIRES_LIVE_PROCESS_HANDLE_CAPTURE,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SHUTDOWN_CLEANUP_REQUIRES_LIVE_SPAWN_EXECUTION_IMPLEMENTATION,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SHUTDOWN_CLEANUP_REQUIRES_SHUTDOWN_CLEANUP_SCAFFOLD,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SHUTDOWN_CLEANUP_SCAFFOLD_ENABLED,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SHUTDOWN_CLEANUP_SECRET_LIKE_VALUES_EXPOSED,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SHUTDOWN_CLEANUP_STATE, DEFAULT_TOR_SOCKS_PORT_PROBED,
};

use crate::{
    plan_tor_runtime_private_alpha_live_bootstrap_readiness,
    plan_tor_runtime_private_alpha_live_output_capture,
    plan_tor_runtime_private_alpha_live_process_handle_capture,
    plan_tor_runtime_private_alpha_live_spawn_execution_implementation,
    plan_tor_runtime_private_alpha_shutdown_cleanup, tor_runtime_tests_enabled,
    PrivateAlphaLiveCapturedProcessHandle,
    TorRuntimePrivateAlphaLiveProcessHandleCaptureAttemptResult,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorRuntimePrivateAlphaLiveShutdownCleanupState {
    LiveShutdownCleanupScaffoldOnly,
    ExplicitOptInRequired,
    CapturedProcessHandleRequired,
    ManualPrivateAlphaOnly,
    CleanupBlockedWithoutCapturedHandle,
    CleanupPlaceholderOnly,
    NotReadyForCefProxyApply,
    NotReadyForBrowsing,
    InertInCi,
    Unknown,
}

impl TorRuntimePrivateAlphaLiveShutdownCleanupState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::LiveShutdownCleanupScaffoldOnly => "live_shutdown_cleanup_scaffold_only",
            Self::ExplicitOptInRequired => "explicit_opt_in_required",
            Self::CapturedProcessHandleRequired => "captured_process_handle_required",
            Self::ManualPrivateAlphaOnly => "manual_private_alpha_only",
            Self::CleanupBlockedWithoutCapturedHandle => "cleanup_blocked_without_captured_handle",
            Self::CleanupPlaceholderOnly => "cleanup_placeholder_only",
            Self::NotReadyForCefProxyApply => "not_ready_for_cef_proxy_apply",
            Self::NotReadyForBrowsing => "not_ready_for_browsing",
            Self::InertInCi => "inert_in_ci",
            Self::Unknown => "unknown",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorRuntimePrivateAlphaLiveShutdownCleanupDecision {
    Deny,
    Block,
    LiveShutdownCleanupScaffoldOnly,
    ExplicitOptInRequired,
    CapturedProcessHandleRequired,
    ManualPrivateAlphaOnly,
    CleanupPlaceholderOnly,
    NotReadyForBrowsing,
}

impl TorRuntimePrivateAlphaLiveShutdownCleanupDecision {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Deny => "deny",
            Self::Block => "block",
            Self::LiveShutdownCleanupScaffoldOnly => "live_shutdown_cleanup_scaffold_only",
            Self::ExplicitOptInRequired => "explicit_opt_in_required",
            Self::CapturedProcessHandleRequired => "captured_process_handle_required",
            Self::ManualPrivateAlphaOnly => "manual_private_alpha_only",
            Self::CleanupPlaceholderOnly => "cleanup_placeholder_only",
            Self::NotReadyForBrowsing => "not_ready_for_browsing",
        }
    }
}

/// Placeholder cleanup summary — label-only; no live shutdown performed on this branch.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TorRuntimePrivateAlphaLiveShutdownCleanupPlaceholderSummary {
    pub cleanup_modeled_placeholder_only: bool,
    pub shutdown_signal_sent: bool,
    pub process_kill_attempted: bool,
    pub process_wait_attempted: bool,
    pub runtime_directory_delete_attempted: bool,
    pub raw_process_internals_exposed: bool,
    pub raw_process_id_exposed: bool,
    pub raw_binary_path_exposed: bool,
    pub raw_output_exposed: bool,
    pub env_exposed: bool,
    pub private_paths_exposed: bool,
    pub secret_like_values_exposed: bool,
    pub authorizes_cef_proxy_apply: bool,
    pub authorizes_browsing: bool,
    pub does_not_prove_anonymity: bool,
}

/// Request for explicit private-alpha manual live shutdown cleanup.
#[derive(Debug, Clone)]
pub struct PrivateAlphaLiveShutdownCleanupRequest {
    pub explicit_opt_in: bool,
    pub manual_validation_acknowledged: bool,
    pub capture_result: TorRuntimePrivateAlphaLiveProcessHandleCaptureAttemptResult,
}

/// Result of an explicit live shutdown cleanup attempt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorRuntimePrivateAlphaLiveShutdownCleanupAttemptResult {
    pub attempted: bool,
    pub cleanup_allowed: bool,
    pub cleanup_blocked: bool,
    pub blocked_reason: &'static str,
    pub user_safe_message: &'static str,
    pub explicit_opt_in_missing: bool,
    pub manual_validation_missing: bool,
    pub captured_handle_missing: bool,
    pub manual_env_missing: bool,
    pub placeholder_summary: TorRuntimePrivateAlphaLiveShutdownCleanupPlaceholderSummary,
    pub cleanup_performed: bool,
    pub binary_executed: bool,
    pub process_spawned: bool,
    pub process_id_assigned: bool,
    pub control_port_used: bool,
    pub control_port_queried: bool,
    pub socks_port_probed: bool,
    pub cef_proxy_apply_performed: bool,
    pub external_browsing_unlocked: bool,
}

impl TorRuntimePrivateAlphaLiveShutdownCleanupAttemptResult {
    fn blocked(
        blocked_reason: &'static str,
        user_safe_message: &'static str,
        explicit_opt_in_missing: bool,
        manual_validation_missing: bool,
        captured_handle_missing: bool,
        manual_env_missing: bool,
    ) -> Self {
        Self {
            attempted: true,
            cleanup_allowed: false,
            cleanup_blocked: true,
            blocked_reason,
            user_safe_message,
            explicit_opt_in_missing,
            manual_validation_missing,
            captured_handle_missing,
            manual_env_missing,
            placeholder_summary:
                TorRuntimePrivateAlphaLiveShutdownCleanupPlaceholderSummary::default(),
            cleanup_performed: false,
            binary_executed: false,
            process_spawned: false,
            process_id_assigned: false,
            control_port_used: false,
            control_port_queried: false,
            socks_port_probed: false,
            cef_proxy_apply_performed: false,
            external_browsing_unlocked: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorRuntimePrivateAlphaLiveShutdownCleanupDiagnostics {
    pub tor_private_alpha_live_shutdown_cleanup_scaffold_enabled: bool,
    pub tor_private_alpha_live_shutdown_cleanup_diagnostics_only: bool,
    pub tor_private_alpha_live_shutdown_cleanup_enabled_by_default: bool,
    pub tor_private_alpha_live_shutdown_cleanup_state: &'static str,
    pub tor_private_alpha_live_shutdown_cleanup_decision: &'static str,
    pub tor_private_alpha_live_shutdown_cleanup_opt_in_required: bool,
    pub tor_private_alpha_live_shutdown_cleanup_performed: bool,
    pub tor_private_alpha_live_shutdown_cleanup_called_in_ci_or_default: bool,
    pub tor_private_alpha_captured_process_handle_required: bool,
    pub tor_private_alpha_arbitrary_pid_shutdown_allowed: bool,
    pub tor_private_alpha_shutdown_signal_sent: bool,
    pub tor_private_alpha_process_kill_attempted: bool,
    pub tor_private_alpha_process_wait_attempted: bool,
    pub tor_private_alpha_runtime_directory_delete_attempted: bool,
    pub tor_private_alpha_raw_process_internals_exposed: bool,
    pub tor_private_alpha_raw_process_id_exposed: bool,
    pub tor_private_alpha_raw_binary_path_exposed: bool,
    pub tor_private_alpha_raw_output_exposed: bool,
    pub tor_private_alpha_env_exposed: bool,
    pub tor_private_alpha_private_paths_exposed: bool,
    pub tor_private_alpha_secret_like_values_exposed: bool,
    pub tor_process_spawned: bool,
    pub tor_binary_executed: bool,
    pub tor_process_id_assigned: bool,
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
    pub tor_private_alpha_next_step_recommendation: &'static str,
    pub tor_upstream_live_shutdown_cleanup_prerequisites_met: bool,
    pub tor_private_alpha_live_shutdown_cleanup_check_command: &'static str,
}

impl TorRuntimePrivateAlphaLiveShutdownCleanupDiagnostics {
    pub fn scaffold_defaults() -> Self {
        plan_tor_runtime_private_alpha_live_shutdown_cleanup()
    }

    pub fn is_live_shutdown_cleanup_inert_by_default(&self) -> bool {
        self.tor_private_alpha_live_shutdown_cleanup_scaffold_enabled
            && !self.tor_private_alpha_live_shutdown_cleanup_enabled_by_default
            && self.tor_private_alpha_live_shutdown_cleanup_diagnostics_only
            && self.tor_private_alpha_live_shutdown_cleanup_opt_in_required
            && self.tor_private_alpha_captured_process_handle_required
            && !self.tor_private_alpha_arbitrary_pid_shutdown_allowed
            && DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SHUTDOWN_CLEANUP_FUNCTION_ADDED
            && !DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SHUTDOWN_CLEANUP_FUNCTION_CALLED_BY_DEFAULT
            && !DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SHUTDOWN_CLEANUP_FUNCTION_CALLED_IN_CI
            && DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SHUTDOWN_CLEANUP_BLOCKED_WITHOUT_CAPTURED_HANDLE
            && DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SHUTDOWN_CLEANUP_BLOCKED_WITHOUT_MANUAL_ENV
            && !self.tor_private_alpha_live_shutdown_cleanup_performed
            && !self.tor_private_alpha_live_shutdown_cleanup_called_in_ci_or_default
            && !self.tor_private_alpha_shutdown_signal_sent
            && !self.tor_private_alpha_process_kill_attempted
            && !self.tor_private_alpha_process_wait_attempted
            && !self.tor_private_alpha_runtime_directory_delete_attempted
            && !self.tor_private_alpha_raw_process_internals_exposed
            && !self.tor_private_alpha_raw_process_id_exposed
            && !self.tor_private_alpha_raw_binary_path_exposed
            && !self.tor_private_alpha_raw_output_exposed
            && !self.tor_private_alpha_env_exposed
            && !self.tor_private_alpha_private_paths_exposed
            && !self.tor_private_alpha_secret_like_values_exposed
            && !self.cef_proxy_apply_performed
            && !self.external_browsing_unlocked
            && !DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SHUTDOWN_CLEANUP_AUTHORIZES_CEF_PROXY_APPLY
            && !DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SHUTDOWN_CLEANUP_AUTHORIZES_BROWSING
            && !DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SHUTDOWN_CLEANUP_PUBLIC_RELEASE_READY
            && !self.tor_process_spawned
            && !self.tor_binary_executed
            && !self.tor_process_id_assigned
            && !self.tor_control_port_used
            && !self.tor_control_port_queried
            && !self.tor_socks_port_probed
            && !self.network_validation_performed
            && !self.dns_leak_test_performed
            && self.dns_leak_warning_present
            && self.tor_upstream_live_shutdown_cleanup_prerequisites_met
    }

    pub fn live_shutdown_cleanup_blocks_without_handle_and_not_ready_for_browsing(&self) -> bool {
        self.tor_upstream_live_shutdown_cleanup_prerequisites_met
            && DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SHUTDOWN_CLEANUP_BLOCKED_WITHOUT_CAPTURED_HANDLE
            && !self.tor_private_alpha_live_shutdown_cleanup_performed
            && !DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SHUTDOWN_CLEANUP_AUTHORIZES_CEF_PROXY_APPLY
            && !DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SHUTDOWN_CLEANUP_AUTHORIZES_BROWSING
            && !DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SHUTDOWN_CLEANUP_PUBLIC_RELEASE_READY
    }
}

pub struct TorRuntimePrivateAlphaLiveShutdownCleanupScaffold;

impl TorRuntimePrivateAlphaLiveShutdownCleanupScaffold {
    pub fn evaluate_tor_private_alpha_live_shutdown_cleanup_placeholder(
    ) -> TorRuntimePrivateAlphaLiveShutdownCleanupPlaceholderResult {
        shutdown_scaffold_only_result(
            TorRuntimePrivateAlphaLiveShutdownCleanupState::LiveShutdownCleanupScaffoldOnly,
            TorRuntimePrivateAlphaLiveShutdownCleanupDecision::LiveShutdownCleanupScaffoldOnly,
            "continue_shutdown_cleanup_design",
            "tor_private_alpha_live_shutdown_cleanup_scaffold_only",
            "Private-alpha live shutdown cleanup planner is diagnostics-only and disabled by default.",
        )
    }

    pub fn evaluate_tor_private_alpha_live_shutdown_cleanup_handle_required_placeholder(
    ) -> TorRuntimePrivateAlphaLiveShutdownCleanupPlaceholderResult {
        shutdown_scaffold_only_result(
            TorRuntimePrivateAlphaLiveShutdownCleanupState::CapturedProcessHandleRequired,
            TorRuntimePrivateAlphaLiveShutdownCleanupDecision::CapturedProcessHandleRequired,
            "blocked_missing_process_handle_gate",
            "tor_private_alpha_live_shutdown_cleanup_handle_required",
            "Captured process handle must exist before shutdown cleanup.",
        )
    }

    pub fn evaluate_tor_private_alpha_live_shutdown_cleanup_ci_inertness_placeholder(
    ) -> TorRuntimePrivateAlphaLiveShutdownCleanupPlaceholderResult {
        shutdown_scaffold_only_result(
            TorRuntimePrivateAlphaLiveShutdownCleanupState::InertInCi,
            TorRuntimePrivateAlphaLiveShutdownCleanupDecision::Deny,
            "manual_validation_review_required",
            "tor_private_alpha_live_shutdown_cleanup_inert_in_ci",
            "Live shutdown cleanup remains inert in CI and default runtime.",
        )
    }

    pub fn evaluate_tor_private_alpha_live_shutdown_cleanup_unlock_placeholder(
    ) -> TorRuntimePrivateAlphaLiveShutdownCleanupPlaceholderResult {
        shutdown_scaffold_only_result(
            TorRuntimePrivateAlphaLiveShutdownCleanupState::NotReadyForBrowsing,
            TorRuntimePrivateAlphaLiveShutdownCleanupDecision::Deny,
            "manual_validation_review_required",
            "tor_private_alpha_live_shutdown_cleanup_unlock_denied",
            "Live shutdown cleanup does not authorize CEF proxy apply or browsing.",
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorRuntimePrivateAlphaLiveShutdownCleanupPlaceholderResult {
    pub state: TorRuntimePrivateAlphaLiveShutdownCleanupState,
    pub decision: TorRuntimePrivateAlphaLiveShutdownCleanupDecision,
    pub next_step_recommendation: &'static str,
    pub reason_code: &'static str,
    pub user_safe_message: &'static str,
    pub placeholder_only: bool,
    pub cleanup_function_added: bool,
    pub cleanup_function_called: bool,
    pub cleanup_blocked_without_handle: bool,
    pub raw_process_id_exposed: bool,
    pub authorizes_browsing: bool,
    pub authorizes_cef_proxy_apply: bool,
    pub public_release_ready: bool,
}

fn shutdown_scaffold_only_result(
    state: TorRuntimePrivateAlphaLiveShutdownCleanupState,
    decision: TorRuntimePrivateAlphaLiveShutdownCleanupDecision,
    next_step_recommendation: &'static str,
    reason_code: &'static str,
    user_safe_message: &'static str,
) -> TorRuntimePrivateAlphaLiveShutdownCleanupPlaceholderResult {
    TorRuntimePrivateAlphaLiveShutdownCleanupPlaceholderResult {
        state,
        decision,
        next_step_recommendation,
        reason_code,
        user_safe_message,
        placeholder_only: true,
        cleanup_function_added: true,
        cleanup_function_called: false,
        cleanup_blocked_without_handle: true,
        raw_process_id_exposed: false,
        authorizes_browsing: false,
        authorizes_cef_proxy_apply: false,
        public_release_ready: false,
    }
}

fn build_placeholder_cleanup_summary() -> TorRuntimePrivateAlphaLiveShutdownCleanupPlaceholderSummary
{
    TorRuntimePrivateAlphaLiveShutdownCleanupPlaceholderSummary {
        cleanup_modeled_placeholder_only: true,
        shutdown_signal_sent: false,
        process_kill_attempted: false,
        process_wait_attempted: false,
        runtime_directory_delete_attempted: false,
        raw_process_internals_exposed:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SHUTDOWN_CLEANUP_RAW_PROCESS_INTERNALS_EXPOSED,
        raw_process_id_exposed:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SHUTDOWN_CLEANUP_RAW_PROCESS_ID_EXPOSED,
        raw_binary_path_exposed:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SHUTDOWN_CLEANUP_RAW_BINARY_PATH_EXPOSED,
        raw_output_exposed: DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SHUTDOWN_CLEANUP_RAW_OUTPUT_EXPOSED,
        env_exposed: DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SHUTDOWN_CLEANUP_ENV_EXPOSED,
        private_paths_exposed:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SHUTDOWN_CLEANUP_PRIVATE_PATHS_EXPOSED,
        secret_like_values_exposed:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SHUTDOWN_CLEANUP_SECRET_LIKE_VALUES_EXPOSED,
        authorizes_cef_proxy_apply:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SHUTDOWN_CLEANUP_AUTHORIZES_CEF_PROXY_APPLY,
        authorizes_browsing: DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SHUTDOWN_CLEANUP_AUTHORIZES_BROWSING,
        does_not_prove_anonymity:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SHUTDOWN_CLEANUP_DOES_NOT_PROVE_ANONYMITY,
    }
}

/// Explicit private-alpha manual live shutdown cleanup.
///
/// Models placeholder cleanup labels only after a captured process handle is supplied. Never sends
/// shutdown signals, kills, waits, or deletes directories on this branch. Never called from default
/// runtime, session diagnostics, prototype checks, normal validation scripts, or CI. Compiled out
/// of test builds.
#[cfg(not(test))]
pub fn attempt_private_alpha_live_shutdown_cleanup(
    request: &PrivateAlphaLiveShutdownCleanupRequest,
    captured_handle: PrivateAlphaLiveCapturedProcessHandle,
) -> TorRuntimePrivateAlphaLiveShutdownCleanupAttemptResult {
    let diagnostics = plan_tor_runtime_private_alpha_live_shutdown_cleanup();
    let prerequisites_met = diagnostics.tor_upstream_live_shutdown_cleanup_prerequisites_met;

    if !request.explicit_opt_in || !tor_runtime_tests_enabled() {
        return TorRuntimePrivateAlphaLiveShutdownCleanupAttemptResult::blocked(
            "explicit_opt_in_required",
            "Private-alpha live shutdown cleanup requires explicit opt-in.",
            true,
            false,
            false,
            false,
        );
    }

    if !request.manual_validation_acknowledged {
        return TorRuntimePrivateAlphaLiveShutdownCleanupAttemptResult::blocked(
            "manual_validation_required",
            "Manual validation checkpoint must be acknowledged before shutdown cleanup.",
            false,
            true,
            false,
            false,
        );
    }

    if !prerequisites_met {
        return TorRuntimePrivateAlphaLiveShutdownCleanupAttemptResult::blocked(
            "prerequisites_not_met",
            "Live shutdown cleanup prerequisites are not satisfied.",
            false,
            false,
            false,
            false,
        );
    }

    let capture = &request.capture_result;
    if capture.capture_blocked
        || !capture.capture_allowed
        || !capture.metadata.handle_captured
        || !capture.metadata.capture_available
    {
        return TorRuntimePrivateAlphaLiveShutdownCleanupAttemptResult::blocked(
            "captured_process_handle_required",
            "Captured process handle from handle capture layer is required.",
            false,
            false,
            true,
            false,
        );
    }

    if !captured_handle.metadata.handle_captured || !captured_handle.metadata.capture_available {
        return TorRuntimePrivateAlphaLiveShutdownCleanupAttemptResult::blocked(
            "captured_process_handle_invalid",
            "Supplied captured process handle is not valid for shutdown cleanup.",
            false,
            false,
            true,
            false,
        );
    }

    let manual_cleanup = std::env::var(
        ltor_core::DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SHUTDOWN_CLEANUP_MANUAL_EXECUTE_ENV_VAR,
    )
    .map(|value| value == "1")
    .unwrap_or(false);
    if !manual_cleanup {
        return TorRuntimePrivateAlphaLiveShutdownCleanupAttemptResult::blocked(
            "manual_shutdown_cleanup_env_var_required",
            "Set the dedicated manual shutdown cleanup env var to perform private-alpha cleanup.",
            false,
            false,
            false,
            true,
        );
    }

    // Placeholder only: retain handle without signal/kill/wait/directory deletion.
    std::mem::forget(captured_handle);

    let placeholder_summary = build_placeholder_cleanup_summary();

    TorRuntimePrivateAlphaLiveShutdownCleanupAttemptResult {
        attempted: true,
        cleanup_allowed: true,
        cleanup_blocked: false,
        blocked_reason: "manual_private_alpha_cleanup_placeholder_modeled",
        user_safe_message:
            "Private-alpha placeholder shutdown cleanup modeled only; no live shutdown performed.",
        explicit_opt_in_missing: false,
        manual_validation_missing: false,
        captured_handle_missing: false,
        manual_env_missing: false,
        placeholder_summary,
        cleanup_performed: false,
        binary_executed: capture.binary_executed,
        process_spawned: capture.process_spawned,
        process_id_assigned: capture.process_id_assigned,
        control_port_used: false,
        control_port_queried: false,
        socks_port_probed: false,
        cef_proxy_apply_performed: false,
        external_browsing_unlocked: false,
    }
}

/// Test-build stub — cleanup body compiled out; always blocked.
#[cfg(test)]
pub fn attempt_private_alpha_live_shutdown_cleanup(
    request: &PrivateAlphaLiveShutdownCleanupRequest,
) -> TorRuntimePrivateAlphaLiveShutdownCleanupAttemptResult {
    let _ = request;
    TorRuntimePrivateAlphaLiveShutdownCleanupAttemptResult::blocked(
        "cleanup_disabled_in_test_build",
        "Live shutdown cleanup is compiled out of test builds.",
        false,
        false,
        true,
        false,
    )
}

fn derive_cleanup_state(
    explicit_opt_in: bool,
    all_met: bool,
) -> TorRuntimePrivateAlphaLiveShutdownCleanupState {
    if !all_met {
        return TorRuntimePrivateAlphaLiveShutdownCleanupState::CleanupBlockedWithoutCapturedHandle;
    }
    if !explicit_opt_in {
        return TorRuntimePrivateAlphaLiveShutdownCleanupState::LiveShutdownCleanupScaffoldOnly;
    }
    TorRuntimePrivateAlphaLiveShutdownCleanupState::ManualPrivateAlphaOnly
}

/// Plans private-alpha live shutdown cleanup labels without sending signals or touching processes.
pub fn plan_tor_runtime_private_alpha_live_shutdown_cleanup(
) -> TorRuntimePrivateAlphaLiveShutdownCleanupDiagnostics {
    let spawn_impl = plan_tor_runtime_private_alpha_live_spawn_execution_implementation();
    let handle_capture = plan_tor_runtime_private_alpha_live_process_handle_capture();
    let output_capture = plan_tor_runtime_private_alpha_live_output_capture();
    let bootstrap_readiness = plan_tor_runtime_private_alpha_live_bootstrap_readiness();
    let shutdown_cleanup = plan_tor_runtime_private_alpha_shutdown_cleanup();

    let spawn_impl_met = spawn_impl.is_live_spawn_execution_implementation_inert_by_default()
        && DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SHUTDOWN_CLEANUP_REQUIRES_LIVE_SPAWN_EXECUTION_IMPLEMENTATION;
    let handle_capture_met = handle_capture.is_live_process_handle_capture_inert_by_default()
        && DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SHUTDOWN_CLEANUP_REQUIRES_LIVE_PROCESS_HANDLE_CAPTURE;
    let output_capture_met = output_capture.is_live_output_capture_inert_by_default()
        && DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SHUTDOWN_CLEANUP_REQUIRES_LIVE_OUTPUT_CAPTURE;
    let bootstrap_met = bootstrap_readiness.is_live_bootstrap_readiness_inert_by_default()
        && DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SHUTDOWN_CLEANUP_REQUIRES_LIVE_BOOTSTRAP_READINESS;
    let shutdown_cleanup_met = shutdown_cleanup.is_shutdown_cleanup_inert_by_default()
        && DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SHUTDOWN_CLEANUP_REQUIRES_SHUTDOWN_CLEANUP_SCAFFOLD;

    let all_met = spawn_impl_met
        && handle_capture_met
        && output_capture_met
        && bootstrap_met
        && shutdown_cleanup_met;
    let explicit_opt_in = tor_runtime_tests_enabled();
    let state = derive_cleanup_state(explicit_opt_in, all_met);

    TorRuntimePrivateAlphaLiveShutdownCleanupDiagnostics {
        tor_private_alpha_live_shutdown_cleanup_scaffold_enabled:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SHUTDOWN_CLEANUP_SCAFFOLD_ENABLED,
        tor_private_alpha_live_shutdown_cleanup_diagnostics_only:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SHUTDOWN_CLEANUP_DIAGNOSTICS_ONLY,
        tor_private_alpha_live_shutdown_cleanup_enabled_by_default:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SHUTDOWN_CLEANUP_ENABLED_BY_DEFAULT,
        tor_private_alpha_live_shutdown_cleanup_state: if !explicit_opt_in && all_met {
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SHUTDOWN_CLEANUP_STATE
        } else {
            state.as_str()
        },
        tor_private_alpha_live_shutdown_cleanup_decision:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SHUTDOWN_CLEANUP_DECISION,
        tor_private_alpha_live_shutdown_cleanup_opt_in_required:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SHUTDOWN_CLEANUP_OPT_IN_REQUIRED,
        tor_private_alpha_live_shutdown_cleanup_performed:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SHUTDOWN_CLEANUP_PERFORMED_IN_CI_OR_DEFAULT,
        tor_private_alpha_live_shutdown_cleanup_called_in_ci_or_default:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SHUTDOWN_CLEANUP_PERFORMED_IN_CI_OR_DEFAULT,
        tor_private_alpha_captured_process_handle_required:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SHUTDOWN_CLEANUP_CAPTURED_PROCESS_HANDLE_REQUIRED,
        tor_private_alpha_arbitrary_pid_shutdown_allowed:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SHUTDOWN_CLEANUP_ARBITRARY_PID_SHUTDOWN_ALLOWED,
        tor_private_alpha_shutdown_signal_sent: false,
        tor_private_alpha_process_kill_attempted: false,
        tor_private_alpha_process_wait_attempted: false,
        tor_private_alpha_runtime_directory_delete_attempted: false,
        tor_private_alpha_raw_process_internals_exposed:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SHUTDOWN_CLEANUP_RAW_PROCESS_INTERNALS_EXPOSED,
        tor_private_alpha_raw_process_id_exposed:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SHUTDOWN_CLEANUP_RAW_PROCESS_ID_EXPOSED,
        tor_private_alpha_raw_binary_path_exposed:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SHUTDOWN_CLEANUP_RAW_BINARY_PATH_EXPOSED,
        tor_private_alpha_raw_output_exposed:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SHUTDOWN_CLEANUP_RAW_OUTPUT_EXPOSED,
        tor_private_alpha_env_exposed: DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SHUTDOWN_CLEANUP_ENV_EXPOSED,
        tor_private_alpha_private_paths_exposed:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SHUTDOWN_CLEANUP_PRIVATE_PATHS_EXPOSED,
        tor_private_alpha_secret_like_values_exposed:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SHUTDOWN_CLEANUP_SECRET_LIKE_VALUES_EXPOSED,
        tor_process_spawned: false,
        tor_binary_executed: false,
        tor_process_id_assigned: false,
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
        tor_private_alpha_next_step_recommendation:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SHUTDOWN_CLEANUP_NEXT_STEP_RECOMMENDATION,
        tor_upstream_live_shutdown_cleanup_prerequisites_met: all_met,
        tor_private_alpha_live_shutdown_cleanup_check_command:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SHUTDOWN_CLEANUP_CHECK_COMMAND,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        test_env_lock::ClearedTorRuntimeTestEnv,
        TorRuntimePrivateAlphaLiveProcessHandleCaptureMetadata,
    };

    fn blocked_capture_result() -> TorRuntimePrivateAlphaLiveProcessHandleCaptureAttemptResult {
        TorRuntimePrivateAlphaLiveProcessHandleCaptureAttemptResult {
            attempted: true,
            capture_allowed: false,
            capture_blocked: true,
            blocked_reason: "capture_disabled_in_test_build",
            user_safe_message: "blocked",
            explicit_opt_in_missing: false,
            manual_validation_missing: false,
            live_spawn_missing: true,
            metadata: TorRuntimePrivateAlphaLiveProcessHandleCaptureMetadata {
                capture_available: false,
                handle_captured: false,
                pid_exists: false,
                raw_pid_exposed: false,
                raw_binary_path_exposed: false,
                stdout_handle_attached: false,
                stderr_handle_attached: false,
                eligible_for_future_cleanup: false,
            },
            binary_executed: false,
            process_spawned: false,
            process_id_assigned: false,
            stdout_streamed: false,
            stderr_streamed: false,
            process_output_parsed: false,
            bootstrap_progress_parsed_from_live_output: false,
            readiness_derived_from_live_process: false,
            readiness_derived_from_live_output: false,
            control_port_used: false,
            control_port_queried: false,
            socks_port_probed: false,
            cef_proxy_apply_performed: false,
            external_browsing_unlocked: false,
        }
    }

    #[test]
    fn planner_defaults_are_inert() {
        let _env = ClearedTorRuntimeTestEnv::new();
        let cleanup = plan_tor_runtime_private_alpha_live_shutdown_cleanup();
        assert!(cleanup.is_live_shutdown_cleanup_inert_by_default());
        assert!(!cleanup.tor_private_alpha_live_shutdown_cleanup_enabled_by_default);
        assert!(cleanup.tor_private_alpha_live_shutdown_cleanup_diagnostics_only);
        assert!(cleanup.tor_private_alpha_live_shutdown_cleanup_opt_in_required);
        assert!(cleanup.tor_private_alpha_captured_process_handle_required);
        assert!(!cleanup.tor_private_alpha_arbitrary_pid_shutdown_allowed);
        assert!(!cleanup.tor_private_alpha_shutdown_signal_sent);
        assert!(!cleanup.tor_private_alpha_process_kill_attempted);
        assert!(!cleanup.tor_private_alpha_process_wait_attempted);
        assert!(!cleanup.tor_private_alpha_runtime_directory_delete_attempted);
        assert!(!cleanup.tor_private_alpha_raw_process_id_exposed);
        assert!(!cleanup.cef_proxy_apply_performed);
        assert!(!cleanup.external_browsing_unlocked);
        assert_eq!(
            cleanup.tor_private_alpha_live_shutdown_cleanup_state,
            "live_shutdown_cleanup_scaffold_only"
        );
        assert_eq!(
            cleanup.tor_private_alpha_live_shutdown_cleanup_decision,
            "live_shutdown_cleanup_scaffold_only"
        );
        assert_eq!(
            cleanup.tor_private_alpha_next_step_recommendation,
            "manual_validation_review_required"
        );
    }

    #[test]
    fn scaffold_placeholders_are_conservative() {
        let cleanup =
            TorRuntimePrivateAlphaLiveShutdownCleanupScaffold::evaluate_tor_private_alpha_live_shutdown_cleanup_placeholder();
        assert!(cleanup.placeholder_only);
        assert!(!cleanup.cleanup_function_called);
        assert!(!cleanup.authorizes_browsing);

        let handle =
            TorRuntimePrivateAlphaLiveShutdownCleanupScaffold::evaluate_tor_private_alpha_live_shutdown_cleanup_handle_required_placeholder();
        assert_eq!(
            handle.next_step_recommendation,
            "blocked_missing_process_handle_gate"
        );

        let ci =
            TorRuntimePrivateAlphaLiveShutdownCleanupScaffold::evaluate_tor_private_alpha_live_shutdown_cleanup_ci_inertness_placeholder();
        assert_eq!(
            ci.decision,
            TorRuntimePrivateAlphaLiveShutdownCleanupDecision::Deny
        );

        let unlock =
            TorRuntimePrivateAlphaLiveShutdownCleanupScaffold::evaluate_tor_private_alpha_live_shutdown_cleanup_unlock_placeholder();
        assert!(!unlock.authorizes_cef_proxy_apply);
    }

    #[test]
    fn cleanup_blocks_without_captured_handle_in_test_build() {
        let _env = ClearedTorRuntimeTestEnv::new();
        let request = PrivateAlphaLiveShutdownCleanupRequest {
            explicit_opt_in: true,
            manual_validation_acknowledged: true,
            capture_result: blocked_capture_result(),
        };
        let result = attempt_private_alpha_live_shutdown_cleanup(&request);
        assert!(result.cleanup_blocked);
        assert_eq!(result.blocked_reason, "cleanup_disabled_in_test_build");
    }

    #[test]
    fn planner_blocks_without_handle_and_not_ready_for_browsing() {
        let cleanup = plan_tor_runtime_private_alpha_live_shutdown_cleanup();
        assert!(cleanup.live_shutdown_cleanup_blocks_without_handle_and_not_ready_for_browsing());
    }
}
