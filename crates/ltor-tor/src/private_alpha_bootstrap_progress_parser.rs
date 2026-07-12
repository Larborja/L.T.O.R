//! Tor runtime private-alpha bootstrap progress parser scaffold (diagnostics/check-only).
//!
//! Models future parsing of Tor bootstrap progress from sanitized, non-live sample output only.
//! Does not attach to a live process, stream real output, execute Tor, connect, query the control
//! port, probe SOCKS, derive readiness from live output, apply CEF proxy settings, or unlock
//! browsing in CI/default runtime.

use ltor_core::{
    DEFAULT_CEF_PROXY_APPLY_PERFORMED, DEFAULT_CLEARNET_FALLBACK_ALLOWED,
    DEFAULT_PROXY_BYPASS_ALLOWED, DEFAULT_TOR_BINARY_EXECUTED,
    DEFAULT_TOR_BOOTSTRAP_PROGRESS_PARSED_FROM_LIVE_OUTPUT, DEFAULT_TOR_CONTROL_PORT_QUERIED,
    DEFAULT_TOR_CONTROL_PORT_USED, DEFAULT_TOR_DNS_LEAK_TEST_PERFORMED,
    DEFAULT_TOR_LAUNCH_NETWORK_VALIDATION_PERFORMED, DEFAULT_TOR_LAUNCH_UNLOCKS_EXTERNAL_BROWSING,
    DEFAULT_TOR_MANUAL_LAUNCH_DNS_LEAK_WARNING_PRESENT,
    DEFAULT_TOR_PRIVATE_ALPHA_BOOTSTRAP_PROGRESS_PARSER_AUTHORIZES_BROWSING,
    DEFAULT_TOR_PRIVATE_ALPHA_BOOTSTRAP_PROGRESS_PARSER_AUTHORIZES_READINESS,
    DEFAULT_TOR_PRIVATE_ALPHA_BOOTSTRAP_PROGRESS_PARSER_CHECK_COMMAND,
    DEFAULT_TOR_PRIVATE_ALPHA_BOOTSTRAP_PROGRESS_PARSER_DECISION,
    DEFAULT_TOR_PRIVATE_ALPHA_BOOTSTRAP_PROGRESS_PARSER_DIAGNOSTICS_ONLY,
    DEFAULT_TOR_PRIVATE_ALPHA_BOOTSTRAP_PROGRESS_PARSER_ENABLED,
    DEFAULT_TOR_PRIVATE_ALPHA_BOOTSTRAP_PROGRESS_PARSER_ENABLED_BY_DEFAULT,
    DEFAULT_TOR_PRIVATE_ALPHA_BOOTSTRAP_PROGRESS_PARSER_FUTURE_BRANCH_RECOMMENDATION,
    DEFAULT_TOR_PRIVATE_ALPHA_BOOTSTRAP_PROGRESS_PARSER_LIVE_OUTPUT_STREAM_ATTACHED,
    DEFAULT_TOR_PRIVATE_ALPHA_BOOTSTRAP_PROGRESS_PARSER_PROGRESS_INFORMATIONAL_ONLY,
    DEFAULT_TOR_PRIVATE_ALPHA_BOOTSTRAP_PROGRESS_PARSER_RAW_OUTPUT_EXPOSED,
    DEFAULT_TOR_PRIVATE_ALPHA_BOOTSTRAP_PROGRESS_PARSER_REDACTS_PRIVATE_PATHS,
    DEFAULT_TOR_PRIVATE_ALPHA_BOOTSTRAP_PROGRESS_PARSER_REDACTS_SECRETS,
    DEFAULT_TOR_PRIVATE_ALPHA_BOOTSTRAP_PROGRESS_PARSER_REQUIRES_EXPLICIT_OPT_IN,
    DEFAULT_TOR_PRIVATE_ALPHA_BOOTSTRAP_PROGRESS_PARSER_REQUIRES_FUTURE_LIVE_SPAWN_BRANCH,
    DEFAULT_TOR_PRIVATE_ALPHA_BOOTSTRAP_PROGRESS_PARSER_REQUIRES_IMPLEMENTATION_GATE,
    DEFAULT_TOR_PRIVATE_ALPHA_BOOTSTRAP_PROGRESS_PARSER_REQUIRES_LOCAL_PROCESS_SPAWN_OPT_IN,
    DEFAULT_TOR_PRIVATE_ALPHA_BOOTSTRAP_PROGRESS_PARSER_REQUIRES_PROCESS_HANDLE_LIFECYCLE,
    DEFAULT_TOR_PRIVATE_ALPHA_BOOTSTRAP_PROGRESS_PARSER_REQUIRES_STDOUT_STDERR_CAPTURE,
    DEFAULT_TOR_PRIVATE_ALPHA_BOOTSTRAP_PROGRESS_PARSER_SANITIZED_SUMMARY_ONLY,
    DEFAULT_TOR_PRIVATE_ALPHA_BOOTSTRAP_PROGRESS_PARSER_STATE,
    DEFAULT_TOR_PRIVATE_ALPHA_BOOTSTRAP_PROGRESS_PARSER_USES_FAKE_NON_LIVE_SAMPLES_ONLY,
    DEFAULT_TOR_PROCESS_ID_ASSIGNED, DEFAULT_TOR_PROCESS_OUTPUT_PARSED,
    DEFAULT_TOR_PROCESS_SPAWNED, DEFAULT_TOR_PROCESS_STDERR_STREAMED,
    DEFAULT_TOR_PROCESS_STDOUT_STREAMED, DEFAULT_TOR_READINESS_DERIVED_FROM_LIVE_OUTPUT,
    DEFAULT_TOR_READINESS_DERIVED_FROM_LIVE_PROCESS, DEFAULT_TOR_SOCKS_PORT_PROBED,
};

use crate::{
    plan_tor_runtime_private_alpha_stdout_stderr_capture, tor_runtime_tests_enabled,
    TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation,
};

/// Static fake bootstrap progress line for docs/tests only — not live Tor output.
pub const FAKE_NON_LIVE_TOR_BOOTSTRAP_PROGRESS_SAMPLE: &str =
    "[FAKE_NON_LIVE_SAMPLE] Bootstrapped 42% (scaffold_only; not live output)";

/// Static fake bootstrap progress line at 0% for docs/tests only — not live Tor output.
pub const FAKE_NON_LIVE_TOR_BOOTSTRAP_PROGRESS_ZERO_SAMPLE: &str =
    "[FAKE_NON_LIVE_SAMPLE] Bootstrapped 0% (scaffold_only; not live output)";

/// Static fake bootstrap progress line at 100% for docs/tests only — not live Tor output.
pub const FAKE_NON_LIVE_TOR_BOOTSTRAP_PROGRESS_COMPLETE_SAMPLE: &str =
    "[FAKE_NON_LIVE_SAMPLE] Bootstrapped 100% (scaffold_only; not live output)";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorRuntimePrivateAlphaBootstrapProgressParserState {
    BootstrapProgressParserScaffoldOnly,
    FakeNonLiveSamplesOnly,
    ExplicitOptInRequired,
    FutureLiveSpawnBranchRequired,
    NotReadyForLiveReadiness,
    NotReadyForBrowsing,
    InertInCi,
    Unknown,
}

impl TorRuntimePrivateAlphaBootstrapProgressParserState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::BootstrapProgressParserScaffoldOnly => "bootstrap_progress_parser_scaffold_only",
            Self::FakeNonLiveSamplesOnly => "fake_non_live_samples_only",
            Self::ExplicitOptInRequired => "explicit_opt_in_required",
            Self::FutureLiveSpawnBranchRequired => "future_live_spawn_branch_required",
            Self::NotReadyForLiveReadiness => "not_ready_for_live_readiness",
            Self::NotReadyForBrowsing => "not_ready_for_browsing",
            Self::InertInCi => "inert_in_ci",
            Self::Unknown => "unknown",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorRuntimePrivateAlphaBootstrapProgressParserDecision {
    Deny,
    Block,
    BootstrapProgressParserScaffoldOnly,
    FakeNonLiveSamplesOnly,
    ExplicitOptInRequired,
    FutureLiveSpawnBranchRequired,
    NotReadyForLiveReadiness,
    NotReadyForBrowsing,
}

impl TorRuntimePrivateAlphaBootstrapProgressParserDecision {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Deny => "deny",
            Self::Block => "block",
            Self::BootstrapProgressParserScaffoldOnly => "bootstrap_progress_parser_scaffold_only",
            Self::FakeNonLiveSamplesOnly => "fake_non_live_samples_only",
            Self::ExplicitOptInRequired => "explicit_opt_in_required",
            Self::FutureLiveSpawnBranchRequired => "future_live_spawn_branch_required",
            Self::NotReadyForLiveReadiness => "not_ready_for_live_readiness",
            Self::NotReadyForBrowsing => "not_ready_for_browsing",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorRuntimePrivateAlphaBootstrapProgressParserPlaceholderResult {
    pub state: TorRuntimePrivateAlphaBootstrapProgressParserState,
    pub decision: TorRuntimePrivateAlphaBootstrapProgressParserDecision,
    pub future_branch_recommendation: TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation,
    pub reason_code: &'static str,
    pub user_safe_message: &'static str,
    pub placeholder_only: bool,
    pub uses_fake_non_live_samples_only: bool,
    pub live_output_stream_attached: bool,
    pub raw_output_exposed: bool,
    pub sanitized_summary_only: bool,
    pub redacts_private_paths: bool,
    pub redacts_secrets: bool,
    pub progress_informational_only: bool,
    pub authorizes_readiness: bool,
    pub authorizes_browsing: bool,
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
    pub external_browsing_unlocked: bool,
    pub cef_proxy_apply_performed: bool,
    pub network_validation_performed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorRuntimePrivateAlphaBootstrapProgressParserDiagnostics {
    pub tor_private_alpha_bootstrap_progress_parser_enabled: bool,
    pub tor_private_alpha_bootstrap_progress_parser_enabled_by_default: bool,
    pub tor_private_alpha_bootstrap_progress_parser_diagnostics_only: bool,
    pub tor_private_alpha_bootstrap_progress_parser_state: &'static str,
    pub tor_private_alpha_bootstrap_progress_parser_decision: &'static str,
    pub tor_private_alpha_bootstrap_progress_parser_requires_explicit_opt_in: bool,
    pub tor_private_alpha_bootstrap_progress_parser_requires_stdout_stderr_capture: bool,
    pub tor_private_alpha_bootstrap_progress_parser_requires_process_handle_lifecycle: bool,
    pub tor_private_alpha_bootstrap_progress_parser_requires_local_process_spawn_opt_in: bool,
    pub tor_private_alpha_bootstrap_progress_parser_requires_implementation_gate: bool,
    pub tor_private_alpha_bootstrap_progress_parser_requires_future_live_spawn_branch: bool,
    pub tor_private_alpha_bootstrap_progress_parser_uses_fake_non_live_samples_only: bool,
    pub tor_private_alpha_bootstrap_progress_parser_live_output_stream_attached: bool,
    pub tor_private_alpha_bootstrap_progress_parser_raw_output_exposed: bool,
    pub tor_private_alpha_bootstrap_progress_parser_sanitized_summary_only: bool,
    pub tor_private_alpha_bootstrap_progress_parser_redacts_private_paths: bool,
    pub tor_private_alpha_bootstrap_progress_parser_redacts_secrets: bool,
    pub tor_private_alpha_bootstrap_progress_parser_progress_informational_only: bool,
    pub tor_private_alpha_bootstrap_progress_parser_authorizes_readiness: bool,
    pub tor_private_alpha_bootstrap_progress_parser_authorizes_browsing: bool,
    pub tor_private_alpha_bootstrap_progress_parser_future_branch_recommendation: &'static str,
    pub tor_binary_executed: bool,
    pub tor_process_spawned: bool,
    pub tor_process_id_assigned: bool,
    pub tor_process_stdout_streamed: bool,
    pub tor_process_stderr_streamed: bool,
    pub tor_process_output_parsed: bool,
    pub tor_bootstrap_progress_parsed_from_live_output: bool,
    pub tor_readiness_derived_from_live_process: bool,
    pub tor_readiness_derived_from_live_output: bool,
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
    pub tor_upstream_bootstrap_progress_parser_prerequisites_met: bool,
    pub tor_private_alpha_bootstrap_progress_parser_check_command: &'static str,
}

impl TorRuntimePrivateAlphaBootstrapProgressParserDiagnostics {
    pub fn scaffold_defaults() -> Self {
        plan_tor_runtime_private_alpha_bootstrap_progress_parser()
    }

    pub fn is_bootstrap_progress_parser_inert_by_default(&self) -> bool {
        self.tor_private_alpha_bootstrap_progress_parser_enabled
            && !self.tor_private_alpha_bootstrap_progress_parser_enabled_by_default
            && self.tor_private_alpha_bootstrap_progress_parser_diagnostics_only
            && self.tor_private_alpha_bootstrap_progress_parser_requires_explicit_opt_in
            && self.tor_private_alpha_bootstrap_progress_parser_requires_stdout_stderr_capture
            && self.tor_private_alpha_bootstrap_progress_parser_requires_process_handle_lifecycle
            && self.tor_private_alpha_bootstrap_progress_parser_requires_local_process_spawn_opt_in
            && self.tor_private_alpha_bootstrap_progress_parser_requires_implementation_gate
            && self.tor_private_alpha_bootstrap_progress_parser_requires_future_live_spawn_branch
            && self.tor_private_alpha_bootstrap_progress_parser_uses_fake_non_live_samples_only
            && !self.tor_private_alpha_bootstrap_progress_parser_live_output_stream_attached
            && !self.tor_private_alpha_bootstrap_progress_parser_raw_output_exposed
            && self.tor_private_alpha_bootstrap_progress_parser_sanitized_summary_only
            && self.tor_private_alpha_bootstrap_progress_parser_redacts_private_paths
            && self.tor_private_alpha_bootstrap_progress_parser_redacts_secrets
            && self.tor_private_alpha_bootstrap_progress_parser_progress_informational_only
            && !self.tor_private_alpha_bootstrap_progress_parser_authorizes_readiness
            && !self.tor_private_alpha_bootstrap_progress_parser_authorizes_browsing
            && !self.tor_binary_executed
            && !self.tor_process_spawned
            && !self.tor_process_id_assigned
            && !self.tor_process_stdout_streamed
            && !self.tor_process_stderr_streamed
            && !self.tor_process_output_parsed
            && !self.tor_bootstrap_progress_parsed_from_live_output
            && !self.tor_readiness_derived_from_live_process
            && !self.tor_readiness_derived_from_live_output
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
            && self.tor_upstream_bootstrap_progress_parser_prerequisites_met
    }

    pub fn bootstrap_progress_parser_blocks_live_parsing_and_not_ready_for_browsing(&self) -> bool {
        self.tor_upstream_bootstrap_progress_parser_prerequisites_met
            && self.tor_private_alpha_bootstrap_progress_parser_uses_fake_non_live_samples_only
            && !self.tor_private_alpha_bootstrap_progress_parser_live_output_stream_attached
            && !self.tor_private_alpha_bootstrap_progress_parser_authorizes_readiness
            && !self.tor_private_alpha_bootstrap_progress_parser_authorizes_browsing
            && !self.tor_process_stdout_streamed
            && !self.tor_process_stderr_streamed
            && !self.tor_process_output_parsed
            && !self.tor_bootstrap_progress_parsed_from_live_output
            && !self.tor_readiness_derived_from_live_output
            && (self.tor_private_alpha_bootstrap_progress_parser_decision
                == "bootstrap_progress_parser_scaffold_only"
                || self.tor_private_alpha_bootstrap_progress_parser_decision
                    == "fake_non_live_samples_only"
                || self.tor_private_alpha_bootstrap_progress_parser_decision
                    == "explicit_opt_in_required"
                || self.tor_private_alpha_bootstrap_progress_parser_decision
                    == "future_live_spawn_branch_required"
                || self.tor_private_alpha_bootstrap_progress_parser_decision
                    == "not_ready_for_live_readiness"
                || self.tor_private_alpha_bootstrap_progress_parser_decision
                    == "not_ready_for_browsing")
    }
}

pub struct TorRuntimePrivateAlphaBootstrapProgressParserScaffold;

impl TorRuntimePrivateAlphaBootstrapProgressParserScaffold {
    pub fn evaluate_tor_private_alpha_bootstrap_progress_parser_placeholder(
    ) -> TorRuntimePrivateAlphaBootstrapProgressParserPlaceholderResult {
        parser_scaffold_only_result(
            TorRuntimePrivateAlphaBootstrapProgressParserState::BootstrapProgressParserScaffoldOnly,
            TorRuntimePrivateAlphaBootstrapProgressParserDecision::BootstrapProgressParserScaffoldOnly,
            TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::ManualValidationRequired,
            "tor_private_alpha_bootstrap_progress_parser_scaffold_only",
            "Private-alpha bootstrap progress parser scaffold is diagnostics-only and disabled by default.",
        )
    }

    pub fn evaluate_tor_private_alpha_bootstrap_progress_parser_prerequisites_placeholder(
    ) -> TorRuntimePrivateAlphaBootstrapProgressParserPlaceholderResult {
        parser_scaffold_only_result(
            TorRuntimePrivateAlphaBootstrapProgressParserState::ExplicitOptInRequired,
            TorRuntimePrivateAlphaBootstrapProgressParserDecision::ExplicitOptInRequired,
            TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::ManualValidationRequired,
            "tor_private_alpha_bootstrap_progress_parser_prerequisites_required",
            "Bootstrap progress parser requires explicit private-alpha opt-in and upstream gates.",
        )
    }

    pub fn evaluate_tor_private_alpha_bootstrap_progress_parser_ci_inertness_placeholder(
    ) -> TorRuntimePrivateAlphaBootstrapProgressParserPlaceholderResult {
        parser_scaffold_only_result(
            TorRuntimePrivateAlphaBootstrapProgressParserState::InertInCi,
            TorRuntimePrivateAlphaBootstrapProgressParserDecision::Deny,
            TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::Blocked,
            "tor_private_alpha_bootstrap_progress_parser_inert_in_ci",
            "Bootstrap progress parser remains inert in CI and default runtime.",
        )
    }

    pub fn evaluate_tor_private_alpha_bootstrap_progress_parser_redaction_placeholder(
    ) -> TorRuntimePrivateAlphaBootstrapProgressParserPlaceholderResult {
        parser_scaffold_only_result(
            TorRuntimePrivateAlphaBootstrapProgressParserState::FakeNonLiveSamplesOnly,
            TorRuntimePrivateAlphaBootstrapProgressParserDecision::FakeNonLiveSamplesOnly,
            TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::NotReadyForLiveSpawn,
            "tor_private_alpha_bootstrap_progress_parser_redaction_modeled",
            "Bootstrap progress parser prefers sanitized summaries; raw private paths and secrets are redacted.",
        )
    }

    pub fn evaluate_tor_private_alpha_bootstrap_progress_parser_unlock_placeholder(
    ) -> TorRuntimePrivateAlphaBootstrapProgressParserPlaceholderResult {
        parser_scaffold_only_result(
            TorRuntimePrivateAlphaBootstrapProgressParserState::NotReadyForBrowsing,
            TorRuntimePrivateAlphaBootstrapProgressParserDecision::Deny,
            TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::Blocked,
            "tor_private_alpha_bootstrap_progress_parser_unlock_denied",
            "Bootstrap progress parser does not unlock CEF proxy apply, readiness, or external browsing.",
        )
    }
}

fn parser_scaffold_only_result(
    state: TorRuntimePrivateAlphaBootstrapProgressParserState,
    decision: TorRuntimePrivateAlphaBootstrapProgressParserDecision,
    future_branch_recommendation: TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation,
    reason_code: &'static str,
    user_safe_message: &'static str,
) -> TorRuntimePrivateAlphaBootstrapProgressParserPlaceholderResult {
    TorRuntimePrivateAlphaBootstrapProgressParserPlaceholderResult {
        state,
        decision,
        future_branch_recommendation,
        reason_code,
        user_safe_message,
        placeholder_only: true,
        uses_fake_non_live_samples_only: true,
        live_output_stream_attached: false,
        raw_output_exposed: false,
        sanitized_summary_only: true,
        redacts_private_paths: true,
        redacts_secrets: true,
        progress_informational_only: true,
        authorizes_readiness: false,
        authorizes_browsing: false,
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
        external_browsing_unlocked: false,
        cef_proxy_apply_performed: false,
        network_validation_performed: false,
    }
}

fn derive_parser_state(
    explicit_opt_in: bool,
    all_met: bool,
    fake_samples_only: bool,
) -> TorRuntimePrivateAlphaBootstrapProgressParserState {
    if !all_met {
        return TorRuntimePrivateAlphaBootstrapProgressParserState::NotReadyForLiveReadiness;
    }
    if !explicit_opt_in {
        return TorRuntimePrivateAlphaBootstrapProgressParserState::BootstrapProgressParserScaffoldOnly;
    }
    if fake_samples_only {
        return TorRuntimePrivateAlphaBootstrapProgressParserState::FutureLiveSpawnBranchRequired;
    }
    TorRuntimePrivateAlphaBootstrapProgressParserState::NotReadyForBrowsing
}

fn derive_future_branch_recommendation(
    explicit_opt_in: bool,
    all_met: bool,
    fake_samples_only: bool,
) -> TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation {
    if !all_met {
        return TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::NotReadyForLiveSpawn;
    }
    if !explicit_opt_in {
        return TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::ManualValidationRequired;
    }
    if fake_samples_only {
        return TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::FutureLiveSpawnRequiresExplicitBranch;
    }
    TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::NotReadyForLiveSpawn
}

fn line_contains_sensitive_content(line: &str) -> bool {
    let lower = line.to_ascii_lowercase();
    lower.contains('/')
        || lower.contains('\\')
        || lower.contains('~')
        || lower.contains("token")
        || lower.contains("secret")
        || lower.contains("password")
        || lower.contains("apikey")
        || lower.contains("api_key")
        || lower.contains("private_key")
        || lower.contains("bearer ")
}

/// Pure parser for static fake non-live bootstrap progress lines only.
///
/// Accepts progress 0–100 from clearly marked `[FAKE_NON_LIVE_SAMPLE]` lines.
/// Rejects malformed lines, paths, tokens, secrets, and any non-fake input.
pub fn parse_fake_non_live_tor_bootstrap_progress_line(line: &str) -> Option<u8> {
    let trimmed = line.trim();
    if !trimmed.starts_with("[FAKE_NON_LIVE_SAMPLE]") {
        return None;
    }
    if line_contains_sensitive_content(trimmed) {
        return None;
    }

    let after_prefix = trimmed
        .strip_prefix("[FAKE_NON_LIVE_SAMPLE]")
        .unwrap_or("")
        .trim();
    let bootstrapped = after_prefix.strip_prefix("Bootstrapped")?.trim();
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

/// Plans private-alpha bootstrap progress parser labels without parsing live output.
pub fn plan_tor_runtime_private_alpha_bootstrap_progress_parser(
) -> TorRuntimePrivateAlphaBootstrapProgressParserDiagnostics {
    let capture = plan_tor_runtime_private_alpha_stdout_stderr_capture();

    let stdout_stderr_capture_met = capture.tor_upstream_stdout_stderr_capture_prerequisites_met
        && DEFAULT_TOR_PRIVATE_ALPHA_BOOTSTRAP_PROGRESS_PARSER_REQUIRES_STDOUT_STDERR_CAPTURE;
    let process_handle_lifecycle_met = capture
        .tor_private_alpha_stdout_stderr_capture_requires_process_handle_lifecycle
        && capture.tor_upstream_stdout_stderr_capture_prerequisites_met
        && DEFAULT_TOR_PRIVATE_ALPHA_BOOTSTRAP_PROGRESS_PARSER_REQUIRES_PROCESS_HANDLE_LIFECYCLE;
    let local_spawn_opt_in_met = capture
        .tor_private_alpha_stdout_stderr_capture_requires_local_process_spawn_opt_in
        && capture.tor_upstream_stdout_stderr_capture_prerequisites_met
        && DEFAULT_TOR_PRIVATE_ALPHA_BOOTSTRAP_PROGRESS_PARSER_REQUIRES_LOCAL_PROCESS_SPAWN_OPT_IN;
    let implementation_gate_met = capture
        .tor_private_alpha_stdout_stderr_capture_requires_implementation_gate
        && capture.tor_upstream_stdout_stderr_capture_prerequisites_met
        && DEFAULT_TOR_PRIVATE_ALPHA_BOOTSTRAP_PROGRESS_PARSER_REQUIRES_IMPLEMENTATION_GATE;
    let future_branch_met =
        DEFAULT_TOR_PRIVATE_ALPHA_BOOTSTRAP_PROGRESS_PARSER_REQUIRES_FUTURE_LIVE_SPAWN_BRANCH;

    let all_met = stdout_stderr_capture_met
        && process_handle_lifecycle_met
        && local_spawn_opt_in_met
        && implementation_gate_met
        && future_branch_met;

    let explicit_opt_in = tor_runtime_tests_enabled();
    let fake_samples_only =
        DEFAULT_TOR_PRIVATE_ALPHA_BOOTSTRAP_PROGRESS_PARSER_USES_FAKE_NON_LIVE_SAMPLES_ONLY;
    let state = derive_parser_state(explicit_opt_in, all_met, fake_samples_only);
    let future_branch =
        derive_future_branch_recommendation(explicit_opt_in, all_met, fake_samples_only);

    TorRuntimePrivateAlphaBootstrapProgressParserDiagnostics {
        tor_private_alpha_bootstrap_progress_parser_enabled:
            DEFAULT_TOR_PRIVATE_ALPHA_BOOTSTRAP_PROGRESS_PARSER_ENABLED,
        tor_private_alpha_bootstrap_progress_parser_enabled_by_default:
            DEFAULT_TOR_PRIVATE_ALPHA_BOOTSTRAP_PROGRESS_PARSER_ENABLED_BY_DEFAULT,
        tor_private_alpha_bootstrap_progress_parser_diagnostics_only:
            DEFAULT_TOR_PRIVATE_ALPHA_BOOTSTRAP_PROGRESS_PARSER_DIAGNOSTICS_ONLY,
        tor_private_alpha_bootstrap_progress_parser_state: if !explicit_opt_in && all_met {
            DEFAULT_TOR_PRIVATE_ALPHA_BOOTSTRAP_PROGRESS_PARSER_STATE
        } else {
            state.as_str()
        },
        tor_private_alpha_bootstrap_progress_parser_decision:
            DEFAULT_TOR_PRIVATE_ALPHA_BOOTSTRAP_PROGRESS_PARSER_DECISION,
        tor_private_alpha_bootstrap_progress_parser_requires_explicit_opt_in:
            DEFAULT_TOR_PRIVATE_ALPHA_BOOTSTRAP_PROGRESS_PARSER_REQUIRES_EXPLICIT_OPT_IN,
        tor_private_alpha_bootstrap_progress_parser_requires_stdout_stderr_capture:
            DEFAULT_TOR_PRIVATE_ALPHA_BOOTSTRAP_PROGRESS_PARSER_REQUIRES_STDOUT_STDERR_CAPTURE,
        tor_private_alpha_bootstrap_progress_parser_requires_process_handle_lifecycle:
            DEFAULT_TOR_PRIVATE_ALPHA_BOOTSTRAP_PROGRESS_PARSER_REQUIRES_PROCESS_HANDLE_LIFECYCLE,
        tor_private_alpha_bootstrap_progress_parser_requires_local_process_spawn_opt_in:
            DEFAULT_TOR_PRIVATE_ALPHA_BOOTSTRAP_PROGRESS_PARSER_REQUIRES_LOCAL_PROCESS_SPAWN_OPT_IN,
        tor_private_alpha_bootstrap_progress_parser_requires_implementation_gate:
            DEFAULT_TOR_PRIVATE_ALPHA_BOOTSTRAP_PROGRESS_PARSER_REQUIRES_IMPLEMENTATION_GATE,
        tor_private_alpha_bootstrap_progress_parser_requires_future_live_spawn_branch:
            DEFAULT_TOR_PRIVATE_ALPHA_BOOTSTRAP_PROGRESS_PARSER_REQUIRES_FUTURE_LIVE_SPAWN_BRANCH,
        tor_private_alpha_bootstrap_progress_parser_uses_fake_non_live_samples_only:
            DEFAULT_TOR_PRIVATE_ALPHA_BOOTSTRAP_PROGRESS_PARSER_USES_FAKE_NON_LIVE_SAMPLES_ONLY,
        tor_private_alpha_bootstrap_progress_parser_live_output_stream_attached:
            DEFAULT_TOR_PRIVATE_ALPHA_BOOTSTRAP_PROGRESS_PARSER_LIVE_OUTPUT_STREAM_ATTACHED,
        tor_private_alpha_bootstrap_progress_parser_raw_output_exposed:
            DEFAULT_TOR_PRIVATE_ALPHA_BOOTSTRAP_PROGRESS_PARSER_RAW_OUTPUT_EXPOSED,
        tor_private_alpha_bootstrap_progress_parser_sanitized_summary_only:
            DEFAULT_TOR_PRIVATE_ALPHA_BOOTSTRAP_PROGRESS_PARSER_SANITIZED_SUMMARY_ONLY,
        tor_private_alpha_bootstrap_progress_parser_redacts_private_paths:
            DEFAULT_TOR_PRIVATE_ALPHA_BOOTSTRAP_PROGRESS_PARSER_REDACTS_PRIVATE_PATHS,
        tor_private_alpha_bootstrap_progress_parser_redacts_secrets:
            DEFAULT_TOR_PRIVATE_ALPHA_BOOTSTRAP_PROGRESS_PARSER_REDACTS_SECRETS,
        tor_private_alpha_bootstrap_progress_parser_progress_informational_only:
            DEFAULT_TOR_PRIVATE_ALPHA_BOOTSTRAP_PROGRESS_PARSER_PROGRESS_INFORMATIONAL_ONLY,
        tor_private_alpha_bootstrap_progress_parser_authorizes_readiness:
            DEFAULT_TOR_PRIVATE_ALPHA_BOOTSTRAP_PROGRESS_PARSER_AUTHORIZES_READINESS,
        tor_private_alpha_bootstrap_progress_parser_authorizes_browsing:
            DEFAULT_TOR_PRIVATE_ALPHA_BOOTSTRAP_PROGRESS_PARSER_AUTHORIZES_BROWSING,
        tor_private_alpha_bootstrap_progress_parser_future_branch_recommendation:
            if !explicit_opt_in {
                DEFAULT_TOR_PRIVATE_ALPHA_BOOTSTRAP_PROGRESS_PARSER_FUTURE_BRANCH_RECOMMENDATION
            } else {
                future_branch.as_str()
            },
        tor_binary_executed: DEFAULT_TOR_BINARY_EXECUTED,
        tor_process_spawned: DEFAULT_TOR_PROCESS_SPAWNED,
        tor_process_id_assigned: DEFAULT_TOR_PROCESS_ID_ASSIGNED,
        tor_process_stdout_streamed: DEFAULT_TOR_PROCESS_STDOUT_STREAMED,
        tor_process_stderr_streamed: DEFAULT_TOR_PROCESS_STDERR_STREAMED,
        tor_process_output_parsed: DEFAULT_TOR_PROCESS_OUTPUT_PARSED,
        tor_bootstrap_progress_parsed_from_live_output:
            DEFAULT_TOR_BOOTSTRAP_PROGRESS_PARSED_FROM_LIVE_OUTPUT,
        tor_readiness_derived_from_live_process: DEFAULT_TOR_READINESS_DERIVED_FROM_LIVE_PROCESS,
        tor_readiness_derived_from_live_output: DEFAULT_TOR_READINESS_DERIVED_FROM_LIVE_OUTPUT,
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
        tor_upstream_bootstrap_progress_parser_prerequisites_met: all_met,
        tor_private_alpha_bootstrap_progress_parser_check_command:
            DEFAULT_TOR_PRIVATE_ALPHA_BOOTSTRAP_PROGRESS_PARSER_CHECK_COMMAND,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_env_lock::ClearedTorRuntimeTestEnv;

    #[test]
    fn bootstrap_progress_parser_remains_inert_by_default() {
        let _env = ClearedTorRuntimeTestEnv::new();

        let parser = TorRuntimePrivateAlphaBootstrapProgressParserDiagnostics::scaffold_defaults();
        assert!(parser.is_bootstrap_progress_parser_inert_by_default());
        assert!(parser.bootstrap_progress_parser_blocks_live_parsing_and_not_ready_for_browsing());
        assert!(!parser.tor_private_alpha_bootstrap_progress_parser_enabled_by_default);
        assert!(parser.tor_private_alpha_bootstrap_progress_parser_diagnostics_only);
        assert!(parser.tor_private_alpha_bootstrap_progress_parser_requires_explicit_opt_in);
        assert!(parser.tor_private_alpha_bootstrap_progress_parser_requires_stdout_stderr_capture);
        assert!(
            parser.tor_private_alpha_bootstrap_progress_parser_requires_process_handle_lifecycle
        );
        assert!(
            parser.tor_private_alpha_bootstrap_progress_parser_requires_local_process_spawn_opt_in
        );
        assert!(parser.tor_private_alpha_bootstrap_progress_parser_requires_implementation_gate);
        assert!(
            parser.tor_private_alpha_bootstrap_progress_parser_requires_future_live_spawn_branch
        );
        assert!(parser.tor_private_alpha_bootstrap_progress_parser_uses_fake_non_live_samples_only);
        assert!(!parser.tor_private_alpha_bootstrap_progress_parser_live_output_stream_attached);
        assert!(!parser.tor_private_alpha_bootstrap_progress_parser_raw_output_exposed);
        assert!(parser.tor_private_alpha_bootstrap_progress_parser_sanitized_summary_only);
        assert!(parser.tor_private_alpha_bootstrap_progress_parser_redacts_private_paths);
        assert!(parser.tor_private_alpha_bootstrap_progress_parser_redacts_secrets);
        assert!(parser.tor_private_alpha_bootstrap_progress_parser_progress_informational_only);
        assert!(!parser.tor_private_alpha_bootstrap_progress_parser_authorizes_readiness);
        assert!(!parser.tor_private_alpha_bootstrap_progress_parser_authorizes_browsing);
        assert!(!parser.tor_binary_executed);
        assert!(!parser.tor_process_spawned);
        assert!(!parser.tor_process_id_assigned);
        assert!(!parser.tor_process_stdout_streamed);
        assert!(!parser.tor_process_stderr_streamed);
        assert!(!parser.tor_process_output_parsed);
        assert!(!parser.tor_bootstrap_progress_parsed_from_live_output);
        assert!(!parser.tor_readiness_derived_from_live_process);
        assert!(!parser.tor_readiness_derived_from_live_output);
        assert!(!parser.tor_control_port_used);
        assert!(!parser.tor_control_port_queried);
        assert!(!parser.tor_socks_port_probed);
        assert!(!parser.cef_proxy_apply_performed);
        assert!(!parser.external_browsing_unlocked);
        assert!(parser.tor_upstream_bootstrap_progress_parser_prerequisites_met);
        assert_eq!(
            parser.tor_private_alpha_bootstrap_progress_parser_state,
            "bootstrap_progress_parser_scaffold_only"
        );
        assert_eq!(
            parser.tor_private_alpha_bootstrap_progress_parser_decision,
            "bootstrap_progress_parser_scaffold_only"
        );
        assert_eq!(
            parser.tor_private_alpha_bootstrap_progress_parser_future_branch_recommendation,
            "manual_validation_required"
        );
        assert_eq!(
            parser.tor_private_alpha_bootstrap_progress_parser_check_command,
            "tor-runtime-private-alpha-bootstrap-progress-parser-check"
        );
    }

    #[test]
    fn parse_fake_non_live_tor_bootstrap_progress_line_accepts_valid_samples() {
        assert_eq!(
            parse_fake_non_live_tor_bootstrap_progress_line(
                FAKE_NON_LIVE_TOR_BOOTSTRAP_PROGRESS_SAMPLE
            ),
            Some(42)
        );
        assert_eq!(
            parse_fake_non_live_tor_bootstrap_progress_line(
                FAKE_NON_LIVE_TOR_BOOTSTRAP_PROGRESS_ZERO_SAMPLE
            ),
            Some(0)
        );
        assert_eq!(
            parse_fake_non_live_tor_bootstrap_progress_line(
                FAKE_NON_LIVE_TOR_BOOTSTRAP_PROGRESS_COMPLETE_SAMPLE
            ),
            Some(100)
        );
    }

    #[test]
    fn parse_fake_non_live_tor_bootstrap_progress_line_rejects_invalid_input() {
        assert_eq!(
            parse_fake_non_live_tor_bootstrap_progress_line("Bootstrapped 50%"),
            None
        );
        assert_eq!(
            parse_fake_non_live_tor_bootstrap_progress_line(
                "[FAKE_NON_LIVE_SAMPLE] Bootstrapped abc% (scaffold_only)"
            ),
            None
        );
        assert_eq!(
            parse_fake_non_live_tor_bootstrap_progress_line(
                "[FAKE_NON_LIVE_SAMPLE] Bootstrapped 101% (scaffold_only)"
            ),
            None
        );
        assert_eq!(
            parse_fake_non_live_tor_bootstrap_progress_line(
                "[FAKE_NON_LIVE_SAMPLE] path /Users/secret/token Bootstrapped 50%"
            ),
            None
        );
        assert_eq!(
            parse_fake_non_live_tor_bootstrap_progress_line(
                "[FAKE_NON_LIVE_SAMPLE] Bootstrapped 50% password=leak"
            ),
            None
        );
    }

    #[test]
    fn placeholder_evaluators_remain_parser_scaffold_only_without_live_parsing() {
        let parser = TorRuntimePrivateAlphaBootstrapProgressParserScaffold::evaluate_tor_private_alpha_bootstrap_progress_parser_placeholder();
        assert!(parser.uses_fake_non_live_samples_only);
        assert!(!parser.live_output_stream_attached);
        assert!(!parser.raw_output_exposed);
        assert!(parser.sanitized_summary_only);
        assert!(parser.redacts_private_paths);
        assert!(parser.redacts_secrets);
        assert!(parser.progress_informational_only);
        assert!(!parser.bootstrap_progress_parsed_from_live_output);
        assert_eq!(
            parser.state.as_str(),
            "bootstrap_progress_parser_scaffold_only"
        );

        let unlock = TorRuntimePrivateAlphaBootstrapProgressParserScaffold::evaluate_tor_private_alpha_bootstrap_progress_parser_unlock_placeholder();
        assert!(!unlock.authorizes_browsing);
        assert!(!unlock.authorizes_readiness);
    }

    #[test]
    fn bootstrap_progress_parser_remains_blocked_when_opted_in() {
        let _env = ClearedTorRuntimeTestEnv::new();
        std::env::set_var("LTOR_RUN_TOR_RUNTIME_TESTS", "1");

        let parser = plan_tor_runtime_private_alpha_bootstrap_progress_parser();
        assert!(parser.tor_upstream_bootstrap_progress_parser_prerequisites_met);
        assert!(parser.tor_private_alpha_bootstrap_progress_parser_uses_fake_non_live_samples_only);
        assert!(!parser.tor_bootstrap_progress_parsed_from_live_output);
        assert!(!parser.tor_readiness_derived_from_live_output);
        assert_eq!(
            parser.tor_private_alpha_bootstrap_progress_parser_decision,
            "bootstrap_progress_parser_scaffold_only"
        );
        assert_eq!(
            parser.tor_private_alpha_bootstrap_progress_parser_state,
            "future_live_spawn_branch_required"
        );

        std::env::remove_var("LTOR_RUN_TOR_RUNTIME_TESTS");
    }
}
