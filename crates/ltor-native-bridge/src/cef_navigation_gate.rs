//! CEF navigation action-gate adapter — CI-safe bridge from future OnBeforeBrowse
//! callbacks to the native action gate (no CEF headers required).

use serde::{Deserialize, Serialize};

use crate::{
    cef_start_page::{
        is_about_blank, is_external_navigation_url, is_local_ui_dev_server_url,
        is_ltor_local_start_page_url,
    },
    wire_local_tor_readiness, NativeActionGateAdapter, NativeBridgeError,
};

pub const DEFAULT_CEF_NAVIGATION_SUMMARY_RELATIVE_PATH: &str =
    "apps/desktop/native/generated/cef_navigation_gate_summary.json";

/// Where a CEF navigation request originated (maps to future CEF transition metadata).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CefNavigationTransition {
    AddressBar,
    StartupPage,
    LinkClick,
    Redirect,
    Popup,
}

impl CefNavigationTransition {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::AddressBar => "address_bar",
            Self::StartupPage => "startup_page",
            Self::LinkClick => "link_click",
            Self::Redirect => "redirect",
            Self::Popup => "popup",
        }
    }
}

/// Stable CEF-facing navigation request for OnBeforeBrowse-style hooks.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CefNavigationRequest {
    pub target_url: String,
    pub transition: String,
    pub is_main_frame: bool,
    pub user_gesture: bool,
    pub tor_readiness_state: String,
    pub is_local_start_page: bool,
    pub local_dev_mode_enabled: bool,
}

impl CefNavigationRequest {
    pub fn address_bar(url: impl Into<String>) -> Self {
        Self::new(url, CefNavigationTransition::AddressBar)
    }

    pub fn startup_page(url: impl Into<String>) -> Self {
        Self::new(url, CefNavigationTransition::StartupPage)
    }

    pub fn new(url: impl Into<String>, transition: CefNavigationTransition) -> Self {
        Self {
            target_url: url.into(),
            transition: transition.as_str().to_string(),
            is_main_frame: true,
            user_gesture: true,
            tor_readiness_state: "not_configured".to_string(),
            is_local_start_page: false,
            local_dev_mode_enabled: false,
        }
    }

    pub fn with_tor_readiness_state(mut self, state: impl Into<String>) -> Self {
        self.tor_readiness_state = state.into();
        self
    }

    pub fn with_local_dev_mode(mut self, enabled: bool) -> Self {
        self.local_dev_mode_enabled = enabled;
        self
    }

    pub fn with_local_start_page(mut self, enabled: bool) -> Self {
        self.is_local_start_page = enabled;
        self
    }

    pub fn normalized_url(&self) -> String {
        self.target_url.trim().to_string()
    }
}

/// Action-gate decision returned to future CEF navigation callbacks.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CefNavigationGateDecision {
    pub decision: String,
    pub reason_code: String,
    pub user_safe_message: String,
    pub normalized_url: String,
    pub transition: String,
    pub is_main_frame: bool,
    pub tor_readiness_required: bool,
    pub placeholder_only: bool,
}

impl CefNavigationGateDecision {
    pub fn allows_navigation(&self) -> bool {
        self.decision == "allow"
    }

    pub fn does_not_claim_guaranteed_anonymity(&self) -> bool {
        ltor_core::text_avoids_guaranteed_anonymity_claims(&self.user_safe_message)
    }
}

/// Summary of sample CEF navigation gate decisions for JSON bridges and demos.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CefNavigationGateSummary {
    pub tor_readiness_state: String,
    pub tor_can_browse: bool,
    pub browsing_locked: bool,
    pub placeholder_only: bool,
    pub sample_https_decision: String,
    pub sample_https_reason: String,
    pub sample_file_decision: String,
    pub sample_file_reason: String,
    pub sample_about_blank_decision: String,
    pub sample_about_blank_reason: String,
    pub sample_local_start_page_decision: String,
    pub sample_local_start_page_reason: String,
}

/// Routes CEF navigation requests through the native action gate adapter.
pub struct CefNavigationGateAdapter {
    action_gate: NativeActionGateAdapter,
    tor_readiness_state: String,
    browsing_locked: bool,
}

impl CefNavigationGateAdapter {
    pub fn from_wired_local_readiness() -> Result<Self, NativeBridgeError> {
        let (readiness, _tor_status) = wire_local_tor_readiness()?;
        Ok(Self {
            action_gate: NativeActionGateAdapter::from_wired_local_readiness()?,
            tor_readiness_state: readiness.readiness_state,
            browsing_locked: readiness.browsing_locked,
        })
    }

    pub fn from_action_gate(
        action_gate: NativeActionGateAdapter,
        tor_readiness_state: impl Into<String>,
        browsing_locked: bool,
    ) -> Self {
        Self {
            action_gate,
            tor_readiness_state: tor_readiness_state.into(),
            browsing_locked,
        }
    }

    pub fn tor_can_browse(&self) -> bool {
        self.action_gate.context().tor_can_browse
    }

    pub fn evaluate(&self, request: &CefNavigationRequest) -> CefNavigationGateDecision {
        let url = request.normalized_url();

        if self.action_gate.context().session_wipe_in_progress {
            return self.decision(
                request,
                "block",
                "session_wipe_in_progress",
                "Navigation is blocked while New Identity wipe planning is in progress.",
                false,
            );
        }

        if is_about_blank(&url) {
            return self.decision(
                request,
                "allow",
                "internal_start_page",
                "Internal browser pages are allowed by the placeholder navigation gate.",
                false,
            );
        }

        if request.is_local_start_page || is_ltor_local_start_page_url(&url) {
            return self.decision(
                request,
                "allow",
                "local_start_page",
                "Local Tor-gated start page is allowed by the placeholder navigation gate.",
                false,
            );
        }

        if is_local_ui_dev_server_url(&url) {
            if request.local_dev_mode_enabled {
                return self.decision(
                    request,
                    "allow",
                    "local_ui_dev_server",
                    "Explicit local UI dev-server navigation is allowed in developer mode only.",
                    false,
                );
            }
            return self.decision(
                request,
                "defer",
                "tor_not_ready",
                "Local UI dev-server navigation requires explicit developer mode and Tor readiness.",
                true,
            );
        }

        if url.to_ascii_lowercase().starts_with("file://") {
            return self.decision(
                request,
                "block",
                "unsafe_file_url",
                "Local file URLs are blocked by default.",
                false,
            );
        }

        if is_unsafe_scheme(&url) {
            return self.decision(
                request,
                "block",
                "unsafe_scheme",
                "This URL scheme is blocked by default.",
                false,
            );
        }

        if self.browsing_locked || !self.action_gate.context().tor_can_browse {
            if is_external_navigation_url(&url) {
                return self.decision(
                    request,
                    "defer",
                    "tor_not_ready",
                    "Tor is not ready. Navigation remains locked until Tor bootstrap completes.",
                    true,
                );
            }
        }

        let gate = self.action_gate.gate_navigation(&url);
        CefNavigationGateDecision {
            decision: gate.gate.decision,
            reason_code: gate.gate.internal_reason,
            user_safe_message: gate.gate.user_safe_message,
            normalized_url: url,
            transition: request.transition.clone(),
            is_main_frame: request.is_main_frame,
            tor_readiness_required: gate.gate.tor_readiness_required,
            placeholder_only: gate.gate.placeholder_only,
        }
    }

    pub fn default_placeholder_summary() -> Result<CefNavigationGateSummary, NativeBridgeError> {
        let adapter = Self::from_wired_local_readiness()?;
        Ok(adapter.build_summary())
    }

    pub fn build_summary(&self) -> CefNavigationGateSummary {
        let https = self.evaluate(&CefNavigationRequest::address_bar("https://example.com"));
        let file = self.evaluate(&CefNavigationRequest::address_bar("file:///etc/passwd"));
        let about = self.evaluate(&CefNavigationRequest::startup_page("about:blank"));
        let local = self.evaluate(
            &CefNavigationRequest::startup_page(
                "file:///tmp/build/local-cef-demo/generated/ltor-start-page.html",
            )
            .with_local_start_page(true),
        );

        CefNavigationGateSummary {
            tor_readiness_state: self.tor_readiness_state.clone(),
            tor_can_browse: self.tor_can_browse(),
            browsing_locked: self.browsing_locked,
            placeholder_only: true,
            sample_https_decision: https.decision,
            sample_https_reason: https.reason_code,
            sample_file_decision: file.decision,
            sample_file_reason: file.reason_code,
            sample_about_blank_decision: about.decision,
            sample_about_blank_reason: about.reason_code,
            sample_local_start_page_decision: local.decision,
            sample_local_start_page_reason: local.reason_code,
        }
    }

    pub fn format_local_demo_report(&self) -> String {
        let summary = self.build_summary();
        let mut output = String::new();
        output.push_str("L.T.O.R CEF navigation action-gate report\n");
        output.push_str("Experimental prototype — does not guarantee anonymity.\n");
        output.push_str("Placeholder path: future OnBeforeBrowse -> CefNavigationGateAdapter -> action gate\n\n");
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

        output.push_str("== Sample navigation decisions ==\n");
        for (label, request) in sample_navigation_requests() {
            let decision = self.evaluate(&request);
            output.push_str(&format!(
                "  {label}: {} ({}) — {}\n",
                decision.decision, decision.reason_code, decision.user_safe_message
            ));
        }

        output.push_str("\nPrivacy note: navigation placeholders reduce common risks but do not guarantee anonymity.\n");
        output
    }

    fn decision(
        &self,
        request: &CefNavigationRequest,
        decision: &str,
        reason_code: &str,
        user_safe_message: &str,
        tor_readiness_required: bool,
    ) -> CefNavigationGateDecision {
        CefNavigationGateDecision {
            decision: decision.to_string(),
            reason_code: reason_code.to_string(),
            user_safe_message: user_safe_message.to_string(),
            normalized_url: request.normalized_url(),
            transition: request.transition.clone(),
            is_main_frame: request.is_main_frame,
            tor_readiness_required,
            placeholder_only: true,
        }
    }
}

pub fn sample_navigation_requests() -> Vec<(&'static str, CefNavigationRequest)> {
    vec![
        (
            "https://example.com [address_bar]",
            CefNavigationRequest::address_bar("https://example.com"),
        ),
        (
            "https://example.onion [link_click]",
            CefNavigationRequest::new("https://example.onion", CefNavigationTransition::LinkClick),
        ),
        (
            "file:///etc/passwd [address_bar]",
            CefNavigationRequest::address_bar("file:///etc/passwd"),
        ),
        (
            "mailto:test@example.com [link_click]",
            CefNavigationRequest::new(
                "mailto:test@example.com",
                CefNavigationTransition::LinkClick,
            ),
        ),
        (
            "about:blank [startup_page]",
            CefNavigationRequest::startup_page("about:blank"),
        ),
        (
            "local start page [startup_page]",
            CefNavigationRequest::startup_page(
                "file:///tmp/build/local-cef-demo/generated/ltor-start-page.html",
            )
            .with_local_start_page(true),
        ),
        (
            "localhost dev server (no dev mode) [address_bar]",
            CefNavigationRequest::address_bar("http://127.0.0.1:5173/"),
        ),
        (
            "localhost dev server (dev mode) [address_bar]",
            CefNavigationRequest::address_bar("http://127.0.0.1:5173/").with_local_dev_mode(true),
        ),
    ]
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
    fn default_external_https_deferred_when_tor_not_ready() {
        let adapter =
            CefNavigationGateAdapter::from_wired_local_readiness().expect("adapter should build");
        let decision = adapter.evaluate(&CefNavigationRequest::address_bar("https://example.com"));

        assert_eq!(decision.decision, "defer");
        assert_eq!(decision.reason_code, "tor_not_ready");
        assert!(decision.tor_readiness_required);
        assert!(!decision.allows_navigation());
    }

    #[test]
    fn explicit_tor_ready_changes_reason_without_unrestricted_browsing() {
        use std::fs;

        let temp = std::env::temp_dir().join(format!("ltor-cef-nav-ready-{}", std::process::id()));
        let _ = fs::create_dir_all(&temp);
        let path = temp.join("tor_status_ready.json");
        let _summary = prepare_ready_status_file(&path).expect("ready status");

        let mut machine = crate::NativeEnforcementStateMachine::from_default_startup_placeholder()
            .expect("startup");
        let tor_status = prepare_ready_status_file(&path).expect("status");
        machine
            .update_tor_status(tor_status.to_tor_status())
            .expect("apply tor status");
        let action_gate = NativeActionGateAdapter::new(machine);
        let adapter = CefNavigationGateAdapter::from_action_gate(
            action_gate,
            "ready_from_opt_in_check",
            false,
        );

        let decision = adapter.evaluate(&CefNavigationRequest::address_bar("https://example.com"));
        assert_eq!(decision.decision, "defer");
        assert_eq!(decision.reason_code, "cef_enforcement_placeholder");
        assert!(!decision.tor_readiness_required);
        assert!(!decision.allows_navigation());

        let _ = fs::remove_dir_all(temp);
    }

    #[test]
    fn unsafe_schemes_block() {
        let adapter =
            CefNavigationGateAdapter::from_wired_local_readiness().expect("adapter should build");
        let decision = adapter.evaluate(&CefNavigationRequest::new(
            "mailto:test@example.com",
            CefNavigationTransition::LinkClick,
        ));
        assert_eq!(decision.decision, "block");
        assert_eq!(decision.reason_code, "unsafe_scheme");
    }

    #[test]
    fn arbitrary_file_url_blocks() {
        let adapter =
            CefNavigationGateAdapter::from_wired_local_readiness().expect("adapter should build");
        let decision = adapter.evaluate(&CefNavigationRequest::address_bar("file:///etc/passwd"));
        assert_eq!(decision.decision, "block");
        assert_eq!(decision.reason_code, "unsafe_file_url");
    }

    #[test]
    fn local_generated_start_page_allows() {
        let adapter =
            CefNavigationGateAdapter::from_wired_local_readiness().expect("adapter should build");
        let decision = adapter.evaluate(
            &CefNavigationRequest::startup_page(
                "file:///tmp/build/local-cef-demo/generated/ltor-start-page.html",
            )
            .with_local_start_page(true),
        );
        assert_eq!(decision.decision, "allow");
        assert_eq!(decision.reason_code, "local_start_page");
    }

    #[test]
    fn lethe_home_allows_as_local_start_page() {
        let adapter =
            CefNavigationGateAdapter::from_wired_local_readiness().expect("adapter should build");
        let decision = adapter.evaluate(&CefNavigationRequest::startup_page("lethe://home"));
        assert_eq!(decision.decision, "allow");
        assert_eq!(decision.reason_code, "local_start_page");
        assert!(decision.allows_navigation());
    }

    #[test]
    fn unknown_lethe_route_does_not_allow_clearnet() {
        let adapter =
            CefNavigationGateAdapter::from_wired_local_readiness().expect("adapter should build");
        let unknown = adapter.evaluate(&CefNavigationRequest::address_bar("lethe://evil"));
        assert_ne!(unknown.reason_code, "local_start_page");
        assert!(!unknown.allows_navigation() || unknown.decision != "allow");

        let clearnet = adapter.evaluate(&CefNavigationRequest::address_bar("https://example.com"));
        assert_eq!(clearnet.decision, "defer");
        assert_eq!(clearnet.reason_code, "tor_not_ready");
    }

    #[test]
    fn about_blank_allows() {
        let adapter =
            CefNavigationGateAdapter::from_wired_local_readiness().expect("adapter should build");
        let decision = adapter.evaluate(&CefNavigationRequest::startup_page("about:blank"));
        assert_eq!(decision.decision, "allow");
        assert_eq!(decision.reason_code, "internal_start_page");
    }

    #[test]
    fn localhost_dev_server_requires_explicit_dev_mode() {
        let adapter =
            CefNavigationGateAdapter::from_wired_local_readiness().expect("adapter should build");
        let blocked =
            adapter.evaluate(&CefNavigationRequest::address_bar("http://127.0.0.1:5173/"));
        assert_eq!(blocked.decision, "defer");
        assert_eq!(blocked.reason_code, "tor_not_ready");

        let allowed = adapter.evaluate(
            &CefNavigationRequest::address_bar("http://127.0.0.1:5173/").with_local_dev_mode(true),
        );
        assert_eq!(allowed.decision, "allow");
        assert_eq!(allowed.reason_code, "local_ui_dev_server");
    }

    #[test]
    fn messages_avoid_unsafe_anonymity_wording() {
        let adapter =
            CefNavigationGateAdapter::from_wired_local_readiness().expect("adapter should build");
        let report = adapter.format_local_demo_report();
        assert!(report.contains("does not guarantee anonymity"));
        assert!(!report.to_ascii_lowercase().contains("untraceable"));
        assert!(!report.to_ascii_lowercase().contains("guaranteed anonymous"));
        for (_, request) in sample_navigation_requests() {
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
            CefNavigationGateAdapter::default_placeholder_summary().expect("summary should build");
        let json = serde_json::to_string_pretty(&summary).expect("serialize");
        let parsed: CefNavigationGateSummary =
            serde_json::from_str(&json).expect("summary json should parse");
        assert_eq!(parsed, summary);
        assert_eq!(parsed.sample_https_reason, "tor_not_ready");
        assert!(!parsed.tor_can_browse);
    }
}
