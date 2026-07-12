//! macOS private-alpha Tor-enabled package planning (planner is diagnostics/check-only).
//!
//! Documents packaging readiness for a private-alpha Tor-enabled macOS app after the Tor runtime
//! safety review. Summarizes upstream safety state without signing, notarization, GitHub release
//! automation, third-party binary downloads, network requests, Tor launch, CEF runtime launch,
//! proxy apply, or browsing unlock. CI and default runtime remain inert and network-free.

use ltor_core::{
    DEFAULT_CEF_EXTERNAL_BROWSING_TOR_GATED_UNLOCK_UNLOCK_BY_DEFAULT,
    DEFAULT_CLEARNET_FALLBACK_ALLOWED,
    DEFAULT_MACOS_PRIVATE_ALPHA_TOR_ENABLED_PACKAGE_CEF_PROXY_APPLY_PERFORMED_BY_DEFAULT,
    DEFAULT_MACOS_PRIVATE_ALPHA_TOR_ENABLED_PACKAGE_CEF_RUNTIME_LAUNCHED_IN_CI_OR_DEFAULT,
    DEFAULT_MACOS_PRIVATE_ALPHA_TOR_ENABLED_PACKAGE_DECISION,
    DEFAULT_MACOS_PRIVATE_ALPHA_TOR_ENABLED_PACKAGE_DIAGNOSTICS_ONLY,
    DEFAULT_MACOS_PRIVATE_ALPHA_TOR_ENABLED_PACKAGE_DOES_NOT_PROVE_ANONYMITY,
    DEFAULT_MACOS_PRIVATE_ALPHA_TOR_ENABLED_PACKAGE_ENABLED,
    DEFAULT_MACOS_PRIVATE_ALPHA_TOR_ENABLED_PACKAGE_ENABLED_BY_DEFAULT,
    DEFAULT_MACOS_PRIVATE_ALPHA_TOR_ENABLED_PACKAGE_GITHUB_RELEASE_AUTOMATION_ADDED,
    DEFAULT_MACOS_PRIVATE_ALPHA_TOR_ENABLED_PACKAGE_MANUAL_VALIDATION_REQUIRED,
    DEFAULT_MACOS_PRIVATE_ALPHA_TOR_ENABLED_PACKAGE_NETWORK_LEAK_MANUAL_VALIDATION_REQUIRED,
    DEFAULT_MACOS_PRIVATE_ALPHA_TOR_ENABLED_PACKAGE_NETWORK_REQUEST_PERFORMED,
    DEFAULT_MACOS_PRIVATE_ALPHA_TOR_ENABLED_PACKAGE_NEXT_STEP_RECOMMENDATION,
    DEFAULT_MACOS_PRIVATE_ALPHA_TOR_ENABLED_PACKAGE_NOTARIZATION_ADDED,
    DEFAULT_MACOS_PRIVATE_ALPHA_TOR_ENABLED_PACKAGE_NOT_FOR_HIGH_RISK_BROWSING,
    DEFAULT_MACOS_PRIVATE_ALPHA_TOR_ENABLED_PACKAGE_NOT_PRODUCTION_READY,
    DEFAULT_MACOS_PRIVATE_ALPHA_TOR_ENABLED_PACKAGE_PRIVATE_ALPHA_PACKAGE_ONLY,
    DEFAULT_MACOS_PRIVATE_ALPHA_TOR_ENABLED_PACKAGE_PUBLIC_RELEASE_READY,
    DEFAULT_MACOS_PRIVATE_ALPHA_TOR_ENABLED_PACKAGE_RESOURCE_FETCH_PERFORMED,
    DEFAULT_MACOS_PRIVATE_ALPHA_TOR_ENABLED_PACKAGE_SAFETY_REVIEW_REQUIRED,
    DEFAULT_MACOS_PRIVATE_ALPHA_TOR_ENABLED_PACKAGE_SIGNING_ADDED,
    DEFAULT_MACOS_PRIVATE_ALPHA_TOR_ENABLED_PACKAGE_STATE,
    DEFAULT_MACOS_PRIVATE_ALPHA_TOR_ENABLED_PACKAGE_THIRD_PARTY_BINARY_DOWNLOAD_ADDED,
    DEFAULT_MACOS_PRIVATE_ALPHA_TOR_ENABLED_PACKAGE_TOR_BINARY_EXECUTED_IN_CI_OR_DEFAULT,
    DEFAULT_MACOS_PRIVATE_ALPHA_TOR_ENABLED_PACKAGE_TOR_PROCESS_SPAWNED_IN_CI_OR_DEFAULT,
    DEFAULT_PROXY_BYPASS_ALLOWED, DEFAULT_TOR_BINARY_BUNDLED,
};

use crate::plan_private_alpha_tor_runtime_safety_review;

/// Diagnostics for the macOS private-alpha Tor-enabled package planning scaffold.
///
/// Summarizes packaging readiness after the Tor runtime safety review. Reports that planning is
/// diagnostics/check-only, that manual validation remains required, and that public release remains
/// not ready.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MacosPrivateAlphaTorEnabledPackageDiagnostics {
    pub macos_private_alpha_tor_enabled_package_enabled: bool,
    pub macos_private_alpha_tor_enabled_package_diagnostics_only: bool,
    pub macos_private_alpha_tor_enabled_package_enabled_by_default: bool,
    pub macos_private_alpha_tor_enabled_package_state: &'static str,
    pub macos_private_alpha_tor_enabled_package_decision: &'static str,
    pub private_alpha_package_only: bool,
    pub public_release_ready: bool,
    pub manual_validation_required: bool,
    pub safety_review_required: bool,
    pub safety_review_green: bool,
    pub network_leak_manual_validation_required: bool,
    pub signing_added: bool,
    pub notarization_added: bool,
    pub github_release_automation_added: bool,
    pub tor_binary_bundled: bool,
    pub cef_sdk_bundled: bool,
    pub third_party_binary_download_added: bool,
    pub network_request_performed: bool,
    pub resource_fetch_performed: bool,
    pub tor_process_spawned_in_ci_or_default: bool,
    pub tor_binary_executed_in_ci_or_default: bool,
    pub cef_runtime_launched_in_ci_or_default: bool,
    pub cef_proxy_apply_performed_by_default: bool,
    pub external_browsing_unlocked_by_default: bool,
    pub direct_clearnet_fallback_allowed: bool,
    pub proxy_bypass_allowed: bool,
    pub ci_network_free: bool,
    pub ci_signing_free: bool,
    pub external_browsing_blocked_by_default: bool,
    pub cef_hardening_default_deny_preserved: bool,
    pub does_not_prove_anonymity: bool,
    pub not_production_ready: bool,
    pub not_for_high_risk_browsing: bool,
    pub next_step_recommendation: &'static str,
}

impl MacosPrivateAlphaTorEnabledPackageDiagnostics {
    pub fn is_macos_private_alpha_tor_enabled_package_conservative_and_inert_by_default(
        &self,
    ) -> bool {
        self.macos_private_alpha_tor_enabled_package_enabled
            && !self.macos_private_alpha_tor_enabled_package_enabled_by_default
            && self.macos_private_alpha_tor_enabled_package_diagnostics_only
            && self.private_alpha_package_only
            && !self.public_release_ready
            && self.manual_validation_required
            && self.safety_review_required
            && self.safety_review_green
            && self.network_leak_manual_validation_required
            && !self.signing_added
            && !self.notarization_added
            && !self.github_release_automation_added
            && !self.tor_binary_bundled
            && !self.cef_sdk_bundled
            && !self.third_party_binary_download_added
            && !self.network_request_performed
            && !self.resource_fetch_performed
            && !self.tor_process_spawned_in_ci_or_default
            && !self.tor_binary_executed_in_ci_or_default
            && !self.cef_runtime_launched_in_ci_or_default
            && !self.cef_proxy_apply_performed_by_default
            && !self.external_browsing_unlocked_by_default
            && !self.direct_clearnet_fallback_allowed
            && !self.proxy_bypass_allowed
            && self.ci_network_free
            && self.ci_signing_free
            && self.external_browsing_blocked_by_default
            && self.cef_hardening_default_deny_preserved
            && self.does_not_prove_anonymity
            && self.not_production_ready
            && self.not_for_high_risk_browsing
    }
}

/// Plans macOS private-alpha Tor-enabled package readiness labels.
///
/// Diagnostics/check-only. Summarizes upstream safety-review state without signing, notarization,
/// release automation, third-party binary downloads, network activity, Tor launch, CEF runtime
/// launch, proxy apply, or browsing unlock.
pub fn plan_macos_private_alpha_tor_enabled_package(
) -> MacosPrivateAlphaTorEnabledPackageDiagnostics {
    let safety_review = plan_private_alpha_tor_runtime_safety_review();

    let safety_review_green = safety_review.is_safety_review_conservative_and_inert_by_default();
    let ci_network_free = safety_review.ci_network_free
        && !DEFAULT_MACOS_PRIVATE_ALPHA_TOR_ENABLED_PACKAGE_NETWORK_REQUEST_PERFORMED
        && !DEFAULT_MACOS_PRIVATE_ALPHA_TOR_ENABLED_PACKAGE_RESOURCE_FETCH_PERFORMED;
    let ci_signing_free = !DEFAULT_MACOS_PRIVATE_ALPHA_TOR_ENABLED_PACKAGE_SIGNING_ADDED
        && !DEFAULT_MACOS_PRIVATE_ALPHA_TOR_ENABLED_PACKAGE_NOTARIZATION_ADDED
        && !DEFAULT_MACOS_PRIVATE_ALPHA_TOR_ENABLED_PACKAGE_GITHUB_RELEASE_AUTOMATION_ADDED;
    let external_browsing_blocked_by_default = safety_review.external_browsing_blocked_by_default
        && !DEFAULT_CEF_EXTERNAL_BROWSING_TOR_GATED_UNLOCK_UNLOCK_BY_DEFAULT;
    let cef_hardening_default_deny_preserved = safety_review.ci_default_runtime_inert
        && safety_review.cef_proxy_apply_gate_label_only
        && external_browsing_blocked_by_default
        && !safety_review.direct_clearnet_fallback_allowed
        && !safety_review.proxy_bypass_allowed;

    let next_step_recommendation = if !safety_review_green {
        "blocked_missing_safety_review"
    } else if DEFAULT_MACOS_PRIVATE_ALPHA_TOR_ENABLED_PACKAGE_PUBLIC_RELEASE_READY {
        "blocked_public_release_not_ready"
    } else {
        DEFAULT_MACOS_PRIVATE_ALPHA_TOR_ENABLED_PACKAGE_NEXT_STEP_RECOMMENDATION
    };

    MacosPrivateAlphaTorEnabledPackageDiagnostics {
        macos_private_alpha_tor_enabled_package_enabled:
            DEFAULT_MACOS_PRIVATE_ALPHA_TOR_ENABLED_PACKAGE_ENABLED,
        macos_private_alpha_tor_enabled_package_diagnostics_only:
            DEFAULT_MACOS_PRIVATE_ALPHA_TOR_ENABLED_PACKAGE_DIAGNOSTICS_ONLY,
        macos_private_alpha_tor_enabled_package_enabled_by_default:
            DEFAULT_MACOS_PRIVATE_ALPHA_TOR_ENABLED_PACKAGE_ENABLED_BY_DEFAULT,
        macos_private_alpha_tor_enabled_package_state:
            DEFAULT_MACOS_PRIVATE_ALPHA_TOR_ENABLED_PACKAGE_STATE,
        macos_private_alpha_tor_enabled_package_decision:
            DEFAULT_MACOS_PRIVATE_ALPHA_TOR_ENABLED_PACKAGE_DECISION,
        private_alpha_package_only:
            DEFAULT_MACOS_PRIVATE_ALPHA_TOR_ENABLED_PACKAGE_PRIVATE_ALPHA_PACKAGE_ONLY,
        public_release_ready: DEFAULT_MACOS_PRIVATE_ALPHA_TOR_ENABLED_PACKAGE_PUBLIC_RELEASE_READY,
        manual_validation_required:
            DEFAULT_MACOS_PRIVATE_ALPHA_TOR_ENABLED_PACKAGE_MANUAL_VALIDATION_REQUIRED,
        safety_review_required:
            DEFAULT_MACOS_PRIVATE_ALPHA_TOR_ENABLED_PACKAGE_SAFETY_REVIEW_REQUIRED,
        safety_review_green,
        network_leak_manual_validation_required:
            DEFAULT_MACOS_PRIVATE_ALPHA_TOR_ENABLED_PACKAGE_NETWORK_LEAK_MANUAL_VALIDATION_REQUIRED,
        signing_added: DEFAULT_MACOS_PRIVATE_ALPHA_TOR_ENABLED_PACKAGE_SIGNING_ADDED,
        notarization_added: DEFAULT_MACOS_PRIVATE_ALPHA_TOR_ENABLED_PACKAGE_NOTARIZATION_ADDED,
        github_release_automation_added:
            DEFAULT_MACOS_PRIVATE_ALPHA_TOR_ENABLED_PACKAGE_GITHUB_RELEASE_AUTOMATION_ADDED,
        tor_binary_bundled: DEFAULT_TOR_BINARY_BUNDLED,
        cef_sdk_bundled: safety_review.cef_sdk_bundled,
        third_party_binary_download_added:
            DEFAULT_MACOS_PRIVATE_ALPHA_TOR_ENABLED_PACKAGE_THIRD_PARTY_BINARY_DOWNLOAD_ADDED,
        network_request_performed:
            DEFAULT_MACOS_PRIVATE_ALPHA_TOR_ENABLED_PACKAGE_NETWORK_REQUEST_PERFORMED,
        resource_fetch_performed:
            DEFAULT_MACOS_PRIVATE_ALPHA_TOR_ENABLED_PACKAGE_RESOURCE_FETCH_PERFORMED,
        tor_process_spawned_in_ci_or_default:
            DEFAULT_MACOS_PRIVATE_ALPHA_TOR_ENABLED_PACKAGE_TOR_PROCESS_SPAWNED_IN_CI_OR_DEFAULT,
        tor_binary_executed_in_ci_or_default:
            DEFAULT_MACOS_PRIVATE_ALPHA_TOR_ENABLED_PACKAGE_TOR_BINARY_EXECUTED_IN_CI_OR_DEFAULT,
        cef_runtime_launched_in_ci_or_default:
            DEFAULT_MACOS_PRIVATE_ALPHA_TOR_ENABLED_PACKAGE_CEF_RUNTIME_LAUNCHED_IN_CI_OR_DEFAULT,
        cef_proxy_apply_performed_by_default:
            DEFAULT_MACOS_PRIVATE_ALPHA_TOR_ENABLED_PACKAGE_CEF_PROXY_APPLY_PERFORMED_BY_DEFAULT,
        external_browsing_unlocked_by_default:
            DEFAULT_CEF_EXTERNAL_BROWSING_TOR_GATED_UNLOCK_UNLOCK_BY_DEFAULT,
        direct_clearnet_fallback_allowed: DEFAULT_CLEARNET_FALLBACK_ALLOWED,
        proxy_bypass_allowed: DEFAULT_PROXY_BYPASS_ALLOWED,
        ci_network_free,
        ci_signing_free,
        external_browsing_blocked_by_default,
        cef_hardening_default_deny_preserved,
        does_not_prove_anonymity:
            DEFAULT_MACOS_PRIVATE_ALPHA_TOR_ENABLED_PACKAGE_DOES_NOT_PROVE_ANONYMITY,
        not_production_ready: DEFAULT_MACOS_PRIVATE_ALPHA_TOR_ENABLED_PACKAGE_NOT_PRODUCTION_READY,
        not_for_high_risk_browsing:
            DEFAULT_MACOS_PRIVATE_ALPHA_TOR_ENABLED_PACKAGE_NOT_FOR_HIGH_RISK_BROWSING,
        next_step_recommendation,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_env_lock::ClearedTorRuntimeTestEnv;

    #[test]
    fn planner_defaults_are_conservative_and_inert() {
        let _env = ClearedTorRuntimeTestEnv::new();
        let package = plan_macos_private_alpha_tor_enabled_package();
        assert!(
            package.is_macos_private_alpha_tor_enabled_package_conservative_and_inert_by_default()
        );
        assert!(!package.macos_private_alpha_tor_enabled_package_enabled_by_default);
        assert!(package.macos_private_alpha_tor_enabled_package_diagnostics_only);
        assert!(package.private_alpha_package_only);
        assert!(package.manual_validation_required);
        assert!(package.safety_review_required);
        assert!(package.safety_review_green);
        assert!(package.network_leak_manual_validation_required);
        assert!(!package.signing_added);
        assert!(!package.notarization_added);
        assert!(!package.github_release_automation_added);
        assert!(!package.tor_binary_bundled);
        assert!(!package.cef_sdk_bundled);
        assert!(!package.third_party_binary_download_added);
        assert!(!package.network_request_performed);
        assert!(!package.tor_process_spawned_in_ci_or_default);
        assert!(!package.cef_runtime_launched_in_ci_or_default);
        assert!(!package.cef_proxy_apply_performed_by_default);
        assert!(!package.external_browsing_unlocked_by_default);
        assert!(!package.direct_clearnet_fallback_allowed);
        assert!(!package.proxy_bypass_allowed);
        assert!(package.ci_network_free);
        assert!(package.ci_signing_free);
        assert!(package.external_browsing_blocked_by_default);
        assert!(package.cef_hardening_default_deny_preserved);
        assert!(!package.public_release_ready);
        assert!(package.does_not_prove_anonymity);
        assert!(package.not_production_ready);
        assert!(package.not_for_high_risk_browsing);
        assert_eq!(
            package.macos_private_alpha_tor_enabled_package_state,
            "macos_private_alpha_tor_enabled_package_scaffold_only"
        );
        assert_eq!(
            package.next_step_recommendation,
            "manual_validation_review_required"
        );
    }
}
