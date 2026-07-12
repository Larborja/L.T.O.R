//! CEF external browsing Tor-gated unlock (planner is diagnostics/check-only).
//!
//! Models gated external browsing unlock eligibility after private-alpha live Tor readiness and
//! CEF proxy-apply gate success. Does not unlock browsing by default, apply proxy, make network
//! requests, or run automated validation. CI and default runtime remain inert.

use ltor_core::{
    DEFAULT_CEF_EXTERNAL_BROWSING_TOR_GATED_UNLOCK_DECISION,
    DEFAULT_CEF_EXTERNAL_BROWSING_TOR_GATED_UNLOCK_DIAGNOSTICS_ONLY,
    DEFAULT_CEF_EXTERNAL_BROWSING_TOR_GATED_UNLOCK_DOES_NOT_PROVE_ANONYMITY,
    DEFAULT_CEF_EXTERNAL_BROWSING_TOR_GATED_UNLOCK_ENABLED,
    DEFAULT_CEF_EXTERNAL_BROWSING_TOR_GATED_UNLOCK_ENABLED_BY_DEFAULT,
    DEFAULT_CEF_EXTERNAL_BROWSING_TOR_GATED_UNLOCK_NEXT_STEP_RECOMMENDATION,
    DEFAULT_CEF_EXTERNAL_BROWSING_TOR_GATED_UNLOCK_PERFORMED_IN_CI_OR_DEFAULT,
    DEFAULT_CEF_EXTERNAL_BROWSING_TOR_GATED_UNLOCK_PUBLIC_RELEASE_READY,
    DEFAULT_CEF_EXTERNAL_BROWSING_TOR_GATED_UNLOCK_REQUIRES_LIVE_TOR_READINESS,
    DEFAULT_CEF_EXTERNAL_BROWSING_TOR_GATED_UNLOCK_REQUIRES_PROXY_APPLY_GATE,
    DEFAULT_CEF_EXTERNAL_BROWSING_TOR_GATED_UNLOCK_STATE,
    DEFAULT_CEF_EXTERNAL_BROWSING_TOR_GATED_UNLOCK_UNLOCK_BY_DEFAULT,
    DEFAULT_CEF_PROXY_APPLY_LIVE_MUTATION_API_CALLED, DEFAULT_CEF_PROXY_APPLY_PERFORMED,
    DEFAULT_CLEARNET_FALLBACK_ALLOWED, DEFAULT_PROXY_BYPASS_ALLOWED,
};

use crate::{
    plan_cef_tor_proxy_apply_gated_live_readiness, tor_runtime_tests_enabled,
    CefTorProxyApplyGatedLiveReadinessAttemptResult,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CefExternalBrowsingTorGatedUnlockDiagnostics {
    pub cef_external_browsing_tor_gated_unlock_enabled: bool,
    pub cef_external_browsing_tor_gated_unlock_diagnostics_only: bool,
    pub cef_external_browsing_tor_gated_unlock_enabled_by_default: bool,
    pub cef_external_browsing_tor_gated_unlock_state: &'static str,
    pub cef_external_browsing_tor_gated_unlock_decision: &'static str,
    pub external_browsing_unlocked_by_default: bool,
    pub external_browsing_unlock_performed_in_ci_or_default: bool,
    pub cef_proxy_apply_performed: bool,
    pub cef_proxy_mutation_api_called: bool,
    pub direct_clearnet_fallback_allowed: bool,
    pub proxy_bypass_allowed: bool,
    pub public_release_ready: bool,
    pub next_step_recommendation: &'static str,
    pub tor_upstream_external_browsing_unlock_prerequisites_met: bool,
}

impl CefExternalBrowsingTorGatedUnlockDiagnostics {
    pub fn is_external_browsing_unlock_inert_by_default(&self) -> bool {
        self.cef_external_browsing_tor_gated_unlock_enabled
            && !self.cef_external_browsing_tor_gated_unlock_enabled_by_default
            && self.cef_external_browsing_tor_gated_unlock_diagnostics_only
            && !self.external_browsing_unlocked_by_default
            && !self.external_browsing_unlock_performed_in_ci_or_default
            && !self.cef_proxy_apply_performed
            && !self.cef_proxy_mutation_api_called
            && !self.direct_clearnet_fallback_allowed
            && !self.proxy_bypass_allowed
            && !self.public_release_ready
            && self.tor_upstream_external_browsing_unlock_prerequisites_met
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CefExternalBrowsingTorGatedUnlockAttemptResult {
    pub attempted: bool,
    pub unlock_eligible: bool,
    pub unlock_blocked: bool,
    pub blocked_reason: &'static str,
    pub user_safe_message: &'static str,
    pub external_browsing_unlocked: bool,
    pub unlock_label_only: bool,
    pub cef_proxy_apply_performed: bool,
    pub cef_proxy_mutation_api_called: bool,
    pub does_not_prove_anonymity: bool,
}

impl CefExternalBrowsingTorGatedUnlockAttemptResult {
    fn blocked(blocked_reason: &'static str, user_safe_message: &'static str) -> Self {
        Self {
            attempted: true,
            unlock_eligible: false,
            unlock_blocked: true,
            blocked_reason,
            user_safe_message,
            external_browsing_unlocked: false,
            unlock_label_only: true,
            cef_proxy_apply_performed: false,
            cef_proxy_mutation_api_called: false,
            does_not_prove_anonymity:
                DEFAULT_CEF_EXTERNAL_BROWSING_TOR_GATED_UNLOCK_DOES_NOT_PROVE_ANONYMITY,
        }
    }
}

#[derive(Debug, Clone)]
pub struct CefExternalBrowsingTorGatedUnlockRequest {
    pub explicit_opt_in: bool,
    pub manual_validation_acknowledged: bool,
    pub proxy_gate_result: CefTorProxyApplyGatedLiveReadinessAttemptResult,
}

#[cfg(not(test))]
pub fn attempt_cef_external_browsing_tor_gated_unlock(
    request: &CefExternalBrowsingTorGatedUnlockRequest,
) -> CefExternalBrowsingTorGatedUnlockAttemptResult {
    if !request.explicit_opt_in || !tor_runtime_tests_enabled() {
        return CefExternalBrowsingTorGatedUnlockAttemptResult::blocked(
            "explicit_opt_in_required",
            "External browsing Tor-gated unlock requires explicit opt-in.",
        );
    }
    if !request.manual_validation_acknowledged {
        return CefExternalBrowsingTorGatedUnlockAttemptResult::blocked(
            "manual_validation_required",
            "Manual validation checkpoint must be acknowledged.",
        );
    }
    let proxy = &request.proxy_gate_result;
    if proxy.gate_blocked || !proxy.gate_allowed || !proxy.private_alpha_live_tor_readiness_present
    {
        return CefExternalBrowsingTorGatedUnlockAttemptResult::blocked(
            "proxy_apply_gate_required",
            "CEF proxy-apply gate must succeed before browsing unlock eligibility.",
        );
    }
    let manual = std::env::var(
        ltor_core::DEFAULT_CEF_EXTERNAL_BROWSING_TOR_GATED_UNLOCK_MANUAL_EXECUTE_ENV_VAR,
    )
    .map(|v| v == "1")
    .unwrap_or(false);
    if !manual {
        return CefExternalBrowsingTorGatedUnlockAttemptResult::blocked(
            "manual_unlock_env_var_required",
            "Set the dedicated manual unlock env var for private-alpha browsing gate.",
        );
    }
    CefExternalBrowsingTorGatedUnlockAttemptResult {
        attempted: true,
        unlock_eligible: true,
        unlock_blocked: false,
        blocked_reason: "manual_private_alpha_unlock_label_only",
        user_safe_message:
            "Private-alpha browsing unlock eligibility modeled only; browsing not unlocked on this branch.",
        external_browsing_unlocked: false,
        unlock_label_only: true,
        cef_proxy_apply_performed: false,
        cef_proxy_mutation_api_called: false,
        does_not_prove_anonymity:
            DEFAULT_CEF_EXTERNAL_BROWSING_TOR_GATED_UNLOCK_DOES_NOT_PROVE_ANONYMITY,
    }
}

#[cfg(test)]
pub fn attempt_cef_external_browsing_tor_gated_unlock(
    request: &CefExternalBrowsingTorGatedUnlockRequest,
) -> CefExternalBrowsingTorGatedUnlockAttemptResult {
    let _ = request;
    CefExternalBrowsingTorGatedUnlockAttemptResult::blocked(
        "unlock_disabled_in_test_build",
        "External browsing unlock is compiled out of test builds.",
    )
}

pub fn plan_cef_external_browsing_tor_gated_unlock() -> CefExternalBrowsingTorGatedUnlockDiagnostics
{
    let proxy_gate = plan_cef_tor_proxy_apply_gated_live_readiness();
    let proxy_met = proxy_gate.is_gated_live_readiness_inert_by_default()
        && DEFAULT_CEF_EXTERNAL_BROWSING_TOR_GATED_UNLOCK_REQUIRES_PROXY_APPLY_GATE
        && DEFAULT_CEF_EXTERNAL_BROWSING_TOR_GATED_UNLOCK_REQUIRES_LIVE_TOR_READINESS;

    CefExternalBrowsingTorGatedUnlockDiagnostics {
        cef_external_browsing_tor_gated_unlock_enabled:
            DEFAULT_CEF_EXTERNAL_BROWSING_TOR_GATED_UNLOCK_ENABLED,
        cef_external_browsing_tor_gated_unlock_diagnostics_only:
            DEFAULT_CEF_EXTERNAL_BROWSING_TOR_GATED_UNLOCK_DIAGNOSTICS_ONLY,
        cef_external_browsing_tor_gated_unlock_enabled_by_default:
            DEFAULT_CEF_EXTERNAL_BROWSING_TOR_GATED_UNLOCK_ENABLED_BY_DEFAULT,
        cef_external_browsing_tor_gated_unlock_state:
            DEFAULT_CEF_EXTERNAL_BROWSING_TOR_GATED_UNLOCK_STATE,
        cef_external_browsing_tor_gated_unlock_decision:
            DEFAULT_CEF_EXTERNAL_BROWSING_TOR_GATED_UNLOCK_DECISION,
        external_browsing_unlocked_by_default:
            DEFAULT_CEF_EXTERNAL_BROWSING_TOR_GATED_UNLOCK_UNLOCK_BY_DEFAULT,
        external_browsing_unlock_performed_in_ci_or_default:
            DEFAULT_CEF_EXTERNAL_BROWSING_TOR_GATED_UNLOCK_PERFORMED_IN_CI_OR_DEFAULT,
        cef_proxy_apply_performed: DEFAULT_CEF_PROXY_APPLY_PERFORMED,
        cef_proxy_mutation_api_called: DEFAULT_CEF_PROXY_APPLY_LIVE_MUTATION_API_CALLED,
        direct_clearnet_fallback_allowed: DEFAULT_CLEARNET_FALLBACK_ALLOWED,
        proxy_bypass_allowed: DEFAULT_PROXY_BYPASS_ALLOWED,
        public_release_ready: DEFAULT_CEF_EXTERNAL_BROWSING_TOR_GATED_UNLOCK_PUBLIC_RELEASE_READY,
        next_step_recommendation:
            DEFAULT_CEF_EXTERNAL_BROWSING_TOR_GATED_UNLOCK_NEXT_STEP_RECOMMENDATION,
        tor_upstream_external_browsing_unlock_prerequisites_met: proxy_met,
    }
}
