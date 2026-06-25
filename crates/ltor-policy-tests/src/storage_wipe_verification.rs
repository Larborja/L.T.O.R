//! Storage wipe verification harness for tests.
//!
//! Exercises session wipe planning and best-effort removal of scoped temporary
//! test profile data. Does not claim secure deletion. Full runtime storage
//! wiping still requires CEF integration.

use std::fmt::{Display, Formatter};
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use ltor_storage_policy::{
    StorageCategory, StoragePolicy, StoragePolicyError, StorageScope, WipePlan, WipeResult,
};

/// Prefix for test-owned temporary roots created by this harness.
pub const TEST_TEMP_ROOT_PREFIX: &str = "ltor-wipe-test-";

/// Note shown in docs/tests: runtime wiping still needs CEF wiring.
pub const RUNTIME_WIPE_REQUIRES_CEF_NOTE: &str =
    "Best-effort scoped test cleanup only; full runtime storage wiping still requires CEF integration.";

/// Categories required in a New Identity wipe plan under default policy.
pub const NEW_IDENTITY_REQUIRED_CATEGORIES: &[StorageCategory] = &[
    StorageCategory::Cookies,
    StorageCategory::HttpCache,
    StorageCategory::LocalStorage,
    StorageCategory::IndexedDb,
    StorageCategory::ServiceWorkers,
    StorageCategory::SitePermissions,
    StorageCategory::DownloadsMetadata,
    StorageCategory::PartialDownloadTracking,
];

static TEST_ROOT_COUNTER: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StorageWipeHarnessError {
    NotTestOwnedRoot,
    PolicyRejected(StoragePolicyError),
    IoError {
        operation: &'static str,
        kind: String,
    },
    ProfileArtifactMissing(&'static str),
}

impl Display for StorageWipeHarnessError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotTestOwnedRoot => write!(
                formatter,
                "wipe harness refuses paths outside test-owned temporary roots"
            ),
            Self::PolicyRejected(error) => {
                write!(formatter, "{}", format_storage_policy_error_safe(error))
            }
            Self::IoError { operation, kind } => {
                write!(
                    formatter,
                    "temporary test cleanup failed during {operation} ({kind})"
                )
            }
            Self::ProfileArtifactMissing(label) => {
                write!(formatter, "expected fake profile artifact missing: {label}")
            }
        }
    }
}

impl std::error::Error for StorageWipeHarnessError {}

/// Storage wipe verification runs in workspace tests using test-owned temp dirs only.
pub fn storage_wipe_verification_uses_test_owned_temp_dirs_only() -> bool {
    true
}

/// Root for a test-owned temporary app storage tree under the system temp directory.
#[derive(Debug)]
pub struct TestTempRoot {
    root: PathBuf,
}

impl TestTempRoot {
    /// Creates `temp_dir/ltor-wipe-test-<n>/`.
    pub fn new() -> Result<Self, StorageWipeHarnessError> {
        let suffix = TEST_ROOT_COUNTER.fetch_add(1, Ordering::Relaxed);
        let root = std::env::temp_dir().join(format!("{TEST_TEMP_ROOT_PREFIX}{suffix}"));
        fs::create_dir_all(&root).map_err(|error| StorageWipeHarnessError::IoError {
            operation: "create test temp root",
            kind: error.kind().to_string(),
        })?;
        Ok(Self { root })
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn app_storage_root(&self) -> PathBuf {
        self.root.join("app-storage")
    }

    pub fn profile_directory(&self) -> PathBuf {
        self.app_storage_root().join("session-profile")
    }

    pub fn non_profile_marker(&self) -> PathBuf {
        self.app_storage_root().join("outside-profile-marker.txt")
    }

    pub fn external_marker(&self) -> PathBuf {
        self.root.join("external-marker.txt")
    }

    pub fn storage_scope(&self) -> Result<StorageScope, StorageWipeHarnessError> {
        storage_scope_from_paths(self.app_storage_root(), self.profile_directory())
    }

    pub fn populate_fake_profile(&self) -> Result<FakeProfileFixture, StorageWipeHarnessError> {
        FakeProfileFixture::populate(self)
    }
}

impl Drop for TestTempRoot {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

/// Populated fake profile artifacts for wipe verification.
#[derive(Debug)]
pub struct FakeProfileFixture {
    app_storage_root: PathBuf,
    profile_directory: PathBuf,
    non_profile_marker: PathBuf,
    external_marker: PathBuf,
    artifact_paths: Vec<PathBuf>,
}

impl FakeProfileFixture {
    pub fn populate(temp: &TestTempRoot) -> Result<Self, StorageWipeHarnessError> {
        let profile = temp.profile_directory();
        fs::create_dir_all(&profile).map_err(io_error("create fake profile directory"))?;
        fs::create_dir_all(temp.app_storage_root()).map_err(io_error("create app storage root"))?;
        fs::write(temp.non_profile_marker(), b"keep")
            .map_err(io_error("write non-profile marker"))?;
        fs::write(temp.external_marker(), b"keep").map_err(io_error("write external marker"))?;

        let artifacts = fake_profile_artifact_specs();
        let mut artifact_paths = Vec::with_capacity(artifacts.len());

        for (label, relative) in artifacts {
            let path = profile.join(relative);
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent).map_err(io_error("create fake artifact parent"))?;
            }
            fs::write(&path, format!("fake-{label}").as_bytes())
                .map_err(io_error("write fake artifact"))?;
            artifact_paths.push(path);
        }

        Ok(Self {
            app_storage_root: temp.app_storage_root(),
            profile_directory: profile,
            non_profile_marker: temp.non_profile_marker(),
            external_marker: temp.external_marker(),
            artifact_paths,
        })
    }

    pub fn storage_scope(&self) -> Result<StorageScope, StorageWipeHarnessError> {
        storage_scope_from_paths(
            self.app_storage_root.clone(),
            self.profile_directory.clone(),
        )
    }

    pub fn artifact_paths(&self) -> &[PathBuf] {
        &self.artifact_paths
    }

    pub fn profile_exists(&self) -> bool {
        self.profile_directory.is_dir()
    }

    pub fn artifact_exists(&self, relative: &str) -> bool {
        self.profile_directory.join(relative).exists()
    }

    pub fn non_profile_marker_exists(&self) -> bool {
        self.non_profile_marker.is_file()
    }

    pub fn external_marker_exists(&self) -> bool {
        self.external_marker.is_file()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScopedWipeResult {
    pub plan: WipePlan,
    pub wipe_result: WipeResult,
    pub removed_paths: Vec<PathBuf>,
}

/// Returns true when the path is under the system temp directory and includes the harness prefix.
pub fn is_test_owned_storage_root(path: &Path) -> bool {
    let temp = lexical_normalize(&std::env::temp_dir());
    let normalized = lexical_normalize(path);

    if !normalized.starts_with(&temp) {
        return false;
    }

    normalized.components().any(|component| {
        component
            .as_os_str()
            .to_string_lossy()
            .starts_with(TEST_TEMP_ROOT_PREFIX)
    })
}

pub fn storage_scope_from_paths(
    app_storage_root: PathBuf,
    profile_directory: PathBuf,
) -> Result<StorageScope, StorageWipeHarnessError> {
    StorageScope::new(app_storage_root, profile_directory)
        .map_err(StorageWipeHarnessError::PolicyRejected)
}

pub fn refuse_unsafe_wipe_scope(scope: &StorageScope) -> Result<(), StorageWipeHarnessError> {
    if !is_test_owned_storage_root(&scope.app_storage_root) {
        return Err(StorageWipeHarnessError::NotTestOwnedRoot);
    }

    Ok(())
}

/// Best-effort removal of scoped profile data for a validated wipe plan.
pub fn execute_scoped_test_wipe(
    plan: &WipePlan,
) -> Result<ScopedWipeResult, StorageWipeHarnessError> {
    refuse_unsafe_wipe_scope(&plan.scope)?;

    let profile = &plan.scope.profile_directory;
    let mut removed_paths = Vec::new();
    let mut errors = Vec::new();

    for category in &plan.categories {
        if let Some(relative) = category_relative_path(*category) {
            let path = profile.join(relative);
            if remove_path_best_effort(&path, &mut removed_paths).is_err() {
                errors.push(format!("failed to remove {:?} artifact", category));
            }
        }
    }

    if plan.remove_profile_directory {
        match fs::remove_dir_all(profile) {
            Ok(()) => removed_paths.push(profile.clone()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => errors.push(format!(
                "failed to remove scoped profile directory ({})",
                error.kind()
            )),
        }
    }

    let wipe_result = WipeResult {
        attempted_categories: plan.categories.clone(),
        skipped_categories: Vec::new(),
        errors,
    };

    Ok(ScopedWipeResult {
        plan: plan.clone(),
        wipe_result,
        removed_paths,
    })
}

pub fn default_new_identity_wipe_plan(
    scope: StorageScope,
) -> Result<WipePlan, StorageWipeHarnessError> {
    StoragePolicy::default()
        .plan_new_identity_wipe(scope)
        .map_err(StorageWipeHarnessError::PolicyRejected)
}

pub fn default_session_wipe_plan(scope: StorageScope) -> Result<WipePlan, StorageWipeHarnessError> {
    StoragePolicy::default()
        .plan_wipe_for_scope(scope)
        .map_err(StorageWipeHarnessError::PolicyRejected)
}

/// Formats storage policy errors without embedding raw local paths.
pub fn format_storage_policy_error_safe(error: &StoragePolicyError) -> String {
    match error {
        StoragePolicyError::EmptyPath { label } => format!("{label} must not be empty"),
        StoragePolicyError::RelativePath { label, .. } => format!("{label} must be absolute"),
        StoragePolicyError::DangerousPath { label, reason, .. } => {
            format!("{label} is not safe for wipe planning ({reason})")
        }
        StoragePolicyError::ProfileOutsideAppStorageRoot { .. } => {
            "profile directory must be inside app storage root".to_string()
        }
        StoragePolicyError::NoCategoriesSelected => "wipe plan must include categories".to_string(),
        StoragePolicyError::MissingNewIdentityCategory(category) => {
            format!("new identity wipe plan must include {category:?}")
        }
        StoragePolicyError::DownloadPersistenceDisabledByDefault => {
            "persistent download metadata and cross-session resume are disabled by default"
                .to_string()
        }
    }
}

pub fn default_policy_disables_persistence(policy: &StoragePolicy) -> bool {
    !policy.persist_history
        && !policy.persist_cookies
        && !policy.persist_cache
        && !policy.persist_local_storage
        && !policy.persist_indexed_db
        && !policy.persist_service_workers
        && !policy.persist_site_permissions
        && !policy.persist_downloads_metadata
        && !policy.persist_partial_download_tracking
}

fn fake_profile_artifact_specs() -> Vec<(&'static str, &'static str)> {
    vec![
        ("history", "history.sqlite"),
        ("cookies", "cookies.sqlite"),
        ("cache", "cache/entry.bin"),
        ("localStorage", "localStorage/origin.json"),
        ("indexeddb", "IndexedDB/db/store.json"),
        ("service_worker", "Service Worker/sw.js"),
        ("site_permissions", "permissions.json"),
        ("download_metadata", "downloads/metadata.json"),
        ("partial_download", "downloads/partial/chunk.part"),
        ("session_state", "session/state.json"),
        ("saved_passwords", "passwords.json"),
        ("autofill", "autofill.json"),
        ("crash_reports", "crash/reports.log"),
        ("telemetry", "telemetry/events.log"),
    ]
}

fn category_relative_path(category: StorageCategory) -> Option<&'static str> {
    match category {
        StorageCategory::BrowsingHistory => Some("history.sqlite"),
        StorageCategory::Cookies => Some("cookies.sqlite"),
        StorageCategory::HttpCache => Some("cache"),
        StorageCategory::LocalStorage => Some("localStorage"),
        StorageCategory::IndexedDb => Some("IndexedDB"),
        StorageCategory::ServiceWorkers => Some("Service Worker"),
        StorageCategory::SavedPasswords => Some("passwords.json"),
        StorageCategory::AutofillData => Some("autofill.json"),
        StorageCategory::SitePermissions => Some("permissions.json"),
        StorageCategory::DownloadsMetadata => Some("downloads/metadata.json"),
        StorageCategory::PartialDownloadTracking => Some("downloads/partial"),
        StorageCategory::DownloadSourceMetadata => Some("downloads/source.json"),
        StorageCategory::DownloadResumeTokens => Some("downloads/resume.tokens"),
        StorageCategory::CrashReports => Some("crash"),
        StorageCategory::TelemetryData => Some("telemetry"),
    }
}

fn remove_path_best_effort(path: &Path, removed: &mut Vec<PathBuf>) -> Result<(), std::io::Error> {
    let result = if path.is_dir() {
        fs::remove_dir_all(path)
    } else if path.exists() {
        fs::remove_file(path)
    } else {
        return Ok(());
    };

    match result {
        Ok(()) => {
            removed.push(path.to_path_buf());
            Ok(())
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error),
    }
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

fn io_error(operation: &'static str) -> impl FnOnce(std::io::Error) -> StorageWipeHarnessError {
    move |error| StorageWipeHarnessError::IoError {
        operation,
        kind: error.kind().to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn safe_policy_error_format_omits_absolute_paths() {
        let error = StoragePolicyError::DangerousPath {
            label: "app_storage_root",
            path: PathBuf::from("/Users/secret/ltor"),
            reason: "home directory",
        };
        let message = format_storage_policy_error_safe(&error);
        assert!(message.contains("home directory"));
        assert!(!message.contains("/Users/secret"));
    }

    #[test]
    fn test_owned_root_requires_harness_prefix() {
        let owned = std::env::temp_dir().join(format!("{TEST_TEMP_ROOT_PREFIX}0/app-storage"));
        let foreign = std::env::temp_dir().join("other-app/app-storage");

        assert!(is_test_owned_storage_root(&owned));
        assert!(!is_test_owned_storage_root(&foreign));
    }
}
