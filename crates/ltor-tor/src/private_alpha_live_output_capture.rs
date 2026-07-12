//! Tor runtime private-alpha live output capture (planner is diagnostics/check-only).
//!
//! Models safe capture of sanitized bounded stdout/stderr summaries from a captured Tor process
//! handle after explicit gated live spawn. The planner does not spawn, capture, stream, parse, or
//! derive readiness. The explicit capture function may sanitize bounded manual-harness input only
//! after live spawn and handle capture succeed under all opt-in gates. CI, default runtime,
//! prototype checks, and normal validation remain inert.

use ltor_core::{
    DEFAULT_CEF_PROXY_APPLY_PERFORMED, DEFAULT_CLEARNET_FALLBACK_ALLOWED,
    DEFAULT_PROXY_BYPASS_ALLOWED, DEFAULT_TOR_CONTROL_PORT_QUERIED, DEFAULT_TOR_CONTROL_PORT_USED,
    DEFAULT_TOR_DNS_LEAK_TEST_PERFORMED, DEFAULT_TOR_LAUNCH_NETWORK_VALIDATION_PERFORMED,
    DEFAULT_TOR_LAUNCH_UNLOCKS_EXTERNAL_BROWSING,
    DEFAULT_TOR_MANUAL_LAUNCH_DNS_LEAK_WARNING_PRESENT,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_OUTPUT_CAPTURE_AUTHORIZES_BROWSING,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_OUTPUT_CAPTURE_AUTHORIZES_CEF_PROXY_APPLY,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_OUTPUT_CAPTURE_AUTHORIZES_READINESS,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_OUTPUT_CAPTURE_BLOCKED_WITHOUT_CAPTURED_HANDLE,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_OUTPUT_CAPTURE_BLOCKED_WITHOUT_MANUAL_ENV,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_OUTPUT_CAPTURE_BOUNDED_LINES,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_OUTPUT_CAPTURE_BOUNDED_LINE_LENGTH,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_OUTPUT_CAPTURE_BUNDLED_TOR_BINARY_ALLOWED,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_OUTPUT_CAPTURE_CHECK_COMMAND,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_OUTPUT_CAPTURE_DECISION,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_OUTPUT_CAPTURE_ENABLED,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_OUTPUT_CAPTURE_ENABLED_BY_DEFAULT,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_OUTPUT_CAPTURE_FUNCTION_ADDED,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_OUTPUT_CAPTURE_FUNCTION_CALLED_BY_DEFAULT,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_OUTPUT_CAPTURE_FUNCTION_CALLED_IN_CI,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_OUTPUT_CAPTURE_FUTURE_BRANCH_RECOMMENDATION,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_OUTPUT_CAPTURE_LIVE_CAPTURE_PERFORMED_IN_CI_OR_DEFAULT,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_OUTPUT_CAPTURE_LOCAL_TOR_BINARY_MUST_BE_DEVELOPER_SUPPLIED,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_OUTPUT_CAPTURE_MAX_LINES,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_OUTPUT_CAPTURE_MAX_LINE_LENGTH,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_OUTPUT_CAPTURE_PLANNER_DIAGNOSTICS_ONLY,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_OUTPUT_CAPTURE_PRIVATE_PATHS_EXPOSED,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_OUTPUT_CAPTURE_PUBLIC_RELEASE_READY,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_OUTPUT_CAPTURE_RAW_OUTPUT_EXPOSED,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_OUTPUT_CAPTURE_REQUIRES_EXPLICIT_OPT_IN,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_OUTPUT_CAPTURE_REQUIRES_LIVE_PROCESS_HANDLE_CAPTURE,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_OUTPUT_CAPTURE_REQUIRES_LIVE_SPAWN_EXECUTION_IMPLEMENTATION,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_OUTPUT_CAPTURE_REQUIRES_STDOUT_STDERR_CAPTURE_SCAFFOLD,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_OUTPUT_CAPTURE_SANITIZED_SUMMARY_ONLY,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_OUTPUT_CAPTURE_SECRETS_EXPOSED,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_OUTPUT_CAPTURE_STATE,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_OUTPUT_CAPTURE_STDERR_SUMMARY_AVAILABLE_IN_CI_OR_DEFAULT,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_OUTPUT_CAPTURE_STDOUT_SUMMARY_AVAILABLE_IN_CI_OR_DEFAULT,
    DEFAULT_TOR_SOCKS_PORT_PROBED,
};

use crate::{
    plan_tor_runtime_private_alpha_live_process_handle_capture,
    plan_tor_runtime_private_alpha_live_spawn_execution_implementation,
    plan_tor_runtime_private_alpha_stdout_stderr_capture, tor_runtime_tests_enabled,
    TorRuntimePrivateAlphaLiveProcessHandleCaptureAttemptResult,
    TorRuntimePrivateAlphaLiveSpawnExecutionImplementationAttemptResult,
    TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorRuntimePrivateAlphaLiveOutputCaptureState {
    LiveOutputCaptureScaffoldOnly,
    ExplicitOptInRequired,
    CapturedHandleRequired,
    ManualPrivateAlphaOnly,
    OutputCaptureBlockedWithoutHandle,
    NotReadyForReadiness,
    NotReadyForBrowsing,
    InertInCi,
    Unknown,
}

impl TorRuntimePrivateAlphaLiveOutputCaptureState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::LiveOutputCaptureScaffoldOnly => "live_output_capture_scaffold_only",
            Self::ExplicitOptInRequired => "explicit_opt_in_required",
            Self::CapturedHandleRequired => "captured_handle_required",
            Self::ManualPrivateAlphaOnly => "manual_private_alpha_only",
            Self::OutputCaptureBlockedWithoutHandle => "output_capture_blocked_without_handle",
            Self::NotReadyForReadiness => "not_ready_for_readiness",
            Self::NotReadyForBrowsing => "not_ready_for_browsing",
            Self::InertInCi => "inert_in_ci",
            Self::Unknown => "unknown",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorRuntimePrivateAlphaLiveOutputCaptureDecision {
    Deny,
    Block,
    LiveOutputCaptureScaffoldOnly,
    ExplicitOptInRequired,
    CapturedHandleRequired,
    ManualPrivateAlphaOnly,
    NotReadyForReadiness,
    NotReadyForBrowsing,
}

impl TorRuntimePrivateAlphaLiveOutputCaptureDecision {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Deny => "deny",
            Self::Block => "block",
            Self::LiveOutputCaptureScaffoldOnly => "live_output_capture_scaffold_only",
            Self::ExplicitOptInRequired => "explicit_opt_in_required",
            Self::CapturedHandleRequired => "captured_handle_required",
            Self::ManualPrivateAlphaOnly => "manual_private_alpha_only",
            Self::NotReadyForReadiness => "not_ready_for_readiness",
            Self::NotReadyForBrowsing => "not_ready_for_browsing",
        }
    }
}

/// Sanitized bounded summary — never exposes raw output in planner diagnostics.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TorRuntimePrivateAlphaLiveOutputCaptureSummary {
    pub stdout_line_count: usize,
    pub stderr_line_count: usize,
    pub stdout_summary_available: bool,
    pub stderr_summary_available: bool,
    pub sanitized_summary_only: bool,
    pub bounded_lines: bool,
    pub bounded_line_length: bool,
    pub raw_output_exposed: bool,
    pub private_paths_exposed: bool,
    pub secrets_exposed: bool,
    pub sanitized_stdout_lines: Vec<String>,
    pub sanitized_stderr_lines: Vec<String>,
}

/// Request for explicit private-alpha manual live output capture.
#[derive(Debug, Clone)]
pub struct PrivateAlphaLiveOutputCaptureRequest {
    pub explicit_opt_in: bool,
    pub manual_validation_acknowledged: bool,
    pub spawn_result: TorRuntimePrivateAlphaLiveSpawnExecutionImplementationAttemptResult,
    pub handle_capture_result: TorRuntimePrivateAlphaLiveProcessHandleCaptureAttemptResult,
    /// Bounded manual-harness input only — never populated by CI/default runtime.
    pub bounded_stdout_lines: Vec<String>,
    pub bounded_stderr_lines: Vec<String>,
}

/// Result of an explicit live output capture attempt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorRuntimePrivateAlphaLiveOutputCaptureAttemptResult {
    pub attempted: bool,
    pub capture_allowed: bool,
    pub capture_blocked: bool,
    pub blocked_reason: &'static str,
    pub user_safe_message: &'static str,
    pub explicit_opt_in_missing: bool,
    pub manual_validation_missing: bool,
    pub captured_handle_missing: bool,
    pub manual_env_missing: bool,
    pub summary: TorRuntimePrivateAlphaLiveOutputCaptureSummary,
    pub bootstrap_progress_parsed: bool,
    pub readiness_derived_from_live_output: bool,
    pub readiness_derived_from_live_process: bool,
    pub binary_executed: bool,
    pub process_spawned: bool,
    pub process_id_assigned: bool,
    pub stdout_streamed: bool,
    pub stderr_streamed: bool,
    pub process_output_parsed: bool,
    pub control_port_used: bool,
    pub control_port_queried: bool,
    pub socks_port_probed: bool,
    pub cef_proxy_apply_performed: bool,
    pub external_browsing_unlocked: bool,
}

impl TorRuntimePrivateAlphaLiveOutputCaptureAttemptResult {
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
            capture_allowed: false,
            capture_blocked: true,
            blocked_reason,
            user_safe_message,
            explicit_opt_in_missing,
            manual_validation_missing,
            captured_handle_missing,
            manual_env_missing,
            summary: TorRuntimePrivateAlphaLiveOutputCaptureSummary::default(),
            bootstrap_progress_parsed: false,
            readiness_derived_from_live_output: false,
            readiness_derived_from_live_process: false,
            binary_executed: false,
            process_spawned: false,
            process_id_assigned: false,
            stdout_streamed: false,
            stderr_streamed: false,
            process_output_parsed: false,
            control_port_used: false,
            control_port_queried: false,
            socks_port_probed: false,
            cef_proxy_apply_performed: false,
            external_browsing_unlocked: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorRuntimePrivateAlphaLiveOutputCaptureDiagnostics {
    pub tor_private_alpha_live_output_capture_enabled: bool,
    pub tor_private_alpha_live_output_capture_enabled_by_default: bool,
    pub tor_private_alpha_live_output_capture_planner_diagnostics_only: bool,
    pub tor_private_alpha_live_output_capture_state: &'static str,
    pub tor_private_alpha_live_output_capture_decision: &'static str,
    pub tor_private_alpha_live_output_capture_requires_explicit_opt_in: bool,
    pub tor_private_alpha_live_output_capture_requires_live_process_handle_capture: bool,
    pub tor_private_alpha_live_output_capture_requires_live_spawn_execution_implementation: bool,
    pub tor_private_alpha_live_output_capture_requires_stdout_stderr_capture_scaffold: bool,
    pub tor_private_alpha_live_output_capture_local_tor_binary_must_be_developer_supplied: bool,
    pub tor_private_alpha_live_output_capture_bundled_tor_binary_allowed: bool,
    pub tor_private_alpha_live_output_capture_function_added: bool,
    pub tor_private_alpha_live_output_capture_function_called_by_default: bool,
    pub tor_private_alpha_live_output_capture_function_called_in_ci: bool,
    pub tor_private_alpha_live_output_capture_blocked_without_captured_handle: bool,
    pub tor_private_alpha_live_output_capture_blocked_without_manual_env: bool,
    pub tor_private_alpha_live_output_capture_live_capture_performed_in_ci_or_default: bool,
    pub tor_private_alpha_live_output_capture_stdout_summary_available_in_ci_or_default: bool,
    pub tor_private_alpha_live_output_capture_stderr_summary_available_in_ci_or_default: bool,
    pub tor_private_alpha_live_output_capture_raw_output_exposed: bool,
    pub tor_private_alpha_live_output_capture_private_paths_exposed: bool,
    pub tor_private_alpha_live_output_capture_secrets_exposed: bool,
    pub tor_private_alpha_live_output_capture_sanitized_summary_only: bool,
    pub tor_private_alpha_live_output_capture_bounded_lines: bool,
    pub tor_private_alpha_live_output_capture_bounded_line_length: bool,
    pub tor_private_alpha_live_output_capture_authorizes_readiness: bool,
    pub tor_private_alpha_live_output_capture_authorizes_cef_proxy_apply: bool,
    pub tor_private_alpha_live_output_capture_authorizes_browsing: bool,
    pub tor_private_alpha_live_output_capture_public_release_ready: bool,
    pub tor_private_alpha_live_output_capture_future_branch_recommendation: &'static str,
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
    pub tor_upstream_live_output_capture_prerequisites_met: bool,
    pub tor_private_alpha_live_output_capture_check_command: &'static str,
}

impl TorRuntimePrivateAlphaLiveOutputCaptureDiagnostics {
    pub fn scaffold_defaults() -> Self {
        plan_tor_runtime_private_alpha_live_output_capture()
    }

    pub fn is_live_output_capture_inert_by_default(&self) -> bool {
        self.tor_private_alpha_live_output_capture_enabled
            && !self.tor_private_alpha_live_output_capture_enabled_by_default
            && self.tor_private_alpha_live_output_capture_planner_diagnostics_only
            && self.tor_private_alpha_live_output_capture_requires_explicit_opt_in
            && self.tor_private_alpha_live_output_capture_requires_live_process_handle_capture
            && self
                .tor_private_alpha_live_output_capture_requires_live_spawn_execution_implementation
            && self.tor_private_alpha_live_output_capture_requires_stdout_stderr_capture_scaffold
            && self
                .tor_private_alpha_live_output_capture_local_tor_binary_must_be_developer_supplied
            && !self.tor_private_alpha_live_output_capture_bundled_tor_binary_allowed
            && self.tor_private_alpha_live_output_capture_function_added
            && !self.tor_private_alpha_live_output_capture_function_called_by_default
            && !self.tor_private_alpha_live_output_capture_function_called_in_ci
            && self.tor_private_alpha_live_output_capture_blocked_without_captured_handle
            && self.tor_private_alpha_live_output_capture_blocked_without_manual_env
            && !self.tor_private_alpha_live_output_capture_live_capture_performed_in_ci_or_default
            && !self.tor_private_alpha_live_output_capture_stdout_summary_available_in_ci_or_default
            && !self.tor_private_alpha_live_output_capture_stderr_summary_available_in_ci_or_default
            && !self.tor_private_alpha_live_output_capture_raw_output_exposed
            && !self.tor_private_alpha_live_output_capture_private_paths_exposed
            && !self.tor_private_alpha_live_output_capture_secrets_exposed
            && self.tor_private_alpha_live_output_capture_sanitized_summary_only
            && self.tor_private_alpha_live_output_capture_bounded_lines
            && self.tor_private_alpha_live_output_capture_bounded_line_length
            && !self.tor_private_alpha_live_output_capture_authorizes_readiness
            && !self.tor_private_alpha_live_output_capture_authorizes_cef_proxy_apply
            && !self.tor_private_alpha_live_output_capture_authorizes_browsing
            && !self.tor_private_alpha_live_output_capture_public_release_ready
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
            && self.tor_upstream_live_output_capture_prerequisites_met
    }

    pub fn live_output_capture_blocks_without_handle_and_not_ready_for_browsing(&self) -> bool {
        self.tor_upstream_live_output_capture_prerequisites_met
            && self.tor_private_alpha_live_output_capture_blocked_without_captured_handle
            && !self.tor_private_alpha_live_output_capture_live_capture_performed_in_ci_or_default
            && !self.tor_private_alpha_live_output_capture_authorizes_readiness
            && !self.tor_private_alpha_live_output_capture_authorizes_browsing
            && !self.tor_private_alpha_live_output_capture_authorizes_cef_proxy_apply
            && !self.tor_private_alpha_live_output_capture_public_release_ready
    }
}

pub struct TorRuntimePrivateAlphaLiveOutputCaptureScaffold;

impl TorRuntimePrivateAlphaLiveOutputCaptureScaffold {
    pub fn evaluate_tor_private_alpha_live_output_capture_placeholder(
    ) -> TorRuntimePrivateAlphaLiveOutputCapturePlaceholderResult {
        output_scaffold_only_result(
            TorRuntimePrivateAlphaLiveOutputCaptureState::LiveOutputCaptureScaffoldOnly,
            TorRuntimePrivateAlphaLiveOutputCaptureDecision::LiveOutputCaptureScaffoldOnly,
            TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::FutureLiveCodeRequiresExplicitBranch,
            "tor_private_alpha_live_output_capture_scaffold_only",
            "Private-alpha live output capture planner is diagnostics-only and disabled by default.",
        )
    }

    pub fn evaluate_tor_private_alpha_live_output_capture_handle_required_placeholder(
    ) -> TorRuntimePrivateAlphaLiveOutputCapturePlaceholderResult {
        output_scaffold_only_result(
            TorRuntimePrivateAlphaLiveOutputCaptureState::CapturedHandleRequired,
            TorRuntimePrivateAlphaLiveOutputCaptureDecision::CapturedHandleRequired,
            TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::ManualValidationRequired,
            "tor_private_alpha_live_output_capture_handle_required",
            "Captured process handle is required before live output capture.",
        )
    }

    pub fn evaluate_tor_private_alpha_live_output_capture_ci_inertness_placeholder(
    ) -> TorRuntimePrivateAlphaLiveOutputCapturePlaceholderResult {
        output_scaffold_only_result(
            TorRuntimePrivateAlphaLiveOutputCaptureState::InertInCi,
            TorRuntimePrivateAlphaLiveOutputCaptureDecision::Deny,
            TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::Blocked,
            "tor_private_alpha_live_output_capture_inert_in_ci",
            "Live output capture remains inert in CI and default runtime.",
        )
    }

    pub fn evaluate_tor_private_alpha_live_output_capture_readiness_placeholder(
    ) -> TorRuntimePrivateAlphaLiveOutputCapturePlaceholderResult {
        output_scaffold_only_result(
            TorRuntimePrivateAlphaLiveOutputCaptureState::NotReadyForReadiness,
            TorRuntimePrivateAlphaLiveOutputCaptureDecision::NotReadyForReadiness,
            TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::Blocked,
            "tor_private_alpha_live_output_capture_readiness_denied",
            "Live output capture does not authorize readiness, CEF proxy apply, or browsing.",
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorRuntimePrivateAlphaLiveOutputCapturePlaceholderResult {
    pub state: TorRuntimePrivateAlphaLiveOutputCaptureState,
    pub decision: TorRuntimePrivateAlphaLiveOutputCaptureDecision,
    pub future_branch_recommendation: TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation,
    pub reason_code: &'static str,
    pub user_safe_message: &'static str,
    pub placeholder_only: bool,
    pub capture_function_added: bool,
    pub capture_function_called: bool,
    pub capture_blocked_without_handle: bool,
    pub raw_output_exposed: bool,
    pub authorizes_readiness: bool,
    pub authorizes_browsing: bool,
    pub public_release_ready: bool,
}

fn output_scaffold_only_result(
    state: TorRuntimePrivateAlphaLiveOutputCaptureState,
    decision: TorRuntimePrivateAlphaLiveOutputCaptureDecision,
    future_branch_recommendation: TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation,
    reason_code: &'static str,
    user_safe_message: &'static str,
) -> TorRuntimePrivateAlphaLiveOutputCapturePlaceholderResult {
    TorRuntimePrivateAlphaLiveOutputCapturePlaceholderResult {
        state,
        decision,
        future_branch_recommendation,
        reason_code,
        user_safe_message,
        placeholder_only: true,
        capture_function_added: true,
        capture_function_called: false,
        capture_blocked_without_handle: true,
        raw_output_exposed: false,
        authorizes_readiness: false,
        authorizes_browsing: false,
        public_release_ready: false,
    }
}

fn sanitize_bounded_line(line: &str) -> String {
    let mut sanitized = line.replace("/Users/", "[REDACTED_PATH]/");
    sanitized = sanitized.replace("/home/", "[REDACTED_PATH]/");
    sanitized = sanitized.replace("LTOR_TOR_BINARY=", "[REDACTED_ENV]=");
    sanitized = sanitized.replace("password=", "[REDACTED_SECRET]=");
    sanitized = sanitized.replace("token=", "[REDACTED_SECRET]=");
    if sanitized.len() > DEFAULT_TOR_PRIVATE_ALPHA_LIVE_OUTPUT_CAPTURE_MAX_LINE_LENGTH {
        sanitized.truncate(DEFAULT_TOR_PRIVATE_ALPHA_LIVE_OUTPUT_CAPTURE_MAX_LINE_LENGTH);
        sanitized.push_str("…");
    }
    sanitized
}

fn sanitize_bounded_lines(lines: &[String]) -> Vec<String> {
    lines
        .iter()
        .take(DEFAULT_TOR_PRIVATE_ALPHA_LIVE_OUTPUT_CAPTURE_MAX_LINES)
        .map(|line| sanitize_bounded_line(line))
        .collect()
}

fn build_sanitized_summary(
    stdout_lines: &[String],
    stderr_lines: &[String],
) -> TorRuntimePrivateAlphaLiveOutputCaptureSummary {
    let sanitized_stdout = sanitize_bounded_lines(stdout_lines);
    let sanitized_stderr = sanitize_bounded_lines(stderr_lines);
    TorRuntimePrivateAlphaLiveOutputCaptureSummary {
        stdout_line_count: sanitized_stdout.len(),
        stderr_line_count: sanitized_stderr.len(),
        stdout_summary_available: !sanitized_stdout.is_empty(),
        stderr_summary_available: !sanitized_stderr.is_empty(),
        sanitized_summary_only:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_OUTPUT_CAPTURE_SANITIZED_SUMMARY_ONLY,
        bounded_lines: DEFAULT_TOR_PRIVATE_ALPHA_LIVE_OUTPUT_CAPTURE_BOUNDED_LINES,
        bounded_line_length: DEFAULT_TOR_PRIVATE_ALPHA_LIVE_OUTPUT_CAPTURE_BOUNDED_LINE_LENGTH,
        raw_output_exposed: DEFAULT_TOR_PRIVATE_ALPHA_LIVE_OUTPUT_CAPTURE_RAW_OUTPUT_EXPOSED,
        private_paths_exposed: DEFAULT_TOR_PRIVATE_ALPHA_LIVE_OUTPUT_CAPTURE_PRIVATE_PATHS_EXPOSED,
        secrets_exposed: DEFAULT_TOR_PRIVATE_ALPHA_LIVE_OUTPUT_CAPTURE_SECRETS_EXPOSED,
        sanitized_stdout_lines: sanitized_stdout,
        sanitized_stderr_lines: sanitized_stderr,
    }
}

/// Explicit private-alpha manual live output capture.
///
/// May sanitize bounded manual-harness stdout/stderr lines only after gated live spawn and handle
/// capture succeed. Never called from default runtime, session diagnostics, prototype checks,
/// normal validation scripts, or CI. Compiled out of test builds.
#[cfg(not(test))]
pub fn attempt_private_alpha_live_output_capture(
    request: &PrivateAlphaLiveOutputCaptureRequest,
) -> TorRuntimePrivateAlphaLiveOutputCaptureAttemptResult {
    let diagnostics = plan_tor_runtime_private_alpha_live_output_capture();
    let prerequisites_met = diagnostics.tor_upstream_live_output_capture_prerequisites_met;

    if !request.explicit_opt_in || !tor_runtime_tests_enabled() {
        return TorRuntimePrivateAlphaLiveOutputCaptureAttemptResult::blocked(
            "explicit_opt_in_required",
            "Private-alpha live output capture requires explicit opt-in.",
            true,
            false,
            false,
            false,
        );
    }

    if !request.manual_validation_acknowledged {
        return TorRuntimePrivateAlphaLiveOutputCaptureAttemptResult::blocked(
            "manual_validation_required",
            "Manual validation checkpoint must be acknowledged before live output capture.",
            false,
            true,
            false,
            false,
        );
    }

    if !prerequisites_met {
        return TorRuntimePrivateAlphaLiveOutputCaptureAttemptResult::blocked(
            "prerequisites_not_met",
            "Live output capture prerequisites are not satisfied.",
            false,
            false,
            false,
            false,
        );
    }

    let spawn = &request.spawn_result;
    if spawn.execution_blocked
        || !spawn.execution_allowed
        || !spawn.process_spawned
        || !spawn.process_id_assigned
    {
        return TorRuntimePrivateAlphaLiveOutputCaptureAttemptResult::blocked(
            "live_spawn_required_before_capture",
            "Live spawn execution must succeed before output capture.",
            false,
            false,
            false,
            false,
        );
    }

    let handle = &request.handle_capture_result;
    if handle.capture_blocked || !handle.capture_allowed || !handle.metadata.handle_captured {
        return TorRuntimePrivateAlphaLiveOutputCaptureAttemptResult::blocked(
            "captured_handle_required",
            "Captured process handle is required before live output capture.",
            false,
            false,
            true,
            false,
        );
    }

    let manual_capture = std::env::var(
        ltor_core::DEFAULT_TOR_PRIVATE_ALPHA_LIVE_OUTPUT_CAPTURE_MANUAL_EXECUTE_ENV_VAR,
    )
    .map(|value| value == "1")
    .unwrap_or(false);
    if !manual_capture {
        return TorRuntimePrivateAlphaLiveOutputCaptureAttemptResult::blocked(
            "manual_output_capture_env_var_required",
            "Set the dedicated manual output capture env var to perform private-alpha capture.",
            false,
            false,
            false,
            true,
        );
    }

    let summary =
        build_sanitized_summary(&request.bounded_stdout_lines, &request.bounded_stderr_lines);

    TorRuntimePrivateAlphaLiveOutputCaptureAttemptResult {
        attempted: true,
        capture_allowed: true,
        capture_blocked: false,
        blocked_reason: "manual_private_alpha_output_captured",
        user_safe_message:
            "Private-alpha manual output capture performed for developer validation only.",
        explicit_opt_in_missing: false,
        manual_validation_missing: false,
        captured_handle_missing: false,
        manual_env_missing: false,
        summary,
        bootstrap_progress_parsed: false,
        readiness_derived_from_live_output: false,
        readiness_derived_from_live_process: false,
        binary_executed: spawn.binary_executed,
        process_spawned: spawn.process_spawned,
        process_id_assigned: spawn.process_id_assigned,
        stdout_streamed: false,
        stderr_streamed: false,
        process_output_parsed: false,
        control_port_used: false,
        control_port_queried: false,
        socks_port_probed: false,
        cef_proxy_apply_performed: false,
        external_browsing_unlocked: false,
    }
}

/// Test-build stub — capture body compiled out; always blocked.
#[cfg(test)]
pub fn attempt_private_alpha_live_output_capture(
    request: &PrivateAlphaLiveOutputCaptureRequest,
) -> TorRuntimePrivateAlphaLiveOutputCaptureAttemptResult {
    let _ = request;
    TorRuntimePrivateAlphaLiveOutputCaptureAttemptResult::blocked(
        "capture_disabled_in_test_build",
        "Live output capture is compiled out of test builds.",
        false,
        false,
        true,
        false,
    )
}

fn derive_output_capture_state(
    explicit_opt_in: bool,
    all_met: bool,
) -> TorRuntimePrivateAlphaLiveOutputCaptureState {
    if !all_met {
        return TorRuntimePrivateAlphaLiveOutputCaptureState::OutputCaptureBlockedWithoutHandle;
    }
    if !explicit_opt_in {
        return TorRuntimePrivateAlphaLiveOutputCaptureState::LiveOutputCaptureScaffoldOnly;
    }
    TorRuntimePrivateAlphaLiveOutputCaptureState::ManualPrivateAlphaOnly
}

/// Plans private-alpha live output capture labels without spawning, capturing, or parsing.
pub fn plan_tor_runtime_private_alpha_live_output_capture(
) -> TorRuntimePrivateAlphaLiveOutputCaptureDiagnostics {
    let spawn_impl = plan_tor_runtime_private_alpha_live_spawn_execution_implementation();
    let handle_capture = plan_tor_runtime_private_alpha_live_process_handle_capture();
    let stdout_stderr = plan_tor_runtime_private_alpha_stdout_stderr_capture();

    let spawn_impl_met = spawn_impl.is_live_spawn_execution_implementation_inert_by_default()
        && DEFAULT_TOR_PRIVATE_ALPHA_LIVE_OUTPUT_CAPTURE_REQUIRES_LIVE_SPAWN_EXECUTION_IMPLEMENTATION;
    let handle_capture_met = handle_capture.is_live_process_handle_capture_inert_by_default()
        && DEFAULT_TOR_PRIVATE_ALPHA_LIVE_OUTPUT_CAPTURE_REQUIRES_LIVE_PROCESS_HANDLE_CAPTURE;
    let stdout_stderr_met = stdout_stderr.is_stdout_stderr_capture_inert_by_default()
        && DEFAULT_TOR_PRIVATE_ALPHA_LIVE_OUTPUT_CAPTURE_REQUIRES_STDOUT_STDERR_CAPTURE_SCAFFOLD;

    let all_met = spawn_impl_met && handle_capture_met && stdout_stderr_met;
    let explicit_opt_in = tor_runtime_tests_enabled();
    let state = derive_output_capture_state(explicit_opt_in, all_met);

    TorRuntimePrivateAlphaLiveOutputCaptureDiagnostics {
        tor_private_alpha_live_output_capture_enabled:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_OUTPUT_CAPTURE_ENABLED,
        tor_private_alpha_live_output_capture_enabled_by_default:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_OUTPUT_CAPTURE_ENABLED_BY_DEFAULT,
        tor_private_alpha_live_output_capture_planner_diagnostics_only:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_OUTPUT_CAPTURE_PLANNER_DIAGNOSTICS_ONLY,
        tor_private_alpha_live_output_capture_state: if !explicit_opt_in && all_met {
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_OUTPUT_CAPTURE_STATE
        } else {
            state.as_str()
        },
        tor_private_alpha_live_output_capture_decision:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_OUTPUT_CAPTURE_DECISION,
        tor_private_alpha_live_output_capture_requires_explicit_opt_in:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_OUTPUT_CAPTURE_REQUIRES_EXPLICIT_OPT_IN,
        tor_private_alpha_live_output_capture_requires_live_process_handle_capture:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_OUTPUT_CAPTURE_REQUIRES_LIVE_PROCESS_HANDLE_CAPTURE,
        tor_private_alpha_live_output_capture_requires_live_spawn_execution_implementation:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_OUTPUT_CAPTURE_REQUIRES_LIVE_SPAWN_EXECUTION_IMPLEMENTATION,
        tor_private_alpha_live_output_capture_requires_stdout_stderr_capture_scaffold:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_OUTPUT_CAPTURE_REQUIRES_STDOUT_STDERR_CAPTURE_SCAFFOLD,
        tor_private_alpha_live_output_capture_local_tor_binary_must_be_developer_supplied:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_OUTPUT_CAPTURE_LOCAL_TOR_BINARY_MUST_BE_DEVELOPER_SUPPLIED,
        tor_private_alpha_live_output_capture_bundled_tor_binary_allowed:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_OUTPUT_CAPTURE_BUNDLED_TOR_BINARY_ALLOWED,
        tor_private_alpha_live_output_capture_function_added:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_OUTPUT_CAPTURE_FUNCTION_ADDED,
        tor_private_alpha_live_output_capture_function_called_by_default:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_OUTPUT_CAPTURE_FUNCTION_CALLED_BY_DEFAULT,
        tor_private_alpha_live_output_capture_function_called_in_ci:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_OUTPUT_CAPTURE_FUNCTION_CALLED_IN_CI,
        tor_private_alpha_live_output_capture_blocked_without_captured_handle:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_OUTPUT_CAPTURE_BLOCKED_WITHOUT_CAPTURED_HANDLE,
        tor_private_alpha_live_output_capture_blocked_without_manual_env:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_OUTPUT_CAPTURE_BLOCKED_WITHOUT_MANUAL_ENV,
        tor_private_alpha_live_output_capture_live_capture_performed_in_ci_or_default:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_OUTPUT_CAPTURE_LIVE_CAPTURE_PERFORMED_IN_CI_OR_DEFAULT,
        tor_private_alpha_live_output_capture_stdout_summary_available_in_ci_or_default:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_OUTPUT_CAPTURE_STDOUT_SUMMARY_AVAILABLE_IN_CI_OR_DEFAULT,
        tor_private_alpha_live_output_capture_stderr_summary_available_in_ci_or_default:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_OUTPUT_CAPTURE_STDERR_SUMMARY_AVAILABLE_IN_CI_OR_DEFAULT,
        tor_private_alpha_live_output_capture_raw_output_exposed:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_OUTPUT_CAPTURE_RAW_OUTPUT_EXPOSED,
        tor_private_alpha_live_output_capture_private_paths_exposed:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_OUTPUT_CAPTURE_PRIVATE_PATHS_EXPOSED,
        tor_private_alpha_live_output_capture_secrets_exposed:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_OUTPUT_CAPTURE_SECRETS_EXPOSED,
        tor_private_alpha_live_output_capture_sanitized_summary_only:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_OUTPUT_CAPTURE_SANITIZED_SUMMARY_ONLY,
        tor_private_alpha_live_output_capture_bounded_lines:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_OUTPUT_CAPTURE_BOUNDED_LINES,
        tor_private_alpha_live_output_capture_bounded_line_length:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_OUTPUT_CAPTURE_BOUNDED_LINE_LENGTH,
        tor_private_alpha_live_output_capture_authorizes_readiness:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_OUTPUT_CAPTURE_AUTHORIZES_READINESS,
        tor_private_alpha_live_output_capture_authorizes_cef_proxy_apply:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_OUTPUT_CAPTURE_AUTHORIZES_CEF_PROXY_APPLY,
        tor_private_alpha_live_output_capture_authorizes_browsing:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_OUTPUT_CAPTURE_AUTHORIZES_BROWSING,
        tor_private_alpha_live_output_capture_public_release_ready:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_OUTPUT_CAPTURE_PUBLIC_RELEASE_READY,
        tor_private_alpha_live_output_capture_future_branch_recommendation:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_OUTPUT_CAPTURE_FUTURE_BRANCH_RECOMMENDATION,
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
        tor_upstream_live_output_capture_prerequisites_met: all_met,
        tor_private_alpha_live_output_capture_check_command:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_OUTPUT_CAPTURE_CHECK_COMMAND,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        test_env_lock::ClearedTorRuntimeTestEnv,
        TorRuntimePrivateAlphaLiveProcessHandleCaptureMetadata,
    };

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

    fn blocked_handle_capture_result() -> TorRuntimePrivateAlphaLiveProcessHandleCaptureAttemptResult
    {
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
                eligible_for_future_cleanup: true,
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

    fn successful_handle_capture_result(
    ) -> TorRuntimePrivateAlphaLiveProcessHandleCaptureAttemptResult {
        TorRuntimePrivateAlphaLiveProcessHandleCaptureAttemptResult {
            attempted: true,
            capture_allowed: true,
            capture_blocked: false,
            blocked_reason: "manual_private_alpha_handle_captured",
            user_safe_message: "ok",
            explicit_opt_in_missing: false,
            manual_validation_missing: false,
            live_spawn_missing: false,
            metadata: TorRuntimePrivateAlphaLiveProcessHandleCaptureMetadata {
                capture_available: true,
                handle_captured: true,
                pid_exists: true,
                raw_pid_exposed: false,
                raw_binary_path_exposed: false,
                stdout_handle_attached: false,
                stderr_handle_attached: false,
                eligible_for_future_cleanup: true,
            },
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
    fn live_output_capture_remains_inert_by_default() {
        let _env = ClearedTorRuntimeTestEnv::new();

        let capture = TorRuntimePrivateAlphaLiveOutputCaptureDiagnostics::scaffold_defaults();
        assert!(capture.is_live_output_capture_inert_by_default());
        assert!(capture.live_output_capture_blocks_without_handle_and_not_ready_for_browsing());
        assert!(!capture.tor_private_alpha_live_output_capture_enabled_by_default);
        assert!(capture.tor_private_alpha_live_output_capture_planner_diagnostics_only);
        assert!(capture.tor_private_alpha_live_output_capture_function_added);
        assert!(!capture.tor_private_alpha_live_output_capture_function_called_by_default);
        assert!(!capture.tor_private_alpha_live_output_capture_function_called_in_ci);
        assert!(capture.tor_private_alpha_live_output_capture_blocked_without_captured_handle);
        assert!(capture.tor_private_alpha_live_output_capture_blocked_without_manual_env);
        assert!(
            !capture.tor_private_alpha_live_output_capture_live_capture_performed_in_ci_or_default
        );
        assert!(!capture.tor_private_alpha_live_output_capture_raw_output_exposed);
        assert!(!capture.tor_private_alpha_live_output_capture_private_paths_exposed);
        assert!(!capture.tor_private_alpha_live_output_capture_secrets_exposed);
        assert!(capture.tor_private_alpha_live_output_capture_sanitized_summary_only);
        assert!(!capture.tor_private_alpha_live_output_capture_authorizes_readiness);
        assert!(!capture.tor_private_alpha_live_output_capture_authorizes_browsing);
        assert!(!capture.tor_private_alpha_live_output_capture_authorizes_cef_proxy_apply);
        assert!(!capture.tor_process_stdout_streamed_in_ci_or_default);
        assert!(!capture.tor_process_output_parsed_in_ci_or_default);
        assert_eq!(
            capture.tor_private_alpha_live_output_capture_state,
            "live_output_capture_scaffold_only"
        );
        assert_eq!(
            capture.tor_private_alpha_live_output_capture_check_command,
            "tor-runtime-private-alpha-live-output-capture-check"
        );
    }

    #[test]
    fn attempt_blocked_without_explicit_opt_in() {
        let _env = ClearedTorRuntimeTestEnv::new();
        let request = PrivateAlphaLiveOutputCaptureRequest {
            explicit_opt_in: false,
            manual_validation_acknowledged: false,
            spawn_result: blocked_spawn_result(),
            handle_capture_result: blocked_handle_capture_result(),
            bounded_stdout_lines: vec![],
            bounded_stderr_lines: vec![],
        };
        let result = attempt_private_alpha_live_output_capture(&request);
        assert!(result.capture_blocked);
        assert!(!result.capture_allowed);
        assert!(!result.summary.stdout_summary_available);
        assert_eq!(result.blocked_reason, "capture_disabled_in_test_build");
    }

    #[test]
    fn attempt_blocked_without_captured_handle_even_with_opt_in() {
        let _env = ClearedTorRuntimeTestEnv::new();
        std::env::set_var("LTOR_RUN_TOR_RUNTIME_TESTS", "1");
        let request = PrivateAlphaLiveOutputCaptureRequest {
            explicit_opt_in: true,
            manual_validation_acknowledged: true,
            spawn_result: blocked_spawn_result(),
            handle_capture_result: blocked_handle_capture_result(),
            bounded_stdout_lines: vec![],
            bounded_stderr_lines: vec![],
        };
        let result = attempt_private_alpha_live_output_capture(&request);
        assert!(result.capture_blocked);
        assert!(!result.summary.stdout_summary_available);
        assert_eq!(result.blocked_reason, "capture_disabled_in_test_build");
        std::env::remove_var("LTOR_RUN_TOR_RUNTIME_TESTS");
    }

    #[test]
    fn attempt_never_captures_in_test_build_even_when_handle_captured() {
        let _env = ClearedTorRuntimeTestEnv::new();
        std::env::set_var("LTOR_RUN_TOR_RUNTIME_TESTS", "1");
        std::env::set_var("LTOR_PRIVATE_ALPHA_LIVE_OUTPUT_CAPTURE", "1");
        let request = PrivateAlphaLiveOutputCaptureRequest {
            explicit_opt_in: true,
            manual_validation_acknowledged: true,
            spawn_result: blocked_spawn_result(),
            handle_capture_result: successful_handle_capture_result(),
            bounded_stdout_lines: vec!["Bootstrapped 0%".to_string()],
            bounded_stderr_lines: vec![],
        };
        let result = attempt_private_alpha_live_output_capture(&request);
        assert!(result.capture_blocked);
        assert!(!result.summary.stdout_summary_available);
        assert_eq!(result.blocked_reason, "capture_disabled_in_test_build");
        std::env::remove_var("LTOR_RUN_TOR_RUNTIME_TESTS");
        std::env::remove_var("LTOR_PRIVATE_ALPHA_LIVE_OUTPUT_CAPTURE");
    }

    #[test]
    fn sanitize_bounded_line_redacts_paths_and_truncates() {
        let long = "x".repeat(300);
        let sanitized = sanitize_bounded_line(&format!("/Users/dev/tor {long}"));
        assert!(!sanitized.contains("/Users/"));
        assert!(sanitized.contains("[REDACTED_PATH]"));
        assert!(
            sanitized.len() <= DEFAULT_TOR_PRIVATE_ALPHA_LIVE_OUTPUT_CAPTURE_MAX_LINE_LENGTH + 3
        );
    }
}
