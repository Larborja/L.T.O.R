use ltor_session::NewIdentityStep;
use ltor_storage_policy::StorageCategory;

use ltor_policy_tests::fixtures::default_new_identity_plan;

#[test]
fn new_identity_plan_includes_storage_wipe_placeholders() {
    let plan = default_new_identity_plan();
    assert!(plan.requires_storage_wipe);

    for step in [
        NewIdentityStep::ClearSessionCookiesPlaceholder,
        NewIdentityStep::ClearHttpCachePlaceholder,
        NewIdentityStep::ClearLocalStoragePlaceholder,
        NewIdentityStep::ClearIndexedDbPlaceholder,
        NewIdentityStep::ClearServiceWorkersPlaceholder,
        NewIdentityStep::ClearSitePermissionsPlaceholder,
        NewIdentityStep::ClearDownloadMetadataPlaceholder,
        NewIdentityStep::ClearPartialDownloadTrackingPlaceholder,
    ] {
        assert!(plan.includes_step(step), "missing step {step:?}");
    }
}

#[test]
fn new_identity_storage_wipe_covers_session_categories() {
    let plan = default_new_identity_plan();
    let categories = &plan.storage_wipe.categories;

    for category in [
        StorageCategory::Cookies,
        StorageCategory::HttpCache,
        StorageCategory::LocalStorage,
        StorageCategory::IndexedDb,
        StorageCategory::ServiceWorkers,
        StorageCategory::SitePermissions,
        StorageCategory::DownloadsMetadata,
        StorageCategory::PartialDownloadTracking,
    ] {
        assert!(
            categories.contains(&category),
            "missing wipe category {category:?}"
        );
    }
}

#[test]
fn new_identity_plan_requests_tor_circuit_reset_placeholder() {
    let plan = default_new_identity_plan();
    assert!(plan.includes_step(NewIdentityStep::RequestNewTorCircuitPlaceholder));
    assert!(plan.requires_tor_circuit_reset);
}

#[test]
fn new_identity_warning_does_not_claim_guaranteed_anonymity() {
    let plan = default_new_identity_plan();
    assert!(plan.does_not_claim_guaranteed_anonymity());
}
