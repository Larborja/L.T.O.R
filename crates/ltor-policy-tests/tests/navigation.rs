use ltor_navigation_policy::{NavigationBlockReason, NavigationDecisionKind, NavigationRequest};

use ltor_policy_tests::fixtures::{
    default_navigation_policy, tor_not_ready_navigation_context, tor_ready_navigation_context,
    FILE_ETC_PASSWD, HTTPS_EXAMPLE, MAGNET_EXAMPLE, MAILTO_TEST, ONION_EXAMPLE,
};

#[test]
fn browsing_is_blocked_when_tor_is_not_ready() {
    let decision = default_navigation_policy()
        .evaluate(
            &NavigationRequest::new(HTTPS_EXAMPLE),
            &tor_not_ready_navigation_context(),
        )
        .expect("navigation evaluation should succeed");

    assert_eq!(decision.kind, NavigationDecisionKind::Block);
    assert_eq!(
        decision.block_reason,
        Some(NavigationBlockReason::TorNotReady)
    );
}

#[test]
fn https_navigation_is_policy_permitted_when_tor_is_ready() {
    let decision = default_navigation_policy()
        .evaluate(
            &NavigationRequest::new(HTTPS_EXAMPLE),
            &tor_ready_navigation_context(),
        )
        .expect("navigation evaluation should succeed");

    assert_eq!(decision.kind, NavigationDecisionKind::Defer);
    assert_eq!(
        decision.block_reason,
        Some(NavigationBlockReason::CefEnforcementPlaceholder)
    );
}

#[test]
fn onion_navigation_is_policy_permitted_when_tor_is_ready() {
    let decision = default_navigation_policy()
        .evaluate(
            &NavigationRequest::new(ONION_EXAMPLE),
            &tor_ready_navigation_context(),
        )
        .expect("navigation evaluation should succeed");

    assert_eq!(decision.kind, NavigationDecisionKind::Defer);
    assert_eq!(decision.normalized_scheme, "https");
}

#[test]
fn file_urls_are_blocked_by_default() {
    let decision = default_navigation_policy()
        .evaluate(
            &NavigationRequest::new(FILE_ETC_PASSWD),
            &tor_ready_navigation_context(),
        )
        .expect("navigation evaluation should succeed");

    assert_eq!(decision.kind, NavigationDecisionKind::Block);
    assert_eq!(
        decision.block_reason,
        Some(NavigationBlockReason::FileUrlBlocked)
    );
}

#[test]
fn mailto_scheme_is_blocked_by_default() {
    let decision = default_navigation_policy()
        .evaluate(
            &NavigationRequest::new(MAILTO_TEST),
            &tor_ready_navigation_context(),
        )
        .expect("navigation evaluation should succeed");

    assert_eq!(decision.kind, NavigationDecisionKind::Block);
    assert_eq!(
        decision.block_reason,
        Some(NavigationBlockReason::ExternalAppLaunch)
    );
}

#[test]
fn magnet_scheme_is_blocked_by_default() {
    let decision = default_navigation_policy()
        .evaluate(
            &NavigationRequest::new(MAGNET_EXAMPLE),
            &tor_ready_navigation_context(),
        )
        .expect("navigation evaluation should succeed");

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
