//! CEF external protocol action-gate adapter — CI-safe bridge from future
//! OnProtocolExecution / external protocol handlers (no CEF headers required).

use serde::{Deserialize, Serialize};

use crate::{
    cef_start_page::is_ltor_local_start_page_url, wire_local_tor_readiness,
    NativeActionGateAdapter, NativeBridgeError,
};

pub const DEFAULT_CEF_PROTOCOL_SUMMARY_RELATIVE_PATH: &str =
    "apps/desktop/native/generated/cef_protocol_gate_summary.json";

/// Stable CEF-facing external protocol request for OnProtocolExecution-style hooks.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CefProtocolRequest {
    pub target_url: String,
    pub protocol_scheme: String,
    pub source_url: String,
    pub user_gesture: bool,
    pub tor_readiness_state: String,
    pub local_dev_mode_enabled: bool,
    pub is_internal_source: bool,
}

impl CefProtocolRequest {
    pub fn new(target_url: impl Into<String>, protocol_scheme: impl Into<String>) -> Self {
        let target = target_url.into();
        Self {
            target_url: target.clone(),
            protocol_scheme: protocol_scheme.into(),
            source_url: String::new(),
            user_gesture: true,
            tor_readiness_state: "not_configured".to_string(),
            local_dev_mode_enabled: false,
            is_internal_source: false,
        }
    }

    pub fn with_source_url(mut self, source_url: impl Into<String>) -> Self {
        self.source_url = source_url.into();
        self
    }

    pub fn with_local_dev_mode(mut self, enabled: bool) -> Self {
        self.local_dev_mode_enabled = enabled;
        self
    }

    pub fn with_internal_source(mut self, enabled: bool) -> Self {
        self.is_internal_source = enabled;
        self
    }

    pub fn normalized_target(&self) -> String {
        self.target_url.trim().to_string()
    }

    pub fn resolved_scheme(&self) -> String {
        if !self.protocol_scheme.trim().is_empty() {
            return self.protocol_scheme.trim().to_ascii_lowercase();
        }
        extract_scheme(&self.normalized_target())
    }
}

/// Protocol gate decision returned to future CEF callbacks.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CefProtocolGateDecision {
    pub decision: String,
    pub reason_code: String,
    pub user_safe_message: String,
    pub protocol_scheme: String,
    pub normalized_url: String,
    pub tor_readiness_required: bool,
    pub placeholder_only: bool,
}

impl CefProtocolGateDecision {
    pub fn allows_protocol_launch(&self) -> bool {
        self.decision == "allow"
    }

    pub fn does_not_claim_guaranteed_anonymity(&self) -> bool {
        ltor_core::text_avoids_guaranteed_anonymity_claims(&self.user_safe_message)
    }
}

/// Summary of sample CEF protocol gate decisions for JSON bridges and demos.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CefProtocolGateSummary {
    pub tor_readiness_state: String,
    pub tor_can_browse: bool,
    pub browsing_locked: bool,
    pub placeholder_only: bool,
    pub sample_mailto_decision: String,
    pub sample_mailto_reason: String,
    pub sample_magnet_decision: String,
    pub sample_magnet_reason: String,
    pub sample_javascript_decision: String,
    pub sample_javascript_reason: String,
    pub sample_file_decision: String,
    pub sample_file_reason: String,
    pub sample_unknown_scheme_decision: String,
    pub sample_unknown_scheme_reason: String,
}

/// Routes CEF external protocol requests through policy placeholders.
pub struct CefProtocolGateAdapter {
    action_gate: NativeActionGateAdapter,
    tor_readiness_state: String,
    browsing_locked: bool,
}

impl CefProtocolGateAdapter {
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

    pub fn evaluate(&self, request: &CefProtocolRequest) -> CefProtocolGateDecision {
        let url = request.normalized_target();
        let scheme = request.resolved_scheme();

        if self.action_gate.context().session_wipe_in_progress {
            return self.decision(
                &url,
                &scheme,
                "block",
                "session_wipe_in_progress",
                "External protocol launches are blocked while New Identity wipe planning is in progress.",
                false,
            );
        }

        if request.is_internal_source
            && is_ltor_local_start_page_url(&url)
            && (scheme == "file" || scheme == "lethe")
        {
            return self.decision(
                &url,
                &scheme,
                "allow",
                "internal_local_asset",
                "Internal local generated assets may be referenced without launching external handlers.",
                false,
            );
        }

        if url.to_ascii_lowercase().starts_with("file://") && !is_ltor_local_start_page_url(&url) {
            return self.decision(
                &url,
                &scheme,
                "block",
                "unsafe_file_url",
                "Local file protocol launches are blocked by default.",
                false,
            );
        }

        if is_external_app_scheme(&scheme, &url) {
            return self.decision(
                &url,
                &scheme,
                "block",
                "external_protocol_blocked",
                "External application protocol launches are blocked by default.",
                false,
            );
        }

        if is_unsafe_scheme(&scheme, &url) {
            return self.decision(
                &url,
                &scheme,
                "block",
                "unsafe_scheme",
                "This protocol scheme is blocked by default.",
                false,
            );
        }

        if self.browsing_locked || !self.action_gate.context().tor_can_browse {
            return self.decision(
                &url,
                &scheme,
                "block",
                "external_protocol_blocked",
                "External protocol launches remain blocked until Tor is ready.",
                true,
            );
        }

        self.decision(
            &url,
            &scheme,
            "block",
            "external_protocol_blocked",
            "External protocol launches are blocked by default.",
            false,
        )
    }

    pub fn default_placeholder_summary() -> Result<CefProtocolGateSummary, NativeBridgeError> {
        let adapter = Self::from_wired_local_readiness()?;
        Ok(adapter.build_summary())
    }

    pub fn build_summary(&self) -> CefProtocolGateSummary {
        let mailto = self.evaluate(&CefProtocolRequest::new(
            "mailto:test@example.com",
            "mailto",
        ));
        let magnet = self.evaluate(&CefProtocolRequest::new(
            "magnet:?xt=urn:btih:example",
            "magnet",
        ));
        let javascript = self.evaluate(&CefProtocolRequest::new(
            "javascript:alert(1)",
            "javascript",
        ));
        let file = self.evaluate(&CefProtocolRequest::new("file:///etc/passwd", "file"));
        let unknown = self.evaluate(&CefProtocolRequest::new("custom://handler", "custom"));

        CefProtocolGateSummary {
            tor_readiness_state: self.tor_readiness_state.clone(),
            tor_can_browse: self.tor_can_browse(),
            browsing_locked: self.browsing_locked,
            placeholder_only: true,
            sample_mailto_decision: mailto.decision,
            sample_mailto_reason: mailto.reason_code,
            sample_magnet_decision: magnet.decision,
            sample_magnet_reason: magnet.reason_code,
            sample_javascript_decision: javascript.decision,
            sample_javascript_reason: javascript.reason_code,
            sample_file_decision: file.decision,
            sample_file_reason: file.reason_code,
            sample_unknown_scheme_decision: unknown.decision,
            sample_unknown_scheme_reason: unknown.reason_code,
        }
    }

    pub fn format_local_demo_report(&self) -> String {
        let summary = self.build_summary();
        let mut output = String::new();
        output.push_str("L.T.O.R CEF external protocol action-gate report\n");
        output.push_str("Experimental prototype — does not guarantee anonymity.\n");
        output
            .push_str("Placeholder path: future OnProtocolExecution -> CefProtocolGateAdapter\n\n");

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

        output.push_str("== Sample protocol decisions ==\n");
        for (label, request) in sample_protocol_requests() {
            let decision = self.evaluate(&request);
            output.push_str(&format!(
                "  {label}: {} ({}) — {}\n",
                decision.decision, decision.reason_code, decision.user_safe_message
            ));
        }

        output.push_str("\nPrivacy note: protocol blocking reduces handler exposure but does not guarantee anonymity.\n");
        output
    }

    fn decision(
        &self,
        url: &str,
        scheme: &str,
        decision: &str,
        reason_code: &str,
        user_safe_message: &str,
        tor_readiness_required: bool,
    ) -> CefProtocolGateDecision {
        CefProtocolGateDecision {
            decision: decision.to_string(),
            reason_code: reason_code.to_string(),
            user_safe_message: user_safe_message.to_string(),
            protocol_scheme: scheme.to_string(),
            normalized_url: url.to_string(),
            tor_readiness_required,
            placeholder_only: true,
        }
    }
}

pub fn extract_scheme(url: &str) -> String {
    let lower = url.to_ascii_lowercase();
    if let Some(index) = lower.find("://") {
        return lower[..index].to_string();
    }
    if let Some(index) = lower.find(':') {
        return lower[..index].to_string();
    }
    String::new()
}

pub fn is_external_app_scheme(scheme: &str, url: &str) -> bool {
    let lower_url = url.to_ascii_lowercase();
    let scheme = if scheme.is_empty() {
        extract_scheme(url)
    } else {
        scheme.to_ascii_lowercase()
    };

    matches!(
        scheme.as_str(),
        "mailto" | "magnet" | "tel" | "sms" | "intent"
    ) || lower_url.starts_with("mailto:")
        || lower_url.starts_with("magnet:")
        || lower_url.starts_with("tel:")
        || lower_url.starts_with("sms:")
        || lower_url.starts_with("intent:")
}

pub fn is_unsafe_scheme(scheme: &str, url: &str) -> bool {
    let scheme = if scheme.is_empty() {
        extract_scheme(url)
    } else {
        scheme.to_ascii_lowercase()
    };

    matches!(scheme.as_str(), "javascript" | "data")
        || url.to_ascii_lowercase().starts_with("javascript:")
        || url.to_ascii_lowercase().starts_with("data:")
}

pub fn sample_protocol_requests() -> Vec<(&'static str, CefProtocolRequest)> {
    vec![
        (
            "mailto:test@example.com",
            CefProtocolRequest::new("mailto:test@example.com", "mailto"),
        ),
        (
            "magnet:?xt=urn:btih:example",
            CefProtocolRequest::new("magnet:?xt=urn:btih:example", "magnet"),
        ),
        (
            "tel:+15551212",
            CefProtocolRequest::new("tel:+15551212", "tel"),
        ),
        (
            "sms:+15551212",
            CefProtocolRequest::new("sms:+15551212", "sms"),
        ),
        (
            "intent://scan/#Intent;scheme=zxing;end",
            CefProtocolRequest::new("intent://scan/#Intent;scheme=zxing;end", "intent"),
        ),
        (
            "javascript:alert(1)",
            CefProtocolRequest::new("javascript:alert(1)", "javascript"),
        ),
        (
            "data:text/plain,hello",
            CefProtocolRequest::new("data:text/plain,hello", "data"),
        ),
        (
            "file:///etc/passwd",
            CefProtocolRequest::new("file:///etc/passwd", "file"),
        ),
        (
            "custom://handler",
            CefProtocolRequest::new("custom://handler", "custom"),
        ),
        (
            "internal generated asset [internal]",
            CefProtocolRequest::new(
                "file:///tmp/build/local-cef-demo/generated/ltor-start-page.html",
                "file",
            )
            .with_internal_source(true),
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::prepare_ready_status_file;

    #[test]
    fn external_protocols_block() {
        let adapter =
            CefProtocolGateAdapter::from_wired_local_readiness().expect("adapter should build");

        for (url, scheme) in [
            ("mailto:test@example.com", "mailto"),
            ("magnet:?xt=urn:btih:example", "magnet"),
            ("tel:+15551212", "tel"),
            ("sms:+15551212", "sms"),
            ("intent://scan/#Intent;scheme=zxing;end", "intent"),
        ] {
            let decision = adapter.evaluate(&CefProtocolRequest::new(url, scheme));
            assert_eq!(decision.decision, "block", "url={url}");
            assert_eq!(decision.reason_code, "external_protocol_blocked");
            assert!(!decision.allows_protocol_launch());
        }
    }

    #[test]
    fn unsafe_schemes_block() {
        let adapter =
            CefProtocolGateAdapter::from_wired_local_readiness().expect("adapter should build");

        for url in ["javascript:alert(1)", "data:text/plain,hello"] {
            let decision = adapter.evaluate(&CefProtocolRequest::new(url, extract_scheme(url)));
            assert_eq!(decision.decision, "block");
            assert_eq!(decision.reason_code, "unsafe_scheme");
        }
    }

    #[test]
    fn arbitrary_file_url_blocks() {
        let adapter =
            CefProtocolGateAdapter::from_wired_local_readiness().expect("adapter should build");
        let decision = adapter.evaluate(&CefProtocolRequest::new("file:///etc/passwd", "file"));
        assert_eq!(decision.decision, "block");
        assert_eq!(decision.reason_code, "unsafe_file_url");
    }

    #[test]
    fn internal_local_asset_allowed_when_marked_internal() {
        let adapter =
            CefProtocolGateAdapter::from_wired_local_readiness().expect("adapter should build");
        let decision = adapter.evaluate(
            &CefProtocolRequest::new(
                "file:///tmp/build/local-cef-demo/generated/ltor-start-page.html",
                "file",
            )
            .with_internal_source(true),
        );
        assert_eq!(decision.decision, "allow");
        assert_eq!(decision.reason_code, "internal_local_asset");
    }

    #[test]
    fn lethe_home_allowed_as_internal_local_asset() {
        let adapter =
            CefProtocolGateAdapter::from_wired_local_readiness().expect("adapter should build");
        let decision = adapter
            .evaluate(&CefProtocolRequest::new("lethe://home", "lethe").with_internal_source(true));
        assert_eq!(decision.decision, "allow");
        assert_eq!(decision.reason_code, "internal_local_asset");
    }

    #[test]
    fn unknown_lethe_route_blocks_as_external_protocol() {
        let adapter =
            CefProtocolGateAdapter::from_wired_local_readiness().expect("adapter should build");
        let decision = adapter.evaluate(&CefProtocolRequest::new("lethe://evil", "lethe"));
        assert_eq!(decision.decision, "block");
        assert_eq!(decision.reason_code, "external_protocol_blocked");
    }

    #[test]
    fn unknown_scheme_blocks() {
        let adapter =
            CefProtocolGateAdapter::from_wired_local_readiness().expect("adapter should build");
        let decision = adapter.evaluate(&CefProtocolRequest::new("custom://handler", "custom"));
        assert_eq!(decision.decision, "block");
        assert_eq!(decision.reason_code, "external_protocol_blocked");
    }

    #[test]
    fn tor_ready_does_not_allow_external_protocol_launch() {
        let temp = std::env::temp_dir().join(format!("ltor-protocol-ready-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&temp);
        let path = temp.join("tor_status_ready.json");
        let tor_status = prepare_ready_status_file(&path).expect("ready status");

        let mut machine = crate::NativeEnforcementStateMachine::from_default_startup_placeholder()
            .expect("startup");
        machine
            .update_tor_status(tor_status.to_tor_status())
            .expect("apply tor status");

        let adapter = CefProtocolGateAdapter::from_action_gate(
            crate::NativeActionGateAdapter::new(machine),
            "ready_from_opt_in_check",
            false,
        );

        let decision = adapter.evaluate(&CefProtocolRequest::new(
            "mailto:test@example.com",
            "mailto",
        ));
        assert_eq!(decision.decision, "block");
        assert_eq!(decision.reason_code, "external_protocol_blocked");

        let _ = std::fs::remove_file(path);
        let _ = std::fs::remove_dir_all(temp);
    }

    #[test]
    fn session_wipe_blocks_protocols() {
        let mut machine = crate::NativeEnforcementStateMachine::from_default_startup_placeholder()
            .expect("startup");
        machine.begin_session_wipe().expect("wipe should begin");
        let adapter = CefProtocolGateAdapter::from_action_gate(
            crate::NativeActionGateAdapter::new(machine),
            "not_configured",
            true,
        );

        let decision = adapter.evaluate(&CefProtocolRequest::new(
            "mailto:test@example.com",
            "mailto",
        ));
        assert_eq!(decision.reason_code, "session_wipe_in_progress");
    }

    #[test]
    fn protocol_report_avoids_unsafe_claims() {
        let adapter =
            CefProtocolGateAdapter::from_wired_local_readiness().expect("adapter should build");
        let report = adapter.format_local_demo_report();
        assert!(report.contains("does not guarantee anonymity"));
        assert!(!report.to_ascii_lowercase().contains("untraceable"));
        assert!(!report.to_ascii_lowercase().contains("guaranteed anonymous"));
    }
}
