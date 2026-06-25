use std::fs;
use std::path::{Path, PathBuf};

use ltor_core::text_avoids_guaranteed_anonymity_claims;
use ltor_session::{
    NewIdentityPlanner, NewIdentityRequest, NewIdentityState, NEW_IDENTITY_DISCLAIMER,
};
use serde::{Deserialize, Serialize};

use crate::{
    plan_ephemeral_session_paths, repo_root_from_manifest, safe_path_label, NativeBridgeError,
    StorageIsolationMode, CLEANUP_METHOD_BEST_EFFORT,
};

pub const DEFAULT_NEW_IDENTITY_SUMMARY_RELATIVE_PATH: &str =
    "apps/desktop/native/generated/new_identity_summary.json";

/// Stable New Identity summary exposed to the native desktop shell and UI.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NativeNewIdentitySummary {
    pub request_allowed: bool,
    pub current_session_state: String,
    pub new_identity_state: String,
    pub planned_steps: Vec<String>,
    pub requires_tor_circuit_reset: bool,
    pub requires_storage_wipe: bool,
    pub requires_site_context_wipe: bool,
    pub user_safe_warning: String,
    pub placeholder_only: bool,
    pub bridge_mode: String,
    #[serde(default = "default_storage_isolation_mode")]
    pub storage_isolation_mode: String,
    #[serde(default)]
    pub profile_root_path_label: String,
    #[serde(default = "default_cleanup_method")]
    pub cleanup_method: String,
    #[serde(default)]
    pub secure_deletion_claimed: bool,
}

fn default_storage_isolation_mode() -> String {
    StorageIsolationMode::EphemeralSession.as_str().to_string()
}

fn default_cleanup_method() -> String {
    CLEANUP_METHOD_BEST_EFFORT.to_string()
}

impl NativeNewIdentitySummary {
    pub fn from_plan(
        plan: &ltor_session::NewIdentityPlan,
        session_state: &str,
        new_identity_state: &str,
        request_allowed: bool,
    ) -> Self {
        Self {
            request_allowed,
            current_session_state: session_state.to_string(),
            new_identity_state: new_identity_state.to_string(),
            planned_steps: plan
                .planned_step_labels()
                .into_iter()
                .map(str::to_string)
                .collect(),
            requires_tor_circuit_reset: plan.requires_tor_circuit_reset,
            requires_storage_wipe: plan.requires_storage_wipe,
            requires_site_context_wipe: plan.requires_site_context_wipe,
            user_safe_warning: plan.user_safe_warning.clone(),
            placeholder_only: plan.placeholder_only,
            bridge_mode: "json_file_placeholder".to_string(),
            storage_isolation_mode: StorageIsolationMode::EphemeralSession.as_str().to_string(),
            profile_root_path_label: String::new(),
            cleanup_method: CLEANUP_METHOD_BEST_EFFORT.to_string(),
            secure_deletion_claimed: false,
        }
    }

    pub fn default_placeholder_summary() -> Result<Self, NativeBridgeError> {
        let planner = NewIdentityPlanner::from_default_policies()
            .map_err(|error| NativeBridgeError::session(error.to_string()))?;
        let plan = planner
            .plan(NewIdentityRequest::default_placeholder())
            .map_err(|error| NativeBridgeError::session(error.to_string()))?;

        let paths = plan_ephemeral_session_paths(crate::default_session_id())?;
        let mut summary = Self::from_plan(&plan, "ready", NewIdentityState::Idle.as_str(), true);
        summary.profile_root_path_label = paths.profile_root_path_label;
        Ok(summary)
    }

    pub fn to_json_pretty(&self) -> Result<String, NativeBridgeError> {
        serde_json::to_string_pretty(self).map_err(NativeBridgeError::from_serialize)
    }

    pub fn write_json_file(path: impl AsRef<Path>) -> Result<(), NativeBridgeError> {
        let summary = Self::default_placeholder_summary()?;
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

    pub fn does_not_claim_guaranteed_anonymity(&self) -> bool {
        text_avoids_guaranteed_anonymity_claims(&self.user_safe_warning)
            && self.user_safe_warning.contains(NEW_IDENTITY_DISCLAIMER)
    }
}

pub struct NativeNewIdentityBridge;

impl NativeNewIdentityBridge {
    pub fn load_from_json_file(
        path: impl AsRef<Path>,
    ) -> Result<NativeNewIdentitySummary, NativeBridgeError> {
        let path = path.as_ref();
        let contents = fs::read_to_string(path).map_err(|error| {
            NativeBridgeError::read_failed(safe_path_label(path), error.to_string())
        })?;
        Self::parse_json(&contents)
    }

    pub fn parse_json(json: &str) -> Result<NativeNewIdentitySummary, NativeBridgeError> {
        serde_json::from_str(json).map_err(NativeBridgeError::from_json)
    }

    pub fn default_summary_path() -> PathBuf {
        repo_root_from_manifest().join(DEFAULT_NEW_IDENTITY_SUMMARY_RELATIVE_PATH)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NativeNewIdentityFfiPlaceholder;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_summary_includes_storage_and_site_context_wipe() {
        let summary =
            NativeNewIdentitySummary::default_placeholder_summary().expect("summary should load");

        assert!(summary.request_allowed);
        assert!(summary.requires_storage_wipe);
        assert!(summary.requires_site_context_wipe);
        assert!(summary.requires_tor_circuit_reset);
        assert!(summary.placeholder_only);
        assert!(!summary.planned_steps.is_empty());
        assert_eq!(summary.storage_isolation_mode, "ephemeral_session");
        assert!(!summary.secure_deletion_claimed);
        assert_eq!(summary.cleanup_method, CLEANUP_METHOD_BEST_EFFORT);
        assert!(!summary.profile_root_path_label.is_empty());
    }

    #[test]
    fn summary_warning_does_not_claim_guaranteed_anonymity() {
        let summary =
            NativeNewIdentitySummary::default_placeholder_summary().expect("summary should load");

        assert!(summary.does_not_claim_guaranteed_anonymity());
    }

    #[test]
    fn json_round_trip_preserves_summary() {
        let summary =
            NativeNewIdentitySummary::default_placeholder_summary().expect("summary should load");
        let json = summary.to_json_pretty().expect("summary should serialize");
        let parsed = NativeNewIdentityBridge::parse_json(&json).expect("summary json should parse");

        assert_eq!(parsed, summary);
    }
}
