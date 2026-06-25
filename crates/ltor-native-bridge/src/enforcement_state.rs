//! Native enforcement state machine coordinating policy load, Tor readiness,
//! session wipe, and action eligibility before CEF hooks are wired in.

use std::fmt::{Display, Formatter};

use ltor_core::{load_default_policy, text_avoids_guaranteed_anonymity_claims, AppConfig};
use ltor_download_policy::{
    DownloadContext, DownloadDecision, DownloadDecisionKind, DownloadPolicy, DownloadRequest,
};
use ltor_navigation_policy::{
    NavigationContext, NavigationDecision, NavigationDecisionKind, NavigationPolicy,
    NavigationRequest,
};
use ltor_session::NewIdentityState;
use ltor_tor::{TorProcessConfig, TorProcessManager, TorStatus};
use serde::{Deserialize, Serialize};

use crate::{repo_root_from_manifest, NativeBridgeError};

pub const DEFAULT_ENFORCEMENT_STATE_RELATIVE_PATH: &str =
    "apps/desktop/native/generated/enforcement_state.json";

/// High-level native shell enforcement lifecycle state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EnforcementState {
    Starting,
    LoadingPolicy,
    WaitingForTor,
    Ready,
    WipingSession,
    ShuttingDown,
    Failed,
}

impl EnforcementState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Starting => "starting",
            Self::LoadingPolicy => "loading_policy",
            Self::WaitingForTor => "waiting_for_tor",
            Self::Ready => "ready",
            Self::WipingSession => "wiping_session",
            Self::ShuttingDown => "shutting_down",
            Self::Failed => "failed",
        }
    }
}

/// Browser action evaluated by the native enforcement state machine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnforcementActionKind {
    Navigation,
    Download,
    NewIdentity,
    Shutdown,
    PolicyReload,
}

/// Enforcement outcome for a requested browser action.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EnforcementDecisionKind {
    Allow,
    Block,
    Defer,
    RequireUserConfirmation,
}

impl EnforcementDecisionKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Allow => "allow",
            Self::Block => "block",
            Self::Defer => "defer",
            Self::RequireUserConfirmation => "require_user_confirmation",
        }
    }
}

/// Internal, non-user-facing reason for an enforcement decision.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EnforcementInternalReason {
    AllowedByPolicy,
    StartupNotComplete,
    PolicyNotLoaded,
    TorNotReady,
    SessionWipeInProgress,
    ShutdownInProgress,
    EnforcementFailed,
    NewIdentityAlreadyInProgress,
    PolicyReloadPlaceholder,
    NavigationPolicyDecision,
    DownloadPolicyDecision,
    NewIdentityEligible,
    ShutdownEligible,
}

impl EnforcementInternalReason {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::AllowedByPolicy => "allowed_by_policy",
            Self::StartupNotComplete => "startup_not_complete",
            Self::PolicyNotLoaded => "policy_not_loaded",
            Self::TorNotReady => "tor_not_ready",
            Self::SessionWipeInProgress => "session_wipe_in_progress",
            Self::ShutdownInProgress => "shutdown_in_progress",
            Self::EnforcementFailed => "enforcement_failed",
            Self::NewIdentityAlreadyInProgress => "new_identity_already_in_progress",
            Self::PolicyReloadPlaceholder => "policy_reload_placeholder",
            Self::NavigationPolicyDecision => "navigation_policy_decision",
            Self::DownloadPolicyDecision => "download_policy_decision",
            Self::NewIdentityEligible => "new_identity_eligible",
            Self::ShutdownEligible => "shutdown_eligible",
        }
    }
}

/// Decision for a single browser action request.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EnforcementActionDecision {
    pub action: String,
    pub decision: String,
    pub internal_reason: String,
    pub user_safe_message: String,
    pub can_retry_after_tor_ready: bool,
    pub requires_user_confirmation: bool,
}

impl EnforcementActionDecision {
    pub fn new(
        action: EnforcementActionKind,
        kind: EnforcementDecisionKind,
        internal_reason: EnforcementInternalReason,
        user_safe_message: impl Into<String>,
    ) -> Self {
        Self {
            action: action_label(action).to_string(),
            decision: kind.as_str().to_string(),
            internal_reason: internal_reason.as_str().to_string(),
            user_safe_message: user_safe_message.into(),
            can_retry_after_tor_ready: matches!(
                internal_reason,
                EnforcementInternalReason::TorNotReady
            ),
            requires_user_confirmation: kind == EnforcementDecisionKind::RequireUserConfirmation,
        }
    }

    pub fn does_not_claim_guaranteed_anonymity(&self) -> bool {
        text_avoids_guaranteed_anonymity_claims(&self.user_safe_message)
    }
}

/// Coordinates policy load, Tor readiness, wipe state, and action eligibility.
#[derive(Debug, Clone)]
pub struct NativeEnforcementStateMachine {
    state: EnforcementState,
    policy_loaded: bool,
    app_config: Option<AppConfig>,
    tor_status: TorStatus,
    new_identity_state: NewIdentityState,
    navigation_policy: Option<NavigationPolicy>,
    download_policy: Option<DownloadPolicy>,
    failure_message: Option<String>,
}

impl NativeEnforcementStateMachine {
    pub fn new() -> Self {
        Self {
            state: EnforcementState::Starting,
            policy_loaded: false,
            app_config: None,
            tor_status: TorStatus::default_placeholder(),
            new_identity_state: NewIdentityState::Idle,
            navigation_policy: None,
            download_policy: None,
            failure_message: None,
        }
    }

    pub fn state(&self) -> EnforcementState {
        self.state
    }

    pub fn policy_loaded(&self) -> bool {
        self.policy_loaded
    }

    pub fn tor_status(&self) -> &TorStatus {
        &self.tor_status
    }

    pub fn new_identity_state(&self) -> NewIdentityState {
        self.new_identity_state.clone()
    }

    pub fn failure_message(&self) -> Option<&str> {
        self.failure_message.as_deref()
    }

    pub fn can_browse(&self) -> bool {
        self.state == EnforcementState::Ready
            && self.policy_loaded
            && self.tor_status.can_browse()
            && self.new_identity_state == NewIdentityState::Idle
    }

    pub fn begin_loading_policy(&mut self) -> Result<(), EnforcementTransitionError> {
        match self.state {
            EnforcementState::Starting => {
                self.state = EnforcementState::LoadingPolicy;
                Ok(())
            }
            other => Err(EnforcementTransitionError::invalid_transition(
                other,
                "begin_loading_policy",
            )),
        }
    }

    pub fn complete_policy_load(
        &mut self,
        config: AppConfig,
    ) -> Result<(), EnforcementTransitionError> {
        if self.state != EnforcementState::LoadingPolicy {
            return Err(EnforcementTransitionError::invalid_transition(
                self.state,
                "complete_policy_load",
            ));
        }

        self.navigation_policy = Some(NavigationPolicy::from_app_config(&config));
        self.download_policy = Some(DownloadPolicy::from_app_config(&config));
        let manager = TorProcessManager::new(TorProcessConfig::system_default());
        self.tor_status = TorStatus::from_process_manager(
            manager.status(),
            manager.bootstrap_status(),
            manager.config(),
            config.tor_required,
            config.clearnet_fallback_allowed,
        );
        self.app_config = Some(config);
        self.policy_loaded = true;
        self.state = if self.tor_status.can_browse() {
            EnforcementState::Ready
        } else {
            EnforcementState::WaitingForTor
        };
        Ok(())
    }

    pub fn load_default_policy(&mut self) -> Result<(), EnforcementTransitionError> {
        self.begin_loading_policy()?;
        let document = load_default_policy().map_err(|error| {
            self.fail_policy_load(error.to_string());
            EnforcementTransitionError::PolicyLoadFailed
        })?;
        self.complete_policy_load(document.config)
    }

    pub fn fail_policy_load(&mut self, reason: impl Into<String>) {
        self.failure_message = Some(reason.into());
        self.policy_loaded = false;
        self.app_config = None;
        self.navigation_policy = None;
        self.download_policy = None;
        self.state = EnforcementState::Failed;
    }

    pub fn update_tor_status(
        &mut self,
        status: TorStatus,
    ) -> Result<(), EnforcementTransitionError> {
        if self.state == EnforcementState::Failed || self.state == EnforcementState::ShuttingDown {
            self.tor_status = status;
            return Ok(());
        }

        if !self.policy_loaded {
            self.tor_status = status;
            return Ok(());
        }

        self.tor_status = status;

        match self.state {
            EnforcementState::WaitingForTor if self.tor_status.can_browse() => {
                self.state = EnforcementState::Ready;
            }
            EnforcementState::Ready if !self.tor_status.can_browse() => {
                self.state = EnforcementState::WaitingForTor;
            }
            EnforcementState::WipingSession
                if self.new_identity_state == NewIdentityState::Idle =>
            {
                self.state = if self.tor_status.can_browse() {
                    EnforcementState::Ready
                } else {
                    EnforcementState::WaitingForTor
                };
            }
            _ => {}
        }

        Ok(())
    }

    pub fn mark_tor_ready_for_tests(&mut self) -> Result<(), EnforcementTransitionError> {
        let mut manager = TorProcessManager::new(TorProcessConfig::system_default());
        manager.mark_ready_for_tests();
        let config = self
            .app_config
            .clone()
            .unwrap_or_else(|| AppConfig::privacy_defaults());
        let status = TorStatus::from_process_manager(
            manager.status(),
            manager.bootstrap_status(),
            manager.config(),
            config.tor_required,
            config.clearnet_fallback_allowed,
        );
        self.update_tor_status(status)
    }

    pub fn begin_session_wipe(&mut self) -> Result<(), EnforcementTransitionError> {
        if matches!(
            self.state,
            EnforcementState::Failed | EnforcementState::ShuttingDown
        ) {
            return Err(EnforcementTransitionError::invalid_transition(
                self.state,
                "begin_session_wipe",
            ));
        }

        self.state = EnforcementState::WipingSession;
        self.new_identity_state = NewIdentityState::Wiping;
        Ok(())
    }

    pub fn complete_session_wipe(&mut self) -> Result<(), EnforcementTransitionError> {
        if self.state != EnforcementState::WipingSession {
            return Err(EnforcementTransitionError::invalid_transition(
                self.state,
                "complete_session_wipe",
            ));
        }

        self.new_identity_state = NewIdentityState::Idle;
        self.state = if self.tor_status.can_browse() {
            EnforcementState::Ready
        } else {
            EnforcementState::WaitingForTor
        };
        Ok(())
    }

    pub fn request_new_identity(&mut self) -> Result<(), EnforcementTransitionError> {
        if self.state == EnforcementState::WipingSession {
            return Err(EnforcementTransitionError::NewIdentityAlreadyInProgress);
        }

        if matches!(
            self.new_identity_state,
            NewIdentityState::Planning | NewIdentityState::Wiping
        ) {
            return Err(EnforcementTransitionError::NewIdentityAlreadyInProgress);
        }

        if matches!(
            self.state,
            EnforcementState::Failed
                | EnforcementState::ShuttingDown
                | EnforcementState::Starting
                | EnforcementState::LoadingPolicy
        ) {
            return Err(EnforcementTransitionError::invalid_transition(
                self.state,
                "request_new_identity",
            ));
        }

        self.state = EnforcementState::WipingSession;
        self.new_identity_state = NewIdentityState::Planning;
        Ok(())
    }

    pub fn begin_new_identity_wipe(&mut self) -> Result<(), EnforcementTransitionError> {
        if self.new_identity_state != NewIdentityState::Planning {
            return Err(EnforcementTransitionError::invalid_transition(
                self.state,
                "begin_new_identity_wipe",
            ));
        }

        self.state = EnforcementState::WipingSession;
        self.new_identity_state = NewIdentityState::Wiping;
        Ok(())
    }

    pub fn complete_new_identity(&mut self) -> Result<(), EnforcementTransitionError> {
        if !matches!(
            self.new_identity_state,
            NewIdentityState::Planning | NewIdentityState::Wiping
        ) {
            return Err(EnforcementTransitionError::invalid_transition(
                self.state,
                "complete_new_identity",
            ));
        }

        self.new_identity_state = NewIdentityState::Complete;
        self.state = if self.tor_status.can_browse() {
            EnforcementState::Ready
        } else {
            EnforcementState::WaitingForTor
        };
        self.new_identity_state = NewIdentityState::Idle;
        Ok(())
    }

    pub fn begin_shutdown(&mut self) -> Result<(), EnforcementTransitionError> {
        if self.state == EnforcementState::Failed {
            return Err(EnforcementTransitionError::invalid_transition(
                self.state,
                "begin_shutdown",
            ));
        }

        self.state = EnforcementState::ShuttingDown;
        Ok(())
    }

    pub fn evaluate_navigation(&self, url: &str) -> EnforcementActionDecision {
        if let Some(decision) = self.pre_policy_gate(EnforcementActionKind::Navigation) {
            return decision;
        }

        let policy = self
            .navigation_policy
            .as_ref()
            .expect("policy gate ensures navigation policy is loaded");
        let context = self.navigation_context();
        let navigation = policy
            .evaluate(&NavigationRequest::new(url), &context)
            .expect("navigation evaluation should succeed for test URLs");

        self.from_navigation_decision(&navigation)
    }

    pub fn evaluate_download(&self, url: &str) -> EnforcementActionDecision {
        if let Some(decision) = self.pre_policy_gate(EnforcementActionKind::Download) {
            return decision;
        }

        let policy = self
            .download_policy
            .as_ref()
            .expect("policy gate ensures download policy is loaded");
        let context = self.download_context();
        let download = policy
            .evaluate(&DownloadRequest::new(url), &context)
            .expect("download evaluation should succeed for test URLs");

        self.from_download_decision(&download)
    }

    pub fn evaluate_new_identity(&self) -> EnforcementActionDecision {
        if self.state == EnforcementState::Failed {
            return Self::blocked(
                EnforcementActionKind::NewIdentity,
                EnforcementInternalReason::EnforcementFailed,
                self.failure_user_message(),
            );
        }

        if self.state == EnforcementState::ShuttingDown {
            return Self::blocked(
                EnforcementActionKind::NewIdentity,
                EnforcementInternalReason::ShutdownInProgress,
                "New Identity is unavailable while the browser is shutting down.",
            );
        }

        if self.state == EnforcementState::WipingSession
            || matches!(
                self.new_identity_state,
                NewIdentityState::Planning | NewIdentityState::Wiping
            )
        {
            return Self::blocked(
                EnforcementActionKind::NewIdentity,
                EnforcementInternalReason::NewIdentityAlreadyInProgress,
                "New Identity is already in progress.",
            );
        }

        if !self.policy_loaded {
            return Self::deferred(
                EnforcementActionKind::NewIdentity,
                EnforcementInternalReason::PolicyNotLoaded,
                "New Identity is unavailable until browser policy is loaded.",
            );
        }

        EnforcementActionDecision::new(
            EnforcementActionKind::NewIdentity,
            EnforcementDecisionKind::Allow,
            EnforcementInternalReason::NewIdentityEligible,
            "New Identity can be requested. Session wipe planning is placeholder-only until CEF integration is wired.",
        )
    }

    pub fn evaluate_shutdown(&self) -> EnforcementActionDecision {
        if self.state == EnforcementState::Failed {
            return Self::blocked(
                EnforcementActionKind::Shutdown,
                EnforcementInternalReason::EnforcementFailed,
                self.failure_user_message(),
            );
        }

        EnforcementActionDecision::new(
            EnforcementActionKind::Shutdown,
            EnforcementDecisionKind::Allow,
            EnforcementInternalReason::ShutdownEligible,
            "Browser shutdown can proceed.",
        )
    }

    pub fn evaluate_policy_reload(&self) -> EnforcementActionDecision {
        if let Some(decision) = self.pre_policy_gate(EnforcementActionKind::PolicyReload) {
            return decision;
        }

        EnforcementActionDecision::new(
            EnforcementActionKind::PolicyReload,
            EnforcementDecisionKind::Defer,
            EnforcementInternalReason::PolicyReloadPlaceholder,
            "Policy reload is planned for a future native bridge release and is not active in this placeholder build.",
        )
    }

    pub fn inspect_navigation_decision(&self, url: &str) -> Option<NavigationDecision> {
        if !self.policy_loaded {
            return None;
        }

        let policy = self.navigation_policy.as_ref()?;
        policy
            .evaluate(&NavigationRequest::new(url), &self.navigation_context())
            .ok()
    }

    pub fn inspect_download_decision(&self, url: &str) -> Option<DownloadDecision> {
        if !self.policy_loaded {
            return None;
        }

        let policy = self.download_policy.as_ref()?;
        policy
            .evaluate(&DownloadRequest::new(url), &self.download_context())
            .ok()
    }

    pub fn from_default_startup_placeholder() -> Result<Self, NativeBridgeError> {
        let mut machine = Self::new();
        machine
            .load_default_policy()
            .map_err(|error| NativeBridgeError::enforcement(error.to_string()))?;
        Ok(machine)
    }

    fn pre_policy_gate(&self, action: EnforcementActionKind) -> Option<EnforcementActionDecision> {
        if self.state == EnforcementState::Failed {
            return Some(Self::blocked(
                action,
                EnforcementInternalReason::EnforcementFailed,
                self.failure_user_message(),
            ));
        }

        if self.state == EnforcementState::ShuttingDown
            && matches!(
                action,
                EnforcementActionKind::Navigation
                    | EnforcementActionKind::Download
                    | EnforcementActionKind::NewIdentity
                    | EnforcementActionKind::PolicyReload
            )
        {
            return Some(Self::blocked(
                action,
                EnforcementInternalReason::ShutdownInProgress,
                "This action is unavailable while the browser is shutting down.",
            ));
        }

        if matches!(
            self.state,
            EnforcementState::Starting | EnforcementState::LoadingPolicy
        ) {
            return Some(Self::deferred(
                action,
                EnforcementInternalReason::StartupNotComplete,
                "This action is unavailable until native startup completes.",
            ));
        }

        if !self.policy_loaded {
            return Some(Self::deferred(
                action,
                EnforcementInternalReason::PolicyNotLoaded,
                "This action is unavailable until browser policy is loaded.",
            ));
        }

        if self.state == EnforcementState::WipingSession
            || matches!(
                self.new_identity_state,
                NewIdentityState::Planning | NewIdentityState::Wiping
            )
        {
            return Some(Self::blocked(
                action,
                EnforcementInternalReason::SessionWipeInProgress,
                "This action is unavailable while session wipe planning is in progress.",
            ));
        }

        if !self.tor_status.can_browse() {
            return Some(Self::deferred(
                action,
                EnforcementInternalReason::TorNotReady,
                self.tor_status.user_safe_message().to_string(),
            ));
        }

        if self.state != EnforcementState::Ready {
            return Some(Self::deferred(
                action,
                EnforcementInternalReason::StartupNotComplete,
                "This action is unavailable until the native shell is ready.",
            ));
        }

        None
    }

    fn navigation_context(&self) -> NavigationContext {
        NavigationContext::from_tor_status(&self.tor_status, self.new_identity_state.clone())
    }

    fn download_context(&self) -> DownloadContext {
        DownloadContext::from_tor_status(&self.tor_status, self.new_identity_state.clone())
    }

    fn from_navigation_decision(&self, decision: &NavigationDecision) -> EnforcementActionDecision {
        let (kind, requires_confirmation) = match decision.kind {
            NavigationDecisionKind::Allow => (EnforcementDecisionKind::Allow, false),
            NavigationDecisionKind::Block => (EnforcementDecisionKind::Block, false),
            NavigationDecisionKind::Defer => (EnforcementDecisionKind::Defer, false),
            NavigationDecisionKind::WarnThenAllow => {
                (EnforcementDecisionKind::RequireUserConfirmation, true)
            }
        };

        EnforcementActionDecision {
            action: action_label(EnforcementActionKind::Navigation).to_string(),
            decision: kind.as_str().to_string(),
            internal_reason: EnforcementInternalReason::NavigationPolicyDecision
                .as_str()
                .to_string(),
            user_safe_message: decision.user_safe_message.clone(),
            can_retry_after_tor_ready: decision.can_retry_after_tor_ready,
            requires_user_confirmation: requires_confirmation,
        }
    }

    fn from_download_decision(&self, decision: &DownloadDecision) -> EnforcementActionDecision {
        let (kind, requires_confirmation) = match decision.kind {
            DownloadDecisionKind::Allow => (EnforcementDecisionKind::Allow, false),
            DownloadDecisionKind::Block => (EnforcementDecisionKind::Block, false),
            DownloadDecisionKind::DeferUntilTorReady => (EnforcementDecisionKind::Defer, false),
            DownloadDecisionKind::WarnThenAllow | DownloadDecisionKind::RequireUserConfirmation => {
                (EnforcementDecisionKind::RequireUserConfirmation, true)
            }
        };

        EnforcementActionDecision {
            action: action_label(EnforcementActionKind::Download).to_string(),
            decision: kind.as_str().to_string(),
            internal_reason: EnforcementInternalReason::DownloadPolicyDecision
                .as_str()
                .to_string(),
            user_safe_message: decision.user_safe_message.clone(),
            can_retry_after_tor_ready: decision.kind == DownloadDecisionKind::DeferUntilTorReady,
            requires_user_confirmation: requires_confirmation,
        }
    }

    fn blocked(
        action: EnforcementActionKind,
        reason: EnforcementInternalReason,
        message: impl Into<String>,
    ) -> EnforcementActionDecision {
        EnforcementActionDecision::new(action, EnforcementDecisionKind::Block, reason, message)
    }

    fn deferred(
        action: EnforcementActionKind,
        reason: EnforcementInternalReason,
        message: impl Into<String>,
    ) -> EnforcementActionDecision {
        EnforcementActionDecision::new(action, EnforcementDecisionKind::Defer, reason, message)
    }

    fn failure_user_message(&self) -> String {
        self.failure_message.clone().unwrap_or_else(|| {
            "Browser startup failed during policy loading. Browsing is blocked.".to_string()
        })
    }
}

impl Default for NativeEnforcementStateMachine {
    fn default() -> Self {
        Self::new()
    }
}

/// JSON summary of the native enforcement state for placeholder bridging.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NativeEnforcementStateSummary {
    pub enforcement_state: String,
    pub policy_loaded: bool,
    pub tor_required: bool,
    pub tor_status: String,
    pub can_browse: bool,
    pub can_navigate: bool,
    pub can_download: bool,
    pub new_identity_allowed: bool,
    pub shutdown_allowed: bool,
    pub policy_reload_allowed: bool,
    pub new_identity_state: String,
    pub failure_message: String,
    pub user_safe_message: String,
    pub placeholder_only: bool,
    pub bridge_mode: String,
}

impl NativeEnforcementStateSummary {
    pub fn from_state_machine(machine: &NativeEnforcementStateMachine) -> Self {
        let navigation = machine.evaluate_navigation("https://example.com");
        let download = machine.evaluate_download("https://example.com/file.zip");
        let new_identity = machine.evaluate_new_identity();
        let shutdown = machine.evaluate_shutdown();
        let policy_reload = machine.evaluate_policy_reload();

        Self {
            enforcement_state: machine.state().as_str().to_string(),
            policy_loaded: machine.policy_loaded(),
            tor_required: machine.tor_status().tor_required,
            tor_status: machine.tor_status().kind.as_str().to_string(),
            can_browse: machine.can_browse(),
            can_navigate: navigation.decision == EnforcementDecisionKind::Allow.as_str(),
            can_download: download.decision == EnforcementDecisionKind::Allow.as_str(),
            new_identity_allowed: new_identity.decision == EnforcementDecisionKind::Allow.as_str(),
            shutdown_allowed: shutdown.decision == EnforcementDecisionKind::Allow.as_str(),
            policy_reload_allowed: policy_reload.decision
                == EnforcementDecisionKind::Allow.as_str(),
            new_identity_state: machine.new_identity_state().as_str().to_string(),
            failure_message: machine.failure_message().unwrap_or_default().to_string(),
            user_safe_message: machine.tor_status().user_safe_message().to_string(),
            placeholder_only: true,
            bridge_mode: "json_file_placeholder".to_string(),
        }
    }

    pub fn default_placeholder_summary() -> Result<Self, NativeBridgeError> {
        let machine = NativeEnforcementStateMachine::from_default_startup_placeholder()?;
        Ok(Self::from_state_machine(&machine))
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

    pub fn does_not_claim_guaranteed_anonymity(&self) -> bool {
        text_avoids_guaranteed_anonymity_claims(&self.user_safe_message)
    }
}

pub struct NativeEnforcementStateBridge;

impl NativeEnforcementStateBridge {
    pub fn default_summary_path() -> std::path::PathBuf {
        repo_root_from_manifest().join(DEFAULT_ENFORCEMENT_STATE_RELATIVE_PATH)
    }

    pub fn parse_json(json: &str) -> Result<NativeEnforcementStateSummary, NativeBridgeError> {
        serde_json::from_str(json).map_err(NativeBridgeError::from_json)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EnforcementTransitionError {
    InvalidTransition {
        state: EnforcementState,
        action: &'static str,
    },
    PolicyLoadFailed,
    NewIdentityAlreadyInProgress,
}

impl EnforcementTransitionError {
    fn invalid_transition(state: EnforcementState, action: &'static str) -> Self {
        Self::InvalidTransition { state, action }
    }
}

impl Display for EnforcementTransitionError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidTransition { state, action } => {
                write!(
                    formatter,
                    "invalid enforcement transition `{action}` from state `{}`",
                    state.as_str()
                )
            }
            Self::PolicyLoadFailed => write!(formatter, "policy load failed"),
            Self::NewIdentityAlreadyInProgress => {
                write!(formatter, "new identity request already in progress")
            }
        }
    }
}

impl std::error::Error for EnforcementTransitionError {}

fn action_label(action: EnforcementActionKind) -> &'static str {
    match action {
        EnforcementActionKind::Navigation => "navigation",
        EnforcementActionKind::Download => "download",
        EnforcementActionKind::NewIdentity => "new_identity",
        EnforcementActionKind::Shutdown => "shutdown",
        EnforcementActionKind::PolicyReload => "policy_reload",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ltor_core::AppConfig;

    fn ready_machine() -> NativeEnforcementStateMachine {
        let mut machine = NativeEnforcementStateMachine::new();
        machine
            .load_default_policy()
            .expect("default policy should load");
        machine
            .mark_tor_ready_for_tests()
            .expect("tor should become ready");
        machine
    }

    #[test]
    fn startup_begins_in_non_browsable_state() {
        let machine = NativeEnforcementStateMachine::new();
        assert_eq!(machine.state(), EnforcementState::Starting);
        assert!(!machine.can_browse());

        let decision = machine.evaluate_navigation("https://example.com");
        assert_eq!(decision.decision, "defer");
        assert_eq!(decision.internal_reason, "startup_not_complete");
    }

    #[test]
    fn policy_loaded_without_tor_still_blocks_browsing() {
        let mut machine = NativeEnforcementStateMachine::new();
        machine
            .load_default_policy()
            .expect("default policy should load");

        assert_eq!(machine.state(), EnforcementState::WaitingForTor);
        assert!(!machine.can_browse());

        let navigation = machine.evaluate_navigation("https://example.com");
        assert_eq!(navigation.decision, "defer");
        assert_eq!(navigation.internal_reason, "tor_not_ready");

        let download = machine.evaluate_download("https://example.com/file.zip");
        assert_eq!(download.decision, "defer");
        assert_eq!(download.internal_reason, "tor_not_ready");
    }

    #[test]
    fn tor_ready_with_safe_policy_allows_eligible_actions() {
        let machine = ready_machine();

        assert_eq!(machine.state(), EnforcementState::Ready);
        assert!(machine.can_browse());

        let navigation = machine.evaluate_navigation("https://example.com");
        assert_eq!(navigation.decision, "defer");
        assert_eq!(navigation.internal_reason, "navigation_policy_decision");

        let download = machine.evaluate_download("https://example.com/file.zip");
        assert_eq!(download.decision, "allow");
    }

    #[test]
    fn wipe_state_blocks_navigation_and_downloads() {
        let mut machine = ready_machine();
        machine
            .begin_session_wipe()
            .expect("session wipe should begin");

        let navigation = machine.evaluate_navigation("https://example.com");
        assert_eq!(navigation.decision, "block");
        assert_eq!(navigation.internal_reason, "session_wipe_in_progress");

        let download = machine.evaluate_download("https://example.com/file.zip");
        assert_eq!(download.decision, "block");
    }

    #[test]
    fn failed_policy_state_blocks_navigation_and_downloads() {
        let mut machine = NativeEnforcementStateMachine::new();
        machine.begin_loading_policy().expect("loading");
        machine.fail_policy_load("unsafe policy");

        assert_eq!(machine.state(), EnforcementState::Failed);

        let navigation = machine.evaluate_navigation("https://example.com");
        assert_eq!(navigation.decision, "block");
        assert_eq!(navigation.internal_reason, "enforcement_failed");
    }

    #[test]
    fn new_identity_cannot_start_twice() {
        let mut machine = ready_machine();
        machine
            .request_new_identity()
            .expect("first request should succeed");

        let second = machine.request_new_identity();
        assert!(matches!(
            second,
            Err(EnforcementTransitionError::NewIdentityAlreadyInProgress)
        ));

        let blocked = machine.evaluate_new_identity();
        assert_eq!(blocked.decision, "block");
        assert_eq!(blocked.internal_reason, "new_identity_already_in_progress");
    }

    #[test]
    fn shutdown_suppresses_new_navigation_and_downloads() {
        let mut machine = ready_machine();
        machine.begin_shutdown().expect("shutdown should begin");

        let navigation = machine.evaluate_navigation("https://example.com");
        assert_eq!(navigation.decision, "block");
        assert_eq!(navigation.internal_reason, "shutdown_in_progress");

        let download = machine.evaluate_download("https://example.com/file.zip");
        assert_eq!(download.decision, "block");

        let shutdown = machine.evaluate_shutdown();
        assert_eq!(shutdown.decision, "allow");
    }

    #[test]
    fn user_facing_messages_avoid_guaranteed_anonymity_claims() {
        let machine = ready_machine();
        for decision in [
            machine.evaluate_navigation("https://example.com"),
            machine.evaluate_download("https://example.com/file.zip"),
            machine.evaluate_new_identity(),
            machine.evaluate_shutdown(),
            machine.evaluate_policy_reload(),
        ] {
            assert!(
                decision.does_not_claim_guaranteed_anonymity(),
                "{decision:?}"
            );
        }
    }

    #[test]
    fn state_transitions_are_deterministic() {
        let mut machine = NativeEnforcementStateMachine::new();
        assert_eq!(machine.state(), EnforcementState::Starting);

        machine.begin_loading_policy().expect("loading");
        assert_eq!(machine.state(), EnforcementState::LoadingPolicy);

        machine
            .complete_policy_load(AppConfig::privacy_defaults())
            .expect("policy load");
        assert_eq!(machine.state(), EnforcementState::WaitingForTor);

        machine
            .mark_tor_ready_for_tests()
            .expect("tor ready transition");
        assert_eq!(machine.state(), EnforcementState::Ready);

        machine.begin_shutdown().expect("shutdown");
        assert_eq!(machine.state(), EnforcementState::ShuttingDown);
    }

    #[test]
    fn summary_json_round_trip_preserves_placeholder_state() {
        let summary =
            NativeEnforcementStateSummary::default_placeholder_summary().expect("summary");
        let json = summary.to_json_pretty().expect("serialize");
        let parsed = NativeEnforcementStateBridge::parse_json(&json).expect("parse");

        assert_eq!(parsed, summary);
        assert!(summary.placeholder_only);
        assert!(!summary.can_browse);
        assert!(summary.does_not_claim_guaranteed_anonymity());
    }
}
