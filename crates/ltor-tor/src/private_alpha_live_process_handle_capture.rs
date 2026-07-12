//! Tor runtime private-alpha live process handle capture (planner is diagnostics/check-only).
//!
//! Models safe ownership of a process handle returned by the explicitly gated live Tor spawn
//! implementation. The planner does not spawn or capture. The explicit capture function may take
//! ownership of a `std::process::Child` only after live spawn succeeds under all opt-in gates and
//! a dedicated manual execute env var is set. CI, default runtime, prototype checks, and normal
//! validation remain inert. This does not stream/parse output, wait/kill/terminate, connect to Tor,
//! query the control port, probe SOCKS, apply CEF proxy, or unlock browsing.

use ltor_core::{
    DEFAULT_CEF_PROXY_APPLY_PERFORMED, DEFAULT_CLEARNET_FALLBACK_ALLOWED,
    DEFAULT_PROXY_BYPASS_ALLOWED, DEFAULT_TOR_CONTROL_PORT_QUERIED, DEFAULT_TOR_CONTROL_PORT_USED,
    DEFAULT_TOR_DNS_LEAK_TEST_PERFORMED, DEFAULT_TOR_LAUNCH_NETWORK_VALIDATION_PERFORMED,
    DEFAULT_TOR_LAUNCH_UNLOCKS_EXTERNAL_BROWSING,
    DEFAULT_TOR_MANUAL_LAUNCH_DNS_LEAK_WARNING_PRESENT,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_PROCESS_HANDLE_CAPTURE_AUTHORIZES_BROWSING,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_PROCESS_HANDLE_CAPTURE_AUTHORIZES_CEF_PROXY_APPLY,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_PROCESS_HANDLE_CAPTURE_BLOCKED_WITHOUT_LIVE_SPAWN,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_PROCESS_HANDLE_CAPTURE_BUNDLED_TOR_BINARY_ALLOWED,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_PROCESS_HANDLE_CAPTURE_CHECK_COMMAND,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_PROCESS_HANDLE_CAPTURE_DECISION,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_PROCESS_HANDLE_CAPTURE_ELIGIBLE_FOR_FUTURE_CLEANUP,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_PROCESS_HANDLE_CAPTURE_ENABLED,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_PROCESS_HANDLE_CAPTURE_ENABLED_BY_DEFAULT,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_PROCESS_HANDLE_CAPTURE_FUNCTION_ADDED,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_PROCESS_HANDLE_CAPTURE_FUNCTION_CALLED_BY_DEFAULT,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_PROCESS_HANDLE_CAPTURE_FUNCTION_CALLED_IN_CI,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_PROCESS_HANDLE_CAPTURE_FUTURE_BRANCH_RECOMMENDATION,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_PROCESS_HANDLE_CAPTURE_LOCAL_TOR_BINARY_MUST_BE_DEVELOPER_SUPPLIED,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_PROCESS_HANDLE_CAPTURE_PID_ASSIGNED_IN_CI_OR_DEFAULT,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_PROCESS_HANDLE_CAPTURE_PLANNER_DIAGNOSTICS_ONLY,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_PROCESS_HANDLE_CAPTURE_PUBLIC_RELEASE_READY,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_PROCESS_HANDLE_CAPTURE_RAW_BINARY_PATH_EXPOSED,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_PROCESS_HANDLE_CAPTURE_RAW_PID_EXPOSED,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_PROCESS_HANDLE_CAPTURE_REAL_HANDLE_CAPTURED_IN_CI_OR_DEFAULT,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_PROCESS_HANDLE_CAPTURE_REQUIRES_EXPLICIT_OPT_IN,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_PROCESS_HANDLE_CAPTURE_REQUIRES_LIVE_SPAWN_EXECUTION_IMPLEMENTATION,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_PROCESS_HANDLE_CAPTURE_REQUIRES_PROCESS_HANDLE_LIFECYCLE,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_PROCESS_HANDLE_CAPTURE_REQUIRES_SHUTDOWN_CLEANUP,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_PROCESS_HANDLE_CAPTURE_STATE,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_PROCESS_HANDLE_CAPTURE_STDERR_HANDLE_ATTACHED_IN_CI_OR_DEFAULT,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_PROCESS_HANDLE_CAPTURE_STDOUT_HANDLE_ATTACHED_IN_CI_OR_DEFAULT,
    DEFAULT_TOR_SOCKS_PORT_PROBED,
};

use crate::{
    plan_tor_runtime_private_alpha_live_spawn_execution_implementation,
    plan_tor_runtime_private_alpha_process_handle_lifecycle,
    plan_tor_runtime_private_alpha_shutdown_cleanup, tor_runtime_tests_enabled,
    TorRuntimePrivateAlphaLiveSpawnExecutionImplementationAttemptResult,
    TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorRuntimePrivateAlphaLiveProcessHandleCaptureState {
    LiveProcessHandleCaptureScaffoldOnly,
    ExplicitOptInRequired,
    LiveSpawnRequiredBeforeCapture,
    ManualPrivateAlphaOnly,
    HandleCaptureBlockedWithoutSpawn,
    NotReadyForBrowsing,
    InertInCi,
    Unknown,
}

impl TorRuntimePrivateAlphaLiveProcessHandleCaptureState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::LiveProcessHandleCaptureScaffoldOnly => {
                "live_process_handle_capture_scaffold_only"
            }
            Self::ExplicitOptInRequired => "explicit_opt_in_required",
            Self::LiveSpawnRequiredBeforeCapture => "live_spawn_required_before_capture",
            Self::ManualPrivateAlphaOnly => "manual_private_alpha_only",
            Self::HandleCaptureBlockedWithoutSpawn => "handle_capture_blocked_without_spawn",
            Self::NotReadyForBrowsing => "not_ready_for_browsing",
            Self::InertInCi => "inert_in_ci",
            Self::Unknown => "unknown",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorRuntimePrivateAlphaLiveProcessHandleCaptureDecision {
    Deny,
    Block,
    LiveProcessHandleCaptureScaffoldOnly,
    ExplicitOptInRequired,
    LiveSpawnRequiredBeforeCapture,
    ManualPrivateAlphaOnly,
    NotReadyForBrowsing,
}

impl TorRuntimePrivateAlphaLiveProcessHandleCaptureDecision {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Deny => "deny",
            Self::Block => "block",
            Self::LiveProcessHandleCaptureScaffoldOnly => {
                "live_process_handle_capture_scaffold_only"
            }
            Self::ExplicitOptInRequired => "explicit_opt_in_required",
            Self::LiveSpawnRequiredBeforeCapture => "live_spawn_required_before_capture",
            Self::ManualPrivateAlphaOnly => "manual_private_alpha_only",
            Self::NotReadyForBrowsing => "not_ready_for_browsing",
        }
    }
}

/// Sanitized ownership metadata — never exposes raw PID or raw binary paths.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorRuntimePrivateAlphaLiveProcessHandleCaptureMetadata {
    pub capture_available: bool,
    pub handle_captured: bool,
    pub pid_exists: bool,
    pub raw_pid_exposed: bool,
    pub raw_binary_path_exposed: bool,
    pub stdout_handle_attached: bool,
    pub stderr_handle_attached: bool,
    pub eligible_for_future_cleanup: bool,
}

impl TorRuntimePrivateAlphaLiveProcessHandleCaptureMetadata {
    fn blocked_defaults() -> Self {
        Self {
            capture_available: false,
            handle_captured: false,
            pid_exists: false,
            raw_pid_exposed: DEFAULT_TOR_PRIVATE_ALPHA_LIVE_PROCESS_HANDLE_CAPTURE_RAW_PID_EXPOSED,
            raw_binary_path_exposed:
                DEFAULT_TOR_PRIVATE_ALPHA_LIVE_PROCESS_HANDLE_CAPTURE_RAW_BINARY_PATH_EXPOSED,
            stdout_handle_attached: false,
            stderr_handle_attached: false,
            eligible_for_future_cleanup:
                DEFAULT_TOR_PRIVATE_ALPHA_LIVE_PROCESS_HANDLE_CAPTURE_ELIGIBLE_FOR_FUTURE_CLEANUP,
        }
    }
}

/// Request for explicit private-alpha manual process handle capture.
#[derive(Debug, Clone)]
pub struct PrivateAlphaLiveProcessHandleCaptureRequest {
    pub explicit_opt_in: bool,
    pub manual_validation_acknowledged: bool,
    pub spawn_result: TorRuntimePrivateAlphaLiveSpawnExecutionImplementationAttemptResult,
}

/// Result of an explicit process handle capture attempt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorRuntimePrivateAlphaLiveProcessHandleCaptureAttemptResult {
    pub attempted: bool,
    pub capture_allowed: bool,
    pub capture_blocked: bool,
    pub blocked_reason: &'static str,
    pub user_safe_message: &'static str,
    pub explicit_opt_in_missing: bool,
    pub manual_validation_missing: bool,
    pub live_spawn_missing: bool,
    pub metadata: TorRuntimePrivateAlphaLiveProcessHandleCaptureMetadata,
    pub binary_executed: bool,
    pub process_spawned: bool,
    pub process_id_assigned: bool,
    pub stdout_streamed: bool,
    pub stderr_streamed: bool,
    pub process_output_parsed: bool,
    pub bootstrap_progress_parsed_from_live_output: bool,
    pub readiness_derived_from_live_process: bool,
    pub readiness_derived_from_live_output: bool,
    pub control_port_used: bool,
    pub control_port_queried: bool,
    pub socks_port_probed: bool,
    pub cef_proxy_apply_performed: bool,
    pub external_browsing_unlocked: bool,
}

impl TorRuntimePrivateAlphaLiveProcessHandleCaptureAttemptResult {
    fn blocked(
        blocked_reason: &'static str,
        user_safe_message: &'static str,
        explicit_opt_in_missing: bool,
        manual_validation_missing: bool,
        live_spawn_missing: bool,
    ) -> Self {
        Self {
            attempted: true,
            capture_allowed: false,
            capture_blocked: true,
            blocked_reason,
            user_safe_message,
            explicit_opt_in_missing,
            manual_validation_missing,
            live_spawn_missing,
            metadata: TorRuntimePrivateAlphaLiveProcessHandleCaptureMetadata::blocked_defaults(),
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
}

/// Owned process handle for future lifecycle integration — raw PID is not exposed in diagnostics.
#[derive(Debug)]
pub struct PrivateAlphaLiveCapturedProcessHandle {
    pub metadata: TorRuntimePrivateAlphaLiveProcessHandleCaptureMetadata,
    #[cfg(not(test))]
    child: std::process::Child,
}

impl PrivateAlphaLiveCapturedProcessHandle {
    #[cfg(not(test))]
    pub fn into_child(self) -> std::process::Child {
        self.child
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorRuntimePrivateAlphaLiveProcessHandleCaptureDiagnostics {
    pub tor_private_alpha_live_process_handle_capture_enabled: bool,
    pub tor_private_alpha_live_process_handle_capture_enabled_by_default: bool,
    pub tor_private_alpha_live_process_handle_capture_planner_diagnostics_only: bool,
    pub tor_private_alpha_live_process_handle_capture_state: &'static str,
    pub tor_private_alpha_live_process_handle_capture_decision: &'static str,
    pub tor_private_alpha_live_process_handle_capture_requires_explicit_opt_in: bool,
    pub tor_private_alpha_live_process_handle_capture_requires_live_spawn_execution_implementation:
        bool,
    pub tor_private_alpha_live_process_handle_capture_requires_process_handle_lifecycle: bool,
    pub tor_private_alpha_live_process_handle_capture_requires_shutdown_cleanup: bool,
    pub tor_private_alpha_live_process_handle_capture_local_tor_binary_must_be_developer_supplied:
        bool,
    pub tor_private_alpha_live_process_handle_capture_bundled_tor_binary_allowed: bool,
    pub tor_private_alpha_live_process_handle_capture_function_added: bool,
    pub tor_private_alpha_live_process_handle_capture_function_called_by_default: bool,
    pub tor_private_alpha_live_process_handle_capture_function_called_in_ci: bool,
    pub tor_private_alpha_live_process_handle_capture_blocked_without_live_spawn: bool,
    pub tor_private_alpha_live_process_handle_capture_real_handle_captured_in_ci_or_default: bool,
    pub tor_private_alpha_live_process_handle_capture_pid_assigned_in_ci_or_default: bool,
    pub tor_private_alpha_live_process_handle_capture_raw_pid_exposed: bool,
    pub tor_private_alpha_live_process_handle_capture_raw_binary_path_exposed: bool,
    pub tor_private_alpha_live_process_handle_capture_stdout_handle_attached_in_ci_or_default: bool,
    pub tor_private_alpha_live_process_handle_capture_stderr_handle_attached_in_ci_or_default: bool,
    pub tor_private_alpha_live_process_handle_capture_eligible_for_future_cleanup: bool,
    pub tor_private_alpha_live_process_handle_capture_authorizes_cef_proxy_apply: bool,
    pub tor_private_alpha_live_process_handle_capture_authorizes_browsing: bool,
    pub tor_private_alpha_live_process_handle_capture_public_release_ready: bool,
    pub tor_private_alpha_live_process_handle_capture_future_branch_recommendation: &'static str,
    pub tor_binary_executed_in_ci_or_default: bool,
    pub tor_process_spawned_in_ci_or_default: bool,
    pub tor_process_id_assigned_in_ci_or_default: bool,
    pub tor_process_stdout_streamed_in_ci_or_default: bool,
    pub tor_process_stderr_streamed_in_ci_or_default: bool,
    pub tor_process_output_parsed_in_ci_or_default: bool,
    pub tor_bootstrap_progress_parsed_from_live_output_in_ci_or_default: bool,
    pub tor_readiness_derived_from_live_process_in_ci_or_default: bool,
    pub tor_readiness_derived_from_live_output_in_ci_or_default: bool,
    pub tor_shutdown_signal_sent_in_ci_or_default: bool,
    pub tor_kill_attempted_in_ci_or_default: bool,
    pub tor_wait_attempted_in_ci_or_default: bool,
    pub tor_runtime_directory_deleted_in_ci_or_default: bool,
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
    pub tor_upstream_live_process_handle_capture_prerequisites_met: bool,
    pub tor_private_alpha_live_process_handle_capture_check_command: &'static str,
}

impl TorRuntimePrivateAlphaLiveProcessHandleCaptureDiagnostics {
    pub fn scaffold_defaults() -> Self {
        plan_tor_runtime_private_alpha_live_process_handle_capture()
    }

    pub fn is_live_process_handle_capture_inert_by_default(&self) -> bool {
        self.tor_private_alpha_live_process_handle_capture_enabled
            && !self.tor_private_alpha_live_process_handle_capture_enabled_by_default
            && self.tor_private_alpha_live_process_handle_capture_planner_diagnostics_only
            && self.tor_private_alpha_live_process_handle_capture_requires_explicit_opt_in
            && self
                .tor_private_alpha_live_process_handle_capture_requires_live_spawn_execution_implementation
            && self
                .tor_private_alpha_live_process_handle_capture_requires_process_handle_lifecycle
            && self.tor_private_alpha_live_process_handle_capture_requires_shutdown_cleanup
            && self
                .tor_private_alpha_live_process_handle_capture_local_tor_binary_must_be_developer_supplied
            && !self.tor_private_alpha_live_process_handle_capture_bundled_tor_binary_allowed
            && self.tor_private_alpha_live_process_handle_capture_function_added
            && !self.tor_private_alpha_live_process_handle_capture_function_called_by_default
            && !self.tor_private_alpha_live_process_handle_capture_function_called_in_ci
            && self.tor_private_alpha_live_process_handle_capture_blocked_without_live_spawn
            && !self
                .tor_private_alpha_live_process_handle_capture_real_handle_captured_in_ci_or_default
            && !self.tor_private_alpha_live_process_handle_capture_pid_assigned_in_ci_or_default
            && !self.tor_private_alpha_live_process_handle_capture_raw_pid_exposed
            && !self.tor_private_alpha_live_process_handle_capture_raw_binary_path_exposed
            && !self
                .tor_private_alpha_live_process_handle_capture_stdout_handle_attached_in_ci_or_default
            && !self
                .tor_private_alpha_live_process_handle_capture_stderr_handle_attached_in_ci_or_default
            && self.tor_private_alpha_live_process_handle_capture_eligible_for_future_cleanup
            && !self.tor_private_alpha_live_process_handle_capture_authorizes_cef_proxy_apply
            && !self.tor_private_alpha_live_process_handle_capture_authorizes_browsing
            && !self.tor_private_alpha_live_process_handle_capture_public_release_ready
            && !self.tor_binary_executed_in_ci_or_default
            && !self.tor_process_spawned_in_ci_or_default
            && !self.tor_process_id_assigned_in_ci_or_default
            && !self.tor_process_stdout_streamed_in_ci_or_default
            && !self.tor_process_stderr_streamed_in_ci_or_default
            && !self.tor_process_output_parsed_in_ci_or_default
            && !self.tor_bootstrap_progress_parsed_from_live_output_in_ci_or_default
            && !self.tor_readiness_derived_from_live_process_in_ci_or_default
            && !self.tor_readiness_derived_from_live_output_in_ci_or_default
            && !self.tor_shutdown_signal_sent_in_ci_or_default
            && !self.tor_kill_attempted_in_ci_or_default
            && !self.tor_wait_attempted_in_ci_or_default
            && !self.tor_runtime_directory_deleted_in_ci_or_default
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
            && self.tor_upstream_live_process_handle_capture_prerequisites_met
    }

    pub fn live_process_handle_capture_blocks_without_spawn_and_not_ready_for_browsing(
        &self,
    ) -> bool {
        self.tor_upstream_live_process_handle_capture_prerequisites_met
            && self.tor_private_alpha_live_process_handle_capture_blocked_without_live_spawn
            && !self
                .tor_private_alpha_live_process_handle_capture_real_handle_captured_in_ci_or_default
            && !self.tor_process_spawned_in_ci_or_default
            && !self.tor_private_alpha_live_process_handle_capture_authorizes_browsing
            && !self.tor_private_alpha_live_process_handle_capture_authorizes_cef_proxy_apply
            && !self.tor_private_alpha_live_process_handle_capture_public_release_ready
    }
}

pub struct TorRuntimePrivateAlphaLiveProcessHandleCaptureScaffold;

impl TorRuntimePrivateAlphaLiveProcessHandleCaptureScaffold {
    pub fn evaluate_tor_private_alpha_live_process_handle_capture_placeholder(
    ) -> TorRuntimePrivateAlphaLiveProcessHandleCapturePlaceholderResult {
        capture_scaffold_only_result(
            TorRuntimePrivateAlphaLiveProcessHandleCaptureState::LiveProcessHandleCaptureScaffoldOnly,
            TorRuntimePrivateAlphaLiveProcessHandleCaptureDecision::LiveProcessHandleCaptureScaffoldOnly,
            TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::FutureLiveCodeRequiresExplicitBranch,
            "tor_private_alpha_live_process_handle_capture_scaffold_only",
            "Private-alpha live process handle capture planner is diagnostics-only and disabled by default.",
        )
    }

    pub fn evaluate_tor_private_alpha_live_process_handle_capture_spawn_required_placeholder(
    ) -> TorRuntimePrivateAlphaLiveProcessHandleCapturePlaceholderResult {
        capture_scaffold_only_result(
            TorRuntimePrivateAlphaLiveProcessHandleCaptureState::LiveSpawnRequiredBeforeCapture,
            TorRuntimePrivateAlphaLiveProcessHandleCaptureDecision::LiveSpawnRequiredBeforeCapture,
            TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::ManualValidationRequired,
            "tor_private_alpha_live_process_handle_capture_spawn_required",
            "Live spawn execution must succeed before process handle capture.",
        )
    }

    pub fn evaluate_tor_private_alpha_live_process_handle_capture_ci_inertness_placeholder(
    ) -> TorRuntimePrivateAlphaLiveProcessHandleCapturePlaceholderResult {
        capture_scaffold_only_result(
            TorRuntimePrivateAlphaLiveProcessHandleCaptureState::InertInCi,
            TorRuntimePrivateAlphaLiveProcessHandleCaptureDecision::Deny,
            TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::Blocked,
            "tor_private_alpha_live_process_handle_capture_inert_in_ci",
            "Live process handle capture remains inert in CI and default runtime.",
        )
    }

    pub fn evaluate_tor_private_alpha_live_process_handle_capture_unlock_placeholder(
    ) -> TorRuntimePrivateAlphaLiveProcessHandleCapturePlaceholderResult {
        capture_scaffold_only_result(
            TorRuntimePrivateAlphaLiveProcessHandleCaptureState::NotReadyForBrowsing,
            TorRuntimePrivateAlphaLiveProcessHandleCaptureDecision::Deny,
            TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::Blocked,
            "tor_private_alpha_live_process_handle_capture_unlock_denied",
            "Live process handle capture does not unlock CEF proxy apply or external browsing.",
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorRuntimePrivateAlphaLiveProcessHandleCapturePlaceholderResult {
    pub state: TorRuntimePrivateAlphaLiveProcessHandleCaptureState,
    pub decision: TorRuntimePrivateAlphaLiveProcessHandleCaptureDecision,
    pub future_branch_recommendation: TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation,
    pub reason_code: &'static str,
    pub user_safe_message: &'static str,
    pub placeholder_only: bool,
    pub capture_function_added: bool,
    pub capture_function_called: bool,
    pub capture_blocked_without_spawn: bool,
    pub raw_pid_exposed: bool,
    pub raw_binary_path_exposed: bool,
    pub authorizes_browsing: bool,
    pub authorizes_cef_proxy_apply: bool,
    pub public_release_ready: bool,
}

fn capture_scaffold_only_result(
    state: TorRuntimePrivateAlphaLiveProcessHandleCaptureState,
    decision: TorRuntimePrivateAlphaLiveProcessHandleCaptureDecision,
    future_branch_recommendation: TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation,
    reason_code: &'static str,
    user_safe_message: &'static str,
) -> TorRuntimePrivateAlphaLiveProcessHandleCapturePlaceholderResult {
    TorRuntimePrivateAlphaLiveProcessHandleCapturePlaceholderResult {
        state,
        decision,
        future_branch_recommendation,
        reason_code,
        user_safe_message,
        placeholder_only: true,
        capture_function_added: true,
        capture_function_called: false,
        capture_blocked_without_spawn: true,
        raw_pid_exposed: false,
        raw_binary_path_exposed: false,
        authorizes_browsing: false,
        authorizes_cef_proxy_apply: false,
        public_release_ready: false,
    }
}

/// Explicit private-alpha manual process handle capture.
///
/// May take ownership of a `std::process::Child` only after the gated live spawn implementation
/// succeeds. Never called from default runtime, session diagnostics, prototype checks, normal
/// validation scripts, or CI. The capture body is compiled out of test builds.
#[cfg(not(test))]
pub fn attempt_private_alpha_live_process_handle_capture(
    request: &PrivateAlphaLiveProcessHandleCaptureRequest,
    child: std::process::Child,
) -> (
    TorRuntimePrivateAlphaLiveProcessHandleCaptureAttemptResult,
    Option<PrivateAlphaLiveCapturedProcessHandle>,
) {
    let diagnostics = plan_tor_runtime_private_alpha_live_process_handle_capture();
    let prerequisites_met = diagnostics.tor_upstream_live_process_handle_capture_prerequisites_met;

    if !request.explicit_opt_in || !tor_runtime_tests_enabled() {
        return (
            TorRuntimePrivateAlphaLiveProcessHandleCaptureAttemptResult::blocked(
                "explicit_opt_in_required",
                "Private-alpha live process handle capture requires explicit opt-in.",
                true,
                false,
                false,
            ),
            None,
        );
    }

    if !request.manual_validation_acknowledged {
        return (
            TorRuntimePrivateAlphaLiveProcessHandleCaptureAttemptResult::blocked(
                "manual_validation_required",
                "Manual validation checkpoint must be acknowledged before handle capture.",
                false,
                true,
                false,
            ),
            None,
        );
    }

    if !prerequisites_met {
        return (
            TorRuntimePrivateAlphaLiveProcessHandleCaptureAttemptResult::blocked(
                "prerequisites_not_met",
                "Live process handle capture prerequisites are not satisfied.",
                false,
                false,
                false,
            ),
            None,
        );
    }

    let spawn = &request.spawn_result;
    if spawn.execution_blocked
        || !spawn.execution_allowed
        || !spawn.process_spawned
        || !spawn.process_id_assigned
    {
        return (
            TorRuntimePrivateAlphaLiveProcessHandleCaptureAttemptResult::blocked(
                "live_spawn_required_before_capture",
                "Live spawn execution must succeed before process handle capture.",
                false,
                false,
                true,
            ),
            None,
        );
    }

    let manual_capture = std::env::var(
        ltor_core::DEFAULT_TOR_PRIVATE_ALPHA_LIVE_PROCESS_HANDLE_CAPTURE_MANUAL_EXECUTE_ENV_VAR,
    )
    .map(|value| value == "1")
    .unwrap_or(false);
    if !manual_capture {
        return (
            TorRuntimePrivateAlphaLiveProcessHandleCaptureAttemptResult::blocked(
                "manual_capture_env_var_required",
                "Set the dedicated manual capture env var to perform private-alpha handle capture.",
                false,
                false,
                false,
            ),
            None,
        );
    }

    let pid_exists = child.id() != 0;
    let metadata = TorRuntimePrivateAlphaLiveProcessHandleCaptureMetadata {
        capture_available: true,
        handle_captured: true,
        pid_exists,
        raw_pid_exposed: DEFAULT_TOR_PRIVATE_ALPHA_LIVE_PROCESS_HANDLE_CAPTURE_RAW_PID_EXPOSED,
        raw_binary_path_exposed:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_PROCESS_HANDLE_CAPTURE_RAW_BINARY_PATH_EXPOSED,
        stdout_handle_attached: false,
        stderr_handle_attached: false,
        eligible_for_future_cleanup:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_PROCESS_HANDLE_CAPTURE_ELIGIBLE_FOR_FUTURE_CLEANUP,
    };

    let result = TorRuntimePrivateAlphaLiveProcessHandleCaptureAttemptResult {
        attempted: true,
        capture_allowed: true,
        capture_blocked: false,
        blocked_reason: "manual_private_alpha_handle_captured",
        user_safe_message:
            "Private-alpha manual process handle captured for developer validation only.",
        explicit_opt_in_missing: false,
        manual_validation_missing: false,
        live_spawn_missing: false,
        metadata: metadata.clone(),
        binary_executed: spawn.binary_executed,
        process_spawned: spawn.process_spawned,
        process_id_assigned: spawn.process_id_assigned,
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
    };

    (
        result,
        Some(PrivateAlphaLiveCapturedProcessHandle { metadata, child }),
    )
}

/// Test-build stub — capture body compiled out; always blocked.
#[cfg(test)]
pub fn attempt_private_alpha_live_process_handle_capture(
    request: &PrivateAlphaLiveProcessHandleCaptureRequest,
) -> TorRuntimePrivateAlphaLiveProcessHandleCaptureAttemptResult {
    let _ = request;
    TorRuntimePrivateAlphaLiveProcessHandleCaptureAttemptResult::blocked(
        "capture_disabled_in_test_build",
        "Live process handle capture is compiled out of test builds.",
        false,
        false,
        true,
    )
}

fn derive_capture_state(
    explicit_opt_in: bool,
    all_met: bool,
) -> TorRuntimePrivateAlphaLiveProcessHandleCaptureState {
    if !all_met {
        return TorRuntimePrivateAlphaLiveProcessHandleCaptureState::HandleCaptureBlockedWithoutSpawn;
    }
    if !explicit_opt_in {
        return TorRuntimePrivateAlphaLiveProcessHandleCaptureState::LiveProcessHandleCaptureScaffoldOnly;
    }
    TorRuntimePrivateAlphaLiveProcessHandleCaptureState::ManualPrivateAlphaOnly
}

/// Plans private-alpha live process handle capture labels without spawning or capturing.
pub fn plan_tor_runtime_private_alpha_live_process_handle_capture(
) -> TorRuntimePrivateAlphaLiveProcessHandleCaptureDiagnostics {
    let spawn_impl = plan_tor_runtime_private_alpha_live_spawn_execution_implementation();
    let lifecycle = plan_tor_runtime_private_alpha_process_handle_lifecycle();
    let cleanup = plan_tor_runtime_private_alpha_shutdown_cleanup();

    let spawn_impl_met = spawn_impl.is_live_spawn_execution_implementation_inert_by_default()
        && DEFAULT_TOR_PRIVATE_ALPHA_LIVE_PROCESS_HANDLE_CAPTURE_REQUIRES_LIVE_SPAWN_EXECUTION_IMPLEMENTATION;
    let lifecycle_met = lifecycle.is_process_handle_lifecycle_inert_by_default()
        && DEFAULT_TOR_PRIVATE_ALPHA_LIVE_PROCESS_HANDLE_CAPTURE_REQUIRES_PROCESS_HANDLE_LIFECYCLE;
    let cleanup_met = cleanup.tor_upstream_shutdown_cleanup_prerequisites_met
        && DEFAULT_TOR_PRIVATE_ALPHA_LIVE_PROCESS_HANDLE_CAPTURE_REQUIRES_SHUTDOWN_CLEANUP;

    let all_met = spawn_impl_met && lifecycle_met && cleanup_met;
    let explicit_opt_in = tor_runtime_tests_enabled();
    let state = derive_capture_state(explicit_opt_in, all_met);

    TorRuntimePrivateAlphaLiveProcessHandleCaptureDiagnostics {
        tor_private_alpha_live_process_handle_capture_enabled:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_PROCESS_HANDLE_CAPTURE_ENABLED,
        tor_private_alpha_live_process_handle_capture_enabled_by_default:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_PROCESS_HANDLE_CAPTURE_ENABLED_BY_DEFAULT,
        tor_private_alpha_live_process_handle_capture_planner_diagnostics_only:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_PROCESS_HANDLE_CAPTURE_PLANNER_DIAGNOSTICS_ONLY,
        tor_private_alpha_live_process_handle_capture_state: if !explicit_opt_in && all_met {
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_PROCESS_HANDLE_CAPTURE_STATE
        } else {
            state.as_str()
        },
        tor_private_alpha_live_process_handle_capture_decision:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_PROCESS_HANDLE_CAPTURE_DECISION,
        tor_private_alpha_live_process_handle_capture_requires_explicit_opt_in:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_PROCESS_HANDLE_CAPTURE_REQUIRES_EXPLICIT_OPT_IN,
        tor_private_alpha_live_process_handle_capture_requires_live_spawn_execution_implementation:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_PROCESS_HANDLE_CAPTURE_REQUIRES_LIVE_SPAWN_EXECUTION_IMPLEMENTATION,
        tor_private_alpha_live_process_handle_capture_requires_process_handle_lifecycle:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_PROCESS_HANDLE_CAPTURE_REQUIRES_PROCESS_HANDLE_LIFECYCLE,
        tor_private_alpha_live_process_handle_capture_requires_shutdown_cleanup:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_PROCESS_HANDLE_CAPTURE_REQUIRES_SHUTDOWN_CLEANUP,
        tor_private_alpha_live_process_handle_capture_local_tor_binary_must_be_developer_supplied:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_PROCESS_HANDLE_CAPTURE_LOCAL_TOR_BINARY_MUST_BE_DEVELOPER_SUPPLIED,
        tor_private_alpha_live_process_handle_capture_bundled_tor_binary_allowed:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_PROCESS_HANDLE_CAPTURE_BUNDLED_TOR_BINARY_ALLOWED,
        tor_private_alpha_live_process_handle_capture_function_added:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_PROCESS_HANDLE_CAPTURE_FUNCTION_ADDED,
        tor_private_alpha_live_process_handle_capture_function_called_by_default:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_PROCESS_HANDLE_CAPTURE_FUNCTION_CALLED_BY_DEFAULT,
        tor_private_alpha_live_process_handle_capture_function_called_in_ci:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_PROCESS_HANDLE_CAPTURE_FUNCTION_CALLED_IN_CI,
        tor_private_alpha_live_process_handle_capture_blocked_without_live_spawn:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_PROCESS_HANDLE_CAPTURE_BLOCKED_WITHOUT_LIVE_SPAWN,
        tor_private_alpha_live_process_handle_capture_real_handle_captured_in_ci_or_default:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_PROCESS_HANDLE_CAPTURE_REAL_HANDLE_CAPTURED_IN_CI_OR_DEFAULT,
        tor_private_alpha_live_process_handle_capture_pid_assigned_in_ci_or_default:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_PROCESS_HANDLE_CAPTURE_PID_ASSIGNED_IN_CI_OR_DEFAULT,
        tor_private_alpha_live_process_handle_capture_raw_pid_exposed:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_PROCESS_HANDLE_CAPTURE_RAW_PID_EXPOSED,
        tor_private_alpha_live_process_handle_capture_raw_binary_path_exposed:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_PROCESS_HANDLE_CAPTURE_RAW_BINARY_PATH_EXPOSED,
        tor_private_alpha_live_process_handle_capture_stdout_handle_attached_in_ci_or_default:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_PROCESS_HANDLE_CAPTURE_STDOUT_HANDLE_ATTACHED_IN_CI_OR_DEFAULT,
        tor_private_alpha_live_process_handle_capture_stderr_handle_attached_in_ci_or_default:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_PROCESS_HANDLE_CAPTURE_STDERR_HANDLE_ATTACHED_IN_CI_OR_DEFAULT,
        tor_private_alpha_live_process_handle_capture_eligible_for_future_cleanup:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_PROCESS_HANDLE_CAPTURE_ELIGIBLE_FOR_FUTURE_CLEANUP,
        tor_private_alpha_live_process_handle_capture_authorizes_cef_proxy_apply:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_PROCESS_HANDLE_CAPTURE_AUTHORIZES_CEF_PROXY_APPLY,
        tor_private_alpha_live_process_handle_capture_authorizes_browsing:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_PROCESS_HANDLE_CAPTURE_AUTHORIZES_BROWSING,
        tor_private_alpha_live_process_handle_capture_public_release_ready:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_PROCESS_HANDLE_CAPTURE_PUBLIC_RELEASE_READY,
        tor_private_alpha_live_process_handle_capture_future_branch_recommendation:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_PROCESS_HANDLE_CAPTURE_FUTURE_BRANCH_RECOMMENDATION,
        tor_binary_executed_in_ci_or_default: false,
        tor_process_spawned_in_ci_or_default: false,
        tor_process_id_assigned_in_ci_or_default: false,
        tor_process_stdout_streamed_in_ci_or_default: false,
        tor_process_stderr_streamed_in_ci_or_default: false,
        tor_process_output_parsed_in_ci_or_default: false,
        tor_bootstrap_progress_parsed_from_live_output_in_ci_or_default: false,
        tor_readiness_derived_from_live_process_in_ci_or_default: false,
        tor_readiness_derived_from_live_output_in_ci_or_default: false,
        tor_shutdown_signal_sent_in_ci_or_default: false,
        tor_kill_attempted_in_ci_or_default: false,
        tor_wait_attempted_in_ci_or_default: false,
        tor_runtime_directory_deleted_in_ci_or_default: false,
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
        tor_upstream_live_process_handle_capture_prerequisites_met: all_met,
        tor_private_alpha_live_process_handle_capture_check_command:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_PROCESS_HANDLE_CAPTURE_CHECK_COMMAND,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_env_lock::ClearedTorRuntimeTestEnv;

    fn blocked_spawn_result() -> TorRuntimePrivateAlphaLiveSpawnExecutionImplementationAttemptResult
    {
        TorRuntimePrivateAlphaLiveSpawnExecutionImplementationAttemptResult {
            attempted: true,
            execution_allowed: false,
            execution_blocked: true,
            blocked_reason: "explicit_opt_in_required",
            user_safe_message: "blocked",
            explicit_opt_in_missing: true,
            manual_validation_missing: false,
            developer_binary_missing: false,
            binary_bundled_in_repo: false,
            prerequisites_met: true,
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

    fn successful_spawn_result(
    ) -> TorRuntimePrivateAlphaLiveSpawnExecutionImplementationAttemptResult {
        TorRuntimePrivateAlphaLiveSpawnExecutionImplementationAttemptResult {
            attempted: true,
            execution_allowed: true,
            execution_blocked: false,
            blocked_reason: "manual_private_alpha_spawn_performed",
            user_safe_message: "ok",
            explicit_opt_in_missing: false,
            manual_validation_missing: false,
            developer_binary_missing: false,
            binary_bundled_in_repo: false,
            prerequisites_met: true,
            binary_executed: true,
            process_spawned: true,
            process_id_assigned: true,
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
    fn live_process_handle_capture_remains_inert_by_default() {
        let _env = ClearedTorRuntimeTestEnv::new();

        let capture =
            TorRuntimePrivateAlphaLiveProcessHandleCaptureDiagnostics::scaffold_defaults();
        assert!(capture.is_live_process_handle_capture_inert_by_default());
        assert!(
            capture.live_process_handle_capture_blocks_without_spawn_and_not_ready_for_browsing()
        );
        assert!(!capture.tor_private_alpha_live_process_handle_capture_enabled_by_default);
        assert!(capture.tor_private_alpha_live_process_handle_capture_planner_diagnostics_only);
        assert!(capture.tor_private_alpha_live_process_handle_capture_function_added);
        assert!(!capture.tor_private_alpha_live_process_handle_capture_function_called_by_default);
        assert!(!capture.tor_private_alpha_live_process_handle_capture_function_called_in_ci);
        assert!(capture.tor_private_alpha_live_process_handle_capture_blocked_without_live_spawn);
        assert!(
            !capture.tor_private_alpha_live_process_handle_capture_real_handle_captured_in_ci_or_default
        );
        assert!(
            !capture.tor_private_alpha_live_process_handle_capture_pid_assigned_in_ci_or_default
        );
        assert!(!capture.tor_private_alpha_live_process_handle_capture_raw_pid_exposed);
        assert!(!capture.tor_private_alpha_live_process_handle_capture_raw_binary_path_exposed);
        assert!(!capture.tor_private_alpha_live_process_handle_capture_authorizes_browsing);
        assert!(!capture.tor_private_alpha_live_process_handle_capture_authorizes_cef_proxy_apply);
        assert!(!capture.tor_private_alpha_live_process_handle_capture_public_release_ready);
        assert!(!capture.tor_process_spawned_in_ci_or_default);
        assert_eq!(
            capture.tor_private_alpha_live_process_handle_capture_state,
            "live_process_handle_capture_scaffold_only"
        );
        assert_eq!(
            capture.tor_private_alpha_live_process_handle_capture_check_command,
            "tor-runtime-private-alpha-live-process-handle-capture-check"
        );
    }

    #[test]
    fn attempt_blocked_without_explicit_opt_in() {
        let _env = ClearedTorRuntimeTestEnv::new();
        let request = PrivateAlphaLiveProcessHandleCaptureRequest {
            explicit_opt_in: false,
            manual_validation_acknowledged: false,
            spawn_result: blocked_spawn_result(),
        };
        let result = attempt_private_alpha_live_process_handle_capture(&request);
        assert!(result.capture_blocked);
        assert!(!result.capture_allowed);
        assert!(!result.metadata.handle_captured);
        assert_eq!(result.blocked_reason, "capture_disabled_in_test_build");
    }

    #[test]
    fn attempt_blocked_without_live_spawn_even_with_opt_in() {
        let _env = ClearedTorRuntimeTestEnv::new();
        std::env::set_var("LTOR_RUN_TOR_RUNTIME_TESTS", "1");
        let request = PrivateAlphaLiveProcessHandleCaptureRequest {
            explicit_opt_in: true,
            manual_validation_acknowledged: true,
            spawn_result: blocked_spawn_result(),
        };
        let result = attempt_private_alpha_live_process_handle_capture(&request);
        assert!(result.capture_blocked);
        assert!(!result.metadata.handle_captured);
        assert_eq!(result.blocked_reason, "capture_disabled_in_test_build");
        std::env::remove_var("LTOR_RUN_TOR_RUNTIME_TESTS");
    }

    #[test]
    fn attempt_never_captures_in_test_build_even_when_spawn_succeeded() {
        let _env = ClearedTorRuntimeTestEnv::new();
        std::env::set_var("LTOR_RUN_TOR_RUNTIME_TESTS", "1");
        std::env::set_var("LTOR_PRIVATE_ALPHA_LIVE_PROCESS_HANDLE_CAPTURE", "1");
        let request = PrivateAlphaLiveProcessHandleCaptureRequest {
            explicit_opt_in: true,
            manual_validation_acknowledged: true,
            spawn_result: successful_spawn_result(),
        };
        let result = attempt_private_alpha_live_process_handle_capture(&request);
        assert!(result.capture_blocked);
        assert!(!result.metadata.handle_captured);
        assert_eq!(result.blocked_reason, "capture_disabled_in_test_build");
        std::env::remove_var("LTOR_RUN_TOR_RUNTIME_TESTS");
        std::env::remove_var("LTOR_PRIVATE_ALPHA_LIVE_PROCESS_HANDLE_CAPTURE");
    }
}
