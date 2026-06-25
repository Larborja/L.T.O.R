use ltor_tracker_policy::{RuleEvaluation, TrackerCategory, TrackerPolicyError};

use ltor_policy_tests::fixtures::{
    default_tracker_policy, tracker_third_party_script, CRYPTOMINER_SCRIPT_URL, TRACKER_SCRIPT_URL,
};

#[test]
fn tracker_blocking_remains_enabled_by_default() {
    let policy = default_tracker_policy();
    assert!(policy.enabled);
    assert!(policy.block_third_party_cookies);
    assert!(policy.block_cryptominers);
    assert!(policy.validate().is_ok());
}

#[test]
fn external_filter_lists_remain_disabled_by_default() {
    let policy = default_tracker_policy();
    assert!(!policy.external_filter_lists_enabled);
    assert!(!policy.user_rules_enabled);
}

#[test]
fn enabling_external_filter_lists_fails_tracker_policy_validation() {
    let mut policy = default_tracker_policy();
    policy.external_filter_lists_enabled = true;
    assert!(matches!(
        policy.validate(),
        Err(TrackerPolicyError::ExternalFilterListsDisabledByDefault)
    ));
}

#[test]
fn third_party_tracker_script_is_blocked_by_default() {
    let evaluation = default_tracker_policy()
        .evaluate_request_placeholder(&tracker_third_party_script(TRACKER_SCRIPT_URL))
        .expect("tracker evaluation should succeed");

    assert!(matches!(
        evaluation,
        RuleEvaluation::Block {
            category: TrackerCategory::ThirdPartyTrackers,
            ..
        }
    ));
}

#[test]
fn cryptominer_script_is_blocked_by_default() {
    let evaluation = default_tracker_policy()
        .evaluate_request_placeholder(&tracker_third_party_script(CRYPTOMINER_SCRIPT_URL))
        .expect("tracker evaluation should succeed");

    assert!(matches!(
        evaluation,
        RuleEvaluation::Block {
            category: TrackerCategory::Cryptominers,
            ..
        }
    ));
}
