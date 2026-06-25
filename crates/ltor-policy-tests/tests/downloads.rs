use ltor_download_policy::{DownloadDecisionKind, DownloadRequest, DownloadResumeMode};

use ltor_policy_tests::fixtures::{
    default_download_policy, tor_not_ready_download_context, tor_ready_download_context,
    FILE_ETC_PASSWD, HTTPS_EXAMPLE, MAGNET_EXAMPLE, MAILTO_TEST, ONION_EXAMPLE,
};

#[test]
fn downloads_defer_when_tor_is_not_ready() {
    let decision = default_download_policy()
        .evaluate(
            &DownloadRequest::new(HTTPS_EXAMPLE),
            &tor_not_ready_download_context(),
        )
        .expect("download evaluation should succeed");

    assert_eq!(decision.kind, DownloadDecisionKind::DeferUntilTorReady);
}

#[test]
fn https_download_is_allowed_when_tor_is_ready() {
    let decision = default_download_policy()
        .evaluate(
            &DownloadRequest::new(HTTPS_EXAMPLE),
            &tor_ready_download_context(),
        )
        .expect("download evaluation should succeed");

    assert_eq!(decision.kind, DownloadDecisionKind::Allow);
}

#[test]
fn onion_download_is_allowed_when_tor_is_ready() {
    let decision = default_download_policy()
        .evaluate(
            &DownloadRequest::new(ONION_EXAMPLE),
            &tor_ready_download_context(),
        )
        .expect("download evaluation should succeed");

    assert_eq!(decision.kind, DownloadDecisionKind::Allow);
}

#[test]
fn file_downloads_are_blocked_by_default() {
    let decision = default_download_policy()
        .evaluate(
            &DownloadRequest::new(FILE_ETC_PASSWD),
            &tor_ready_download_context(),
        )
        .expect("download evaluation should succeed");

    assert_eq!(decision.kind, DownloadDecisionKind::Block);
    assert_eq!(decision.block_reason, Some("file_url_blocked".to_string()));
}

#[test]
fn external_scheme_downloads_are_blocked_by_default() {
    for url in [MAILTO_TEST, MAGNET_EXAMPLE] {
        let decision = default_download_policy()
            .evaluate(&DownloadRequest::new(url), &tor_ready_download_context())
            .expect("download evaluation should succeed");

        assert_eq!(decision.kind, DownloadDecisionKind::Block);
        assert_eq!(decision.block_reason, Some("external_scheme".to_string()));
    }
}

#[test]
fn download_metadata_persistence_remains_disabled_by_default() {
    let policy = default_download_policy();
    assert!(!policy.metadata_policy.metadata_persistence_allowed());
}

#[test]
fn cross_session_download_resume_remains_disabled_by_default() {
    let policy = default_download_policy();
    assert_eq!(
        policy.resume_policy.mode,
        DownloadResumeMode::SameSessionOnly
    );
    assert!(
        !ltor_policy_tests::fixtures::default_safe_app_config().resumable_downloads_across_sessions
    );
}
