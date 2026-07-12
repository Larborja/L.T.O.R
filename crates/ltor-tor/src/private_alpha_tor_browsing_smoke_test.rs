//! Private-alpha Tor browsing smoke test (planner is diagnostics/check-only).
//!
//! Models a manual/private-alpha smoke validation readiness path for Tor-gated browsing after
//! private-alpha live Tor readiness, CEF proxy-apply gated live readiness, and external browsing
//! Tor-gated unlock eligibility. The planner does not make network requests, fetch resources,
//! launch Tor, query the control port, probe SOCKS, run DNS/leak tests, apply CEF proxy settings,
//! call CEF proxy mutation APIs, or unlock browsing. CI and default runtime remain inert and
//! network-free.

use ltor_core::{
    DEFAULT_CEF_EXTERNAL_BROWSING_TOR_GATED_UNLOCK_UNLOCK_BY_DEFAULT,
    DEFAULT_CEF_PROXY_APPLY_LIVE_MUTATION_API_CALLED, DEFAULT_CEF_PROXY_APPLY_PERFORMED,
    DEFAULT_CLEARNET_FALLBACK_ALLOWED,
    DEFAULT_PRIVATE_ALPHA_TOR_BROWSING_SMOKE_TEST_AUTOMATED_NETWORK_VALIDATION_PERFORMED,
    DEFAULT_PRIVATE_ALPHA_TOR_BROWSING_SMOKE_TEST_CALLED_IN_CI_OR_DEFAULT,
    DEFAULT_PRIVATE_ALPHA_TOR_BROWSING_SMOKE_TEST_DECISION,
    DEFAULT_PRIVATE_ALPHA_TOR_BROWSING_SMOKE_TEST_DIAGNOSTICS_ONLY,
    DEFAULT_PRIVATE_ALPHA_TOR_BROWSING_SMOKE_TEST_DOES_NOT_PROVE_ANONYMITY,
    DEFAULT_PRIVATE_ALPHA_TOR_BROWSING_SMOKE_TEST_ENABLED,
    DEFAULT_PRIVATE_ALPHA_TOR_BROWSING_SMOKE_TEST_ENABLED_BY_DEFAULT,
    DEFAULT_PRIVATE_ALPHA_TOR_BROWSING_SMOKE_TEST_EXTERNAL_BROWSING_GATE_REQUIRED,
    DEFAULT_PRIVATE_ALPHA_TOR_BROWSING_SMOKE_TEST_LIVE_TOR_READINESS_REQUIRED,
    DEFAULT_PRIVATE_ALPHA_TOR_BROWSING_SMOKE_TEST_MANUAL_PRIVATE_ALPHA_ONLY,
    DEFAULT_PRIVATE_ALPHA_TOR_BROWSING_SMOKE_TEST_NETWORK_REQUEST_PERFORMED,
    DEFAULT_PRIVATE_ALPHA_TOR_BROWSING_SMOKE_TEST_NEXT_STEP_RECOMMENDATION,
    DEFAULT_PRIVATE_ALPHA_TOR_BROWSING_SMOKE_TEST_OPT_IN_REQUIRED,
    DEFAULT_PRIVATE_ALPHA_TOR_BROWSING_SMOKE_TEST_PERFORMED,
    DEFAULT_PRIVATE_ALPHA_TOR_BROWSING_SMOKE_TEST_PROXY_APPLY_GATE_REQUIRED,
    DEFAULT_PRIVATE_ALPHA_TOR_BROWSING_SMOKE_TEST_PUBLIC_RELEASE_READY,
    DEFAULT_PRIVATE_ALPHA_TOR_BROWSING_SMOKE_TEST_RESOURCE_FETCH_PERFORMED,
    DEFAULT_PRIVATE_ALPHA_TOR_BROWSING_SMOKE_TEST_STATE, DEFAULT_PROXY_BYPASS_ALLOWED,
    DEFAULT_TOR_CONTROL_PORT_QUERIED, DEFAULT_TOR_CONTROL_PORT_USED,
    DEFAULT_TOR_DNS_LEAK_TEST_PERFORMED, DEFAULT_TOR_MANUAL_LAUNCH_DNS_LEAK_WARNING_PRESENT,
    DEFAULT_TOR_SOCKS_PORT_PROBED,
};

use crate::{
    plan_cef_external_browsing_tor_gated_unlock, tor_runtime_tests_enabled,
    CefExternalBrowsingTorGatedUnlockAttemptResult,
    CefTorProxyApplyGatedLiveReadinessAttemptResult,
};

/// Diagnostics for the private-alpha Tor browsing smoke-test scaffold.
///
/// Reports that smoke testing is manual/private-alpha only, that the planner is diagnostics-only,
/// and that CI/default runtime remain inert and network-free.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrivateAlphaTorBrowsingSmokeTestDiagnostics {
    pub private_alpha_tor_browsing_smoke_test_enabled: bool,
    pub private_alpha_tor_browsing_smoke_test_diagnostics_only: bool,
    pub private_alpha_tor_browsing_smoke_test_enabled_by_default: bool,
    pub private_alpha_tor_browsing_smoke_test_state: &'static str,
    pub private_alpha_tor_browsing_smoke_test_decision: &'static str,
    pub manual_private_alpha_only: bool,
    pub private_alpha_live_tor_readiness_required: bool,
    pub private_alpha_live_tor_readiness_present: bool,
    pub cef_proxy_apply_gate_required: bool,
    pub cef_proxy_apply_gate_present: bool,
    pub external_browsing_tor_gate_required: bool,
    pub external_browsing_tor_gate_present: bool,
    pub smoke_test_opt_in_required: bool,
    pub smoke_test_performed: bool,
    pub smoke_test_called_in_ci_or_default: bool,
    pub network_request_performed: bool,
    pub resource_fetch_performed: bool,
    pub dns_leak_test_performed: bool,
    pub automated_network_validation_performed: bool,
    pub tor_process_spawned: bool,
    pub tor_binary_executed: bool,
    pub tor_control_port_used: bool,
    pub tor_control_port_queried: bool,
    pub tor_socks_port_probed: bool,
    pub cef_proxy_apply_performed: bool,
    pub cef_proxy_mutation_api_called: bool,
    pub external_browsing_unlocked_by_default: bool,
    pub direct_clearnet_fallback_allowed: bool,
    pub proxy_bypass_allowed: bool,
    pub dns_leak_warning_present: bool,
    pub public_release_ready: bool,
    pub does_not_prove_anonymity: bool,
    pub next_step_recommendation: &'static str,
    pub tor_upstream_smoke_test_prerequisites_met: bool,
}

impl PrivateAlphaTorBrowsingSmokeTestDiagnostics {
    pub fn is_smoke_test_inert_by_default(&self) -> bool {
        self.private_alpha_tor_browsing_smoke_test_enabled
            && !self.private_alpha_tor_browsing_smoke_test_enabled_by_default
            && self.private_alpha_tor_browsing_smoke_test_diagnostics_only
            && self.manual_private_alpha_only
            && !self.private_alpha_live_tor_readiness_present
            && !self.smoke_test_performed
            && !self.smoke_test_called_in_ci_or_default
            && !self.network_request_performed
            && !self.resource_fetch_performed
            && !self.dns_leak_test_performed
            && !self.automated_network_validation_performed
            && !self.tor_process_spawned
            && !self.tor_binary_executed
            && !self.tor_control_port_used
            && !self.tor_control_port_queried
            && !self.tor_socks_port_probed
            && !self.cef_proxy_apply_performed
            && !self.cef_proxy_mutation_api_called
            && !self.external_browsing_unlocked_by_default
            && !self.direct_clearnet_fallback_allowed
            && !self.proxy_bypass_allowed
            && !self.public_release_ready
            && self.does_not_prove_anonymity
            && self.dns_leak_warning_present
            && self.tor_upstream_smoke_test_prerequisites_met
    }
}

/// Result of an explicit manual private-alpha smoke-test readiness attempt.
///
/// Models manual smoke-test readiness eligibility only. Never performs a live browsing smoke test,
/// network request, resource fetch, DNS/leak test, SOCKS probe, or control-port query.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrivateAlphaTorBrowsingSmokeTestAttemptResult {
    pub attempted: bool,
    pub smoke_test_ready_eligible: bool,
    pub smoke_test_blocked: bool,
    pub blocked_reason: &'static str,
    pub user_safe_message: &'static str,
    pub smoke_test_performed: bool,
    pub smoke_test_readiness_label_only: bool,
    pub network_request_performed: bool,
    pub resource_fetch_performed: bool,
    pub dns_leak_test_performed: bool,
    pub does_not_prove_anonymity: bool,
}

impl PrivateAlphaTorBrowsingSmokeTestAttemptResult {
    fn blocked(blocked_reason: &'static str, user_safe_message: &'static str) -> Self {
        Self {
            attempted: true,
            smoke_test_ready_eligible: false,
            smoke_test_blocked: true,
            blocked_reason,
            user_safe_message,
            smoke_test_performed: false,
            smoke_test_readiness_label_only: true,
            network_request_performed: false,
            resource_fetch_performed: false,
            dns_leak_test_performed: false,
            does_not_prove_anonymity:
                DEFAULT_PRIVATE_ALPHA_TOR_BROWSING_SMOKE_TEST_DOES_NOT_PROVE_ANONYMITY,
        }
    }
}

/// Request for an explicit manual private-alpha smoke-test readiness attempt.
#[derive(Debug, Clone)]
pub struct PrivateAlphaTorBrowsingSmokeTestRequest {
    pub explicit_opt_in: bool,
    pub manual_validation_acknowledged: bool,
    pub proxy_gate_result: CefTorProxyApplyGatedLiveReadinessAttemptResult,
    pub external_browsing_unlock_result: CefExternalBrowsingTorGatedUnlockAttemptResult,
}

/// Explicit manual private-alpha Tor browsing smoke-test readiness attempt.
///
/// Manual/private-alpha only. Requires explicit opt-in, private-alpha live Tor readiness, CEF
/// proxy-apply gate success, external browsing Tor-gated unlock eligibility, and a dedicated
/// manual env var. Fails closed if any prerequisite is missing. Never performs a live browsing
/// smoke test, network request, resource fetch, DNS/leak test, SOCKS probe, or control-port query.
/// Never called from default runtime, session diagnostics, prototype checks, normal validation
/// scripts, or CI. Compiled out of test builds.
#[cfg(not(test))]
pub fn attempt_private_alpha_tor_browsing_smoke_test(
    request: &PrivateAlphaTorBrowsingSmokeTestRequest,
) -> PrivateAlphaTorBrowsingSmokeTestAttemptResult {
    if !request.explicit_opt_in || !tor_runtime_tests_enabled() {
        return PrivateAlphaTorBrowsingSmokeTestAttemptResult::blocked(
            "explicit_opt_in_required",
            "Private-alpha Tor browsing smoke test requires explicit opt-in.",
        );
    }
    if !request.manual_validation_acknowledged {
        return PrivateAlphaTorBrowsingSmokeTestAttemptResult::blocked(
            "manual_validation_required",
            "Manual validation checkpoint must be acknowledged.",
        );
    }
    let proxy = &request.proxy_gate_result;
    if !proxy.private_alpha_live_tor_readiness_present {
        return PrivateAlphaTorBrowsingSmokeTestAttemptResult::blocked(
            "blocked_missing_live_tor_readiness",
            "Private-alpha live Tor diagnostic readiness must be present before smoke test.",
        );
    }
    if proxy.gate_blocked || !proxy.gate_allowed {
        return PrivateAlphaTorBrowsingSmokeTestAttemptResult::blocked(
            "blocked_missing_proxy_gate",
            "CEF proxy-apply gate must succeed before smoke-test readiness.",
        );
    }
    let unlock = &request.external_browsing_unlock_result;
    if unlock.unlock_blocked || !unlock.unlock_eligible {
        return PrivateAlphaTorBrowsingSmokeTestAttemptResult::blocked(
            "blocked_missing_external_browsing_gate",
            "External browsing Tor-gated unlock eligibility must be present before smoke test.",
        );
    }
    let manual = std::env::var(
        ltor_core::DEFAULT_PRIVATE_ALPHA_TOR_BROWSING_SMOKE_TEST_MANUAL_EXECUTE_ENV_VAR,
    )
    .map(|v| v == "1")
    .unwrap_or(false);
    if !manual {
        return PrivateAlphaTorBrowsingSmokeTestAttemptResult::blocked(
            "manual_smoke_test_env_var_required",
            "Set the dedicated manual smoke-test env var for private-alpha validation.",
        );
    }
    PrivateAlphaTorBrowsingSmokeTestAttemptResult {
        attempted: true,
        smoke_test_ready_eligible: true,
        smoke_test_blocked: false,
        blocked_reason: "manual_private_alpha_smoke_test_label_only",
        user_safe_message:
            "Private-alpha smoke-test readiness modeled only; no live browsing smoke test performed on this branch.",
        smoke_test_performed: false,
        smoke_test_readiness_label_only: true,
        network_request_performed: false,
        resource_fetch_performed: false,
        dns_leak_test_performed: false,
        does_not_prove_anonymity:
            DEFAULT_PRIVATE_ALPHA_TOR_BROWSING_SMOKE_TEST_DOES_NOT_PROVE_ANONYMITY,
    }
}

/// Test-build stub — smoke-test body compiled out; always blocked.
#[cfg(test)]
pub fn attempt_private_alpha_tor_browsing_smoke_test(
    request: &PrivateAlphaTorBrowsingSmokeTestRequest,
) -> PrivateAlphaTorBrowsingSmokeTestAttemptResult {
    let _ = request;
    PrivateAlphaTorBrowsingSmokeTestAttemptResult::blocked(
        "smoke_test_disabled_in_test_build",
        "Private-alpha Tor browsing smoke test is compiled out of test builds.",
    )
}

/// Plans private-alpha Tor browsing smoke-test readiness labels.
///
/// Diagnostics/check-only. Never performs a smoke test, network request, resource fetch, DNS/leak
/// test, SOCKS probe, control-port query, CEF proxy apply, or browsing unlock.
pub fn plan_private_alpha_tor_browsing_smoke_test() -> PrivateAlphaTorBrowsingSmokeTestDiagnostics {
    let external_browsing = plan_cef_external_browsing_tor_gated_unlock();
    let external_gate_healthy = external_browsing.is_external_browsing_unlock_inert_by_default();

    let prerequisites_met = external_gate_healthy
        && DEFAULT_PRIVATE_ALPHA_TOR_BROWSING_SMOKE_TEST_EXTERNAL_BROWSING_GATE_REQUIRED
        && DEFAULT_PRIVATE_ALPHA_TOR_BROWSING_SMOKE_TEST_PROXY_APPLY_GATE_REQUIRED
        && DEFAULT_PRIVATE_ALPHA_TOR_BROWSING_SMOKE_TEST_LIVE_TOR_READINESS_REQUIRED;

    PrivateAlphaTorBrowsingSmokeTestDiagnostics {
        private_alpha_tor_browsing_smoke_test_enabled:
            DEFAULT_PRIVATE_ALPHA_TOR_BROWSING_SMOKE_TEST_ENABLED,
        private_alpha_tor_browsing_smoke_test_diagnostics_only:
            DEFAULT_PRIVATE_ALPHA_TOR_BROWSING_SMOKE_TEST_DIAGNOSTICS_ONLY,
        private_alpha_tor_browsing_smoke_test_enabled_by_default:
            DEFAULT_PRIVATE_ALPHA_TOR_BROWSING_SMOKE_TEST_ENABLED_BY_DEFAULT,
        private_alpha_tor_browsing_smoke_test_state:
            DEFAULT_PRIVATE_ALPHA_TOR_BROWSING_SMOKE_TEST_STATE,
        private_alpha_tor_browsing_smoke_test_decision:
            DEFAULT_PRIVATE_ALPHA_TOR_BROWSING_SMOKE_TEST_DECISION,
        manual_private_alpha_only:
            DEFAULT_PRIVATE_ALPHA_TOR_BROWSING_SMOKE_TEST_MANUAL_PRIVATE_ALPHA_ONLY,
        private_alpha_live_tor_readiness_required:
            DEFAULT_PRIVATE_ALPHA_TOR_BROWSING_SMOKE_TEST_LIVE_TOR_READINESS_REQUIRED,
        private_alpha_live_tor_readiness_present: false,
        cef_proxy_apply_gate_required:
            DEFAULT_PRIVATE_ALPHA_TOR_BROWSING_SMOKE_TEST_PROXY_APPLY_GATE_REQUIRED,
        cef_proxy_apply_gate_present: external_gate_healthy,
        external_browsing_tor_gate_required:
            DEFAULT_PRIVATE_ALPHA_TOR_BROWSING_SMOKE_TEST_EXTERNAL_BROWSING_GATE_REQUIRED,
        external_browsing_tor_gate_present: external_gate_healthy,
        smoke_test_opt_in_required: DEFAULT_PRIVATE_ALPHA_TOR_BROWSING_SMOKE_TEST_OPT_IN_REQUIRED,
        smoke_test_performed: DEFAULT_PRIVATE_ALPHA_TOR_BROWSING_SMOKE_TEST_PERFORMED,
        smoke_test_called_in_ci_or_default:
            DEFAULT_PRIVATE_ALPHA_TOR_BROWSING_SMOKE_TEST_CALLED_IN_CI_OR_DEFAULT,
        network_request_performed:
            DEFAULT_PRIVATE_ALPHA_TOR_BROWSING_SMOKE_TEST_NETWORK_REQUEST_PERFORMED,
        resource_fetch_performed:
            DEFAULT_PRIVATE_ALPHA_TOR_BROWSING_SMOKE_TEST_RESOURCE_FETCH_PERFORMED,
        dns_leak_test_performed: DEFAULT_TOR_DNS_LEAK_TEST_PERFORMED,
        automated_network_validation_performed:
            DEFAULT_PRIVATE_ALPHA_TOR_BROWSING_SMOKE_TEST_AUTOMATED_NETWORK_VALIDATION_PERFORMED,
        tor_process_spawned: false,
        tor_binary_executed: false,
        tor_control_port_used: DEFAULT_TOR_CONTROL_PORT_USED,
        tor_control_port_queried: DEFAULT_TOR_CONTROL_PORT_QUERIED,
        tor_socks_port_probed: DEFAULT_TOR_SOCKS_PORT_PROBED,
        cef_proxy_apply_performed: DEFAULT_CEF_PROXY_APPLY_PERFORMED,
        cef_proxy_mutation_api_called: DEFAULT_CEF_PROXY_APPLY_LIVE_MUTATION_API_CALLED,
        external_browsing_unlocked_by_default:
            DEFAULT_CEF_EXTERNAL_BROWSING_TOR_GATED_UNLOCK_UNLOCK_BY_DEFAULT,
        direct_clearnet_fallback_allowed: DEFAULT_CLEARNET_FALLBACK_ALLOWED,
        proxy_bypass_allowed: DEFAULT_PROXY_BYPASS_ALLOWED,
        dns_leak_warning_present: DEFAULT_TOR_MANUAL_LAUNCH_DNS_LEAK_WARNING_PRESENT,
        public_release_ready: DEFAULT_PRIVATE_ALPHA_TOR_BROWSING_SMOKE_TEST_PUBLIC_RELEASE_READY,
        does_not_prove_anonymity:
            DEFAULT_PRIVATE_ALPHA_TOR_BROWSING_SMOKE_TEST_DOES_NOT_PROVE_ANONYMITY,
        next_step_recommendation:
            DEFAULT_PRIVATE_ALPHA_TOR_BROWSING_SMOKE_TEST_NEXT_STEP_RECOMMENDATION,
        tor_upstream_smoke_test_prerequisites_met: prerequisites_met,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_env_lock::ClearedTorRuntimeTestEnv;

    fn blocked_proxy_gate() -> CefTorProxyApplyGatedLiveReadinessAttemptResult {
        CefTorProxyApplyGatedLiveReadinessAttemptResult {
            attempted: true,
            gate_allowed: false,
            gate_blocked: true,
            blocked_reason: "gate_disabled_in_test_build",
            user_safe_message: "blocked",
            explicit_opt_in_missing: false,
            manual_validation_missing: false,
            live_tor_readiness_missing: true,
            manual_env_missing: false,
            gate_summary: Default::default(),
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

    fn blocked_external_browsing_unlock() -> CefExternalBrowsingTorGatedUnlockAttemptResult {
        CefExternalBrowsingTorGatedUnlockAttemptResult {
            attempted: true,
            unlock_eligible: false,
            unlock_blocked: true,
            blocked_reason: "unlock_disabled_in_test_build",
            user_safe_message: "blocked",
            external_browsing_unlocked: false,
            unlock_label_only: true,
            cef_proxy_apply_performed: false,
            cef_proxy_mutation_api_called: false,
            does_not_prove_anonymity: true,
        }
    }

    #[test]
    fn planner_defaults_are_inert() {
        let _env = ClearedTorRuntimeTestEnv::new();
        let smoke = plan_private_alpha_tor_browsing_smoke_test();
        assert!(smoke.is_smoke_test_inert_by_default());
        assert!(!smoke.private_alpha_tor_browsing_smoke_test_enabled_by_default);
        assert!(smoke.private_alpha_tor_browsing_smoke_test_diagnostics_only);
        assert!(smoke.manual_private_alpha_only);
        assert!(!smoke.smoke_test_performed);
        assert!(!smoke.network_request_performed);
        assert!(!smoke.resource_fetch_performed);
        assert!(!smoke.dns_leak_test_performed);
        assert!(!smoke.automated_network_validation_performed);
        assert!(!smoke.tor_socks_port_probed);
        assert!(!smoke.tor_control_port_queried);
        assert!(!smoke.cef_proxy_apply_performed);
        assert!(!smoke.external_browsing_unlocked_by_default);
        assert!(!smoke.direct_clearnet_fallback_allowed);
        assert!(!smoke.proxy_bypass_allowed);
        assert!(smoke.dns_leak_warning_present);
        assert_eq!(
            smoke.private_alpha_tor_browsing_smoke_test_state,
            "private_alpha_tor_browsing_smoke_test_scaffold_only"
        );
        assert_eq!(
            smoke.next_step_recommendation,
            "manual_validation_review_required"
        );
    }

    #[test]
    fn smoke_test_blocks_in_test_build() {
        let _env = ClearedTorRuntimeTestEnv::new();
        let request = PrivateAlphaTorBrowsingSmokeTestRequest {
            explicit_opt_in: true,
            manual_validation_acknowledged: true,
            proxy_gate_result: blocked_proxy_gate(),
            external_browsing_unlock_result: blocked_external_browsing_unlock(),
        };
        let result = attempt_private_alpha_tor_browsing_smoke_test(&request);
        assert!(result.smoke_test_blocked);
        assert!(!result.smoke_test_performed);
        assert!(!result.network_request_performed);
        assert_eq!(result.blocked_reason, "smoke_test_disabled_in_test_build");
    }
}
