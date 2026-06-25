use ltor_navigation_policy::{
    NavigationContext, NavigationDecision, NavigationPolicy, NavigationRequest,
};
use ltor_session::NewIdentityState;
use ltor_tor::{TorProcessConfig, TorProcessManager, TorStatus};
use serde::{Deserialize, Serialize};

use crate::{NativeBridgeError, repo_root_from_manifest};

pub const DEFAULT_NAVIGATION_POLICY_RELATIVE_PATH: &str =
    "apps/desktop/native/generated/navigation_policy_summary.json";

/// Stable navigation decision summary for native shell and UI placeholders.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NativeNavigationDecisionSummary {
    pub requested_url: String,
    pub normalized_scheme: String,
    pub decision: String,
    pub block_reason: String,
    pub user_safe_message: String,
    pub can_retry_after_tor_ready: bool,
    pub requires_user_confirmation: bool,
    pub bridge_mode: String,
}

impl NativeNavigationDecisionSummary {
    pub fn from_decision(decision: &NavigationDecision) -> Self {
        Self {
            requested_url: decision.requested_url.clone(),
            normalized_scheme: decision.normalized_scheme.clone(),
            decision: decision.kind.as_str().to_string(),
            block_reason: decision
                .block_reason
                .map(|reason| reason.as_str().to_string())
                .unwrap_or_default(),
            user_safe_message: decision.user_safe_message.clone(),
            can_retry_after_tor_ready: decision.can_retry_after_tor_ready,
            requires_user_confirmation: decision.requires_user_confirmation,
            bridge_mode: "json_file_placeholder".to_string(),
        }
    }

    pub fn evaluate_placeholder(
        url: &str,
        tor_can_browse: bool,
        new_identity_wipe_in_progress: bool,
    ) -> Result<Self, NativeBridgeError> {
        let policy = NavigationPolicy::from_default_policy()
            .map_err(|error| NativeBridgeError::navigation(error.to_string()))?;
        let manager = TorProcessManager::new(TorProcessConfig::system_default());
        let tor_status = TorStatus::from_process_manager(
            manager.status(),
            manager.bootstrap_status(),
            manager.config(),
            true,
            false,
        );

        let mut context = NavigationContext::from_tor_status(&tor_status, NewIdentityState::Idle);
        context.tor_ready = tor_can_browse;
        context.new_identity_wipe_in_progress = new_identity_wipe_in_progress;

        let decision = policy
            .evaluate(&NavigationRequest::new(url), &context)
            .map_err(|error| NativeBridgeError::navigation(error.to_string()))?;

        Ok(Self::from_decision(&decision))
    }

    pub fn default_example_summary() -> Result<Self, NativeBridgeError> {
        Self::evaluate_placeholder("https://example.com", false, false)
    }

    pub fn to_json_pretty(&self) -> Result<String, NativeBridgeError> {
        serde_json::to_string_pretty(self).map_err(NativeBridgeError::from_serialize)
    }

    pub fn write_json_file(path: impl AsRef<std::path::Path>) -> Result<(), NativeBridgeError> {
        let summary = Self::default_example_summary()?;
        summary.write_to_path(path)
    }

    pub fn write_to_path(&self, path: impl AsRef<std::path::Path>) -> Result<(), NativeBridgeError> {
        let path = path.as_ref();
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|error| {
                NativeBridgeError::write_failed(
                    crate::safe_path_label(path),
                    error.to_string(),
                )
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

pub struct NativeNavigationBridge;

impl NativeNavigationBridge {
    pub fn default_summary_path() -> std::path::PathBuf {
        repo_root_from_manifest().join(DEFAULT_NAVIGATION_POLICY_RELATIVE_PATH)
    }

    pub fn parse_json(json: &str) -> Result<NativeNavigationDecisionSummary, NativeBridgeError> {
        serde_json::from_str(json).map_err(NativeBridgeError::from_json)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NativeNavigationFfiPlaceholder;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_https_when_tor_not_ready_in_bridge() {
        let summary = NativeNavigationDecisionSummary::evaluate_placeholder(
            "https://example.com",
            false,
            false,
        )
        .expect("summary should evaluate");

        assert_eq!(summary.decision, "block");
        assert_eq!(summary.block_reason, "tor_not_ready");
        assert!(summary.can_retry_after_tor_ready);
    }

    #[test]
    fn blocks_navigation_during_new_identity_wipe() {
        let summary = NativeNavigationDecisionSummary::evaluate_placeholder(
            "https://example.com",
            true,
            true,
        )
        .expect("summary should evaluate");

        assert_eq!(summary.decision, "block");
        assert_eq!(summary.block_reason, "new_identity_wipe_in_progress");
    }

    #[test]
    fn summary_messages_do_not_claim_guaranteed_anonymity() {
        let summary =
            NativeNavigationDecisionSummary::default_example_summary().expect("summary should load");

        assert!(summary.does_not_claim_guaranteed_anonymity());
    }
}
