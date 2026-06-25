use std::fmt::{Display, Formatter};
use std::path::{Component, Path, PathBuf};

use ltor_core::{
    AppConfig, DEFAULT_AUTOFILL_ENABLED, DEFAULT_PERSIST_CACHE, DEFAULT_PERSIST_COOKIES,
    DEFAULT_PERSIST_CRASH_REPORTS, DEFAULT_PERSIST_DOWNLOADS_METADATA,
    DEFAULT_PERSIST_DOWNLOAD_RESUME_TOKENS, DEFAULT_PERSIST_DOWNLOAD_SOURCE_METADATA,
    DEFAULT_PERSIST_HISTORY, DEFAULT_PERSIST_INDEXED_DB, DEFAULT_PERSIST_LOCAL_STORAGE,
    DEFAULT_PERSIST_PARTIAL_DOWNLOAD_TRACKING, DEFAULT_PERSIST_SERVICE_WORKERS,
    DEFAULT_PERSIST_SITE_PERMISSIONS, DEFAULT_RESUMABLE_DOWNLOADS_ACROSS_SESSIONS,
    DEFAULT_SAVE_PASSWORDS, DEFAULT_TELEMETRY_ENABLED, DEFAULT_WIPE_ON_CLOSE,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoragePolicy {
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
    pub resumable_downloads_across_sessions: bool,
    pub persist_crash_reports: bool,
    pub save_passwords: bool,
    pub autofill_enabled: bool,
    pub telemetry_enabled: bool,
    pub wipe_on_close: bool,
}

impl StoragePolicy {
    pub fn ephemeral_default() -> Self {
        Self {
            persist_history: DEFAULT_PERSIST_HISTORY,
            persist_cookies: DEFAULT_PERSIST_COOKIES,
            persist_cache: DEFAULT_PERSIST_CACHE,
            persist_local_storage: DEFAULT_PERSIST_LOCAL_STORAGE,
            persist_indexed_db: DEFAULT_PERSIST_INDEXED_DB,
            persist_service_workers: DEFAULT_PERSIST_SERVICE_WORKERS,
            persist_site_permissions: DEFAULT_PERSIST_SITE_PERMISSIONS,
            persist_downloads_metadata: DEFAULT_PERSIST_DOWNLOADS_METADATA,
            persist_partial_download_tracking: DEFAULT_PERSIST_PARTIAL_DOWNLOAD_TRACKING,
            persist_download_source_metadata: DEFAULT_PERSIST_DOWNLOAD_SOURCE_METADATA,
            persist_download_resume_tokens: DEFAULT_PERSIST_DOWNLOAD_RESUME_TOKENS,
            resumable_downloads_across_sessions: DEFAULT_RESUMABLE_DOWNLOADS_ACROSS_SESSIONS,
            persist_crash_reports: DEFAULT_PERSIST_CRASH_REPORTS,
            save_passwords: DEFAULT_SAVE_PASSWORDS,
            autofill_enabled: DEFAULT_AUTOFILL_ENABLED,
            telemetry_enabled: DEFAULT_TELEMETRY_ENABLED,
            wipe_on_close: DEFAULT_WIPE_ON_CLOSE,
        }
    }

    pub fn from_app_config(config: &AppConfig) -> Self {
        Self {
            persist_history: config.persist_history,
            persist_cookies: config.persist_cookies,
            persist_cache: config.persist_cache,
            persist_local_storage: config.persist_local_storage,
            persist_indexed_db: config.persist_indexed_db,
            persist_service_workers: config.persist_service_workers,
            persist_site_permissions: config.persist_site_permissions,
            persist_downloads_metadata: config.persist_downloads_metadata,
            persist_partial_download_tracking: config.persist_partial_download_tracking,
            persist_download_source_metadata: config.persist_download_source_metadata,
            persist_download_resume_tokens: config.persist_download_resume_tokens,
            resumable_downloads_across_sessions: config.resumable_downloads_across_sessions,
            persist_crash_reports: config.persist_crash_reports,
            save_passwords: config.save_passwords,
            autofill_enabled: config.autofill_enabled,
            telemetry_enabled: config.telemetry_enabled,
            wipe_on_close: config.wipe_on_close,
        }
    }

    pub fn categories_to_wipe(&self) -> Vec<StorageCategory> {
        let mut categories = Vec::new();

        if !self.persist_history {
            categories.push(StorageCategory::BrowsingHistory);
        }
        if !self.persist_cookies {
            categories.push(StorageCategory::Cookies);
        }
        if !self.persist_cache {
            categories.push(StorageCategory::HttpCache);
        }
        if !self.persist_local_storage {
            categories.push(StorageCategory::LocalStorage);
        }
        if !self.persist_indexed_db {
            categories.push(StorageCategory::IndexedDb);
        }
        if !self.persist_service_workers {
            categories.push(StorageCategory::ServiceWorkers);
        }
        if !self.save_passwords {
            categories.push(StorageCategory::SavedPasswords);
        }
        if !self.autofill_enabled {
            categories.push(StorageCategory::AutofillData);
        }
        if !self.persist_site_permissions {
            categories.push(StorageCategory::SitePermissions);
        }
        if !self.persist_downloads_metadata {
            categories.push(StorageCategory::DownloadsMetadata);
        }
        if !self.persist_partial_download_tracking {
            categories.push(StorageCategory::PartialDownloadTracking);
        }
        if !self.persist_download_source_metadata {
            categories.push(StorageCategory::DownloadSourceMetadata);
        }
        if !self.persist_download_resume_tokens {
            categories.push(StorageCategory::DownloadResumeTokens);
        }
        if !self.persist_crash_reports {
            categories.push(StorageCategory::CrashReports);
        }
        if !self.telemetry_enabled {
            categories.push(StorageCategory::TelemetryData);
        }

        categories
    }

    pub fn plan_wipe_for_scope(&self, scope: StorageScope) -> Result<WipePlan, StoragePolicyError> {
        WipePlan::new(scope, self.categories_to_wipe(), self.wipe_on_close)
    }

    /// Builds a wipe plan for the New Identity action using the same ephemeral
    /// categories as session close, with path-safety checks enforced by `StorageScope`.
    pub fn plan_new_identity_wipe(
        &self,
        scope: StorageScope,
    ) -> Result<WipePlan, StoragePolicyError> {
        let plan = self.plan_wipe_for_scope(scope)?;
        plan.validate_for_new_identity()?;
        Ok(plan)
    }

    pub fn paused_download_resume_scope(&self) -> DownloadResumeScope {
        if self.resumable_downloads_across_sessions {
            DownloadResumeScope::AcrossSessionsOptIn
        } else {
            DownloadResumeScope::ActiveSessionOnly
        }
    }

    pub fn validate_download_privacy_defaults(&self) -> Result<(), StoragePolicyError> {
        if self.persist_downloads_metadata
            || self.persist_partial_download_tracking
            || self.persist_download_source_metadata
            || self.persist_download_resume_tokens
            || self.resumable_downloads_across_sessions
        {
            return Err(StoragePolicyError::DownloadPersistenceDisabledByDefault);
        }

        Ok(())
    }
}

impl Default for StoragePolicy {
    fn default() -> Self {
        Self::ephemeral_default()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StorageScope {
    pub app_storage_root: PathBuf,
    pub profile_directory: PathBuf,
}

impl StorageScope {
    pub fn new(
        app_storage_root: impl Into<PathBuf>,
        profile_directory: impl Into<PathBuf>,
    ) -> Result<Self, StoragePolicyError> {
        let app_storage_root = validate_storage_path(app_storage_root.into(), "app_storage_root")?;
        let profile_directory =
            validate_storage_path(profile_directory.into(), "profile_directory")?;

        if !profile_directory.starts_with(&app_storage_root)
            || profile_directory == app_storage_root
        {
            return Err(StoragePolicyError::ProfileOutsideAppStorageRoot {
                profile_directory,
                app_storage_root,
            });
        }

        Ok(Self {
            app_storage_root,
            profile_directory,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StorageCategory {
    BrowsingHistory,
    Cookies,
    HttpCache,
    LocalStorage,
    IndexedDb,
    ServiceWorkers,
    SavedPasswords,
    AutofillData,
    SitePermissions,
    DownloadsMetadata,
    PartialDownloadTracking,
    DownloadSourceMetadata,
    DownloadResumeTokens,
    CrashReports,
    TelemetryData,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DownloadResumeScope {
    ActiveSessionOnly,
    AcrossSessionsOptIn,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WipePlan {
    pub scope: StorageScope,
    pub categories: Vec<StorageCategory>,
    pub remove_profile_directory: bool,
}

impl WipePlan {
    pub fn new(
        scope: StorageScope,
        categories: Vec<StorageCategory>,
        remove_profile_directory: bool,
    ) -> Result<Self, StoragePolicyError> {
        if categories.is_empty() {
            return Err(StoragePolicyError::NoCategoriesSelected);
        }

        Ok(Self {
            scope,
            categories,
            remove_profile_directory,
        })
    }

    pub fn placeholder_success(&self) -> WipeResult {
        WipeResult {
            attempted_categories: self.categories.clone(),
            skipped_categories: Vec::new(),
            errors: Vec::new(),
        }
    }

    pub fn validate_for_new_identity(&self) -> Result<(), StoragePolicyError> {
        let required = [
            StorageCategory::Cookies,
            StorageCategory::HttpCache,
            StorageCategory::LocalStorage,
            StorageCategory::IndexedDb,
            StorageCategory::ServiceWorkers,
            StorageCategory::SitePermissions,
            StorageCategory::DownloadsMetadata,
            StorageCategory::PartialDownloadTracking,
        ];

        for category in required {
            if !self.categories.contains(&category) {
                return Err(StoragePolicyError::MissingNewIdentityCategory(category));
            }
        }

        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WipeResult {
    pub attempted_categories: Vec<StorageCategory>,
    pub skipped_categories: Vec<StorageCategory>,
    pub errors: Vec<String>,
}

impl WipeResult {
    pub fn succeeded(&self) -> bool {
        self.errors.is_empty()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StoragePolicyError {
    EmptyPath {
        label: &'static str,
    },
    RelativePath {
        label: &'static str,
        path: PathBuf,
    },
    DangerousPath {
        label: &'static str,
        path: PathBuf,
        reason: &'static str,
    },
    ProfileOutsideAppStorageRoot {
        profile_directory: PathBuf,
        app_storage_root: PathBuf,
    },
    NoCategoriesSelected,
    MissingNewIdentityCategory(StorageCategory),
    DownloadPersistenceDisabledByDefault,
}

impl Display for StoragePolicyError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EmptyPath { label } => write!(formatter, "{label} must not be empty"),
            Self::RelativePath { label, path } => {
                write!(formatter, "{label} must be absolute: {}", path.display())
            }
            Self::DangerousPath {
                label,
                path,
                reason,
            } => write!(
                formatter,
                "{label} is not safe for wipe planning: {} ({reason})",
                path.display()
            ),
            Self::ProfileOutsideAppStorageRoot {
                profile_directory,
                app_storage_root,
            } => write!(
                formatter,
                "profile directory {} must be inside app storage root {}",
                profile_directory.display(),
                app_storage_root.display()
            ),
            Self::NoCategoriesSelected => write!(formatter, "wipe plan must include categories"),
            Self::MissingNewIdentityCategory(category) => write!(
                formatter,
                "new identity wipe plan must include {category:?}"
            ),
            Self::DownloadPersistenceDisabledByDefault => write!(
                formatter,
                "persistent download metadata and cross-session resume are disabled by default"
            ),
        }
    }
}

impl std::error::Error for StoragePolicyError {}

pub trait SessionWiper {
    fn wipe_session_placeholder(&self, plan: &WipePlan) -> Result<WipeResult, StoragePolicyError>;
}

fn validate_storage_path(
    path: PathBuf,
    label: &'static str,
) -> Result<PathBuf, StoragePolicyError> {
    if path.as_os_str().is_empty() {
        return Err(StoragePolicyError::EmptyPath { label });
    }

    let normalized = lexical_normalize(&path);

    if !normalized.is_absolute() {
        return Err(StoragePolicyError::RelativePath {
            label,
            path: normalized,
        });
    }

    if normalized.parent().is_none() {
        return Err(StoragePolicyError::DangerousPath {
            label,
            path: normalized,
            reason: "root directory",
        });
    }

    if let Some(home) = home_directory() {
        if normalized == home {
            return Err(StoragePolicyError::DangerousPath {
                label,
                path: normalized,
                reason: "home directory",
            });
        }
    }

    if normalized == repo_root() {
        return Err(StoragePolicyError::DangerousPath {
            label,
            path: normalized,
            reason: "repository root",
        });
    }

    Ok(normalized)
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

fn home_directory() -> Option<PathBuf> {
    std::env::var_os("HOME").map(|home| lexical_normalize(Path::new(&home)))
}

fn repo_root() -> PathBuf {
    let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    manifest_dir
        .parent()
        .and_then(Path::parent)
        .map(lexical_normalize)
        .unwrap_or_else(|| lexical_normalize(manifest_dir))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_storage_policy_disables_persistence() {
        let policy = StoragePolicy::default();

        assert!(!policy.persist_history);
        assert!(!policy.persist_cookies);
        assert!(!policy.persist_cache);
        assert!(!policy.persist_local_storage);
        assert!(!policy.persist_indexed_db);
        assert!(!policy.persist_service_workers);
        assert!(!policy.persist_downloads_metadata);
        assert!(!policy.persist_partial_download_tracking);
        assert!(!policy.persist_download_source_metadata);
        assert!(!policy.persist_download_resume_tokens);
        assert!(!policy.resumable_downloads_across_sessions);
        assert!(!policy.save_passwords);
        assert!(!policy.autofill_enabled);
        assert!(!policy.telemetry_enabled);
    }

    #[test]
    fn wipe_on_close_is_enabled_by_default() {
        assert!(StoragePolicy::default().wipe_on_close);
    }

    #[test]
    fn default_wipe_plan_covers_browser_storage_categories() {
        let scope = safe_test_scope();
        let plan = StoragePolicy::default()
            .plan_wipe_for_scope(scope)
            .expect("default wipe plan should be valid");

        assert!(plan.remove_profile_directory);
        assert!(plan.categories.contains(&StorageCategory::BrowsingHistory));
        assert!(plan.categories.contains(&StorageCategory::Cookies));
        assert!(plan.categories.contains(&StorageCategory::HttpCache));
        assert!(plan.categories.contains(&StorageCategory::LocalStorage));
        assert!(plan.categories.contains(&StorageCategory::IndexedDb));
        assert!(plan.categories.contains(&StorageCategory::ServiceWorkers));
        assert!(plan.categories.contains(&StorageCategory::SavedPasswords));
        assert!(plan.categories.contains(&StorageCategory::AutofillData));
        assert!(plan.categories.contains(&StorageCategory::SitePermissions));
        assert!(plan
            .categories
            .contains(&StorageCategory::DownloadsMetadata));
        assert!(plan
            .categories
            .contains(&StorageCategory::PartialDownloadTracking));
        assert!(plan
            .categories
            .contains(&StorageCategory::DownloadSourceMetadata));
        assert!(plan
            .categories
            .contains(&StorageCategory::DownloadResumeTokens));
        assert!(plan.categories.contains(&StorageCategory::CrashReports));
        assert!(plan.categories.contains(&StorageCategory::TelemetryData));
    }

    #[test]
    fn paused_downloads_resume_only_in_active_session_by_default() {
        let policy = StoragePolicy::default();

        assert_eq!(
            policy.paused_download_resume_scope(),
            DownloadResumeScope::ActiveSessionOnly
        );
        assert!(policy.validate_download_privacy_defaults().is_ok());
    }

    #[test]
    fn cross_session_resumable_downloads_are_explicit_opt_in() {
        let mut policy = StoragePolicy::default();
        policy.resumable_downloads_across_sessions = true;

        assert_eq!(
            policy.paused_download_resume_scope(),
            DownloadResumeScope::AcrossSessionsOptIn
        );
        assert!(matches!(
            policy.validate_download_privacy_defaults(),
            Err(StoragePolicyError::DownloadPersistenceDisabledByDefault)
        ));
    }

    #[test]
    fn new_identity_wipe_plan_includes_download_metadata() {
        let scope = safe_test_scope();
        let plan = StoragePolicy::default()
            .plan_new_identity_wipe(scope)
            .expect("new identity wipe plan should be valid");

        assert!(plan
            .categories
            .contains(&StorageCategory::DownloadsMetadata));
        assert!(plan
            .categories
            .contains(&StorageCategory::PartialDownloadTracking));
        assert!(plan.categories.contains(&StorageCategory::Cookies));
        assert!(plan.categories.contains(&StorageCategory::HttpCache));
    }

    #[test]
    fn dangerous_wipe_paths_are_rejected() {
        assert!(matches!(
            StorageScope::new("/", "/tmp/ltor/profile"),
            Err(StoragePolicyError::DangerousPath { .. })
        ));

        assert!(matches!(
            StorageScope::new("", ""),
            Err(StoragePolicyError::EmptyPath { .. })
        ));
    }

    #[test]
    fn home_directory_is_rejected_when_available() {
        if let Some(home) = home_directory() {
            let profile = home.join("ltor-profile");

            assert!(matches!(
                StorageScope::new(home, profile),
                Err(StoragePolicyError::DangerousPath { .. })
            ));
        }
    }

    #[test]
    fn repo_root_is_rejected() {
        let root = repo_root();
        let profile = root.join(".ltor-profile");

        assert!(matches!(
            StorageScope::new(root, profile),
            Err(StoragePolicyError::DangerousPath { .. })
        ));
    }

    #[test]
    fn explicit_app_storage_paths_are_accepted() {
        let scope = safe_test_scope();

        assert_eq!(
            scope.app_storage_root,
            PathBuf::from("/tmp/ltor-storage-policy-test")
        );
        assert_eq!(
            scope.profile_directory,
            PathBuf::from("/tmp/ltor-storage-policy-test/session-profile")
        );
    }

    #[test]
    fn profile_directory_must_be_inside_app_storage_root() {
        assert!(matches!(
            StorageScope::new("/tmp/ltor-storage-policy-test", "/tmp/other-profile"),
            Err(StoragePolicyError::ProfileOutsideAppStorageRoot { .. })
        ));
    }

    fn safe_test_scope() -> StorageScope {
        StorageScope::new(
            "/tmp/ltor-storage-policy-test",
            "/tmp/ltor-storage-policy-test/session-profile",
        )
        .expect("test paths should be accepted")
    }
}
