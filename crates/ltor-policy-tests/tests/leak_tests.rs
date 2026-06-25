//! Integration tests for privacy leak test fixtures.

use ltor_navigation_policy::{NavigationBlockReason, NavigationDecisionKind, NavigationRequest};
use ltor_policy_tests::fixtures::{
    default_navigation_policy, tor_not_ready_navigation_context, tor_ready_navigation_context,
    FILE_ETC_PASSWD, HTTPS_EXAMPLE, MAGNET_EXAMPLE,
};
use ltor_policy_tests::leak_tests::{
    default_plan_avoids_live_network_in_ci, evaluate_all_ci_safe_scenarios,
    evaluate_static_scenario, leak_test_wording_is_safe,
    magnet_link_maps_to_external_protocol_block, optional_tor_connectivity_note,
    tor_not_ready_blocks_navigation, LeakCategory, LeakExpectation, LeakTestDecision, LeakTestPlan,
    LeakTestRuntimeRequirement, LeakValidationMode, LEAK_TEST_DISCLAIMER,
};
use ltor_policy_tests::tor_connectivity::{
    connectivity_probe_avoids_direct_http, tor_connectivity_tests_enabled,
};

#[test]
fn default_leak_plan_includes_core_leak_categories() {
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
        assert!(
            plan.scenario_for(category).is_some(),
            "missing {:?}",
            category
        );
    }
}

#[test]
fn normal_ci_scenarios_are_simulated_static_only() {
    let plan = LeakTestPlan::default_policy_plan();
    for scenario in plan.ci_safe_scenarios() {
        assert_eq!(
            scenario.runtime_requirement,
            LeakTestRuntimeRequirement::SimulatedStaticOnly
        );
    }
}

#[test]
fn runtime_validation_scenarios_are_marked_for_cef_or_tor() {
    let plan = LeakTestPlan::default_policy_plan();
    let dns = plan
        .scenario_for(LeakCategory::DnsOutsideTor)
        .expect("dns scenario");

    assert_eq!(
        dns.runtime_requirement,
        LeakTestRuntimeRequirement::RequiresCefIntegration
    );
    assert_eq!(dns.validation_mode, LeakValidationMode::RuntimeValidation);
}

#[test]
fn default_plan_does_not_require_live_network_in_ci() {
    assert!(default_plan_avoids_live_network_in_ci());
    assert!(!tor_connectivity_tests_enabled());
    assert!(connectivity_probe_avoids_direct_http());
}

#[test]
fn unsafe_file_url_scenario_maps_to_block_expectation() {
    let plan = LeakTestPlan::default_policy_plan();
    let scenario = plan
        .scenario_for(LeakCategory::UnsafeFileUrlAccess)
        .expect("file url scenario");

    assert_eq!(scenario.expectation, LeakExpectation::Block);

    let decision = default_navigation_policy()
        .evaluate(
            &NavigationRequest::new(FILE_ETC_PASSWD),
            &tor_ready_navigation_context(),
        )
        .expect("navigation");

    assert_eq!(decision.kind, NavigationDecisionKind::Block);
    assert_eq!(
        decision.block_reason,
        Some(NavigationBlockReason::FileUrlBlocked)
    );

    match evaluate_static_scenario(scenario) {
        LeakTestDecision::PassStaticPolicyCheck { .. } => {}
        other => panic!("expected static pass, got {other:?}"),
    }
}

#[test]
fn webrtc_scenario_maps_to_disabled_expectation() {
    let plan = LeakTestPlan::default_policy_plan();
    let scenario = plan
        .scenario_for(LeakCategory::WebrtcLocalIpExposure)
        .expect("webrtc scenario");

    assert_eq!(scenario.expectation, LeakExpectation::DisabledByPolicy);

    match evaluate_static_scenario(scenario) {
        LeakTestDecision::PassStaticPolicyCheck { .. } => {}
        other => panic!("expected static pass, got {other:?}"),
    }
}

#[test]
fn telemetry_scenario_maps_to_disabled_expectation() {
    let plan = LeakTestPlan::default_policy_plan();
    let scenario = plan
        .scenario_for(LeakCategory::TelemetryCrashReportEmission)
        .expect("telemetry scenario");

    assert_eq!(scenario.expectation, LeakExpectation::DisabledByPolicy);

    match evaluate_static_scenario(scenario) {
        LeakTestDecision::PassStaticPolicyCheck { .. } => {}
        other => panic!("expected static pass, got {other:?}"),
    }
}

#[test]
fn storage_after_wipe_scenario_uses_best_effort_scoped_verification() {
    let plan = LeakTestPlan::default_policy_plan();
    let scenario = plan
        .scenario_for(LeakCategory::PersistentStorageAfterWipe)
        .expect("storage scenario");

    assert_eq!(scenario.expectation, LeakExpectation::BestEffortScopedWipe);
    assert!(scenario.description.contains("best-effort"));
}

#[test]
fn leak_test_docs_distinguish_policy_static_from_runtime_validation() {
    let plan = LeakTestPlan::default_policy_plan();
    let static_count = plan
        .scenarios
        .iter()
        .filter(|s| s.validation_mode == LeakValidationMode::PolicyStaticTest)
        .count();
    let runtime_count = plan
        .scenarios
        .iter()
        .filter(|s| s.validation_mode == LeakValidationMode::RuntimeValidation)
        .count();

    assert!(static_count > 0);
    assert!(runtime_count > 0);
}

#[test]
fn leak_test_wording_avoids_anonymity_guarantees() {
    assert!(leak_test_wording_is_safe(LEAK_TEST_DISCLAIMER));
    assert!(leak_test_wording_is_safe(&optional_tor_connectivity_note()));

    let plan = LeakTestPlan::default_policy_plan();
    for scenario in &plan.scenarios {
        assert!(
            leak_test_wording_is_safe(scenario.description),
            "unsafe wording in {:?}",
            scenario.category
        );
    }
}

#[test]
fn all_ci_safe_static_evaluations_pass() {
    for decision in evaluate_all_ci_safe_scenarios() {
        match decision {
            LeakTestDecision::PassStaticPolicyCheck { .. } => {}
            other => panic!("unexpected decision: {other:?}"),
        }
    }
}

#[test]
fn navigation_gate_blocks_when_tor_not_ready() {
    assert!(tor_not_ready_blocks_navigation());

    let decision = default_navigation_policy()
        .evaluate(
            &NavigationRequest::new(HTTPS_EXAMPLE),
            &tor_not_ready_navigation_context(),
        )
        .expect("navigation");

    assert_eq!(decision.kind, NavigationDecisionKind::Block);
}

#[test]
fn magnet_links_map_to_external_protocol_block() {
    assert!(magnet_link_maps_to_external_protocol_block());

    let decision = default_navigation_policy()
        .evaluate(
            &NavigationRequest::new(MAGNET_EXAMPLE),
            &tor_ready_navigation_context(),
        )
        .expect("navigation");

    assert_eq!(decision.kind, NavigationDecisionKind::Block);
    assert!(
        matches!(
            decision.block_reason,
            Some(NavigationBlockReason::ExternalAppLaunch)
                | Some(NavigationBlockReason::UnsupportedScheme)
        ),
        "magnet must be blocked, got {:?}",
        decision.block_reason
    );
}
