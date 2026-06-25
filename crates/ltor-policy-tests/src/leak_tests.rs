//! Privacy leak test fixtures for planned runtime leak validation.
//!
//! Models leak categories, expectations, and static policy checks without CEF,
//! Tor runtime, live network access, or packet capture. Normal CI exercises
//! simulated/static scenarios only. Runtime validation still requires future
//! CEF/Tor integration.

use ltor_fingerprint_policy::FingerprintPolicy;
use ltor_fingerprint_policy::FingerprintSurface;
use ltor_isolation_policy::IsolationPolicy;
use ltor_navigation_policy::{NavigationBlockReason, NavigationDecisionKind, NavigationRequest};
use ltor_network_policy::{NetworkPolicy, PolicyControlState};
use ltor_security_policy::SecurityPolicy;
use ltor_storage_policy::StorageCategory;

use crate::fixtures::{
    default_download_policy, default_navigation_policy, default_new_identity_plan,
    default_safe_app_config, tor_not_ready_navigation_context, tor_ready_navigation_context,
    FILE_ETC_PASSWD, HTTPS_EXAMPLE, MAGNET_EXAMPLE, MAILTO_TEST,
};
use crate::storage_wipe_verification::{
    NEW_IDENTITY_REQUIRED_CATEGORIES, RUNTIME_WIPE_REQUIRES_CEF_NOTE,
};
use crate::tor_connectivity::{CONNECTIVITY_PROBE_METHOD, ENABLE_ENV_VAR};

/// Short disclaimer for docs and plan output — avoids anonymity guarantees.
pub const LEAK_TEST_DISCLAIMER: &str = "Leak-test fixtures validate policy defaults and planned \
    runtime checks. They do not claim L.T.O.R currently prevents all leaks or provides full \
    anonymity. Runtime leak validation still requires future CEF/Tor integration.";

/// Wording that must not appear in user-facing leak-test strings.
pub const FORBIDDEN_LEAK_TEST_WORDING: &[&str] = &["untraceable", "guaranteed anonymous"];

/// Planned leak category for future runtime validation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LeakCategory {
    DirectClearnetNetwork,
    DnsOutsideTor,
    WebrtcLocalIpExposure,
    ExternalProtocolLaunch,
    PersistentStorageAfterWipe,
    CrossSiteStorageReuse,
    UniqueFingerprintSurface,
    TelemetryCrashReportEmission,
    DownloadMetadataPersistence,
    UnsafeFileUrlAccess,
}

impl LeakCategory {
    pub const ALL: [Self; 10] = [
        Self::DirectClearnetNetwork,
        Self::DnsOutsideTor,
        Self::WebrtcLocalIpExposure,
        Self::ExternalProtocolLaunch,
        Self::PersistentStorageAfterWipe,
        Self::CrossSiteStorageReuse,
        Self::UniqueFingerprintSurface,
        Self::TelemetryCrashReportEmission,
        Self::DownloadMetadataPersistence,
        Self::UnsafeFileUrlAccess,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Self::DirectClearnetNetwork => "direct_clearnet_network",
            Self::DnsOutsideTor => "dns_outside_tor",
            Self::WebrtcLocalIpExposure => "webrtc_local_ip_exposure",
            Self::ExternalProtocolLaunch => "external_protocol_launch",
            Self::PersistentStorageAfterWipe => "persistent_storage_after_wipe",
            Self::CrossSiteStorageReuse => "cross_site_storage_reuse",
            Self::UniqueFingerprintSurface => "unique_fingerprint_surface",
            Self::TelemetryCrashReportEmission => "telemetry_crash_report_emission",
            Self::DownloadMetadataPersistence => "download_metadata_persistence",
            Self::UnsafeFileUrlAccess => "unsafe_file_url_access",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::DirectClearnetNetwork => "Direct clearnet network attempt",
            Self::DnsOutsideTor => "DNS resolution outside Tor",
            Self::WebrtcLocalIpExposure => "WebRTC local IP exposure",
            Self::ExternalProtocolLaunch => "External protocol launch",
            Self::PersistentStorageAfterWipe => "Persistent storage after wipe",
            Self::CrossSiteStorageReuse => "Cross-site cookie/storage reuse",
            Self::UniqueFingerprintSurface => "Unique fingerprint surface exposure",
            Self::TelemetryCrashReportEmission => "Telemetry/crash-report emission",
            Self::DownloadMetadataPersistence => "Download metadata persistence",
            Self::UnsafeFileUrlAccess => "Unsafe file URL access",
        }
    }
}

/// Expected outcome for a leak category under default policy or planned validation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LeakExpectation {
    /// Navigation or action gate should block the attempt.
    Block,
    /// Feature disabled by default policy (e.g. WebRTC, telemetry).
    DisabledByPolicy,
    /// Surface restricted or normalized by default policy.
    RestrictedByPolicy,
    /// Best-effort scoped wipe verification — not secure deletion.
    BestEffortScopedWipe,
    /// Static policy passes; runtime CEF/Tor wiring still required.
    DeferUntilRuntimeEnforcement,
    /// Manual or optional Tor connectivity validation only.
    ManualValidationOnly,
}

impl LeakExpectation {
    pub fn summary(self) -> &'static str {
        match self {
            Self::Block => "block",
            Self::DisabledByPolicy => "disabled by policy",
            Self::RestrictedByPolicy => "restricted by policy",
            Self::BestEffortScopedWipe => "best-effort scoped wipe verification",
            Self::DeferUntilRuntimeEnforcement => "defer until runtime enforcement",
            Self::ManualValidationOnly => "manual validation only",
        }
    }
}

/// Whether a scenario runs in normal CI or needs runtime/manual validation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LeakTestRuntimeRequirement {
    /// Simulated/static policy check — safe for normal CI.
    SimulatedStaticOnly,
    /// Requires CEF integration for real browser enforcement.
    RequiresCefIntegration,
    /// Requires Tor daemon or SOCKS proxy at runtime.
    RequiresTorRuntime,
    /// Optional Tor connectivity fixture (`LTOR_RUN_TOR_CONNECTIVITY_TESTS=1`).
    RequiresOptionalTorConnectivity,
    /// Human-driven validation outside automated CI.
    RequiresManualValidation,
}

impl LeakTestRuntimeRequirement {
    pub fn is_ci_safe(self) -> bool {
        matches!(self, Self::SimulatedStaticOnly)
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::SimulatedStaticOnly => "simulated/static (CI)",
            Self::RequiresCefIntegration => "requires CEF integration",
            Self::RequiresTorRuntime => "requires Tor runtime",
            Self::RequiresOptionalTorConnectivity => "optional Tor connectivity",
            Self::RequiresManualValidation => "manual validation",
        }
    }
}

/// Static vs runtime validation mode for documentation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LeakValidationMode {
    PolicyStaticTest,
    RuntimeValidation,
}

impl LeakValidationMode {
    pub fn label(self) -> &'static str {
        match self {
            Self::PolicyStaticTest => "policy/static test",
            Self::RuntimeValidation => "runtime validation",
        }
    }
}

/// One leak-test scenario in the default plan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LeakTestScenario {
    pub category: LeakCategory,
    pub description: &'static str,
    pub expectation: LeakExpectation,
    pub runtime_requirement: LeakTestRuntimeRequirement,
    pub validation_mode: LeakValidationMode,
    pub representative_fixture: Option<&'static str>,
    pub policy_sources: &'static [&'static str],
}

impl LeakTestScenario {
    pub fn id(&self) -> &'static str {
        self.category.id()
    }
}

/// Result of evaluating a scenario against static policy fixtures.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LeakTestDecision {
    /// Static policy check satisfied for CI.
    PassStaticPolicyCheck {
        category: LeakCategory,
        detail: String,
    },
    /// Scenario is runtime-only; skipped in normal CI.
    SkipRuntimeOnly {
        category: LeakCategory,
        requirement: LeakTestRuntimeRequirement,
    },
    /// Static check failed — policy does not match expectation.
    FailStaticPolicyCheck {
        category: LeakCategory,
        detail: String,
    },
}

/// Default leak-test plan covering all modeled categories.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LeakTestPlan {
    pub disclaimer: &'static str,
    pub scenarios: Vec<LeakTestScenario>,
}

impl LeakTestPlan {
    pub fn default_policy_plan() -> Self {
        Self {
            disclaimer: LEAK_TEST_DISCLAIMER,
            scenarios: default_leak_test_scenarios(),
        }
    }

    pub fn scenario_for(&self, category: LeakCategory) -> Option<&LeakTestScenario> {
        self.scenarios.iter().find(|s| s.category == category)
    }

    pub fn ci_safe_scenarios(&self) -> Vec<&LeakTestScenario> {
        self.scenarios
            .iter()
            .filter(|s| s.runtime_requirement.is_ci_safe())
            .collect()
    }

    pub fn runtime_only_scenarios(&self) -> Vec<&LeakTestScenario> {
        self.scenarios
            .iter()
            .filter(|s| !s.runtime_requirement.is_ci_safe())
            .collect()
    }

    pub fn categories(&self) -> Vec<LeakCategory> {
        self.scenarios.iter().map(|s| s.category).collect()
    }
}

/// Build the default set of leak-test scenarios.
pub fn default_leak_test_scenarios() -> Vec<LeakTestScenario> {
    vec![
        LeakTestScenario {
            category: LeakCategory::DirectClearnetNetwork,
            description: "Direct HTTP(S) or socket traffic must not bypass Tor SOCKS under default network policy.",
            expectation: LeakExpectation::DeferUntilRuntimeEnforcement,
            runtime_requirement: LeakTestRuntimeRequirement::SimulatedStaticOnly,
            validation_mode: LeakValidationMode::PolicyStaticTest,
            representative_fixture: Some(HTTPS_EXAMPLE),
            policy_sources: &["ltor-network-policy", "ltor-navigation-policy"],
        },
        LeakTestScenario {
            category: LeakCategory::DnsOutsideTor,
            description: "DNS prefetch and direct resolver use outside Tor must stay prevented when enforcement is active.",
            expectation: LeakExpectation::DeferUntilRuntimeEnforcement,
            runtime_requirement: LeakTestRuntimeRequirement::RequiresCefIntegration,
            validation_mode: LeakValidationMode::RuntimeValidation,
            representative_fixture: None,
            policy_sources: &["ltor-network-policy"],
        },
        LeakTestScenario {
            category: LeakCategory::WebrtcLocalIpExposure,
            description: "WebRTC peer APIs must remain disabled by default to reduce local IP exposure risk.",
            expectation: LeakExpectation::DisabledByPolicy,
            runtime_requirement: LeakTestRuntimeRequirement::SimulatedStaticOnly,
            validation_mode: LeakValidationMode::PolicyStaticTest,
            representative_fixture: None,
            policy_sources: &["ltor-fingerprint-policy", "ltor-network-policy"],
        },
        LeakTestScenario {
            category: LeakCategory::ExternalProtocolLaunch,
            description: "mailto:, magnet:, and other external handlers must not launch outside the browser shell.",
            expectation: LeakExpectation::Block,
            runtime_requirement: LeakTestRuntimeRequirement::SimulatedStaticOnly,
            validation_mode: LeakValidationMode::PolicyStaticTest,
            representative_fixture: Some(MAILTO_TEST),
            policy_sources: &["ltor-navigation-policy"],
        },
        LeakTestScenario {
            category: LeakCategory::PersistentStorageAfterWipe,
            description: "New Identity wipe plan must cover scoped storage categories; test harness performs best-effort cleanup only.",
            expectation: LeakExpectation::BestEffortScopedWipe,
            runtime_requirement: LeakTestRuntimeRequirement::SimulatedStaticOnly,
            validation_mode: LeakValidationMode::PolicyStaticTest,
            representative_fixture: None,
            policy_sources: &["ltor-storage-policy", "storage_wipe_verification"],
        },
        LeakTestScenario {
            category: LeakCategory::CrossSiteStorageReuse,
            description: "Cross-site cookies and third-party storage must stay partitioned under default isolation policy.",
            expectation: LeakExpectation::RestrictedByPolicy,
            runtime_requirement: LeakTestRuntimeRequirement::SimulatedStaticOnly,
            validation_mode: LeakValidationMode::PolicyStaticTest,
            representative_fixture: None,
            policy_sources: &["ltor-isolation-policy"],
        },
        LeakTestScenario {
            category: LeakCategory::UniqueFingerprintSurface,
            description: "High-entropy fingerprint surfaces must stay restricted or normalized by default.",
            expectation: LeakExpectation::RestrictedByPolicy,
            runtime_requirement: LeakTestRuntimeRequirement::SimulatedStaticOnly,
            validation_mode: LeakValidationMode::PolicyStaticTest,
            representative_fixture: None,
            policy_sources: &["ltor-fingerprint-policy"],
        },
        LeakTestScenario {
            category: LeakCategory::TelemetryCrashReportEmission,
            description: "Telemetry and crash-report pipelines must stay disabled by default.",
            expectation: LeakExpectation::DisabledByPolicy,
            runtime_requirement: LeakTestRuntimeRequirement::SimulatedStaticOnly,
            validation_mode: LeakValidationMode::PolicyStaticTest,
            representative_fixture: None,
            policy_sources: &["ltor-security-policy", "ltor-core"],
        },
        LeakTestScenario {
            category: LeakCategory::DownloadMetadataPersistence,
            description: "Download metadata must be included in New Identity wipe planning and not persist across session reset.",
            expectation: LeakExpectation::BestEffortScopedWipe,
            runtime_requirement: LeakTestRuntimeRequirement::SimulatedStaticOnly,
            validation_mode: LeakValidationMode::PolicyStaticTest,
            representative_fixture: None,
            policy_sources: &["ltor-download-policy", "ltor-storage-policy"],
        },
        LeakTestScenario {
            category: LeakCategory::UnsafeFileUrlAccess,
            description: "file:// URLs to sensitive local paths must be blocked at the navigation gate.",
            expectation: LeakExpectation::Block,
            runtime_requirement: LeakTestRuntimeRequirement::SimulatedStaticOnly,
            validation_mode: LeakValidationMode::PolicyStaticTest,
            representative_fixture: Some(FILE_ETC_PASSWD),
            policy_sources: &["ltor-navigation-policy"],
        },
    ]
}

/// Returns true when no scenario in the default plan requires live network I/O in CI.
pub fn default_plan_avoids_live_network_in_ci() -> bool {
    let plan = LeakTestPlan::default_policy_plan();
    plan.ci_safe_scenarios()
        .iter()
        .all(|scenario| scenario_makes_no_live_network_call(scenario))
}

fn scenario_makes_no_live_network_call(scenario: &LeakTestScenario) -> bool {
    !matches!(
        scenario.runtime_requirement,
        LeakTestRuntimeRequirement::RequiresTorRuntime
            | LeakTestRuntimeRequirement::RequiresOptionalTorConnectivity
            | LeakTestRuntimeRequirement::RequiresManualValidation
    )
}

/// Evaluate a scenario using static policy fixtures (no CEF/Tor/live network).
pub fn evaluate_static_scenario(scenario: &LeakTestScenario) -> LeakTestDecision {
    if !scenario.runtime_requirement.is_ci_safe() {
        return LeakTestDecision::SkipRuntimeOnly {
            category: scenario.category,
            requirement: scenario.runtime_requirement,
        };
    }

    match scenario.category {
        LeakCategory::DirectClearnetNetwork => evaluate_direct_clearnet(),
        LeakCategory::DnsOutsideTor => evaluate_dns_planned(),
        LeakCategory::WebrtcLocalIpExposure => evaluate_webrtc_disabled(),
        LeakCategory::ExternalProtocolLaunch => evaluate_external_protocol_block(),
        LeakCategory::PersistentStorageAfterWipe => evaluate_storage_after_wipe(),
        LeakCategory::CrossSiteStorageReuse => evaluate_cross_site_storage(),
        LeakCategory::UniqueFingerprintSurface => evaluate_fingerprint_surfaces(),
        LeakCategory::TelemetryCrashReportEmission => evaluate_telemetry_disabled(),
        LeakCategory::DownloadMetadataPersistence => evaluate_download_metadata_wipe(),
        LeakCategory::UnsafeFileUrlAccess => evaluate_unsafe_file_url_block(),
    }
}

fn evaluate_direct_clearnet() -> LeakTestDecision {
    let config = default_safe_app_config();
    let network = NetworkPolicy::tor_only_default();

    if config.clearnet_fallback_allowed {
        return LeakTestDecision::FailStaticPolicyCheck {
            category: LeakCategory::DirectClearnetNetwork,
            detail: "clearnet fallback must be disabled in default app config".to_string(),
        };
    }

    if let Err(error) = network.validate() {
        return LeakTestDecision::FailStaticPolicyCheck {
            category: LeakCategory::DirectClearnetNetwork,
            detail: format!("network policy validation failed: {error}"),
        };
    }

    let route = match network.route_for_navigation_placeholder(HTTPS_EXAMPLE) {
        Ok(route) => route,
        Err(error) => {
            return LeakTestDecision::FailStaticPolicyCheck {
                category: LeakCategory::DirectClearnetNetwork,
                detail: format!("route placeholder failed: {error}"),
            };
        }
    };

    if route.direct_connection_allowed {
        return LeakTestDecision::FailStaticPolicyCheck {
            category: LeakCategory::DirectClearnetNetwork,
            detail: "direct connection must not be allowed by default".to_string(),
        };
    }

    LeakTestDecision::PassStaticPolicyCheck {
        category: LeakCategory::DirectClearnetNetwork,
        detail: format!(
            "tor-only routing placeholder; proxy {}",
            route.proxy_endpoint
        ),
    }
}

fn evaluate_dns_planned() -> LeakTestDecision {
    let network = NetworkPolicy::default();
    if network.dns_leak_prevention != PolicyControlState::Planned {
        return LeakTestDecision::FailStaticPolicyCheck {
            category: LeakCategory::DnsOutsideTor,
            detail: "DNS leak prevention should be planned for runtime CEF wiring".to_string(),
        };
    }

    LeakTestDecision::PassStaticPolicyCheck {
        category: LeakCategory::DnsOutsideTor,
        detail: "DNS leak prevention marked planned; runtime validation requires CEF".to_string(),
    }
}

fn evaluate_webrtc_disabled() -> LeakTestDecision {
    let config = default_safe_app_config();
    let fingerprint =
        FingerprintPolicy::from_app_config(&config).expect("default fingerprint policy");

    if config.webrtc_enabled {
        return LeakTestDecision::FailStaticPolicyCheck {
            category: LeakCategory::WebrtcLocalIpExposure,
            detail: "WebRTC must be disabled in default app config".to_string(),
        };
    }

    if fingerprint
        .control_for(FingerprintSurface::WebRtc)
        .is_some_and(|control| control == ltor_fingerprint_policy::FingerprintControl::Allowed)
    {
        return LeakTestDecision::FailStaticPolicyCheck {
            category: LeakCategory::WebrtcLocalIpExposure,
            detail: "WebRTC must be disabled in default fingerprint policy".to_string(),
        };
    }

    LeakTestDecision::PassStaticPolicyCheck {
        category: LeakCategory::WebrtcLocalIpExposure,
        detail: "WebRTC disabled by default fingerprint policy".to_string(),
    }
}

fn evaluate_external_protocol_block() -> LeakTestDecision {
    evaluate_navigation_block(
        LeakCategory::ExternalProtocolLaunch,
        MAILTO_TEST,
        NavigationBlockReason::ExternalAppLaunch,
    )
}

fn evaluate_unsafe_file_url_block() -> LeakTestDecision {
    evaluate_navigation_block(
        LeakCategory::UnsafeFileUrlAccess,
        FILE_ETC_PASSWD,
        NavigationBlockReason::FileUrlBlocked,
    )
}

fn evaluate_navigation_block(
    category: LeakCategory,
    url: &str,
    expected_reason: NavigationBlockReason,
) -> LeakTestDecision {
    let policy = default_navigation_policy();
    let decision = match policy.evaluate(
        &NavigationRequest::new(url),
        &tor_ready_navigation_context(),
    ) {
        Ok(decision) => decision,
        Err(error) => {
            return LeakTestDecision::FailStaticPolicyCheck {
                category,
                detail: format!("navigation evaluation failed: {error}"),
            };
        }
    };

    if decision.kind != NavigationDecisionKind::Block {
        return LeakTestDecision::FailStaticPolicyCheck {
            category,
            detail: format!("expected block for {url}, got {:?}", decision.kind),
        };
    }

    if decision.block_reason != Some(expected_reason) {
        return LeakTestDecision::FailStaticPolicyCheck {
            category,
            detail: format!(
                "expected block reason {expected_reason:?}, got {:?}",
                decision.block_reason
            ),
        };
    }

    LeakTestDecision::PassStaticPolicyCheck {
        category,
        detail: format!("navigation gate blocks {url} ({expected_reason:?})"),
    }
}

fn evaluate_storage_after_wipe() -> LeakTestDecision {
    let plan = default_new_identity_plan();
    let categories = &plan.storage_wipe.categories;
    let missing: Vec<_> = NEW_IDENTITY_REQUIRED_CATEGORIES
        .iter()
        .filter(|category| !categories.contains(category))
        .collect();

    if !missing.is_empty() {
        return LeakTestDecision::FailStaticPolicyCheck {
            category: LeakCategory::PersistentStorageAfterWipe,
            detail: format!("New Identity plan missing categories: {missing:?}"),
        };
    }

    LeakTestDecision::PassStaticPolicyCheck {
        category: LeakCategory::PersistentStorageAfterWipe,
        detail: format!("wipe plan covers required categories; {RUNTIME_WIPE_REQUIRES_CEF_NOTE}"),
    }
}

fn evaluate_cross_site_storage() -> LeakTestDecision {
    let config = default_safe_app_config();
    let isolation = IsolationPolicy::from_app_config(&config).expect("default isolation policy");

    if isolation.cross_site_cookies_allowed {
        return LeakTestDecision::FailStaticPolicyCheck {
            category: LeakCategory::CrossSiteStorageReuse,
            detail: "cross-site cookies must be blocked by default".to_string(),
        };
    }

    if !isolation.settings.cross_site_tracking_prevention {
        return LeakTestDecision::FailStaticPolicyCheck {
            category: LeakCategory::CrossSiteStorageReuse,
            detail: "cross-site tracking prevention must be enabled by default".to_string(),
        };
    }

    LeakTestDecision::PassStaticPolicyCheck {
        category: LeakCategory::CrossSiteStorageReuse,
        detail: "cross-site cookies blocked; tracking prevention enabled".to_string(),
    }
}

fn evaluate_fingerprint_surfaces() -> LeakTestDecision {
    let config = default_safe_app_config();
    let fingerprint =
        FingerprintPolicy::from_app_config(&config).expect("default fingerprint policy");

    if fingerprint.validate().is_err() {
        return LeakTestDecision::FailStaticPolicyCheck {
            category: LeakCategory::UniqueFingerprintSurface,
            detail: "default fingerprint policy failed validation".to_string(),
        };
    }

    if fingerprint.control_for(FingerprintSurface::MediaDevices)
        == Some(ltor_fingerprint_policy::FingerprintControl::Allowed)
    {
        return LeakTestDecision::FailStaticPolicyCheck {
            category: LeakCategory::UniqueFingerprintSurface,
            detail: "media devices must be blocked by default".to_string(),
        };
    }

    LeakTestDecision::PassStaticPolicyCheck {
        category: LeakCategory::UniqueFingerprintSurface,
        detail: "high-entropy surfaces restricted in default fingerprint policy".to_string(),
    }
}

fn evaluate_telemetry_disabled() -> LeakTestDecision {
    let config = default_safe_app_config();

    if config.telemetry_enabled {
        return LeakTestDecision::FailStaticPolicyCheck {
            category: LeakCategory::TelemetryCrashReportEmission,
            detail: "telemetry must be disabled in default app config".to_string(),
        };
    }

    let security = SecurityPolicy::from_app_config(&config).expect("default security policy");
    if let Err(error) = security.validate() {
        return LeakTestDecision::FailStaticPolicyCheck {
            category: LeakCategory::TelemetryCrashReportEmission,
            detail: format!("security policy rejected default profile: {error}"),
        };
    }

    LeakTestDecision::PassStaticPolicyCheck {
        category: LeakCategory::TelemetryCrashReportEmission,
        detail: "telemetry disabled by default security policy".to_string(),
    }
}

fn evaluate_download_metadata_wipe() -> LeakTestDecision {
    let plan = default_new_identity_plan();
    let categories = &plan.storage_wipe.categories;
    let required = [
        StorageCategory::DownloadsMetadata,
        StorageCategory::PartialDownloadTracking,
    ];

    let missing: Vec<_> = required
        .iter()
        .filter(|category| !categories.contains(category))
        .collect();

    if !missing.is_empty() {
        return LeakTestDecision::FailStaticPolicyCheck {
            category: LeakCategory::DownloadMetadataPersistence,
            detail: format!("wipe plan missing download categories: {missing:?}"),
        };
    }

    let download = default_download_policy();
    let wipe_categories = download.new_identity_wipe_categories();
    if wipe_categories.is_empty() {
        return LeakTestDecision::FailStaticPolicyCheck {
            category: LeakCategory::DownloadMetadataPersistence,
            detail: "download policy must plan wipe categories for metadata".to_string(),
        };
    }

    LeakTestDecision::PassStaticPolicyCheck {
        category: LeakCategory::DownloadMetadataPersistence,
        detail: "download metadata included in New Identity wipe plan".to_string(),
    }
}

/// Evaluate all CI-safe scenarios and return decisions.
pub fn evaluate_all_ci_safe_scenarios() -> Vec<LeakTestDecision> {
    LeakTestPlan::default_policy_plan()
        .ci_safe_scenarios()
        .into_iter()
        .map(|scenario| evaluate_static_scenario(scenario))
        .collect()
}

/// Returns true when user-facing strings avoid forbidden anonymity wording.
pub fn leak_test_wording_is_safe(text: &str) -> bool {
    let lower = text.to_ascii_lowercase();
    !FORBIDDEN_LEAK_TEST_WORDING
        .iter()
        .any(|word| lower.contains(word))
}

/// Document how optional Tor connectivity relates to leak fixtures.
pub fn optional_tor_connectivity_note() -> String {
    format!(
        "Optional Tor connectivity uses {CONNECTIVITY_PROBE_METHOD} only when {ENABLE_ENV_VAR}=1. \
         It is separate from default leak-test fixtures and does not perform live clearnet HTTP(S) requests."
    )
}

/// Navigation gate blocks browsing when Tor is not ready (network leak precursor check).
pub fn tor_not_ready_blocks_navigation() -> bool {
    let decision = default_navigation_policy()
        .evaluate(
            &NavigationRequest::new(HTTPS_EXAMPLE),
            &tor_not_ready_navigation_context(),
        )
        .expect("navigation evaluation");

    decision.kind == NavigationDecisionKind::Block
        && decision.block_reason == Some(NavigationBlockReason::TorNotReady)
}

/// Magnet links are treated as external protocol launches under default navigation policy.
pub fn magnet_link_maps_to_external_protocol_block() -> bool {
    let plan = LeakTestPlan::default_policy_plan();
    let scenario = plan
        .scenario_for(LeakCategory::ExternalProtocolLaunch)
        .expect("external protocol scenario");

    let static_pass = matches!(
        evaluate_static_scenario(scenario),
        LeakTestDecision::PassStaticPolicyCheck { .. }
    );

    let navigation_blocks = default_navigation_policy()
        .evaluate(
            &NavigationRequest::new(MAGNET_EXAMPLE),
            &tor_ready_navigation_context(),
        )
        .map(|d| {
            d.kind == NavigationDecisionKind::Block
                && matches!(
                    d.block_reason,
                    Some(NavigationBlockReason::ExternalAppLaunch)
                        | Some(NavigationBlockReason::UnsupportedScheme)
                )
        })
        .unwrap_or(false);

    static_pass && navigation_blocks
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_plan_covers_all_categories() {
        let plan = LeakTestPlan::default_policy_plan();
        for category in LeakCategory::ALL {
            assert!(
                plan.scenario_for(category).is_some(),
                "missing scenario for {:?}",
                category
            );
        }
    }

    #[test]
    fn default_plan_includes_required_leak_checks() {
        let plan = LeakTestPlan::default_policy_plan();
        let required = [
            LeakCategory::DnsOutsideTor,
            LeakCategory::DirectClearnetNetwork,
            LeakCategory::WebrtcLocalIpExposure,
            LeakCategory::PersistentStorageAfterWipe,
            LeakCategory::UniqueFingerprintSurface,
            LeakCategory::TelemetryCrashReportEmission,
            LeakCategory::DownloadMetadataPersistence,
        ];

        for category in required {
            assert!(plan.scenario_for(category).is_some());
        }
    }

    #[test]
    fn ci_scenarios_are_simulated_static_only() {
        let plan = LeakTestPlan::default_policy_plan();
        for scenario in plan.ci_safe_scenarios() {
            assert_eq!(
                scenario.runtime_requirement,
                LeakTestRuntimeRequirement::SimulatedStaticOnly
            );
            assert_eq!(
                scenario.validation_mode,
                LeakValidationMode::PolicyStaticTest
            );
        }
    }

    #[test]
    fn runtime_only_scenarios_are_marked() {
        let plan = LeakTestPlan::default_policy_plan();
        let runtime = plan.runtime_only_scenarios();
        assert!(!runtime.is_empty());
        for scenario in runtime {
            assert!(!scenario.runtime_requirement.is_ci_safe());
            assert_eq!(
                scenario.validation_mode,
                LeakValidationMode::RuntimeValidation
            );
        }
    }

    #[test]
    fn default_plan_avoids_live_network() {
        assert!(default_plan_avoids_live_network_in_ci());
    }

    #[test]
    fn disclaimer_avoids_forbidden_wording() {
        assert!(leak_test_wording_is_safe(LEAK_TEST_DISCLAIMER));
        for scenario in default_leak_test_scenarios() {
            assert!(leak_test_wording_is_safe(scenario.description));
        }
    }

    #[test]
    fn static_evaluations_pass_for_ci_safe_scenarios() {
        for decision in evaluate_all_ci_safe_scenarios() {
            match decision {
                LeakTestDecision::PassStaticPolicyCheck { .. } => {}
                other => panic!("expected pass, got {other:?}"),
            }
        }
    }

    #[test]
    fn unsafe_file_url_expectation_is_block() {
        let plan = LeakTestPlan::default_policy_plan();
        let scenario = plan
            .scenario_for(LeakCategory::UnsafeFileUrlAccess)
            .expect("scenario");
        assert_eq!(scenario.expectation, LeakExpectation::Block);
    }

    #[test]
    fn webrtc_expectation_is_disabled() {
        let plan = LeakTestPlan::default_policy_plan();
        let scenario = plan
            .scenario_for(LeakCategory::WebrtcLocalIpExposure)
            .expect("scenario");
        assert_eq!(scenario.expectation, LeakExpectation::DisabledByPolicy);
    }

    #[test]
    fn telemetry_expectation_is_disabled() {
        let plan = LeakTestPlan::default_policy_plan();
        let scenario = plan
            .scenario_for(LeakCategory::TelemetryCrashReportEmission)
            .expect("scenario");
        assert_eq!(scenario.expectation, LeakExpectation::DisabledByPolicy);
    }

    #[test]
    fn storage_after_wipe_expectation_is_best_effort() {
        let plan = LeakTestPlan::default_policy_plan();
        let scenario = plan
            .scenario_for(LeakCategory::PersistentStorageAfterWipe)
            .expect("scenario");
        assert_eq!(scenario.expectation, LeakExpectation::BestEffortScopedWipe);
    }
}
