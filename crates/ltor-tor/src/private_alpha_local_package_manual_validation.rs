//! Private-alpha local package manual validation (planner is diagnostics/check-only).
//!
//! Documents manual validation readiness for a local macOS private-alpha Tor-enabled package after
//! package planning exists. Summarizes upstream safety state without signing, notarization, GitHub
//! release automation, third-party binary downloads, network requests, Tor launch, CEF runtime
//! launch, proxy apply, or browsing unlock. CI and default runtime remain inert and network-free.

use ltor_core::{
    DEFAULT_CEF_EXTERNAL_BROWSING_TOR_GATED_UNLOCK_UNLOCK_BY_DEFAULT,
    DEFAULT_CLEARNET_FALLBACK_ALLOWED,
    DEFAULT_PRIVATE_ALPHA_LOCAL_PACKAGE_MANUAL_VALIDATION_CEF_PROXY_APPLY_PERFORMED_BY_DEFAULT,
    DEFAULT_PRIVATE_ALPHA_LOCAL_PACKAGE_MANUAL_VALIDATION_CEF_RUNTIME_LAUNCHED_IN_CI_OR_DEFAULT,
    DEFAULT_PRIVATE_ALPHA_LOCAL_PACKAGE_MANUAL_VALIDATION_DECISION,
    DEFAULT_PRIVATE_ALPHA_LOCAL_PACKAGE_MANUAL_VALIDATION_DIAGNOSTICS_ONLY,
    DEFAULT_PRIVATE_ALPHA_LOCAL_PACKAGE_MANUAL_VALIDATION_DOES_NOT_PROVE_ANONYMITY,
    DEFAULT_PRIVATE_ALPHA_LOCAL_PACKAGE_MANUAL_VALIDATION_ENABLED,
    DEFAULT_PRIVATE_ALPHA_LOCAL_PACKAGE_MANUAL_VALIDATION_ENABLED_BY_DEFAULT,
    DEFAULT_PRIVATE_ALPHA_LOCAL_PACKAGE_MANUAL_VALIDATION_GITHUB_RELEASE_AUTOMATION_ADDED,
    DEFAULT_PRIVATE_ALPHA_LOCAL_PACKAGE_MANUAL_VALIDATION_MACOS_PACKAGE_PLANNING_REQUIRED,
    DEFAULT_PRIVATE_ALPHA_LOCAL_PACKAGE_MANUAL_VALIDATION_MANUAL_PRIVATE_ALPHA_ONLY,
    DEFAULT_PRIVATE_ALPHA_LOCAL_PACKAGE_MANUAL_VALIDATION_MANUAL_VALIDATION_REQUIRED,
    DEFAULT_PRIVATE_ALPHA_LOCAL_PACKAGE_MANUAL_VALIDATION_NETWORK_LEAK_MANUAL_VALIDATION_REQUIRED,
    DEFAULT_PRIVATE_ALPHA_LOCAL_PACKAGE_MANUAL_VALIDATION_NETWORK_REQUEST_PERFORMED,
    DEFAULT_PRIVATE_ALPHA_LOCAL_PACKAGE_MANUAL_VALIDATION_NEXT_STEP_RECOMMENDATION,
    DEFAULT_PRIVATE_ALPHA_LOCAL_PACKAGE_MANUAL_VALIDATION_NOTARIZATION_ADDED,
    DEFAULT_PRIVATE_ALPHA_LOCAL_PACKAGE_MANUAL_VALIDATION_NOT_FOR_HIGH_RISK_BROWSING,
    DEFAULT_PRIVATE_ALPHA_LOCAL_PACKAGE_MANUAL_VALIDATION_NOT_PRODUCTION_READY,
    DEFAULT_PRIVATE_ALPHA_LOCAL_PACKAGE_MANUAL_VALIDATION_PUBLIC_RELEASE_READY,
    DEFAULT_PRIVATE_ALPHA_LOCAL_PACKAGE_MANUAL_VALIDATION_RESOURCE_FETCH_PERFORMED,
    DEFAULT_PRIVATE_ALPHA_LOCAL_PACKAGE_MANUAL_VALIDATION_SAFETY_REVIEW_REQUIRED,
    DEFAULT_PRIVATE_ALPHA_LOCAL_PACKAGE_MANUAL_VALIDATION_SIGNING_ADDED,
    DEFAULT_PRIVATE_ALPHA_LOCAL_PACKAGE_MANUAL_VALIDATION_STATE,
    DEFAULT_PRIVATE_ALPHA_LOCAL_PACKAGE_MANUAL_VALIDATION_THIRD_PARTY_BINARY_DOWNLOAD_ADDED,
    DEFAULT_PRIVATE_ALPHA_LOCAL_PACKAGE_MANUAL_VALIDATION_TOR_BINARY_EXECUTED_IN_CI_OR_DEFAULT,
    DEFAULT_PRIVATE_ALPHA_LOCAL_PACKAGE_MANUAL_VALIDATION_TOR_PROCESS_SPAWNED_IN_CI_OR_DEFAULT,
    DEFAULT_PROXY_BYPASS_ALLOWED, DEFAULT_TOR_BINARY_BUNDLED,
};

use crate::plan_macos_private_alpha_tor_enabled_package;

/// Diagnostics for the private-alpha local package manual-validation scaffold.
///
/// Summarizes manual validation readiness after macOS package planning. Reports that validation is
/// diagnostics/check-only, that manual validation remains required, and that public release remains
/// not ready.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrivateAlphaLocalPackageManualValidationDiagnostics {
    pub private_alpha_local_package_manual_validation_enabled: bool,
    pub private_alpha_local_package_manual_validation_diagnostics_only: bool,
    pub private_alpha_local_package_manual_validation_enabled_by_default: bool,
    pub private_alpha_local_package_manual_validation_state: &'static str,
    pub private_alpha_local_package_manual_validation_decision: &'static str,
    pub manual_private_alpha_only: bool,
    pub public_release_ready: bool,
    pub manual_validation_required: bool,
    pub macos_package_planning_required: bool,
    pub macos_package_planning_present: bool,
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

impl PrivateAlphaLocalPackageManualValidationDiagnostics {
    pub fn is_local_package_manual_validation_conservative_and_inert_by_default(&self) -> bool {
        self.private_alpha_local_package_manual_validation_enabled
            && !self.private_alpha_local_package_manual_validation_enabled_by_default
            && self.private_alpha_local_package_manual_validation_diagnostics_only
            && self.manual_private_alpha_only
            && !self.public_release_ready
            && self.manual_validation_required
            && self.macos_package_planning_required
            && self.macos_package_planning_present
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

/// Plans private-alpha local package manual-validation labels.
///
/// Diagnostics/check-only. Summarizes upstream macOS package planning state without signing,
/// notarization, release automation, third-party binary downloads, network activity, Tor launch,
/// CEF runtime launch, proxy apply, or browsing unlock.
pub fn plan_private_alpha_local_package_manual_validation(
) -> PrivateAlphaLocalPackageManualValidationDiagnostics {
    let package_planning = plan_macos_private_alpha_tor_enabled_package();

    let macos_package_planning_present = package_planning
        .is_macos_private_alpha_tor_enabled_package_conservative_and_inert_by_default();
    let safety_review_green = package_planning.safety_review_green;
    let ci_network_free = package_planning.ci_network_free
        && !DEFAULT_PRIVATE_ALPHA_LOCAL_PACKAGE_MANUAL_VALIDATION_NETWORK_REQUEST_PERFORMED
        && !DEFAULT_PRIVATE_ALPHA_LOCAL_PACKAGE_MANUAL_VALIDATION_RESOURCE_FETCH_PERFORMED;
    let ci_signing_free = !DEFAULT_PRIVATE_ALPHA_LOCAL_PACKAGE_MANUAL_VALIDATION_SIGNING_ADDED
        && !DEFAULT_PRIVATE_ALPHA_LOCAL_PACKAGE_MANUAL_VALIDATION_NOTARIZATION_ADDED
        && !DEFAULT_PRIVATE_ALPHA_LOCAL_PACKAGE_MANUAL_VALIDATION_GITHUB_RELEASE_AUTOMATION_ADDED;
    let external_browsing_blocked_by_default = package_planning
        .external_browsing_blocked_by_default
        && !DEFAULT_CEF_EXTERNAL_BROWSING_TOR_GATED_UNLOCK_UNLOCK_BY_DEFAULT;
    let cef_hardening_default_deny_preserved = package_planning
        .cef_hardening_default_deny_preserved
        && external_browsing_blocked_by_default
        && !package_planning.direct_clearnet_fallback_allowed
        && !package_planning.proxy_bypass_allowed;

    let next_step_recommendation = if !macos_package_planning_present {
        "blocked_missing_package_planning"
    } else if !safety_review_green {
        "blocked_missing_safety_review"
    } else if DEFAULT_PRIVATE_ALPHA_LOCAL_PACKAGE_MANUAL_VALIDATION_PUBLIC_RELEASE_READY {
        "blocked_public_release_not_ready"
    } else {
        DEFAULT_PRIVATE_ALPHA_LOCAL_PACKAGE_MANUAL_VALIDATION_NEXT_STEP_RECOMMENDATION
    };

    PrivateAlphaLocalPackageManualValidationDiagnostics {
        private_alpha_local_package_manual_validation_enabled:
            DEFAULT_PRIVATE_ALPHA_LOCAL_PACKAGE_MANUAL_VALIDATION_ENABLED,
        private_alpha_local_package_manual_validation_diagnostics_only:
            DEFAULT_PRIVATE_ALPHA_LOCAL_PACKAGE_MANUAL_VALIDATION_DIAGNOSTICS_ONLY,
        private_alpha_local_package_manual_validation_enabled_by_default:
            DEFAULT_PRIVATE_ALPHA_LOCAL_PACKAGE_MANUAL_VALIDATION_ENABLED_BY_DEFAULT,
        private_alpha_local_package_manual_validation_state:
            DEFAULT_PRIVATE_ALPHA_LOCAL_PACKAGE_MANUAL_VALIDATION_STATE,
        private_alpha_local_package_manual_validation_decision:
            DEFAULT_PRIVATE_ALPHA_LOCAL_PACKAGE_MANUAL_VALIDATION_DECISION,
        manual_private_alpha_only:
            DEFAULT_PRIVATE_ALPHA_LOCAL_PACKAGE_MANUAL_VALIDATION_MANUAL_PRIVATE_ALPHA_ONLY,
        public_release_ready:
            DEFAULT_PRIVATE_ALPHA_LOCAL_PACKAGE_MANUAL_VALIDATION_PUBLIC_RELEASE_READY,
        manual_validation_required:
            DEFAULT_PRIVATE_ALPHA_LOCAL_PACKAGE_MANUAL_VALIDATION_MANUAL_VALIDATION_REQUIRED,
        macos_package_planning_required:
            DEFAULT_PRIVATE_ALPHA_LOCAL_PACKAGE_MANUAL_VALIDATION_MACOS_PACKAGE_PLANNING_REQUIRED,
        macos_package_planning_present,
        safety_review_required:
            DEFAULT_PRIVATE_ALPHA_LOCAL_PACKAGE_MANUAL_VALIDATION_SAFETY_REVIEW_REQUIRED,
        safety_review_green,
        network_leak_manual_validation_required:
            DEFAULT_PRIVATE_ALPHA_LOCAL_PACKAGE_MANUAL_VALIDATION_NETWORK_LEAK_MANUAL_VALIDATION_REQUIRED,
        signing_added: DEFAULT_PRIVATE_ALPHA_LOCAL_PACKAGE_MANUAL_VALIDATION_SIGNING_ADDED,
        notarization_added: DEFAULT_PRIVATE_ALPHA_LOCAL_PACKAGE_MANUAL_VALIDATION_NOTARIZATION_ADDED,
        github_release_automation_added:
            DEFAULT_PRIVATE_ALPHA_LOCAL_PACKAGE_MANUAL_VALIDATION_GITHUB_RELEASE_AUTOMATION_ADDED,
        tor_binary_bundled: DEFAULT_TOR_BINARY_BUNDLED,
        cef_sdk_bundled: package_planning.cef_sdk_bundled,
        third_party_binary_download_added:
            DEFAULT_PRIVATE_ALPHA_LOCAL_PACKAGE_MANUAL_VALIDATION_THIRD_PARTY_BINARY_DOWNLOAD_ADDED,
        network_request_performed:
            DEFAULT_PRIVATE_ALPHA_LOCAL_PACKAGE_MANUAL_VALIDATION_NETWORK_REQUEST_PERFORMED,
        resource_fetch_performed:
            DEFAULT_PRIVATE_ALPHA_LOCAL_PACKAGE_MANUAL_VALIDATION_RESOURCE_FETCH_PERFORMED,
        tor_process_spawned_in_ci_or_default:
            DEFAULT_PRIVATE_ALPHA_LOCAL_PACKAGE_MANUAL_VALIDATION_TOR_PROCESS_SPAWNED_IN_CI_OR_DEFAULT,
        tor_binary_executed_in_ci_or_default:
            DEFAULT_PRIVATE_ALPHA_LOCAL_PACKAGE_MANUAL_VALIDATION_TOR_BINARY_EXECUTED_IN_CI_OR_DEFAULT,
        cef_runtime_launched_in_ci_or_default:
            DEFAULT_PRIVATE_ALPHA_LOCAL_PACKAGE_MANUAL_VALIDATION_CEF_RUNTIME_LAUNCHED_IN_CI_OR_DEFAULT,
        cef_proxy_apply_performed_by_default:
            DEFAULT_PRIVATE_ALPHA_LOCAL_PACKAGE_MANUAL_VALIDATION_CEF_PROXY_APPLY_PERFORMED_BY_DEFAULT,
        external_browsing_unlocked_by_default:
            DEFAULT_CEF_EXTERNAL_BROWSING_TOR_GATED_UNLOCK_UNLOCK_BY_DEFAULT,
        direct_clearnet_fallback_allowed: DEFAULT_CLEARNET_FALLBACK_ALLOWED,
        proxy_bypass_allowed: DEFAULT_PROXY_BYPASS_ALLOWED,
        ci_network_free,
        ci_signing_free,
        external_browsing_blocked_by_default,
        cef_hardening_default_deny_preserved,
        does_not_prove_anonymity:
            DEFAULT_PRIVATE_ALPHA_LOCAL_PACKAGE_MANUAL_VALIDATION_DOES_NOT_PROVE_ANONYMITY,
        not_production_ready:
            DEFAULT_PRIVATE_ALPHA_LOCAL_PACKAGE_MANUAL_VALIDATION_NOT_PRODUCTION_READY,
        not_for_high_risk_browsing:
            DEFAULT_PRIVATE_ALPHA_LOCAL_PACKAGE_MANUAL_VALIDATION_NOT_FOR_HIGH_RISK_BROWSING,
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
        let validation = plan_private_alpha_local_package_manual_validation();
        assert!(validation.is_local_package_manual_validation_conservative_and_inert_by_default());
        assert!(!validation.private_alpha_local_package_manual_validation_enabled_by_default);
        assert!(validation.private_alpha_local_package_manual_validation_diagnostics_only);
        assert!(validation.manual_private_alpha_only);
        assert!(validation.manual_validation_required);
        assert!(validation.macos_package_planning_required);
        assert!(validation.macos_package_planning_present);
        assert!(validation.safety_review_required);
        assert!(validation.safety_review_green);
        assert!(validation.network_leak_manual_validation_required);
        assert!(!validation.signing_added);
        assert!(!validation.notarization_added);
        assert!(!validation.github_release_automation_added);
        assert!(!validation.tor_binary_bundled);
        assert!(!validation.cef_sdk_bundled);
        assert!(!validation.third_party_binary_download_added);
        assert!(!validation.network_request_performed);
        assert!(!validation.tor_process_spawned_in_ci_or_default);
        assert!(!validation.cef_runtime_launched_in_ci_or_default);
        assert!(!validation.cef_proxy_apply_performed_by_default);
        assert!(!validation.external_browsing_unlocked_by_default);
        assert!(!validation.direct_clearnet_fallback_allowed);
        assert!(!validation.proxy_bypass_allowed);
        assert!(validation.ci_network_free);
        assert!(validation.ci_signing_free);
        assert!(validation.external_browsing_blocked_by_default);
        assert!(validation.cef_hardening_default_deny_preserved);
        assert!(!validation.public_release_ready);
        assert!(validation.does_not_prove_anonymity);
        assert!(validation.not_production_ready);
        assert!(validation.not_for_high_risk_browsing);
        assert_eq!(
            validation.private_alpha_local_package_manual_validation_state,
            "private_alpha_local_package_manual_validation_scaffold_only"
        );
        assert_eq!(
            validation.next_step_recommendation,
            "manual_validation_review_required"
        );
    }
}
