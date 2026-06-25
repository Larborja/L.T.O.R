//! Runtime storage isolation scaffold — ephemeral session paths, policy summary, and
//! best-effort New Identity cleanup planning (no secure deletion claims).

use std::path::{Component, Path, PathBuf};

use ltor_core::{load_default_policy, text_avoids_guaranteed_anonymity_claims};
use ltor_session::{NewIdentityPlanner, NewIdentityRequest, NewIdentityState};
use ltor_storage_policy::{StoragePolicy, StorageScope};
use serde::{Deserialize, Serialize};

use crate::{
    repo_root_from_manifest, safe_path_label, NativeBridgeError, NativeNewIdentitySummary,
};

pub const DEFAULT_STORAGE_ISOLATION_SUMMARY_RELATIVE_PATH: &str =
    "apps/desktop/native/generated/storage_isolation_summary.json";

pub const RUNTIME_STORAGE_RELATIVE_ROOT: &str = "build/local-storage-demo/sessions";
pub const RUNTIME_CEF_STORAGE_RELATIVE_ROOT: &str = "build/local-cef-demo/sessions";
pub const RUNTIME_STORAGE_SESSION_PREFIX: &str = "ltor-session-";
pub const RUNTIME_STORAGE_TEMP_PREFIX: &str = "ltor-storage-";

pub const CLEANUP_METHOD_BEST_EFFORT: &str = "best_effort_remove_dir";

/// Lifecycle for runtime browser profile/cache isolation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StorageIsolationMode {
    EphemeralSession,
    PersistentDisabled,
    CleanupPending,
    CleanupComplete,
    CleanupFailed,
}

impl StorageIsolationMode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::EphemeralSession => "ephemeral_session",
            Self::PersistentDisabled => "persistent_disabled",
            Self::CleanupPending => "cleanup_pending",
            Self::CleanupComplete => "cleanup_complete",
            Self::CleanupFailed => "cleanup_failed",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "ephemeral_session" => Some(Self::EphemeralSession),
            "persistent_disabled" => Some(Self::PersistentDisabled),
            "cleanup_pending" => Some(Self::CleanupPending),
            "cleanup_complete" => Some(Self::CleanupComplete),
            "cleanup_failed" => Some(Self::CleanupFailed),
            _ => None,
        }
    }
}

/// Planned on-disk paths for a local session (internal paths; use labels in reports).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlannedStoragePaths {
    pub app_storage_root: PathBuf,
    pub profile_directory: PathBuf,
    pub cache_directory: PathBuf,
    pub profile_root_path_label: String,
    pub cache_path_label: String,
}

impl PlannedStoragePaths {
    pub fn storage_scope(&self) -> Result<StorageScope, StorageIsolationError> {
        StorageScope::new(
            self.app_storage_root.clone(),
            self.profile_directory.clone(),
        )
        .map_err(StorageIsolationError::from_storage_policy)
    }
}

/// Summary for JSON bridges, integration reports, and local demos.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StorageIsolationSummary {
    pub storage_mode: String,
    pub profile_root_path_label: String,
    pub cache_path_label: String,
    pub cookies_storage_policy: String,
    pub local_storage_policy: String,
    pub history_policy: String,
    pub download_metadata_policy: String,
    pub session_resume_policy: String,
    pub new_identity_cleanup_available: bool,
    pub cleanup_method: String,
    pub secure_deletion_claimed: bool,
    pub persistent_storage_disabled: bool,
    pub placeholder_only: bool,
    pub session_wipe_in_progress: bool,
    pub user_data_path_label: String,
    pub persist_session_cookies: bool,
    pub persist_user_preferences: bool,
    pub download_metadata_persistence: bool,
    pub new_identity_planned_steps: Vec<String>,
}

impl StorageIsolationSummary {
    pub fn mode(&self) -> Option<StorageIsolationMode> {
        StorageIsolationMode::parse(&self.storage_mode)
    }

    pub fn avoids_unsafe_wording(&self) -> bool {
        text_avoids_guaranteed_anonymity_claims(&self.cleanup_method)
            && !self
                .cleanup_method
                .to_ascii_lowercase()
                .contains("secure deletion")
            && !self.secure_deletion_claimed
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StorageIsolationError {
    StoragePolicy(ltor_storage_policy::StoragePolicyError),
    Session(String),
    CleanupPathNotApproved { label: String },
}

impl StorageIsolationError {
    fn from_storage_policy(error: ltor_storage_policy::StoragePolicyError) -> Self {
        Self::StoragePolicy(error)
    }
}

impl std::fmt::Display for StorageIsolationError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::StoragePolicy(error) => write!(formatter, "{error}"),
            Self::Session(message) => write!(formatter, "{message}"),
            Self::CleanupPathNotApproved { label } => {
                write!(
                    formatter,
                    "cleanup refused for path label {label}: outside approved temporary roots"
                )
            }
        }
    }
}

impl std::error::Error for StorageIsolationError {}

impl From<StorageIsolationError> for NativeBridgeError {
    fn from(error: StorageIsolationError) -> Self {
        NativeBridgeError::session(error.to_string())
    }
}

/// Builds ephemeral storage isolation plans for local runtime demos.
pub struct StorageIsolationAdapter {
    storage_policy: StoragePolicy,
    paths: PlannedStoragePaths,
    session_wipe_in_progress: bool,
    new_identity_summary: NativeNewIdentitySummary,
}

impl StorageIsolationAdapter {
    pub fn default_placeholder_summary() -> Result<StorageIsolationSummary, NativeBridgeError> {
        Ok(Self::from_default_components()?.build_summary())
    }

    pub fn from_default_components() -> Result<Self, NativeBridgeError> {
        let storage_policy = StoragePolicy::from_app_config(
            &load_default_policy()
                .map_err(NativeBridgeError::from_policy_loader)?
                .config,
        );
        let paths = plan_ephemeral_session_paths(default_session_id())?;
        let new_identity_summary = NativeNewIdentitySummary::default_placeholder_summary()?;
        Ok(Self {
            storage_policy,
            paths,
            session_wipe_in_progress: false,
            new_identity_summary,
        })
    }

    pub fn with_session_wipe_in_progress(mut self, in_progress: bool) -> Self {
        self.session_wipe_in_progress = in_progress;
        self
    }

    pub fn build_summary(&self) -> StorageIsolationSummary {
        let storage_mode = if self.session_wipe_in_progress {
            StorageIsolationMode::CleanupPending
        } else {
            StorageIsolationMode::EphemeralSession
        };

        StorageIsolationSummary {
            storage_mode: storage_mode.as_str().to_string(),
            profile_root_path_label: self.paths.profile_root_path_label.clone(),
            cache_path_label: self.paths.cache_path_label.clone(),
            cookies_storage_policy: if self.storage_policy.persist_cookies {
                "persisted".to_string()
            } else {
                "session_only_not_persisted".to_string()
            },
            local_storage_policy: if self.storage_policy.persist_local_storage {
                "persisted".to_string()
            } else {
                "ephemeral_not_persisted".to_string()
            },
            history_policy: if self.storage_policy.persist_history {
                "persisted".to_string()
            } else {
                "not_persisted".to_string()
            },
            download_metadata_policy: if self.storage_policy.persist_downloads_metadata {
                "persisted".to_string()
            } else {
                "not_persisted".to_string()
            },
            session_resume_policy: if self.storage_policy.resumable_downloads_across_sessions {
                "across_sessions_opt_in".to_string()
            } else {
                "session_only_disabled".to_string()
            },
            new_identity_cleanup_available: self.new_identity_summary.requires_storage_wipe,
            cleanup_method: CLEANUP_METHOD_BEST_EFFORT.to_string(),
            secure_deletion_claimed: false,
            persistent_storage_disabled: !self.storage_policy.persist_cookies
                && !self.storage_policy.persist_cache
                && !self.storage_policy.persist_local_storage,
            placeholder_only: true,
            session_wipe_in_progress: self.session_wipe_in_progress,
            user_data_path_label: self.paths.profile_root_path_label.clone(),
            persist_session_cookies: self.storage_policy.persist_cookies,
            persist_user_preferences: false,
            download_metadata_persistence: self.storage_policy.persist_downloads_metadata,
            new_identity_planned_steps: self.new_identity_summary.planned_steps.clone(),
        }
    }

    pub fn format_local_demo_report(&self) -> String {
        let summary = self.build_summary();
        let mut output = String::new();
        output.push_str("L.T.O.R storage isolation runtime report\n");
        output.push_str("Experimental prototype — does not guarantee anonymity.\n");
        output.push_str("Cleanup uses best-effort temporary profile removal only.\n\n");

        output.push_str("== Storage mode ==\n");
        output.push_str(&format!("  storage_mode: {}\n", summary.storage_mode));
        output.push_str(&format!(
            "  persistent_storage_disabled: {}\n",
            summary.persistent_storage_disabled
        ));
        output.push_str(&format!(
            "  session_wipe_in_progress: {}\n\n",
            summary.session_wipe_in_progress
        ));

        output.push_str("== Planned paths (labels) ==\n");
        output.push_str(&format!(
            "  profile_root_path_label: {}\n",
            summary.profile_root_path_label
        ));
        output.push_str(&format!(
            "  cache_path_label: {}\n",
            summary.cache_path_label
        ));
        output.push_str(&format!(
            "  user_data_path_label: {}\n\n",
            summary.user_data_path_label
        ));

        output.push_str("== Storage policies ==\n");
        output.push_str(&format!(
            "  cookies_storage_policy: {}\n",
            summary.cookies_storage_policy
        ));
        output.push_str(&format!(
            "  local_storage_policy: {}\n",
            summary.local_storage_policy
        ));
        output.push_str(&format!("  history_policy: {}\n", summary.history_policy));
        output.push_str(&format!(
            "  download_metadata_policy: {}\n",
            summary.download_metadata_policy
        ));
        output.push_str(&format!(
            "  session_resume_policy: {}\n",
            summary.session_resume_policy
        ));
        output.push_str(&format!(
            "  persist_session_cookies: {}\n",
            summary.persist_session_cookies
        ));
        output.push_str(&format!(
            "  persist_user_preferences: {}\n",
            summary.persist_user_preferences
        ));
        output.push_str(&format!(
            "  download_metadata_persistence: {}\n\n",
            summary.download_metadata_persistence
        ));

        output.push_str("== New Identity cleanup plan ==\n");
        output.push_str(&format!(
            "  new_identity_cleanup_available: {}\n",
            summary.new_identity_cleanup_available
        ));
        output.push_str(&format!("  cleanup_method: {}\n", summary.cleanup_method));
        output.push_str(&format!(
            "  secure_deletion_claimed: {}\n",
            summary.secure_deletion_claimed
        ));
        for step in &summary.new_identity_planned_steps {
            output.push_str(&format!("  planned_step: {step}\n"));
        }

        output.push_str("\nPrivacy note: cleanup is best-effort temporary profile removal only.\n");
        output.push_str(
            "Action gates defer navigation/downloads while session wipe is in progress.\n",
        );
        output
    }

    pub fn planned_paths(&self) -> &PlannedStoragePaths {
        &self.paths
    }
}

pub fn default_session_id() -> u64 {
    std::process::id() as u64
}

pub fn plan_ephemeral_session_paths(
    session_id: u64,
) -> Result<PlannedStoragePaths, StorageIsolationError> {
    let repo_root = repo_root_from_manifest();
    let session_name = format!("{RUNTIME_STORAGE_SESSION_PREFIX}{session_id}");
    let app_storage_root = repo_root
        .join(RUNTIME_STORAGE_RELATIVE_ROOT)
        .join(&session_name);
    let profile_directory = app_storage_root.join("profile");
    let cache_directory = app_storage_root.join("cache");

    let scope = StorageScope::new(app_storage_root.clone(), profile_directory.clone())
        .map_err(StorageIsolationError::from_storage_policy)?;

    refuse_unapproved_cleanup_path(&scope.app_storage_root, "app_storage_root")?;
    refuse_unapproved_cleanup_path(&scope.profile_directory, "profile_directory")?;
    refuse_unapproved_cleanup_path(&cache_directory, "cache_directory")?;

    Ok(PlannedStoragePaths {
        app_storage_root,
        profile_directory,
        cache_directory,
        profile_root_path_label: format!("{RUNTIME_STORAGE_RELATIVE_ROOT}/{session_name}/profile"),
        cache_path_label: format!("{RUNTIME_STORAGE_RELATIVE_ROOT}/{session_name}/cache"),
    })
}

pub fn plan_new_identity_cleanup(
    paths: &PlannedStoragePaths,
) -> Result<NativeNewIdentitySummary, StorageIsolationError> {
    let scope = paths.storage_scope()?;
    refuse_unapproved_cleanup_path(&scope.profile_directory, "profile_directory")?;

    let planner = NewIdentityPlanner::from_default_policies()
        .map_err(|error| StorageIsolationError::Session(error.to_string()))?;
    let plan = planner
        .plan(NewIdentityRequest {
            storage_scope: scope,
            start_page_url: "about:blank".to_string(),
        })
        .map_err(|error| StorageIsolationError::Session(error.to_string()))?;

    Ok(NativeNewIdentitySummary::from_plan(
        &plan,
        "ready",
        NewIdentityState::Planning.as_str(),
        true,
    ))
}

pub fn is_approved_runtime_cleanup_root(path: &Path) -> bool {
    let normalized = lexical_normalize(path);
    if is_under_repo_build_storage(&normalized) {
        return true;
    }
    is_under_temp_storage_prefix(&normalized)
}

pub fn refuse_unapproved_cleanup_path(
    path: &Path,
    _label: &str,
) -> Result<(), StorageIsolationError> {
    if is_approved_runtime_cleanup_root(path) {
        Ok(())
    } else {
        Err(StorageIsolationError::CleanupPathNotApproved {
            label: safe_path_label(path),
        })
    }
}

fn is_under_repo_build_storage(path: &Path) -> bool {
    let repo = repo_root_from_manifest();
    let approved = [
        repo.join("build/local-storage-demo"),
        repo.join("build/local-cef-demo"),
    ];
    approved.iter().any(|root| path.starts_with(root))
}

fn is_under_temp_storage_prefix(path: &Path) -> bool {
    let temp = lexical_normalize(&std::env::temp_dir());
    if !path.starts_with(&temp) {
        return false;
    }

    path.components().any(|component| {
        let name = component.as_os_str().to_string_lossy();
        name.starts_with(RUNTIME_STORAGE_TEMP_PREFIX)
            || name.starts_with(RUNTIME_STORAGE_SESSION_PREFIX)
    })
}

fn lexical_normalize(path: &Path) -> PathBuf {
    let mut normalized = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                normalized.pop();
            }
            other => normalized.push(other.as_os_str()),
        }
    }
    normalized
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        CefDownloadGateAdapter, CefNavigationGateAdapter, NativeActionGateAdapter,
        NativeEnforcementStateMachine,
    };
    use ltor_download_policy::DownloadPolicy;
    use std::fs;

    #[test]
    fn default_storage_is_ephemeral() {
        let summary =
            StorageIsolationAdapter::default_placeholder_summary().expect("summary should build");

        assert_eq!(summary.storage_mode, "ephemeral_session");
        assert!(summary.persistent_storage_disabled);
        assert!(!summary.persist_session_cookies);
        assert!(!summary.persist_user_preferences);
    }

    #[test]
    fn download_metadata_persistence_disabled_by_default() {
        let summary =
            StorageIsolationAdapter::default_placeholder_summary().expect("summary should build");

        assert_eq!(summary.download_metadata_policy, "not_persisted");
        assert!(!summary.download_metadata_persistence);
    }

    #[test]
    fn secure_deletion_claim_is_false() {
        let summary =
            StorageIsolationAdapter::default_placeholder_summary().expect("summary should build");

        assert!(!summary.secure_deletion_claimed);
        assert_eq!(summary.cleanup_method, CLEANUP_METHOD_BEST_EFFORT);
    }

    #[test]
    fn temp_path_guardrails_prevent_cleanup_outside_expected_root() {
        let home_cleanup = refuse_unapproved_cleanup_path(Path::new("/tmp/not-ltor"), "foreign");
        assert!(home_cleanup.is_err());

        let paths = plan_ephemeral_session_paths(42_001).expect("paths should plan");
        assert!(is_approved_runtime_cleanup_root(&paths.app_storage_root));
        assert!(refuse_unapproved_cleanup_path(&paths.profile_directory, "profile").is_ok());
    }

    #[test]
    fn new_identity_cleanup_plan_is_available() {
        let adapter =
            StorageIsolationAdapter::from_default_components().expect("adapter should build");
        let summary = adapter.build_summary();

        assert!(summary.new_identity_cleanup_available);
        assert!(summary.new_identity_planned_steps.iter().any(|step| {
            step.contains("stop_or_pause_navigation") || step.contains("clear_session_cookies")
        }));
    }

    #[test]
    fn session_wipe_in_progress_blocks_navigation_and_download() {
        let mut machine = NativeEnforcementStateMachine::from_default_startup_placeholder()
            .expect("machine should build");
        machine.begin_session_wipe().expect("wipe should begin");
        let adapter = NativeActionGateAdapter::new(machine);

        let navigation = CefNavigationGateAdapter::from_action_gate(
            adapter.clone(),
            "not_configured".to_string(),
            true,
        )
        .evaluate(&crate::CefNavigationRequest::address_bar(
            "https://example.com",
        ));

        let download = CefDownloadGateAdapter::from_action_gate(
            adapter,
            DownloadPolicy::from_app_config(&load_default_policy().expect("policy").config),
            "not_configured".to_string(),
            true,
        )
        .evaluate(&crate::CefDownloadRequest::new(
            "https://example.com/file.zip",
        ));

        assert_eq!(navigation.reason_code, "session_wipe_in_progress");
        assert_eq!(download.reason_code, "session_wipe_in_progress");
    }

    #[test]
    fn cleanup_pending_mode_when_session_wipe_active() {
        let adapter = StorageIsolationAdapter::from_default_components()
            .expect("adapter should build")
            .with_session_wipe_in_progress(true);
        let summary = adapter.build_summary();

        assert_eq!(summary.storage_mode, "cleanup_pending");
        assert!(summary.session_wipe_in_progress);
    }

    #[test]
    fn storage_report_avoids_unsafe_wording() {
        let report = StorageIsolationAdapter::from_default_components()
            .expect("adapter should build")
            .format_local_demo_report();

        assert!(report.contains("does not guarantee anonymity"));
        assert!(report.contains("best-effort"));
        assert!(!report.to_ascii_lowercase().contains("untraceable"));
        assert!(!report.to_ascii_lowercase().contains("guaranteed anonymous"));
        assert!(!report.to_ascii_lowercase().contains("secure deletion"));
    }

    #[test]
    fn storage_summary_json_fields_are_stable() {
        let summary =
            StorageIsolationAdapter::default_placeholder_summary().expect("summary should build");
        let json = serde_json::to_string(&summary).expect("json should serialize");
        let parsed: StorageIsolationSummary =
            serde_json::from_str(&json).expect("json should deserialize");

        assert_eq!(parsed, summary);
        assert!(json.contains("\"storage_mode\""));
        assert!(json.contains("\"secure_deletion_claimed\""));
    }

    #[test]
    fn approved_temp_prefix_allows_cleanup() {
        let temp = std::env::temp_dir().join(format!("{RUNTIME_STORAGE_TEMP_PREFIX}guard-test"));
        let _ = fs::create_dir_all(&temp);
        assert!(is_approved_runtime_cleanup_root(&temp));
        let _ = fs::remove_dir_all(&temp);
    }
}
