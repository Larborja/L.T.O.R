//! Native action gate adapter — stable C++/JSON-friendly API over the enforcement
//! state machine for future CEF hook integration.

use ltor_download_policy::DownloadDecision;
use ltor_navigation_policy::NavigationDecision;
use ltor_session::NewIdentityState;
use serde::{Deserialize, Serialize};

use crate::{
    enforcement_state::{
        EnforcementActionDecision, EnforcementActionKind, EnforcementDecisionKind,
        EnforcementInternalReason, EnforcementState, NativeEnforcementStateMachine,
    },
    repo_root_from_manifest, NativeBridgeError, NativeTorStatusSummary,
};

pub const DEFAULT_ACTION_GATE_RELATIVE_PATH: &str =
    "apps/desktop/native/generated/action_gate_summary.json";

/// Minimal safe context included with action gate requests and responses.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActionGateContext {
    pub enforcement_state: String,
    pub policy_loaded: bool,
    pub policy_failed: bool,
    pub tor_required: bool,
    pub tor_status: String,
    pub tor_can_browse: bool,
    pub new_identity_state: String,
    pub session_wipe_in_progress: bool,
}

impl ActionGateContext {
    pub fn from_state_machine(machine: &NativeEnforcementStateMachine) -> Self {
        let wipe_in_progress = machine.state() == EnforcementState::WipingSession
            || matches!(
                machine.new_identity_state(),
                NewIdentityState::Planning | NewIdentityState::Wiping
            );

        Self {
            enforcement_state: machine.state().as_str().to_string(),
            policy_loaded: machine.policy_loaded(),
            policy_failed: machine.state() == EnforcementState::Failed,
            tor_required: machine.tor_status().tor_required,
            tor_status: machine.tor_status().kind.as_str().to_string(),
            tor_can_browse: machine.tor_status().can_browse(),
            new_identity_state: machine.new_identity_state().as_str().to_string(),
            session_wipe_in_progress: wipe_in_progress,
        }
    }
}

/// Shared action gate response shape for C++/JSON bridges.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActionGateResponse {
    pub action: String,
    pub decision: String,
    pub internal_reason: String,
    pub user_safe_message: String,
    pub can_retry: bool,
    pub tor_readiness_required: bool,
    pub session_wipe_blocks_action: bool,
    pub requires_user_confirmation: bool,
    pub placeholder_only: bool,
    pub bridge_mode: String,
}

impl ActionGateResponse {
    pub fn does_not_claim_guaranteed_anonymity(&self) -> bool {
        ltor_core::text_avoids_guaranteed_anonymity_claims(&self.user_safe_message)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NavigationGateRequest {
    pub action: String,
    pub requested_url: String,
    pub context: ActionGateContext,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NavigationGateResponse {
    pub requested_url: String,
    pub context: ActionGateContext,
    pub gate: ActionGateResponse,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DownloadGateRequest {
    pub action: String,
    pub requested_url: String,
    pub context: ActionGateContext,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DownloadGateResponse {
    pub requested_url: String,
    pub context: ActionGateContext,
    pub gate: ActionGateResponse,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NewIdentityGateRequest {
    pub action: String,
    pub context: ActionGateContext,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NewIdentityGateResponse {
    pub context: ActionGateContext,
    pub gate: ActionGateResponse,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShutdownGateRequest {
    pub action: String,
    pub context: ActionGateContext,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShutdownGateResponse {
    pub context: ActionGateContext,
    pub gate: ActionGateResponse,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PolicyReloadGateRequest {
    pub action: String,
    pub context: ActionGateContext,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PolicyReloadGateResponse {
    pub context: ActionGateContext,
    pub gate: ActionGateResponse,
}

/// JSON snapshot with sample action gate decisions for native placeholder bridging.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NativeActionGateSummary {
    pub context: ActionGateContext,
    pub enforcement_state: String,
    pub policy_loaded: bool,
    pub policy_failed: bool,
    pub tor_status: String,
    pub tor_can_browse: bool,
    pub navigation_https_example: NavigationGateResponse,
    pub navigation_file_url_example: NavigationGateResponse,
    pub download_https_example: DownloadGateResponse,
    pub new_identity_example: NewIdentityGateResponse,
    pub shutdown_example: ShutdownGateResponse,
    pub policy_reload_example: PolicyReloadGateResponse,
    pub tor_status_snapshot: NativeTorStatusSummary,
    pub sample_navigation_https_decision: String,
    pub sample_navigation_https_reason: String,
    pub sample_navigation_file_decision: String,
    pub sample_navigation_file_reason: String,
    pub sample_download_decision: String,
    pub sample_download_reason: String,
    pub sample_new_identity_decision: String,
    pub sample_shutdown_decision: String,
    pub sample_policy_reload_decision: String,
    pub placeholder_only: bool,
    pub bridge_mode: String,
}

impl NativeActionGateSummary {
    pub fn from_adapter(adapter: &NativeActionGateAdapter) -> Self {
        let navigation_https_example = adapter.gate_navigation("https://example.com");
        let navigation_file_url_example = adapter.gate_navigation("file:///etc/passwd");
        let download_https_example = adapter.gate_download("https://example.com/file.zip");
        let new_identity_example = adapter.gate_new_identity();
        let shutdown_example = adapter.gate_shutdown();
        let policy_reload_example = adapter.gate_policy_reload();

        Self {
            context: adapter.context(),
            enforcement_state: adapter.context().enforcement_state.clone(),
            policy_loaded: adapter.context().policy_loaded,
            policy_failed: adapter.context().policy_failed,
            tor_status: adapter.context().tor_status.clone(),
            tor_can_browse: adapter.context().tor_can_browse,
            sample_navigation_https_decision: navigation_https_example.gate.decision.clone(),
            sample_navigation_https_reason: navigation_https_example.gate.internal_reason.clone(),
            sample_navigation_file_decision: navigation_file_url_example.gate.decision.clone(),
            sample_navigation_file_reason: navigation_file_url_example.gate.internal_reason.clone(),
            sample_download_decision: download_https_example.gate.decision.clone(),
            sample_download_reason: download_https_example.gate.internal_reason.clone(),
            sample_new_identity_decision: new_identity_example.gate.decision.clone(),
            sample_shutdown_decision: shutdown_example.gate.decision.clone(),
            sample_policy_reload_decision: policy_reload_example.gate.decision.clone(),
            navigation_https_example,
            navigation_file_url_example,
            download_https_example,
            new_identity_example,
            shutdown_example,
            policy_reload_example,
            tor_status_snapshot: NativeTorStatusSummary::from_tor_status(adapter.tor_status()),
            placeholder_only: true,
            bridge_mode: "json_file_placeholder".to_string(),
        }
    }

    pub fn default_placeholder_summary() -> Result<Self, NativeBridgeError> {
        let adapter = NativeActionGateAdapter::from_wired_local_readiness()?;
        Ok(Self::from_adapter(&adapter))
    }

    pub fn to_json_pretty(&self) -> Result<String, NativeBridgeError> {
        serde_json::to_string_pretty(self).map_err(NativeBridgeError::from_serialize)
    }

    pub fn write_json_file(path: impl AsRef<std::path::Path>) -> Result<(), NativeBridgeError> {
        let summary = Self::default_placeholder_summary()?;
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
}

pub struct NativeActionGateBridge;

impl NativeActionGateBridge {
    pub fn default_summary_path() -> std::path::PathBuf {
        repo_root_from_manifest().join(DEFAULT_ACTION_GATE_RELATIVE_PATH)
    }

    pub fn parse_json(json: &str) -> Result<NativeActionGateSummary, NativeBridgeError> {
        serde_json::from_str(json).map_err(NativeBridgeError::from_json)
    }
}

/// Adapter exposing a single action-gating API for future CEF hooks.
#[derive(Debug, Clone)]
pub struct NativeActionGateAdapter {
    machine: NativeEnforcementStateMachine,
}

impl NativeActionGateAdapter {
    pub fn new(machine: NativeEnforcementStateMachine) -> Self {
        Self { machine }
    }

    pub fn from_default_startup() -> Result<Self, NativeBridgeError> {
        Ok(Self::new(
            NativeEnforcementStateMachine::from_default_startup_placeholder()?,
        ))
    }

    pub fn from_wired_local_readiness() -> Result<Self, NativeBridgeError> {
        let (_readiness, tor_status) = crate::wire_local_tor_readiness()?;
        let mut machine = NativeEnforcementStateMachine::from_default_startup_placeholder()?;
        machine
            .update_tor_status(tor_status.to_tor_status())
            .map_err(|error| NativeBridgeError::enforcement(error.to_string()))?;
        Ok(Self::new(machine))
    }

    pub fn machine(&self) -> &NativeEnforcementStateMachine {
        &self.machine
    }

    pub fn machine_mut(&mut self) -> &mut NativeEnforcementStateMachine {
        &mut self.machine
    }

    pub fn context(&self) -> ActionGateContext {
        ActionGateContext::from_state_machine(&self.machine)
    }

    pub fn tor_status(&self) -> &ltor_tor::TorStatus {
        self.machine.tor_status()
    }

    pub fn build_navigation_request(&self, url: &str) -> NavigationGateRequest {
        NavigationGateRequest {
            action: "navigation".to_string(),
            requested_url: url.to_string(),
            context: self.context(),
        }
    }

    pub fn gate_navigation(&self, url: &str) -> NavigationGateResponse {
        let decision = self.machine.evaluate_navigation(url);
        NavigationGateResponse {
            requested_url: url.to_string(),
            context: self.context(),
            gate: self.build_response(EnforcementActionKind::Navigation, &decision, Some(url)),
        }
    }

    pub fn build_download_request(&self, url: &str) -> DownloadGateRequest {
        DownloadGateRequest {
            action: "download".to_string(),
            requested_url: url.to_string(),
            context: self.context(),
        }
    }

    pub fn gate_download(&self, url: &str) -> DownloadGateResponse {
        let decision = self.machine.evaluate_download(url);
        DownloadGateResponse {
            requested_url: url.to_string(),
            context: self.context(),
            gate: self.build_response(EnforcementActionKind::Download, &decision, Some(url)),
        }
    }

    pub fn build_new_identity_request(&self) -> NewIdentityGateRequest {
        NewIdentityGateRequest {
            action: "new_identity".to_string(),
            context: self.context(),
        }
    }

    pub fn gate_new_identity(&self) -> NewIdentityGateResponse {
        let decision = self.machine.evaluate_new_identity();
        NewIdentityGateResponse {
            context: self.context(),
            gate: self.build_response(EnforcementActionKind::NewIdentity, &decision, None),
        }
    }

    pub fn build_shutdown_request(&self) -> ShutdownGateRequest {
        ShutdownGateRequest {
            action: "shutdown".to_string(),
            context: self.context(),
        }
    }

    pub fn gate_shutdown(&self) -> ShutdownGateResponse {
        let decision = self.machine.evaluate_shutdown();
        ShutdownGateResponse {
            context: self.context(),
            gate: self.build_response(EnforcementActionKind::Shutdown, &decision, None),
        }
    }

    pub fn build_policy_reload_request(&self) -> PolicyReloadGateRequest {
        PolicyReloadGateRequest {
            action: "policy_reload".to_string(),
            context: self.context(),
        }
    }

    pub fn gate_policy_reload(&self) -> PolicyReloadGateResponse {
        let decision = self.machine.evaluate_policy_reload();
        PolicyReloadGateResponse {
            context: self.context(),
            gate: self.build_response(EnforcementActionKind::PolicyReload, &decision, None),
        }
    }

    fn build_response(
        &self,
        action: EnforcementActionKind,
        decision: &EnforcementActionDecision,
        url: Option<&str>,
    ) -> ActionGateResponse {
        let internal_reason = self.resolve_internal_reason_code(action, decision, url);
        let tor_readiness_required = matches!(
            internal_reason.as_str(),
            "tor_not_ready" | "defer_until_tor_ready"
        ) || decision.can_retry_after_tor_ready;
        let session_wipe_blocks_action = matches!(
            internal_reason.as_str(),
            "session_wipe_in_progress" | "new_identity_already_in_progress"
        );

        ActionGateResponse {
            action: decision.action.clone(),
            decision: decision.decision.clone(),
            internal_reason,
            user_safe_message: decision.user_safe_message.clone(),
            can_retry: decision.can_retry_after_tor_ready
                || decision.decision == EnforcementDecisionKind::Defer.as_str(),
            tor_readiness_required,
            session_wipe_blocks_action,
            requires_user_confirmation: decision.requires_user_confirmation,
            placeholder_only: true,
            bridge_mode: "json_file_placeholder".to_string(),
        }
    }

    fn resolve_internal_reason_code(
        &self,
        action: EnforcementActionKind,
        decision: &EnforcementActionDecision,
        url: Option<&str>,
    ) -> String {
        if decision.internal_reason != EnforcementInternalReason::NavigationPolicyDecision.as_str()
            && decision.internal_reason
                != EnforcementInternalReason::DownloadPolicyDecision.as_str()
        {
            return decision.internal_reason.clone();
        }

        match action {
            EnforcementActionKind::Navigation => {
                if let Some(url) = url {
                    if let Some(nav) = self.machine.inspect_navigation_decision(url) {
                        return navigation_reason_code(&nav);
                    }
                }
            }
            EnforcementActionKind::Download => {
                if let Some(url) = url {
                    if let Some(download) = self.machine.inspect_download_decision(url) {
                        return download_reason_code(&download);
                    }
                }
            }
            _ => {}
        }

        decision.internal_reason.clone()
    }
}

fn navigation_reason_code(decision: &NavigationDecision) -> String {
    if let Some(reason) = decision.block_reason {
        return reason.as_str().to_string();
    }

    match decision.kind {
        ltor_navigation_policy::NavigationDecisionKind::Allow => "allow".to_string(),
        ltor_navigation_policy::NavigationDecisionKind::Defer => {
            "cef_enforcement_placeholder".to_string()
        }
        ltor_navigation_policy::NavigationDecisionKind::WarnThenAllow => {
            "warn_then_allow".to_string()
        }
        ltor_navigation_policy::NavigationDecisionKind::Block => "block".to_string(),
    }
}

fn download_reason_code(decision: &DownloadDecision) -> String {
    match decision.kind {
        ltor_download_policy::DownloadDecisionKind::Allow => "allow".to_string(),
        ltor_download_policy::DownloadDecisionKind::Block => "block".to_string(),
        ltor_download_policy::DownloadDecisionKind::DeferUntilTorReady => {
            "defer_until_tor_ready".to_string()
        }
        ltor_download_policy::DownloadDecisionKind::WarnThenAllow => "warn_then_allow".to_string(),
        ltor_download_policy::DownloadDecisionKind::RequireUserConfirmation => {
            "require_user_confirmation".to_string()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::enforcement_state::EnforcementTransitionError;

    fn ready_adapter() -> NativeActionGateAdapter {
        let mut adapter = NativeActionGateAdapter::from_default_startup().expect("default startup");
        adapter
            .machine_mut()
            .mark_tor_ready_for_tests()
            .expect("tor ready");
        adapter
    }

    #[test]
    fn adapter_blocks_navigation_before_tor_readiness() {
        let adapter = NativeActionGateAdapter::from_default_startup().expect("default startup");
        let response = adapter.gate_navigation("https://example.com");

        assert_eq!(response.gate.decision, "defer");
        assert_eq!(response.gate.internal_reason, "tor_not_ready");
        assert!(response.gate.tor_readiness_required);
        assert!(!response.gate.session_wipe_blocks_action);
    }

    #[test]
    fn adapter_allows_eligible_https_navigation_when_ready() {
        let adapter = ready_adapter();
        let response = adapter.gate_navigation("https://example.com");

        assert_eq!(response.gate.decision, "defer");
        assert_eq!(response.gate.internal_reason, "cef_enforcement_placeholder");
        assert!(!response.gate.tor_readiness_required);
        assert!(!response.gate.session_wipe_blocks_action);
    }

    #[test]
    fn adapter_blocks_unsafe_schemes_safely() {
        let adapter = ready_adapter();
        let response = adapter.gate_navigation("file:///etc/passwd");

        assert_eq!(response.gate.decision, "block");
        assert_eq!(response.gate.internal_reason, "file_url_blocked");
        assert!(!response.requested_url.contains("/Users/"));
    }

    #[test]
    fn adapter_defers_downloads_when_tor_not_ready() {
        let adapter = NativeActionGateAdapter::from_default_startup().expect("default startup");
        let response = adapter.gate_download("https://example.com/file.zip");

        assert_eq!(response.gate.decision, "defer");
        assert_eq!(response.gate.internal_reason, "tor_not_ready");
        assert!(response.gate.tor_readiness_required);
    }

    #[test]
    fn adapter_blocks_downloads_during_session_wipe() {
        let mut adapter = ready_adapter();
        adapter
            .machine_mut()
            .begin_session_wipe()
            .expect("wipe should begin");

        let response = adapter.gate_download("https://example.com/file.zip");
        assert_eq!(response.gate.decision, "block");
        assert_eq!(response.gate.internal_reason, "session_wipe_in_progress");
        assert!(response.gate.session_wipe_blocks_action);
    }

    #[test]
    fn adapter_blocks_new_identity_if_wipe_already_in_progress() {
        let mut adapter = ready_adapter();
        adapter
            .machine_mut()
            .request_new_identity()
            .expect("first request");

        let response = adapter.gate_new_identity();
        assert_eq!(response.gate.decision, "block");
        assert_eq!(
            response.gate.internal_reason,
            "new_identity_already_in_progress"
        );
        assert!(response.gate.session_wipe_blocks_action);
    }

    #[test]
    fn adapter_allows_shutdown_from_non_failed_states() {
        let adapter = ready_adapter();
        let response = adapter.gate_shutdown();
        assert_eq!(response.gate.decision, "allow");
        assert_eq!(response.gate.internal_reason, "shutdown_eligible");
    }

    #[test]
    fn adapter_returns_stable_reason_codes() {
        let adapter = ready_adapter();
        let navigation = adapter.gate_navigation("mailto:test@example.com");
        assert_eq!(navigation.gate.internal_reason, "external_app_launch");

        let download = adapter.gate_download("https://example.com/file.zip");
        assert_eq!(download.gate.internal_reason, "allow");
    }

    #[test]
    fn user_facing_messages_avoid_guaranteed_anonymity_claims() {
        let adapter = ready_adapter();
        for gate in [
            adapter.gate_navigation("https://example.com").gate,
            adapter.gate_download("https://example.com/file.zip").gate,
            adapter.gate_new_identity().gate,
            adapter.gate_shutdown().gate,
            adapter.gate_policy_reload().gate,
        ] {
            assert!(gate.does_not_claim_guaranteed_anonymity(), "{gate:?}");
        }
    }

    #[test]
    fn wired_readiness_advances_navigation_past_tor_not_ready() {
        use std::fs;

        let temp =
            std::env::temp_dir().join(format!("ltor-action-gate-readiness-{}", std::process::id()));
        let _ = fs::create_dir_all(&temp);
        let path = temp.join("tor_status_ready.json");
        let summary =
            crate::prepare_ready_status_file(&path).expect("ready status should be written");

        let mut machine =
            NativeEnforcementStateMachine::from_default_startup_placeholder().expect("startup");
        machine
            .update_tor_status(summary.to_tor_status())
            .expect("tor status should apply");
        let adapter = NativeActionGateAdapter::new(machine);
        let response = adapter.gate_navigation("https://example.com");

        let _ = fs::remove_file(path);
        let _ = fs::remove_dir_all(temp);

        assert_eq!(response.gate.decision, "defer");
        assert_eq!(response.gate.internal_reason, "cef_enforcement_placeholder");
        assert!(!response.gate.tor_readiness_required);
    }

    #[test]
    fn wired_readiness_still_blocks_unsafe_file_urls() {
        use std::fs;

        let temp =
            std::env::temp_dir().join(format!("ltor-action-gate-file-{}", std::process::id()));
        let _ = fs::create_dir_all(&temp);
        let path = temp.join("tor_status_ready.json");
        let summary =
            crate::prepare_ready_status_file(&path).expect("ready status should be written");

        let mut machine =
            NativeEnforcementStateMachine::from_default_startup_placeholder().expect("startup");
        machine
            .update_tor_status(summary.to_tor_status())
            .expect("tor status should apply");
        let adapter = NativeActionGateAdapter::new(machine);
        let response = adapter.gate_navigation("file:///etc/passwd");

        let _ = fs::remove_file(path);
        let _ = fs::remove_dir_all(temp);

        assert_eq!(response.gate.decision, "block");
        assert_eq!(response.gate.internal_reason, "file_url_blocked");
    }

    #[test]
    fn json_round_trip_preserves_response_semantics() {
        let summary =
            NativeActionGateSummary::default_placeholder_summary().expect("summary should build");
        let json = summary.to_json_pretty().expect("serialize");
        let parsed = NativeActionGateBridge::parse_json(&json).expect("parse");

        assert_eq!(parsed, summary);
        assert_eq!(parsed.navigation_https_example.gate.decision, "defer");
        assert_eq!(
            parsed.navigation_https_example.gate.internal_reason,
            "tor_not_ready"
        );
        assert_eq!(
            parsed.navigation_file_url_example.gate.internal_reason,
            "tor_not_ready"
        );
        assert!(parsed.placeholder_only);
    }

    #[test]
    fn request_new_identity_transition_remains_deterministic() {
        let mut adapter = ready_adapter();
        adapter
            .machine_mut()
            .request_new_identity()
            .expect("first request should succeed");

        let second = adapter.machine_mut().request_new_identity();
        assert!(matches!(
            second,
            Err(EnforcementTransitionError::NewIdentityAlreadyInProgress)
        ));
    }
}
