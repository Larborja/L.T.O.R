//! Tor runtime private-alpha readiness-from-bootstrap scaffold (diagnostics/check-only).
//!
//! Models future Tor readiness derivation from bootstrap progress using sanitized, fake,
//! non-live parser output only. Does not derive readiness from a live process, live stdout/stderr,
//! control port, SOCKS probe, network request, DNS test, leak test, CEF proxy apply, or browsing
//! unlock in CI/default runtime.

use ltor_core::{
    DEFAULT_CEF_PROXY_APPLY_PERFORMED, DEFAULT_CLEARNET_FALLBACK_ALLOWED,
    DEFAULT_PROXY_BYPASS_ALLOWED, DEFAULT_TOR_BINARY_EXECUTED,
    DEFAULT_TOR_BOOTSTRAP_PROGRESS_PARSED_FROM_LIVE_OUTPUT, DEFAULT_TOR_CONTROL_PORT_QUERIED,
    DEFAULT_TOR_CONTROL_PORT_USED, DEFAULT_TOR_DNS_LEAK_TEST_PERFORMED,
    DEFAULT_TOR_LAUNCH_NETWORK_VALIDATION_PERFORMED, DEFAULT_TOR_LAUNCH_UNLOCKS_EXTERNAL_BROWSING,
    DEFAULT_TOR_MANUAL_LAUNCH_DNS_LEAK_WARNING_PRESENT,
    DEFAULT_TOR_PRIVATE_ALPHA_READINESS_FROM_BOOTSTRAP_AUTHORIZES_BROWSING,
    DEFAULT_TOR_PRIVATE_ALPHA_READINESS_FROM_BOOTSTRAP_AUTHORIZES_CEF_PROXY_APPLY,
    DEFAULT_TOR_PRIVATE_ALPHA_READINESS_FROM_BOOTSTRAP_CHECK_COMMAND,
    DEFAULT_TOR_PRIVATE_ALPHA_READINESS_FROM_BOOTSTRAP_DECISION,
    DEFAULT_TOR_PRIVATE_ALPHA_READINESS_FROM_BOOTSTRAP_DIAGNOSTICS_ONLY,
    DEFAULT_TOR_PRIVATE_ALPHA_READINESS_FROM_BOOTSTRAP_ENABLED,
    DEFAULT_TOR_PRIVATE_ALPHA_READINESS_FROM_BOOTSTRAP_ENABLED_BY_DEFAULT,
    DEFAULT_TOR_PRIVATE_ALPHA_READINESS_FROM_BOOTSTRAP_FAKE_READINESS_INFORMATIONAL_ONLY,
    DEFAULT_TOR_PRIVATE_ALPHA_READINESS_FROM_BOOTSTRAP_FUTURE_BRANCH_RECOMMENDATION,
    DEFAULT_TOR_PRIVATE_ALPHA_READINESS_FROM_BOOTSTRAP_LIVE_OUTPUT_PARSED,
    DEFAULT_TOR_PRIVATE_ALPHA_READINESS_FROM_BOOTSTRAP_LIVE_OUTPUT_STREAM_ATTACHED,
    DEFAULT_TOR_PRIVATE_ALPHA_READINESS_FROM_BOOTSTRAP_LIVE_PROCESS_USED,
    DEFAULT_TOR_PRIVATE_ALPHA_READINESS_FROM_BOOTSTRAP_LIVE_READINESS_AVAILABLE,
    DEFAULT_TOR_PRIVATE_ALPHA_READINESS_FROM_BOOTSTRAP_REQUIRES_BOOTSTRAP_PROGRESS_PARSER,
    DEFAULT_TOR_PRIVATE_ALPHA_READINESS_FROM_BOOTSTRAP_REQUIRES_EXPLICIT_OPT_IN,
    DEFAULT_TOR_PRIVATE_ALPHA_READINESS_FROM_BOOTSTRAP_REQUIRES_FUTURE_LIVE_SPAWN_BRANCH,
    DEFAULT_TOR_PRIVATE_ALPHA_READINESS_FROM_BOOTSTRAP_REQUIRES_IMPLEMENTATION_GATE,
    DEFAULT_TOR_PRIVATE_ALPHA_READINESS_FROM_BOOTSTRAP_REQUIRES_LOCAL_PROCESS_SPAWN_OPT_IN,
    DEFAULT_TOR_PRIVATE_ALPHA_READINESS_FROM_BOOTSTRAP_REQUIRES_PROCESS_HANDLE_LIFECYCLE,
    DEFAULT_TOR_PRIVATE_ALPHA_READINESS_FROM_BOOTSTRAP_REQUIRES_STDOUT_STDERR_CAPTURE,
    DEFAULT_TOR_PRIVATE_ALPHA_READINESS_FROM_BOOTSTRAP_STATE,
    DEFAULT_TOR_PRIVATE_ALPHA_READINESS_FROM_BOOTSTRAP_USES_FAKE_NON_LIVE_SAMPLES_ONLY,
    DEFAULT_TOR_PROCESS_ID_ASSIGNED, DEFAULT_TOR_PROCESS_OUTPUT_PARSED,
    DEFAULT_TOR_PROCESS_SPAWNED, DEFAULT_TOR_PROCESS_STDERR_STREAMED,
    DEFAULT_TOR_PROCESS_STDOUT_STREAMED, DEFAULT_TOR_READINESS_DERIVED_FROM_LIVE_OUTPUT,
    DEFAULT_TOR_READINESS_DERIVED_FROM_LIVE_PROCESS, DEFAULT_TOR_SOCKS_PORT_PROBED,
};

use crate::{
    parse_fake_non_live_tor_bootstrap_progress_line,
    plan_tor_runtime_private_alpha_bootstrap_progress_parser, tor_runtime_tests_enabled,
    TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation,
    FAKE_NON_LIVE_TOR_BOOTSTRAP_PROGRESS_COMPLETE_SAMPLE,
    FAKE_NON_LIVE_TOR_BOOTSTRAP_PROGRESS_SAMPLE, FAKE_NON_LIVE_TOR_BOOTSTRAP_PROGRESS_ZERO_SAMPLE,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorRuntimePrivateAlphaReadinessFromBootstrapState {
    ReadinessFromBootstrapScaffoldOnly,
    FakeNonLiveReadinessOnly,
    ExplicitOptInRequired,
    FutureLiveSpawnBranchRequired,
    NotLiveReady,
    NotReadyForBrowsing,
    InertInCi,
    Unknown,
}

impl TorRuntimePrivateAlphaReadinessFromBootstrapState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::ReadinessFromBootstrapScaffoldOnly => "readiness_from_bootstrap_scaffold_only",
            Self::FakeNonLiveReadinessOnly => "fake_non_live_readiness_only",
            Self::ExplicitOptInRequired => "explicit_opt_in_required",
            Self::FutureLiveSpawnBranchRequired => "future_live_spawn_branch_required",
            Self::NotLiveReady => "not_live_ready",
            Self::NotReadyForBrowsing => "not_ready_for_browsing",
            Self::InertInCi => "inert_in_ci",
            Self::Unknown => "unknown",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorRuntimePrivateAlphaReadinessFromBootstrapDecision {
    Deny,
    Block,
    ReadinessFromBootstrapScaffoldOnly,
    FakeNonLiveReadinessOnly,
    ExplicitOptInRequired,
    FutureLiveSpawnBranchRequired,
    NotLiveReady,
    NotReadyForBrowsing,
}

impl TorRuntimePrivateAlphaReadinessFromBootstrapDecision {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Deny => "deny",
            Self::Block => "block",
            Self::ReadinessFromBootstrapScaffoldOnly => "readiness_from_bootstrap_scaffold_only",
            Self::FakeNonLiveReadinessOnly => "fake_non_live_readiness_only",
            Self::ExplicitOptInRequired => "explicit_opt_in_required",
            Self::FutureLiveSpawnBranchRequired => "future_live_spawn_branch_required",
            Self::NotLiveReady => "not_live_ready",
            Self::NotReadyForBrowsing => "not_ready_for_browsing",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FakeNonLiveBootstrapReadinessLabel {
    NotReady,
    SampleReadyOnly,
    WouldBeReadyIfLiveValidated,
}

impl FakeNonLiveBootstrapReadinessLabel {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::NotReady => "not_ready",
            Self::SampleReadyOnly => "sample_ready_only",
            Self::WouldBeReadyIfLiveValidated => "would_be_ready_if_live_validated",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FakeNonLiveBootstrapReadinessEvaluation {
    pub progress: Option<u8>,
    pub label: FakeNonLiveBootstrapReadinessLabel,
    pub fake_readiness_informational_only: bool,
    pub live_readiness_available: bool,
    pub authorizes_browsing: bool,
    pub authorizes_cef_proxy_apply: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorRuntimePrivateAlphaReadinessFromBootstrapPlaceholderResult {
    pub state: TorRuntimePrivateAlphaReadinessFromBootstrapState,
    pub decision: TorRuntimePrivateAlphaReadinessFromBootstrapDecision,
    pub future_branch_recommendation: TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation,
    pub reason_code: &'static str,
    pub user_safe_message: &'static str,
    pub placeholder_only: bool,
    pub uses_fake_non_live_samples_only: bool,
    pub live_output_stream_attached: bool,
    pub live_output_parsed: bool,
    pub live_process_used: bool,
    pub live_readiness_available: bool,
    pub fake_readiness_informational_only: bool,
    pub authorizes_browsing: bool,
    pub authorizes_cef_proxy_apply: bool,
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
pub struct TorRuntimePrivateAlphaReadinessFromBootstrapDiagnostics {
    pub tor_private_alpha_readiness_from_bootstrap_enabled: bool,
    pub tor_private_alpha_readiness_from_bootstrap_enabled_by_default: bool,
    pub tor_private_alpha_readiness_from_bootstrap_diagnostics_only: bool,
    pub tor_private_alpha_readiness_from_bootstrap_state: &'static str,
    pub tor_private_alpha_readiness_from_bootstrap_decision: &'static str,
    pub tor_private_alpha_readiness_from_bootstrap_requires_explicit_opt_in: bool,
    pub tor_private_alpha_readiness_from_bootstrap_requires_bootstrap_progress_parser: bool,
    pub tor_private_alpha_readiness_from_bootstrap_requires_stdout_stderr_capture: bool,
    pub tor_private_alpha_readiness_from_bootstrap_requires_process_handle_lifecycle: bool,
    pub tor_private_alpha_readiness_from_bootstrap_requires_local_process_spawn_opt_in: bool,
    pub tor_private_alpha_readiness_from_bootstrap_requires_implementation_gate: bool,
    pub tor_private_alpha_readiness_from_bootstrap_requires_future_live_spawn_branch: bool,
    pub tor_private_alpha_readiness_from_bootstrap_uses_fake_non_live_samples_only: bool,
    pub tor_private_alpha_readiness_from_bootstrap_live_output_stream_attached: bool,
    pub tor_private_alpha_readiness_from_bootstrap_live_output_parsed: bool,
    pub tor_private_alpha_readiness_from_bootstrap_live_process_used: bool,
    pub tor_private_alpha_readiness_from_bootstrap_live_readiness_available: bool,
    pub tor_private_alpha_readiness_from_bootstrap_fake_readiness_informational_only: bool,
    pub tor_private_alpha_readiness_from_bootstrap_authorizes_browsing: bool,
    pub tor_private_alpha_readiness_from_bootstrap_authorizes_cef_proxy_apply: bool,
    pub tor_private_alpha_readiness_from_bootstrap_future_branch_recommendation: &'static str,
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
    pub tor_upstream_readiness_from_bootstrap_prerequisites_met: bool,
    pub tor_private_alpha_readiness_from_bootstrap_check_command: &'static str,
}

impl TorRuntimePrivateAlphaReadinessFromBootstrapDiagnostics {
    pub fn scaffold_defaults() -> Self {
        plan_tor_runtime_private_alpha_readiness_from_bootstrap()
    }

    pub fn is_readiness_from_bootstrap_inert_by_default(&self) -> bool {
        self.tor_private_alpha_readiness_from_bootstrap_enabled
            && !self.tor_private_alpha_readiness_from_bootstrap_enabled_by_default
            && self.tor_private_alpha_readiness_from_bootstrap_diagnostics_only
            && self.tor_private_alpha_readiness_from_bootstrap_requires_explicit_opt_in
            && self.tor_private_alpha_readiness_from_bootstrap_requires_bootstrap_progress_parser
            && self.tor_private_alpha_readiness_from_bootstrap_requires_stdout_stderr_capture
            && self.tor_private_alpha_readiness_from_bootstrap_requires_process_handle_lifecycle
            && self.tor_private_alpha_readiness_from_bootstrap_requires_local_process_spawn_opt_in
            && self.tor_private_alpha_readiness_from_bootstrap_requires_implementation_gate
            && self.tor_private_alpha_readiness_from_bootstrap_requires_future_live_spawn_branch
            && self.tor_private_alpha_readiness_from_bootstrap_uses_fake_non_live_samples_only
            && !self.tor_private_alpha_readiness_from_bootstrap_live_output_stream_attached
            && !self.tor_private_alpha_readiness_from_bootstrap_live_output_parsed
            && !self.tor_private_alpha_readiness_from_bootstrap_live_process_used
            && !self.tor_private_alpha_readiness_from_bootstrap_live_readiness_available
            && self.tor_private_alpha_readiness_from_bootstrap_fake_readiness_informational_only
            && !self.tor_private_alpha_readiness_from_bootstrap_authorizes_browsing
            && !self.tor_private_alpha_readiness_from_bootstrap_authorizes_cef_proxy_apply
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
            && self.tor_upstream_readiness_from_bootstrap_prerequisites_met
    }

    pub fn readiness_from_bootstrap_blocks_live_readiness_and_not_ready_for_browsing(
        &self,
    ) -> bool {
        self.tor_upstream_readiness_from_bootstrap_prerequisites_met
            && self.tor_private_alpha_readiness_from_bootstrap_uses_fake_non_live_samples_only
            && !self.tor_private_alpha_readiness_from_bootstrap_live_output_stream_attached
            && !self.tor_private_alpha_readiness_from_bootstrap_live_output_parsed
            && !self.tor_private_alpha_readiness_from_bootstrap_live_process_used
            && !self.tor_private_alpha_readiness_from_bootstrap_live_readiness_available
            && !self.tor_private_alpha_readiness_from_bootstrap_authorizes_browsing
            && !self.tor_private_alpha_readiness_from_bootstrap_authorizes_cef_proxy_apply
            && !self.tor_bootstrap_progress_parsed_from_live_output
            && !self.tor_readiness_derived_from_live_output
            && (self.tor_private_alpha_readiness_from_bootstrap_decision
                == "readiness_from_bootstrap_scaffold_only"
                || self.tor_private_alpha_readiness_from_bootstrap_decision
                    == "fake_non_live_readiness_only"
                || self.tor_private_alpha_readiness_from_bootstrap_decision
                    == "explicit_opt_in_required"
                || self.tor_private_alpha_readiness_from_bootstrap_decision
                    == "future_live_spawn_branch_required"
                || self.tor_private_alpha_readiness_from_bootstrap_decision == "not_live_ready"
                || self.tor_private_alpha_readiness_from_bootstrap_decision
                    == "not_ready_for_browsing")
    }
}

pub struct TorRuntimePrivateAlphaReadinessFromBootstrapScaffold;

impl TorRuntimePrivateAlphaReadinessFromBootstrapScaffold {
    pub fn evaluate_tor_private_alpha_readiness_from_bootstrap_placeholder(
    ) -> TorRuntimePrivateAlphaReadinessFromBootstrapPlaceholderResult {
        readiness_scaffold_only_result(
            TorRuntimePrivateAlphaReadinessFromBootstrapState::ReadinessFromBootstrapScaffoldOnly,
            TorRuntimePrivateAlphaReadinessFromBootstrapDecision::ReadinessFromBootstrapScaffoldOnly,
            TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::ManualValidationRequired,
            "tor_private_alpha_readiness_from_bootstrap_scaffold_only",
            "Private-alpha readiness-from-bootstrap scaffold is diagnostics-only and disabled by default.",
        )
    }

    pub fn evaluate_tor_private_alpha_readiness_from_bootstrap_prerequisites_placeholder(
    ) -> TorRuntimePrivateAlphaReadinessFromBootstrapPlaceholderResult {
        readiness_scaffold_only_result(
            TorRuntimePrivateAlphaReadinessFromBootstrapState::ExplicitOptInRequired,
            TorRuntimePrivateAlphaReadinessFromBootstrapDecision::ExplicitOptInRequired,
            TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::ManualValidationRequired,
            "tor_private_alpha_readiness_from_bootstrap_prerequisites_required",
            "Readiness-from-bootstrap requires explicit private-alpha opt-in and upstream gates.",
        )
    }

    pub fn evaluate_tor_private_alpha_readiness_from_bootstrap_ci_inertness_placeholder(
    ) -> TorRuntimePrivateAlphaReadinessFromBootstrapPlaceholderResult {
        readiness_scaffold_only_result(
            TorRuntimePrivateAlphaReadinessFromBootstrapState::InertInCi,
            TorRuntimePrivateAlphaReadinessFromBootstrapDecision::Deny,
            TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::Blocked,
            "tor_private_alpha_readiness_from_bootstrap_inert_in_ci",
            "Readiness-from-bootstrap remains inert in CI and default runtime.",
        )
    }

    pub fn evaluate_tor_private_alpha_readiness_from_bootstrap_fake_readiness_placeholder(
    ) -> TorRuntimePrivateAlphaReadinessFromBootstrapPlaceholderResult {
        readiness_scaffold_only_result(
            TorRuntimePrivateAlphaReadinessFromBootstrapState::FakeNonLiveReadinessOnly,
            TorRuntimePrivateAlphaReadinessFromBootstrapDecision::FakeNonLiveReadinessOnly,
            TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::NotReadyForLiveSpawn,
            "tor_private_alpha_readiness_from_bootstrap_fake_readiness_modeled",
            "Fake bootstrap readiness is informational only and does not authorize live readiness, browsing, or CEF proxy apply.",
        )
    }

    pub fn evaluate_tor_private_alpha_readiness_from_bootstrap_unlock_placeholder(
    ) -> TorRuntimePrivateAlphaReadinessFromBootstrapPlaceholderResult {
        readiness_scaffold_only_result(
            TorRuntimePrivateAlphaReadinessFromBootstrapState::NotReadyForBrowsing,
            TorRuntimePrivateAlphaReadinessFromBootstrapDecision::Deny,
            TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::Blocked,
            "tor_private_alpha_readiness_from_bootstrap_unlock_denied",
            "Readiness-from-bootstrap does not unlock CEF proxy apply, live readiness, or external browsing.",
        )
    }
}

fn readiness_scaffold_only_result(
    state: TorRuntimePrivateAlphaReadinessFromBootstrapState,
    decision: TorRuntimePrivateAlphaReadinessFromBootstrapDecision,
    future_branch_recommendation: TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation,
    reason_code: &'static str,
    user_safe_message: &'static str,
) -> TorRuntimePrivateAlphaReadinessFromBootstrapPlaceholderResult {
    TorRuntimePrivateAlphaReadinessFromBootstrapPlaceholderResult {
        state,
        decision,
        future_branch_recommendation,
        reason_code,
        user_safe_message,
        placeholder_only: true,
        uses_fake_non_live_samples_only: true,
        live_output_stream_attached: false,
        live_output_parsed: false,
        live_process_used: false,
        live_readiness_available: false,
        fake_readiness_informational_only: true,
        authorizes_browsing: false,
        authorizes_cef_proxy_apply: false,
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

fn derive_readiness_state(
    explicit_opt_in: bool,
    all_met: bool,
    fake_samples_only: bool,
) -> TorRuntimePrivateAlphaReadinessFromBootstrapState {
    if !all_met {
        return TorRuntimePrivateAlphaReadinessFromBootstrapState::NotLiveReady;
    }
    if !explicit_opt_in {
        return TorRuntimePrivateAlphaReadinessFromBootstrapState::ReadinessFromBootstrapScaffoldOnly;
    }
    if fake_samples_only {
        return TorRuntimePrivateAlphaReadinessFromBootstrapState::FutureLiveSpawnBranchRequired;
    }
    TorRuntimePrivateAlphaReadinessFromBootstrapState::NotReadyForBrowsing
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

/// Evaluates fake non-live bootstrap readiness from parsed sample progress only.
///
/// Progress 0–99: not ready. Progress 100: sample-ready only (not live-ready).
/// Never authorizes browsing or CEF proxy apply.
pub fn evaluate_fake_non_live_bootstrap_readiness(
    progress: Option<u8>,
) -> FakeNonLiveBootstrapReadinessEvaluation {
    let label = match progress {
        None => FakeNonLiveBootstrapReadinessLabel::NotReady,
        Some(p) if p < 100 => FakeNonLiveBootstrapReadinessLabel::NotReady,
        Some(100) => FakeNonLiveBootstrapReadinessLabel::WouldBeReadyIfLiveValidated,
        Some(_) => FakeNonLiveBootstrapReadinessLabel::NotReady,
    };

    FakeNonLiveBootstrapReadinessEvaluation {
        progress,
        label,
        fake_readiness_informational_only: true,
        live_readiness_available: false,
        authorizes_browsing: false,
        authorizes_cef_proxy_apply: false,
    }
}

/// Evaluates fake readiness from a static non-live bootstrap sample line only.
pub fn evaluate_fake_non_live_bootstrap_readiness_from_sample_line(
    line: &str,
) -> FakeNonLiveBootstrapReadinessEvaluation {
    evaluate_fake_non_live_bootstrap_readiness(parse_fake_non_live_tor_bootstrap_progress_line(
        line,
    ))
}

/// Plans private-alpha readiness-from-bootstrap labels without deriving live readiness.
pub fn plan_tor_runtime_private_alpha_readiness_from_bootstrap(
) -> TorRuntimePrivateAlphaReadinessFromBootstrapDiagnostics {
    let parser = plan_tor_runtime_private_alpha_bootstrap_progress_parser();

    let bootstrap_parser_met = parser.tor_upstream_bootstrap_progress_parser_prerequisites_met
        && DEFAULT_TOR_PRIVATE_ALPHA_READINESS_FROM_BOOTSTRAP_REQUIRES_BOOTSTRAP_PROGRESS_PARSER;
    let stdout_stderr_capture_met = parser
        .tor_private_alpha_bootstrap_progress_parser_requires_stdout_stderr_capture
        && parser.tor_upstream_bootstrap_progress_parser_prerequisites_met
        && DEFAULT_TOR_PRIVATE_ALPHA_READINESS_FROM_BOOTSTRAP_REQUIRES_STDOUT_STDERR_CAPTURE;
    let process_handle_lifecycle_met = parser
        .tor_private_alpha_bootstrap_progress_parser_requires_process_handle_lifecycle
        && parser.tor_upstream_bootstrap_progress_parser_prerequisites_met
        && DEFAULT_TOR_PRIVATE_ALPHA_READINESS_FROM_BOOTSTRAP_REQUIRES_PROCESS_HANDLE_LIFECYCLE;
    let local_spawn_opt_in_met = parser
        .tor_private_alpha_bootstrap_progress_parser_requires_local_process_spawn_opt_in
        && parser.tor_upstream_bootstrap_progress_parser_prerequisites_met
        && DEFAULT_TOR_PRIVATE_ALPHA_READINESS_FROM_BOOTSTRAP_REQUIRES_LOCAL_PROCESS_SPAWN_OPT_IN;
    let implementation_gate_met = parser
        .tor_private_alpha_bootstrap_progress_parser_requires_implementation_gate
        && parser.tor_upstream_bootstrap_progress_parser_prerequisites_met
        && DEFAULT_TOR_PRIVATE_ALPHA_READINESS_FROM_BOOTSTRAP_REQUIRES_IMPLEMENTATION_GATE;
    let future_branch_met =
        DEFAULT_TOR_PRIVATE_ALPHA_READINESS_FROM_BOOTSTRAP_REQUIRES_FUTURE_LIVE_SPAWN_BRANCH;

    let all_met = bootstrap_parser_met
        && stdout_stderr_capture_met
        && process_handle_lifecycle_met
        && local_spawn_opt_in_met
        && implementation_gate_met
        && future_branch_met;

    let explicit_opt_in = tor_runtime_tests_enabled();
    let fake_samples_only =
        DEFAULT_TOR_PRIVATE_ALPHA_READINESS_FROM_BOOTSTRAP_USES_FAKE_NON_LIVE_SAMPLES_ONLY;
    let state = derive_readiness_state(explicit_opt_in, all_met, fake_samples_only);
    let future_branch =
        derive_future_branch_recommendation(explicit_opt_in, all_met, fake_samples_only);

    TorRuntimePrivateAlphaReadinessFromBootstrapDiagnostics {
        tor_private_alpha_readiness_from_bootstrap_enabled:
            DEFAULT_TOR_PRIVATE_ALPHA_READINESS_FROM_BOOTSTRAP_ENABLED,
        tor_private_alpha_readiness_from_bootstrap_enabled_by_default:
            DEFAULT_TOR_PRIVATE_ALPHA_READINESS_FROM_BOOTSTRAP_ENABLED_BY_DEFAULT,
        tor_private_alpha_readiness_from_bootstrap_diagnostics_only:
            DEFAULT_TOR_PRIVATE_ALPHA_READINESS_FROM_BOOTSTRAP_DIAGNOSTICS_ONLY,
        tor_private_alpha_readiness_from_bootstrap_state: if !explicit_opt_in && all_met {
            DEFAULT_TOR_PRIVATE_ALPHA_READINESS_FROM_BOOTSTRAP_STATE
        } else {
            state.as_str()
        },
        tor_private_alpha_readiness_from_bootstrap_decision:
            DEFAULT_TOR_PRIVATE_ALPHA_READINESS_FROM_BOOTSTRAP_DECISION,
        tor_private_alpha_readiness_from_bootstrap_requires_explicit_opt_in:
            DEFAULT_TOR_PRIVATE_ALPHA_READINESS_FROM_BOOTSTRAP_REQUIRES_EXPLICIT_OPT_IN,
        tor_private_alpha_readiness_from_bootstrap_requires_bootstrap_progress_parser:
            DEFAULT_TOR_PRIVATE_ALPHA_READINESS_FROM_BOOTSTRAP_REQUIRES_BOOTSTRAP_PROGRESS_PARSER,
        tor_private_alpha_readiness_from_bootstrap_requires_stdout_stderr_capture:
            DEFAULT_TOR_PRIVATE_ALPHA_READINESS_FROM_BOOTSTRAP_REQUIRES_STDOUT_STDERR_CAPTURE,
        tor_private_alpha_readiness_from_bootstrap_requires_process_handle_lifecycle:
            DEFAULT_TOR_PRIVATE_ALPHA_READINESS_FROM_BOOTSTRAP_REQUIRES_PROCESS_HANDLE_LIFECYCLE,
        tor_private_alpha_readiness_from_bootstrap_requires_local_process_spawn_opt_in:
            DEFAULT_TOR_PRIVATE_ALPHA_READINESS_FROM_BOOTSTRAP_REQUIRES_LOCAL_PROCESS_SPAWN_OPT_IN,
        tor_private_alpha_readiness_from_bootstrap_requires_implementation_gate:
            DEFAULT_TOR_PRIVATE_ALPHA_READINESS_FROM_BOOTSTRAP_REQUIRES_IMPLEMENTATION_GATE,
        tor_private_alpha_readiness_from_bootstrap_requires_future_live_spawn_branch:
            DEFAULT_TOR_PRIVATE_ALPHA_READINESS_FROM_BOOTSTRAP_REQUIRES_FUTURE_LIVE_SPAWN_BRANCH,
        tor_private_alpha_readiness_from_bootstrap_uses_fake_non_live_samples_only:
            DEFAULT_TOR_PRIVATE_ALPHA_READINESS_FROM_BOOTSTRAP_USES_FAKE_NON_LIVE_SAMPLES_ONLY,
        tor_private_alpha_readiness_from_bootstrap_live_output_stream_attached:
            DEFAULT_TOR_PRIVATE_ALPHA_READINESS_FROM_BOOTSTRAP_LIVE_OUTPUT_STREAM_ATTACHED,
        tor_private_alpha_readiness_from_bootstrap_live_output_parsed:
            DEFAULT_TOR_PRIVATE_ALPHA_READINESS_FROM_BOOTSTRAP_LIVE_OUTPUT_PARSED,
        tor_private_alpha_readiness_from_bootstrap_live_process_used:
            DEFAULT_TOR_PRIVATE_ALPHA_READINESS_FROM_BOOTSTRAP_LIVE_PROCESS_USED,
        tor_private_alpha_readiness_from_bootstrap_live_readiness_available:
            DEFAULT_TOR_PRIVATE_ALPHA_READINESS_FROM_BOOTSTRAP_LIVE_READINESS_AVAILABLE,
        tor_private_alpha_readiness_from_bootstrap_fake_readiness_informational_only:
            DEFAULT_TOR_PRIVATE_ALPHA_READINESS_FROM_BOOTSTRAP_FAKE_READINESS_INFORMATIONAL_ONLY,
        tor_private_alpha_readiness_from_bootstrap_authorizes_browsing:
            DEFAULT_TOR_PRIVATE_ALPHA_READINESS_FROM_BOOTSTRAP_AUTHORIZES_BROWSING,
        tor_private_alpha_readiness_from_bootstrap_authorizes_cef_proxy_apply:
            DEFAULT_TOR_PRIVATE_ALPHA_READINESS_FROM_BOOTSTRAP_AUTHORIZES_CEF_PROXY_APPLY,
        tor_private_alpha_readiness_from_bootstrap_future_branch_recommendation: if !explicit_opt_in
        {
            DEFAULT_TOR_PRIVATE_ALPHA_READINESS_FROM_BOOTSTRAP_FUTURE_BRANCH_RECOMMENDATION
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
        tor_upstream_readiness_from_bootstrap_prerequisites_met: all_met,
        tor_private_alpha_readiness_from_bootstrap_check_command:
            DEFAULT_TOR_PRIVATE_ALPHA_READINESS_FROM_BOOTSTRAP_CHECK_COMMAND,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_env_lock::ClearedTorRuntimeTestEnv;

    #[test]
    fn readiness_from_bootstrap_remains_inert_by_default() {
        let _env = ClearedTorRuntimeTestEnv::new();

        let readiness =
            TorRuntimePrivateAlphaReadinessFromBootstrapDiagnostics::scaffold_defaults();
        assert!(readiness.is_readiness_from_bootstrap_inert_by_default());
        assert!(
            readiness.readiness_from_bootstrap_blocks_live_readiness_and_not_ready_for_browsing()
        );
        assert!(!readiness.tor_private_alpha_readiness_from_bootstrap_enabled_by_default);
        assert!(readiness.tor_private_alpha_readiness_from_bootstrap_diagnostics_only);
        assert!(readiness.tor_private_alpha_readiness_from_bootstrap_requires_explicit_opt_in);
        assert!(
            readiness.tor_private_alpha_readiness_from_bootstrap_requires_bootstrap_progress_parser
        );
        assert!(
            readiness.tor_private_alpha_readiness_from_bootstrap_requires_stdout_stderr_capture
        );
        assert!(
            readiness.tor_private_alpha_readiness_from_bootstrap_requires_process_handle_lifecycle
        );
        assert!(
            readiness
                .tor_private_alpha_readiness_from_bootstrap_requires_local_process_spawn_opt_in
        );
        assert!(readiness.tor_private_alpha_readiness_from_bootstrap_requires_implementation_gate);
        assert!(
            readiness.tor_private_alpha_readiness_from_bootstrap_requires_future_live_spawn_branch
        );
        assert!(
            readiness.tor_private_alpha_readiness_from_bootstrap_uses_fake_non_live_samples_only
        );
        assert!(!readiness.tor_private_alpha_readiness_from_bootstrap_live_output_stream_attached);
        assert!(!readiness.tor_private_alpha_readiness_from_bootstrap_live_output_parsed);
        assert!(!readiness.tor_private_alpha_readiness_from_bootstrap_live_process_used);
        assert!(!readiness.tor_private_alpha_readiness_from_bootstrap_live_readiness_available);
        assert!(
            readiness.tor_private_alpha_readiness_from_bootstrap_fake_readiness_informational_only
        );
        assert!(!readiness.tor_private_alpha_readiness_from_bootstrap_authorizes_browsing);
        assert!(!readiness.tor_private_alpha_readiness_from_bootstrap_authorizes_cef_proxy_apply);
        assert!(!readiness.tor_binary_executed);
        assert!(!readiness.tor_process_spawned);
        assert!(!readiness.tor_process_id_assigned);
        assert!(!readiness.tor_process_stdout_streamed);
        assert!(!readiness.tor_process_stderr_streamed);
        assert!(!readiness.tor_process_output_parsed);
        assert!(!readiness.tor_bootstrap_progress_parsed_from_live_output);
        assert!(!readiness.tor_readiness_derived_from_live_process);
        assert!(!readiness.tor_readiness_derived_from_live_output);
        assert!(!readiness.tor_control_port_used);
        assert!(!readiness.tor_control_port_queried);
        assert!(!readiness.tor_socks_port_probed);
        assert!(!readiness.cef_proxy_apply_performed);
        assert!(!readiness.external_browsing_unlocked);
        assert!(readiness.tor_upstream_readiness_from_bootstrap_prerequisites_met);
        assert_eq!(
            readiness.tor_private_alpha_readiness_from_bootstrap_state,
            "readiness_from_bootstrap_scaffold_only"
        );
        assert_eq!(
            readiness.tor_private_alpha_readiness_from_bootstrap_decision,
            "readiness_from_bootstrap_scaffold_only"
        );
        assert_eq!(
            readiness.tor_private_alpha_readiness_from_bootstrap_future_branch_recommendation,
            "manual_validation_required"
        );
        assert_eq!(
            readiness.tor_private_alpha_readiness_from_bootstrap_check_command,
            "tor-runtime-private-alpha-readiness-from-bootstrap-check"
        );
    }

    #[test]
    fn evaluate_fake_non_live_bootstrap_readiness_progress_rules() {
        let not_ready = evaluate_fake_non_live_bootstrap_readiness(Some(42));
        assert_eq!(
            not_ready.label,
            FakeNonLiveBootstrapReadinessLabel::NotReady
        );
        assert!(not_ready.fake_readiness_informational_only);
        assert!(!not_ready.live_readiness_available);
        assert!(!not_ready.authorizes_browsing);
        assert!(!not_ready.authorizes_cef_proxy_apply);

        let zero = evaluate_fake_non_live_bootstrap_readiness(Some(0));
        assert_eq!(zero.label, FakeNonLiveBootstrapReadinessLabel::NotReady);

        let complete = evaluate_fake_non_live_bootstrap_readiness(Some(100));
        assert_eq!(
            complete.label,
            FakeNonLiveBootstrapReadinessLabel::WouldBeReadyIfLiveValidated
        );
        assert_eq!(complete.label.as_str(), "would_be_ready_if_live_validated");
        assert!(!complete.live_readiness_available);
        assert!(!complete.authorizes_browsing);
        assert!(!complete.authorizes_cef_proxy_apply);

        let unparsed = evaluate_fake_non_live_bootstrap_readiness(None);
        assert_eq!(unparsed.label, FakeNonLiveBootstrapReadinessLabel::NotReady);
    }

    #[test]
    fn evaluate_fake_non_live_bootstrap_readiness_from_static_samples() {
        let partial = evaluate_fake_non_live_bootstrap_readiness_from_sample_line(
            FAKE_NON_LIVE_TOR_BOOTSTRAP_PROGRESS_SAMPLE,
        );
        assert_eq!(partial.progress, Some(42));
        assert_eq!(partial.label, FakeNonLiveBootstrapReadinessLabel::NotReady);

        let complete = evaluate_fake_non_live_bootstrap_readiness_from_sample_line(
            FAKE_NON_LIVE_TOR_BOOTSTRAP_PROGRESS_COMPLETE_SAMPLE,
        );
        assert_eq!(complete.progress, Some(100));
        assert_eq!(
            complete.label,
            FakeNonLiveBootstrapReadinessLabel::WouldBeReadyIfLiveValidated
        );

        let zero = evaluate_fake_non_live_bootstrap_readiness_from_sample_line(
            FAKE_NON_LIVE_TOR_BOOTSTRAP_PROGRESS_ZERO_SAMPLE,
        );
        assert_eq!(zero.progress, Some(0));
        assert_eq!(zero.label, FakeNonLiveBootstrapReadinessLabel::NotReady);
    }

    #[test]
    fn placeholder_evaluators_remain_readiness_scaffold_only_without_live_readiness() {
        let readiness = TorRuntimePrivateAlphaReadinessFromBootstrapScaffold::evaluate_tor_private_alpha_readiness_from_bootstrap_placeholder();
        assert!(readiness.uses_fake_non_live_samples_only);
        assert!(!readiness.live_output_stream_attached);
        assert!(!readiness.live_output_parsed);
        assert!(!readiness.live_process_used);
        assert!(!readiness.live_readiness_available);
        assert!(readiness.fake_readiness_informational_only);
        assert_eq!(
            readiness.state.as_str(),
            "readiness_from_bootstrap_scaffold_only"
        );

        let fake = TorRuntimePrivateAlphaReadinessFromBootstrapScaffold::evaluate_tor_private_alpha_readiness_from_bootstrap_fake_readiness_placeholder();
        assert!(fake.fake_readiness_informational_only);
        assert_eq!(fake.decision.as_str(), "fake_non_live_readiness_only");

        let unlock = TorRuntimePrivateAlphaReadinessFromBootstrapScaffold::evaluate_tor_private_alpha_readiness_from_bootstrap_unlock_placeholder();
        assert!(!unlock.authorizes_browsing);
        assert!(!unlock.authorizes_cef_proxy_apply);
    }

    #[test]
    fn readiness_from_bootstrap_remains_blocked_when_opted_in() {
        let _env = ClearedTorRuntimeTestEnv::new();
        std::env::set_var("LTOR_RUN_TOR_RUNTIME_TESTS", "1");

        let readiness = plan_tor_runtime_private_alpha_readiness_from_bootstrap();
        assert!(readiness.tor_upstream_readiness_from_bootstrap_prerequisites_met);
        assert!(
            readiness.tor_private_alpha_readiness_from_bootstrap_uses_fake_non_live_samples_only
        );
        assert!(!readiness.tor_private_alpha_readiness_from_bootstrap_live_readiness_available);
        assert!(!readiness.tor_readiness_derived_from_live_output);
        assert_eq!(
            readiness.tor_private_alpha_readiness_from_bootstrap_decision,
            "readiness_from_bootstrap_scaffold_only"
        );
        assert_eq!(
            readiness.tor_private_alpha_readiness_from_bootstrap_state,
            "future_live_spawn_branch_required"
        );

        std::env::remove_var("LTOR_RUN_TOR_RUNTIME_TESTS");
    }
}
