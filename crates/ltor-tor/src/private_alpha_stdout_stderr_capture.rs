//! Tor runtime private-alpha stdout/stderr capture scaffold (diagnostics/check-only).
//!
//! Models future local Tor process output capture and redaction without attaching to a real
//! process, streaming output, parsing bootstrap progress, deriving readiness from live output,
//! spawning Tor, executing a binary, connecting, querying the control port, probing SOCKS,
//! applying CEF proxy settings, or unlocking browsing in CI/default runtime.

use ltor_core::{
    DEFAULT_CEF_PROXY_APPLY_PERFORMED, DEFAULT_CLEARNET_FALLBACK_ALLOWED,
    DEFAULT_PROXY_BYPASS_ALLOWED, DEFAULT_TOR_BINARY_EXECUTED,
    DEFAULT_TOR_BOOTSTRAP_PROGRESS_PARSED, DEFAULT_TOR_CONTROL_PORT_QUERIED,
    DEFAULT_TOR_CONTROL_PORT_USED, DEFAULT_TOR_DNS_LEAK_TEST_PERFORMED,
    DEFAULT_TOR_LAUNCH_NETWORK_VALIDATION_PERFORMED, DEFAULT_TOR_LAUNCH_UNLOCKS_EXTERNAL_BROWSING,
    DEFAULT_TOR_MANUAL_LAUNCH_DNS_LEAK_WARNING_PRESENT,
    DEFAULT_TOR_PRIVATE_ALPHA_OUTPUT_CAPTURE_AUTHORIZES_BROWSING,
    DEFAULT_TOR_PRIVATE_ALPHA_OUTPUT_CAPTURE_AUTHORIZES_READINESS,
    DEFAULT_TOR_PRIVATE_ALPHA_OUTPUT_CAPTURE_LIVE_STREAM_ATTACHED,
    DEFAULT_TOR_PRIVATE_ALPHA_OUTPUT_CAPTURE_RAW_OUTPUT_EXPOSED,
    DEFAULT_TOR_PRIVATE_ALPHA_OUTPUT_CAPTURE_REDACTS_PRIVATE_PATHS,
    DEFAULT_TOR_PRIVATE_ALPHA_OUTPUT_CAPTURE_REDACTS_SECRETS,
    DEFAULT_TOR_PRIVATE_ALPHA_OUTPUT_CAPTURE_SANITIZED_SUMMARY_ONLY,
    DEFAULT_TOR_PRIVATE_ALPHA_STDERR_CAPTURE_ACTIVE_BY_DEFAULT,
    DEFAULT_TOR_PRIVATE_ALPHA_STDOUT_CAPTURE_ACTIVE_BY_DEFAULT,
    DEFAULT_TOR_PRIVATE_ALPHA_STDOUT_STDERR_CAPTURE_CHECK_COMMAND,
    DEFAULT_TOR_PRIVATE_ALPHA_STDOUT_STDERR_CAPTURE_DECISION,
    DEFAULT_TOR_PRIVATE_ALPHA_STDOUT_STDERR_CAPTURE_DIAGNOSTICS_ONLY,
    DEFAULT_TOR_PRIVATE_ALPHA_STDOUT_STDERR_CAPTURE_ENABLED,
    DEFAULT_TOR_PRIVATE_ALPHA_STDOUT_STDERR_CAPTURE_ENABLED_BY_DEFAULT,
    DEFAULT_TOR_PRIVATE_ALPHA_STDOUT_STDERR_CAPTURE_FUTURE_BRANCH_RECOMMENDATION,
    DEFAULT_TOR_PRIVATE_ALPHA_STDOUT_STDERR_CAPTURE_REQUIRES_EXPLICIT_OPT_IN,
    DEFAULT_TOR_PRIVATE_ALPHA_STDOUT_STDERR_CAPTURE_REQUIRES_FUTURE_LIVE_SPAWN_BRANCH,
    DEFAULT_TOR_PRIVATE_ALPHA_STDOUT_STDERR_CAPTURE_REQUIRES_IMPLEMENTATION_GATE,
    DEFAULT_TOR_PRIVATE_ALPHA_STDOUT_STDERR_CAPTURE_REQUIRES_LOCAL_PROCESS_SPAWN_OPT_IN,
    DEFAULT_TOR_PRIVATE_ALPHA_STDOUT_STDERR_CAPTURE_REQUIRES_PROCESS_HANDLE_LIFECYCLE,
    DEFAULT_TOR_PRIVATE_ALPHA_STDOUT_STDERR_CAPTURE_STATE, DEFAULT_TOR_PROCESS_ID_ASSIGNED,
    DEFAULT_TOR_PROCESS_OUTPUT_PARSED, DEFAULT_TOR_PROCESS_SPAWNED,
    DEFAULT_TOR_PROCESS_STDERR_STREAMED, DEFAULT_TOR_PROCESS_STDOUT_STREAMED,
    DEFAULT_TOR_READINESS_DERIVED_FROM_LIVE_OUTPUT,
    DEFAULT_TOR_READINESS_DERIVED_FROM_LIVE_PROCESS, DEFAULT_TOR_SOCKS_PORT_PROBED,
};

use crate::{
    plan_tor_runtime_private_alpha_process_handle_lifecycle, tor_runtime_tests_enabled,
    TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation,
};

/// Static fake sample line for docs/tests only — not live Tor output.
pub const FAKE_NON_LIVE_TOR_STDOUT_SAMPLE: &str =
    "[FAKE_NON_LIVE_SAMPLE] Bootstrapped 0% (scaffold_only; not live output)";

/// Static fake sample line for docs/tests only — not live Tor output.
pub const FAKE_NON_LIVE_TOR_STDERR_SAMPLE: &str =
    "[FAKE_NON_LIVE_SAMPLE] tor: scaffold diagnostics only (not live output)";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorRuntimePrivateAlphaStdoutStderrCaptureState {
    StdoutStderrCaptureScaffoldOnly,
    OutputCaptureInactiveByDefault,
    ExplicitOptInRequired,
    FutureLiveSpawnBranchRequired,
    InertInCi,
    NotReadyForBootstrapParsing,
    NotReadyForBrowsing,
    Unknown,
}

impl TorRuntimePrivateAlphaStdoutStderrCaptureState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::StdoutStderrCaptureScaffoldOnly => "stdout_stderr_capture_scaffold_only",
            Self::OutputCaptureInactiveByDefault => "output_capture_inactive_by_default",
            Self::ExplicitOptInRequired => "explicit_opt_in_required",
            Self::FutureLiveSpawnBranchRequired => "future_live_spawn_branch_required",
            Self::InertInCi => "inert_in_ci",
            Self::NotReadyForBootstrapParsing => "not_ready_for_bootstrap_parsing",
            Self::NotReadyForBrowsing => "not_ready_for_browsing",
            Self::Unknown => "unknown",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorRuntimePrivateAlphaStdoutStderrCaptureDecision {
    Deny,
    Block,
    StdoutStderrCaptureScaffoldOnly,
    ExplicitOptInRequired,
    FutureLiveSpawnBranchRequired,
    NotReadyForBootstrapParsing,
    NotReadyForBrowsing,
}

impl TorRuntimePrivateAlphaStdoutStderrCaptureDecision {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Deny => "deny",
            Self::Block => "block",
            Self::StdoutStderrCaptureScaffoldOnly => "stdout_stderr_capture_scaffold_only",
            Self::ExplicitOptInRequired => "explicit_opt_in_required",
            Self::FutureLiveSpawnBranchRequired => "future_live_spawn_branch_required",
            Self::NotReadyForBootstrapParsing => "not_ready_for_bootstrap_parsing",
            Self::NotReadyForBrowsing => "not_ready_for_browsing",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorRuntimePrivateAlphaStdoutStderrCapturePlaceholderResult {
    pub state: TorRuntimePrivateAlphaStdoutStderrCaptureState,
    pub decision: TorRuntimePrivateAlphaStdoutStderrCaptureDecision,
    pub future_branch_recommendation: TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation,
    pub reason_code: &'static str,
    pub user_safe_message: &'static str,
    pub placeholder_only: bool,
    pub stdout_capture_active: bool,
    pub stderr_capture_active: bool,
    pub live_stream_attached: bool,
    pub raw_output_exposed: bool,
    pub sanitized_summary_only: bool,
    pub redacts_private_paths: bool,
    pub redacts_secrets: bool,
    pub authorizes_readiness: bool,
    pub authorizes_browsing: bool,
    pub binary_executed: bool,
    pub process_spawned: bool,
    pub process_id_assigned: bool,
    pub stdout_streamed: bool,
    pub stderr_streamed: bool,
    pub process_output_parsed: bool,
    pub bootstrap_progress_parsed: bool,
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
pub struct TorRuntimePrivateAlphaStdoutStderrCaptureSanitizedSummary {
    pub non_live_sample_only: bool,
    pub sanitized_summary: &'static str,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorRuntimePrivateAlphaStdoutStderrCaptureDiagnostics {
    pub tor_private_alpha_stdout_stderr_capture_enabled: bool,
    pub tor_private_alpha_stdout_stderr_capture_enabled_by_default: bool,
    pub tor_private_alpha_stdout_stderr_capture_diagnostics_only: bool,
    pub tor_private_alpha_stdout_stderr_capture_state: &'static str,
    pub tor_private_alpha_stdout_stderr_capture_decision: &'static str,
    pub tor_private_alpha_stdout_stderr_capture_requires_explicit_opt_in: bool,
    pub tor_private_alpha_stdout_stderr_capture_requires_process_handle_lifecycle: bool,
    pub tor_private_alpha_stdout_stderr_capture_requires_local_process_spawn_opt_in: bool,
    pub tor_private_alpha_stdout_stderr_capture_requires_implementation_gate: bool,
    pub tor_private_alpha_stdout_stderr_capture_requires_future_live_spawn_branch: bool,
    pub tor_private_alpha_stdout_capture_active_by_default: bool,
    pub tor_private_alpha_stderr_capture_active_by_default: bool,
    pub tor_private_alpha_output_capture_live_stream_attached: bool,
    pub tor_private_alpha_output_capture_raw_output_exposed: bool,
    pub tor_private_alpha_output_capture_sanitized_summary_only: bool,
    pub tor_private_alpha_output_capture_redacts_private_paths: bool,
    pub tor_private_alpha_output_capture_redacts_secrets: bool,
    pub tor_private_alpha_output_capture_authorizes_readiness: bool,
    pub tor_private_alpha_output_capture_authorizes_browsing: bool,
    pub tor_private_alpha_stdout_stderr_capture_future_branch_recommendation: &'static str,
    pub tor_binary_executed: bool,
    pub tor_process_spawned: bool,
    pub tor_process_id_assigned: bool,
    pub tor_process_stdout_streamed: bool,
    pub tor_process_stderr_streamed: bool,
    pub tor_process_output_parsed: bool,
    pub tor_bootstrap_progress_parsed: bool,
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
    pub tor_upstream_stdout_stderr_capture_prerequisites_met: bool,
    pub tor_private_alpha_stdout_stderr_capture_check_command: &'static str,
}

impl TorRuntimePrivateAlphaStdoutStderrCaptureDiagnostics {
    pub fn scaffold_defaults() -> Self {
        plan_tor_runtime_private_alpha_stdout_stderr_capture()
    }

    pub fn is_stdout_stderr_capture_inert_by_default(&self) -> bool {
        self.tor_private_alpha_stdout_stderr_capture_enabled
            && !self.tor_private_alpha_stdout_stderr_capture_enabled_by_default
            && self.tor_private_alpha_stdout_stderr_capture_diagnostics_only
            && self.tor_private_alpha_stdout_stderr_capture_requires_explicit_opt_in
            && self.tor_private_alpha_stdout_stderr_capture_requires_process_handle_lifecycle
            && self.tor_private_alpha_stdout_stderr_capture_requires_local_process_spawn_opt_in
            && self.tor_private_alpha_stdout_stderr_capture_requires_implementation_gate
            && self.tor_private_alpha_stdout_stderr_capture_requires_future_live_spawn_branch
            && !self.tor_private_alpha_stdout_capture_active_by_default
            && !self.tor_private_alpha_stderr_capture_active_by_default
            && !self.tor_private_alpha_output_capture_live_stream_attached
            && !self.tor_private_alpha_output_capture_raw_output_exposed
            && self.tor_private_alpha_output_capture_sanitized_summary_only
            && self.tor_private_alpha_output_capture_redacts_private_paths
            && self.tor_private_alpha_output_capture_redacts_secrets
            && !self.tor_private_alpha_output_capture_authorizes_readiness
            && !self.tor_private_alpha_output_capture_authorizes_browsing
            && !self.tor_binary_executed
            && !self.tor_process_spawned
            && !self.tor_process_id_assigned
            && !self.tor_process_stdout_streamed
            && !self.tor_process_stderr_streamed
            && !self.tor_process_output_parsed
            && !self.tor_bootstrap_progress_parsed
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
            && self.tor_upstream_stdout_stderr_capture_prerequisites_met
    }

    pub fn stdout_stderr_capture_blocks_capture_and_not_ready_for_bootstrap(&self) -> bool {
        self.tor_upstream_stdout_stderr_capture_prerequisites_met
            && !self.tor_private_alpha_stdout_capture_active_by_default
            && !self.tor_private_alpha_stderr_capture_active_by_default
            && !self.tor_private_alpha_output_capture_live_stream_attached
            && !self.tor_private_alpha_output_capture_authorizes_readiness
            && !self.tor_private_alpha_output_capture_authorizes_browsing
            && !self.tor_process_stdout_streamed
            && !self.tor_process_stderr_streamed
            && !self.tor_process_output_parsed
            && !self.tor_bootstrap_progress_parsed
            && !self.tor_readiness_derived_from_live_output
            && (self.tor_private_alpha_stdout_stderr_capture_decision
                == "not_ready_for_bootstrap_parsing"
                || self.tor_private_alpha_stdout_stderr_capture_decision
                    == "stdout_stderr_capture_scaffold_only"
                || self.tor_private_alpha_stdout_stderr_capture_decision
                    == "explicit_opt_in_required"
                || self.tor_private_alpha_stdout_stderr_capture_decision
                    == "future_live_spawn_branch_required"
                || self.tor_private_alpha_stdout_stderr_capture_decision
                    == "not_ready_for_browsing")
    }
}

pub struct TorRuntimePrivateAlphaStdoutStderrCaptureScaffold;

impl TorRuntimePrivateAlphaStdoutStderrCaptureScaffold {
    pub fn evaluate_tor_private_alpha_stdout_stderr_capture_placeholder(
    ) -> TorRuntimePrivateAlphaStdoutStderrCapturePlaceholderResult {
        capture_scaffold_only_result(
            TorRuntimePrivateAlphaStdoutStderrCaptureState::StdoutStderrCaptureScaffoldOnly,
            TorRuntimePrivateAlphaStdoutStderrCaptureDecision::StdoutStderrCaptureScaffoldOnly,
            TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::ManualValidationRequired,
            "tor_private_alpha_stdout_stderr_capture_scaffold_only",
            "Private-alpha stdout/stderr capture scaffold is diagnostics-only and disabled by default.",
        )
    }

    pub fn evaluate_tor_private_alpha_stdout_stderr_capture_prerequisites_placeholder(
    ) -> TorRuntimePrivateAlphaStdoutStderrCapturePlaceholderResult {
        capture_scaffold_only_result(
            TorRuntimePrivateAlphaStdoutStderrCaptureState::ExplicitOptInRequired,
            TorRuntimePrivateAlphaStdoutStderrCaptureDecision::ExplicitOptInRequired,
            TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::ManualValidationRequired,
            "tor_private_alpha_stdout_stderr_capture_prerequisites_required",
            "Stdout/stderr capture requires explicit private-alpha opt-in and upstream gates.",
        )
    }

    pub fn evaluate_tor_private_alpha_stdout_stderr_capture_ci_inertness_placeholder(
    ) -> TorRuntimePrivateAlphaStdoutStderrCapturePlaceholderResult {
        capture_scaffold_only_result(
            TorRuntimePrivateAlphaStdoutStderrCaptureState::InertInCi,
            TorRuntimePrivateAlphaStdoutStderrCaptureDecision::Deny,
            TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::Blocked,
            "tor_private_alpha_stdout_stderr_capture_inert_in_ci",
            "Stdout/stderr capture remains inert in CI and default runtime.",
        )
    }

    pub fn evaluate_tor_private_alpha_stdout_stderr_capture_redaction_placeholder(
    ) -> TorRuntimePrivateAlphaStdoutStderrCapturePlaceholderResult {
        capture_scaffold_only_result(
            TorRuntimePrivateAlphaStdoutStderrCaptureState::OutputCaptureInactiveByDefault,
            TorRuntimePrivateAlphaStdoutStderrCaptureDecision::NotReadyForBootstrapParsing,
            TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::NotReadyForLiveSpawn,
            "tor_private_alpha_stdout_stderr_capture_redaction_modeled",
            "Future output capture prefers sanitized summaries; raw private paths and secrets are redacted.",
        )
    }

    pub fn evaluate_tor_private_alpha_stdout_stderr_capture_unlock_placeholder(
    ) -> TorRuntimePrivateAlphaStdoutStderrCapturePlaceholderResult {
        capture_scaffold_only_result(
            TorRuntimePrivateAlphaStdoutStderrCaptureState::OutputCaptureInactiveByDefault,
            TorRuntimePrivateAlphaStdoutStderrCaptureDecision::Deny,
            TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::Blocked,
            "tor_private_alpha_stdout_stderr_capture_unlock_denied",
            "Stdout/stderr capture does not unlock CEF proxy apply, readiness, or external browsing.",
        )
    }
}

fn capture_scaffold_only_result(
    state: TorRuntimePrivateAlphaStdoutStderrCaptureState,
    decision: TorRuntimePrivateAlphaStdoutStderrCaptureDecision,
    future_branch_recommendation: TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation,
    reason_code: &'static str,
    user_safe_message: &'static str,
) -> TorRuntimePrivateAlphaStdoutStderrCapturePlaceholderResult {
    TorRuntimePrivateAlphaStdoutStderrCapturePlaceholderResult {
        state,
        decision,
        future_branch_recommendation,
        reason_code,
        user_safe_message,
        placeholder_only: true,
        stdout_capture_active: false,
        stderr_capture_active: false,
        live_stream_attached: false,
        raw_output_exposed: false,
        sanitized_summary_only: true,
        redacts_private_paths: true,
        redacts_secrets: true,
        authorizes_readiness: false,
        authorizes_browsing: false,
        binary_executed: false,
        process_spawned: false,
        process_id_assigned: false,
        stdout_streamed: false,
        stderr_streamed: false,
        process_output_parsed: false,
        bootstrap_progress_parsed: false,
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

fn derive_capture_state(
    explicit_opt_in: bool,
    all_met: bool,
    capture_inactive: bool,
) -> TorRuntimePrivateAlphaStdoutStderrCaptureState {
    if !all_met {
        return TorRuntimePrivateAlphaStdoutStderrCaptureState::NotReadyForBootstrapParsing;
    }
    if !explicit_opt_in {
        return TorRuntimePrivateAlphaStdoutStderrCaptureState::StdoutStderrCaptureScaffoldOnly;
    }
    if capture_inactive {
        return TorRuntimePrivateAlphaStdoutStderrCaptureState::FutureLiveSpawnBranchRequired;
    }
    TorRuntimePrivateAlphaStdoutStderrCaptureState::NotReadyForBrowsing
}

fn derive_future_branch_recommendation(
    explicit_opt_in: bool,
    all_met: bool,
    capture_inactive: bool,
) -> TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation {
    if !all_met {
        return TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::NotReadyForLiveSpawn;
    }
    if !explicit_opt_in {
        return TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::ManualValidationRequired;
    }
    if capture_inactive {
        return TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::FutureLiveSpawnRequiresExplicitBranch;
    }
    TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::NotReadyForLiveSpawn
}

/// Returns a sanitized summary from static fake samples only — not live Tor output.
pub fn sanitized_fake_non_live_tor_output_summary(
) -> TorRuntimePrivateAlphaStdoutStderrCaptureSanitizedSummary {
    TorRuntimePrivateAlphaStdoutStderrCaptureSanitizedSummary {
        non_live_sample_only: true,
        sanitized_summary: "scaffold_only: output capture inactive; fake non-live samples only",
    }
}

/// Plans private-alpha stdout/stderr capture labels without attaching to a real process.
pub fn plan_tor_runtime_private_alpha_stdout_stderr_capture(
) -> TorRuntimePrivateAlphaStdoutStderrCaptureDiagnostics {
    let lifecycle = plan_tor_runtime_private_alpha_process_handle_lifecycle();

    let process_handle_lifecycle_met = lifecycle
        .tor_upstream_process_handle_lifecycle_prerequisites_met
        && DEFAULT_TOR_PRIVATE_ALPHA_STDOUT_STDERR_CAPTURE_REQUIRES_PROCESS_HANDLE_LIFECYCLE;
    let local_spawn_opt_in_met = lifecycle
        .tor_private_alpha_process_handle_lifecycle_requires_local_process_spawn_opt_in
        && lifecycle.tor_upstream_process_handle_lifecycle_prerequisites_met
        && DEFAULT_TOR_PRIVATE_ALPHA_STDOUT_STDERR_CAPTURE_REQUIRES_LOCAL_PROCESS_SPAWN_OPT_IN;
    let implementation_gate_met = lifecycle
        .tor_private_alpha_process_handle_lifecycle_requires_implementation_gate
        && lifecycle.tor_upstream_process_handle_lifecycle_prerequisites_met
        && DEFAULT_TOR_PRIVATE_ALPHA_STDOUT_STDERR_CAPTURE_REQUIRES_IMPLEMENTATION_GATE;
    let future_branch_met =
        DEFAULT_TOR_PRIVATE_ALPHA_STDOUT_STDERR_CAPTURE_REQUIRES_FUTURE_LIVE_SPAWN_BRANCH;

    let all_met = process_handle_lifecycle_met
        && local_spawn_opt_in_met
        && implementation_gate_met
        && future_branch_met;

    let explicit_opt_in = tor_runtime_tests_enabled();
    let capture_inactive = !DEFAULT_TOR_PRIVATE_ALPHA_STDOUT_CAPTURE_ACTIVE_BY_DEFAULT
        && !DEFAULT_TOR_PRIVATE_ALPHA_STDERR_CAPTURE_ACTIVE_BY_DEFAULT;
    let state = derive_capture_state(explicit_opt_in, all_met, capture_inactive);
    let future_branch =
        derive_future_branch_recommendation(explicit_opt_in, all_met, capture_inactive);

    TorRuntimePrivateAlphaStdoutStderrCaptureDiagnostics {
        tor_private_alpha_stdout_stderr_capture_enabled:
            DEFAULT_TOR_PRIVATE_ALPHA_STDOUT_STDERR_CAPTURE_ENABLED,
        tor_private_alpha_stdout_stderr_capture_enabled_by_default:
            DEFAULT_TOR_PRIVATE_ALPHA_STDOUT_STDERR_CAPTURE_ENABLED_BY_DEFAULT,
        tor_private_alpha_stdout_stderr_capture_diagnostics_only:
            DEFAULT_TOR_PRIVATE_ALPHA_STDOUT_STDERR_CAPTURE_DIAGNOSTICS_ONLY,
        tor_private_alpha_stdout_stderr_capture_state: if !explicit_opt_in && all_met {
            DEFAULT_TOR_PRIVATE_ALPHA_STDOUT_STDERR_CAPTURE_STATE
        } else {
            state.as_str()
        },
        tor_private_alpha_stdout_stderr_capture_decision:
            DEFAULT_TOR_PRIVATE_ALPHA_STDOUT_STDERR_CAPTURE_DECISION,
        tor_private_alpha_stdout_stderr_capture_requires_explicit_opt_in:
            DEFAULT_TOR_PRIVATE_ALPHA_STDOUT_STDERR_CAPTURE_REQUIRES_EXPLICIT_OPT_IN,
        tor_private_alpha_stdout_stderr_capture_requires_process_handle_lifecycle:
            DEFAULT_TOR_PRIVATE_ALPHA_STDOUT_STDERR_CAPTURE_REQUIRES_PROCESS_HANDLE_LIFECYCLE,
        tor_private_alpha_stdout_stderr_capture_requires_local_process_spawn_opt_in:
            DEFAULT_TOR_PRIVATE_ALPHA_STDOUT_STDERR_CAPTURE_REQUIRES_LOCAL_PROCESS_SPAWN_OPT_IN,
        tor_private_alpha_stdout_stderr_capture_requires_implementation_gate:
            DEFAULT_TOR_PRIVATE_ALPHA_STDOUT_STDERR_CAPTURE_REQUIRES_IMPLEMENTATION_GATE,
        tor_private_alpha_stdout_stderr_capture_requires_future_live_spawn_branch:
            DEFAULT_TOR_PRIVATE_ALPHA_STDOUT_STDERR_CAPTURE_REQUIRES_FUTURE_LIVE_SPAWN_BRANCH,
        tor_private_alpha_stdout_capture_active_by_default:
            DEFAULT_TOR_PRIVATE_ALPHA_STDOUT_CAPTURE_ACTIVE_BY_DEFAULT,
        tor_private_alpha_stderr_capture_active_by_default:
            DEFAULT_TOR_PRIVATE_ALPHA_STDERR_CAPTURE_ACTIVE_BY_DEFAULT,
        tor_private_alpha_output_capture_live_stream_attached:
            DEFAULT_TOR_PRIVATE_ALPHA_OUTPUT_CAPTURE_LIVE_STREAM_ATTACHED,
        tor_private_alpha_output_capture_raw_output_exposed:
            DEFAULT_TOR_PRIVATE_ALPHA_OUTPUT_CAPTURE_RAW_OUTPUT_EXPOSED,
        tor_private_alpha_output_capture_sanitized_summary_only:
            DEFAULT_TOR_PRIVATE_ALPHA_OUTPUT_CAPTURE_SANITIZED_SUMMARY_ONLY,
        tor_private_alpha_output_capture_redacts_private_paths:
            DEFAULT_TOR_PRIVATE_ALPHA_OUTPUT_CAPTURE_REDACTS_PRIVATE_PATHS,
        tor_private_alpha_output_capture_redacts_secrets:
            DEFAULT_TOR_PRIVATE_ALPHA_OUTPUT_CAPTURE_REDACTS_SECRETS,
        tor_private_alpha_output_capture_authorizes_readiness:
            DEFAULT_TOR_PRIVATE_ALPHA_OUTPUT_CAPTURE_AUTHORIZES_READINESS,
        tor_private_alpha_output_capture_authorizes_browsing:
            DEFAULT_TOR_PRIVATE_ALPHA_OUTPUT_CAPTURE_AUTHORIZES_BROWSING,
        tor_private_alpha_stdout_stderr_capture_future_branch_recommendation: if !explicit_opt_in {
            DEFAULT_TOR_PRIVATE_ALPHA_STDOUT_STDERR_CAPTURE_FUTURE_BRANCH_RECOMMENDATION
        } else {
            future_branch.as_str()
        },
        tor_binary_executed: DEFAULT_TOR_BINARY_EXECUTED,
        tor_process_spawned: DEFAULT_TOR_PROCESS_SPAWNED,
        tor_process_id_assigned: DEFAULT_TOR_PROCESS_ID_ASSIGNED,
        tor_process_stdout_streamed: DEFAULT_TOR_PROCESS_STDOUT_STREAMED,
        tor_process_stderr_streamed: DEFAULT_TOR_PROCESS_STDERR_STREAMED,
        tor_process_output_parsed: DEFAULT_TOR_PROCESS_OUTPUT_PARSED,
        tor_bootstrap_progress_parsed: DEFAULT_TOR_BOOTSTRAP_PROGRESS_PARSED,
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
        tor_upstream_stdout_stderr_capture_prerequisites_met: all_met,
        tor_private_alpha_stdout_stderr_capture_check_command:
            DEFAULT_TOR_PRIVATE_ALPHA_STDOUT_STDERR_CAPTURE_CHECK_COMMAND,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_env_lock::ClearedTorRuntimeTestEnv;

    #[test]
    fn stdout_stderr_capture_remains_inert_by_default() {
        let _env = ClearedTorRuntimeTestEnv::new();

        let capture = TorRuntimePrivateAlphaStdoutStderrCaptureDiagnostics::scaffold_defaults();
        assert!(capture.is_stdout_stderr_capture_inert_by_default());
        assert!(capture.stdout_stderr_capture_blocks_capture_and_not_ready_for_bootstrap());
        assert!(!capture.tor_private_alpha_stdout_stderr_capture_enabled_by_default);
        assert!(capture.tor_private_alpha_stdout_stderr_capture_diagnostics_only);
        assert!(capture.tor_private_alpha_stdout_stderr_capture_requires_explicit_opt_in);
        assert!(capture.tor_private_alpha_stdout_stderr_capture_requires_process_handle_lifecycle);
        assert!(
            capture.tor_private_alpha_stdout_stderr_capture_requires_local_process_spawn_opt_in
        );
        assert!(capture.tor_private_alpha_stdout_stderr_capture_requires_implementation_gate);
        assert!(capture.tor_private_alpha_stdout_stderr_capture_requires_future_live_spawn_branch);
        assert!(!capture.tor_private_alpha_stdout_capture_active_by_default);
        assert!(!capture.tor_private_alpha_stderr_capture_active_by_default);
        assert!(!capture.tor_private_alpha_output_capture_live_stream_attached);
        assert!(!capture.tor_private_alpha_output_capture_raw_output_exposed);
        assert!(capture.tor_private_alpha_output_capture_sanitized_summary_only);
        assert!(capture.tor_private_alpha_output_capture_redacts_private_paths);
        assert!(capture.tor_private_alpha_output_capture_redacts_secrets);
        assert!(!capture.tor_private_alpha_output_capture_authorizes_readiness);
        assert!(!capture.tor_private_alpha_output_capture_authorizes_browsing);
        assert!(!capture.tor_binary_executed);
        assert!(!capture.tor_process_spawned);
        assert!(!capture.tor_process_id_assigned);
        assert!(!capture.tor_process_stdout_streamed);
        assert!(!capture.tor_process_stderr_streamed);
        assert!(!capture.tor_process_output_parsed);
        assert!(!capture.tor_bootstrap_progress_parsed);
        assert!(!capture.tor_readiness_derived_from_live_process);
        assert!(!capture.tor_readiness_derived_from_live_output);
        assert!(!capture.tor_control_port_used);
        assert!(!capture.tor_control_port_queried);
        assert!(!capture.tor_socks_port_probed);
        assert!(!capture.cef_proxy_apply_performed);
        assert!(!capture.external_browsing_unlocked);
        assert!(capture.tor_upstream_stdout_stderr_capture_prerequisites_met);
        assert_eq!(
            capture.tor_private_alpha_stdout_stderr_capture_state,
            "stdout_stderr_capture_scaffold_only"
        );
        assert_eq!(
            capture.tor_private_alpha_stdout_stderr_capture_decision,
            "stdout_stderr_capture_scaffold_only"
        );
        assert_eq!(
            capture.tor_private_alpha_stdout_stderr_capture_future_branch_recommendation,
            "manual_validation_required"
        );
        assert_eq!(
            capture.tor_private_alpha_stdout_stderr_capture_check_command,
            "tor-runtime-private-alpha-stdout-stderr-capture-check"
        );

        let summary = sanitized_fake_non_live_tor_output_summary();
        assert!(summary.non_live_sample_only);
        assert!(FAKE_NON_LIVE_TOR_STDOUT_SAMPLE.contains("FAKE_NON_LIVE_SAMPLE"));
        assert!(FAKE_NON_LIVE_TOR_STDERR_SAMPLE.contains("FAKE_NON_LIVE_SAMPLE"));
    }

    #[test]
    fn placeholder_evaluators_remain_capture_scaffold_only_without_streaming() {
        let capture = TorRuntimePrivateAlphaStdoutStderrCaptureScaffold::evaluate_tor_private_alpha_stdout_stderr_capture_placeholder();
        assert!(!capture.live_stream_attached);
        assert!(!capture.raw_output_exposed);
        assert!(capture.sanitized_summary_only);
        assert!(capture.redacts_private_paths);
        assert!(capture.redacts_secrets);
        assert!(!capture.stdout_streamed);
        assert_eq!(
            capture.state.as_str(),
            "stdout_stderr_capture_scaffold_only"
        );

        let redaction = TorRuntimePrivateAlphaStdoutStderrCaptureScaffold::evaluate_tor_private_alpha_stdout_stderr_capture_redaction_placeholder();
        assert!(redaction.redacts_private_paths);
        assert!(redaction.redacts_secrets);
        assert_eq!(
            redaction.decision.as_str(),
            "not_ready_for_bootstrap_parsing"
        );

        let unlock = TorRuntimePrivateAlphaStdoutStderrCaptureScaffold::evaluate_tor_private_alpha_stdout_stderr_capture_unlock_placeholder();
        assert!(!unlock.authorizes_browsing);
        assert!(!unlock.authorizes_readiness);
    }

    #[test]
    fn stdout_stderr_capture_remains_blocked_when_opted_in() {
        let _env = ClearedTorRuntimeTestEnv::new();
        std::env::set_var("LTOR_RUN_TOR_RUNTIME_TESTS", "1");

        let capture = plan_tor_runtime_private_alpha_stdout_stderr_capture();
        assert!(capture.tor_upstream_stdout_stderr_capture_prerequisites_met);
        assert!(!capture.tor_private_alpha_stdout_capture_active_by_default);
        assert!(!capture.tor_private_alpha_stderr_capture_active_by_default);
        assert!(!capture.tor_process_stdout_streamed);
        assert!(!capture.tor_readiness_derived_from_live_output);
        assert_eq!(
            capture.tor_private_alpha_stdout_stderr_capture_decision,
            "stdout_stderr_capture_scaffold_only"
        );
        assert_eq!(
            capture.tor_private_alpha_stdout_stderr_capture_state,
            "future_live_spawn_branch_required"
        );

        std::env::remove_var("LTOR_RUN_TOR_RUNTIME_TESTS");
    }
}
