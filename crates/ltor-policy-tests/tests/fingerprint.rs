use ltor_fingerprint_policy::{FingerprintControl, FingerprintPolicy, FingerprintSurface};
use ltor_security_policy::SecurityPolicy;

use ltor_policy_tests::fixtures::default_safe_app_config;

#[test]
fn webrtc_remains_disabled_by_default() {
    let policy = FingerprintPolicy::privacy_preserving_default();
    assert_eq!(
        policy.control_for(FingerprintSurface::WebRtc),
        Some(FingerprintControl::Disabled)
    );
    assert!(!default_safe_app_config().webrtc_enabled);
}

#[test]
fn media_devices_remain_blocked_by_default() {
    let policy = FingerprintPolicy::privacy_preserving_default();
    assert_eq!(
        policy.control_for(FingerprintSurface::MediaDevices),
        Some(FingerprintControl::Disabled)
    );

    let security = SecurityPolicy::from_app_config(&default_safe_app_config())
        .expect("security policy should build");
    assert_eq!(security.profile.media_devices_default, "blocked");
}

#[test]
fn high_entropy_surfaces_remain_restricted_or_disabled_by_default() {
    let policy = FingerprintPolicy::privacy_preserving_default();

    for surface in [
        FingerprintSurface::WebGl,
        FingerprintSurface::Canvas,
        FingerprintSurface::Audio,
        FingerprintSurface::Fonts,
    ] {
        let control = policy
            .control_for(surface)
            .expect("surface should be configured");
        assert!(
            matches!(
                control,
                FingerprintControl::Disabled | FingerprintControl::Restricted
            ),
            "{surface:?} should be disabled or restricted, got {control:?}"
        );
    }
}

#[test]
fn timezone_and_language_are_normalized_by_default() {
    let policy = FingerprintPolicy::privacy_preserving_default();
    assert_eq!(
        policy.control_for(FingerprintSurface::Timezone),
        Some(FingerprintControl::Normalized)
    );
    assert_eq!(
        policy.control_for(FingerprintSurface::Language),
        Some(FingerprintControl::Normalized)
    );
}
