//! Tor runtime private-alpha live bootstrap readiness (planner is diagnostics/check-only).
//!
//! Models the first gated private-alpha bootstrap readiness signal from sanitized bounded live
//! output capture summaries. The planner does not spawn, capture, stream, parse live output,
//! connect, or apply proxy. The explicit readiness function may parse bootstrap progress from
//! sanitized captured lines only after live spawn, handle capture, and output capture succeed.
//! CI, default runtime, prototype checks, and normal validation remain inert.

use ltor_core::{
    DEFAULT_CEF_PROXY_APPLY_PERFORMED, DEFAULT_CLEARNET_FALLBACK_ALLOWED,
    DEFAULT_PROXY_BYPASS_ALLOWED, DEFAULT_TOR_CONTROL_PORT_QUERIED, DEFAULT_TOR_CONTROL_PORT_USED,
    DEFAULT_TOR_DNS_LEAK_TEST_PERFORMED, DEFAULT_TOR_LAUNCH_NETWORK_VALIDATION_PERFORMED,
    DEFAULT_TOR_LAUNCH_UNLOCKS_EXTERNAL_BROWSING,
    DEFAULT_TOR_MANUAL_LAUNCH_DNS_LEAK_WARNING_PRESENT,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_BOOTSTRAP_READINESS_AUTHORIZES_BROWSING,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_BOOTSTRAP_READINESS_AUTHORIZES_CEF_PROXY_APPLY,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_BOOTSTRAP_READINESS_BLOCKED_WITHOUT_LIVE_OUTPUT_CAPTURE,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_BOOTSTRAP_READINESS_BLOCKED_WITHOUT_MANUAL_ENV,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_BOOTSTRAP_READINESS_BUNDLED_TOR_BINARY_ALLOWED,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_BOOTSTRAP_READINESS_CHECK_COMMAND,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_BOOTSTRAP_READINESS_DECISION,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_BOOTSTRAP_READINESS_DIAGNOSTIC_ONLY,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_BOOTSTRAP_READINESS_DOES_NOT_PROVE_ANONYMITY,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_BOOTSTRAP_READINESS_ENABLED,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_BOOTSTRAP_READINESS_ENABLED_BY_DEFAULT,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_BOOTSTRAP_READINESS_FROM_SANITIZED_OUTPUT_ONLY,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_BOOTSTRAP_READINESS_FUNCTION_ADDED,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_BOOTSTRAP_READINESS_FUNCTION_CALLED_BY_DEFAULT,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_BOOTSTRAP_READINESS_FUNCTION_CALLED_IN_CI,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_BOOTSTRAP_READINESS_FUTURE_BRANCH_RECOMMENDATION,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_BOOTSTRAP_READINESS_LOCAL_TOR_BINARY_MUST_BE_DEVELOPER_SUPPLIED,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_BOOTSTRAP_READINESS_PERFORMED_IN_CI_OR_DEFAULT,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_BOOTSTRAP_READINESS_PLANNER_DIAGNOSTICS_ONLY,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_BOOTSTRAP_READINESS_PRIVATE_PATHS_EXPOSED,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_BOOTSTRAP_READINESS_PUBLIC_RELEASE_READY,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_BOOTSTRAP_READINESS_RAW_OUTPUT_EXPOSED,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_BOOTSTRAP_READINESS_REQUIRES_EXPLICIT_OPT_IN,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_BOOTSTRAP_READINESS_REQUIRES_LIVE_OUTPUT_CAPTURE,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_BOOTSTRAP_READINESS_REQUIRES_LIVE_PROCESS_HANDLE_CAPTURE,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_BOOTSTRAP_READINESS_REQUIRES_LIVE_SPAWN_EXECUTION_IMPLEMENTATION,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_BOOTSTRAP_READINESS_SECRETS_EXPOSED,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_BOOTSTRAP_READINESS_STATE, DEFAULT_TOR_SOCKS_PORT_PROBED,
};

use crate::{
    plan_tor_runtime_private_alpha_live_output_capture,
    plan_tor_runtime_private_alpha_live_process_handle_capture,
    plan_tor_runtime_private_alpha_live_spawn_execution_implementation, tor_runtime_tests_enabled,
    TorRuntimePrivateAlphaLiveOutputCaptureAttemptResult,
    TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorRuntimePrivateAlphaLiveBootstrapReadinessState {
    LiveBootstrapReadinessScaffoldOnly,
    ExplicitOptInRequired,
    LiveOutputCaptureRequired,
    ManualPrivateAlphaOnly,
    ReadinessBlockedWithoutSanitizedOutput,
    DiagnosticReadinessOnly,
    NotReadyForCefProxyApply,
    NotReadyForBrowsing,
    InertInCi,
    Unknown,
}

impl TorRuntimePrivateAlphaLiveBootstrapReadinessState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::LiveBootstrapReadinessScaffoldOnly => "live_bootstrap_readiness_scaffold_only",
            Self::ExplicitOptInRequired => "explicit_opt_in_required",
            Self::LiveOutputCaptureRequired => "live_output_capture_required",
            Self::ManualPrivateAlphaOnly => "manual_private_alpha_only",
            Self::ReadinessBlockedWithoutSanitizedOutput => {
                "readiness_blocked_without_sanitized_output"
            }
            Self::DiagnosticReadinessOnly => "diagnostic_readiness_only",
            Self::NotReadyForCefProxyApply => "not_ready_for_cef_proxy_apply",
            Self::NotReadyForBrowsing => "not_ready_for_browsing",
            Self::InertInCi => "inert_in_ci",
            Self::Unknown => "unknown",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorRuntimePrivateAlphaLiveBootstrapReadinessDecision {
    Deny,
    Block,
    LiveBootstrapReadinessScaffoldOnly,
    ExplicitOptInRequired,
    LiveOutputCaptureRequired,
    ManualPrivateAlphaOnly,
    DiagnosticReadinessOnly,
    NotReadyForBrowsing,
}

impl TorRuntimePrivateAlphaLiveBootstrapReadinessDecision {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Deny => "deny",
            Self::Block => "block",
            Self::LiveBootstrapReadinessScaffoldOnly => "live_bootstrap_readiness_scaffold_only",
            Self::ExplicitOptInRequired => "explicit_opt_in_required",
            Self::LiveOutputCaptureRequired => "live_output_capture_required",
            Self::ManualPrivateAlphaOnly => "manual_private_alpha_only",
            Self::DiagnosticReadinessOnly => "diagnostic_readiness_only",
            Self::NotReadyForBrowsing => "not_ready_for_browsing",
        }
    }
}

/// Diagnostic bootstrap readiness signal — private-alpha only; does not prove anonymity.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TorRuntimePrivateAlphaLiveBootstrapReadinessSignal {
    pub diagnostic_readiness_only: bool,
    pub bootstrap_progress_percent: Option<u8>,
    pub bootstrap_complete: bool,
    pub parsed_from_sanitized_output_only: bool,
    pub raw_output_exposed: bool,
    pub private_paths_exposed: bool,
    pub secrets_exposed: bool,
    pub authorizes_cef_proxy_apply: bool,
    pub authorizes_browsing: bool,
    pub does_not_prove_anonymity: bool,
}

/// Request for explicit private-alpha manual live bootstrap readiness.
#[derive(Debug, Clone)]
pub struct PrivateAlphaLiveBootstrapReadinessRequest {
    pub explicit_opt_in: bool,
    pub manual_validation_acknowledged: bool,
    pub output_capture_result: TorRuntimePrivateAlphaLiveOutputCaptureAttemptResult,
}

/// Result of an explicit live bootstrap readiness attempt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorRuntimePrivateAlphaLiveBootstrapReadinessAttemptResult {
    pub attempted: bool,
    pub readiness_allowed: bool,
    pub readiness_blocked: bool,
    pub blocked_reason: &'static str,
    pub user_safe_message: &'static str,
    pub explicit_opt_in_missing: bool,
    pub manual_validation_missing: bool,
    pub live_output_capture_missing: bool,
    pub manual_env_missing: bool,
    pub signal: TorRuntimePrivateAlphaLiveBootstrapReadinessSignal,
    pub bootstrap_progress_parsed_from_live_output: bool,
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

impl TorRuntimePrivateAlphaLiveBootstrapReadinessAttemptResult {
    fn blocked(
        blocked_reason: &'static str,
        user_safe_message: &'static str,
        explicit_opt_in_missing: bool,
        manual_validation_missing: bool,
        live_output_capture_missing: bool,
        manual_env_missing: bool,
    ) -> Self {
        Self {
            attempted: true,
            readiness_allowed: false,
            readiness_blocked: true,
            blocked_reason,
            user_safe_message,
            explicit_opt_in_missing,
            manual_validation_missing,
            live_output_capture_missing,
            manual_env_missing,
            signal: TorRuntimePrivateAlphaLiveBootstrapReadinessSignal::default(),
            bootstrap_progress_parsed_from_live_output: false,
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
pub struct TorRuntimePrivateAlphaLiveBootstrapReadinessDiagnostics {
    pub tor_private_alpha_live_bootstrap_readiness_enabled: bool,
    pub tor_private_alpha_live_bootstrap_readiness_enabled_by_default: bool,
    pub tor_private_alpha_live_bootstrap_readiness_planner_diagnostics_only: bool,
    pub tor_private_alpha_live_bootstrap_readiness_state: &'static str,
    pub tor_private_alpha_live_bootstrap_readiness_decision: &'static str,
    pub tor_private_alpha_live_bootstrap_readiness_requires_explicit_opt_in: bool,
    pub tor_private_alpha_live_bootstrap_readiness_requires_live_output_capture: bool,
    pub tor_private_alpha_live_bootstrap_readiness_requires_live_process_handle_capture: bool,
    pub tor_private_alpha_live_bootstrap_readiness_requires_live_spawn_execution_implementation:
        bool,
    pub tor_private_alpha_live_bootstrap_readiness_local_tor_binary_must_be_developer_supplied:
        bool,
    pub tor_private_alpha_live_bootstrap_readiness_bundled_tor_binary_allowed: bool,
    pub tor_private_alpha_live_bootstrap_readiness_function_added: bool,
    pub tor_private_alpha_live_bootstrap_readiness_function_called_by_default: bool,
    pub tor_private_alpha_live_bootstrap_readiness_function_called_in_ci: bool,
    pub tor_private_alpha_live_bootstrap_readiness_blocked_without_live_output_capture: bool,
    pub tor_private_alpha_live_bootstrap_readiness_blocked_without_manual_env: bool,
    pub tor_private_alpha_live_bootstrap_readiness_performed_in_ci_or_default: bool,
    pub tor_private_alpha_live_bootstrap_readiness_from_sanitized_output_only: bool,
    pub tor_private_alpha_live_bootstrap_readiness_raw_output_exposed: bool,
    pub tor_private_alpha_live_bootstrap_readiness_private_paths_exposed: bool,
    pub tor_private_alpha_live_bootstrap_readiness_secrets_exposed: bool,
    pub tor_private_alpha_live_bootstrap_readiness_authorizes_cef_proxy_apply: bool,
    pub tor_private_alpha_live_bootstrap_readiness_authorizes_browsing: bool,
    pub tor_private_alpha_live_bootstrap_readiness_public_release_ready: bool,
    pub tor_private_alpha_live_bootstrap_readiness_future_branch_recommendation: &'static str,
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
    pub tor_upstream_live_bootstrap_readiness_prerequisites_met: bool,
    pub tor_private_alpha_live_bootstrap_readiness_check_command: &'static str,
}

impl TorRuntimePrivateAlphaLiveBootstrapReadinessDiagnostics {
    pub fn scaffold_defaults() -> Self {
        plan_tor_runtime_private_alpha_live_bootstrap_readiness()
    }

    pub fn is_live_bootstrap_readiness_inert_by_default(&self) -> bool {
        self.tor_private_alpha_live_bootstrap_readiness_enabled
            && !self.tor_private_alpha_live_bootstrap_readiness_enabled_by_default
            && self.tor_private_alpha_live_bootstrap_readiness_planner_diagnostics_only
            && self.tor_private_alpha_live_bootstrap_readiness_requires_explicit_opt_in
            && self.tor_private_alpha_live_bootstrap_readiness_requires_live_output_capture
            && self.tor_private_alpha_live_bootstrap_readiness_requires_live_process_handle_capture
            && self
                .tor_private_alpha_live_bootstrap_readiness_requires_live_spawn_execution_implementation
            && self
                .tor_private_alpha_live_bootstrap_readiness_local_tor_binary_must_be_developer_supplied
            && !self.tor_private_alpha_live_bootstrap_readiness_bundled_tor_binary_allowed
            && self.tor_private_alpha_live_bootstrap_readiness_function_added
            && !self.tor_private_alpha_live_bootstrap_readiness_function_called_by_default
            && !self.tor_private_alpha_live_bootstrap_readiness_function_called_in_ci
            && self.tor_private_alpha_live_bootstrap_readiness_blocked_without_live_output_capture
            && self.tor_private_alpha_live_bootstrap_readiness_blocked_without_manual_env
            && !self.tor_private_alpha_live_bootstrap_readiness_performed_in_ci_or_default
            && self.tor_private_alpha_live_bootstrap_readiness_from_sanitized_output_only
            && !self.tor_private_alpha_live_bootstrap_readiness_raw_output_exposed
            && !self.tor_private_alpha_live_bootstrap_readiness_private_paths_exposed
            && !self.tor_private_alpha_live_bootstrap_readiness_secrets_exposed
            && !self.tor_private_alpha_live_bootstrap_readiness_authorizes_cef_proxy_apply
            && !self.tor_private_alpha_live_bootstrap_readiness_authorizes_browsing
            && !self.tor_private_alpha_live_bootstrap_readiness_public_release_ready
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
            && self.tor_upstream_live_bootstrap_readiness_prerequisites_met
    }

    pub fn live_bootstrap_readiness_blocks_without_output_and_not_ready_for_browsing(
        &self,
    ) -> bool {
        self.tor_upstream_live_bootstrap_readiness_prerequisites_met
            && self.tor_private_alpha_live_bootstrap_readiness_blocked_without_live_output_capture
            && !self.tor_private_alpha_live_bootstrap_readiness_performed_in_ci_or_default
            && !self.tor_private_alpha_live_bootstrap_readiness_authorizes_cef_proxy_apply
            && !self.tor_private_alpha_live_bootstrap_readiness_authorizes_browsing
            && !self.tor_private_alpha_live_bootstrap_readiness_public_release_ready
    }
}

pub struct TorRuntimePrivateAlphaLiveBootstrapReadinessScaffold;

impl TorRuntimePrivateAlphaLiveBootstrapReadinessScaffold {
    pub fn evaluate_tor_private_alpha_live_bootstrap_readiness_placeholder(
    ) -> TorRuntimePrivateAlphaLiveBootstrapReadinessPlaceholderResult {
        readiness_scaffold_only_result(
            TorRuntimePrivateAlphaLiveBootstrapReadinessState::LiveBootstrapReadinessScaffoldOnly,
            TorRuntimePrivateAlphaLiveBootstrapReadinessDecision::LiveBootstrapReadinessScaffoldOnly,
            TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::FutureLiveCodeRequiresExplicitBranch,
            "tor_private_alpha_live_bootstrap_readiness_scaffold_only",
            "Private-alpha live bootstrap readiness planner is diagnostics-only and disabled by default.",
        )
    }

    pub fn evaluate_tor_private_alpha_live_bootstrap_readiness_output_required_placeholder(
    ) -> TorRuntimePrivateAlphaLiveBootstrapReadinessPlaceholderResult {
        readiness_scaffold_only_result(
            TorRuntimePrivateAlphaLiveBootstrapReadinessState::LiveOutputCaptureRequired,
            TorRuntimePrivateAlphaLiveBootstrapReadinessDecision::LiveOutputCaptureRequired,
            TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::ManualValidationRequired,
            "tor_private_alpha_live_bootstrap_readiness_output_required",
            "Live output capture must succeed before bootstrap readiness.",
        )
    }

    pub fn evaluate_tor_private_alpha_live_bootstrap_readiness_ci_inertness_placeholder(
    ) -> TorRuntimePrivateAlphaLiveBootstrapReadinessPlaceholderResult {
        readiness_scaffold_only_result(
            TorRuntimePrivateAlphaLiveBootstrapReadinessState::InertInCi,
            TorRuntimePrivateAlphaLiveBootstrapReadinessDecision::Deny,
            TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::Blocked,
            "tor_private_alpha_live_bootstrap_readiness_inert_in_ci",
            "Live bootstrap readiness remains inert in CI and default runtime.",
        )
    }

    pub fn evaluate_tor_private_alpha_live_bootstrap_readiness_unlock_placeholder(
    ) -> TorRuntimePrivateAlphaLiveBootstrapReadinessPlaceholderResult {
        readiness_scaffold_only_result(
            TorRuntimePrivateAlphaLiveBootstrapReadinessState::NotReadyForBrowsing,
            TorRuntimePrivateAlphaLiveBootstrapReadinessDecision::Deny,
            TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::Blocked,
            "tor_private_alpha_live_bootstrap_readiness_unlock_denied",
            "Live bootstrap readiness does not authorize CEF proxy apply or browsing.",
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorRuntimePrivateAlphaLiveBootstrapReadinessPlaceholderResult {
    pub state: TorRuntimePrivateAlphaLiveBootstrapReadinessState,
    pub decision: TorRuntimePrivateAlphaLiveBootstrapReadinessDecision,
    pub future_branch_recommendation: TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation,
    pub reason_code: &'static str,
    pub user_safe_message: &'static str,
    pub placeholder_only: bool,
    pub readiness_function_added: bool,
    pub readiness_function_called: bool,
    pub readiness_blocked_without_output: bool,
    pub raw_output_exposed: bool,
    pub authorizes_browsing: bool,
    pub authorizes_cef_proxy_apply: bool,
    pub public_release_ready: bool,
}

fn readiness_scaffold_only_result(
    state: TorRuntimePrivateAlphaLiveBootstrapReadinessState,
    decision: TorRuntimePrivateAlphaLiveBootstrapReadinessDecision,
    future_branch_recommendation: TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation,
    reason_code: &'static str,
    user_safe_message: &'static str,
) -> TorRuntimePrivateAlphaLiveBootstrapReadinessPlaceholderResult {
    TorRuntimePrivateAlphaLiveBootstrapReadinessPlaceholderResult {
        state,
        decision,
        future_branch_recommendation,
        reason_code,
        user_safe_message,
        placeholder_only: true,
        readiness_function_added: true,
        readiness_function_called: false,
        readiness_blocked_without_output: true,
        raw_output_exposed: false,
        authorizes_browsing: false,
        authorizes_cef_proxy_apply: false,
        public_release_ready: false,
    }
}

fn line_contains_sensitive_content(line: &str) -> bool {
    let lower = line.to_ascii_lowercase();
    lower.contains("/users/")
        || lower.contains("/home/")
        || lower.contains('~')
        || lower.contains("token")
        || lower.contains("secret")
        || lower.contains("password")
        || lower.contains("apikey")
        || lower.contains("api_key")
        || lower.contains("private_key")
        || lower.contains("bearer ")
}

/// Parses bootstrap progress from a single sanitized captured line only.
///
/// Accepts `Bootstrapped N%` where N is 0–100. Rejects malformed lines and sensitive content.
/// Only used inside the explicit manual readiness function — never from planner/CI.
pub fn parse_sanitized_live_bootstrap_progress_line(line: &str) -> Option<u8> {
    let trimmed = line.trim();
    if trimmed.is_empty() || line_contains_sensitive_content(trimmed) {
        return None;
    }

    let bootstrapped = trimmed.strip_prefix("Bootstrapped")?.trim();
    let percent_part = bootstrapped.split('%').next()?.trim();
    if percent_part.is_empty() || !percent_part.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let progress: u16 = percent_part.parse().ok()?;
    if progress > 100 {
        return None;
    }
    Some(progress as u8)
}

fn highest_bootstrap_progress_from_sanitized_lines(lines: &[String]) -> Option<u8> {
    lines
        .iter()
        .filter_map(|line| parse_sanitized_live_bootstrap_progress_line(line))
        .max()
}

fn build_diagnostic_readiness_signal(
    progress: Option<u8>,
) -> TorRuntimePrivateAlphaLiveBootstrapReadinessSignal {
    let bootstrap_complete = progress == Some(100);
    TorRuntimePrivateAlphaLiveBootstrapReadinessSignal {
        diagnostic_readiness_only:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_BOOTSTRAP_READINESS_DIAGNOSTIC_ONLY,
        bootstrap_progress_percent: progress,
        bootstrap_complete,
        parsed_from_sanitized_output_only:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_BOOTSTRAP_READINESS_FROM_SANITIZED_OUTPUT_ONLY,
        raw_output_exposed: DEFAULT_TOR_PRIVATE_ALPHA_LIVE_BOOTSTRAP_READINESS_RAW_OUTPUT_EXPOSED,
        private_paths_exposed:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_BOOTSTRAP_READINESS_PRIVATE_PATHS_EXPOSED,
        secrets_exposed: DEFAULT_TOR_PRIVATE_ALPHA_LIVE_BOOTSTRAP_READINESS_SECRETS_EXPOSED,
        authorizes_cef_proxy_apply:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_BOOTSTRAP_READINESS_AUTHORIZES_CEF_PROXY_APPLY,
        authorizes_browsing: DEFAULT_TOR_PRIVATE_ALPHA_LIVE_BOOTSTRAP_READINESS_AUTHORIZES_BROWSING,
        does_not_prove_anonymity:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_BOOTSTRAP_READINESS_DOES_NOT_PROVE_ANONYMITY,
    }
}

/// Explicit private-alpha manual live bootstrap readiness.
///
/// May parse bootstrap progress from sanitized output capture summaries only. Never called from
/// default runtime, session diagnostics, prototype checks, normal validation scripts, or CI.
/// Compiled out of test builds.
#[cfg(not(test))]
pub fn attempt_private_alpha_live_bootstrap_readiness(
    request: &PrivateAlphaLiveBootstrapReadinessRequest,
) -> TorRuntimePrivateAlphaLiveBootstrapReadinessAttemptResult {
    let diagnostics = plan_tor_runtime_private_alpha_live_bootstrap_readiness();
    let prerequisites_met = diagnostics.tor_upstream_live_bootstrap_readiness_prerequisites_met;

    if !request.explicit_opt_in || !tor_runtime_tests_enabled() {
        return TorRuntimePrivateAlphaLiveBootstrapReadinessAttemptResult::blocked(
            "explicit_opt_in_required",
            "Private-alpha live bootstrap readiness requires explicit opt-in.",
            true,
            false,
            false,
            false,
        );
    }

    if !request.manual_validation_acknowledged {
        return TorRuntimePrivateAlphaLiveBootstrapReadinessAttemptResult::blocked(
            "manual_validation_required",
            "Manual validation checkpoint must be acknowledged before bootstrap readiness.",
            false,
            true,
            false,
            false,
        );
    }

    if !prerequisites_met {
        return TorRuntimePrivateAlphaLiveBootstrapReadinessAttemptResult::blocked(
            "prerequisites_not_met",
            "Live bootstrap readiness prerequisites are not satisfied.",
            false,
            false,
            false,
            false,
        );
    }

    let capture = &request.output_capture_result;
    if capture.capture_blocked
        || !capture.capture_allowed
        || !capture.summary.sanitized_summary_only
        || (!capture.summary.stdout_summary_available && !capture.summary.stderr_summary_available)
    {
        return TorRuntimePrivateAlphaLiveBootstrapReadinessAttemptResult::blocked(
            "live_output_capture_required",
            "Sanitized live output capture must succeed before bootstrap readiness.",
            false,
            false,
            true,
            false,
        );
    }

    let manual_readiness = std::env::var(
        ltor_core::DEFAULT_TOR_PRIVATE_ALPHA_LIVE_BOOTSTRAP_READINESS_MANUAL_EXECUTE_ENV_VAR,
    )
    .map(|value| value == "1")
    .unwrap_or(false);
    if !manual_readiness {
        return TorRuntimePrivateAlphaLiveBootstrapReadinessAttemptResult::blocked(
            "manual_bootstrap_readiness_env_var_required",
            "Set the dedicated manual bootstrap readiness env var to perform private-alpha readiness.",
            false,
            false,
            false,
            true,
        );
    }

    let mut sanitized_lines = capture.summary.sanitized_stdout_lines.clone();
    sanitized_lines.extend(capture.summary.sanitized_stderr_lines.clone());
    let progress = highest_bootstrap_progress_from_sanitized_lines(&sanitized_lines);

    if progress.is_none() {
        return TorRuntimePrivateAlphaLiveBootstrapReadinessAttemptResult::blocked(
            "readiness_blocked_without_sanitized_output",
            "No valid bootstrap progress signal found in sanitized captured output.",
            false,
            false,
            false,
            false,
        );
    }

    let signal = build_diagnostic_readiness_signal(progress);
    let bootstrap_complete = signal.bootstrap_complete;
    let progress_parsed = progress.is_some();
    let readiness_from_output = bootstrap_complete;

    TorRuntimePrivateAlphaLiveBootstrapReadinessAttemptResult {
        attempted: true,
        readiness_allowed: bootstrap_complete,
        readiness_blocked: !bootstrap_complete,
        blocked_reason: if bootstrap_complete {
            "manual_private_alpha_diagnostic_readiness"
        } else {
            "bootstrap_not_complete"
        },
        user_safe_message: if bootstrap_complete {
            "Private-alpha diagnostic bootstrap readiness observed from sanitized output only."
        } else {
            "Bootstrap progress below 100%; diagnostic readiness not satisfied."
        },
        explicit_opt_in_missing: false,
        manual_validation_missing: false,
        live_output_capture_missing: false,
        manual_env_missing: false,
        signal,
        bootstrap_progress_parsed_from_live_output: progress_parsed,
        readiness_derived_from_live_output: readiness_from_output,
        readiness_derived_from_live_process: false,
        binary_executed: capture.binary_executed,
        process_spawned: capture.process_spawned,
        process_id_assigned: capture.process_id_assigned,
        stdout_streamed: false,
        stderr_streamed: false,
        process_output_parsed: progress_parsed,
        control_port_used: false,
        control_port_queried: false,
        socks_port_probed: false,
        cef_proxy_apply_performed: false,
        external_browsing_unlocked: false,
    }
}

/// Test-build stub — readiness body compiled out; always blocked.
#[cfg(test)]
pub fn attempt_private_alpha_live_bootstrap_readiness(
    request: &PrivateAlphaLiveBootstrapReadinessRequest,
) -> TorRuntimePrivateAlphaLiveBootstrapReadinessAttemptResult {
    let _ = request;
    TorRuntimePrivateAlphaLiveBootstrapReadinessAttemptResult::blocked(
        "readiness_disabled_in_test_build",
        "Live bootstrap readiness is compiled out of test builds.",
        false,
        false,
        true,
        false,
    )
}

fn derive_readiness_state(
    explicit_opt_in: bool,
    all_met: bool,
) -> TorRuntimePrivateAlphaLiveBootstrapReadinessState {
    if !all_met {
        return TorRuntimePrivateAlphaLiveBootstrapReadinessState::ReadinessBlockedWithoutSanitizedOutput;
    }
    if !explicit_opt_in {
        return TorRuntimePrivateAlphaLiveBootstrapReadinessState::LiveBootstrapReadinessScaffoldOnly;
    }
    TorRuntimePrivateAlphaLiveBootstrapReadinessState::ManualPrivateAlphaOnly
}

/// Plans private-alpha live bootstrap readiness labels without parsing live output.
pub fn plan_tor_runtime_private_alpha_live_bootstrap_readiness(
) -> TorRuntimePrivateAlphaLiveBootstrapReadinessDiagnostics {
    let spawn_impl = plan_tor_runtime_private_alpha_live_spawn_execution_implementation();
    let handle_capture = plan_tor_runtime_private_alpha_live_process_handle_capture();
    let output_capture = plan_tor_runtime_private_alpha_live_output_capture();

    let spawn_impl_met = spawn_impl.is_live_spawn_execution_implementation_inert_by_default()
        && DEFAULT_TOR_PRIVATE_ALPHA_LIVE_BOOTSTRAP_READINESS_REQUIRES_LIVE_SPAWN_EXECUTION_IMPLEMENTATION;
    let handle_capture_met = handle_capture.is_live_process_handle_capture_inert_by_default()
        && DEFAULT_TOR_PRIVATE_ALPHA_LIVE_BOOTSTRAP_READINESS_REQUIRES_LIVE_PROCESS_HANDLE_CAPTURE;
    let output_capture_met = output_capture.is_live_output_capture_inert_by_default()
        && DEFAULT_TOR_PRIVATE_ALPHA_LIVE_BOOTSTRAP_READINESS_REQUIRES_LIVE_OUTPUT_CAPTURE;

    let all_met = spawn_impl_met && handle_capture_met && output_capture_met;
    let explicit_opt_in = tor_runtime_tests_enabled();
    let state = derive_readiness_state(explicit_opt_in, all_met);

    TorRuntimePrivateAlphaLiveBootstrapReadinessDiagnostics {
        tor_private_alpha_live_bootstrap_readiness_enabled:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_BOOTSTRAP_READINESS_ENABLED,
        tor_private_alpha_live_bootstrap_readiness_enabled_by_default:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_BOOTSTRAP_READINESS_ENABLED_BY_DEFAULT,
        tor_private_alpha_live_bootstrap_readiness_planner_diagnostics_only:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_BOOTSTRAP_READINESS_PLANNER_DIAGNOSTICS_ONLY,
        tor_private_alpha_live_bootstrap_readiness_state: if !explicit_opt_in && all_met {
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_BOOTSTRAP_READINESS_STATE
        } else {
            state.as_str()
        },
        tor_private_alpha_live_bootstrap_readiness_decision:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_BOOTSTRAP_READINESS_DECISION,
        tor_private_alpha_live_bootstrap_readiness_requires_explicit_opt_in:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_BOOTSTRAP_READINESS_REQUIRES_EXPLICIT_OPT_IN,
        tor_private_alpha_live_bootstrap_readiness_requires_live_output_capture:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_BOOTSTRAP_READINESS_REQUIRES_LIVE_OUTPUT_CAPTURE,
        tor_private_alpha_live_bootstrap_readiness_requires_live_process_handle_capture:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_BOOTSTRAP_READINESS_REQUIRES_LIVE_PROCESS_HANDLE_CAPTURE,
        tor_private_alpha_live_bootstrap_readiness_requires_live_spawn_execution_implementation:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_BOOTSTRAP_READINESS_REQUIRES_LIVE_SPAWN_EXECUTION_IMPLEMENTATION,
        tor_private_alpha_live_bootstrap_readiness_local_tor_binary_must_be_developer_supplied:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_BOOTSTRAP_READINESS_LOCAL_TOR_BINARY_MUST_BE_DEVELOPER_SUPPLIED,
        tor_private_alpha_live_bootstrap_readiness_bundled_tor_binary_allowed:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_BOOTSTRAP_READINESS_BUNDLED_TOR_BINARY_ALLOWED,
        tor_private_alpha_live_bootstrap_readiness_function_added:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_BOOTSTRAP_READINESS_FUNCTION_ADDED,
        tor_private_alpha_live_bootstrap_readiness_function_called_by_default:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_BOOTSTRAP_READINESS_FUNCTION_CALLED_BY_DEFAULT,
        tor_private_alpha_live_bootstrap_readiness_function_called_in_ci:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_BOOTSTRAP_READINESS_FUNCTION_CALLED_IN_CI,
        tor_private_alpha_live_bootstrap_readiness_blocked_without_live_output_capture:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_BOOTSTRAP_READINESS_BLOCKED_WITHOUT_LIVE_OUTPUT_CAPTURE,
        tor_private_alpha_live_bootstrap_readiness_blocked_without_manual_env:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_BOOTSTRAP_READINESS_BLOCKED_WITHOUT_MANUAL_ENV,
        tor_private_alpha_live_bootstrap_readiness_performed_in_ci_or_default:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_BOOTSTRAP_READINESS_PERFORMED_IN_CI_OR_DEFAULT,
        tor_private_alpha_live_bootstrap_readiness_from_sanitized_output_only:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_BOOTSTRAP_READINESS_FROM_SANITIZED_OUTPUT_ONLY,
        tor_private_alpha_live_bootstrap_readiness_raw_output_exposed:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_BOOTSTRAP_READINESS_RAW_OUTPUT_EXPOSED,
        tor_private_alpha_live_bootstrap_readiness_private_paths_exposed:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_BOOTSTRAP_READINESS_PRIVATE_PATHS_EXPOSED,
        tor_private_alpha_live_bootstrap_readiness_secrets_exposed:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_BOOTSTRAP_READINESS_SECRETS_EXPOSED,
        tor_private_alpha_live_bootstrap_readiness_authorizes_cef_proxy_apply:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_BOOTSTRAP_READINESS_AUTHORIZES_CEF_PROXY_APPLY,
        tor_private_alpha_live_bootstrap_readiness_authorizes_browsing:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_BOOTSTRAP_READINESS_AUTHORIZES_BROWSING,
        tor_private_alpha_live_bootstrap_readiness_public_release_ready:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_BOOTSTRAP_READINESS_PUBLIC_RELEASE_READY,
        tor_private_alpha_live_bootstrap_readiness_future_branch_recommendation:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_BOOTSTRAP_READINESS_FUTURE_BRANCH_RECOMMENDATION,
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
        tor_upstream_live_bootstrap_readiness_prerequisites_met: all_met,
        tor_private_alpha_live_bootstrap_readiness_check_command:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_BOOTSTRAP_READINESS_CHECK_COMMAND,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        test_env_lock::ClearedTorRuntimeTestEnv, TorRuntimePrivateAlphaLiveOutputCaptureSummary,
    };

    fn blocked_output_capture_result() -> TorRuntimePrivateAlphaLiveOutputCaptureAttemptResult {
        TorRuntimePrivateAlphaLiveOutputCaptureAttemptResult {
            attempted: true,
            capture_allowed: false,
            capture_blocked: true,
            blocked_reason: "capture_disabled_in_test_build",
            user_safe_message: "blocked",
            explicit_opt_in_missing: false,
            manual_validation_missing: false,
            captured_handle_missing: true,
            manual_env_missing: false,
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

    fn successful_output_capture_with_bootstrap(
    ) -> TorRuntimePrivateAlphaLiveOutputCaptureAttemptResult {
        TorRuntimePrivateAlphaLiveOutputCaptureAttemptResult {
            attempted: true,
            capture_allowed: true,
            capture_blocked: false,
            blocked_reason: "manual_private_alpha_output_captured",
            user_safe_message: "ok",
            explicit_opt_in_missing: false,
            manual_validation_missing: false,
            captured_handle_missing: false,
            manual_env_missing: false,
            summary: TorRuntimePrivateAlphaLiveOutputCaptureSummary {
                stdout_line_count: 1,
                stderr_line_count: 0,
                stdout_summary_available: true,
                stderr_summary_available: false,
                sanitized_summary_only: true,
                bounded_lines: true,
                bounded_line_length: true,
                raw_output_exposed: false,
                private_paths_exposed: false,
                secrets_exposed: false,
                sanitized_stdout_lines: vec!["Bootstrapped 100%".to_string()],
                sanitized_stderr_lines: vec![],
            },
            bootstrap_progress_parsed: false,
            readiness_derived_from_live_output: false,
            readiness_derived_from_live_process: false,
            binary_executed: true,
            process_spawned: true,
            process_id_assigned: true,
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

    #[test]
    fn live_bootstrap_readiness_remains_inert_by_default() {
        let _env = ClearedTorRuntimeTestEnv::new();

        let readiness =
            TorRuntimePrivateAlphaLiveBootstrapReadinessDiagnostics::scaffold_defaults();
        assert!(readiness.is_live_bootstrap_readiness_inert_by_default());
        assert!(
            readiness.live_bootstrap_readiness_blocks_without_output_and_not_ready_for_browsing()
        );
        assert!(!readiness.tor_private_alpha_live_bootstrap_readiness_enabled_by_default);
        assert!(readiness.tor_private_alpha_live_bootstrap_readiness_planner_diagnostics_only);
        assert!(readiness.tor_private_alpha_live_bootstrap_readiness_function_added);
        assert!(!readiness.tor_private_alpha_live_bootstrap_readiness_function_called_by_default);
        assert!(!readiness.tor_private_alpha_live_bootstrap_readiness_function_called_in_ci);
        assert!(
            readiness
                .tor_private_alpha_live_bootstrap_readiness_blocked_without_live_output_capture
        );
        assert!(readiness.tor_private_alpha_live_bootstrap_readiness_blocked_without_manual_env);
        assert!(!readiness.tor_private_alpha_live_bootstrap_readiness_performed_in_ci_or_default);
        assert!(readiness.tor_private_alpha_live_bootstrap_readiness_from_sanitized_output_only);
        assert!(!readiness.tor_private_alpha_live_bootstrap_readiness_raw_output_exposed);
        assert!(!readiness.tor_private_alpha_live_bootstrap_readiness_authorizes_cef_proxy_apply);
        assert!(!readiness.tor_private_alpha_live_bootstrap_readiness_authorizes_browsing);
        assert!(!readiness.tor_bootstrap_progress_parsed_from_live_output_in_ci_or_default);
        assert!(!readiness.tor_readiness_derived_from_live_output_in_ci_or_default);
        assert_eq!(
            readiness.tor_private_alpha_live_bootstrap_readiness_state,
            "live_bootstrap_readiness_scaffold_only"
        );
        assert_eq!(
            readiness.tor_private_alpha_live_bootstrap_readiness_check_command,
            "tor-runtime-private-alpha-live-bootstrap-readiness-check"
        );
    }

    #[test]
    fn attempt_blocked_without_explicit_opt_in() {
        let _env = ClearedTorRuntimeTestEnv::new();
        let request = PrivateAlphaLiveBootstrapReadinessRequest {
            explicit_opt_in: false,
            manual_validation_acknowledged: false,
            output_capture_result: blocked_output_capture_result(),
        };
        let result = attempt_private_alpha_live_bootstrap_readiness(&request);
        assert!(result.readiness_blocked);
        assert!(!result.readiness_allowed);
        assert!(!result.signal.bootstrap_complete);
        assert_eq!(result.blocked_reason, "readiness_disabled_in_test_build");
    }

    #[test]
    fn attempt_blocked_without_output_capture_even_with_opt_in() {
        let _env = ClearedTorRuntimeTestEnv::new();
        std::env::set_var("LTOR_RUN_TOR_RUNTIME_TESTS", "1");
        let request = PrivateAlphaLiveBootstrapReadinessRequest {
            explicit_opt_in: true,
            manual_validation_acknowledged: true,
            output_capture_result: blocked_output_capture_result(),
        };
        let result = attempt_private_alpha_live_bootstrap_readiness(&request);
        assert!(result.readiness_blocked);
        assert!(!result.signal.bootstrap_complete);
        assert_eq!(result.blocked_reason, "readiness_disabled_in_test_build");
        std::env::remove_var("LTOR_RUN_TOR_RUNTIME_TESTS");
    }

    #[test]
    fn attempt_never_derives_readiness_in_test_build_even_with_sanitized_output() {
        let _env = ClearedTorRuntimeTestEnv::new();
        std::env::set_var("LTOR_RUN_TOR_RUNTIME_TESTS", "1");
        std::env::set_var("LTOR_PRIVATE_ALPHA_LIVE_BOOTSTRAP_READINESS", "1");
        let request = PrivateAlphaLiveBootstrapReadinessRequest {
            explicit_opt_in: true,
            manual_validation_acknowledged: true,
            output_capture_result: successful_output_capture_with_bootstrap(),
        };
        let result = attempt_private_alpha_live_bootstrap_readiness(&request);
        assert!(result.readiness_blocked);
        assert!(!result.signal.bootstrap_complete);
        assert!(!result.readiness_derived_from_live_output);
        assert_eq!(result.blocked_reason, "readiness_disabled_in_test_build");
        std::env::remove_var("LTOR_RUN_TOR_RUNTIME_TESTS");
        std::env::remove_var("LTOR_PRIVATE_ALPHA_LIVE_BOOTSTRAP_READINESS");
    }

    #[test]
    fn parse_sanitized_live_bootstrap_progress_line_accepts_complete_signal() {
        assert_eq!(
            parse_sanitized_live_bootstrap_progress_line("Bootstrapped 100%"),
            Some(100)
        );
        assert_eq!(
            parse_sanitized_live_bootstrap_progress_line("  Bootstrapped 42%  "),
            Some(42)
        );
    }

    #[test]
    fn parse_sanitized_live_bootstrap_progress_line_rejects_sensitive_and_malformed() {
        assert_eq!(parse_sanitized_live_bootstrap_progress_line(""), None);
        assert_eq!(
            parse_sanitized_live_bootstrap_progress_line("Bootstrapped abc%"),
            None
        );
        assert_eq!(
            parse_sanitized_live_bootstrap_progress_line("/Users/dev/tor Bootstrapped 100%"),
            None
        );
        assert_eq!(
            parse_sanitized_live_bootstrap_progress_line("password=secret Bootstrapped 100%"),
            None
        );
    }
}
