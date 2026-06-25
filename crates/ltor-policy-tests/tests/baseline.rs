use ltor_network_policy::NetworkPolicy;
use ltor_security_policy::{SecurityFeature, SecurityPolicy};
use ltor_storage_policy::StoragePolicy;

use ltor_policy_tests::fixtures::{
    default_safe_app_config, default_safe_app_config_from_policy_file,
    unsafe_clearnet_fallback_config, unsafe_persistent_history_config,
    unsafe_telemetry_enabled_config,
};

#[test]
fn default_app_config_passes_privacy_baseline_validation() {
    let config = default_safe_app_config();
    assert!(config.validate_privacy_baseline().is_ok());
}

#[test]
fn loaded_default_policy_json_matches_privacy_baseline() {
    let config = default_safe_app_config_from_policy_file();
    assert!(config.validate_privacy_baseline().is_ok());
}

#[test]
fn clearnet_fallback_remains_disabled_by_default() {
    let config = default_safe_app_config();
    assert!(config.tor_required);
    assert!(!config.clearnet_fallback_allowed);
    assert!(NetworkPolicy::default().validate().is_ok());
}

#[test]
fn unsafe_clearnet_fallback_config_is_rejected() {
    let config = unsafe_clearnet_fallback_config();
    assert!(config.validate_privacy_baseline().is_err());
}

#[test]
fn telemetry_remains_disabled_by_default() {
    let config = default_safe_app_config();
    assert!(!config.telemetry_enabled);

    let security = SecurityPolicy::default_standard();
    assert!(!security.profile.telemetry_enabled);
}

#[test]
fn unsafe_telemetry_config_is_rejected() {
    assert!(unsafe_telemetry_enabled_config()
        .validate_privacy_baseline()
        .is_err());
}

#[test]
fn persistent_browsing_surfaces_remain_disabled_by_default() {
    let storage = StoragePolicy::ephemeral_default();

    assert!(!storage.persist_history);
    assert!(!storage.persist_cookies);
    assert!(!storage.persist_cache);
    assert!(!storage.persist_local_storage);
    assert!(!storage.persist_indexed_db);
    assert!(!storage.persist_service_workers);
    assert!(storage.wipe_on_close);
}

#[test]
fn unsafe_persistent_history_config_is_rejected() {
    assert!(unsafe_persistent_history_config()
        .validate_privacy_baseline()
        .is_err());
}

#[test]
fn standard_security_policy_keeps_tor_and_ephemeral_defaults() {
    let policy = SecurityPolicy::default_standard();

    assert_eq!(
        policy.control_for(SecurityFeature::TorRequired),
        Some(ltor_security_policy::SecurityControl::Enforced)
    );
    assert_eq!(
        policy.control_for(SecurityFeature::NoClearnetFallback),
        Some(ltor_security_policy::SecurityControl::Enforced)
    );
    assert_eq!(
        policy.control_for(SecurityFeature::TelemetryDisabled),
        Some(ltor_security_policy::SecurityControl::Enforced)
    );
}
