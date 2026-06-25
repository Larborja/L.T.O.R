use ltor_download_policy::{DownloadContext, DownloadDecision, DownloadPolicy, DownloadRequest};
use ltor_session::NewIdentityState;
use ltor_tor::{TorProcessConfig, TorProcessManager, TorStatus};
use serde::{Deserialize, Serialize};

use crate::{repo_root_from_manifest, NativeBridgeError};

pub const DEFAULT_DOWNLOAD_POLICY_RELATIVE_PATH: &str =
    "apps/desktop/native/generated/download_policy_summary.json";

/// Stable download decision summary for native shell and UI placeholders.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NativeDownloadDecisionSummary {
    pub requested_url: String,
    pub decision: String,
    pub risk_level: String,
    pub resume_mode: String,
    pub metadata_persistence_allowed: bool,
    pub user_safe_message: String,
    pub requires_user_confirmation: bool,
    pub wipe_on_new_identity: bool,
    pub bridge_mode: String,
}

impl NativeDownloadDecisionSummary {
    pub fn from_decision(decision: &DownloadDecision) -> Self {
        Self {
            requested_url: decision.requested_url.clone(),
            decision: decision.kind.as_str().to_string(),
            risk_level: decision.risk.as_str().to_string(),
            resume_mode: decision.resume_mode.as_str().to_string(),
            metadata_persistence_allowed: decision.metadata_persistence_allowed,
            user_safe_message: decision.user_safe_message.clone(),
            requires_user_confirmation: decision.requires_user_confirmation,
            wipe_on_new_identity: decision.wipe_on_new_identity,
            bridge_mode: "json_file_placeholder".to_string(),
        }
    }

    pub fn evaluate_placeholder(
        url: &str,
        tor_can_browse: bool,
        new_identity_wipe_in_progress: bool,
    ) -> Result<Self, NativeBridgeError> {
        let policy = DownloadPolicy::from_default_policy()
            .map_err(|error| NativeBridgeError::download(error.to_string()))?;
        let manager = TorProcessManager::new(TorProcessConfig::system_default());
        let tor_status = TorStatus::from_process_manager(
            manager.status(),
            manager.bootstrap_status(),
            manager.config(),
            true,
            false,
        );

        let mut context = DownloadContext::from_tor_status(&tor_status, NewIdentityState::Idle);
        context.tor_ready = tor_can_browse;
        context.new_identity_wipe_in_progress = new_identity_wipe_in_progress;

        let decision = policy
            .evaluate(&DownloadRequest::new(url), &context)
            .map_err(|error| NativeBridgeError::download(error.to_string()))?;

        Ok(Self::from_decision(&decision))
    }

    pub fn default_example_summary() -> Result<Self, NativeBridgeError> {
        Self::evaluate_placeholder("https://example.com/file.zip", false, false)
    }

    pub fn to_json_pretty(&self) -> Result<String, NativeBridgeError> {
        serde_json::to_string_pretty(self).map_err(NativeBridgeError::from_serialize)
    }

    pub fn write_json_file(path: impl AsRef<std::path::Path>) -> Result<(), NativeBridgeError> {
        let summary = Self::default_example_summary()?;
        summary.write_to_path(path)
    }

    pub fn write_to_path(
        &self,
        path: impl AsRef<std::path::Path>,
    ) -> Result<(), NativeBridgeError> {
        let path = path.as_ref();
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|error| {
                NativeBridgeError::write_failed(crate::safe_path_label(path), error.to_string())
            })?;
        }

        std::fs::write(path, self.to_json_pretty()?).map_err(|error| {
            NativeBridgeError::write_failed(crate::safe_path_label(path), error.to_string())
        })
    }

    pub fn does_not_claim_guaranteed_anonymity(&self) -> bool {
        let lower = self.user_safe_message.to_ascii_lowercase();
        !lower.contains("guaranteed anonymous")
            && !lower.contains("untraceable")
            && !lower.contains("guarantee anonymity")
    }
}

pub struct NativeDownloadBridge;

impl NativeDownloadBridge {
    pub fn default_summary_path() -> std::path::PathBuf {
        repo_root_from_manifest().join(DEFAULT_DOWNLOAD_POLICY_RELATIVE_PATH)
    }

    pub fn parse_json(json: &str) -> Result<NativeDownloadDecisionSummary, NativeBridgeError> {
        serde_json::from_str(json).map_err(NativeBridgeError::from_json)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NativeDownloadFfiPlaceholder;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bridge_defers_download_when_tor_not_ready() {
        let summary = NativeDownloadDecisionSummary::evaluate_placeholder(
            "https://example.com/file.zip",
            false,
            false,
        )
        .expect("summary should evaluate");

        assert_eq!(summary.decision, "defer_until_tor_ready");
    }

    #[test]
    fn bridge_blocks_during_new_identity_wipe() {
        let summary = NativeDownloadDecisionSummary::evaluate_placeholder(
            "https://example.com/file.zip",
            true,
            true,
        )
        .expect("summary should evaluate");

        assert_eq!(summary.decision, "block");
        assert!(summary.wipe_on_new_identity);
    }

    #[test]
    fn summary_messages_do_not_claim_guaranteed_anonymity() {
        let summary =
            NativeDownloadDecisionSummary::default_example_summary().expect("summary should load");

        assert!(summary.does_not_claim_guaranteed_anonymity());
        assert!(!summary.metadata_persistence_allowed);
    }
}
