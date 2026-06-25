//! CEF/Chromium fingerprint runtime preferences scaffold — CI-safe planning only.

use ltor_core::{load_default_policy, text_avoids_guaranteed_anonymity_claims};
use ltor_fingerprint_policy::{FingerprintControl, FingerprintPolicy, FingerprintSurface};
use ltor_security_policy::{SecurityLevel, SecurityPolicy};
use serde::{Deserialize, Serialize};

use crate::{wire_local_tor_readiness, NativeBridgeError};

pub const DEFAULT_FINGERPRINT_RUNTIME_PREFERENCES_RELATIVE_PATH: &str =
    "apps/desktop/native/generated/fingerprint_runtime_preferences.json";

/// Runtime enforcement phase for fingerprint preferences.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FingerprintRuntimeEnforcementPhase {
    PolicyPlanned,
    PreferenceScaffoldPresent,
    RuntimeEnforcementActive,
    NotCompleteProtection,
}

impl FingerprintRuntimeEnforcementPhase {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::PolicyPlanned => "policy_planned",
            Self::PreferenceScaffoldPresent => "preference_scaffold_present",
            Self::RuntimeEnforcementActive => "runtime_enforcement_active",
            Self::NotCompleteProtection => "not_complete_protection",
        }
    }
}

/// Summary for JSON bridges, integration reports, and local demos.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FingerprintRuntimePreferencesSummary {
    pub fingerprint_mode: String,
    pub security_level: String,
    pub webrtc_policy: String,
    pub media_devices_policy: String,
    pub geolocation_policy: String,
    pub notifications_policy: String,
    pub clipboard_policy: String,
    pub canvas_policy: String,
    pub webgl_policy: String,
    pub language_policy: String,
    pub timezone_policy: String,
    pub user_agent_policy: String,
    pub hardware_concurrency_policy: String,
    pub device_memory_policy: String,
    pub fonts_policy: String,
    pub fingerprint_surface_reduction_enabled: bool,
    pub complete_protection_claimed: bool,
    pub policy_planned: bool,
    pub preference_scaffold_present: bool,
    pub runtime_enforcement_active: bool,
    pub enforcement_phase: String,
    pub placeholder_only: bool,
    pub tor_readiness_state: String,
    pub tor_can_browse: bool,
    pub browsing_locked: bool,
    pub intended_disable_webrtc_flag: String,
    pub intended_webgl_policy_flag: String,
    pub intended_timezone_override: String,
    pub intended_language_override: String,
}

impl FingerprintRuntimePreferencesSummary {
    pub fn avoids_unsafe_wording(&self) -> bool {
        !self.complete_protection_claimed
            && text_avoids_guaranteed_anonymity_claims(&self.enforcement_phase)
    }
}

/// Builds fingerprint runtime preference plans for local CEF demos and integration.
pub struct FingerprintRuntimePreferencesAdapter {
    fingerprint_policy: FingerprintPolicy,
    security_policy: SecurityPolicy,
    tor_readiness_state: String,
    tor_can_browse: bool,
}

impl FingerprintRuntimePreferencesAdapter {
    pub fn from_wired_local_readiness() -> Result<Self, NativeBridgeError> {
        let (readiness, _tor_status) = wire_local_tor_readiness()?;
        Self::from_components(readiness.readiness_state, readiness.can_browse)
    }

    pub fn from_components(
        tor_readiness_state: String,
        tor_can_browse: bool,
    ) -> Result<Self, NativeBridgeError> {
        let app = load_default_policy().map_err(NativeBridgeError::from_policy_loader)?;
        let fingerprint_policy = FingerprintPolicy::from_app_config(&app.config)
            .map_err(|error| NativeBridgeError::session(error.to_string()))?;
        let security_policy = SecurityPolicy::from_app_config(&app.config)
            .map_err(|error| NativeBridgeError::session(error.to_string()))?;

        Ok(Self {
            fingerprint_policy,
            security_policy,
            tor_readiness_state,
            tor_can_browse,
        })
    }

    pub fn default_placeholder_summary(
    ) -> Result<FingerprintRuntimePreferencesSummary, NativeBridgeError> {
        Ok(Self::from_wired_local_readiness()?.build_summary())
    }

    pub fn build_summary(&self) -> FingerprintRuntimePreferencesSummary {
        let control = |surface: FingerprintSurface| {
            self.fingerprint_policy
                .control_for(surface)
                .map(control_as_policy_label)
                .unwrap_or("restricted")
        };

        let webrtc = control(FingerprintSurface::WebRtc);
        let media_devices = control(FingerprintSurface::MediaDevices);
        let canvas = control(FingerprintSurface::Canvas);
        let webgl = control(FingerprintSurface::WebGl);
        let language = control(FingerprintSurface::Language);
        let timezone = control(FingerprintSurface::Timezone);
        let user_agent = control(FingerprintSurface::UserAgent);
        let hardware = control(FingerprintSurface::HardwareConcurrency);
        let device_memory = control(FingerprintSurface::DeviceMemory);
        let fonts = control(FingerprintSurface::Fonts);

        FingerprintRuntimePreferencesSummary {
            fingerprint_mode: self.fingerprint_policy.level.as_str().to_string(),
            security_level: self.security_policy.level.as_str().to_string(),
            webrtc_policy: webrtc.to_string(),
            media_devices_policy: media_devices.to_string(),
            geolocation_policy: sensitive_permission_policy_label().to_string(),
            notifications_policy: sensitive_permission_policy_label().to_string(),
            clipboard_policy: "deferred_placeholder".to_string(),
            canvas_policy: canvas.to_string(),
            webgl_policy: webgl.to_string(),
            language_policy: language.to_string(),
            timezone_policy: timezone.to_string(),
            user_agent_policy: user_agent.to_string(),
            hardware_concurrency_policy: hardware.to_string(),
            device_memory_policy: device_memory.to_string(),
            fonts_policy: fonts.to_string(),
            fingerprint_surface_reduction_enabled: surface_reduction_enabled(
                &self.fingerprint_policy,
            ),
            complete_protection_claimed: false,
            policy_planned: true,
            preference_scaffold_present: true,
            runtime_enforcement_active: false,
            enforcement_phase: FingerprintRuntimeEnforcementPhase::NotCompleteProtection
                .as_str()
                .to_string(),
            placeholder_only: true,
            tor_readiness_state: self.tor_readiness_state.clone(),
            tor_can_browse: self.tor_can_browse,
            browsing_locked: !self.tor_can_browse,
            intended_disable_webrtc_flag: "--disable-webrtc".to_string(),
            intended_webgl_policy_flag: format!("webgl_policy={webgl}"),
            intended_timezone_override: "UTC".to_string(),
            intended_language_override: "en-US".to_string(),
        }
    }

    pub fn format_local_demo_report(&self) -> String {
        let summary = self.build_summary();
        let mut output = String::new();
        output.push_str("L.T.O.R fingerprint runtime preferences report\n");
        output.push_str("Experimental prototype — does not guarantee anonymity.\n");
        output.push_str(
            "Preference scaffold reduces fingerprinting surface; not complete protection.\n\n",
        );

        output.push_str("== Protection profile ==\n");
        output.push_str(&format!(
            "  fingerprint_mode: {}\n",
            summary.fingerprint_mode
        ));
        output.push_str(&format!("  security_level: {}\n", summary.security_level));
        output.push_str(&format!(
            "  fingerprint_surface_reduction_enabled: {}\n",
            summary.fingerprint_surface_reduction_enabled
        ));
        output.push_str(&format!(
            "  complete_protection_claimed: {}\n",
            summary.complete_protection_claimed
        ));
        output.push_str(&format!(
            "  enforcement_phase: {}\n",
            summary.enforcement_phase
        ));
        output.push_str(&format!(
            "  runtime_enforcement_active: {}\n\n",
            summary.runtime_enforcement_active
        ));

        output.push_str("== Planned preferences ==\n");
        output.push_str(&format!("  webrtc_policy: {}\n", summary.webrtc_policy));
        output.push_str(&format!(
            "  media_devices_policy: {}\n",
            summary.media_devices_policy
        ));
        output.push_str(&format!(
            "  geolocation_policy: {}\n",
            summary.geolocation_policy
        ));
        output.push_str(&format!(
            "  notifications_policy: {}\n",
            summary.notifications_policy
        ));
        output.push_str(&format!(
            "  clipboard_policy: {}\n",
            summary.clipboard_policy
        ));
        output.push_str(&format!("  canvas_policy: {}\n", summary.canvas_policy));
        output.push_str(&format!("  webgl_policy: {}\n", summary.webgl_policy));
        output.push_str(&format!("  language_policy: {}\n", summary.language_policy));
        output.push_str(&format!("  timezone_policy: {}\n", summary.timezone_policy));
        output.push_str(&format!(
            "  user_agent_policy: {}\n",
            summary.user_agent_policy
        ));
        output.push_str(&format!(
            "  hardware_concurrency_policy: {}\n",
            summary.hardware_concurrency_policy
        ));
        output.push_str(&format!(
            "  device_memory_policy: {}\n",
            summary.device_memory_policy
        ));
        output.push_str(&format!("  fonts_policy: {}\n\n", summary.fonts_policy));

        output.push_str("== Readiness (does not grant fingerprint features) ==\n");
        output.push_str(&format!(
            "  tor_readiness_state: {}\n",
            summary.tor_readiness_state
        ));
        output.push_str(&format!("  tor_can_browse: {}\n", summary.tor_can_browse));
        output.push_str(&format!(
            "  browsing_locked: {}\n\n",
            summary.browsing_locked
        ));

        output.push_str("== Intended CEF/Chromium settings (not applied yet) ==\n");
        output.push_str(&format!(
            "  intended_disable_webrtc_flag: {}\n",
            summary.intended_disable_webrtc_flag
        ));
        output.push_str(&format!(
            "  intended_webgl_policy_flag: {}\n",
            summary.intended_webgl_policy_flag
        ));
        output.push_str(&format!(
            "  intended_timezone_override: {}\n",
            summary.intended_timezone_override
        ));
        output.push_str(&format!(
            "  intended_language_override: {}\n",
            summary.intended_language_override
        ));

        output.push_str("\nPrivacy note: reduces fingerprinting surface but does not prevent all fingerprinting.\n");
        output
            .push_str("Sensitive permissions remain blocked by default even when Tor is ready.\n");
        output
    }

    pub fn fingerprint_policy(&self) -> &FingerprintPolicy {
        &self.fingerprint_policy
    }

    pub fn security_policy(&self) -> &SecurityPolicy {
        &self.security_policy
    }
}

pub fn control_as_policy_label(control: FingerprintControl) -> &'static str {
    match control {
        FingerprintControl::Disabled => "disabled",
        FingerprintControl::Restricted => "restricted",
        FingerprintControl::Normalized => "normalized",
        FingerprintControl::Allowed => "allowed",
    }
}

pub fn sensitive_permission_policy_label() -> &'static str {
    "blocked_by_default"
}

pub fn surface_reduction_enabled(policy: &FingerprintPolicy) -> bool {
    policy.control_for(FingerprintSurface::WebRtc) == Some(FingerprintControl::Disabled)
        && policy.control_for(FingerprintSurface::MediaDevices)
            == Some(FingerprintControl::Disabled)
}

pub fn build_summary_for_security_level(
    level: SecurityLevel,
) -> Result<FingerprintRuntimePreferencesSummary, NativeBridgeError> {
    let app = load_default_policy().map_err(NativeBridgeError::from_policy_loader)?;
    let mut config = app.config.clone();
    config.security_level = level.as_str().to_string();
    config.fingerprint_protection_level = level.fingerprint_level().as_str().to_string();

    let fingerprint_policy = FingerprintPolicy::from_app_config(&config)
        .map_err(|error| NativeBridgeError::session(error.to_string()))?;
    let security_policy = SecurityPolicy::from_app_config(&config)
        .map_err(|error| NativeBridgeError::session(error.to_string()))?;

    Ok(FingerprintRuntimePreferencesAdapter {
        fingerprint_policy,
        security_policy,
        tor_readiness_state: "not_configured".to_string(),
        tor_can_browse: false,
    }
    .build_summary())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{CefPermissionGateAdapter, NativeActionGateAdapter, NativeEnforcementStateMachine};
    use ltor_security_policy::SecurityLevel;

    #[test]
    fn complete_protection_claimed_is_false() {
        let summary = FingerprintRuntimePreferencesAdapter::default_placeholder_summary()
            .expect("summary should build");
        assert!(!summary.complete_protection_claimed);
        assert_eq!(summary.enforcement_phase, "not_complete_protection");
        assert!(!summary.runtime_enforcement_active);
    }

    #[test]
    fn fingerprint_surface_reduction_enabled_by_default() {
        let summary = FingerprintRuntimePreferencesAdapter::default_placeholder_summary()
            .expect("summary should build");
        assert!(summary.fingerprint_surface_reduction_enabled);
        assert_eq!(summary.webrtc_policy, "disabled");
        assert_eq!(summary.media_devices_policy, "disabled");
    }

    #[test]
    fn sensitive_permissions_blocked_or_deferred_by_default() {
        let summary = FingerprintRuntimePreferencesAdapter::default_placeholder_summary()
            .expect("summary should build");
        assert_eq!(summary.geolocation_policy, "blocked_by_default");
        assert_eq!(summary.notifications_policy, "blocked_by_default");
        assert_eq!(summary.clipboard_policy, "deferred_placeholder");
    }

    #[test]
    fn tor_readiness_does_not_grant_sensitive_fingerprint_features() {
        let adapter = FingerprintRuntimePreferencesAdapter::from_components(
            "ready_from_opt_in_check".to_string(),
            true,
        )
        .expect("adapter should build");
        let summary = adapter.build_summary();

        assert!(summary.tor_can_browse);
        assert_eq!(summary.webrtc_policy, "disabled");
        assert_eq!(summary.geolocation_policy, "blocked_by_default");

        let machine = NativeEnforcementStateMachine::from_default_startup_placeholder()
            .expect("machine should build");
        let permission = CefPermissionGateAdapter::from_action_gate(
            NativeActionGateAdapter::new(machine),
            "ready_from_opt_in_check".to_string(),
            false,
        )
        .evaluate_permission(&crate::CefPermissionRequest::new(
            "https://example.com",
            "geolocation",
        ));

        assert_eq!(permission.reason_code, "sensitive_permission_blocked");
    }

    #[test]
    fn safer_security_level_maps_to_stricter_webgl_policy() {
        let standard =
            build_summary_for_security_level(SecurityLevel::Standard).expect("standard summary");
        let safer = build_summary_for_security_level(SecurityLevel::Safer).expect("safer summary");

        assert_eq!(standard.webgl_policy, "restricted");
        assert_eq!(safer.webgl_policy, "disabled");
        assert_eq!(safer.fingerprint_mode, "safer");
    }

    #[test]
    fn fingerprint_report_avoids_unsafe_wording() {
        let report = FingerprintRuntimePreferencesAdapter::from_wired_local_readiness()
            .expect("adapter should build")
            .format_local_demo_report();

        assert!(report.contains("does not guarantee anonymity"));
        assert!(report.contains("not complete protection"));
        assert!(!report.to_ascii_lowercase().contains("untraceable"));
        assert!(!report.to_ascii_lowercase().contains("guaranteed anonymous"));
        assert!(!report
            .to_ascii_lowercase()
            .contains("complete fingerprint protection"));
        assert!(!report.to_ascii_lowercase().contains("fingerprint-proof"));
    }

    #[test]
    fn fingerprint_summary_json_fields_are_stable() {
        let summary = FingerprintRuntimePreferencesAdapter::default_placeholder_summary()
            .expect("summary should build");
        let json = serde_json::to_string(&summary).expect("json should serialize");
        let parsed: FingerprintRuntimePreferencesSummary =
            serde_json::from_str(&json).expect("json should deserialize");

        assert_eq!(parsed, summary);
        assert!(json.contains("\"fingerprint_mode\""));
        assert!(json.contains("\"complete_protection_claimed\""));
    }
}
