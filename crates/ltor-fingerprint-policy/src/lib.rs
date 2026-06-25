use std::fmt::{Display, Formatter};

use ltor_core::{
    AppConfig, DEFAULT_FINGERPRINT_PROTECTION_LEVEL, DEFAULT_NORMALIZED_LANGUAGE,
    DEFAULT_NORMALIZED_TIMEZONE, DEFAULT_WEBRTC_ENABLED,
};

/// How aggressively L.T.O.R constrains a fingerprinting surface.
///
/// Ordering is intentional: lower values are stricter. Policy code uses this to
/// verify that Safer and Safest never relax controls below Standard.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum FingerprintControl {
    Disabled,
    Restricted,
    Normalized,
    Allowed,
}

impl FingerprintControl {
    pub fn is_at_least_as_strict_as(self, other: Self) -> bool {
        self <= other
    }
}

/// Browser APIs and renderer surfaces that commonly contribute to fingerprinting.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FingerprintSurface {
    WebRtc,
    WebGl,
    Canvas,
    Audio,
    Timezone,
    Language,
    UserAgent,
    Fonts,
    ScreenSize,
    WindowSize,
    HardwareConcurrency,
    DeviceMemory,
    MediaDevices,
    PermissionsApi,
    BatteryStatus,
    NavigatorProperties,
}

impl FingerprintSurface {
    pub fn all() -> &'static [Self] {
        &[
            Self::WebRtc,
            Self::WebGl,
            Self::Canvas,
            Self::Audio,
            Self::Timezone,
            Self::Language,
            Self::UserAgent,
            Self::Fonts,
            Self::ScreenSize,
            Self::WindowSize,
            Self::HardwareConcurrency,
            Self::DeviceMemory,
            Self::MediaDevices,
            Self::PermissionsApi,
            Self::BatteryStatus,
            Self::NavigatorProperties,
        ]
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::WebRtc => "webrtc",
            Self::WebGl => "webgl",
            Self::Canvas => "canvas",
            Self::Audio => "audio",
            Self::Timezone => "timezone",
            Self::Language => "language",
            Self::UserAgent => "user_agent",
            Self::Fonts => "fonts",
            Self::ScreenSize => "screen_size",
            Self::WindowSize => "window_size",
            Self::HardwareConcurrency => "hardware_concurrency",
            Self::DeviceMemory => "device_memory",
            Self::MediaDevices => "media_devices",
            Self::PermissionsApi => "permissions_api",
            Self::BatteryStatus => "battery_status",
            Self::NavigatorProperties => "navigator_properties",
        }
    }

    pub fn requires_cef_integration(self) -> bool {
        true
    }
}

/// Security slider levels modeled after common Tor Browser semantics.
///
/// L.T.O.R aims to keep users in a common, low-entropy group rather than
/// inventing bespoke per-user settings that could themselves become identifiers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FingerprintProtectionLevel {
    Standard,
    Safer,
    Safest,
}

impl FingerprintProtectionLevel {
    pub fn parse(value: &str) -> Result<Self, FingerprintPolicyError> {
        match value.trim().to_ascii_lowercase().as_str() {
            "standard" => Ok(Self::Standard),
            "safer" => Ok(Self::Safer),
            "safest" => Ok(Self::Safest),
            other => Err(FingerprintPolicyError::InvalidProtectionLevel {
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
}

/// Whether a planned control is already enforced or still needs CEF/Chromium work.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CefIntegrationStatus {
    Planned,
}

/// A single surface control with the normalized value CEF integration should aim for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlannedControl {
    pub surface: FingerprintSurface,
    pub control: FingerprintControl,
    pub normalized_value: Option<String>,
    pub cef_integration: CefIntegrationStatus,
    pub integration_note: &'static str,
}

/// Policy model for browser fingerprint resistance.
///
/// This crate describes intended controls only. It does not configure CEF yet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FingerprintPolicy {
    pub level: FingerprintProtectionLevel,
    pub controls: Vec<(FingerprintSurface, FingerprintControl)>,
}

impl FingerprintPolicy {
    pub fn privacy_preserving_default() -> Self {
        Self::for_level(FingerprintProtectionLevel::Standard)
    }

    pub fn for_level(level: FingerprintProtectionLevel) -> Self {
        Self {
            level,
            controls: controls_for_level(level),
        }
    }

    pub fn from_app_config(config: &AppConfig) -> Result<Self, FingerprintPolicyError> {
        let mut policy = Self::from_protection_level_string(&config.fingerprint_protection_level)?;

        if config.webrtc_enabled {
            return Err(FingerprintPolicyError::WebRtcMustStayDisabled);
        }

        policy.validate()?;
        Ok(policy)
    }

    pub fn from_protection_level_string(value: &str) -> Result<Self, FingerprintPolicyError> {
        let level = FingerprintProtectionLevel::parse(value)?;
        Ok(Self::for_level(level))
    }

    pub fn control_for(&self, surface: FingerprintSurface) -> Option<FingerprintControl> {
        self.controls
            .iter()
            .find(|(candidate, _)| *candidate == surface)
            .map(|(_, control)| *control)
    }

    pub fn planned_controls(&self) -> Vec<PlannedControl> {
        self.controls
            .iter()
            .map(|(surface, control)| PlannedControl {
                surface: *surface,
                control: *control,
                normalized_value: normalized_value_for_surface(*surface, *control),
                cef_integration: CefIntegrationStatus::Planned,
                integration_note: cef_integration_note(*surface),
            })
            .collect()
    }

    pub fn surfaces_requiring_cef_integration(&self) -> Vec<FingerprintSurface> {
        FingerprintSurface::all()
            .iter()
            .copied()
            .filter(|surface| surface.requires_cef_integration())
            .collect()
    }

    pub fn validate(&self) -> Result<(), FingerprintPolicyError> {
        if self.control_for(FingerprintSurface::WebRtc) == Some(FingerprintControl::Allowed) {
            return Err(FingerprintPolicyError::WebRtcMustStayDisabled);
        }

        if self
            .control_for(FingerprintSurface::MediaDevices)
            .is_some_and(|control| control == FingerprintControl::Allowed)
        {
            return Err(FingerprintPolicyError::MediaDevicesBlockedByDefault);
        }

        validate_common_group_alignment(self)?;
        validate_level_monotonicity()?;

        Ok(())
    }

    /// L.T.O.R reduces fingerprinting risk but does not claim guaranteed anonymity.
    pub fn privacy_claim_disclaimer(&self) -> &'static str {
        "Fingerprint resistance reduces identifying browser surface area but does not guarantee anonymity against all adversaries."
    }

    pub fn does_not_claim_guaranteed_anonymity(&self) -> bool {
        true
    }
}

impl Default for FingerprintPolicy {
    fn default() -> Self {
        Self::privacy_preserving_default()
    }
}

pub fn controls_for_level(
    level: FingerprintProtectionLevel,
) -> Vec<(FingerprintSurface, FingerprintControl)> {
    match level {
        FingerprintProtectionLevel::Standard => vec![
            (FingerprintSurface::WebRtc, FingerprintControl::Disabled),
            (FingerprintSurface::WebGl, FingerprintControl::Restricted),
            (FingerprintSurface::Canvas, FingerprintControl::Restricted),
            (FingerprintSurface::Audio, FingerprintControl::Restricted),
            (FingerprintSurface::Timezone, FingerprintControl::Normalized),
            (FingerprintSurface::Language, FingerprintControl::Normalized),
            (
                FingerprintSurface::UserAgent,
                FingerprintControl::Normalized,
            ),
            (FingerprintSurface::Fonts, FingerprintControl::Restricted),
            (
                FingerprintSurface::ScreenSize,
                FingerprintControl::Normalized,
            ),
            (
                FingerprintSurface::WindowSize,
                FingerprintControl::Normalized,
            ),
            (
                FingerprintSurface::HardwareConcurrency,
                FingerprintControl::Normalized,
            ),
            (
                FingerprintSurface::DeviceMemory,
                FingerprintControl::Normalized,
            ),
            (
                FingerprintSurface::MediaDevices,
                FingerprintControl::Disabled,
            ),
            (
                FingerprintSurface::PermissionsApi,
                FingerprintControl::Restricted,
            ),
            (
                FingerprintSurface::BatteryStatus,
                FingerprintControl::Disabled,
            ),
            (
                FingerprintSurface::NavigatorProperties,
                FingerprintControl::Restricted,
            ),
        ],
        FingerprintProtectionLevel::Safer => vec![
            (FingerprintSurface::WebRtc, FingerprintControl::Disabled),
            (FingerprintSurface::WebGl, FingerprintControl::Disabled),
            (FingerprintSurface::Canvas, FingerprintControl::Restricted),
            (FingerprintSurface::Audio, FingerprintControl::Disabled),
            (FingerprintSurface::Timezone, FingerprintControl::Normalized),
            (FingerprintSurface::Language, FingerprintControl::Normalized),
            (
                FingerprintSurface::UserAgent,
                FingerprintControl::Normalized,
            ),
            (FingerprintSurface::Fonts, FingerprintControl::Disabled),
            (
                FingerprintSurface::ScreenSize,
                FingerprintControl::Normalized,
            ),
            (
                FingerprintSurface::WindowSize,
                FingerprintControl::Normalized,
            ),
            (
                FingerprintSurface::HardwareConcurrency,
                FingerprintControl::Normalized,
            ),
            (
                FingerprintSurface::DeviceMemory,
                FingerprintControl::Normalized,
            ),
            (
                FingerprintSurface::MediaDevices,
                FingerprintControl::Disabled,
            ),
            (
                FingerprintSurface::PermissionsApi,
                FingerprintControl::Disabled,
            ),
            (
                FingerprintSurface::BatteryStatus,
                FingerprintControl::Disabled,
            ),
            (
                FingerprintSurface::NavigatorProperties,
                FingerprintControl::Restricted,
            ),
        ],
        FingerprintProtectionLevel::Safest => vec![
            (FingerprintSurface::WebRtc, FingerprintControl::Disabled),
            (FingerprintSurface::WebGl, FingerprintControl::Disabled),
            (FingerprintSurface::Canvas, FingerprintControl::Disabled),
            (FingerprintSurface::Audio, FingerprintControl::Disabled),
            (FingerprintSurface::Timezone, FingerprintControl::Normalized),
            (FingerprintSurface::Language, FingerprintControl::Normalized),
            (
                FingerprintSurface::UserAgent,
                FingerprintControl::Normalized,
            ),
            (FingerprintSurface::Fonts, FingerprintControl::Disabled),
            (
                FingerprintSurface::ScreenSize,
                FingerprintControl::Normalized,
            ),
            (
                FingerprintSurface::WindowSize,
                FingerprintControl::Normalized,
            ),
            (
                FingerprintSurface::HardwareConcurrency,
                FingerprintControl::Normalized,
            ),
            (
                FingerprintSurface::DeviceMemory,
                FingerprintControl::Normalized,
            ),
            (
                FingerprintSurface::MediaDevices,
                FingerprintControl::Disabled,
            ),
            (
                FingerprintSurface::PermissionsApi,
                FingerprintControl::Disabled,
            ),
            (
                FingerprintSurface::BatteryStatus,
                FingerprintControl::Disabled,
            ),
            (
                FingerprintSurface::NavigatorProperties,
                FingerprintControl::Disabled,
            ),
        ],
    }
}

fn normalized_value_for_surface(
    surface: FingerprintSurface,
    control: FingerprintControl,
) -> Option<String> {
    if control != FingerprintControl::Normalized {
        return None;
    }

    match surface {
        FingerprintSurface::Timezone => Some(DEFAULT_NORMALIZED_TIMEZONE.to_string()),
        FingerprintSurface::Language => Some(DEFAULT_NORMALIZED_LANGUAGE.to_string()),
        FingerprintSurface::UserAgent => Some(DEFAULT_NORMALIZED_USER_AGENT.to_string()),
        FingerprintSurface::ScreenSize => Some(DEFAULT_SCREEN_BUCKET.to_string()),
        FingerprintSurface::WindowSize => Some(DEFAULT_WINDOW_LETTERBOX_BUCKET.to_string()),
        FingerprintSurface::HardwareConcurrency => {
            Some(DEFAULT_NORMALIZED_HARDWARE_CONCURRENCY.to_string())
        }
        FingerprintSurface::DeviceMemory => Some(DEFAULT_NORMALIZED_DEVICE_MEMORY_GB.to_string()),
        _ => None,
    }
}

fn cef_integration_note(surface: FingerprintSurface) -> &'static str {
    match surface {
        FingerprintSurface::WebRtc => {
            "Disable peer connection and media device IP leak paths in Chromium flags and permissions."
        }
        FingerprintSurface::WebGl => {
            "Constrain WebGL vendor/renderer reporting and block high-entropy shader probes where possible."
        }
        FingerprintSurface::Canvas => {
            "Apply canvas readback noise or permission gating consistent with the chosen protection level."
        }
        FingerprintSurface::Audio => {
            "Reduce audio context fingerprint entropy through processing constraints or blocking."
        }
        FingerprintSurface::Timezone => {
            "Force reported timezone to the normalized UTC value for JavaScript and Intl APIs."
        }
        FingerprintSurface::Language => {
            "Normalize navigator.language and Accept-Language to the stable default locale."
        }
        FingerprintSurface::UserAgent => {
            "Serve a common, version-bucketed user agent string shared across the user cohort."
        }
        FingerprintSurface::Fonts => {
            "Limit font enumeration to a common system font set for the target platform."
        }
        FingerprintSurface::ScreenSize => {
            "Report bucketed screen metrics instead of exact monitor dimensions."
        }
        FingerprintSurface::WindowSize => {
            "Apply letterboxing or viewport buckets so inner/outer window metrics align with the cohort."
        }
        FingerprintSurface::HardwareConcurrency => {
            "Normalize navigator.hardwareConcurrency to a common bucket value."
        }
        FingerprintSurface::DeviceMemory => {
            "Normalize navigator.deviceMemory to a common bucket value when exposed."
        }
        FingerprintSurface::MediaDevices => {
            "Block enumerateDevices and permission prompts unless an explicit future policy enables them."
        }
        FingerprintSurface::PermissionsApi => {
            "Restrict Permissions API responses to coarse, cohort-consistent states."
        }
        FingerprintSurface::BatteryStatus => {
            "Disable Battery Status API exposure where Chromium still allows it."
        }
        FingerprintSurface::NavigatorProperties => {
            "Normalize or restrict high-entropy navigator properties such as platform and plugins."
        }
    }
}

fn validate_common_group_alignment(
    policy: &FingerprintPolicy,
) -> Result<(), FingerprintPolicyError> {
    if policy.control_for(FingerprintSurface::UserAgent) == Some(FingerprintControl::Allowed) {
        return Err(FingerprintPolicyError::UniquelyIdentifyingConfiguration {
            surface: FingerprintSurface::UserAgent,
            reason: "custom user agent strings can single users out of the common cohort",
        });
    }

    if policy.control_for(FingerprintSurface::Timezone) == Some(FingerprintControl::Allowed) {
        return Err(FingerprintPolicyError::UniquelyIdentifyingConfiguration {
            surface: FingerprintSurface::Timezone,
            reason: "raw timezone exposure increases cross-site linkability",
        });
    }

    Ok(())
}

fn validate_level_monotonicity() -> Result<(), FingerprintPolicyError> {
    let standard = FingerprintPolicy::for_level(FingerprintProtectionLevel::Standard);
    let safer = FingerprintPolicy::for_level(FingerprintProtectionLevel::Safer);
    let safest = FingerprintPolicy::for_level(FingerprintProtectionLevel::Safest);

    for surface in FingerprintSurface::all() {
        let standard_control = standard
            .control_for(*surface)
            .expect("standard policy must define every surface");
        let safer_control = safer
            .control_for(*surface)
            .expect("safer policy must define every surface");
        let safest_control = safest
            .control_for(*surface)
            .expect("safest policy must define every surface");

        if !safer_control.is_at_least_as_strict_as(standard_control) {
            return Err(FingerprintPolicyError::LevelOrderingViolation {
                surface: *surface,
                stricter_level: "safer",
                relaxed_control: safer_control,
                baseline_control: standard_control,
            });
        }

        if !safest_control.is_at_least_as_strict_as(safer_control) {
            return Err(FingerprintPolicyError::LevelOrderingViolation {
                surface: *surface,
                stricter_level: "safest",
                relaxed_control: safest_control,
                baseline_control: safer_control,
            });
        }
    }

    Ok(())
}

pub const DEFAULT_NORMALIZED_USER_AGENT: &str =
    "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36";
pub const DEFAULT_SCREEN_BUCKET: &str = "1366x768";
pub const DEFAULT_WINDOW_LETTERBOX_BUCKET: &str = "1000x600-inner-letterboxed";
pub const DEFAULT_NORMALIZED_HARDWARE_CONCURRENCY: &str = "4";
pub const DEFAULT_NORMALIZED_DEVICE_MEMORY_GB: &str = "8";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FingerprintPolicyError {
    WebRtcMustStayDisabled,
    MediaDevicesBlockedByDefault,
    InvalidProtectionLevel {
        value: String,
    },
    UniquelyIdentifyingConfiguration {
        surface: FingerprintSurface,
        reason: &'static str,
    },
    LevelOrderingViolation {
        surface: FingerprintSurface,
        stricter_level: &'static str,
        relaxed_control: FingerprintControl,
        baseline_control: FingerprintControl,
    },
}

impl Display for FingerprintPolicyError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::WebRtcMustStayDisabled => {
                write!(formatter, "WebRTC must stay disabled in the default fingerprint policy")
            }
            Self::MediaDevicesBlockedByDefault => write!(
                formatter,
                "media devices must stay blocked unless an explicit future policy enables them"
            ),
            Self::InvalidProtectionLevel { value } => {
                write!(formatter, "invalid fingerprint protection level: {value}")
            }
            Self::UniquelyIdentifyingConfiguration { surface, reason } => write!(
                formatter,
                "{} would create a uniquely identifying configuration: {reason}",
                surface.label()
            ),
            Self::LevelOrderingViolation {
                surface,
                stricter_level,
                relaxed_control,
                baseline_control,
            } => write!(
                formatter,
                "{stricter_level} must not relax {} from {baseline_control:?} to {relaxed_control:?}",
                surface.label()
            ),
        }
    }
}

impl std::error::Error for FingerprintPolicyError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_policy_is_privacy_preserving() {
        let policy = FingerprintPolicy::default();

        assert_eq!(policy.level, FingerprintProtectionLevel::Standard);
        assert_eq!(
            policy.control_for(FingerprintSurface::WebRtc),
            Some(FingerprintControl::Disabled)
        );
        assert_eq!(
            policy.control_for(FingerprintSurface::WebGl),
            Some(FingerprintControl::Restricted)
        );
        assert_eq!(
            policy.control_for(FingerprintSurface::Canvas),
            Some(FingerprintControl::Restricted)
        );
        assert_eq!(
            policy.control_for(FingerprintSurface::Audio),
            Some(FingerprintControl::Restricted)
        );
        assert_eq!(
            policy.control_for(FingerprintSurface::Fonts),
            Some(FingerprintControl::Restricted)
        );
        assert!(policy.validate().is_ok());
    }

    #[test]
    fn default_policy_disables_webrtc() {
        let policy = FingerprintPolicy::default();

        assert_eq!(
            policy.control_for(FingerprintSurface::WebRtc),
            Some(FingerprintControl::Disabled)
        );
        assert!(!DEFAULT_WEBRTC_ENABLED);
    }

    #[test]
    fn default_policy_normalizes_timezone() {
        let policy = FingerprintPolicy::default();
        let planned = policy.planned_controls();
        let timezone = planned
            .iter()
            .find(|control| control.surface == FingerprintSurface::Timezone)
            .expect("timezone control should exist");

        assert_eq!(timezone.control, FingerprintControl::Normalized);
        assert_eq!(
            timezone.normalized_value.as_deref(),
            Some(DEFAULT_NORMALIZED_TIMEZONE)
        );
    }

    #[test]
    fn default_policy_blocks_media_devices() {
        let policy = FingerprintPolicy::default();

        assert_eq!(
            policy.control_for(FingerprintSurface::MediaDevices),
            Some(FingerprintControl::Disabled)
        );
    }

    #[test]
    fn levels_become_stricter_from_standard_to_safest() {
        let standard = FingerprintPolicy::for_level(FingerprintProtectionLevel::Standard);
        let safer = FingerprintPolicy::for_level(FingerprintProtectionLevel::Safer);
        let safest = FingerprintPolicy::for_level(FingerprintProtectionLevel::Safest);

        for surface in FingerprintSurface::all() {
            let standard_control = standard.control_for(*surface).unwrap();
            let safer_control = safer.control_for(*surface).unwrap();
            let safest_control = safest.control_for(*surface).unwrap();

            assert!(
                safer_control.is_at_least_as_strict_as(standard_control),
                "{:?} should be at least as strict in safer mode",
                surface
            );
            assert!(
                safest_control.is_at_least_as_strict_as(safer_control),
                "{:?} should be at least as strict in safest mode",
                surface
            );
        }

        assert!(standard.validate().is_ok());
        assert!(safer.validate().is_ok());
        assert!(safest.validate().is_ok());
    }

    #[test]
    fn policy_does_not_claim_guaranteed_anonymity() {
        let policy = FingerprintPolicy::default();

        assert!(policy.does_not_claim_guaranteed_anonymity());
        assert!(policy
            .privacy_claim_disclaimer()
            .contains("does not guarantee anonymity"));
    }

    #[test]
    fn planned_controls_cover_all_surfaces() {
        let policy = FingerprintPolicy::default();
        let planned = policy.planned_controls();

        assert_eq!(planned.len(), FingerprintSurface::all().len());
        assert_eq!(
            policy.surfaces_requiring_cef_integration().len(),
            FingerprintSurface::all().len()
        );
        assert!(planned
            .iter()
            .all(|control| control.cef_integration == CefIntegrationStatus::Planned));
    }

    #[test]
    fn default_language_is_stable_en_us() {
        let policy = FingerprintPolicy::default();
        let language = policy
            .planned_controls()
            .into_iter()
            .find(|control| control.surface == FingerprintSurface::Language)
            .expect("language control should exist");

        assert_eq!(language.control, FingerprintControl::Normalized);
        assert_eq!(
            language.normalized_value.as_deref(),
            Some(DEFAULT_NORMALIZED_LANGUAGE)
        );
    }

    #[test]
    fn policy_can_be_built_from_app_config() {
        let config = AppConfig::default();
        let policy = FingerprintPolicy::from_app_config(&config)
            .expect("default app config should map to fingerprint policy");

        assert_eq!(policy, FingerprintPolicy::default());
    }

    #[test]
    fn protection_level_parsing_matches_defaults() {
        let parsed =
            FingerprintPolicy::from_protection_level_string(DEFAULT_FINGERPRINT_PROTECTION_LEVEL)
                .expect("default protection level should parse");

        assert_eq!(parsed, FingerprintPolicy::default());
    }

    #[test]
    fn window_size_uses_letterbox_bucket_by_default() {
        let policy = FingerprintPolicy::default();
        let window = policy
            .planned_controls()
            .into_iter()
            .find(|control| control.surface == FingerprintSurface::WindowSize)
            .expect("window size control should exist");

        assert_eq!(window.control, FingerprintControl::Normalized);
        assert_eq!(
            window.normalized_value.as_deref(),
            Some(DEFAULT_WINDOW_LETTERBOX_BUCKET)
        );
    }
}
