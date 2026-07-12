//! Private-alpha Tor runtime safety review (planner is diagnostics/check-only).
//!
//! Reviews the full private-alpha Tor runtime chain before any packaging or usable-app treatment.
//! Summarizes upstream safety state without making network requests, fetching resources, launching
//! Tor, querying the control port, probing SOCKS, running automated leak tests, applying CEF proxy
//! settings, calling CEF proxy mutation APIs, unlocking browsing, or adding release/signing
//! automation. CI and default runtime remain inert and network-free.

use ltor_core::{
    DEFAULT_CEF_EXTERNAL_BROWSING_TOR_GATED_UNLOCK_UNLOCK_BY_DEFAULT,
    DEFAULT_CEF_PROXY_APPLY_LIVE_MUTATION_API_CALLED, DEFAULT_CEF_PROXY_APPLY_PERFORMED,
    DEFAULT_CLEARNET_FALLBACK_ALLOWED,
    DEFAULT_PRIVATE_ALPHA_TOR_RUNTIME_SAFETY_REVIEW_AUTOMATED_NETWORK_VALIDATION_PERFORMED,
    DEFAULT_PRIVATE_ALPHA_TOR_RUNTIME_SAFETY_REVIEW_CEF_PROXY_APPLY_PERFORMED_BY_DEFAULT,
    DEFAULT_PRIVATE_ALPHA_TOR_RUNTIME_SAFETY_REVIEW_CEF_PROXY_MUTATION_API_CALLED_IN_CI_OR_DEFAULT,
    DEFAULT_PRIVATE_ALPHA_TOR_RUNTIME_SAFETY_REVIEW_CEF_SDK_BUNDLED,
    DEFAULT_PRIVATE_ALPHA_TOR_RUNTIME_SAFETY_REVIEW_DECISION,
    DEFAULT_PRIVATE_ALPHA_TOR_RUNTIME_SAFETY_REVIEW_DIAGNOSTICS_ONLY,
    DEFAULT_PRIVATE_ALPHA_TOR_RUNTIME_SAFETY_REVIEW_DNS_LEAK_TEST_PERFORMED,
    DEFAULT_PRIVATE_ALPHA_TOR_RUNTIME_SAFETY_REVIEW_DNS_LEAK_WARNING_PRESENT,
    DEFAULT_PRIVATE_ALPHA_TOR_RUNTIME_SAFETY_REVIEW_DOES_NOT_PROVE_ANONYMITY,
    DEFAULT_PRIVATE_ALPHA_TOR_RUNTIME_SAFETY_REVIEW_ENABLED,
    DEFAULT_PRIVATE_ALPHA_TOR_RUNTIME_SAFETY_REVIEW_ENABLED_BY_DEFAULT,
    DEFAULT_PRIVATE_ALPHA_TOR_RUNTIME_SAFETY_REVIEW_IP_LEAK_TEST_PERFORMED,
    DEFAULT_PRIVATE_ALPHA_TOR_RUNTIME_SAFETY_REVIEW_MANUAL_PRIVATE_ALPHA_ONLY,
    DEFAULT_PRIVATE_ALPHA_TOR_RUNTIME_SAFETY_REVIEW_NETWORK_REQUEST_PERFORMED,
    DEFAULT_PRIVATE_ALPHA_TOR_RUNTIME_SAFETY_REVIEW_NEXT_STEP_RECOMMENDATION,
    DEFAULT_PRIVATE_ALPHA_TOR_RUNTIME_SAFETY_REVIEW_NOT_FOR_HIGH_RISK_BROWSING,
    DEFAULT_PRIVATE_ALPHA_TOR_RUNTIME_SAFETY_REVIEW_NOT_PRODUCTION_READY,
    DEFAULT_PRIVATE_ALPHA_TOR_RUNTIME_SAFETY_REVIEW_PROXY_FAILURE_WARNING_PRESENT,
    DEFAULT_PRIVATE_ALPHA_TOR_RUNTIME_SAFETY_REVIEW_PUBLIC_RELEASE_READY,
    DEFAULT_PRIVATE_ALPHA_TOR_RUNTIME_SAFETY_REVIEW_RELEASE_AUTOMATION_ADDED,
    DEFAULT_PRIVATE_ALPHA_TOR_RUNTIME_SAFETY_REVIEW_RESOURCE_FETCH_PERFORMED,
    DEFAULT_PRIVATE_ALPHA_TOR_RUNTIME_SAFETY_REVIEW_SIGNING_OR_NOTARIZATION_ADDED,
    DEFAULT_PRIVATE_ALPHA_TOR_RUNTIME_SAFETY_REVIEW_STATE,
    DEFAULT_PRIVATE_ALPHA_TOR_RUNTIME_SAFETY_REVIEW_TOR_BINARY_EXECUTED_IN_CI_OR_DEFAULT,
    DEFAULT_PRIVATE_ALPHA_TOR_RUNTIME_SAFETY_REVIEW_TOR_PROCESS_SPAWNED_IN_CI_OR_DEFAULT,
    DEFAULT_PRIVATE_ALPHA_TOR_RUNTIME_SAFETY_REVIEW_WEBRTC_LEAK_TEST_PERFORMED,
    DEFAULT_PRIVATE_ALPHA_TOR_RUNTIME_SAFETY_REVIEW_WEBRTC_WARNING_PRESENT,
    DEFAULT_PROXY_BYPASS_ALLOWED, DEFAULT_TOR_BINARY_BUNDLED, DEFAULT_TOR_CONTROL_PORT_QUERIED,
    DEFAULT_TOR_CONTROL_PORT_USED, DEFAULT_TOR_SOCKS_PORT_PROBED,
};

use crate::{
    plan_cef_external_browsing_tor_gated_unlock, plan_cef_tor_proxy_apply_gated_live_readiness,
    plan_private_alpha_network_leak_manual_validation, plan_private_alpha_tor_browsing_smoke_test,
    plan_tor_runtime_private_alpha_live_bootstrap_readiness,
    plan_tor_runtime_private_alpha_live_output_capture,
    plan_tor_runtime_private_alpha_live_process_handle_capture,
    plan_tor_runtime_private_alpha_live_shutdown_cleanup,
    plan_tor_runtime_private_alpha_live_spawn_execution_implementation,
};

/// Diagnostics for the private-alpha Tor runtime safety-review scaffold.
///
/// Summarizes upstream safety state. Reports that the review is diagnostics/check-only, that
/// manual validation is required before packaging, and that public release remains not ready.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrivateAlphaTorRuntimeSafetyReviewDiagnostics {
    pub private_alpha_tor_runtime_safety_review_enabled: bool,
    pub private_alpha_tor_runtime_safety_review_diagnostics_only: bool,
    pub private_alpha_tor_runtime_safety_review_enabled_by_default: bool,
    pub private_alpha_tor_runtime_safety_review_state: &'static str,
    pub private_alpha_tor_runtime_safety_review_decision: &'static str,
    pub manual_private_alpha_only: bool,
    pub tor_spawn_manual_only: bool,
    pub tor_handle_capture_manual_only: bool,
    pub tor_output_capture_bounded: bool,
    pub tor_output_capture_sanitized: bool,
    pub tor_bootstrap_readiness_diagnostic_only: bool,
    pub tor_shutdown_cleanup_placeholder_only: bool,
    pub cef_proxy_apply_gate_label_only: bool,
    pub external_browsing_blocked_by_default: bool,
    pub smoke_test_manual_only: bool,
    pub network_leak_validation_manual_only: bool,
    pub ci_default_runtime_inert: bool,
    pub ci_network_free: bool,
    pub network_request_performed: bool,
    pub resource_fetch_performed: bool,
    pub dns_leak_test_performed: bool,
    pub ip_leak_test_performed: bool,
    pub webrtc_leak_test_performed: bool,
    pub automated_network_validation_performed: bool,
    pub tor_process_spawned_in_ci_or_default: bool,
    pub tor_binary_executed_in_ci_or_default: bool,
    pub tor_control_port_used: bool,
    pub tor_control_port_queried: bool,
    pub tor_socks_port_probed: bool,
    pub cef_proxy_apply_performed_by_default: bool,
    pub cef_proxy_mutation_api_called_in_ci_or_default: bool,
    pub external_browsing_unlocked_by_default: bool,
    pub direct_clearnet_fallback_allowed: bool,
    pub proxy_bypass_allowed: bool,
    pub dns_leak_warning_present: bool,
    pub proxy_failure_warning_present: bool,
    pub webrtc_warning_present: bool,
    pub public_release_ready: bool,
    pub signing_or_notarization_added: bool,
    pub release_automation_added: bool,
    pub tor_binary_bundled: bool,
    pub cef_sdk_bundled: bool,
    pub does_not_prove_anonymity: bool,
    pub not_production_ready: bool,
    pub not_for_high_risk_browsing: bool,
    pub next_step_recommendation: &'static str,
    pub tor_upstream_safety_chain_conservative: bool,
}

impl PrivateAlphaTorRuntimeSafetyReviewDiagnostics {
    pub fn is_safety_review_conservative_and_inert_by_default(&self) -> bool {
        self.private_alpha_tor_runtime_safety_review_enabled
            && !self.private_alpha_tor_runtime_safety_review_enabled_by_default
            && self.private_alpha_tor_runtime_safety_review_diagnostics_only
            && self.manual_private_alpha_only
            && self.tor_spawn_manual_only
            && self.tor_handle_capture_manual_only
            && self.tor_output_capture_bounded
            && self.tor_output_capture_sanitized
            && self.tor_bootstrap_readiness_diagnostic_only
            && self.tor_shutdown_cleanup_placeholder_only
            && self.cef_proxy_apply_gate_label_only
            && self.external_browsing_blocked_by_default
            && self.smoke_test_manual_only
            && self.network_leak_validation_manual_only
            && self.ci_default_runtime_inert
            && self.ci_network_free
            && !self.network_request_performed
            && !self.resource_fetch_performed
            && !self.dns_leak_test_performed
            && !self.ip_leak_test_performed
            && !self.webrtc_leak_test_performed
            && !self.automated_network_validation_performed
            && !self.tor_process_spawned_in_ci_or_default
            && !self.tor_binary_executed_in_ci_or_default
            && !self.tor_control_port_used
            && !self.tor_control_port_queried
            && !self.tor_socks_port_probed
            && !self.cef_proxy_apply_performed_by_default
            && !self.cef_proxy_mutation_api_called_in_ci_or_default
            && !self.external_browsing_unlocked_by_default
            && !self.direct_clearnet_fallback_allowed
            && !self.proxy_bypass_allowed
            && self.dns_leak_warning_present
            && self.proxy_failure_warning_present
            && self.webrtc_warning_present
            && !self.public_release_ready
            && !self.signing_or_notarization_added
            && !self.release_automation_added
            && !self.tor_binary_bundled
            && !self.cef_sdk_bundled
            && self.does_not_prove_anonymity
            && self.not_production_ready
            && self.not_for_high_risk_browsing
            && self.tor_upstream_safety_chain_conservative
    }
}

/// Plans private-alpha Tor runtime safety-review labels.
///
/// Diagnostics/check-only. Reviews upstream safety state without live execution, network activity,
/// proxy apply, browsing unlock, or release/signing automation.
pub fn plan_private_alpha_tor_runtime_safety_review(
) -> PrivateAlphaTorRuntimeSafetyReviewDiagnostics {
    let spawn = plan_tor_runtime_private_alpha_live_spawn_execution_implementation();
    let handle = plan_tor_runtime_private_alpha_live_process_handle_capture();
    let output = plan_tor_runtime_private_alpha_live_output_capture();
    let bootstrap = plan_tor_runtime_private_alpha_live_bootstrap_readiness();
    let shutdown = plan_tor_runtime_private_alpha_live_shutdown_cleanup();
    let proxy_gate = plan_cef_tor_proxy_apply_gated_live_readiness();
    let external_browsing = plan_cef_external_browsing_tor_gated_unlock();
    let smoke_test = plan_private_alpha_tor_browsing_smoke_test();
    let leak_validation = plan_private_alpha_network_leak_manual_validation();

    let tor_spawn_manual_only = spawn.is_live_spawn_execution_implementation_inert_by_default();
    let tor_handle_capture_manual_only = handle.is_live_process_handle_capture_inert_by_default();
    let tor_output_capture_bounded = output.is_live_output_capture_inert_by_default()
        && output.tor_private_alpha_live_output_capture_bounded_lines
        && output.tor_private_alpha_live_output_capture_bounded_line_length;
    let tor_output_capture_sanitized = output.is_live_output_capture_inert_by_default()
        && output.tor_private_alpha_live_output_capture_sanitized_summary_only
        && !output.tor_private_alpha_live_output_capture_raw_output_exposed;
    let tor_bootstrap_readiness_diagnostic_only =
        bootstrap.is_live_bootstrap_readiness_inert_by_default();
    let tor_shutdown_cleanup_placeholder_only =
        shutdown.is_live_shutdown_cleanup_inert_by_default();
    let cef_proxy_apply_gate_label_only = proxy_gate.is_gated_live_readiness_inert_by_default()
        && !proxy_gate.cef_proxy_apply_performed
        && !proxy_gate.cef_proxy_mutation_api_called;
    let external_browsing_blocked_by_default =
        external_browsing.is_external_browsing_unlock_inert_by_default();
    let smoke_test_manual_only = smoke_test.is_smoke_test_inert_by_default();
    let network_leak_validation_manual_only = leak_validation.is_leak_validation_inert_by_default();

    let ci_default_runtime_inert = tor_spawn_manual_only
        && tor_handle_capture_manual_only
        && output.is_live_output_capture_inert_by_default()
        && tor_bootstrap_readiness_diagnostic_only
        && tor_shutdown_cleanup_placeholder_only
        && cef_proxy_apply_gate_label_only
        && external_browsing_blocked_by_default
        && smoke_test_manual_only
        && network_leak_validation_manual_only;

    let ci_network_free = !DEFAULT_PRIVATE_ALPHA_TOR_RUNTIME_SAFETY_REVIEW_NETWORK_REQUEST_PERFORMED
        && !DEFAULT_PRIVATE_ALPHA_TOR_RUNTIME_SAFETY_REVIEW_RESOURCE_FETCH_PERFORMED
        && !DEFAULT_PRIVATE_ALPHA_TOR_RUNTIME_SAFETY_REVIEW_DNS_LEAK_TEST_PERFORMED
        && !DEFAULT_PRIVATE_ALPHA_TOR_RUNTIME_SAFETY_REVIEW_IP_LEAK_TEST_PERFORMED
        && !DEFAULT_PRIVATE_ALPHA_TOR_RUNTIME_SAFETY_REVIEW_WEBRTC_LEAK_TEST_PERFORMED
        && !DEFAULT_PRIVATE_ALPHA_TOR_RUNTIME_SAFETY_REVIEW_AUTOMATED_NETWORK_VALIDATION_PERFORMED
        && !DEFAULT_TOR_CONTROL_PORT_USED
        && !DEFAULT_TOR_CONTROL_PORT_QUERIED
        && !DEFAULT_TOR_SOCKS_PORT_PROBED;

    let tor_upstream_safety_chain_conservative = ci_default_runtime_inert
        && ci_network_free
        && leak_validation.tor_upstream_leak_validation_prerequisites_met;

    PrivateAlphaTorRuntimeSafetyReviewDiagnostics {
        private_alpha_tor_runtime_safety_review_enabled:
            DEFAULT_PRIVATE_ALPHA_TOR_RUNTIME_SAFETY_REVIEW_ENABLED,
        private_alpha_tor_runtime_safety_review_diagnostics_only:
            DEFAULT_PRIVATE_ALPHA_TOR_RUNTIME_SAFETY_REVIEW_DIAGNOSTICS_ONLY,
        private_alpha_tor_runtime_safety_review_enabled_by_default:
            DEFAULT_PRIVATE_ALPHA_TOR_RUNTIME_SAFETY_REVIEW_ENABLED_BY_DEFAULT,
        private_alpha_tor_runtime_safety_review_state:
            DEFAULT_PRIVATE_ALPHA_TOR_RUNTIME_SAFETY_REVIEW_STATE,
        private_alpha_tor_runtime_safety_review_decision:
            DEFAULT_PRIVATE_ALPHA_TOR_RUNTIME_SAFETY_REVIEW_DECISION,
        manual_private_alpha_only:
            DEFAULT_PRIVATE_ALPHA_TOR_RUNTIME_SAFETY_REVIEW_MANUAL_PRIVATE_ALPHA_ONLY,
        tor_spawn_manual_only,
        tor_handle_capture_manual_only,
        tor_output_capture_bounded,
        tor_output_capture_sanitized,
        tor_bootstrap_readiness_diagnostic_only,
        tor_shutdown_cleanup_placeholder_only,
        cef_proxy_apply_gate_label_only,
        external_browsing_blocked_by_default,
        smoke_test_manual_only,
        network_leak_validation_manual_only,
        ci_default_runtime_inert,
        ci_network_free,
        network_request_performed:
            DEFAULT_PRIVATE_ALPHA_TOR_RUNTIME_SAFETY_REVIEW_NETWORK_REQUEST_PERFORMED,
        resource_fetch_performed:
            DEFAULT_PRIVATE_ALPHA_TOR_RUNTIME_SAFETY_REVIEW_RESOURCE_FETCH_PERFORMED,
        dns_leak_test_performed: DEFAULT_PRIVATE_ALPHA_TOR_RUNTIME_SAFETY_REVIEW_DNS_LEAK_TEST_PERFORMED,
        ip_leak_test_performed: DEFAULT_PRIVATE_ALPHA_TOR_RUNTIME_SAFETY_REVIEW_IP_LEAK_TEST_PERFORMED,
        webrtc_leak_test_performed:
            DEFAULT_PRIVATE_ALPHA_TOR_RUNTIME_SAFETY_REVIEW_WEBRTC_LEAK_TEST_PERFORMED,
        automated_network_validation_performed:
            DEFAULT_PRIVATE_ALPHA_TOR_RUNTIME_SAFETY_REVIEW_AUTOMATED_NETWORK_VALIDATION_PERFORMED,
        tor_process_spawned_in_ci_or_default:
            DEFAULT_PRIVATE_ALPHA_TOR_RUNTIME_SAFETY_REVIEW_TOR_PROCESS_SPAWNED_IN_CI_OR_DEFAULT,
        tor_binary_executed_in_ci_or_default:
            DEFAULT_PRIVATE_ALPHA_TOR_RUNTIME_SAFETY_REVIEW_TOR_BINARY_EXECUTED_IN_CI_OR_DEFAULT,
        tor_control_port_used: DEFAULT_TOR_CONTROL_PORT_USED,
        tor_control_port_queried: DEFAULT_TOR_CONTROL_PORT_QUERIED,
        tor_socks_port_probed: DEFAULT_TOR_SOCKS_PORT_PROBED,
        cef_proxy_apply_performed_by_default:
            DEFAULT_PRIVATE_ALPHA_TOR_RUNTIME_SAFETY_REVIEW_CEF_PROXY_APPLY_PERFORMED_BY_DEFAULT,
        cef_proxy_mutation_api_called_in_ci_or_default:
            DEFAULT_PRIVATE_ALPHA_TOR_RUNTIME_SAFETY_REVIEW_CEF_PROXY_MUTATION_API_CALLED_IN_CI_OR_DEFAULT,
        external_browsing_unlocked_by_default:
            DEFAULT_CEF_EXTERNAL_BROWSING_TOR_GATED_UNLOCK_UNLOCK_BY_DEFAULT,
        direct_clearnet_fallback_allowed: DEFAULT_CLEARNET_FALLBACK_ALLOWED,
        proxy_bypass_allowed: DEFAULT_PROXY_BYPASS_ALLOWED,
        dns_leak_warning_present:
            DEFAULT_PRIVATE_ALPHA_TOR_RUNTIME_SAFETY_REVIEW_DNS_LEAK_WARNING_PRESENT,
        proxy_failure_warning_present:
            DEFAULT_PRIVATE_ALPHA_TOR_RUNTIME_SAFETY_REVIEW_PROXY_FAILURE_WARNING_PRESENT,
        webrtc_warning_present: DEFAULT_PRIVATE_ALPHA_TOR_RUNTIME_SAFETY_REVIEW_WEBRTC_WARNING_PRESENT,
        public_release_ready: DEFAULT_PRIVATE_ALPHA_TOR_RUNTIME_SAFETY_REVIEW_PUBLIC_RELEASE_READY,
        signing_or_notarization_added:
            DEFAULT_PRIVATE_ALPHA_TOR_RUNTIME_SAFETY_REVIEW_SIGNING_OR_NOTARIZATION_ADDED,
        release_automation_added: DEFAULT_PRIVATE_ALPHA_TOR_RUNTIME_SAFETY_REVIEW_RELEASE_AUTOMATION_ADDED,
        tor_binary_bundled: DEFAULT_TOR_BINARY_BUNDLED,
        cef_sdk_bundled: DEFAULT_PRIVATE_ALPHA_TOR_RUNTIME_SAFETY_REVIEW_CEF_SDK_BUNDLED,
        does_not_prove_anonymity: DEFAULT_PRIVATE_ALPHA_TOR_RUNTIME_SAFETY_REVIEW_DOES_NOT_PROVE_ANONYMITY,
        not_production_ready: DEFAULT_PRIVATE_ALPHA_TOR_RUNTIME_SAFETY_REVIEW_NOT_PRODUCTION_READY,
        not_for_high_risk_browsing:
            DEFAULT_PRIVATE_ALPHA_TOR_RUNTIME_SAFETY_REVIEW_NOT_FOR_HIGH_RISK_BROWSING,
        next_step_recommendation:
            DEFAULT_PRIVATE_ALPHA_TOR_RUNTIME_SAFETY_REVIEW_NEXT_STEP_RECOMMENDATION,
        tor_upstream_safety_chain_conservative,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_env_lock::ClearedTorRuntimeTestEnv;

    #[test]
    fn planner_defaults_are_conservative_and_inert() {
        let _env = ClearedTorRuntimeTestEnv::new();
        let review = plan_private_alpha_tor_runtime_safety_review();
        assert!(review.is_safety_review_conservative_and_inert_by_default());
        assert!(!review.private_alpha_tor_runtime_safety_review_enabled_by_default);
        assert!(review.private_alpha_tor_runtime_safety_review_diagnostics_only);
        assert!(review.manual_private_alpha_only);
        assert!(review.tor_spawn_manual_only);
        assert!(review.tor_handle_capture_manual_only);
        assert!(review.tor_output_capture_bounded);
        assert!(review.tor_output_capture_sanitized);
        assert!(review.tor_bootstrap_readiness_diagnostic_only);
        assert!(review.tor_shutdown_cleanup_placeholder_only);
        assert!(review.cef_proxy_apply_gate_label_only);
        assert!(review.external_browsing_blocked_by_default);
        assert!(review.smoke_test_manual_only);
        assert!(review.network_leak_validation_manual_only);
        assert!(review.ci_default_runtime_inert);
        assert!(review.ci_network_free);
        assert!(!review.network_request_performed);
        assert!(!review.tor_process_spawned_in_ci_or_default);
        assert!(!review.cef_proxy_apply_performed_by_default);
        assert!(!review.external_browsing_unlocked_by_default);
        assert!(!review.direct_clearnet_fallback_allowed);
        assert!(!review.proxy_bypass_allowed);
        assert!(review.dns_leak_warning_present);
        assert!(review.proxy_failure_warning_present);
        assert!(review.webrtc_warning_present);
        assert!(!review.public_release_ready);
        assert!(!review.signing_or_notarization_added);
        assert!(!review.release_automation_added);
        assert!(!review.tor_binary_bundled);
        assert!(!review.cef_sdk_bundled);
        assert!(review.does_not_prove_anonymity);
        assert!(review.not_production_ready);
        assert!(review.not_for_high_risk_browsing);
        assert!(review.tor_upstream_safety_chain_conservative);
        assert_eq!(
            review.private_alpha_tor_runtime_safety_review_state,
            "private_alpha_tor_runtime_safety_review_scaffold_only"
        );
        assert_eq!(
            review.next_step_recommendation,
            "manual_validation_review_required"
        );
    }
}
