use ltor_isolation_policy::{
    IsolationImplementationStatus, IsolationPolicy, IsolationScope, ThirdPartyStoragePolicy,
};
use ltor_session::NewIdentityStep;

use ltor_policy_tests::fixtures::default_new_identity_plan;

#[test]
fn first_party_isolation_remains_enabled_by_default() {
    let policy = IsolationPolicy::default_standard();
    assert!(policy.enabled);
    assert!(policy.first_party_isolation_enabled);
    assert!(policy.validate().is_ok());
}

#[test]
fn third_party_storage_is_isolated_by_default() {
    let policy = IsolationPolicy::default_standard();
    assert_eq!(
        policy.third_party_storage_policy,
        ThirdPartyStoragePolicy::Isolate
    );
    assert!(!policy.cross_site_cookies_allowed);
}

#[test]
fn tor_circuit_isolation_stays_a_planned_placeholder_by_default() {
    let policy = IsolationPolicy::default_standard();
    assert!(!policy.tor_circuit_isolation_enabled);

    let network = policy.planned_network_isolation();
    assert!(!network.tor_circuit_isolation_enabled);
    assert_eq!(
        network.tor_circuit_isolation_status,
        IsolationImplementationStatus::Planned
    );
}

#[test]
fn new_identity_plan_resets_tor_circuit_isolation_placeholder() {
    let plan = default_new_identity_plan();
    assert!(plan.requires_tor_circuit_reset);
    assert!(plan.isolation_plan.reset_tor_circuit_isolation_placeholder);
}

#[test]
fn new_identity_plan_clears_site_isolation_contexts() {
    let plan = default_new_identity_plan();
    assert!(plan.requires_site_context_wipe);
    assert!(plan.includes_step(NewIdentityStep::ClearSiteIsolationContextsPlaceholder));
}

#[test]
fn site_isolation_documents_tor_circuit_scope_as_future_work() {
    assert!(IsolationScope::TorCircuitIsolation.is_future_placeholder());
}
