//! Private-alpha network leak manual validation (planner is diagnostics/check-only).
//!
//! Models a manual/private-alpha leak-risk validation checklist readiness path after private-alpha
//! Tor browsing smoke-test readiness. The planner does not make network requests, fetch resources,
//! launch Tor, query the control port, probe SOCKS, or run automated DNS/IP/WebRTC/leak tests. CI
//! and default runtime remain inert and network-free.

use ltor_core::{
    DEFAULT_CEF_EXTERNAL_BROWSING_TOR_GATED_UNLOCK_UNLOCK_BY_DEFAULT,
    DEFAULT_CEF_PROXY_APPLY_LIVE_MUTATION_API_CALLED, DEFAULT_CEF_PROXY_APPLY_PERFORMED,
    DEFAULT_CLEARNET_FALLBACK_ALLOWED,
    DEFAULT_PRIVATE_ALPHA_NETWORK_LEAK_MANUAL_VALIDATION_AUTOMATED_NETWORK_VALIDATION_PERFORMED,
    DEFAULT_PRIVATE_ALPHA_NETWORK_LEAK_MANUAL_VALIDATION_CALLED_IN_CI_OR_DEFAULT,
    DEFAULT_PRIVATE_ALPHA_NETWORK_LEAK_MANUAL_VALIDATION_DECISION,
    DEFAULT_PRIVATE_ALPHA_NETWORK_LEAK_MANUAL_VALIDATION_DIAGNOSTICS_ONLY,
    DEFAULT_PRIVATE_ALPHA_NETWORK_LEAK_MANUAL_VALIDATION_DNS_LEAK_TEST_PERFORMED,
    DEFAULT_PRIVATE_ALPHA_NETWORK_LEAK_MANUAL_VALIDATION_DNS_LEAK_WARNING_PRESENT,
    DEFAULT_PRIVATE_ALPHA_NETWORK_LEAK_MANUAL_VALIDATION_DOES_NOT_PROVE_ANONYMITY,
    DEFAULT_PRIVATE_ALPHA_NETWORK_LEAK_MANUAL_VALIDATION_ENABLED,
    DEFAULT_PRIVATE_ALPHA_NETWORK_LEAK_MANUAL_VALIDATION_ENABLED_BY_DEFAULT,
    DEFAULT_PRIVATE_ALPHA_NETWORK_LEAK_MANUAL_VALIDATION_IP_LEAK_TEST_PERFORMED,
    DEFAULT_PRIVATE_ALPHA_NETWORK_LEAK_MANUAL_VALIDATION_MANUAL_PRIVATE_ALPHA_ONLY,
    DEFAULT_PRIVATE_ALPHA_NETWORK_LEAK_MANUAL_VALIDATION_NETWORK_REQUEST_PERFORMED,
    DEFAULT_PRIVATE_ALPHA_NETWORK_LEAK_MANUAL_VALIDATION_NEXT_STEP_RECOMMENDATION,
    DEFAULT_PRIVATE_ALPHA_NETWORK_LEAK_MANUAL_VALIDATION_OPT_IN_REQUIRED,
    DEFAULT_PRIVATE_ALPHA_NETWORK_LEAK_MANUAL_VALIDATION_PERFORMED,
    DEFAULT_PRIVATE_ALPHA_NETWORK_LEAK_MANUAL_VALIDATION_PROXY_FAILURE_WARNING_PRESENT,
    DEFAULT_PRIVATE_ALPHA_NETWORK_LEAK_MANUAL_VALIDATION_PUBLIC_RELEASE_READY,
    DEFAULT_PRIVATE_ALPHA_NETWORK_LEAK_MANUAL_VALIDATION_RESOURCE_FETCH_PERFORMED,
    DEFAULT_PRIVATE_ALPHA_NETWORK_LEAK_MANUAL_VALIDATION_SMOKE_TEST_REQUIRED,
    DEFAULT_PRIVATE_ALPHA_NETWORK_LEAK_MANUAL_VALIDATION_STATE,
    DEFAULT_PRIVATE_ALPHA_NETWORK_LEAK_MANUAL_VALIDATION_WEBRTC_LEAK_TEST_PERFORMED,
    DEFAULT_PRIVATE_ALPHA_NETWORK_LEAK_MANUAL_VALIDATION_WEBRTC_WARNING_PRESENT,
    DEFAULT_PROXY_BYPASS_ALLOWED, DEFAULT_TOR_CONTROL_PORT_QUERIED, DEFAULT_TOR_CONTROL_PORT_USED,
    DEFAULT_TOR_SOCKS_PORT_PROBED,
};

use crate::{
    plan_private_alpha_tor_browsing_smoke_test, tor_runtime_tests_enabled,
    PrivateAlphaTorBrowsingSmokeTestAttemptResult,
};

/// Diagnostics for the private-alpha network leak manual-validation scaffold.
///
/// Reports that leak validation is manual/private-alpha only, that the planner is diagnostics-only,
/// and that CI/default runtime remain inert and network-free.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrivateAlphaNetworkLeakManualValidationDiagnostics {
    pub private_alpha_network_leak_manual_validation_enabled: bool,
    pub private_alpha_network_leak_manual_validation_diagnostics_only: bool,
    pub private_alpha_network_leak_manual_validation_enabled_by_default: bool,
    pub private_alpha_network_leak_manual_validation_state: &'static str,
    pub private_alpha_network_leak_manual_validation_decision: &'static str,
    pub manual_private_alpha_only: bool,
    pub private_alpha_tor_browsing_smoke_test_required: bool,
    pub private_alpha_tor_browsing_smoke_test_present: bool,
    pub manual_validation_opt_in_required: bool,
    pub manual_validation_performed: bool,
    pub manual_validation_called_in_ci_or_default: bool,
    pub network_request_performed: bool,
    pub resource_fetch_performed: bool,
    pub dns_leak_test_performed: bool,
    pub ip_leak_test_performed: bool,
    pub webrtc_leak_test_performed: bool,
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
    pub proxy_failure_warning_present: bool,
    pub webrtc_warning_present: bool,
    pub public_release_ready: bool,
    pub does_not_prove_anonymity: bool,
    pub next_step_recommendation: &'static str,
    pub tor_upstream_leak_validation_prerequisites_met: bool,
}

impl PrivateAlphaNetworkLeakManualValidationDiagnostics {
    pub fn is_leak_validation_inert_by_default(&self) -> bool {
        self.private_alpha_network_leak_manual_validation_enabled
            && !self.private_alpha_network_leak_manual_validation_enabled_by_default
            && self.private_alpha_network_leak_manual_validation_diagnostics_only
            && self.manual_private_alpha_only
            && !self.manual_validation_performed
            && !self.manual_validation_called_in_ci_or_default
            && !self.network_request_performed
            && !self.resource_fetch_performed
            && !self.dns_leak_test_performed
            && !self.ip_leak_test_performed
            && !self.webrtc_leak_test_performed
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
            && self.proxy_failure_warning_present
            && self.webrtc_warning_present
            && self.tor_upstream_leak_validation_prerequisites_met
    }
}

/// Result of an explicit manual private-alpha network leak validation checklist attempt.
///
/// Models manual checklist readiness eligibility only. Never performs automated network, DNS, IP,
/// WebRTC, or leak tests, SOCKS probes, or control-port queries.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrivateAlphaNetworkLeakManualValidationAttemptResult {
    pub attempted: bool,
    pub checklist_ready_eligible: bool,
    pub checklist_blocked: bool,
    pub blocked_reason: &'static str,
    pub user_safe_message: &'static str,
    pub manual_validation_performed: bool,
    pub checklist_label_only: bool,
    pub network_request_performed: bool,
    pub resource_fetch_performed: bool,
    pub dns_leak_test_performed: bool,
    pub ip_leak_test_performed: bool,
    pub webrtc_leak_test_performed: bool,
    pub does_not_prove_anonymity: bool,
}

impl PrivateAlphaNetworkLeakManualValidationAttemptResult {
    fn blocked(blocked_reason: &'static str, user_safe_message: &'static str) -> Self {
        Self {
            attempted: true,
            checklist_ready_eligible: false,
            checklist_blocked: true,
            blocked_reason,
            user_safe_message,
            manual_validation_performed: false,
            checklist_label_only: true,
            network_request_performed: false,
            resource_fetch_performed: false,
            dns_leak_test_performed: false,
            ip_leak_test_performed: false,
            webrtc_leak_test_performed: false,
            does_not_prove_anonymity:
                DEFAULT_PRIVATE_ALPHA_NETWORK_LEAK_MANUAL_VALIDATION_DOES_NOT_PROVE_ANONYMITY,
        }
    }
}

/// Request for an explicit manual private-alpha network leak validation checklist attempt.
#[derive(Debug, Clone)]
pub struct PrivateAlphaNetworkLeakManualValidationRequest {
    pub explicit_opt_in: bool,
    pub manual_validation_acknowledged: bool,
    pub smoke_test_result: PrivateAlphaTorBrowsingSmokeTestAttemptResult,
}

/// Explicit manual private-alpha network leak validation checklist attempt.
///
/// Manual/private-alpha only. Requires explicit opt-in, private-alpha Tor browsing smoke-test
/// readiness, and a dedicated manual env var. Fails closed if smoke-test readiness is missing.
/// Never performs automated network, DNS, IP, WebRTC, or leak tests, SOCKS probes, or
/// control-port queries. Never called from default runtime, session diagnostics, prototype checks,
/// normal validation scripts, or CI. Compiled out of test builds.
#[cfg(not(test))]
pub fn attempt_private_alpha_network_leak_manual_validation(
    request: &PrivateAlphaNetworkLeakManualValidationRequest,
) -> PrivateAlphaNetworkLeakManualValidationAttemptResult {
    if !request.explicit_opt_in || !tor_runtime_tests_enabled() {
        return PrivateAlphaNetworkLeakManualValidationAttemptResult::blocked(
            "explicit_opt_in_required",
            "Private-alpha network leak manual validation requires explicit opt-in.",
        );
    }
    if !request.manual_validation_acknowledged {
        return PrivateAlphaNetworkLeakManualValidationAttemptResult::blocked(
            "manual_validation_required",
            "Manual validation checkpoint must be acknowledged.",
        );
    }
    let smoke = &request.smoke_test_result;
    if smoke.smoke_test_blocked || !smoke.smoke_test_ready_eligible {
        return PrivateAlphaNetworkLeakManualValidationAttemptResult::blocked(
            "blocked_missing_smoke_test_readiness",
            "Private-alpha Tor browsing smoke-test readiness must be present before leak validation.",
        );
    }
    let manual = std::env::var(
        ltor_core::DEFAULT_PRIVATE_ALPHA_NETWORK_LEAK_MANUAL_VALIDATION_MANUAL_EXECUTE_ENV_VAR,
    )
    .map(|v| v == "1")
    .unwrap_or(false);
    if !manual {
        return PrivateAlphaNetworkLeakManualValidationAttemptResult::blocked(
            "manual_leak_validation_env_var_required",
            "Set the dedicated manual leak-validation env var for private-alpha checklist.",
        );
    }
    PrivateAlphaNetworkLeakManualValidationAttemptResult {
        attempted: true,
        checklist_ready_eligible: true,
        checklist_blocked: false,
        blocked_reason: "manual_private_alpha_leak_validation_label_only",
        user_safe_message:
            "Private-alpha leak-validation checklist readiness modeled only; no automated leak tests performed on this branch.",
        manual_validation_performed: false,
        checklist_label_only: true,
        network_request_performed: false,
        resource_fetch_performed: false,
        dns_leak_test_performed: false,
        ip_leak_test_performed: false,
        webrtc_leak_test_performed: false,
        does_not_prove_anonymity:
            DEFAULT_PRIVATE_ALPHA_NETWORK_LEAK_MANUAL_VALIDATION_DOES_NOT_PROVE_ANONYMITY,
    }
}

/// Test-build stub — leak validation body compiled out; always blocked.
#[cfg(test)]
pub fn attempt_private_alpha_network_leak_manual_validation(
    request: &PrivateAlphaNetworkLeakManualValidationRequest,
) -> PrivateAlphaNetworkLeakManualValidationAttemptResult {
    let _ = request;
    PrivateAlphaNetworkLeakManualValidationAttemptResult::blocked(
        "leak_validation_disabled_in_test_build",
        "Private-alpha network leak manual validation is compiled out of test builds.",
    )
}

/// Plans private-alpha network leak manual-validation readiness labels.
///
/// Diagnostics/check-only. Never performs automated network, DNS, IP, WebRTC, or leak tests, SOCKS
/// probes, control-port queries, CEF proxy apply, or browsing unlock.
pub fn plan_private_alpha_network_leak_manual_validation(
) -> PrivateAlphaNetworkLeakManualValidationDiagnostics {
    let smoke_test = plan_private_alpha_tor_browsing_smoke_test();
    let smoke_test_healthy = smoke_test.is_smoke_test_inert_by_default();

    let prerequisites_met = smoke_test_healthy
        && DEFAULT_PRIVATE_ALPHA_NETWORK_LEAK_MANUAL_VALIDATION_SMOKE_TEST_REQUIRED;

    PrivateAlphaNetworkLeakManualValidationDiagnostics {
        private_alpha_network_leak_manual_validation_enabled:
            DEFAULT_PRIVATE_ALPHA_NETWORK_LEAK_MANUAL_VALIDATION_ENABLED,
        private_alpha_network_leak_manual_validation_diagnostics_only:
            DEFAULT_PRIVATE_ALPHA_NETWORK_LEAK_MANUAL_VALIDATION_DIAGNOSTICS_ONLY,
        private_alpha_network_leak_manual_validation_enabled_by_default:
            DEFAULT_PRIVATE_ALPHA_NETWORK_LEAK_MANUAL_VALIDATION_ENABLED_BY_DEFAULT,
        private_alpha_network_leak_manual_validation_state:
            DEFAULT_PRIVATE_ALPHA_NETWORK_LEAK_MANUAL_VALIDATION_STATE,
        private_alpha_network_leak_manual_validation_decision:
            DEFAULT_PRIVATE_ALPHA_NETWORK_LEAK_MANUAL_VALIDATION_DECISION,
        manual_private_alpha_only:
            DEFAULT_PRIVATE_ALPHA_NETWORK_LEAK_MANUAL_VALIDATION_MANUAL_PRIVATE_ALPHA_ONLY,
        private_alpha_tor_browsing_smoke_test_required:
            DEFAULT_PRIVATE_ALPHA_NETWORK_LEAK_MANUAL_VALIDATION_SMOKE_TEST_REQUIRED,
        private_alpha_tor_browsing_smoke_test_present: smoke_test_healthy,
        manual_validation_opt_in_required:
            DEFAULT_PRIVATE_ALPHA_NETWORK_LEAK_MANUAL_VALIDATION_OPT_IN_REQUIRED,
        manual_validation_performed:
            DEFAULT_PRIVATE_ALPHA_NETWORK_LEAK_MANUAL_VALIDATION_PERFORMED,
        manual_validation_called_in_ci_or_default:
            DEFAULT_PRIVATE_ALPHA_NETWORK_LEAK_MANUAL_VALIDATION_CALLED_IN_CI_OR_DEFAULT,
        network_request_performed:
            DEFAULT_PRIVATE_ALPHA_NETWORK_LEAK_MANUAL_VALIDATION_NETWORK_REQUEST_PERFORMED,
        resource_fetch_performed:
            DEFAULT_PRIVATE_ALPHA_NETWORK_LEAK_MANUAL_VALIDATION_RESOURCE_FETCH_PERFORMED,
        dns_leak_test_performed:
            DEFAULT_PRIVATE_ALPHA_NETWORK_LEAK_MANUAL_VALIDATION_DNS_LEAK_TEST_PERFORMED,
        ip_leak_test_performed:
            DEFAULT_PRIVATE_ALPHA_NETWORK_LEAK_MANUAL_VALIDATION_IP_LEAK_TEST_PERFORMED,
        webrtc_leak_test_performed:
            DEFAULT_PRIVATE_ALPHA_NETWORK_LEAK_MANUAL_VALIDATION_WEBRTC_LEAK_TEST_PERFORMED,
        automated_network_validation_performed:
            DEFAULT_PRIVATE_ALPHA_NETWORK_LEAK_MANUAL_VALIDATION_AUTOMATED_NETWORK_VALIDATION_PERFORMED,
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
        dns_leak_warning_present:
            DEFAULT_PRIVATE_ALPHA_NETWORK_LEAK_MANUAL_VALIDATION_DNS_LEAK_WARNING_PRESENT,
        proxy_failure_warning_present:
            DEFAULT_PRIVATE_ALPHA_NETWORK_LEAK_MANUAL_VALIDATION_PROXY_FAILURE_WARNING_PRESENT,
        webrtc_warning_present:
            DEFAULT_PRIVATE_ALPHA_NETWORK_LEAK_MANUAL_VALIDATION_WEBRTC_WARNING_PRESENT,
        public_release_ready:
            DEFAULT_PRIVATE_ALPHA_NETWORK_LEAK_MANUAL_VALIDATION_PUBLIC_RELEASE_READY,
        does_not_prove_anonymity:
            DEFAULT_PRIVATE_ALPHA_NETWORK_LEAK_MANUAL_VALIDATION_DOES_NOT_PROVE_ANONYMITY,
        next_step_recommendation:
            DEFAULT_PRIVATE_ALPHA_NETWORK_LEAK_MANUAL_VALIDATION_NEXT_STEP_RECOMMENDATION,
        tor_upstream_leak_validation_prerequisites_met: prerequisites_met,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_env_lock::ClearedTorRuntimeTestEnv;

    fn blocked_smoke_test() -> PrivateAlphaTorBrowsingSmokeTestAttemptResult {
        PrivateAlphaTorBrowsingSmokeTestAttemptResult {
            attempted: true,
            smoke_test_ready_eligible: false,
            smoke_test_blocked: true,
            blocked_reason: "smoke_test_disabled_in_test_build",
            user_safe_message: "blocked",
            smoke_test_performed: false,
            smoke_test_readiness_label_only: true,
            network_request_performed: false,
            resource_fetch_performed: false,
            dns_leak_test_performed: false,
            does_not_prove_anonymity: true,
        }
    }

    #[test]
    fn planner_defaults_are_inert() {
        let _env = ClearedTorRuntimeTestEnv::new();
        let leak = plan_private_alpha_network_leak_manual_validation();
        assert!(leak.is_leak_validation_inert_by_default());
        assert!(!leak.private_alpha_network_leak_manual_validation_enabled_by_default);
        assert!(leak.private_alpha_network_leak_manual_validation_diagnostics_only);
        assert!(leak.manual_private_alpha_only);
        assert!(!leak.manual_validation_performed);
        assert!(!leak.network_request_performed);
        assert!(!leak.resource_fetch_performed);
        assert!(!leak.dns_leak_test_performed);
        assert!(!leak.ip_leak_test_performed);
        assert!(!leak.webrtc_leak_test_performed);
        assert!(!leak.automated_network_validation_performed);
        assert!(!leak.tor_socks_port_probed);
        assert!(!leak.tor_control_port_queried);
        assert!(!leak.cef_proxy_apply_performed);
        assert!(!leak.external_browsing_unlocked_by_default);
        assert!(!leak.direct_clearnet_fallback_allowed);
        assert!(!leak.proxy_bypass_allowed);
        assert!(leak.dns_leak_warning_present);
        assert!(leak.proxy_failure_warning_present);
        assert!(leak.webrtc_warning_present);
        assert_eq!(
            leak.private_alpha_network_leak_manual_validation_state,
            "private_alpha_network_leak_manual_validation_scaffold_only"
        );
        assert_eq!(
            leak.next_step_recommendation,
            "manual_validation_review_required"
        );
    }

    #[test]
    fn leak_validation_blocks_in_test_build() {
        let _env = ClearedTorRuntimeTestEnv::new();
        let request = PrivateAlphaNetworkLeakManualValidationRequest {
            explicit_opt_in: true,
            manual_validation_acknowledged: true,
            smoke_test_result: blocked_smoke_test(),
        };
        let result = attempt_private_alpha_network_leak_manual_validation(&request);
        assert!(result.checklist_blocked);
        assert!(!result.manual_validation_performed);
        assert!(!result.network_request_performed);
        assert!(!result.dns_leak_test_performed);
        assert_eq!(
            result.blocked_reason,
            "leak_validation_disabled_in_test_build"
        );
    }
}
