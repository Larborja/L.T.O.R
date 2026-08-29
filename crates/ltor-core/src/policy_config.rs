use std::fmt::{Display, Formatter};
use std::fs;
use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::config::AppConfig;

pub const DEFAULT_POLICY_RELATIVE_PATH: &str = "configs/browser/default-policy.json";

/// Parsed browser policy file matching `configs/browser/default-policy.json`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct PolicyConfig {
    pub tor_required: bool,
    pub clearnet_fallback_allowed: bool,
    pub persist_history: bool,
    pub persist_cookies: bool,
    pub persist_cache: bool,
    pub persist_local_storage: bool,
    pub persist_indexed_db: bool,
    pub persist_service_workers: bool,
    pub persist_site_permissions: bool,
    pub persist_downloads_metadata: bool,
    pub persist_partial_download_tracking: bool,
    pub persist_download_source_metadata: bool,
    pub persist_download_resume_tokens: bool,
    #[serde(rename = "downloads_resume_across_sessions")]
    pub resumable_downloads_across_sessions: bool,
    pub persist_crash_reports: bool,
    pub save_passwords: bool,
    pub autofill_enabled: bool,
    pub webrtc_enabled: bool,
    pub fingerprint_protection_level: String,
    #[serde(default)]
    pub fingerprint: Option<FingerprintPolicySection>,
    pub tracker_blocking_enabled: bool,
    pub tracker_protection_level: String,
    pub block_third_party_cookies: bool,
    pub block_tracking_pixels: bool,
    pub block_cryptominers: bool,
    pub external_filter_lists_enabled: bool,
    pub user_rules_enabled: bool,
    #[serde(default)]
    pub tracker_blocking: Option<TrackerBlockingSection>,
    pub site_isolation_enabled: bool,
    pub isolation_level: String,
    pub first_party_isolation_enabled: bool,
    pub third_party_storage_policy: String,
    pub cross_site_cookies_allowed: bool,
    pub site_permissions_persist: bool,
    pub storage_partitions_persist: bool,
    pub tor_circuit_isolation_enabled: bool,
    pub new_identity_clears_site_contexts: bool,
    #[serde(default)]
    pub site_isolation: Option<SiteIsolationSection>,
    pub security_level: String,
    pub javascript_restriction_level: String,
    pub media_devices_default: String,
    #[serde(default)]
    pub security: Option<SecuritySection>,
    pub telemetry_enabled: bool,
    pub extensions_enabled: bool,
    pub wipe_on_close: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct FingerprintPolicySection {
    pub webrtc: String,
    pub webgl: String,
    pub canvas: String,
    pub audio: String,
    pub timezone: String,
    pub timezone_value: String,
    pub language: String,
    pub language_value: String,
    pub user_agent: String,
    pub fonts: String,
    pub screen_size: String,
    pub window_size: String,
    pub window_letterboxing: String,
    pub hardware_concurrency: String,
    pub device_memory: String,
    pub media_devices: String,
    pub permissions_api: String,
    pub battery_status: String,
    pub navigator_properties: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct TrackerBlockingSection {
    pub third_party_trackers: String,
    pub third_party_cookies: String,
    pub tracking_pixels: String,
    pub cryptominers: String,
    pub ads: String,
    pub analytics_scripts: String,
    pub social_widgets: String,
    pub redirect_trackers: String,
    pub fingerprinting_scripts: String,
    pub malware_phishing_lists: String,
    pub bounce_tracking: String,
    pub cname_cloaking: String,
    pub rule_sources: TrackerRuleSourcesSection,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct TrackerRuleSourcesSection {
    pub built_in: String,
    pub external_filter_lists: String,
    pub user_rules: String,
    pub temporary_session: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct SiteIsolationSection {
    pub first_party_site: String,
    pub third_party_storage: String,
    pub per_site_cookie_jar: String,
    pub per_site_local_storage: String,
    pub per_site_indexed_db: String,
    pub per_site_cache: String,
    pub per_site_permissions: String,
    pub per_tab_temporary_identity: String,
    pub session_only: String,
    pub new_identity_reset: String,
    pub cross_site_tracking_prevention: String,
    pub tor_circuit_isolation: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct SecuritySection {
    pub levels: SecurityLevelsSection,
    pub javascript_restrictions: String,
    pub runtime_switching: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct SecurityLevelsSection {
    pub standard: SecurityLevelMappingSection,
    pub safer: SecurityLevelMappingSection,
    pub safest: SecurityLevelMappingSection,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct SecurityLevelMappingSection {
    pub fingerprint: String,
    pub tracker_blocking: String,
    pub site_isolation: String,
}

impl PolicyConfig {
    pub fn to_app_config(&self) -> AppConfig {
        AppConfig {
            tor_required: self.tor_required,
            clearnet_fallback_allowed: self.clearnet_fallback_allowed,
            persist_history: self.persist_history,
            persist_cookies: self.persist_cookies,
            persist_cache: self.persist_cache,
            persist_local_storage: self.persist_local_storage,
            persist_indexed_db: self.persist_indexed_db,
            persist_service_workers: self.persist_service_workers,
            persist_site_permissions: self.persist_site_permissions,
            persist_downloads_metadata: self.persist_downloads_metadata,
            persist_partial_download_tracking: self.persist_partial_download_tracking,
            persist_download_source_metadata: self.persist_download_source_metadata,
            persist_download_resume_tokens: self.persist_download_resume_tokens,
            resumable_downloads_across_sessions: self.resumable_downloads_across_sessions,
            persist_crash_reports: self.persist_crash_reports,
            save_passwords: self.save_passwords,
            autofill_enabled: self.autofill_enabled,
            webrtc_enabled: self.webrtc_enabled,
            fingerprint_protection_level: self.fingerprint_protection_level.clone(),
            tracker_blocking_enabled: self.tracker_blocking_enabled,
            tracker_protection_level: self.tracker_protection_level.clone(),
            block_third_party_cookies: self.block_third_party_cookies,
            block_tracking_pixels: self.block_tracking_pixels,
            block_cryptominers: self.block_cryptominers,
            external_filter_lists_enabled: self.external_filter_lists_enabled,
            user_rules_enabled: self.user_rules_enabled,
            site_isolation_enabled: self.site_isolation_enabled,
            isolation_level: self.isolation_level.clone(),
            first_party_isolation_enabled: self.first_party_isolation_enabled,
            third_party_storage_policy: self.third_party_storage_policy.clone(),
            cross_site_cookies_allowed: self.cross_site_cookies_allowed,
            site_permissions_persist: self.site_permissions_persist,
            storage_partitions_persist: self.storage_partitions_persist,
            tor_circuit_isolation_enabled: self.tor_circuit_isolation_enabled,
            new_identity_clears_site_contexts: self.new_identity_clears_site_contexts,
            security_level: self.security_level.clone(),
            javascript_restriction_level: self.javascript_restriction_level.clone(),
            media_devices_default: self.media_devices_default.clone(),
            telemetry_enabled: self.telemetry_enabled,
            extensions_enabled: self.extensions_enabled,
            wipe_on_close: self.wipe_on_close,
        }
    }

    pub fn validate_privacy_baseline(&self) -> Result<(), PolicyConfigError> {
        if !self.tor_required {
            return Err(PolicyConfigError::unsafe_value(
                "tor_required",
                "must be true for the default L.T.O.R policy",
            ));
        }

        if self.clearnet_fallback_allowed {
            return Err(PolicyConfigError::unsafe_value(
                "clearnet_fallback_allowed",
                "must be false for the default L.T.O.R policy",
            ));
        }

        if self.webrtc_enabled {
            return Err(PolicyConfigError::unsafe_value(
                "webrtc_enabled",
                "must stay disabled until leak tests prove the policy safe",
            ));
        }

        if self.persist_history {
            return Err(PolicyConfigError::unsafe_value(
                "persist_history",
                "personal browsing history persistence is disabled by default",
            ));
        }

        if self.persist_cookies {
            return Err(PolicyConfigError::unsafe_value(
                "persist_cookies",
                "cookie persistence is disabled by default",
            ));
        }

        if self.persist_cache {
            return Err(PolicyConfigError::unsafe_value(
                "persist_cache",
                "cache persistence is disabled by default",
            ));
        }

        if self.persist_local_storage {
            return Err(PolicyConfigError::unsafe_value(
                "persist_local_storage",
                "localStorage persistence is disabled by default",
            ));
        }

        if self.persist_indexed_db {
            return Err(PolicyConfigError::unsafe_value(
                "persist_indexed_db",
                "IndexedDB persistence is disabled by default",
            ));
        }

        if self.persist_service_workers {
            return Err(PolicyConfigError::unsafe_value(
                "persist_service_workers",
                "service worker persistence is disabled by default",
            ));
        }

        if self.persist_site_permissions
            || self.persist_downloads_metadata
            || self.persist_partial_download_tracking
            || self.persist_download_source_metadata
            || self.persist_download_resume_tokens
            || self.resumable_downloads_across_sessions
            || self.persist_crash_reports
            || self.save_passwords
            || self.autofill_enabled
        {
            return Err(PolicyConfigError::unsafe_value(
                "persistence_fields",
                "personal browser data persistence is disabled by default",
            ));
        }

        if self.telemetry_enabled {
            return Err(PolicyConfigError::unsafe_value(
                "telemetry_enabled",
                "telemetry must stay disabled by default",
            ));
        }

        if self.extensions_enabled {
            return Err(PolicyConfigError::unsafe_value(
                "extensions_enabled",
                "extensions must stay disabled by default",
            ));
        }

        if !self.wipe_on_close {
            return Err(PolicyConfigError::unsafe_value(
                "wipe_on_close",
                "must be enabled for the default ephemeral policy",
            ));
        }

        if self.fingerprint_protection_level.trim().is_empty() {
            return Err(PolicyConfigError::missing_field(
                "fingerprint_protection_level",
            ));
        }

        if !self.tracker_blocking_enabled {
            return Err(PolicyConfigError::unsafe_value(
                "tracker_blocking_enabled",
                "tracker blocking must stay enabled by default",
            ));
        }

        if !self.site_isolation_enabled {
            return Err(PolicyConfigError::unsafe_value(
                "site_isolation_enabled",
                "site isolation must stay enabled by default",
            ));
        }

        if self.security_level.trim().is_empty() {
            return Err(PolicyConfigError::missing_field("security_level"));
        }

        if self.security_level != "standard" {
            return Err(PolicyConfigError::unsafe_value(
                "security_level",
                "default policy must use the Standard security level",
            ));
        }

        Ok(())
    }
}

/// Loads and validates browser policy JSON files.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PolicyConfigLoader;

impl PolicyConfigLoader {
    pub fn parse_json(json: &str) -> Result<PolicyConfig, PolicyConfigError> {
        serde_json::from_str(json).map_err(PolicyConfigError::from_json)
    }
}

/// Future runtime override support is intentionally not implemented yet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PolicyOverridePlaceholder;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PolicyConfigError {
    EmptyPath,
    ReadFailed { label: String, reason: String },
    JsonParse { reason: String },
    MissingField { field: &'static str },
    UnsafeValue { field: &'static str, reason: String },
    PolicyValidation { reason: String },
}

impl PolicyConfigError {
    pub fn unsafe_value(field: &'static str, reason: impl Into<String>) -> Self {
        Self::UnsafeValue {
            field,
            reason: reason.into(),
        }
    }

    pub fn missing_field(field: &'static str) -> Self {
        Self::MissingField { field }
    }

    fn read_failed(label: String, reason: String) -> Self {
        Self::ReadFailed { label, reason }
    }

    fn from_json(error: serde_json::Error) -> Self {
        if let Some(missing_field) = first_missing_field(&error) {
            return Self::MissingField {
                field: missing_field,
            };
        }

        Self::JsonParse {
            reason: error.to_string(),
        }
    }

    pub(crate) fn from_policy_validation(error: crate::LtorError) -> Self {
        Self::PolicyValidation {
            reason: error.to_string(),
        }
    }

    pub(crate) fn read_path_failed(path: &Path, reason: String) -> Self {
        Self::read_failed(safe_path_label(path), reason)
    }
}

impl Display for PolicyConfigError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EmptyPath => write!(formatter, "policy path must not be empty"),
            Self::ReadFailed { label, reason } => {
                write!(formatter, "failed to read policy file {label}: {reason}")
            }
            Self::JsonParse { reason } => {
                write!(formatter, "failed to parse policy JSON: {reason}")
            }
            Self::MissingField { field } => {
                write!(formatter, "policy JSON is missing required field: {field}")
            }
            Self::UnsafeValue { field, reason } => {
                write!(formatter, "unsafe policy value for {field}: {reason}")
            }
            Self::PolicyValidation { reason } => {
                write!(formatter, "policy validation failed: {reason}")
            }
        }
    }
}

impl std::error::Error for PolicyConfigError {}

pub(crate) fn default_policy_path() -> PathBuf {
    if let Ok(path) = std::env::var("LTOR_POLICY_PATH") {
        let trimmed = path.trim();
        if !trimmed.is_empty() {
            let candidate = PathBuf::from(trimmed);
            if candidate.is_file() {
                return candidate;
            }
        }
    }
    repo_root_from_manifest().join(DEFAULT_POLICY_RELATIVE_PATH)
}

pub(crate) fn safe_path_label(path: &Path) -> String {
    path.file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| "policy file".to_string())
}

fn repo_root_from_manifest() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .map(Path::to_path_buf)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf())
}

fn first_missing_field(error: &serde_json::Error) -> Option<&'static str> {
    let message = error.to_string();
    [
        "tor_required",
        "clearnet_fallback_allowed",
        "persist_history",
        "persist_cookies",
        "persist_cache",
        "persist_local_storage",
        "persist_indexed_db",
        "persist_service_workers",
        "persist_site_permissions",
        "persist_downloads_metadata",
        "persist_partial_download_tracking",
        "persist_download_source_metadata",
        "persist_download_resume_tokens",
        "downloads_resume_across_sessions",
        "persist_crash_reports",
        "save_passwords",
        "autofill_enabled",
        "webrtc_enabled",
        "fingerprint_protection_level",
        "tracker_blocking_enabled",
        "tracker_protection_level",
        "block_third_party_cookies",
        "block_tracking_pixels",
        "block_cryptominers",
        "external_filter_lists_enabled",
        "user_rules_enabled",
        "site_isolation_enabled",
        "isolation_level",
        "first_party_isolation_enabled",
        "third_party_storage_policy",
        "cross_site_cookies_allowed",
        "site_permissions_persist",
        "storage_partitions_persist",
        "tor_circuit_isolation_enabled",
        "new_identity_clears_site_contexts",
        "security_level",
        "javascript_restriction_level",
        "media_devices_default",
        "telemetry_enabled",
        "extensions_enabled",
        "wipe_on_close",
    ]
    .into_iter()
    .find(|field| message.contains(field))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn malformed_json_fails() {
        let error = PolicyConfigLoader::parse_json("{ not-json").expect_err("json should fail");

        assert!(matches!(error, PolicyConfigError::JsonParse { .. }));
    }

    #[test]
    fn missing_required_field_fails() {
        let error = PolicyConfigLoader::parse_json(r#"{"tor_required": true}"#)
            .expect_err("missing fields");

        assert!(matches!(
            error,
            PolicyConfigError::MissingField { .. } | PolicyConfigError::JsonParse { .. }
        ));
    }

    #[test]
    fn unsafe_value_fails() {
        let mut policy = PolicyConfigLoader::parse_json(&default_policy_json())
            .expect("default json should parse");
        policy.tor_required = false;

        let error = policy
            .validate_privacy_baseline()
            .expect_err("unsafe tor_required should fail");

        assert!(matches!(
            error,
            PolicyConfigError::UnsafeValue {
                field: "tor_required",
                ..
            }
        ));
    }

    #[test]
    fn safe_default_values_pass() {
        let policy = PolicyConfigLoader::parse_json(&default_policy_json())
            .expect("default json should parse");

        policy
            .validate_privacy_baseline()
            .expect("default values should pass");
    }

    #[test]
    fn error_messages_do_not_leak_absolute_paths() {
        let path = std::env::temp_dir().join("ltor-secret-policy.json");
        let mut file = std::fs::File::create(&path).expect("temp policy file should be created");
        write!(file, "{{ not-json").expect("temp policy write should succeed");

        let contents = fs::read_to_string(&path).expect("temp policy should be readable");
        let error =
            PolicyConfigLoader::parse_json(&contents).expect_err("invalid json should fail");
        let message = error.to_string();

        assert!(!message.contains(path.to_string_lossy().as_ref()));
    }

    fn default_policy_json() -> String {
        fs::read_to_string(default_policy_path()).expect("default policy file should exist")
    }
}
