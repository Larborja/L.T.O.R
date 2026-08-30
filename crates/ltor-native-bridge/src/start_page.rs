use std::fs;
use std::path::{Path, PathBuf};

use ltor_core::text_avoids_guaranteed_anonymity_claims;
use ltor_tor::{TorProcessConfig, TorProcessManager, TorStatus};
use serde::{Deserialize, Serialize};

use crate::{
    action_gate::NativeActionGateSummary, enforcement_state::NativeEnforcementStateSummary,
    repo_root_from_manifest, safe_path_label, NativeActionGateAdapter, NativeBridgeError,
    NativeEnforcementStateMachine, NativePolicySummary, NativeTorRuntimeSummary,
    NativeTorStatusSummary, TorReadinessSummary,
};

pub const DEFAULT_START_PAGE_SUMMARY_RELATIVE_PATH: &str =
    "apps/desktop/native/generated/start_page_summary.json";

/// High-level start page state shown when browsing is locked or transitioning.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StartPageState {
    LockedWaitingForTor,
    ReadyPlaceholder,
    Failed,
    WipingSession,
    Shutdown,
}

impl StartPageState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::LockedWaitingForTor => "locked_waiting_for_tor",
            Self::ReadyPlaceholder => "ready_placeholder",
            Self::Failed => "failed",
            Self::WipingSession => "wiping_session",
            Self::Shutdown => "shutdown",
        }
    }
}

/// Sample navigation decision surfaced on the start page.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StartPageNavigationSample {
    pub requested_url: String,
    pub decision: String,
    pub internal_reason: String,
    pub user_safe_message: String,
}

/// JSON-friendly start page / status summary for the native shell and UI placeholder.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NativeStartPageSummary {
    pub page_state: String,
    pub browsing_locked: bool,
    pub tor_status: NativeTorStatusSummary,
    pub tor_runtime: NativeTorRuntimeSummary,
    #[serde(default = "default_readiness_state")]
    pub tor_readiness_state: String,
    pub enforcement_state: NativeEnforcementStateSummary,
    pub navigation_sample: StartPageNavigationSample,
    pub security_level: String,
    pub new_identity_state: String,
    pub user_facing_title: String,
    pub user_facing_message: String,
    pub primary_action_label: String,
    pub secondary_action_label: String,
    pub warning_disclaimer: String,
    pub internal_reason_code: String,
    pub placeholder_only: bool,
    pub bridge_mode: String,
}

impl NativeStartPageSummary {
    pub fn default_placeholder_summary() -> Result<Self, NativeBridgeError> {
        let policy = NativePolicySummary::load_from_default_policy()?;
        let (readiness, tor_status) = crate::wire_local_tor_readiness()?;
        let tor_runtime = NativeTorRuntimeSummary::from_current_env();
        let adapter = NativeActionGateAdapter::from_wired_local_readiness()?;
        let enforcement = NativeEnforcementStateSummary::from_state_machine(adapter.machine());
        let action_gate = NativeActionGateSummary::from_adapter(&adapter);
        Ok(Self::compose_with_readiness(
            &policy,
            &tor_status,
            &tor_runtime,
            &enforcement,
            &action_gate,
            &readiness,
        ))
    }

    pub fn ready_placeholder_summary_for_tests() -> Result<Self, NativeBridgeError> {
        let policy = NativePolicySummary::load_from_default_policy()?;
        let mut manager = TorProcessManager::new(TorProcessConfig::system_default());
        manager.mark_ready_for_tests();
        let tor_status = NativeTorStatusSummary::from_tor_status(&TorStatus::from_process_manager(
            manager.status(),
            manager.bootstrap_status(),
            manager.config(),
            true,
            false,
        ));
        let tor_runtime = NativeTorRuntimeSummary::default_placeholder_summary();
        let mut machine = NativeEnforcementStateMachine::from_default_startup_placeholder()?;
        machine
            .mark_tor_ready_for_tests()
            .map_err(|error| NativeBridgeError::enforcement(error.to_string()))?;
        let enforcement = NativeEnforcementStateSummary::from_state_machine(&machine);
        let adapter = NativeActionGateAdapter::new(machine);
        let action_gate = NativeActionGateSummary::from_adapter(&adapter);
        Ok(Self::compose(
            &policy,
            &tor_status,
            &tor_runtime,
            &enforcement,
            &action_gate,
        ))
    }

    pub fn wiping_session_summary_for_tests() -> Result<Self, NativeBridgeError> {
        let policy = NativePolicySummary::load_from_default_policy()?;
        let tor_status = NativeTorStatusSummary::from_default_process_manager()?;
        let tor_runtime = NativeTorRuntimeSummary::default_placeholder_summary();
        let mut machine = NativeEnforcementStateMachine::from_default_startup_placeholder()?;
        machine
            .begin_session_wipe()
            .map_err(|error| NativeBridgeError::enforcement(error.to_string()))?;
        let enforcement = NativeEnforcementStateSummary::from_state_machine(&machine);
        let adapter = NativeActionGateAdapter::new(machine);
        let action_gate = NativeActionGateSummary::from_adapter(&adapter);
        Ok(Self::compose(
            &policy,
            &tor_status,
            &tor_runtime,
            &enforcement,
            &action_gate,
        ))
    }

    pub fn failed_summary_for_tests() -> Result<Self, NativeBridgeError> {
        let policy = NativePolicySummary::load_from_default_policy()?;
        let mut manager = TorProcessManager::new(TorProcessConfig::system_default());
        let _ = manager.start();
        let tor_status = NativeTorStatusSummary::from_tor_status(&TorStatus::from_process_manager(
            manager.status(),
            manager.bootstrap_status(),
            manager.config(),
            true,
            false,
        ));
        let tor_runtime = NativeTorRuntimeSummary::default_placeholder_summary();
        let enforcement = NativeEnforcementStateSummary::default_placeholder_summary()?;
        let action_gate = NativeActionGateSummary::default_placeholder_summary()?;
        Ok(Self::compose(
            &policy,
            &tor_status,
            &tor_runtime,
            &enforcement,
            &action_gate,
        ))
    }

    pub fn compose(
        policy: &NativePolicySummary,
        tor_status: &NativeTorStatusSummary,
        tor_runtime: &NativeTorRuntimeSummary,
        enforcement: &NativeEnforcementStateSummary,
        action_gate: &NativeActionGateSummary,
    ) -> Self {
        Self::compose_with_readiness(
            policy,
            tor_status,
            tor_runtime,
            enforcement,
            action_gate,
            &TorReadinessSummary {
                readiness_state: tor_status.readiness_state.clone(),
                can_browse: tor_status.can_browse,
                browsing_locked: !tor_status.can_browse,
                status_file_present: false,
                status_file_label: "default".to_string(),
                tor_status: tor_status.tor_status.clone(),
                readiness_source: "compose".to_string(),
                tor_spawned: tor_runtime.tor_spawn_enabled,
            },
        )
    }

    pub fn compose_with_readiness(
        policy: &NativePolicySummary,
        tor_status: &NativeTorStatusSummary,
        tor_runtime: &NativeTorRuntimeSummary,
        enforcement: &NativeEnforcementStateSummary,
        action_gate: &NativeActionGateSummary,
        readiness: &TorReadinessSummary,
    ) -> Self {
        let page_state = derive_page_state(enforcement, tor_status, readiness);
        let browsing_locked = readiness.browsing_locked || !readiness.can_browse;
        let navigation_sample = StartPageNavigationSample {
            requested_url: action_gate.navigation_https_example.requested_url.clone(),
            decision: action_gate.sample_navigation_https_decision.clone(),
            internal_reason: action_gate.sample_navigation_https_reason.clone(),
            user_safe_message: action_gate
                .navigation_https_example
                .gate
                .user_safe_message
                .clone(),
        };
        let (title, message, primary, secondary, reason_code) =
            copy_for_state(page_state, tor_status, enforcement, tor_runtime);

        let mut page_state_label = page_state.as_str().to_string();
        if packaged_path_a_enabled() {
            if tor_status.can_browse && tor_status.cef_proxy_applied {
                page_state_label = "tor_proxy_ready_browsing_enabled_private_alpha".to_string();
            } else if tor_status.cef_proxy_status == "failed" {
                page_state_label = "locked_cef_proxy_failed".to_string();
            } else if tor_status.cef_proxy_status == "applying"
                || tor_status.cef_proxy_status == "pending"
            {
                page_state_label = "locked_cef_proxy_applying".to_string();
            } else if tor_status.tor_status == "ready"
                && tor_status.socks_ready
                && !tor_status.cef_proxy_applied
            {
                page_state_label = "locked_tor_ready_pending_cef_proxy_validation".to_string();
            } else if tor_status.tor_status == "ready" && !readiness.can_browse {
                page_state_label = "locked_tor_ready_pending_browsing_validation".to_string();
            }
        }

        Self {
            page_state: page_state_label,
            browsing_locked,
            tor_status: tor_status.clone(),
            tor_runtime: tor_runtime.clone(),
            tor_readiness_state: readiness.readiness_state.clone(),
            enforcement_state: enforcement.clone(),
            navigation_sample,
            security_level: policy.security_level.clone(),
            new_identity_state: enforcement.new_identity_state.clone(),
            user_facing_title: title,
            user_facing_message: message,
            primary_action_label: primary,
            secondary_action_label: secondary,
            warning_disclaimer: policy.privacy_disclaimer.clone(),
            internal_reason_code: reason_code,
            placeholder_only: true,
            bridge_mode: "json_file_placeholder".to_string(),
        }
    }

    pub fn to_json_pretty(&self) -> Result<String, NativeBridgeError> {
        serde_json::to_string_pretty(self).map_err(NativeBridgeError::from_serialize)
    }

    pub fn write_json_file(path: impl AsRef<Path>) -> Result<(), NativeBridgeError> {
        Self::default_placeholder_summary()?.write_to_path(path)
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
        text_avoids_guaranteed_anonymity_claims(&self.user_facing_title)
            && text_avoids_guaranteed_anonymity_claims(&self.user_facing_message)
            && text_avoids_guaranteed_anonymity_claims(&self.warning_disclaimer)
    }
}

pub struct NativeStartPageBridge;

impl NativeStartPageBridge {
    pub fn parse_json(json: &str) -> Result<NativeStartPageSummary, NativeBridgeError> {
        serde_json::from_str(json).map_err(NativeBridgeError::from_json)
    }

    pub fn default_summary_path() -> PathBuf {
        repo_root_from_manifest().join(DEFAULT_START_PAGE_SUMMARY_RELATIVE_PATH)
    }
}

fn derive_page_state(
    enforcement: &NativeEnforcementStateSummary,
    tor_status: &NativeTorStatusSummary,
    readiness: &TorReadinessSummary,
) -> StartPageState {
    if !readiness.can_browse {
        if enforcement.enforcement_state == "shutting_down" {
            return StartPageState::Shutdown;
        }

        if enforcement.enforcement_state == "failed" || tor_status.tor_status == "failed" {
            return StartPageState::Failed;
        }

        if enforcement.enforcement_state == "wiping_session"
            || matches!(
                enforcement.new_identity_state.as_str(),
                "planning" | "wiping"
            )
        {
            return StartPageState::WipingSession;
        }

        return StartPageState::LockedWaitingForTor;
    }

    if enforcement.enforcement_state == "shutting_down" {
        return StartPageState::Shutdown;
    }

    if enforcement.enforcement_state == "failed" || tor_status.tor_status == "failed" {
        return StartPageState::Failed;
    }

    if enforcement.enforcement_state == "wiping_session"
        || matches!(
            enforcement.new_identity_state.as_str(),
            "planning" | "wiping"
        )
    {
        return StartPageState::WipingSession;
    }

    if enforcement.can_browse && tor_status.can_browse {
        return StartPageState::ReadyPlaceholder;
    }

    StartPageState::LockedWaitingForTor
}

fn default_readiness_state() -> String {
    "not_configured".to_string()
}

fn packaged_path_a_enabled() -> bool {
    match std::env::var("LTOR_PACKAGED_PATH_A") {
        Ok(value) => matches!(value.trim(), "1" | "true" | "yes" | "YES" | "TRUE"),
        Err(_) => false,
    }
}

fn copy_for_state(
    state: StartPageState,
    tor_status: &NativeTorStatusSummary,
    enforcement: &NativeEnforcementStateSummary,
    tor_runtime: &NativeTorRuntimeSummary,
) -> (String, String, String, String, String) {
    match state {
        StartPageState::ReadyPlaceholder => (
            if packaged_path_a_enabled() && tor_status.cef_proxy_applied && tor_status.can_browse {
                "Tor proxy ready — private-alpha browsing enabled".to_string()
            } else {
                "Start page placeholder — browsing preview unlocked".to_string()
            },
            if packaged_path_a_enabled() && tor_status.cef_proxy_applied && tor_status.can_browse {
                "Bundled Tor SOCKS is ready and CEF proxy is applied. Basic navigation and search \
                 use the main window only (popups/new tabs blocked). Does not guarantee anonymity. \
                 Leak tests have not been run."
                    .to_string()
            } else {
                "Tor-first routing is ready in this placeholder build. Real CEF navigation and \
                 enforcement are not active yet."
                    .to_string()
            },
            if packaged_path_a_enabled() && tor_status.cef_proxy_applied && tor_status.can_browse {
                "Try a basic search".to_string()
            } else {
                "Preview navigation policy".to_string()
            },
            "Plan New Identity".to_string(),
            if packaged_path_a_enabled() && tor_status.cef_proxy_applied && tor_status.can_browse {
                "start_page_tor_proxy_ready_browsing_enabled".to_string()
            } else {
                "start_page_ready_placeholder".to_string()
            },
        ),
        StartPageState::Failed => (
            "Browsing unavailable — Tor runtime failed".to_string(),
            if tor_status.error_message.is_empty() {
                enforcement.user_safe_message.clone()
            } else {
                tor_status.user_safe_message.clone()
            },
            "Review Tor status".to_string(),
            "Shut down safely".to_string(),
            "start_page_failed".to_string(),
        ),
        StartPageState::WipingSession => (
            "Session wipe in progress".to_string(),
            "New Identity wipe planning is running. Browsing stays locked until the placeholder \
             wipe sequence completes."
                .to_string(),
            "Wait for wipe to finish".to_string(),
            "Review wipe plan".to_string(),
            "start_page_wiping_session".to_string(),
        ),
        StartPageState::Shutdown => (
            "Lethe Browser is shutting down".to_string(),
            "The browser shell is closing. Session wipe-on-close remains placeholder-only in \
             this build."
                .to_string(),
            "Finish shutdown".to_string(),
            "Cancel shutdown".to_string(),
            "start_page_shutdown".to_string(),
        ),
        StartPageState::LockedWaitingForTor => {
            let (title, message, reason) = match tor_status.tor_status.as_str() {
                "bootstrapping" => (
                    "Browsing locked — Tor bootstrapping".to_string(),
                    format!(
                        "Lethe Browser is bootstrapping Tor ({}% — {}). Browsing stays locked until \
                         SOCKS readiness is confirmed. Does not guarantee anonymity.",
                        tor_status.bootstrap_percent, tor_status.user_safe_message
                    ),
                    "start_page_locked_bootstrapping".to_string(),
                ),
                "ready" => {
                    if tor_status.cef_proxy_status == "failed" {
                        (
                            "Browsing locked — CEF proxy failed".to_string(),
                            "Tor SOCKS was ready but CEF proxy application failed. Browsing stays \
                             locked. Does not guarantee anonymity."
                                .to_string(),
                            "start_page_locked_cef_proxy_failed".to_string(),
                        )
                    } else if tor_status.cef_proxy_status == "applying" {
                        (
                            "Browsing locked — applying CEF proxy".to_string(),
                            "Tor SOCKS is ready. Lethe Browser is applying CEF proxy settings for \
                             local Tor SOCKS routing. Browsing stays locked until this completes."
                                .to_string(),
                            "start_page_locked_cef_proxy_applying".to_string(),
                        )
                    } else {
                        (
                            "Browsing locked — Tor SOCKS ready".to_string(),
                            "Tor bootstrap completed and local SOCKS is reachable. Browsing remains \
                             locked pending CEF proxy validation. Does not guarantee anonymity."
                                .to_string(),
                            "start_page_locked_tor_ready".to_string(),
                        )
                    }
                }
                "starting" => (
                    "Browsing locked — starting bundled Tor".to_string(),
                    "The packaged app is starting bundled Tor. Browsing stays locked until bootstrap \
                     and SOCKS readiness are confirmed. Does not guarantee anonymity."
                        .to_string(),
                    "start_page_locked_starting".to_string(),
                ),
                "failed" => (
                    "Browsing unavailable — Tor runtime failed".to_string(),
                    tor_status.user_safe_message.clone(),
                    "start_page_failed".to_string(),
                ),
                _ => (
                    "Browsing locked — Tor-first routing pending".to_string(),
                    format!(
                        "Lethe Browser reduces traceability by routing through Tor, but Tor is not \
                         ready in this build ({}). Browsing stays locked until bootstrap completes. \
                         Runtime planning: {}.",
                        tor_status.user_safe_message, tor_runtime.internal_reason_code
                    ),
                    "start_page_locked_waiting_for_tor".to_string(),
                ),
            };
            (
                title,
                message,
                "Wait for Tor".to_string(),
                "Plan New Identity".to_string(),
                reason,
            )
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_state_shows_browsing_locked_waiting_for_tor() {
        let summary =
            NativeStartPageSummary::default_placeholder_summary().expect("summary should build");

        assert_eq!(summary.page_state, "locked_waiting_for_tor");
        assert!(summary.browsing_locked);
        assert!(!summary.tor_status.can_browse);
        assert_eq!(
            summary.internal_reason_code,
            "start_page_locked_waiting_for_tor"
        );
        assert!(summary
            .user_facing_title
            .contains("Tor-first routing pending"));
        assert!(summary.user_facing_message.contains("reduces traceability"));
    }

    #[test]
    fn ready_placeholder_state_avoids_guaranteed_anonymity_claims() {
        let summary = NativeStartPageSummary::ready_placeholder_summary_for_tests()
            .expect("ready summary should build");

        assert_eq!(summary.page_state, "ready_placeholder");
        assert!(!summary.browsing_locked);
        assert!(summary.tor_status.can_browse);
        assert!(summary.does_not_claim_guaranteed_anonymity());
    }

    #[test]
    fn failed_state_blocks_browsing() {
        let summary = NativeStartPageSummary::failed_summary_for_tests()
            .expect("failed summary should build");

        assert_eq!(summary.page_state, "failed");
        assert!(summary.browsing_locked);
        assert_eq!(summary.tor_status.tor_status, "failed");
        assert!(!summary.tor_status.can_browse);
    }

    #[test]
    fn wiping_state_shows_session_wipe_in_progress() {
        let summary = NativeStartPageSummary::wiping_session_summary_for_tests()
            .expect("wiping summary should build");

        assert_eq!(summary.page_state, "wiping_session");
        assert!(summary.browsing_locked);
        assert!(summary.user_facing_title.contains("wipe"));
        assert!(matches!(
            summary.new_identity_state.as_str(),
            "planning" | "wiping"
        ));
    }

    #[test]
    fn json_round_trip_preserves_start_page_summary() {
        let summary =
            NativeStartPageSummary::default_placeholder_summary().expect("summary should build");
        let json = summary.to_json_pretty().expect("summary should serialize");
        let parsed = NativeStartPageBridge::parse_json(&json).expect("summary json should parse");

        assert_eq!(parsed, summary);
    }

    #[test]
    fn user_facing_messages_avoid_anonymity_claims() {
        let summary =
            NativeStartPageSummary::default_placeholder_summary().expect("summary should build");

        assert!(summary.does_not_claim_guaranteed_anonymity());
        assert!(!summary
            .user_facing_message
            .to_ascii_lowercase()
            .contains("untraceable"));
        assert!(!summary
            .user_facing_message
            .to_ascii_lowercase()
            .contains("guaranteed anonymous"));
        assert!(summary
            .warning_disclaimer
            .contains("does not guarantee anonymity"));
    }

    #[test]
    fn wired_readiness_unlocks_start_page_when_status_file_ready() {
        use std::fs;

        let temp =
            std::env::temp_dir().join(format!("ltor-start-page-readiness-{}", std::process::id()));
        let _ = fs::create_dir_all(&temp);
        let path = temp.join("tor_status_ready.json");
        let tor_status =
            crate::prepare_ready_status_file(&path).expect("ready status should be written");
        let resolver = crate::TorReadinessResolver::new()
            .with_use_status_file(true)
            .with_status_path(&path);
        let readiness = resolver.resolve();

        let policy = NativePolicySummary::load_from_default_policy().expect("policy");
        let tor_runtime = NativeTorRuntimeSummary::from_current_env();
        let mut machine =
            NativeEnforcementStateMachine::from_default_startup_placeholder().expect("startup");
        machine
            .update_tor_status(tor_status.to_tor_status())
            .expect("tor status should apply");
        let adapter = NativeActionGateAdapter::new(machine);
        let enforcement = NativeEnforcementStateSummary::from_state_machine(adapter.machine());
        let action_gate = NativeActionGateSummary::from_adapter(&adapter);
        let summary = NativeStartPageSummary::compose_with_readiness(
            &policy,
            &tor_status,
            &tor_runtime,
            &enforcement,
            &action_gate,
            &readiness,
        );

        let _ = fs::remove_file(path);
        let _ = fs::remove_dir_all(temp);

        assert_eq!(summary.tor_readiness_state, "ready_from_opt_in_check");
        assert_eq!(summary.page_state, "ready_placeholder");
        assert!(!summary.browsing_locked);
        assert!(summary.tor_status.can_browse);
    }

    #[test]
    fn navigation_sample_is_included_from_action_gate() {
        let summary =
            NativeStartPageSummary::default_placeholder_summary().expect("summary should build");

        assert_eq!(
            summary.navigation_sample.requested_url,
            "https://example.com"
        );
        assert_eq!(summary.navigation_sample.internal_reason, "tor_not_ready");
    }
}
