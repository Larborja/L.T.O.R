use std::fmt::{Display, Formatter};

use ltor_core::{
    AppConfig, DEFAULT_CLEARNET_FALLBACK_ALLOWED, DEFAULT_EXTENSIONS_ENABLED,
    DEFAULT_JAVASCRIPT_RESTRICTION_LEVEL, DEFAULT_MEDIA_DEVICES_DEFAULT,
    DEFAULT_RESUMABLE_DOWNLOADS_ACROSS_SESSIONS, DEFAULT_SECURITY_LEVEL,
    DEFAULT_TELEMETRY_ENABLED,
};
use ltor_fingerprint_policy::{FingerprintPolicy, FingerprintProtectionLevel};
use ltor_isolation_policy::{IsolationLevel, IsolationPolicy};
use ltor_network_policy::NetworkPolicy;
use ltor_storage_policy::StoragePolicy;
use ltor_tracker_policy::{TrackerPolicy, TrackerProtectionLevel};

/// Unified browser security slider levels for L.T.O.R.
///
/// These levels coordinate Tor, storage, fingerprint, tracker-blocking, and
/// site-isolation policy layers without claiming guaranteed anonymity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum SecurityLevel {
    Standard,
    Safer,
    Safest,
}

impl SecurityLevel {
    pub fn parse(value: &str) -> Result<Self, SecurityPolicyError> {
        match value.trim().to_ascii_lowercase().as_str() {
            "standard" => Ok(Self::Standard),
            "safer" => Ok(Self::Safer),
            "safest" => Ok(Self::Safest),
            other => Err(SecurityPolicyError::InvalidSecurityLevel {
                value: other.to_string(),
            }),
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Standard => "standard",
            Self::Safer => "safer",
            Self::Safest => "safest",
        }
    }

    pub fn fingerprint_level(self) -> FingerprintProtectionLevel {
        match self {
            Self::Standard => FingerprintProtectionLevel::Standard,
            Self::Safer => FingerprintProtectionLevel::Safer,
            Self::Safest => FingerprintProtectionLevel::Safest,
        }
    }

    pub fn tracker_level(self) -> TrackerProtectionLevel {
        match self {
            Self::Standard => TrackerProtectionLevel::Standard,
            Self::Safer => TrackerProtectionLevel::Aggressive,
            Self::Safest => TrackerProtectionLevel::Strict,
        }
    }

    pub fn isolation_level(self) -> IsolationLevel {
        match self {
            Self::Standard => IsolationLevel::Standard,
            Self::Safer => IsolationLevel::Strict,
            Self::Safest => IsolationLevel::Maximum,
        }
    }
}

/// Security-sensitive browser features coordinated by the unified policy layer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum SecurityFeature {
    TorRequired,
    NoClearnetFallback,
    EphemeralStorage,
    WipeOnClose,
    NewIdentityWipe,
    WebRtcDisabled,
    WebGl,
    Canvas,
    AudioFingerprinting,
    TrackerBlocking,
    ThirdPartyCookieBlocking,
    SiteIsolation,
    MediaDevices,
    JavaScriptRestrictions,
    DownloadsMetadataPersistenceDisabled,
    ResumableDownloadsDisabled,
    ExternalFilterListsDisabled,
    ExtensionsDisabled,
    TelemetryDisabled,
}

impl SecurityFeature {
    pub fn all() -> &'static [Self] {
        &[
            Self::TorRequired,
            Self::NoClearnetFallback,
            Self::EphemeralStorage,
            Self::WipeOnClose,
            Self::NewIdentityWipe,
            Self::WebRtcDisabled,
            Self::WebGl,
            Self::Canvas,
            Self::AudioFingerprinting,
            Self::TrackerBlocking,
            Self::ThirdPartyCookieBlocking,
            Self::SiteIsolation,
            Self::MediaDevices,
            Self::JavaScriptRestrictions,
            Self::DownloadsMetadataPersistenceDisabled,
            Self::ResumableDownloadsDisabled,
            Self::ExternalFilterListsDisabled,
            Self::ExtensionsDisabled,
            Self::TelemetryDisabled,
        ]
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::TorRequired => "tor_required",
            Self::NoClearnetFallback => "no_clearnet_fallback",
            Self::EphemeralStorage => "ephemeral_storage",
            Self::WipeOnClose => "wipe_on_close",
            Self::NewIdentityWipe => "new_identity_wipe",
            Self::WebRtcDisabled => "webrtc_disabled",
            Self::WebGl => "webgl",
            Self::Canvas => "canvas",
            Self::AudioFingerprinting => "audio_fingerprinting",
            Self::TrackerBlocking => "tracker_blocking",
            Self::ThirdPartyCookieBlocking => "third_party_cookie_blocking",
            Self::SiteIsolation => "site_isolation",
            Self::MediaDevices => "media_devices",
            Self::JavaScriptRestrictions => "javascript_restrictions",
            Self::DownloadsMetadataPersistenceDisabled => {
                "downloads_metadata_persistence_disabled"
            }
            Self::ResumableDownloadsDisabled => "resumable_downloads_disabled",
            Self::ExternalFilterListsDisabled => "external_filter_lists_disabled",
            Self::ExtensionsDisabled => "extensions_disabled",
            Self::TelemetryDisabled => "telemetry_disabled",
        }
    }
}

/// How a security feature should be handled at a given level.
///
/// Lower values are stricter for restriction-oriented controls.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum SecurityControl {
    Disabled,
    Planned,
    Restricted,
    PermissionGated,
    Normalized,
    Enforced,
    Allowed,
}

impl SecurityControl {
    pub fn is_at_least_as_strict_as(self, other: Self) -> bool {
        self <= other
    }
}

/// Per-level profile mapping the unified security slider to sub-policy layers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SecurityPolicyProfile {
    pub level: SecurityLevel,
    pub fingerprint_level: FingerprintProtectionLevel,
    pub tracker_level: TrackerProtectionLevel,
    pub isolation_level: IsolationLevel,
    pub javascript_restriction_level: String,
    pub media_devices_default: String,
    pub extensions_enabled: bool,
    pub telemetry_enabled: bool,
    pub clearnet_fallback_allowed: bool,
    pub resumable_downloads_across_sessions: bool,
}

/// Bundle of sub-policy models planned for a security level.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlannedPolicyBundle {
    pub level: SecurityLevel,
    pub profile: SecurityPolicyProfile,
    pub fingerprint_policy: FingerprintPolicy,
    pub tracker_policy: TrackerPolicy,
    pub isolation_policy: IsolationPolicy,
    pub storage_policy: StoragePolicy,
    pub network_policy: NetworkPolicy,
}

/// CEF/Chromium integration surface for unified security enforcement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SecurityIntegrationSurface {
    TorProxyRouting,
    EphemeralProfile,
    FingerprintControls,
    RequestBlocking,
    StoragePartitions,
    PermissionStore,
    MediaDeviceAccess,
    JavaScriptPolicy,
    ExtensionHost,
    TelemetryPipeline,
}

impl SecurityIntegrationSurface {
    pub fn all() -> &'static [Self] {
        &[
            Self::TorProxyRouting,
            Self::EphemeralProfile,
            Self::FingerprintControls,
            Self::RequestBlocking,
            Self::StoragePartitions,
            Self::PermissionStore,
            Self::MediaDeviceAccess,
            Self::JavaScriptPolicy,
            Self::ExtensionHost,
            Self::TelemetryPipeline,
        ]
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::TorProxyRouting => "tor_proxy_routing",
            Self::EphemeralProfile => "ephemeral_profile",
            Self::FingerprintControls => "fingerprint_controls",
            Self::RequestBlocking => "request_blocking",
            Self::StoragePartitions => "storage_partitions",
            Self::PermissionStore => "permission_store",
            Self::MediaDeviceAccess => "media_device_access",
            Self::JavaScriptPolicy => "javascript_policy",
            Self::ExtensionHost => "extension_host",
            Self::TelemetryPipeline => "telemetry_pipeline",
        }
    }
}

/// Central policy model coordinating L.T.O.R security layers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SecurityPolicy {
    pub level: SecurityLevel,
    pub profile: SecurityPolicyProfile,
    pub controls: Vec<(SecurityFeature, SecurityControl)>,
}

impl SecurityPolicy {
    pub fn default_standard() -> Self {
        Self::for_level(SecurityLevel::Standard)
    }

    pub fn for_level(level: SecurityLevel) -> Self {
        Self {
            level,
            profile: profile_for_level(level),
            controls: controls_for_level(level),
        }
    }

    pub fn from_app_config(config: &AppConfig) -> Result<Self, SecurityPolicyError> {
        let level = SecurityLevel::parse(&config.security_level)?;
        let mut policy = Self::for_level(level);

        policy.profile.javascript_restriction_level =
            config.javascript_restriction_level.clone();
        policy.profile.media_devices_default = config.media_devices_default.clone();
        policy.profile.extensions_enabled = config.extensions_enabled;
        policy.profile.telemetry_enabled = config.telemetry_enabled;
        policy.profile.clearnet_fallback_allowed = config.clearnet_fallback_allowed;
        policy.profile.resumable_downloads_across_sessions =
            config.resumable_downloads_across_sessions;

        policy.validate()?;
        Ok(policy)
    }

    pub fn control_for(&self, feature: SecurityFeature) -> Option<SecurityControl> {
        self.controls
            .iter()
            .find(|(candidate, _)| *candidate == feature)
            .map(|(_, control)| *control)
    }

    pub fn planned_policy_bundle(&self) -> PlannedPolicyBundle {
        PlannedPolicyBundle {
            level: self.level,
            profile: self.profile.clone(),
            fingerprint_policy: FingerprintPolicy::for_level(self.profile.fingerprint_level),
            tracker_policy: TrackerPolicy::for_level(self.profile.tracker_level),
            isolation_policy: IsolationPolicy::for_level(self.profile.isolation_level),
            storage_policy: StoragePolicy::ephemeral_default(),
            network_policy: NetworkPolicy::tor_only_default(),
        }
    }

    pub fn surfaces_requiring_cef_integration(&self) -> Vec<SecurityIntegrationSurface> {
        SecurityIntegrationSurface::all().to_vec()
    }

    pub fn validate(&self) -> Result<(), SecurityPolicyError> {
        if self.profile.clearnet_fallback_allowed {
            return Err(SecurityPolicyError::ClearnetFallbackDisabledByDefault);
        }

        if self.profile.extensions_enabled {
            return Err(SecurityPolicyError::ExtensionsDisabledByDefault);
        }

        if self.profile.telemetry_enabled {
            return Err(SecurityPolicyError::TelemetryDisabledByDefault);
        }

        if self.profile.resumable_downloads_across_sessions {
            return Err(SecurityPolicyError::ResumableDownloadsDisabledByDefault);
        }

        if self.control_for(SecurityFeature::TorRequired) != Some(SecurityControl::Enforced) {
            return Err(SecurityPolicyError::TorRequiredByDefault);
        }

        validate_level_monotonicity()?;
        Ok(())
    }

    /// Security levels reduce risk but do not guarantee anonymity.
    pub fn privacy_claim_disclaimer(&self) -> &'static str {
        "Security levels reduce common privacy and tracking risks but do not guarantee anonymity against all adversaries."
    }

    pub fn does_not_claim_guaranteed_anonymity(&self) -> bool {
        true
    }
}

impl Default for SecurityPolicy {
    fn default() -> Self {
        Self::default_standard()
    }
}

pub fn profile_for_level(level: SecurityLevel) -> SecurityPolicyProfile {
    SecurityPolicyProfile {
        level,
        fingerprint_level: level.fingerprint_level(),
        tracker_level: level.tracker_level(),
        isolation_level: level.isolation_level(),
        javascript_restriction_level: javascript_restriction_for_level(level).to_string(),
        media_devices_default: media_devices_default_for_level(level).to_string(),
        extensions_enabled: DEFAULT_EXTENSIONS_ENABLED,
        telemetry_enabled: DEFAULT_TELEMETRY_ENABLED,
        clearnet_fallback_allowed: DEFAULT_CLEARNET_FALLBACK_ALLOWED,
        resumable_downloads_across_sessions: DEFAULT_RESUMABLE_DOWNLOADS_ACROSS_SESSIONS,
    }
}

pub fn controls_for_level(level: SecurityLevel) -> Vec<(SecurityFeature, SecurityControl)> {
    let (webgl, canvas, audio, media_devices, javascript) = match level {
        SecurityLevel::Standard => (
            SecurityControl::Restricted,
            SecurityControl::Restricted,
            SecurityControl::Restricted,
            SecurityControl::Disabled,
            SecurityControl::Allowed,
        ),
        SecurityLevel::Safer => (
            SecurityControl::Disabled,
            SecurityControl::Restricted,
            SecurityControl::Disabled,
            SecurityControl::Disabled,
            SecurityControl::Restricted,
        ),
        SecurityLevel::Safest => (
            SecurityControl::Disabled,
            SecurityControl::Disabled,
            SecurityControl::Disabled,
            SecurityControl::Disabled,
            SecurityControl::Planned,
        ),
    };

    vec![
        (SecurityFeature::TorRequired, SecurityControl::Enforced),
        (
            SecurityFeature::NoClearnetFallback,
            SecurityControl::Enforced,
        ),
        (SecurityFeature::EphemeralStorage, SecurityControl::Enforced),
        (SecurityFeature::WipeOnClose, SecurityControl::Enforced),
        (SecurityFeature::NewIdentityWipe, SecurityControl::Enforced),
        (SecurityFeature::WebRtcDisabled, SecurityControl::Disabled),
        (SecurityFeature::WebGl, webgl),
        (SecurityFeature::Canvas, canvas),
        (SecurityFeature::AudioFingerprinting, audio),
        (SecurityFeature::TrackerBlocking, SecurityControl::Enforced),
        (
            SecurityFeature::ThirdPartyCookieBlocking,
            SecurityControl::Enforced,
        ),
        (SecurityFeature::SiteIsolation, SecurityControl::Enforced),
        (SecurityFeature::MediaDevices, media_devices),
        (SecurityFeature::JavaScriptRestrictions, javascript),
        (
            SecurityFeature::DownloadsMetadataPersistenceDisabled,
            SecurityControl::Enforced,
        ),
        (
            SecurityFeature::ResumableDownloadsDisabled,
            SecurityControl::Enforced,
        ),
        (
            SecurityFeature::ExternalFilterListsDisabled,
            SecurityControl::Enforced,
        ),
        (
            SecurityFeature::ExtensionsDisabled,
            SecurityControl::Enforced,
        ),
        (
            SecurityFeature::TelemetryDisabled,
            SecurityControl::Enforced,
        ),
    ]
}

fn javascript_restriction_for_level(level: SecurityLevel) -> &'static str {
    match level {
        SecurityLevel::Standard => "standard",
        SecurityLevel::Safer => "safer",
        SecurityLevel::Safest => "safest",
    }
}

fn media_devices_default_for_level(level: SecurityLevel) -> &'static str {
    match level {
        SecurityLevel::Standard | SecurityLevel::Safer | SecurityLevel::Safest => "blocked",
    }
}

fn validate_level_monotonicity() -> Result<(), SecurityPolicyError> {
    let standard = controls_for_level(SecurityLevel::Standard);
    let safer = controls_for_level(SecurityLevel::Safer);
    let safest = controls_for_level(SecurityLevel::Safest);

    for feature in SecurityFeature::all() {
        let standard_control = control_for_feature(&standard, *feature);
        let safer_control = control_for_feature(&safer, *feature);
        let safest_control = control_for_feature(&safest, *feature);

        if !safer_control.is_at_least_as_strict_as(standard_control) {
            return Err(SecurityPolicyError::LevelOrderingViolation {
                feature: *feature,
                stricter_level: "safer",
                relaxed_control: safer_control,
                baseline_control: standard_control,
            });
        }

        if !safest_control.is_at_least_as_strict_as(safer_control) {
            return Err(SecurityPolicyError::LevelOrderingViolation {
                feature: *feature,
                stricter_level: "safest",
                relaxed_control: safest_control,
                baseline_control: safer_control,
            });
        }
    }

    Ok(())
}

fn control_for_feature(
    controls: &[(SecurityFeature, SecurityControl)],
    feature: SecurityFeature,
) -> SecurityControl {
    controls
        .iter()
        .find(|(candidate, _)| *candidate == feature)
        .map(|(_, control)| *control)
        .unwrap_or(SecurityControl::Allowed)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SecurityPolicyError {
    InvalidSecurityLevel { value: String },
    ClearnetFallbackDisabledByDefault,
    ExtensionsDisabledByDefault,
    TelemetryDisabledByDefault,
    ResumableDownloadsDisabledByDefault,
    TorRequiredByDefault,
    LevelOrderingViolation {
        feature: SecurityFeature,
        stricter_level: &'static str,
        relaxed_control: SecurityControl,
        baseline_control: SecurityControl,
    },
}

impl Display for SecurityPolicyError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidSecurityLevel { value } => {
                write!(formatter, "invalid security level: {value}")
            }
            Self::ClearnetFallbackDisabledByDefault => write!(
                formatter,
                "clear-net fallback is disabled by default"
            ),
            Self::ExtensionsDisabledByDefault => {
                write!(formatter, "extensions are disabled by default")
            }
            Self::TelemetryDisabledByDefault => {
                write!(formatter, "telemetry is disabled by default")
            }
            Self::ResumableDownloadsDisabledByDefault => write!(
                formatter,
                "resumable downloads across sessions are disabled by default"
            ),
            Self::TorRequiredByDefault => {
                write!(formatter, "Tor must be required by default")
            }
            Self::LevelOrderingViolation {
                feature,
                stricter_level,
                relaxed_control,
                baseline_control,
            } => write!(
                formatter,
                "{stricter_level} must not relax {} from {baseline_control:?} to {relaxed_control:?}",
                feature.label()
            ),
        }
    }
}

impl std::error::Error for SecurityPolicyError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_security_level_is_standard() {
        let policy = SecurityPolicy::default();

        assert_eq!(policy.level, SecurityLevel::Standard);
        assert!(policy.validate().is_ok());
    }

    #[test]
    fn standard_enables_tor_and_no_persistence_basics() {
        let policy = SecurityPolicy::default_standard();
        let bundle = policy.planned_policy_bundle();

        assert_eq!(
            policy.control_for(SecurityFeature::TorRequired),
            Some(SecurityControl::Enforced)
        );
        assert_eq!(
            policy.control_for(SecurityFeature::NoClearnetFallback),
            Some(SecurityControl::Enforced)
        );
        assert_eq!(
            policy.control_for(SecurityFeature::EphemeralStorage),
            Some(SecurityControl::Enforced)
        );
        assert_eq!(
            policy.control_for(SecurityFeature::WipeOnClose),
            Some(SecurityControl::Enforced)
        );
        assert!(bundle.network_policy.tor_required);
        assert!(!bundle.network_policy.clearnet_fallback_allowed);
        assert!(bundle.storage_policy.wipe_on_close);
        assert!(!bundle.storage_policy.persist_history);
    }

    #[test]
    fn safer_is_stricter_than_standard() {
        let standard = SecurityPolicy::for_level(SecurityLevel::Standard);
        let safer = SecurityPolicy::for_level(SecurityLevel::Safer);

        assert!(
            safer
                .control_for(SecurityFeature::WebGl)
                .unwrap()
                .is_at_least_as_strict_as(standard.control_for(SecurityFeature::WebGl).unwrap())
        );
        assert!(
            safer
                .control_for(SecurityFeature::AudioFingerprinting)
                .unwrap()
                .is_at_least_as_strict_as(
                    standard
                        .control_for(SecurityFeature::AudioFingerprinting)
                        .unwrap()
                )
        );
        assert_eq!(
            safer.profile.tracker_level,
            TrackerProtectionLevel::Aggressive
        );
        assert_eq!(safer.profile.isolation_level, IsolationLevel::Strict);
    }

    #[test]
    fn safest_is_stricter_than_safer() {
        let safer = SecurityPolicy::for_level(SecurityLevel::Safer);
        let safest = SecurityPolicy::for_level(SecurityLevel::Safest);

        assert!(
            safest
                .control_for(SecurityFeature::Canvas)
                .unwrap()
                .is_at_least_as_strict_as(safer.control_for(SecurityFeature::Canvas).unwrap())
        );
        assert!(
            safest
                .control_for(SecurityFeature::JavaScriptRestrictions)
                .unwrap()
                .is_at_least_as_strict_as(
                    safer
                        .control_for(SecurityFeature::JavaScriptRestrictions)
                        .unwrap()
                )
        );
        assert_eq!(
            safest.profile.fingerprint_level,
            FingerprintProtectionLevel::Safest
        );
        assert_eq!(safest.profile.isolation_level, IsolationLevel::Maximum);
    }

    #[test]
    fn extensions_disabled_by_default() {
        let policy = SecurityPolicy::default();

        assert!(!policy.profile.extensions_enabled);
        assert_eq!(
            policy.control_for(SecurityFeature::ExtensionsDisabled),
            Some(SecurityControl::Enforced)
        );
    }

    #[test]
    fn telemetry_disabled_by_default() {
        let policy = SecurityPolicy::default();

        assert!(!policy.profile.telemetry_enabled);
        assert_eq!(
            policy.control_for(SecurityFeature::TelemetryDisabled),
            Some(SecurityControl::Enforced)
        );
    }

    #[test]
    fn resumable_downloads_across_sessions_disabled_by_default() {
        let policy = SecurityPolicy::default();

        assert!(!policy.profile.resumable_downloads_across_sessions);
        assert_eq!(
            policy.control_for(SecurityFeature::ResumableDownloadsDisabled),
            Some(SecurityControl::Enforced)
        );
    }

    #[test]
    fn policy_does_not_claim_guaranteed_anonymity() {
        let policy = SecurityPolicy::default();

        assert!(policy.does_not_claim_guaranteed_anonymity());
        assert!(policy
            .privacy_claim_disclaimer()
            .contains("does not guarantee anonymity"));
    }

    #[test]
    fn policy_can_be_built_from_app_config() {
        let config = AppConfig::default();
        let policy =
            SecurityPolicy::from_app_config(&config).expect("default app config should map cleanly");

        assert_eq!(policy.level, SecurityLevel::Standard);
    }

    #[test]
    fn planned_policy_bundle_coordinates_sub_policies() {
        let policy = SecurityPolicy::for_level(SecurityLevel::Safer);
        let bundle = policy.planned_policy_bundle();

        assert_eq!(
            bundle.fingerprint_policy.level,
            FingerprintProtectionLevel::Safer
        );
        assert_eq!(bundle.tracker_policy.level, TrackerProtectionLevel::Aggressive);
        assert_eq!(bundle.isolation_policy.level, IsolationLevel::Strict);
    }

    #[test]
    fn surfaces_requiring_cef_integration_are_documented() {
        let policy = SecurityPolicy::default();

        assert_eq!(
            policy.surfaces_requiring_cef_integration().len(),
            SecurityIntegrationSurface::all().len()
        );
    }
}
