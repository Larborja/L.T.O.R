//! CEF download action-gate adapter — CI-safe bridge from future CefDownloadHandler
//! callbacks to the native download policy / action gate (no CEF headers required).

use ltor_download_policy::DownloadPolicy;
use serde::{Deserialize, Serialize};

use crate::{
    cef_start_page::is_ltor_local_start_page_url, wire_local_tor_readiness,
    NativeActionGateAdapter, NativeBridgeError,
};

pub const DEFAULT_CEF_DOWNLOAD_SUMMARY_RELATIVE_PATH: &str =
    "apps/desktop/native/generated/cef_download_gate_summary.json";

/// Stable CEF-facing download request for OnBeforeDownload-style hooks.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CefDownloadRequest {
    pub url: String,
    pub suggested_filename: String,
    pub mime_type: String,
    #[serde(default)]
    pub content_length: Option<u64>,
    pub is_main_frame_initiated: bool,
    pub user_gesture: bool,
    pub tor_readiness_state: String,
    pub is_internal_local_asset: bool,
    pub same_session_resume: bool,
    pub target_directory_policy_label: String,
}

impl CefDownloadRequest {
    pub fn external_https(url: impl Into<String>) -> Self {
        Self::new(url)
    }

    pub fn new(url: impl Into<String>) -> Self {
        Self {
            url: url.into(),
            suggested_filename: String::new(),
            mime_type: String::new(),
            content_length: None,
            is_main_frame_initiated: true,
            user_gesture: true,
            tor_readiness_state: "not_configured".to_string(),
            is_internal_local_asset: false,
            same_session_resume: false,
            target_directory_policy_label: "user_chosen_destination".to_string(),
        }
    }

    pub fn with_filename(mut self, filename: impl Into<String>) -> Self {
        self.suggested_filename = filename.into();
        self
    }

    pub fn with_mime_type(mut self, mime_type: impl Into<String>) -> Self {
        self.mime_type = mime_type.into();
        self
    }

    pub fn with_internal_local_asset(mut self, enabled: bool) -> Self {
        self.is_internal_local_asset = enabled;
        self
    }

    pub fn normalized_url(&self) -> String {
        self.url.trim().to_string()
    }
}

/// Download/action-gate decision returned to future CEF download callbacks.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CefDownloadGateDecision {
    pub decision: String,
    pub reason_code: String,
    pub user_safe_message: String,
    pub normalized_url: String,
    pub tor_readiness_required: bool,
    pub placeholder_only: bool,
    pub auto_open_allowed: bool,
    pub metadata_persistence_allowed: bool,
    pub resume_mode: String,
}

impl CefDownloadGateDecision {
    pub fn allows_download(&self) -> bool {
        self.decision == "allow"
    }

    pub fn does_not_claim_guaranteed_anonymity(&self) -> bool {
        ltor_core::text_avoids_guaranteed_anonymity_claims(&self.user_safe_message)
    }
}

/// Summary of sample CEF download gate decisions for JSON bridges and demos.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CefDownloadGateSummary {
    pub tor_readiness_state: String,
    pub tor_can_browse: bool,
    pub browsing_locked: bool,
    pub placeholder_only: bool,
    pub auto_open_allowed: bool,
    pub metadata_persistence_allowed: bool,
    pub resume_mode: String,
    pub sample_https_decision: String,
    pub sample_https_reason: String,
    pub sample_file_decision: String,
    pub sample_file_reason: String,
    pub sample_internal_asset_decision: String,
    pub sample_internal_asset_reason: String,
}

/// Routes CEF download requests through the native action gate adapter.
pub struct CefDownloadGateAdapter {
    action_gate: NativeActionGateAdapter,
    download_policy: DownloadPolicy,
    tor_readiness_state: String,
    browsing_locked: bool,
}

impl CefDownloadGateAdapter {
    pub fn from_wired_local_readiness() -> Result<Self, NativeBridgeError> {
        let (readiness, _tor_status) = wire_local_tor_readiness()?;
        let policy =
            ltor_core::load_default_policy().map_err(NativeBridgeError::from_policy_loader)?;
        Ok(Self {
            action_gate: NativeActionGateAdapter::from_wired_local_readiness()?,
            download_policy: DownloadPolicy::from_app_config(&policy.config),
            tor_readiness_state: readiness.readiness_state,
            browsing_locked: readiness.browsing_locked,
        })
    }

    pub fn from_action_gate(
        action_gate: NativeActionGateAdapter,
        download_policy: DownloadPolicy,
        tor_readiness_state: impl Into<String>,
        browsing_locked: bool,
    ) -> Self {
        Self {
            action_gate,
            download_policy,
            tor_readiness_state: tor_readiness_state.into(),
            browsing_locked,
        }
    }

    pub fn tor_can_browse(&self) -> bool {
        self.action_gate.context().tor_can_browse
    }

    pub fn evaluate(&self, request: &CefDownloadRequest) -> CefDownloadGateDecision {
        let url = request.normalized_url();
        let policy_flags = self.policy_flags();

        if self.action_gate.context().session_wipe_in_progress {
            return self.decision(
                &url,
                "block",
                "session_wipe_in_progress",
                "Downloads are blocked while New Identity wipe planning is in progress.",
                false,
                &policy_flags,
            );
        }

        if request.is_internal_local_asset && is_ltor_local_start_page_url(&url) {
            return self.decision(
                &url,
                "allow",
                "internal_local_asset",
                "Internal local generated assets are allowed by the placeholder download gate.",
                false,
                &policy_flags,
            );
        }

        if url.to_ascii_lowercase().starts_with("file://") {
            return self.decision(
                &url,
                "block",
                "unsafe_file_url",
                "Local file downloads are blocked by default.",
                false,
                &policy_flags,
            );
        }

        if is_unsafe_scheme(&url) {
            let reason = if url.to_ascii_lowercase().starts_with("mailto:")
                || url.to_ascii_lowercase().starts_with("magnet:")
            {
                "external_protocol_blocked"
            } else {
                "unsafe_scheme"
            };
            return self.decision(
                &url,
                "block",
                reason,
                "This download URL scheme is blocked by default.",
                false,
                &policy_flags,
            );
        }

        if self.browsing_locked || !self.action_gate.context().tor_can_browse {
            if is_external_download_url(&url) {
                return self.decision(
                    &url,
                    "defer",
                    "tor_not_ready",
                    "Downloads are deferred until Tor is ready.",
                    true,
                    &policy_flags,
                );
            }
        }

        if is_external_download_url(&url) {
            return self.decision(
                &url,
                "defer",
                "cef_enforcement_placeholder",
                "Download is permitted by policy but deferred until CEF download enforcement is implemented.",
                false,
                &policy_flags,
            );
        }

        let gate = self.action_gate.gate_download(&url);
        CefDownloadGateDecision {
            decision: gate.gate.decision,
            reason_code: gate.gate.internal_reason,
            user_safe_message: gate.gate.user_safe_message,
            normalized_url: url,
            tor_readiness_required: gate.gate.tor_readiness_required,
            placeholder_only: gate.gate.placeholder_only,
            auto_open_allowed: policy_flags.auto_open_allowed,
            metadata_persistence_allowed: policy_flags.metadata_persistence_allowed,
            resume_mode: policy_flags.resume_mode.clone(),
        }
    }

    pub fn default_placeholder_summary() -> Result<CefDownloadGateSummary, NativeBridgeError> {
        let adapter = Self::from_wired_local_readiness()?;
        Ok(adapter.build_summary())
    }

    pub fn build_summary(&self) -> CefDownloadGateSummary {
        let policy_flags = self.policy_flags();
        let https = self.evaluate(
            &CefDownloadRequest::external_https("https://example.com/report.pdf")
                .with_filename("report.pdf")
                .with_mime_type("application/pdf"),
        );
        let file = self.evaluate(&CefDownloadRequest::external_https("file:///etc/passwd"));
        let internal = self.evaluate(
            &CefDownloadRequest::external_https(
                "file:///tmp/build/local-cef-demo/generated/ltor-start-page.html",
            )
            .with_internal_local_asset(true),
        );

        CefDownloadGateSummary {
            tor_readiness_state: self.tor_readiness_state.clone(),
            tor_can_browse: self.tor_can_browse(),
            browsing_locked: self.browsing_locked,
            placeholder_only: true,
            auto_open_allowed: policy_flags.auto_open_allowed,
            metadata_persistence_allowed: policy_flags.metadata_persistence_allowed,
            resume_mode: policy_flags.resume_mode,
            sample_https_decision: https.decision,
            sample_https_reason: https.reason_code,
            sample_file_decision: file.decision,
            sample_file_reason: file.reason_code,
            sample_internal_asset_decision: internal.decision,
            sample_internal_asset_reason: internal.reason_code,
        }
    }

    pub fn format_local_demo_report(&self) -> String {
        let summary = self.build_summary();
        let mut output = String::new();
        output.push_str("L.T.O.R CEF download action-gate report\n");
        output.push_str("Experimental prototype — does not guarantee anonymity.\n");
        output.push_str(
            "Placeholder path: future CefDownloadHandler -> CefDownloadGateAdapter -> action gate\n\n",
        );
        output.push_str("== Readiness ==\n");
        output.push_str(&format!(
            "  tor_readiness_state: {}\n",
            summary.tor_readiness_state
        ));
        output.push_str(&format!("  tor_can_browse: {}\n", summary.tor_can_browse));
        output.push_str(&format!(
            "  browsing_locked: {}\n\n",
            summary.browsing_locked
        ));

        output.push_str("== Download policy defaults ==\n");
        output.push_str(&format!(
            "  auto_open_allowed: {}\n",
            summary.auto_open_allowed
        ));
        output.push_str(&format!(
            "  metadata_persistence_allowed: {}\n",
            summary.metadata_persistence_allowed
        ));
        output.push_str(&format!("  resume_mode: {}\n\n", summary.resume_mode));

        output.push_str("== Sample download decisions ==\n");
        for (label, request) in sample_download_requests() {
            let decision = self.evaluate(&request);
            output.push_str(&format!(
                "  {label}: {} ({}) — {}\n",
                decision.decision, decision.reason_code, decision.user_safe_message
            ));
        }

        output.push_str("\nPrivacy note: download placeholders reduce metadata risk but do not guarantee anonymity.\n");
        output
    }

    fn policy_flags(&self) -> DownloadPolicyFlags {
        DownloadPolicyFlags {
            auto_open_allowed: false,
            metadata_persistence_allowed: self
                .download_policy
                .metadata_policy
                .metadata_persistence_allowed(),
            resume_mode: self.download_policy.resume_policy.mode.as_str().to_string(),
        }
    }

    fn decision(
        &self,
        url: &str,
        decision: &str,
        reason_code: &str,
        user_safe_message: &str,
        tor_readiness_required: bool,
        policy_flags: &DownloadPolicyFlags,
    ) -> CefDownloadGateDecision {
        CefDownloadGateDecision {
            decision: decision.to_string(),
            reason_code: reason_code.to_string(),
            user_safe_message: user_safe_message.to_string(),
            normalized_url: url.to_string(),
            tor_readiness_required,
            placeholder_only: true,
            auto_open_allowed: policy_flags.auto_open_allowed,
            metadata_persistence_allowed: policy_flags.metadata_persistence_allowed,
            resume_mode: policy_flags.resume_mode.clone(),
        }
    }
}

struct DownloadPolicyFlags {
    auto_open_allowed: bool,
    metadata_persistence_allowed: bool,
    resume_mode: String,
}

pub fn sample_download_requests() -> Vec<(&'static str, CefDownloadRequest)> {
    vec![
        (
            "https://example.com/report.pdf [user_gesture]",
            CefDownloadRequest::external_https("https://example.com/report.pdf")
                .with_filename("report.pdf")
                .with_mime_type("application/pdf"),
        ),
        (
            "https://example.onion/archive.zip [user_gesture]",
            CefDownloadRequest::external_https("https://example.onion/archive.zip"),
        ),
        (
            "file:///etc/passwd [user_gesture]",
            CefDownloadRequest::external_https("file:///etc/passwd"),
        ),
        (
            "mailto:files@example.com [user_gesture]",
            CefDownloadRequest::external_https("mailto:files@example.com"),
        ),
        (
            "magnet:?xt=urn:btih:example [user_gesture]",
            CefDownloadRequest::external_https("magnet:?xt=urn:btih:example"),
        ),
        (
            "internal generated asset [internal]",
            CefDownloadRequest::external_https(
                "file:///tmp/build/local-cef-demo/generated/ltor-start-page.html",
            )
            .with_internal_local_asset(true),
        ),
    ]
}

fn is_external_download_url(url: &str) -> bool {
    let lower = url.to_ascii_lowercase();
    lower.starts_with("http://") || lower.starts_with("https://")
}

fn is_unsafe_scheme(url: &str) -> bool {
    let lower = url.to_ascii_lowercase();
    lower.starts_with("mailto:")
        || lower.starts_with("magnet:")
        || lower.starts_with("javascript:")
        || lower.starts_with("data:")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::prepare_ready_status_file;

    #[test]
    fn default_external_download_deferred_when_tor_not_ready() {
        let adapter =
            CefDownloadGateAdapter::from_wired_local_readiness().expect("adapter should build");
        let decision = adapter.evaluate(&CefDownloadRequest::external_https(
            "https://example.com/file.zip",
        ));
        assert_eq!(decision.decision, "defer");
        assert_eq!(decision.reason_code, "tor_not_ready");
        assert!(decision.tor_readiness_required);
        assert!(!decision.allows_download());
    }

    #[test]
    fn explicit_tor_ready_changes_reason_without_unrestricted_download() {
        use std::fs;

        let temp = std::env::temp_dir().join(format!("ltor-cef-dl-ready-{}", std::process::id()));
        let _ = fs::create_dir_all(&temp);
        let path = temp.join("tor_status_ready.json");
        let tor_status = prepare_ready_status_file(&path).expect("ready status");

        let mut machine = crate::NativeEnforcementStateMachine::from_default_startup_placeholder()
            .expect("startup");
        machine
            .update_tor_status(tor_status.to_tor_status())
            .expect("apply tor status");
        let policy = ltor_core::load_default_policy().expect("policy");
        let adapter = CefDownloadGateAdapter::from_action_gate(
            NativeActionGateAdapter::new(machine),
            DownloadPolicy::from_app_config(&policy.config),
            "ready_from_opt_in_check",
            false,
        );

        let decision = adapter.evaluate(&CefDownloadRequest::external_https(
            "https://example.com/file.zip",
        ));
        assert_eq!(decision.decision, "defer");
        assert_eq!(decision.reason_code, "cef_enforcement_placeholder");
        assert!(!decision.tor_readiness_required);
        assert!(!decision.allows_download());

        let _ = fs::remove_dir_all(temp);
    }

    #[test]
    fn unsafe_schemes_block() {
        let adapter =
            CefDownloadGateAdapter::from_wired_local_readiness().expect("adapter should build");
        let mailto = adapter.evaluate(&CefDownloadRequest::external_https(
            "mailto:files@example.com",
        ));
        assert_eq!(mailto.decision, "block");
        assert_eq!(mailto.reason_code, "external_protocol_blocked");

        let magnet = adapter.evaluate(&CefDownloadRequest::external_https(
            "magnet:?xt=urn:btih:example",
        ));
        assert_eq!(magnet.decision, "block");
        assert_eq!(magnet.reason_code, "external_protocol_blocked");
    }

    #[test]
    fn arbitrary_file_url_blocks() {
        let adapter =
            CefDownloadGateAdapter::from_wired_local_readiness().expect("adapter should build");
        let decision = adapter.evaluate(&CefDownloadRequest::external_https("file:///etc/passwd"));
        assert_eq!(decision.decision, "block");
        assert_eq!(decision.reason_code, "unsafe_file_url");
    }

    #[test]
    fn internal_local_generated_asset_allows_when_marked() {
        let adapter =
            CefDownloadGateAdapter::from_wired_local_readiness().expect("adapter should build");
        let decision = adapter.evaluate(
            &CefDownloadRequest::external_https(
                "file:///tmp/build/local-cef-demo/generated/ltor-start-page.html",
            )
            .with_internal_local_asset(true),
        );
        assert_eq!(decision.decision, "allow");
        assert_eq!(decision.reason_code, "internal_local_asset");
    }

    #[test]
    fn auto_open_and_metadata_persistence_disabled_by_default() {
        let summary =
            CefDownloadGateAdapter::default_placeholder_summary().expect("summary should build");
        assert!(!summary.auto_open_allowed);
        assert!(!summary.metadata_persistence_allowed);
        assert_eq!(summary.resume_mode, "same_session_only");
    }

    #[test]
    fn session_wipe_blocks_downloads() {
        let mut machine = crate::NativeEnforcementStateMachine::from_default_startup_placeholder()
            .expect("startup");
        machine.begin_session_wipe().expect("wipe should begin");
        let policy = ltor_core::load_default_policy().expect("policy");
        let adapter = CefDownloadGateAdapter::from_action_gate(
            NativeActionGateAdapter::new(machine),
            DownloadPolicy::from_app_config(&policy.config),
            "not_configured",
            true,
        );
        let decision = adapter.evaluate(&CefDownloadRequest::external_https(
            "https://example.com/file.zip",
        ));
        assert_eq!(decision.decision, "block");
        assert_eq!(decision.reason_code, "session_wipe_in_progress");
    }

    #[test]
    fn messages_avoid_unsafe_anonymity_wording() {
        let adapter =
            CefDownloadGateAdapter::from_wired_local_readiness().expect("adapter should build");
        let report = adapter.format_local_demo_report();
        assert!(report.contains("does not guarantee anonymity"));
        assert!(!report.to_ascii_lowercase().contains("untraceable"));
        assert!(!report.to_ascii_lowercase().contains("guaranteed anonymous"));
        for (_, request) in sample_download_requests() {
            let decision = adapter.evaluate(&request);
            assert!(
                decision.does_not_claim_guaranteed_anonymity(),
                "{decision:?}"
            );
        }
    }

    #[test]
    fn summary_json_round_trip() {
        let summary =
            CefDownloadGateAdapter::default_placeholder_summary().expect("summary should build");
        let json = serde_json::to_string_pretty(&summary).expect("serialize");
        let parsed: CefDownloadGateSummary =
            serde_json::from_str(&json).expect("summary json should parse");
        assert_eq!(parsed, summary);
        assert_eq!(parsed.sample_https_reason, "tor_not_ready");
        assert!(!parsed.tor_can_browse);
    }
}
