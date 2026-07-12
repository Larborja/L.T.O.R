//! CEF Tor proxy-apply gated live readiness (planner is diagnostics/check-only).
//!
//! Models the gate that will eventually allow CEF proxy settings to be applied only after
//! private-alpha live Tor diagnostic readiness is available. The planner does not apply CEF proxy
//! settings, call CEF proxy mutation APIs, unlock browsing, spawn Tor, connect, probe SOCKS, or
//! query the control port. The explicit gate function may model label-only proxy-apply eligibility
//! after live bootstrap readiness input — never from default runtime, CI, session diagnostics, or
//! prototype checks. Compiled out of test builds.

use ltor_core::{
    DEFAULT_CEF_PROXY_APPLY_DIRECT_CLEARNET_FALLBACK_ALLOWED,
    DEFAULT_CEF_PROXY_APPLY_LIVE_MUTATION_API_CALLED, DEFAULT_CEF_PROXY_APPLY_PERFORMED,
    DEFAULT_CEF_PROXY_APPLY_PROXY_BYPASS_ALLOWED,
    DEFAULT_CEF_PROXY_APPLY_UNLOCKS_EXTERNAL_BROWSING,
    DEFAULT_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS_BLOCKED_WITHOUT_LIVE_TOR_READINESS,
    DEFAULT_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS_BLOCKED_WITHOUT_MANUAL_ENV,
    DEFAULT_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS_CEF_PROXY_APPLY_OPT_IN_REQUIRED,
    DEFAULT_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS_CHECK_COMMAND,
    DEFAULT_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS_DECISION,
    DEFAULT_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS_DIAGNOSTICS_ONLY,
    DEFAULT_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS_DOES_NOT_PROVE_ANONYMITY,
    DEFAULT_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS_ENABLED,
    DEFAULT_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS_ENABLED_BY_DEFAULT,
    DEFAULT_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS_EXTERNAL_BROWSING_LOCKED_UNTIL_PROXY_READY,
    DEFAULT_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS_FUNCTION_ADDED,
    DEFAULT_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS_FUNCTION_CALLED_BY_DEFAULT,
    DEFAULT_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS_FUNCTION_CALLED_IN_CI,
    DEFAULT_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS_NEXT_STEP_RECOMMENDATION,
    DEFAULT_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS_PERFORMED_IN_CI_OR_DEFAULT,
    DEFAULT_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS_PRIVATE_ALPHA_LIVE_TOR_READINESS_REQUIRED,
    DEFAULT_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS_PUBLIC_RELEASE_READY,
    DEFAULT_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS_REQUIRES_LIVE_BOOTSTRAP_READINESS,
    DEFAULT_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS_REQUIRES_OPT_IN_MANUAL_PATH,
    DEFAULT_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS_REQUIRES_PROXY_READINESS_GUARD,
    DEFAULT_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS_REQUIRES_SHUTDOWN_CLEANUP_SCAFFOLD,
    DEFAULT_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS_STATE, DEFAULT_CLEARNET_FALLBACK_ALLOWED,
    DEFAULT_PROXY_BYPASS_ALLOWED, DEFAULT_TOR_CONTROL_PORT_QUERIED, DEFAULT_TOR_CONTROL_PORT_USED,
    DEFAULT_TOR_DNS_LEAK_TEST_PERFORMED, DEFAULT_TOR_LAUNCH_NETWORK_VALIDATION_PERFORMED,
    DEFAULT_TOR_MANUAL_LAUNCH_DNS_LEAK_WARNING_PRESENT, DEFAULT_TOR_SOCKS_PORT_PROBED,
};

use crate::{
    plan_cef_proxy_apply_opt_in_manual_path, plan_cef_proxy_apply_readiness_guard,
    plan_tor_runtime_private_alpha_live_bootstrap_readiness,
    plan_tor_runtime_private_alpha_live_shutdown_cleanup, tor_runtime_tests_enabled,
    TorRuntimePrivateAlphaLiveBootstrapReadinessAttemptResult,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CefTorProxyApplyGatedLiveReadinessState {
    GatedLiveReadinessScaffoldOnly,
    ExplicitOptInRequired,
    LiveTorReadinessRequired,
    ManualPrivateAlphaOnly,
    ProxyApplyBlockedWithoutLiveReadiness,
    ProxyApplyGateLabelOnly,
    NotReadyForBrowsing,
    InertInCi,
    Unknown,
}

impl CefTorProxyApplyGatedLiveReadinessState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::GatedLiveReadinessScaffoldOnly => {
                "cef_tor_proxy_apply_gated_live_readiness_scaffold_only"
            }
            Self::ExplicitOptInRequired => "explicit_opt_in_required",
            Self::LiveTorReadinessRequired => "live_tor_readiness_required",
            Self::ManualPrivateAlphaOnly => "manual_private_alpha_only",
            Self::ProxyApplyBlockedWithoutLiveReadiness => {
                "proxy_apply_blocked_without_live_readiness"
            }
            Self::ProxyApplyGateLabelOnly => "proxy_apply_gate_label_only",
            Self::NotReadyForBrowsing => "not_ready_for_browsing",
            Self::InertInCi => "inert_in_ci",
            Self::Unknown => "unknown",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CefTorProxyApplyGatedLiveReadinessDecision {
    Deny,
    Block,
    GatedLiveReadinessScaffoldOnly,
    ExplicitOptInRequired,
    LiveTorReadinessRequired,
    ManualPrivateAlphaOnly,
    ProxyApplyGateLabelOnly,
    NotReadyForBrowsing,
}

impl CefTorProxyApplyGatedLiveReadinessDecision {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Deny => "deny",
            Self::Block => "block",
            Self::GatedLiveReadinessScaffoldOnly => {
                "cef_tor_proxy_apply_gated_live_readiness_scaffold_only"
            }
            Self::ExplicitOptInRequired => "explicit_opt_in_required",
            Self::LiveTorReadinessRequired => "live_tor_readiness_required",
            Self::ManualPrivateAlphaOnly => "manual_private_alpha_only",
            Self::ProxyApplyGateLabelOnly => "proxy_apply_gate_label_only",
            Self::NotReadyForBrowsing => "not_ready_for_browsing",
        }
    }
}

/// Label-only proxy-apply gate summary — no live CEF mutation on this branch.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CefTorProxyApplyGatedLiveReadinessGateSummary {
    pub proxy_apply_gate_modeled_label_only: bool,
    pub cef_proxy_apply_performed: bool,
    pub cef_proxy_mutation_api_called: bool,
    pub external_browsing_unlocked: bool,
    pub direct_clearnet_fallback_allowed: bool,
    pub proxy_bypass_allowed: bool,
    pub does_not_prove_anonymity: bool,
}

/// Request for explicit private-alpha CEF proxy-apply gated live readiness.
#[derive(Debug, Clone)]
pub struct CefTorProxyApplyGatedLiveReadinessRequest {
    pub explicit_opt_in: bool,
    pub manual_validation_acknowledged: bool,
    pub bootstrap_readiness_result: TorRuntimePrivateAlphaLiveBootstrapReadinessAttemptResult,
}

/// Result of an explicit CEF proxy-apply gated live readiness attempt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CefTorProxyApplyGatedLiveReadinessAttemptResult {
    pub attempted: bool,
    pub gate_allowed: bool,
    pub gate_blocked: bool,
    pub blocked_reason: &'static str,
    pub user_safe_message: &'static str,
    pub explicit_opt_in_missing: bool,
    pub manual_validation_missing: bool,
    pub live_tor_readiness_missing: bool,
    pub manual_env_missing: bool,
    pub gate_summary: CefTorProxyApplyGatedLiveReadinessGateSummary,
    pub private_alpha_live_tor_readiness_present: bool,
    pub tor_process_spawned: bool,
    pub tor_binary_executed: bool,
    pub tor_control_port_used: bool,
    pub tor_control_port_queried: bool,
    pub tor_socks_port_probed: bool,
    pub network_validation_performed: bool,
    pub dns_leak_test_performed: bool,
}

impl CefTorProxyApplyGatedLiveReadinessAttemptResult {
    fn blocked(
        blocked_reason: &'static str,
        user_safe_message: &'static str,
        explicit_opt_in_missing: bool,
        manual_validation_missing: bool,
        live_tor_readiness_missing: bool,
        manual_env_missing: bool,
    ) -> Self {
        Self {
            attempted: true,
            gate_allowed: false,
            gate_blocked: true,
            blocked_reason,
            user_safe_message,
            explicit_opt_in_missing,
            manual_validation_missing,
            live_tor_readiness_missing,
            manual_env_missing,
            gate_summary: CefTorProxyApplyGatedLiveReadinessGateSummary::default(),
            private_alpha_live_tor_readiness_present: false,
            tor_process_spawned: false,
            tor_binary_executed: false,
            tor_control_port_used: false,
            tor_control_port_queried: false,
            tor_socks_port_probed: false,
            network_validation_performed: false,
            dns_leak_test_performed: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CefTorProxyApplyGatedLiveReadinessDiagnostics {
    pub cef_tor_proxy_apply_gated_live_readiness_enabled: bool,
    pub cef_tor_proxy_apply_gated_live_readiness_diagnostics_only: bool,
    pub cef_tor_proxy_apply_gated_live_readiness_enabled_by_default: bool,
    pub cef_tor_proxy_apply_gated_live_readiness_state: &'static str,
    pub cef_tor_proxy_apply_gated_live_readiness_decision: &'static str,
    pub private_alpha_live_tor_readiness_required: bool,
    pub private_alpha_live_tor_readiness_present: bool,
    pub cef_proxy_apply_opt_in_required: bool,
    pub cef_proxy_apply_performed: bool,
    pub cef_proxy_mutation_api_called: bool,
    pub cef_proxy_apply_called_in_ci_or_default: bool,
    pub external_browsing_unlocked: bool,
    pub external_browsing_locked_until_proxy_ready: bool,
    pub direct_clearnet_fallback_allowed: bool,
    pub proxy_bypass_allowed: bool,
    pub tor_process_spawned: bool,
    pub tor_binary_executed: bool,
    pub tor_control_port_used: bool,
    pub tor_control_port_queried: bool,
    pub tor_socks_port_probed: bool,
    pub network_validation_performed: bool,
    pub dns_leak_test_performed: bool,
    pub dns_leak_warning_present: bool,
    pub public_release_ready: bool,
    pub next_step_recommendation: &'static str,
    pub tor_upstream_gated_live_readiness_prerequisites_met: bool,
    pub cef_tor_proxy_apply_gated_live_readiness_check_command: &'static str,
}

impl CefTorProxyApplyGatedLiveReadinessDiagnostics {
    pub fn scaffold_defaults() -> Self {
        plan_cef_tor_proxy_apply_gated_live_readiness()
    }

    pub fn is_gated_live_readiness_inert_by_default(&self) -> bool {
        self.cef_tor_proxy_apply_gated_live_readiness_enabled
            && !self.cef_tor_proxy_apply_gated_live_readiness_enabled_by_default
            && self.cef_tor_proxy_apply_gated_live_readiness_diagnostics_only
            && self.private_alpha_live_tor_readiness_required
            && !self.private_alpha_live_tor_readiness_present
            && self.cef_proxy_apply_opt_in_required
            && DEFAULT_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS_FUNCTION_ADDED
            && !DEFAULT_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS_FUNCTION_CALLED_BY_DEFAULT
            && !DEFAULT_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS_FUNCTION_CALLED_IN_CI
            && DEFAULT_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS_BLOCKED_WITHOUT_LIVE_TOR_READINESS
            && DEFAULT_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS_BLOCKED_WITHOUT_MANUAL_ENV
            && !self.cef_proxy_apply_performed
            && !self.cef_proxy_mutation_api_called
            && !self.cef_proxy_apply_called_in_ci_or_default
            && !self.external_browsing_unlocked
            && self.external_browsing_locked_until_proxy_ready
            && !self.direct_clearnet_fallback_allowed
            && !self.proxy_bypass_allowed
            && !DEFAULT_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS_PUBLIC_RELEASE_READY
            && !self.tor_process_spawned
            && !self.tor_binary_executed
            && !self.tor_control_port_used
            && !self.tor_control_port_queried
            && !self.tor_socks_port_probed
            && !self.network_validation_performed
            && !self.dns_leak_test_performed
            && self.dns_leak_warning_present
            && self.tor_upstream_gated_live_readiness_prerequisites_met
    }

    pub fn proxy_apply_blocked_without_live_readiness_and_browsing_locked(&self) -> bool {
        self.tor_upstream_gated_live_readiness_prerequisites_met
            && DEFAULT_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS_BLOCKED_WITHOUT_LIVE_TOR_READINESS
            && !self.cef_proxy_apply_performed
            && !self.external_browsing_unlocked
            && self.external_browsing_locked_until_proxy_ready
            && !DEFAULT_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS_PUBLIC_RELEASE_READY
    }
}

pub struct CefTorProxyApplyGatedLiveReadinessScaffold;

impl CefTorProxyApplyGatedLiveReadinessScaffold {
    pub fn evaluate_cef_tor_proxy_apply_gated_live_readiness_placeholder(
    ) -> CefTorProxyApplyGatedLiveReadinessPlaceholderResult {
        gated_scaffold_result(
            CefTorProxyApplyGatedLiveReadinessState::GatedLiveReadinessScaffoldOnly,
            CefTorProxyApplyGatedLiveReadinessDecision::GatedLiveReadinessScaffoldOnly,
            "continue_proxy_apply_design",
            "cef_tor_proxy_apply_gated_live_readiness_scaffold_only",
            "CEF Tor proxy-apply gated live readiness planner is diagnostics-only and disabled by default.",
        )
    }

    pub fn evaluate_cef_tor_proxy_apply_live_readiness_required_placeholder(
    ) -> CefTorProxyApplyGatedLiveReadinessPlaceholderResult {
        gated_scaffold_result(
            CefTorProxyApplyGatedLiveReadinessState::LiveTorReadinessRequired,
            CefTorProxyApplyGatedLiveReadinessDecision::LiveTorReadinessRequired,
            "blocked_missing_live_tor_readiness",
            "cef_tor_proxy_apply_live_readiness_required",
            "Private-alpha live Tor diagnostic readiness is required before CEF proxy apply.",
        )
    }

    pub fn evaluate_cef_tor_proxy_apply_gated_live_readiness_ci_inertness_placeholder(
    ) -> CefTorProxyApplyGatedLiveReadinessPlaceholderResult {
        gated_scaffold_result(
            CefTorProxyApplyGatedLiveReadinessState::InertInCi,
            CefTorProxyApplyGatedLiveReadinessDecision::Deny,
            "manual_validation_review_required",
            "cef_tor_proxy_apply_gated_live_readiness_inert_in_ci",
            "CEF proxy-apply gated live readiness remains inert in CI and default runtime.",
        )
    }

    pub fn evaluate_cef_tor_proxy_apply_browsing_unlock_placeholder(
    ) -> CefTorProxyApplyGatedLiveReadinessPlaceholderResult {
        gated_scaffold_result(
            CefTorProxyApplyGatedLiveReadinessState::NotReadyForBrowsing,
            CefTorProxyApplyGatedLiveReadinessDecision::Deny,
            "manual_validation_review_required",
            "cef_tor_proxy_apply_browsing_unlock_denied",
            "CEF proxy-apply gated live readiness does not unlock external browsing.",
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CefTorProxyApplyGatedLiveReadinessPlaceholderResult {
    pub state: CefTorProxyApplyGatedLiveReadinessState,
    pub decision: CefTorProxyApplyGatedLiveReadinessDecision,
    pub next_step_recommendation: &'static str,
    pub reason_code: &'static str,
    pub user_safe_message: &'static str,
    pub placeholder_only: bool,
    pub gate_function_added: bool,
    pub gate_function_called: bool,
    pub proxy_apply_blocked_without_live_readiness: bool,
    pub cef_proxy_mutation_api_called: bool,
    pub external_browsing_unlocked: bool,
    pub public_release_ready: bool,
}

fn gated_scaffold_result(
    state: CefTorProxyApplyGatedLiveReadinessState,
    decision: CefTorProxyApplyGatedLiveReadinessDecision,
    next_step_recommendation: &'static str,
    reason_code: &'static str,
    user_safe_message: &'static str,
) -> CefTorProxyApplyGatedLiveReadinessPlaceholderResult {
    CefTorProxyApplyGatedLiveReadinessPlaceholderResult {
        state,
        decision,
        next_step_recommendation,
        reason_code,
        user_safe_message,
        placeholder_only: true,
        gate_function_added: true,
        gate_function_called: false,
        proxy_apply_blocked_without_live_readiness: true,
        cef_proxy_mutation_api_called: false,
        external_browsing_unlocked: false,
        public_release_ready: false,
    }
}

fn build_gate_summary() -> CefTorProxyApplyGatedLiveReadinessGateSummary {
    CefTorProxyApplyGatedLiveReadinessGateSummary {
        proxy_apply_gate_modeled_label_only: true,
        cef_proxy_apply_performed: DEFAULT_CEF_PROXY_APPLY_PERFORMED,
        cef_proxy_mutation_api_called: DEFAULT_CEF_PROXY_APPLY_LIVE_MUTATION_API_CALLED,
        external_browsing_unlocked: DEFAULT_CEF_PROXY_APPLY_UNLOCKS_EXTERNAL_BROWSING,
        direct_clearnet_fallback_allowed: DEFAULT_CEF_PROXY_APPLY_DIRECT_CLEARNET_FALLBACK_ALLOWED,
        proxy_bypass_allowed: DEFAULT_CEF_PROXY_APPLY_PROXY_BYPASS_ALLOWED,
        does_not_prove_anonymity:
            DEFAULT_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS_DOES_NOT_PROVE_ANONYMITY,
    }
}

/// Explicit private-alpha CEF proxy-apply gated live readiness.
///
/// Models label-only proxy-apply gate eligibility after live bootstrap readiness input. Never
/// applies CEF proxy settings or calls mutation APIs. Never called from default runtime, session
/// diagnostics, prototype checks, normal validation scripts, or CI. Compiled out of test builds.
#[cfg(not(test))]
pub fn attempt_cef_tor_proxy_apply_gated_live_readiness(
    request: &CefTorProxyApplyGatedLiveReadinessRequest,
) -> CefTorProxyApplyGatedLiveReadinessAttemptResult {
    let diagnostics = plan_cef_tor_proxy_apply_gated_live_readiness();
    let prerequisites_met = diagnostics.tor_upstream_gated_live_readiness_prerequisites_met;

    if !request.explicit_opt_in || !tor_runtime_tests_enabled() {
        return CefTorProxyApplyGatedLiveReadinessAttemptResult::blocked(
            "explicit_opt_in_required",
            "CEF proxy-apply gated live readiness requires explicit opt-in.",
            true,
            false,
            false,
            false,
        );
    }

    if !request.manual_validation_acknowledged {
        return CefTorProxyApplyGatedLiveReadinessAttemptResult::blocked(
            "manual_validation_required",
            "Manual validation checkpoint must be acknowledged before proxy-apply gate evaluation.",
            false,
            true,
            false,
            false,
        );
    }

    if !prerequisites_met {
        return CefTorProxyApplyGatedLiveReadinessAttemptResult::blocked(
            "prerequisites_not_met",
            "CEF proxy-apply gated live readiness prerequisites are not satisfied.",
            false,
            false,
            false,
            false,
        );
    }

    let readiness = &request.bootstrap_readiness_result;
    if readiness.readiness_blocked
        || !readiness.readiness_allowed
        || !readiness.signal.bootstrap_complete
        || !readiness.signal.diagnostic_readiness_only
    {
        return CefTorProxyApplyGatedLiveReadinessAttemptResult::blocked(
            "live_tor_readiness_required",
            "Private-alpha live Tor diagnostic readiness must be present before proxy-apply gate.",
            false,
            false,
            true,
            false,
        );
    }

    let manual_gate = std::env::var(
        ltor_core::DEFAULT_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS_MANUAL_EXECUTE_ENV_VAR,
    )
    .map(|value| value == "1")
    .unwrap_or(false);
    if !manual_gate {
        return CefTorProxyApplyGatedLiveReadinessAttemptResult::blocked(
            "manual_proxy_apply_gate_env_var_required",
            "Set the dedicated manual proxy-apply gate env var to evaluate private-alpha eligibility.",
            false,
            false,
            false,
            true,
        );
    }

    let gate_summary = build_gate_summary();

    CefTorProxyApplyGatedLiveReadinessAttemptResult {
        attempted: true,
        gate_allowed: true,
        gate_blocked: false,
        blocked_reason: "manual_private_alpha_proxy_apply_gate_label_only",
        user_safe_message:
            "Private-alpha CEF proxy-apply gate eligibility modeled only; no live proxy apply or browsing unlock.",
        explicit_opt_in_missing: false,
        manual_validation_missing: false,
        live_tor_readiness_missing: false,
        manual_env_missing: false,
        gate_summary,
        private_alpha_live_tor_readiness_present: true,
        tor_process_spawned: readiness.process_spawned,
        tor_binary_executed: readiness.binary_executed,
        tor_control_port_used: false,
        tor_control_port_queried: false,
        tor_socks_port_probed: false,
        network_validation_performed: false,
        dns_leak_test_performed: false,
    }
}

/// Test-build stub — gate body compiled out; always blocked.
#[cfg(test)]
pub fn attempt_cef_tor_proxy_apply_gated_live_readiness(
    request: &CefTorProxyApplyGatedLiveReadinessRequest,
) -> CefTorProxyApplyGatedLiveReadinessAttemptResult {
    let _ = request;
    CefTorProxyApplyGatedLiveReadinessAttemptResult::blocked(
        "gate_disabled_in_test_build",
        "CEF proxy-apply gated live readiness is compiled out of test builds.",
        false,
        false,
        true,
        false,
    )
}

fn derive_gate_state(
    explicit_opt_in: bool,
    all_met: bool,
) -> CefTorProxyApplyGatedLiveReadinessState {
    if !all_met {
        return CefTorProxyApplyGatedLiveReadinessState::ProxyApplyBlockedWithoutLiveReadiness;
    }
    if !explicit_opt_in {
        return CefTorProxyApplyGatedLiveReadinessState::GatedLiveReadinessScaffoldOnly;
    }
    CefTorProxyApplyGatedLiveReadinessState::ManualPrivateAlphaOnly
}

/// Plans CEF proxy-apply gated live readiness labels without applying proxy or unlocking browsing.
pub fn plan_cef_tor_proxy_apply_gated_live_readiness(
) -> CefTorProxyApplyGatedLiveReadinessDiagnostics {
    let bootstrap = plan_tor_runtime_private_alpha_live_bootstrap_readiness();
    let shutdown_cleanup = plan_tor_runtime_private_alpha_live_shutdown_cleanup();
    let guard = plan_cef_proxy_apply_readiness_guard();
    let opt_in_path = plan_cef_proxy_apply_opt_in_manual_path();

    let bootstrap_met = bootstrap.is_live_bootstrap_readiness_inert_by_default()
        && DEFAULT_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS_REQUIRES_LIVE_BOOTSTRAP_READINESS;
    let shutdown_met = shutdown_cleanup.is_live_shutdown_cleanup_inert_by_default()
        && DEFAULT_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS_REQUIRES_SHUTDOWN_CLEANUP_SCAFFOLD;
    let guard_met = guard.is_guarded_and_inert_by_default()
        && DEFAULT_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS_REQUIRES_PROXY_READINESS_GUARD;
    let opt_in_met = opt_in_path.is_disabled_and_inert_by_default()
        && DEFAULT_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS_REQUIRES_OPT_IN_MANUAL_PATH;

    let all_met = bootstrap_met && shutdown_met && guard_met && opt_in_met;
    let explicit_opt_in = tor_runtime_tests_enabled();
    let state = derive_gate_state(explicit_opt_in, all_met);

    CefTorProxyApplyGatedLiveReadinessDiagnostics {
        cef_tor_proxy_apply_gated_live_readiness_enabled:
            DEFAULT_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS_ENABLED,
        cef_tor_proxy_apply_gated_live_readiness_diagnostics_only:
            DEFAULT_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS_DIAGNOSTICS_ONLY,
        cef_tor_proxy_apply_gated_live_readiness_enabled_by_default:
            DEFAULT_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS_ENABLED_BY_DEFAULT,
        cef_tor_proxy_apply_gated_live_readiness_state: if !explicit_opt_in && all_met {
            DEFAULT_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS_STATE
        } else {
            state.as_str()
        },
        cef_tor_proxy_apply_gated_live_readiness_decision:
            DEFAULT_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS_DECISION,
        private_alpha_live_tor_readiness_required:
            DEFAULT_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS_PRIVATE_ALPHA_LIVE_TOR_READINESS_REQUIRED,
        private_alpha_live_tor_readiness_present: false,
        cef_proxy_apply_opt_in_required:
            DEFAULT_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS_CEF_PROXY_APPLY_OPT_IN_REQUIRED,
        cef_proxy_apply_performed: DEFAULT_CEF_PROXY_APPLY_PERFORMED,
        cef_proxy_mutation_api_called: DEFAULT_CEF_PROXY_APPLY_LIVE_MUTATION_API_CALLED,
        cef_proxy_apply_called_in_ci_or_default:
            DEFAULT_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS_PERFORMED_IN_CI_OR_DEFAULT,
        external_browsing_unlocked: DEFAULT_CEF_PROXY_APPLY_UNLOCKS_EXTERNAL_BROWSING,
        external_browsing_locked_until_proxy_ready:
            DEFAULT_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS_EXTERNAL_BROWSING_LOCKED_UNTIL_PROXY_READY,
        direct_clearnet_fallback_allowed: DEFAULT_CLEARNET_FALLBACK_ALLOWED,
        proxy_bypass_allowed: DEFAULT_PROXY_BYPASS_ALLOWED,
        tor_process_spawned: false,
        tor_binary_executed: false,
        tor_control_port_used: DEFAULT_TOR_CONTROL_PORT_USED,
        tor_control_port_queried: DEFAULT_TOR_CONTROL_PORT_QUERIED,
        tor_socks_port_probed: DEFAULT_TOR_SOCKS_PORT_PROBED,
        network_validation_performed: DEFAULT_TOR_LAUNCH_NETWORK_VALIDATION_PERFORMED,
        dns_leak_test_performed: DEFAULT_TOR_DNS_LEAK_TEST_PERFORMED,
        dns_leak_warning_present: DEFAULT_TOR_MANUAL_LAUNCH_DNS_LEAK_WARNING_PRESENT,
        public_release_ready: DEFAULT_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS_PUBLIC_RELEASE_READY,
        next_step_recommendation:
            DEFAULT_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS_NEXT_STEP_RECOMMENDATION,
        tor_upstream_gated_live_readiness_prerequisites_met: all_met,
        cef_tor_proxy_apply_gated_live_readiness_check_command:
            DEFAULT_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS_CHECK_COMMAND,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        test_env_lock::ClearedTorRuntimeTestEnv, TorRuntimePrivateAlphaLiveBootstrapReadinessSignal,
    };

    fn blocked_bootstrap_readiness() -> TorRuntimePrivateAlphaLiveBootstrapReadinessAttemptResult {
        TorRuntimePrivateAlphaLiveBootstrapReadinessAttemptResult {
            attempted: true,
            readiness_allowed: false,
            readiness_blocked: true,
            blocked_reason: "readiness_disabled_in_test_build",
            user_safe_message: "blocked",
            explicit_opt_in_missing: false,
            manual_validation_missing: false,
            live_output_capture_missing: true,
            manual_env_missing: false,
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

    #[test]
    fn planner_defaults_are_inert() {
        let _env = ClearedTorRuntimeTestEnv::new();
        let gate = plan_cef_tor_proxy_apply_gated_live_readiness();
        assert!(gate.is_gated_live_readiness_inert_by_default());
        assert!(!gate.cef_tor_proxy_apply_gated_live_readiness_enabled_by_default);
        assert!(gate.cef_tor_proxy_apply_gated_live_readiness_diagnostics_only);
        assert!(gate.private_alpha_live_tor_readiness_required);
        assert!(!gate.private_alpha_live_tor_readiness_present);
        assert!(!gate.cef_proxy_apply_performed);
        assert!(!gate.cef_proxy_mutation_api_called);
        assert!(!gate.external_browsing_unlocked);
        assert!(gate.external_browsing_locked_until_proxy_ready);
        assert_eq!(
            gate.cef_tor_proxy_apply_gated_live_readiness_state,
            "cef_tor_proxy_apply_gated_live_readiness_scaffold_only"
        );
        assert_eq!(
            gate.next_step_recommendation,
            "manual_validation_review_required"
        );
    }

    #[test]
    fn scaffold_placeholders_are_conservative() {
        let gate = CefTorProxyApplyGatedLiveReadinessScaffold::evaluate_cef_tor_proxy_apply_gated_live_readiness_placeholder();
        assert!(gate.placeholder_only);
        assert!(!gate.gate_function_called);
        assert!(!gate.external_browsing_unlocked);

        let readiness =
            CefTorProxyApplyGatedLiveReadinessScaffold::evaluate_cef_tor_proxy_apply_live_readiness_required_placeholder();
        assert_eq!(
            readiness.next_step_recommendation,
            "blocked_missing_live_tor_readiness"
        );

        let unlock =
            CefTorProxyApplyGatedLiveReadinessScaffold::evaluate_cef_tor_proxy_apply_browsing_unlock_placeholder();
        assert!(!unlock.external_browsing_unlocked);
    }

    #[test]
    fn gate_blocks_without_live_readiness_in_test_build() {
        let _env = ClearedTorRuntimeTestEnv::new();
        let request = CefTorProxyApplyGatedLiveReadinessRequest {
            explicit_opt_in: true,
            manual_validation_acknowledged: true,
            bootstrap_readiness_result: blocked_bootstrap_readiness(),
        };
        let result = attempt_cef_tor_proxy_apply_gated_live_readiness(&request);
        assert!(result.gate_blocked);
        assert_eq!(result.blocked_reason, "gate_disabled_in_test_build");
    }

    #[test]
    fn planner_blocks_without_live_readiness_and_browsing_locked() {
        let gate = plan_cef_tor_proxy_apply_gated_live_readiness();
        assert!(gate.proxy_apply_blocked_without_live_readiness_and_browsing_locked());
    }
}
