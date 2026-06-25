//! Storage wipe verification integration tests (temp directories only).

use std::path::PathBuf;

use ltor_policy_tests::storage_wipe_verification::{
    default_new_identity_wipe_plan, default_session_wipe_plan, execute_scoped_test_wipe,
    format_storage_policy_error_safe, is_test_owned_storage_root, refuse_unsafe_wipe_scope,
    storage_scope_from_paths, TestTempRoot, NEW_IDENTITY_REQUIRED_CATEGORIES,
    RUNTIME_WIPE_REQUIRES_CEF_NOTE,
};
use ltor_storage_policy::{StorageCategory, StoragePolicy, StoragePolicyError, StorageScope};

#[test]
fn default_storage_policy_does_not_persist_privacy_sensitive_categories() {
    let policy = StoragePolicy::default();

    assert!(!policy.persist_history);
    assert!(!policy.persist_cookies);
    assert!(!policy.persist_cache);
    assert!(!policy.persist_local_storage);
    assert!(!policy.persist_indexed_db);
    assert!(!policy.persist_service_workers);
    assert!(!policy.persist_site_permissions);
    assert!(!policy.persist_downloads_metadata);
    assert!(!policy.persist_partial_download_tracking);
    assert!(policy.wipe_on_close);
}

#[test]
fn new_identity_wipe_plan_includes_expected_storage_categories() {
    let temp = TestTempRoot::new().expect("temp root");
    let scope = temp.storage_scope().expect("scope");
    let plan = default_new_identity_wipe_plan(scope).expect("plan");

    for category in NEW_IDENTITY_REQUIRED_CATEGORIES {
        assert!(
            plan.categories.contains(category),
            "missing category {category:?}"
        );
    }
}

#[test]
fn fake_profile_wipe_removes_scoped_artifacts_only() {
    let temp = TestTempRoot::new().expect("temp root");
    let fixture = temp.populate_fake_profile().expect("fake profile");

    let scope = fixture.storage_scope().expect("scope");
    let plan = default_session_wipe_plan(scope).expect("plan");
    let result = execute_scoped_test_wipe(&plan).expect("wipe");

    assert!(result.wipe_result.succeeded());
    assert!(!fixture.profile_exists());
    assert!(!fixture.artifact_exists("history.sqlite"));
    assert!(!fixture.artifact_exists("cookies.sqlite"));
    assert!(!fixture.artifact_exists("session/state.json"));
    assert!(fixture.non_profile_marker_exists());
    assert!(fixture.external_marker_exists());
}

#[test]
fn repeated_scoped_wipe_is_idempotent() {
    let temp = TestTempRoot::new().expect("temp root");
    let fixture = temp.populate_fake_profile().expect("fake profile");

    let scope = fixture.storage_scope().expect("scope");
    let plan = default_new_identity_wipe_plan(scope).expect("plan");

    execute_scoped_test_wipe(&plan).expect("first wipe");
    let second = execute_scoped_test_wipe(&plan).expect("second wipe");

    assert!(second.wipe_result.succeeded());
    assert!(!fixture.profile_exists());
}

#[test]
fn unsafe_wipe_roots_are_rejected_by_policy() {
    assert!(matches!(
        StorageScope::new("/", "/tmp/ltor/profile"),
        Err(StoragePolicyError::DangerousPath { .. })
    ));

    assert!(matches!(
        StorageScope::new("", ""),
        Err(StoragePolicyError::EmptyPath { .. })
    ));

    if let Some(home) = std::env::var_os("HOME") {
        let home = PathBuf::from(home);
        let profile = home.join("ltor-profile");
        assert!(matches!(
            StorageScope::new(home, profile),
            Err(StoragePolicyError::DangerousPath { .. })
        ));
    }
}

#[test]
fn harness_refuses_non_test_owned_storage_roots() {
    let foreign_root = std::env::temp_dir().join("not-ltor-wipe-test/app-storage");
    let foreign_profile = foreign_root.join("session-profile");

    let scope = storage_scope_from_paths(foreign_root, foreign_profile).expect("policy scope");
    let err = refuse_unsafe_wipe_scope(&scope).expect_err("must refuse");
    assert!(err.to_string().contains("test-owned"));
}

#[test]
fn safe_error_messages_avoid_raw_sensitive_paths() {
    let error = StoragePolicyError::ProfileOutsideAppStorageRoot {
        profile_directory: PathBuf::from("/Users/secret/profile"),
        app_storage_root: PathBuf::from("/Users/secret/app"),
    };
    let message = format_storage_policy_error_safe(&error);
    assert!(message.contains("inside app storage root"));
    assert!(!message.contains("/Users/secret"));
}

#[test]
fn harness_documents_cef_runtime_dependency() {
    assert!(RUNTIME_WIPE_REQUIRES_CEF_NOTE.contains("CEF"));
    assert!(!RUNTIME_WIPE_REQUIRES_CEF_NOTE.contains("secure deletion"));
    assert!(!RUNTIME_WIPE_REQUIRES_CEF_NOTE.contains("untraceable"));
}

#[test]
fn session_wipe_plan_covers_browser_storage_categories() {
    let temp = TestTempRoot::new().expect("temp root");
    let plan = default_session_wipe_plan(temp.storage_scope().expect("scope")).expect("plan");

    for category in [
        StorageCategory::BrowsingHistory,
        StorageCategory::Cookies,
        StorageCategory::HttpCache,
        StorageCategory::LocalStorage,
        StorageCategory::IndexedDb,
        StorageCategory::ServiceWorkers,
        StorageCategory::SitePermissions,
        StorageCategory::DownloadsMetadata,
        StorageCategory::PartialDownloadTracking,
    ] {
        assert!(plan.categories.contains(&category), "missing {category:?}");
    }
}

#[test]
fn test_owned_root_detection_matches_created_fixture() {
    let temp = TestTempRoot::new().expect("temp root");
    assert!(is_test_owned_storage_root(&temp.app_storage_root()));
}
