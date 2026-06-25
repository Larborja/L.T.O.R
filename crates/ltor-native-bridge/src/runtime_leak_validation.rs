//! Manual/runtime leak validation scaffold — CI-safe planning and static checks only.
//!
//! Documents how developers will validate privacy behavior once local CEF and Tor are
//! installed. Does not claim anonymity, leak-free operation, or complete protection.

use serde::{Deserialize, Serialize};

use crate::{
    wire_local_tor_readiness, CefDownloadGateAdapter, CefNavigationGateAdapter,
    CefPermissionGateAdapter, CefProtocolGateAdapter, CefTorProxyAdapter,
    FingerprintRuntimePreferencesAdapter, NativeBridgeError, NativeNewIdentitySummary,
    NativePolicySummary, RuntimeIntegrationSummary, StorageIsolationAdapter,
};

pub const DEFAULT_RUNTIME_LEAK_VALIDATION_RELATIVE_PATH: &str =
    "apps/desktop/native/generated/runtime_leak_validation_summary.json";

/// Prohibited claim phrases scanned in generated reports (not in negated context).
pub const PROHIBITED_CLAIM_PHRASES: &[&str] = &[
    "untraceable",
    "guaranteed anonymous",
    "leak-free",
    "fingerprint-proof",
    "complete fingerprint protection",
];

/// Validation category for runtime leak checks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LeakValidationCategory {
    TorReadinessProxy,
    DnsHostResolver,
    ClearnetFallback,
    WebrtcLocalIp,
    ExternalNavigationGate,
    DownloadGateMetadata,
    PermissionGate,
    ExternalProtocolGate,
    StorageProfileCache,
    CookiesLocalStorageSession,
    FingerprintPreferences,
    NewIdentityCleanup,
    RuntimeIntegrationConsistency,
}

impl LeakValidationCategory {
    pub const ALL: [Self; 13] = [
        Self::TorReadinessProxy,
        Self::DnsHostResolver,
        Self::ClearnetFallback,
        Self::WebrtcLocalIp,
        Self::ExternalNavigationGate,
        Self::DownloadGateMetadata,
        Self::PermissionGate,
        Self::ExternalProtocolGate,
        Self::StorageProfileCache,
        Self::CookiesLocalStorageSession,
        Self::FingerprintPreferences,
        Self::NewIdentityCleanup,
        Self::RuntimeIntegrationConsistency,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Self::TorReadinessProxy => "tor_readiness_proxy",
            Self::DnsHostResolver => "dns_host_resolver",
            Self::ClearnetFallback => "clearnet_fallback",
            Self::WebrtcLocalIp => "webrtc_local_ip",
            Self::ExternalNavigationGate => "external_navigation_gate",
            Self::DownloadGateMetadata => "download_gate_metadata",
            Self::PermissionGate => "permission_gate",
            Self::ExternalProtocolGate => "external_protocol_gate",
            Self::StorageProfileCache => "storage_profile_cache",
            Self::CookiesLocalStorageSession => "cookies_local_storage_session",
            Self::FingerprintPreferences => "fingerprint_preferences",
            Self::NewIdentityCleanup => "new_identity_cleanup",
            Self::RuntimeIntegrationConsistency => "runtime_integration_consistency",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::TorReadinessProxy => "Tor readiness and proxy state",
            Self::DnsHostResolver => "DNS / host resolver behavior",
            Self::ClearnetFallback => "Clearnet fallback prevention",
            Self::WebrtcLocalIp => "WebRTC local IP exposure",
            Self::ExternalNavigationGate => "External navigation gate",
            Self::DownloadGateMetadata => "Download gate and metadata",
            Self::PermissionGate => "Permission gate",
            Self::ExternalProtocolGate => "External protocol gate",
            Self::StorageProfileCache => "Storage profile/cache cleanup",
            Self::CookiesLocalStorageSession => "Cookies/localStorage/session state",
            Self::FingerprintPreferences => "Fingerprint preference summary",
            Self::NewIdentityCleanup => "New Identity cleanup behavior",
            Self::RuntimeIntegrationConsistency => "Runtime integration consistency",
        }
    }
}

/// How a leak check is exercised.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LeakCheckType {
    CiStatic,
    ManualRuntime,
    FutureAutomated,
}

impl LeakCheckType {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::CiStatic => "ci_static",
            Self::ManualRuntime => "manual_runtime",
            Self::FutureAutomated => "future_automated",
        }
    }
}

/// Current coverage status for a leak validation item.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LeakValidationStatus {
    CoveredByPolicy,
    ManualRequired,
    NotYetTested,
    BlockedByDefault,
    Planned,
}

impl LeakValidationStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::CoveredByPolicy => "covered_by_policy",
            Self::ManualRequired => "manual_required",
            Self::NotYetTested => "not_yet_tested",
            Self::BlockedByDefault => "blocked_by_default",
            Self::Planned => "planned",
        }
    }
}

/// One leak validation checklist entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LeakValidationCheck {
    pub category: String,
    pub category_label: String,
    pub check_type: String,
    pub current_status: String,
    pub live_network_required: bool,
    pub cef_required: bool,
    pub tor_required: bool,
    pub limitation_note: String,
}

/// Aggregate summary for JSON bridges and CI-safe reports.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RuntimeLeakValidationSummary {
    pub anonymity_guaranteed: bool,
    pub leak_free_claimed: bool,
    pub complete_protection_claimed: bool,
    pub secure_deletion_claimed: bool,
    pub ci_static_check_count: usize,
    pub manual_runtime_check_count: usize,
    pub future_automated_check_count: usize,
    pub checks: Vec<LeakValidationCheck>,
}

impl RuntimeLeakValidationSummary {
    pub fn avoids_unsafe_claims(&self) -> bool {
        !self.anonymity_guaranteed
            && !self.leak_free_claimed
            && !self.complete_protection_claimed
            && !self.secure_deletion_claimed
    }

    pub fn ci_static_checks(&self) -> Vec<&LeakValidationCheck> {
        self.checks
            .iter()
            .filter(|check| check.check_type == LeakCheckType::CiStatic.as_str())
            .collect()
    }

    pub fn all_ci_static_avoid_live_network(&self) -> bool {
        self.ci_static_checks()
            .iter()
            .all(|check| !check.live_network_required)
    }
}

/// Builds leak validation summaries from existing runtime scaffolds.
pub struct RuntimeLeakValidationAdapter;

impl RuntimeLeakValidationAdapter {
    pub fn default_placeholder_summary() -> Result<RuntimeLeakValidationSummary, NativeBridgeError>
    {
        let policy = NativePolicySummary::load_from_default_policy()?;
        let integration = RuntimeIntegrationSummary::default_placeholder_summary()?;
        let proxy = CefTorProxyAdapter::default_placeholder_summary()?;
        let fingerprint = FingerprintRuntimePreferencesAdapter::default_placeholder_summary()?;
        let storage = StorageIsolationAdapter::default_placeholder_summary()?;
        let new_identity = NativeNewIdentitySummary::default_placeholder_summary()?;
        let _navigation = CefNavigationGateAdapter::from_wired_local_readiness()?;
        let _download = CefDownloadGateAdapter::from_wired_local_readiness()?;
        let _permission = CefPermissionGateAdapter::from_wired_local_readiness()?;
        let _protocol = CefProtocolGateAdapter::from_wired_local_readiness()?;
        let (_readiness, _tor_status) = wire_local_tor_readiness()?;

        Ok(Self::build_summary(
            &policy,
            &integration,
            &proxy,
            &fingerprint,
            &storage,
            &new_identity,
        ))
    }

    pub fn build_summary(
        policy: &NativePolicySummary,
        integration: &RuntimeIntegrationSummary,
        proxy: &crate::CefTorProxySummary,
        fingerprint: &crate::FingerprintRuntimePreferencesSummary,
        storage: &crate::StorageIsolationSummary,
        new_identity: &NativeNewIdentitySummary,
    ) -> RuntimeLeakValidationSummary {
        let checks = vec![
            check(
                LeakValidationCategory::TorReadinessProxy,
                LeakCheckType::CiStatic,
                LeakValidationStatus::Planned,
                false,
                false,
                false,
                format!(
                    "Tor SOCKS proxy planned (mode: {}); runtime routing not enforced yet",
                    proxy.proxy_mode
                ),
            ),
            check(
                LeakValidationCategory::DnsHostResolver,
                LeakCheckType::ManualRuntime,
                LeakValidationStatus::ManualRequired,
                true,
                true,
                true,
                "Confirm Chromium does not use system DNS resolver when CEF is linked locally",
            ),
            check(
                LeakValidationCategory::ClearnetFallback,
                LeakCheckType::CiStatic,
                if policy.clearnet_fallback_allowed {
                    LeakValidationStatus::NotYetTested
                } else {
                    LeakValidationStatus::BlockedByDefault
                },
                false,
                false,
                false,
                format!(
                    "clearnet_fallback_allowed: {}; proxy clearnet fallback: {}",
                    policy.clearnet_fallback_allowed, proxy.clearnet_fallback_allowed
                ),
            ),
            check(
                LeakValidationCategory::WebrtcLocalIp,
                LeakCheckType::CiStatic,
                LeakValidationStatus::BlockedByDefault,
                false,
                false,
                false,
                format!(
                    "webrtc_policy: {}; app webrtc_enabled: {}",
                    fingerprint.webrtc_policy, policy.webrtc_enabled
                ),
            ),
            check(
                LeakValidationCategory::ExternalNavigationGate,
                LeakCheckType::CiStatic,
                LeakValidationStatus::BlockedByDefault,
                false,
                false,
                false,
                format!(
                    "sample navigation: {} ({})",
                    integration.cef_navigation_sample_decision,
                    integration.cef_navigation_sample_reason
                ),
            ),
            check(
                LeakValidationCategory::DownloadGateMetadata,
                LeakCheckType::CiStatic,
                LeakValidationStatus::Planned,
                false,
                false,
                false,
                format!(
                    "download gate sample: {}; metadata policy: {}",
                    integration.cef_download_sample_decision,
                    storage.download_metadata_policy
                ),
            ),
            check(
                LeakValidationCategory::PermissionGate,
                LeakCheckType::CiStatic,
                LeakValidationStatus::BlockedByDefault,
                false,
                false,
                false,
                format!(
                    "permission sample: {} ({})",
                    integration.cef_permission_sample_decision,
                    integration.cef_permission_sample_reason
                ),
            ),
            check(
                LeakValidationCategory::ExternalProtocolGate,
                LeakCheckType::CiStatic,
                LeakValidationStatus::BlockedByDefault,
                false,
                false,
                false,
                format!(
                    "protocol sample: {} ({})",
                    integration.cef_protocol_sample_decision,
                    integration.cef_protocol_sample_reason
                ),
            ),
            check(
                LeakValidationCategory::StorageProfileCache,
                LeakCheckType::CiStatic,
                LeakValidationStatus::Planned,
                false,
                false,
                false,
                format!(
                    "storage_mode: {}; secure_deletion_claimed: {}",
                    storage.storage_mode, storage.secure_deletion_claimed
                ),
            ),
            check(
                LeakValidationCategory::CookiesLocalStorageSession,
                LeakCheckType::ManualRuntime,
                LeakValidationStatus::ManualRequired,
                false,
                true,
                true,
                "Inspect ephemeral profile for cookies/localStorage after session close and New Identity",
            ),
            check(
                LeakValidationCategory::FingerprintPreferences,
                LeakCheckType::CiStatic,
                LeakValidationStatus::CoveredByPolicy,
                false,
                false,
                false,
                format!(
                    "fingerprint_mode: {}; complete_protection_claimed: {}",
                    fingerprint.fingerprint_mode, fingerprint.complete_protection_claimed
                ),
            ),
            check(
                LeakValidationCategory::NewIdentityCleanup,
                LeakCheckType::CiStatic,
                LeakValidationStatus::Planned,
                false,
                false,
                false,
                format!(
                    "requires_storage_wipe: {}; cleanup available: {}",
                    new_identity.requires_storage_wipe,
                    storage.new_identity_cleanup_available
                ),
            ),
            check(
                LeakValidationCategory::RuntimeIntegrationConsistency,
                LeakCheckType::CiStatic,
                LeakValidationStatus::CoveredByPolicy,
                false,
                false,
                false,
                format!(
                    "browsing_locked: {}; can_browse: {}; no_guaranteed_anonymity_claim: {}",
                    integration.browsing_locked,
                    integration.can_browse,
                    integration.no_guaranteed_anonymity_claim
                ),
            ),
            check(
                LeakValidationCategory::TorReadinessProxy,
                LeakCheckType::FutureAutomated,
                LeakValidationStatus::Planned,
                true,
                true,
                true,
                "Future automated proxy routing verification behind explicit opt-in flag (not implemented)",
            ),
        ];

        let ci_static_check_count = checks
            .iter()
            .filter(|item| item.check_type == LeakCheckType::CiStatic.as_str())
            .count();
        let manual_runtime_check_count = checks
            .iter()
            .filter(|item| item.check_type == LeakCheckType::ManualRuntime.as_str())
            .count();
        let future_automated_check_count = checks
            .iter()
            .filter(|item| item.check_type == LeakCheckType::FutureAutomated.as_str())
            .count();

        RuntimeLeakValidationSummary {
            anonymity_guaranteed: false,
            leak_free_claimed: false,
            complete_protection_claimed: fingerprint.complete_protection_claimed,
            secure_deletion_claimed: storage.secure_deletion_claimed,
            ci_static_check_count,
            manual_runtime_check_count,
            future_automated_check_count,
            checks,
        }
    }

    pub fn format_local_demo_report() -> Result<String, NativeBridgeError> {
        let summary = Self::default_placeholder_summary()?;
        Ok(Self::format_summary_report(&summary))
    }

    pub fn format_summary_report(summary: &RuntimeLeakValidationSummary) -> String {
        let mut output = String::new();
        output.push_str("L.T.O.R runtime leak validation report\n");
        output.push_str("Experimental prototype — does not guarantee anonymity.\n");
        output.push_str(
            "Leak validation plan documents manual runtime checks; it does not prove absence of network leaks.\n\n",
        );

        output.push_str("== Claim boundaries ==\n");
        output.push_str(&format!(
            "  anonymity_guaranteed: {}\n",
            summary.anonymity_guaranteed
        ));
        output.push_str(&format!(
            "  leak_free_claimed: {}\n",
            summary.leak_free_claimed
        ));
        output.push_str(&format!(
            "  complete_protection_claimed: {}\n",
            summary.complete_protection_claimed
        ));
        output.push_str(&format!(
            "  secure_deletion_claimed: {}\n\n",
            summary.secure_deletion_claimed
        ));

        output.push_str("== Check inventory ==\n");
        output.push_str(&format!(
            "  ci_static_check_count: {}\n",
            summary.ci_static_check_count
        ));
        output.push_str(&format!(
            "  manual_runtime_check_count: {}\n",
            summary.manual_runtime_check_count
        ));
        output.push_str(&format!(
            "  future_automated_check_count: {}\n\n",
            summary.future_automated_check_count
        ));

        output.push_str("== Validation checklist ==\n");
        for item in &summary.checks {
            output.push_str(&format!("  - category: {}\n", item.category));
            output.push_str(&format!("    label: {}\n", item.category_label));
            output.push_str(&format!("    check_type: {}\n", item.check_type));
            output.push_str(&format!("    current_status: {}\n", item.current_status));
            output.push_str(&format!(
                "    live_network_required: {}\n",
                item.live_network_required
            ));
            output.push_str(&format!("    cef_required: {}\n", item.cef_required));
            output.push_str(&format!("    tor_required: {}\n", item.tor_required));
            output.push_str(&format!("    limitation_note: {}\n", item.limitation_note));
        }

        output.push_str("\nPrivacy note: manual runtime checks require local CEF SDK and Tor.\n");
        output.push_str("These checks reduce risk visibility but do not prove anonymity.\n");
        output
    }

    pub fn format_manual_runtime_plan() -> Result<String, NativeBridgeError> {
        let mut output = String::new();
        output.push_str("L.T.O.R manual runtime leak validation plan\n");
        output.push_str("Requires local CEF SDK and Tor — not run in normal CI.\n");
        output.push_str("Does not prove anonymity or absence of network leaks.\n\n");

        let steps = [
            "Confirm CEF/Chromium uses the configured Tor SOCKS endpoint (see cef_proxy_mode).",
            "Confirm DNS does not use the system resolver (manual packet or resolver inspection).",
            "Confirm no clearnet fallback when Tor is unavailable (proxy and navigation gates).",
            "Confirm WebRTC is disabled or restricted (fingerprint webrtc_policy).",
            "Confirm external navigation to clearnet URLs stays gated until Tor readiness.",
            "Confirm downloads defer or block until ready; metadata is not persisted across New Identity.",
            "Confirm sensitive permissions (geolocation, camera, notifications) remain blocked by default.",
            "Confirm external protocols (mailto:, magnet:, etc.) are blocked at the protocol gate.",
            "Confirm ephemeral profile/cache paths are used and best-effort cleanup runs on New Identity.",
            "Confirm cookies/localStorage/session state do not survive New Identity (best-effort only).",
            "Confirm fingerprint preference summary matches selected security level.",
            "Compare runtime integration report fields with live CEF behavior.",
        ];

        output.push_str("== Manual steps ==\n");
        for (index, step) in steps.iter().enumerate() {
            output.push_str(&format!("  {}. {}\n", index + 1, step));
        }

        output.push_str("\nLimitation: best-effort cleanup is not secure deletion.\n");
        output.push_str(
            "Limitation: fingerprint scaffold reduces surface but is not complete protection.\n",
        );
        Ok(output)
    }

    pub fn run_static_validations(
        summary: &RuntimeLeakValidationSummary,
    ) -> Result<(), NativeBridgeError> {
        if summary.anonymity_guaranteed {
            return Err(NativeBridgeError::unsafe_summary_value(
                "anonymity_guaranteed",
                "must remain false",
            ));
        }

        if summary.leak_free_claimed {
            return Err(NativeBridgeError::unsafe_summary_value(
                "leak_free_claimed",
                "must remain false",
            ));
        }

        if summary.complete_protection_claimed {
            return Err(NativeBridgeError::unsafe_summary_value(
                "complete_protection_claimed",
                "must remain false",
            ));
        }

        if summary.secure_deletion_claimed {
            return Err(NativeBridgeError::unsafe_summary_value(
                "secure_deletion_claimed",
                "must remain false",
            ));
        }

        let categories: Vec<&str> = summary.checks.iter().map(|c| c.category.as_str()).collect();
        for category in LeakValidationCategory::ALL {
            if !categories.contains(&category.id()) {
                return Err(NativeBridgeError::session(format!(
                    "missing leak validation category: {}",
                    category.id()
                )));
            }
        }

        if !summary.all_ci_static_avoid_live_network() {
            return Err(NativeBridgeError::session(
                "CI-static leak checks must not require live network".to_string(),
            ));
        }

        let proxy = CefTorProxyAdapter::default_placeholder_summary()?;
        if proxy.clearnet_fallback_allowed {
            return Err(NativeBridgeError::unsafe_summary_value(
                "cef_proxy_clearnet_fallback_allowed",
                "must be false",
            ));
        }

        Ok(())
    }
}

fn check(
    category: LeakValidationCategory,
    check_type: LeakCheckType,
    status: LeakValidationStatus,
    live_network_required: bool,
    cef_required: bool,
    tor_required: bool,
    limitation_note: impl Into<String>,
) -> LeakValidationCheck {
    LeakValidationCheck {
        category: category.id().to_string(),
        category_label: category.label().to_string(),
        check_type: check_type.as_str().to_string(),
        current_status: status.as_str().to_string(),
        live_network_required,
        cef_required,
        tor_required,
        limitation_note: limitation_note.into(),
    }
}

/// Returns true when text avoids prohibited claim phrases outside negated contexts.
pub fn report_avoids_prohibited_claim_phrases(text: &str) -> bool {
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }

        let lower = trimmed.to_ascii_lowercase();
        if is_negated_claim_context(&lower) {
            continue;
        }

        for phrase in PROHIBITED_CLAIM_PHRASES {
            if lower.contains(phrase) {
                return false;
            }
        }

        if lower.contains("secure deletion")
            && !lower.contains("not secure deletion")
            && !lower.contains("does not claim secure deletion")
            && !lower.contains("must not claim secure deletion")
        {
            return false;
        }
    }

    true
}

fn is_negated_claim_context(lower_line: &str) -> bool {
    lower_line.contains("must not")
        || lower_line.contains("does not claim")
        || lower_line.contains("does not prove")
        || lower_line.contains("does not guarantee")
        || lower_line.contains("not claim")
        || lower_line.contains("not prove")
        || lower_line.contains("not complete protection")
        || lower_line.contains("prohibited")
        || lower_line.contains("forbidden")
        || lower_line.contains("avoid")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_validation_category_appears() {
        let summary = RuntimeLeakValidationAdapter::default_placeholder_summary()
            .expect("summary should build");
        for category in LeakValidationCategory::ALL {
            assert!(
                summary
                    .checks
                    .iter()
                    .any(|check| check.category == category.id()),
                "missing category {}",
                category.id()
            );
        }
    }

    #[test]
    fn ci_static_checks_avoid_live_network() {
        let summary = RuntimeLeakValidationAdapter::default_placeholder_summary()
            .expect("summary should build");
        assert!(summary.all_ci_static_avoid_live_network());
    }

    #[test]
    fn anonymity_guaranteed_is_false() {
        let summary = RuntimeLeakValidationAdapter::default_placeholder_summary()
            .expect("summary should build");
        assert!(!summary.anonymity_guaranteed);
        assert!(summary.avoids_unsafe_claims());
    }

    #[test]
    fn leak_free_claimed_is_false() {
        let summary = RuntimeLeakValidationAdapter::default_placeholder_summary()
            .expect("summary should build");
        assert!(!summary.leak_free_claimed);
    }

    #[test]
    fn complete_protection_and_secure_deletion_not_claimed() {
        let summary = RuntimeLeakValidationAdapter::default_placeholder_summary()
            .expect("summary should build");
        assert!(!summary.complete_protection_claimed);
        assert!(!summary.secure_deletion_claimed);
    }

    #[test]
    fn static_validations_pass_for_default_summary() {
        let summary = RuntimeLeakValidationAdapter::default_placeholder_summary()
            .expect("summary should build");
        RuntimeLeakValidationAdapter::run_static_validations(&summary)
            .expect("static validations should pass");
    }

    #[test]
    fn leak_validation_json_fields_are_stable() {
        let summary = RuntimeLeakValidationAdapter::default_placeholder_summary()
            .expect("summary should build");
        let json =
            serde_json::to_string(&summary).expect("summary should serialize to compact json");
        let parsed: RuntimeLeakValidationSummary =
            serde_json::from_str(&json).expect("summary json should round-trip");
        assert_eq!(parsed, summary);
    }

    #[test]
    fn report_avoids_unsafe_wording() {
        let report =
            RuntimeLeakValidationAdapter::format_local_demo_report().expect("report should build");
        assert!(report_avoids_prohibited_claim_phrases(&report));
        assert!(!report.to_ascii_lowercase().contains("untraceable"));
        assert!(!report.to_ascii_lowercase().contains("guaranteed anonymous"));
        assert!(!report.to_ascii_lowercase().contains("leak-free"));
        assert!(!report.to_ascii_lowercase().contains("fingerprint-proof"));
    }

    #[test]
    fn manual_plan_avoids_unsafe_wording() {
        let plan = RuntimeLeakValidationAdapter::format_manual_runtime_plan()
            .expect("manual plan should build");
        assert!(report_avoids_prohibited_claim_phrases(&plan));
        assert!(plan.contains("Does not prove anonymity"));
    }

    #[test]
    fn unsafe_wording_scanner_allows_negated_examples() {
        let text = "must not claim leak-free operation\nforbidden: untraceable\n";
        assert!(report_avoids_prohibited_claim_phrases(text));
    }
}
