mod action_gate;
mod cef_download_gate;
mod cef_navigation_gate;
mod cef_permission_gate;
mod cef_protocol_gate;
mod cef_start_page;
mod cef_tor_proxy;
mod download;
mod enforcement_state;
mod fingerprint_runtime_preferences;
mod navigation;
mod new_identity;
mod runtime_integration;
mod runtime_leak_validation;
mod start_page;
mod storage_isolation;
mod tor_readiness;
mod tor_runtime;
mod tor_status;

use std::fmt::{Display, Formatter};
use std::fs;
use std::path::{Path, PathBuf};

use ltor_core::{
    load_default_policy, AppConfig, PolicyConfigError, DEFAULT_TOR_SOCKS_HOST,
    DEFAULT_TOR_SOCKS_PORT,
};
use serde::{Deserialize, Serialize};

pub use action_gate::{
    ActionGateContext, ActionGateResponse, DownloadGateRequest, DownloadGateResponse,
    NativeActionGateAdapter, NativeActionGateBridge, NativeActionGateSummary,
    NavigationGateRequest, NavigationGateResponse, NewIdentityGateRequest, NewIdentityGateResponse,
    PolicyReloadGateRequest, PolicyReloadGateResponse, ShutdownGateRequest, ShutdownGateResponse,
    DEFAULT_ACTION_GATE_RELATIVE_PATH,
};
pub use cef_download_gate::{
    CefDownloadGateAdapter, CefDownloadGateDecision, CefDownloadGateSummary, CefDownloadRequest,
    DEFAULT_CEF_DOWNLOAD_SUMMARY_RELATIVE_PATH,
};
pub use cef_navigation_gate::{
    CefNavigationGateAdapter, CefNavigationGateDecision, CefNavigationGateSummary,
    CefNavigationRequest, CefNavigationTransition, DEFAULT_CEF_NAVIGATION_SUMMARY_RELATIVE_PATH,
};
pub use cef_permission_gate::{
    CefPermissionGateAdapter, CefPermissionGateDecision, CefPermissionGateSummary,
    CefPermissionRequest, CefPopupRequest, DEFAULT_CEF_PERMISSION_SUMMARY_RELATIVE_PATH,
};
pub use cef_protocol_gate::{
    CefProtocolGateAdapter, CefProtocolGateDecision, CefProtocolGateSummary, CefProtocolRequest,
    DEFAULT_CEF_PROTOCOL_SUMMARY_RELATIVE_PATH,
};
pub use cef_start_page::{
    classify_start_page_gate, is_about_blank, is_external_navigation_url, is_lethe_home_url,
    is_local_ui_dev_server_url, is_ltor_local_start_page_url, path_to_file_url,
    render_locked_start_page_html, CefStartPageLoadMode, CefStartPagePlan, CefStartPageSource,
    DEFAULT_CEF_GENERATED_START_PAGE_RELATIVE_PATH,
};
pub use cef_tor_proxy::{
    CefTorProxyAdapter, CefTorProxyMode, CefTorProxySettings, CefTorProxySummary,
    DEFAULT_CEF_TOR_PROXY_SUMMARY_RELATIVE_PATH,
};
pub use download::{
    NativeDownloadBridge, NativeDownloadDecisionSummary, NativeDownloadFfiPlaceholder,
    DEFAULT_DOWNLOAD_POLICY_RELATIVE_PATH,
};
pub use enforcement_state::{
    EnforcementActionDecision, EnforcementActionKind, EnforcementDecisionKind,
    EnforcementInternalReason, EnforcementState, EnforcementTransitionError,
    NativeEnforcementStateBridge, NativeEnforcementStateMachine, NativeEnforcementStateSummary,
    DEFAULT_ENFORCEMENT_STATE_RELATIVE_PATH,
};
pub use fingerprint_runtime_preferences::{
    build_summary_for_security_level, control_as_policy_label, sensitive_permission_policy_label,
    surface_reduction_enabled, FingerprintRuntimeEnforcementPhase,
    FingerprintRuntimePreferencesAdapter, FingerprintRuntimePreferencesSummary,
    DEFAULT_FINGERPRINT_RUNTIME_PREFERENCES_RELATIVE_PATH,
};
pub use navigation::{
    NativeNavigationBridge, NativeNavigationDecisionSummary, NativeNavigationFfiPlaceholder,
    DEFAULT_NAVIGATION_POLICY_RELATIVE_PATH,
};
pub use new_identity::{
    NativeNewIdentityBridge, NativeNewIdentityFfiPlaceholder, NativeNewIdentitySummary,
    DEFAULT_NEW_IDENTITY_SUMMARY_RELATIVE_PATH,
};
pub use runtime_integration::{
    RuntimeIntegrationSummary, DEFAULT_RUNTIME_INTEGRATION_RELATIVE_PATH, PROJECT_VERSION,
};
pub use runtime_leak_validation::{
    report_avoids_prohibited_claim_phrases, LeakCheckType, LeakValidationCategory,
    LeakValidationCheck, LeakValidationStatus, RuntimeLeakValidationAdapter,
    RuntimeLeakValidationSummary, DEFAULT_RUNTIME_LEAK_VALIDATION_RELATIVE_PATH,
    PROHIBITED_CLAIM_PHRASES,
};
pub use start_page::{
    NativeStartPageBridge, NativeStartPageSummary, StartPageNavigationSample, StartPageState,
    DEFAULT_START_PAGE_SUMMARY_RELATIVE_PATH,
};
pub use storage_isolation::{
    default_session_id, is_approved_runtime_cleanup_root, plan_ephemeral_session_paths,
    plan_new_identity_cleanup, refuse_unapproved_cleanup_path, PlannedStoragePaths,
    StorageIsolationAdapter, StorageIsolationError, StorageIsolationMode, StorageIsolationSummary,
    CLEANUP_METHOD_BEST_EFFORT, DEFAULT_STORAGE_ISOLATION_SUMMARY_RELATIVE_PATH,
    RUNTIME_CEF_STORAGE_RELATIVE_ROOT, RUNTIME_STORAGE_RELATIVE_ROOT,
    RUNTIME_STORAGE_SESSION_PREFIX,
};
pub use tor_readiness::{
    default_local_readiness_demo_status_path, prepare_ready_status_file, wire_local_tor_readiness,
    TorReadinessResolver, TorReadinessState, TorReadinessSummary,
    DEFAULT_LOCAL_TOR_READINESS_STATUS_RELATIVE_PATH,
};
pub use tor_runtime::{
    NativeTorRuntimeBridge, NativeTorRuntimeFfiPlaceholder, NativeTorRuntimeSummary,
    DEFAULT_TOR_RUNTIME_SUMMARY_RELATIVE_PATH,
};
pub use tor_status::{
    NativeTorStatusBridge, NativeTorStatusFfiPlaceholder, NativeTorStatusSummary,
    DEFAULT_TOR_STATUS_RELATIVE_PATH,
};

pub const APP_NAME: &str = "Lethe Browser";
pub const DEFAULT_POLICY_SUMMARY_RELATIVE_PATH: &str =
    "apps/desktop/native/generated/policy_summary.json";

/// Stable policy summary exposed to the native desktop shell.
///
/// Serialized as JSON for placeholder file-based bridging. Future C++ integration
/// should consume this shape over FFI rather than Rust-owned structs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NativePolicySummary {
    pub app_name: String,
    pub security_level: String,
    pub tor_required: bool,
    pub clearnet_fallback_allowed: bool,
    pub wipe_on_close: bool,
    pub telemetry_enabled: bool,
    pub extensions_enabled: bool,
    pub webrtc_enabled: bool,
    pub tracker_blocking_enabled: bool,
    pub site_isolation_enabled: bool,
    pub fingerprint_protection_level: String,
    pub tor_socks_host: String,
    pub tor_socks_port: u16,
    pub privacy_disclaimer: String,
    pub bridge_mode: String,
}

impl NativePolicySummary {
    pub fn from_app_config(config: &AppConfig) -> Self {
        Self {
            app_name: APP_NAME.to_string(),
            security_level: config.security_level.clone(),
            tor_required: config.tor_required,
            clearnet_fallback_allowed: config.clearnet_fallback_allowed,
            wipe_on_close: config.wipe_on_close,
            telemetry_enabled: config.telemetry_enabled,
            extensions_enabled: config.extensions_enabled,
            webrtc_enabled: config.webrtc_enabled,
            tracker_blocking_enabled: config.tracker_blocking_enabled,
            site_isolation_enabled: config.site_isolation_enabled,
            fingerprint_protection_level: config.fingerprint_protection_level.clone(),
            tor_socks_host: DEFAULT_TOR_SOCKS_HOST.to_string(),
            tor_socks_port: DEFAULT_TOR_SOCKS_PORT,
            privacy_disclaimer: Self::privacy_claim_disclaimer().to_string(),
            bridge_mode: "json_file_placeholder".to_string(),
        }
    }

    pub fn load_from_default_policy() -> Result<Self, NativeBridgeError> {
        let document = load_default_policy().map_err(NativeBridgeError::from_policy_loader)?;
        let summary = Self::from_app_config(&document.config);
        summary.validate_privacy_baseline()?;
        Ok(summary)
    }

    pub fn to_json_pretty(&self) -> Result<String, NativeBridgeError> {
        serde_json::to_string_pretty(self).map_err(NativeBridgeError::from_serialize)
    }

    pub fn write_json_file(path: impl AsRef<Path>) -> Result<(), NativeBridgeError> {
        let summary = Self::load_from_default_policy()?;
        summary.write_to_path(path)
    }

    pub fn write_to_path(&self, path: impl AsRef<Path>) -> Result<(), NativeBridgeError> {
        let path = path.as_ref();
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|error| {
                NativeBridgeError::write_failed(safe_path_label(path), error.to_string())
            })?;
        }

        fs::write(path, self.to_json_pretty()?).map_err(|error| {
            NativeBridgeError::write_failed(safe_path_label(path), error.to_string())
        })
    }

    pub fn validate_privacy_baseline(&self) -> Result<(), NativeBridgeError> {
        if !self.tor_required {
            return Err(NativeBridgeError::unsafe_summary_value(
                "tor_required",
                "must be true",
            ));
        }

        if self.clearnet_fallback_allowed {
            return Err(NativeBridgeError::unsafe_summary_value(
                "clearnet_fallback_allowed",
                "must be false",
            ));
        }

        if self.webrtc_enabled || self.telemetry_enabled || self.extensions_enabled {
            return Err(NativeBridgeError::unsafe_summary_value(
                "browser_features",
                "WebRTC, telemetry, and extensions must stay disabled by default",
            ));
        }

        if !self.wipe_on_close {
            return Err(NativeBridgeError::unsafe_summary_value(
                "wipe_on_close",
                "must be enabled",
            ));
        }

        if !self.tracker_blocking_enabled || !self.site_isolation_enabled {
            return Err(NativeBridgeError::unsafe_summary_value(
                "tracking_protections",
                "tracker blocking and site isolation must stay enabled by default",
            ));
        }

        if self.security_level != "standard" {
            return Err(NativeBridgeError::unsafe_summary_value(
                "security_level",
                "default native summary must use Standard",
            ));
        }

        if self.fingerprint_protection_level.trim().is_empty() {
            return Err(NativeBridgeError::unsafe_summary_value(
                "fingerprint_protection_level",
                "must be configured",
            ));
        }

        Ok(())
    }

    pub fn privacy_claim_disclaimer() -> &'static str {
        "Lethe Browser reduces common privacy and tracking risks but does not guarantee anonymity against all adversaries."
    }

    pub fn does_not_claim_guaranteed_anonymity(&self) -> bool {
        !self
            .privacy_disclaimer
            .to_ascii_lowercase()
            .contains("guaranteed anonymous")
            && !self
                .privacy_disclaimer
                .to_ascii_lowercase()
                .contains("untraceable")
    }
}

/// Loads a native policy summary from JSON generated by `ltor-policy-summary`.
pub struct NativePolicyBridge;

impl NativePolicyBridge {
    pub fn load_from_json_file(
        path: impl AsRef<Path>,
    ) -> Result<NativePolicySummary, NativeBridgeError> {
        let path = path.as_ref();
        let contents = fs::read_to_string(path).map_err(|error| {
            NativeBridgeError::read_failed(safe_path_label(path), error.to_string())
        })?;
        Self::parse_json(&contents)
    }

    pub fn parse_json(json: &str) -> Result<NativePolicySummary, NativeBridgeError> {
        let summary: NativePolicySummary =
            serde_json::from_str(json).map_err(NativeBridgeError::from_json)?;
        summary.validate_privacy_baseline()?;
        Ok(summary)
    }

    pub fn default_summary_path() -> PathBuf {
        repo_root_from_manifest().join(DEFAULT_POLICY_SUMMARY_RELATIVE_PATH)
    }
}

/// Future Rust/C++ FFI integration point. Not implemented in this branch.
///
/// Planned C ABI:
/// - `ltor_native_policy_summary_json() -> *mut c_char`
/// - `ltor_native_policy_summary_free(*mut c_char)`
///
/// C++ must copy the JSON into its own storage and call the free function immediately.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NativePolicyFfiPlaceholder;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NativeBridgeError {
    PolicyLoader(PolicyConfigError),
    JsonParse { reason: String },
    Serialize { reason: String },
    ReadFailed { label: String, reason: String },
    WriteFailed { label: String, reason: String },
    UnsafeSummaryValue { field: &'static str, reason: String },
    Session { reason: String },
    Navigation { reason: String },
    Download { reason: String },
    Enforcement { reason: String },
}

impl NativeBridgeError {
    fn from_policy_loader(error: PolicyConfigError) -> Self {
        Self::PolicyLoader(error)
    }

    fn from_json(error: serde_json::Error) -> Self {
        Self::JsonParse {
            reason: error.to_string(),
        }
    }

    fn from_serialize(error: serde_json::Error) -> Self {
        Self::Serialize {
            reason: error.to_string(),
        }
    }

    fn read_failed(label: String, reason: String) -> Self {
        Self::ReadFailed { label, reason }
    }

    fn write_failed(label: String, reason: String) -> Self {
        Self::WriteFailed { label, reason }
    }

    fn unsafe_summary_value(field: &'static str, reason: impl Into<String>) -> Self {
        Self::UnsafeSummaryValue {
            field,
            reason: reason.into(),
        }
    }

    fn session(reason: impl Into<String>) -> Self {
        Self::Session {
            reason: reason.into(),
        }
    }

    fn navigation(reason: impl Into<String>) -> Self {
        Self::Navigation {
            reason: reason.into(),
        }
    }

    fn download(reason: impl Into<String>) -> Self {
        Self::Download {
            reason: reason.into(),
        }
    }

    fn enforcement(reason: impl Into<String>) -> Self {
        Self::Enforcement {
            reason: reason.into(),
        }
    }
}

impl Display for NativeBridgeError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::PolicyLoader(error) => write!(formatter, "policy loader error: {error}"),
            Self::JsonParse { reason } => {
                write!(formatter, "failed to parse bridge JSON: {reason}")
            }
            Self::Serialize { reason } => {
                write!(formatter, "failed to serialize bridge JSON: {reason}")
            }
            Self::ReadFailed { label, reason } => {
                write!(formatter, "failed to read bridge file {label}: {reason}")
            }
            Self::WriteFailed { label, reason } => {
                write!(formatter, "failed to write bridge file {label}: {reason}")
            }
            Self::UnsafeSummaryValue { field, reason } => {
                write!(
                    formatter,
                    "unsafe native policy summary value for {field}: {reason}"
                )
            }
            Self::Session { reason } => write!(formatter, "session bridge error: {reason}"),
            Self::Navigation { reason } => write!(formatter, "navigation bridge error: {reason}"),
            Self::Download { reason } => write!(formatter, "download bridge error: {reason}"),
            Self::Enforcement { reason } => {
                write!(formatter, "enforcement state machine error: {reason}")
            }
        }
    }
}

impl std::error::Error for NativeBridgeError {}

pub(crate) fn repo_root_from_manifest() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .map(Path::to_path_buf)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf())
}

pub(crate) fn safe_path_label(path: &Path) -> String {
    path.file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| "policy summary file".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bridge_summary_defaults_are_privacy_preserving() {
        let summary =
            NativePolicySummary::load_from_default_policy().expect("default summary should load");

        assert!(summary.tor_required);
        assert!(!summary.clearnet_fallback_allowed);
        assert!(summary.wipe_on_close);
        assert!(!summary.telemetry_enabled);
        assert!(!summary.extensions_enabled);
        assert!(!summary.webrtc_enabled);
        assert!(summary.tracker_blocking_enabled);
        assert!(summary.site_isolation_enabled);
        assert_eq!(summary.security_level, "standard");
    }

    #[test]
    fn unsafe_config_values_are_rejected_by_loader() {
        let mut summary =
            NativePolicySummary::load_from_default_policy().expect("default summary should load");
        summary.telemetry_enabled = true;

        let error = summary
            .validate_privacy_baseline()
            .expect_err("telemetry should be rejected");

        assert!(matches!(
            error,
            NativeBridgeError::UnsafeSummaryValue {
                field: "browser_features",
                ..
            }
        ));
    }

    #[test]
    fn generated_policy_summary_does_not_claim_guaranteed_anonymity() {
        let summary =
            NativePolicySummary::load_from_default_policy().expect("default summary should load");

        assert!(summary.does_not_claim_guaranteed_anonymity());
        assert!(summary
            .privacy_disclaimer
            .contains("does not guarantee anonymity"));
    }

    #[test]
    fn json_round_trip_preserves_summary() {
        let summary =
            NativePolicySummary::load_from_default_policy().expect("default summary should load");
        let json = summary.to_json_pretty().expect("summary should serialize");
        let parsed = NativePolicyBridge::parse_json(&json).expect("summary json should parse");

        assert_eq!(parsed, summary);
    }
}
