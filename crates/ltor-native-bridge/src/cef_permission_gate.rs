//! CEF permission and popup action-gate adapter — CI-safe bridge from future
//! CefPermissionHandler / CefLifeSpanHandler callbacks (no CEF headers required).

use serde::{Deserialize, Serialize};

use crate::{
    cef_start_page::{is_about_blank, is_local_ui_dev_server_url, is_ltor_local_start_page_url},
    wire_local_tor_readiness, NativeActionGateAdapter, NativeBridgeError,
};

pub const DEFAULT_CEF_PERMISSION_SUMMARY_RELATIVE_PATH: &str =
    "apps/desktop/native/generated/cef_permission_gate_summary.json";

/// Stable CEF-facing permission request for OnRequestMediaAccessPermission-style hooks.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CefPermissionRequest {
    pub origin_url: String,
    pub permission_kind: String,
    pub is_main_frame: bool,
    pub user_gesture: bool,
    pub tor_readiness_state: String,
    pub local_dev_mode_enabled: bool,
    pub is_internal_origin: bool,
}

impl CefPermissionRequest {
    pub fn new(origin_url: impl Into<String>, permission_kind: impl Into<String>) -> Self {
        Self {
            origin_url: origin_url.into(),
            permission_kind: permission_kind.into(),
            is_main_frame: true,
            user_gesture: true,
            tor_readiness_state: "not_configured".to_string(),
            local_dev_mode_enabled: false,
            is_internal_origin: false,
        }
    }

    pub fn with_local_dev_mode(mut self, enabled: bool) -> Self {
        self.local_dev_mode_enabled = enabled;
        self
    }

    pub fn with_internal_origin(mut self, enabled: bool) -> Self {
        self.is_internal_origin = enabled;
        self
    }

    pub fn normalized_origin(&self) -> String {
        self.origin_url.trim().to_string()
    }
}

/// Stable CEF-facing popup / new-window request for OnBeforePopup-style hooks.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CefPopupRequest {
    pub target_url: String,
    pub opener_url: String,
    pub user_gesture: bool,
    pub tor_readiness_state: String,
    pub local_dev_mode_enabled: bool,
    pub is_internal_target: bool,
}

impl CefPopupRequest {
    pub fn new(target_url: impl Into<String>, opener_url: impl Into<String>) -> Self {
        Self {
            target_url: target_url.into(),
            opener_url: opener_url.into(),
            user_gesture: true,
            tor_readiness_state: "not_configured".to_string(),
            local_dev_mode_enabled: false,
            is_internal_target: false,
        }
    }

    pub fn with_local_dev_mode(mut self, enabled: bool) -> Self {
        self.local_dev_mode_enabled = enabled;
        self
    }

    pub fn with_internal_target(mut self, enabled: bool) -> Self {
        self.is_internal_target = enabled;
        self
    }

    pub fn normalized_target(&self) -> String {
        self.target_url.trim().to_string()
    }
}

/// Permission/popup gate decision returned to future CEF callbacks.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CefPermissionGateDecision {
    pub decision: String,
    pub reason_code: String,
    pub user_safe_message: String,
    pub permission_kind: String,
    pub tor_readiness_required: bool,
    pub placeholder_only: bool,
}

impl CefPermissionGateDecision {
    pub fn allows_permission(&self) -> bool {
        self.decision == "allow"
    }

    pub fn does_not_claim_guaranteed_anonymity(&self) -> bool {
        ltor_core::text_avoids_guaranteed_anonymity_claims(&self.user_safe_message)
    }
}

/// Summary of sample CEF permission gate decisions for JSON bridges and demos.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CefPermissionGateSummary {
    pub tor_readiness_state: String,
    pub tor_can_browse: bool,
    pub browsing_locked: bool,
    pub placeholder_only: bool,
    pub sample_geolocation_decision: String,
    pub sample_geolocation_reason: String,
    pub sample_camera_decision: String,
    pub sample_camera_reason: String,
    pub sample_popup_decision: String,
    pub sample_popup_reason: String,
    pub sample_unknown_decision: String,
    pub sample_unknown_reason: String,
    pub sample_local_dev_decision: String,
    pub sample_local_dev_reason: String,
}

/// Routes CEF permission and popup requests through policy placeholders.
pub struct CefPermissionGateAdapter {
    action_gate: NativeActionGateAdapter,
    tor_readiness_state: String,
    browsing_locked: bool,
}

impl CefPermissionGateAdapter {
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

    pub fn evaluate_permission(&self, request: &CefPermissionRequest) -> CefPermissionGateDecision {
        let kind = normalize_permission_kind(&request.permission_kind);

        if self.action_gate.context().session_wipe_in_progress {
            return self.permission_decision(
                &kind,
                "block",
                "session_wipe_in_progress",
                "Permissions are blocked while New Identity wipe planning is in progress.",
                false,
            );
        }

        if is_popup_permission_kind(&kind) {
            return self.permission_decision(
                &kind,
                "block",
                "popup_blocked",
                "Popup and new-window requests are blocked by default.",
                false,
            );
        }

        let origin = request.normalized_origin();

        if request.is_internal_origin
            && (is_about_blank(&origin) || is_ltor_local_start_page_url(&origin))
        {
            return self.permission_decision(
                &kind,
                "defer",
                "cef_enforcement_placeholder",
                "Internal browser origins defer permission enforcement until CEF hooks are wired.",
                false,
            );
        }

        if is_local_ui_dev_server_url(&origin) {
            if request.local_dev_mode_enabled && is_limited_dev_permission(&kind) {
                return self.permission_decision(
                    &kind,
                    "defer",
                    "local_dev_permission_placeholder",
                    "Limited developer-mode permission placeholder; real CEF enforcement is not wired yet.",
                    false,
                );
            }
            return self.permission_decision(
                &kind,
                "block",
                "permission_denied_by_default",
                "Local UI dev-server permissions require explicit developer mode and remain limited.",
                false,
            );
        }

        if is_sensitive_permission(&kind) {
            return self.permission_decision(
                &kind,
                "block",
                "sensitive_permission_blocked",
                "Sensitive permissions are blocked by default.",
                false,
            );
        }

        if kind == "unknown" {
            return self.permission_decision(
                &kind,
                "block",
                "permission_denied_by_default",
                "Unknown permission kinds are denied by default.",
                false,
            );
        }

        if self.browsing_locked || !self.action_gate.context().tor_can_browse {
            return self.permission_decision(
                &kind,
                "defer",
                "tor_not_ready",
                "Permissions are deferred until Tor is ready.",
                true,
            );
        }

        self.permission_decision(
            &kind,
            "defer",
            "cef_enforcement_placeholder",
            "Permission is not granted automatically; CEF enforcement is still a placeholder.",
            false,
        )
    }

    pub fn evaluate_popup(&self, request: &CefPopupRequest) -> CefPermissionGateDecision {
        let target = request.normalized_target();

        if self.action_gate.context().session_wipe_in_progress {
            return self.permission_decision(
                "popup",
                "block",
                "session_wipe_in_progress",
                "Popups are blocked while New Identity wipe planning is in progress.",
                false,
            );
        }

        if request.is_internal_target
            && (is_about_blank(&target) || is_ltor_local_start_page_url(&target))
        {
            return self.permission_decision(
                "popup",
                "allow",
                "internal_start_page",
                "Internal browser pages may open in placeholder popup flows.",
                false,
            );
        }

        if is_local_ui_dev_server_url(&target) {
            if request.local_dev_mode_enabled {
                return self.permission_decision(
                    "popup",
                    "defer",
                    "local_dev_permission_placeholder",
                    "Local UI dev-server popups require explicit developer mode and remain limited.",
                    false,
                );
            }
            return self.permission_decision(
                "popup",
                "block",
                "popup_blocked",
                "Local UI dev-server popups require explicit developer mode.",
                false,
            );
        }

        if target.to_ascii_lowercase().starts_with("file://")
            && !is_ltor_local_start_page_url(&target)
        {
            return self.permission_decision(
                "popup",
                "block",
                "unsafe_file_url",
                "Local file popups are blocked by default.",
                false,
            );
        }

        if self.browsing_locked || !self.action_gate.context().tor_can_browse {
            return self.permission_decision(
                "popup",
                "block",
                "popup_blocked",
                "External popups are blocked until Tor is ready.",
                true,
            );
        }

        self.permission_decision(
            "popup",
            "block",
            "popup_blocked",
            "External popups and new windows are blocked by default.",
            false,
        )
    }

    pub fn default_placeholder_summary() -> Result<CefPermissionGateSummary, NativeBridgeError> {
        let adapter = Self::from_wired_local_readiness()?;
        Ok(adapter.build_summary())
    }

    pub fn build_summary(&self) -> CefPermissionGateSummary {
        let geolocation = self.evaluate_permission(&CefPermissionRequest::new(
            "https://example.com",
            "geolocation",
        ));
        let camera =
            self.evaluate_permission(&CefPermissionRequest::new("https://example.com", "camera"));
        let popup = self.evaluate_popup(&CefPopupRequest::new(
            "https://example.com/popup",
            "https://example.com",
        ));
        let unknown = self.evaluate_permission(&CefPermissionRequest::new(
            "https://example.com",
            "experimental-sensor",
        ));
        let local_dev = self.evaluate_permission(
            &CefPermissionRequest::new("http://127.0.0.1:5173", "clipboard-read")
                .with_local_dev_mode(true),
        );

        CefPermissionGateSummary {
            tor_readiness_state: self.tor_readiness_state.clone(),
            tor_can_browse: self.tor_can_browse(),
            browsing_locked: self.browsing_locked,
            placeholder_only: true,
            sample_geolocation_decision: geolocation.decision,
            sample_geolocation_reason: geolocation.reason_code,
            sample_camera_decision: camera.decision,
            sample_camera_reason: camera.reason_code,
            sample_popup_decision: popup.decision,
            sample_popup_reason: popup.reason_code,
            sample_unknown_decision: unknown.decision,
            sample_unknown_reason: unknown.reason_code,
            sample_local_dev_decision: local_dev.decision,
            sample_local_dev_reason: local_dev.reason_code,
        }
    }

    pub fn format_local_demo_report(&self) -> String {
        let summary = self.build_summary();
        let mut output = String::new();
        output.push_str("L.T.O.R CEF permission action-gate report\n");
        output.push_str("Experimental prototype — does not guarantee anonymity.\n");
        output.push_str(
            "Placeholder path: future CefPermissionHandler / OnBeforePopup -> CefPermissionGateAdapter\n\n",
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

        output.push_str("== Sample permission decisions ==\n");
        for (label, request) in sample_permission_requests() {
            let decision = self.evaluate_permission(&request);
            output.push_str(&format!(
                "  {label}: {} ({}) — {}\n",
                decision.decision, decision.reason_code, decision.user_safe_message
            ));
        }

        output.push_str("\n== Sample popup decisions ==\n");
        for (label, request) in sample_popup_requests() {
            let decision = self.evaluate_popup(&request);
            output.push_str(&format!(
                "  {label}: {} ({}) — {}\n",
                decision.decision, decision.reason_code, decision.user_safe_message
            ));
        }

        output.push_str("\nPrivacy note: permission placeholders reduce exposure but do not guarantee anonymity.\n");
        output
    }

    fn permission_decision(
        &self,
        permission_kind: &str,
        decision: &str,
        reason_code: &str,
        user_safe_message: &str,
        tor_readiness_required: bool,
    ) -> CefPermissionGateDecision {
        CefPermissionGateDecision {
            decision: decision.to_string(),
            reason_code: reason_code.to_string(),
            user_safe_message: user_safe_message.to_string(),
            permission_kind: permission_kind.to_string(),
            tor_readiness_required,
            placeholder_only: true,
        }
    }
}

pub fn normalize_permission_kind(kind: &str) -> String {
    let lower = kind.trim().to_ascii_lowercase().replace('_', "-");
    match lower.as_str() {
        "geolocation" | "geo" => "geolocation".to_string(),
        "camera" | "video-capture" | "videocapture" => "camera".to_string(),
        "microphone" | "audio-capture" | "audiocapture" => "microphone".to_string(),
        "notifications" | "notification" => "notifications".to_string(),
        "midi" | "midisysex" => "midi".to_string(),
        "hid" => "hid".to_string(),
        "serial" => "serial".to_string(),
        "usb" => "usb".to_string(),
        "clipboard-read" | "clipboardread" => "clipboard-read".to_string(),
        "clipboard-write" | "clipboardwrite" => "clipboard-write".to_string(),
        "filesystem" | "persistent-storage" | "persistentstorage" => "filesystem".to_string(),
        "window-open" | "popup" | "new-window" | "newwindow" => "popup".to_string(),
        _ if lower.is_empty() => "unknown".to_string(),
        _ if SENSITIVE_PERMISSION_KINDS
            .iter()
            .any(|known| *known == lower.as_str()) =>
        {
            lower
        }
        _ => "unknown".to_string(),
    }
}

const SENSITIVE_PERMISSION_KINDS: &[&str] = &[
    "geolocation",
    "camera",
    "microphone",
    "notifications",
    "midi",
    "hid",
    "serial",
    "usb",
    "clipboard-read",
    "clipboard-write",
    "filesystem",
];

pub fn is_sensitive_permission(kind: &str) -> bool {
    let normalized = normalize_permission_kind(kind);
    SENSITIVE_PERMISSION_KINDS
        .iter()
        .any(|known| *known == normalized.as_str())
}

pub fn is_popup_permission_kind(kind: &str) -> bool {
    normalize_permission_kind(kind) == "popup"
}

pub fn is_limited_dev_permission(kind: &str) -> bool {
    matches!(
        normalize_permission_kind(kind).as_str(),
        "clipboard-read" | "clipboard-write"
    )
}

pub fn sample_permission_requests() -> Vec<(&'static str, CefPermissionRequest)> {
    vec![
        (
            "geolocation [https://example.com]",
            CefPermissionRequest::new("https://example.com", "geolocation"),
        ),
        (
            "camera [https://example.com]",
            CefPermissionRequest::new("https://example.com", "camera"),
        ),
        (
            "microphone [https://example.com]",
            CefPermissionRequest::new("https://example.com", "microphone"),
        ),
        (
            "notifications [https://example.com]",
            CefPermissionRequest::new("https://example.com", "notifications"),
        ),
        (
            "midi [https://example.com]",
            CefPermissionRequest::new("https://example.com", "midi"),
        ),
        (
            "hid [https://example.com]",
            CefPermissionRequest::new("https://example.com", "hid"),
        ),
        (
            "serial [https://example.com]",
            CefPermissionRequest::new("https://example.com", "serial"),
        ),
        (
            "usb [https://example.com]",
            CefPermissionRequest::new("https://example.com", "usb"),
        ),
        (
            "clipboard-read [https://example.com]",
            CefPermissionRequest::new("https://example.com", "clipboard-read"),
        ),
        (
            "clipboard-write [https://example.com]",
            CefPermissionRequest::new("https://example.com", "clipboard-write"),
        ),
        (
            "filesystem [https://example.com]",
            CefPermissionRequest::new("https://example.com", "filesystem"),
        ),
        (
            "unknown [https://example.com]",
            CefPermissionRequest::new("https://example.com", "experimental-sensor"),
        ),
        (
            "clipboard-read [local dev]",
            CefPermissionRequest::new("http://127.0.0.1:5173", "clipboard-read")
                .with_local_dev_mode(true),
        ),
        (
            "geolocation [internal start page]",
            CefPermissionRequest::new("about:blank", "geolocation").with_internal_origin(true),
        ),
    ]
}

pub fn sample_popup_requests() -> Vec<(&'static str, CefPopupRequest)> {
    vec![
        (
            "https://example.com/popup [external]",
            CefPopupRequest::new("https://example.com/popup", "https://example.com"),
        ),
        (
            "about:blank [internal]",
            CefPopupRequest::new("about:blank", "about:blank").with_internal_target(true),
        ),
        (
            "http://127.0.0.1:5173 [local dev]",
            CefPopupRequest::new("http://127.0.0.1:5173", "about:blank").with_local_dev_mode(true),
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::prepare_ready_status_file;

    #[test]
    fn sensitive_permissions_block_by_default() {
        let adapter =
            CefPermissionGateAdapter::from_wired_local_readiness().expect("adapter should build");

        for kind in [
            "geolocation",
            "camera",
            "microphone",
            "notifications",
            "midi",
            "hid",
            "serial",
            "usb",
            "clipboard-read",
            "clipboard-write",
            "filesystem",
        ] {
            let decision = adapter
                .evaluate_permission(&CefPermissionRequest::new("https://example.com", kind));
            assert_eq!(decision.decision, "block", "kind={kind}");
            assert_eq!(decision.reason_code, "sensitive_permission_blocked");
            assert!(!decision.allows_permission());
        }
    }

    #[test]
    fn unknown_permission_blocks() {
        let adapter =
            CefPermissionGateAdapter::from_wired_local_readiness().expect("adapter should build");
        let decision = adapter.evaluate_permission(&CefPermissionRequest::new(
            "https://example.com",
            "experimental-sensor",
        ));
        assert_eq!(decision.decision, "block");
        assert_eq!(decision.reason_code, "permission_denied_by_default");
    }

    #[test]
    fn popup_blocks_by_default() {
        let adapter =
            CefPermissionGateAdapter::from_wired_local_readiness().expect("adapter should build");
        let decision = adapter.evaluate_popup(&CefPopupRequest::new(
            "https://example.com/popup",
            "https://example.com",
        ));
        assert_eq!(decision.decision, "block");
        assert_eq!(decision.reason_code, "popup_blocked");
    }

    #[test]
    fn internal_start_page_popup_allowed_when_marked_internal() {
        let adapter =
            CefPermissionGateAdapter::from_wired_local_readiness().expect("adapter should build");
        let decision = adapter.evaluate_popup(
            &CefPopupRequest::new("about:blank", "about:blank").with_internal_target(true),
        );
        assert_eq!(decision.decision, "allow");
        assert_eq!(decision.reason_code, "internal_start_page");
    }

    #[test]
    fn internal_origin_permission_defers_without_granting_sensitive_access() {
        let adapter =
            CefPermissionGateAdapter::from_wired_local_readiness().expect("adapter should build");
        let decision = adapter.evaluate_permission(
            &CefPermissionRequest::new("about:blank", "geolocation").with_internal_origin(true),
        );
        assert_eq!(decision.decision, "defer");
        assert_eq!(decision.reason_code, "cef_enforcement_placeholder");
        assert!(!decision.allows_permission());
    }

    #[test]
    fn local_dev_mode_is_explicit_and_limited() {
        let adapter =
            CefPermissionGateAdapter::from_wired_local_readiness().expect("adapter should build");

        let without_dev = adapter.evaluate_permission(&CefPermissionRequest::new(
            "http://127.0.0.1:5173",
            "clipboard-read",
        ));
        assert_eq!(without_dev.decision, "block");
        assert_eq!(without_dev.reason_code, "permission_denied_by_default");

        let with_dev = adapter.evaluate_permission(
            &CefPermissionRequest::new("http://127.0.0.1:5173", "clipboard-read")
                .with_local_dev_mode(true),
        );
        assert_eq!(with_dev.decision, "defer");
        assert_eq!(with_dev.reason_code, "local_dev_permission_placeholder");
        assert!(!with_dev.allows_permission());

        let camera_in_dev = adapter.evaluate_permission(
            &CefPermissionRequest::new("http://127.0.0.1:5173", "camera").with_local_dev_mode(true),
        );
        assert_eq!(camera_in_dev.decision, "block");
        assert_eq!(camera_in_dev.reason_code, "permission_denied_by_default");
    }

    #[test]
    fn tor_ready_does_not_auto_grant_permissions() {
        let temp =
            std::env::temp_dir().join(format!("ltor-permission-ready-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&temp);
        let path = temp.join("tor_status_ready.json");
        let tor_status = prepare_ready_status_file(&path).expect("ready status");

        let mut machine = crate::NativeEnforcementStateMachine::from_default_startup_placeholder()
            .expect("startup");
        machine
            .update_tor_status(tor_status.to_tor_status())
            .expect("apply tor status");

        let adapter = CefPermissionGateAdapter::from_action_gate(
            crate::NativeActionGateAdapter::new(machine),
            "ready_from_opt_in_check",
            false,
        );

        let decision = adapter.evaluate_permission(&CefPermissionRequest::new(
            "https://example.com",
            "notifications",
        ));
        assert_eq!(decision.decision, "block");
        assert_eq!(decision.reason_code, "sensitive_permission_blocked");
        assert!(!decision.allows_permission());

        let _ = std::fs::remove_file(path);
        let _ = std::fs::remove_dir_all(temp);
    }

    #[test]
    fn session_wipe_blocks_permissions_and_popups() {
        let mut machine = crate::NativeEnforcementStateMachine::from_default_startup_placeholder()
            .expect("startup");
        machine.begin_session_wipe().expect("wipe should begin");
        let adapter = CefPermissionGateAdapter::from_action_gate(
            crate::NativeActionGateAdapter::new(machine),
            "not_configured",
            true,
        );

        let permission = adapter
            .evaluate_permission(&CefPermissionRequest::new("https://example.com", "camera"));
        assert_eq!(permission.reason_code, "session_wipe_in_progress");

        let popup = adapter.evaluate_popup(&CefPopupRequest::new(
            "https://example.com/popup",
            "https://example.com",
        ));
        assert_eq!(popup.reason_code, "session_wipe_in_progress");
    }

    #[test]
    fn permission_report_avoids_unsafe_claims() {
        let adapter =
            CefPermissionGateAdapter::from_wired_local_readiness().expect("adapter should build");
        let report = adapter.format_local_demo_report();
        assert!(report.contains("does not guarantee anonymity"));
        assert!(!report.to_ascii_lowercase().contains("untraceable"));
        assert!(!report.to_ascii_lowercase().contains("guaranteed anonymous"));
    }
}
