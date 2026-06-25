use std::fmt::{Display, Formatter};

use ltor_core::{load_default_policy, AppConfig};
use ltor_isolation_policy::{IsolationPolicy, NewIdentityIsolationPlan};
use ltor_storage_policy::{StoragePolicy, StorageScope, WipePlan};
use ltor_tor::{NewCircuitRequest, NewCircuitResult, TorProcessConfig, TorProcessManager};

pub const NEW_IDENTITY_DISCLAIMER: &str = "New Identity will clear local session state and prepare a fresh browsing context. It does not guarantee anonymity.";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NewIdentityState {
    Idle,
    Planning,
    Wiping,
    Complete,
    Failed,
}

impl NewIdentityState {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Idle => "idle",
            Self::Planning => "planning",
            Self::Wiping => "wiping",
            Self::Complete => "complete",
            Self::Failed => "failed",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewIdentityRequest {
    pub storage_scope: StorageScope,
    pub start_page_url: String,
}

impl NewIdentityRequest {
    pub fn default_placeholder() -> Self {
        Self {
            storage_scope: StorageScope::new(
                "/tmp/ltor-new-identity",
                "/tmp/ltor-new-identity/session-profile",
            )
            .expect("default placeholder storage scope should be valid"),
            start_page_url: "about:blank".to_string(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NewIdentityStep {
    StopOrPauseNavigation,
    CloseActiveTabsPlaceholder,
    ClearSessionCookiesPlaceholder,
    ClearHttpCachePlaceholder,
    ClearLocalStoragePlaceholder,
    ClearIndexedDbPlaceholder,
    ClearServiceWorkersPlaceholder,
    ClearSitePermissionsPlaceholder,
    ClearDownloadMetadataPlaceholder,
    ClearPartialDownloadTrackingPlaceholder,
    ClearSiteIsolationContextsPlaceholder,
    ResetInMemoryPermissionsPlaceholder,
    RequestNewTorCircuitPlaceholder,
    ReopenCleanStartPagePlaceholder,
}

impl NewIdentityStep {
    pub fn all() -> &'static [Self] {
        &[
            Self::StopOrPauseNavigation,
            Self::CloseActiveTabsPlaceholder,
            Self::ClearSessionCookiesPlaceholder,
            Self::ClearHttpCachePlaceholder,
            Self::ClearLocalStoragePlaceholder,
            Self::ClearIndexedDbPlaceholder,
            Self::ClearServiceWorkersPlaceholder,
            Self::ClearSitePermissionsPlaceholder,
            Self::ClearDownloadMetadataPlaceholder,
            Self::ClearPartialDownloadTrackingPlaceholder,
            Self::ClearSiteIsolationContextsPlaceholder,
            Self::ResetInMemoryPermissionsPlaceholder,
            Self::RequestNewTorCircuitPlaceholder,
            Self::ReopenCleanStartPagePlaceholder,
        ]
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::StopOrPauseNavigation => "stop_or_pause_navigation",
            Self::CloseActiveTabsPlaceholder => "close_active_tabs_placeholder",
            Self::ClearSessionCookiesPlaceholder => "clear_session_cookies_placeholder",
            Self::ClearHttpCachePlaceholder => "clear_http_cache_placeholder",
            Self::ClearLocalStoragePlaceholder => "clear_local_storage_placeholder",
            Self::ClearIndexedDbPlaceholder => "clear_indexed_db_placeholder",
            Self::ClearServiceWorkersPlaceholder => "clear_service_workers_placeholder",
            Self::ClearSitePermissionsPlaceholder => "clear_site_permissions_placeholder",
            Self::ClearDownloadMetadataPlaceholder => "clear_download_metadata_placeholder",
            Self::ClearPartialDownloadTrackingPlaceholder => {
                "clear_partial_download_tracking_placeholder"
            }
            Self::ClearSiteIsolationContextsPlaceholder => {
                "clear_site_isolation_contexts_placeholder"
            }
            Self::ResetInMemoryPermissionsPlaceholder => {
                "reset_in_memory_permissions_placeholder"
            }
            Self::RequestNewTorCircuitPlaceholder => "request_new_tor_circuit_placeholder",
            Self::ReopenCleanStartPagePlaceholder => "reopen_clean_start_page_placeholder",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewIdentityPlan {
    pub steps: Vec<NewIdentityStep>,
    pub storage_wipe: WipePlan,
    pub isolation_plan: NewIdentityIsolationPlan,
    pub tor_circuit_result: NewCircuitResult,
    pub requires_storage_wipe: bool,
    pub requires_site_context_wipe: bool,
    pub requires_tor_circuit_reset: bool,
    pub user_safe_warning: String,
    pub placeholder_only: bool,
    pub start_page_url: String,
}

impl NewIdentityPlan {
    pub fn includes_step(&self, step: NewIdentityStep) -> bool {
        self.steps.contains(&step)
    }

    pub fn planned_step_labels(&self) -> Vec<&'static str> {
        self.steps.iter().map(|step| step.label()).collect()
    }

    pub fn does_not_claim_guaranteed_anonymity(&self) -> bool {
        let lower = self.user_safe_warning.to_ascii_lowercase();
        !lower.contains("guaranteed anonymous")
            && !lower.contains("untraceable")
            && !lower.contains("guarantee anonymity")
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewIdentityResult {
    pub state: NewIdentityState,
    pub plan: Option<NewIdentityPlan>,
    pub tor_circuit_result: Option<NewCircuitResult>,
    pub user_safe_message: String,
    pub placeholder_only: bool,
    pub data_deleted: bool,
}

impl NewIdentityResult {
    pub fn placeholder_completed(
        plan: NewIdentityPlan,
        tor_circuit_result: NewCircuitResult,
    ) -> Self {
        Self {
            state: NewIdentityState::Complete,
            plan: Some(plan),
            tor_circuit_result: Some(tor_circuit_result),
            user_safe_message: "New Identity planning completed. No real storage deletion or Tor circuit rotation occurred in this placeholder build.".to_string(),
            placeholder_only: true,
            data_deleted: false,
        }
    }

    pub fn failed(plan: Option<NewIdentityPlan>, reason: String) -> Self {
        Self {
            state: NewIdentityState::Failed,
            plan,
            tor_circuit_result: None,
            user_safe_message: reason,
            placeholder_only: true,
            data_deleted: false,
        }
    }

    pub fn with_plan(mut self, plan: NewIdentityPlan) -> Self {
        self.plan = Some(plan);
        self
    }

    pub fn claims_data_was_deleted(&self) -> bool {
        self.data_deleted
    }

    pub fn does_not_claim_guaranteed_anonymity(&self) -> bool {
        let lower = self.user_safe_message.to_ascii_lowercase();
        !lower.contains("guaranteed anonymous")
            && !lower.contains("untraceable")
            && !lower.contains("guarantee anonymity")
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NewIdentityError {
    InvalidSessionState { state: crate::SessionState },
    AlreadyInProgress,
    NoPendingPlan,
    StoragePolicy(String),
    IsolationPolicy(String),
    PolicyLoader(String),
}

impl Display for NewIdentityError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidSessionState { state } => {
                write!(formatter, "new identity is not allowed in session state {state}")
            }
            Self::AlreadyInProgress => {
                write!(formatter, "new identity is already in progress")
            }
            Self::NoPendingPlan => write!(formatter, "no pending new identity plan"),
            Self::StoragePolicy(message) => write!(formatter, "storage policy error: {message}"),
            Self::IsolationPolicy(message) => {
                write!(formatter, "isolation policy error: {message}")
            }
            Self::PolicyLoader(message) => write!(formatter, "policy loader error: {message}"),
        }
    }
}

impl std::error::Error for NewIdentityError {}

pub struct NewIdentityPlanner {
    storage_policy: StoragePolicy,
    isolation_policy: IsolationPolicy,
}

impl NewIdentityPlanner {
    pub fn from_default_policies() -> Result<Self, NewIdentityError> {
        let document = load_default_policy().map_err(|error| {
            NewIdentityError::PolicyLoader(error.to_string())
        })?;

        Ok(Self::from_app_config(&document.config)?)
    }

    pub fn from_app_config(config: &AppConfig) -> Result<Self, NewIdentityError> {
        Ok(Self {
            storage_policy: StoragePolicy::from_app_config(config),
            isolation_policy: IsolationPolicy::from_app_config(config)
                .map_err(|error| NewIdentityError::IsolationPolicy(error.to_string()))?,
        })
    }

    pub fn plan(&self, request: NewIdentityRequest) -> Result<NewIdentityPlan, NewIdentityError> {
        let storage_wipe = self
            .storage_policy
            .plan_new_identity_wipe(request.storage_scope)
            .map_err(|error| NewIdentityError::StoragePolicy(error.to_string()))?;

        let isolation_plan = self
            .isolation_policy
            .plan_new_identity_context_wipe()
            .map_err(|error| NewIdentityError::IsolationPolicy(error.to_string()))?;

        let tor_manager = TorProcessManager::new(TorProcessConfig::system_default());
        let tor_circuit_result = tor_manager
            .request_new_circuit_placeholder(NewCircuitRequest::new_identity());

        Ok(NewIdentityPlan {
            steps: NewIdentityStep::all().to_vec(),
            requires_storage_wipe: !storage_wipe.categories.is_empty(),
            requires_site_context_wipe: isolation_plan.clear_site_identities,
            requires_tor_circuit_reset: true,
            storage_wipe,
            isolation_plan,
            tor_circuit_result,
            user_safe_warning: NEW_IDENTITY_DISCLAIMER.to_string(),
            placeholder_only: true,
            start_page_url: request.start_page_url,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ltor_storage_policy::StorageCategory;

    #[test]
    fn default_plan_includes_all_required_steps() {
        let planner = NewIdentityPlanner::from_default_policies().expect("planner should load");
        let plan = planner
            .plan(NewIdentityRequest::default_placeholder())
            .expect("plan should be created");

        assert_eq!(plan.steps.len(), NewIdentityStep::all().len());
        assert!(plan.includes_step(NewIdentityStep::ClearSessionCookiesPlaceholder));
        assert!(plan.includes_step(NewIdentityStep::ClearDownloadMetadataPlaceholder));
        assert!(plan.includes_step(NewIdentityStep::RequestNewTorCircuitPlaceholder));
    }

    #[test]
    fn plan_includes_download_metadata_clearing() {
        let planner = NewIdentityPlanner::from_default_policies().expect("planner should load");
        let plan = planner
            .plan(NewIdentityRequest::default_placeholder())
            .expect("plan should be created");

        assert!(plan
            .storage_wipe
            .categories
            .contains(&StorageCategory::DownloadsMetadata));
        assert!(plan
            .storage_wipe
            .categories
            .contains(&StorageCategory::PartialDownloadTracking));
    }

    #[test]
    fn dangerous_storage_scope_is_rejected() {
        assert!(StorageScope::new("/", "/tmp/ltor/profile").is_err());
    }
}
