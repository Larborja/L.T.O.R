use std::fmt::{Display, Formatter};

use ltor_core::{
    load_default_policy, raw_url_scheme, text_avoids_guaranteed_anonymity_claims, AppConfig,
};
use ltor_session::NewIdentityState;
use ltor_tor::{TorStatus, TorStatusKind};
use url::Url;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NavigationDecisionKind {
    Allow,
    Block,
    Defer,
    WarnThenAllow,
}

impl NavigationDecisionKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Allow => "allow",
            Self::Block => "block",
            Self::Defer => "defer",
            Self::WarnThenAllow => "warn_then_allow",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NavigationBlockReason {
    TorNotReady,
    NewIdentityWipeInProgress,
    ClearnetFallbackRequired,
    EmptyUrl,
    MalformedUrl,
    UnsupportedScheme,
    ExternalAppLaunch,
    FileUrlBlocked,
    ExtensionUrlBlocked,
    TelemetryEndpointBlocked,
    DownloadHandoffPlaceholder,
    CefEnforcementPlaceholder,
}

impl NavigationBlockReason {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::TorNotReady => "tor_not_ready",
            Self::NewIdentityWipeInProgress => "new_identity_wipe_in_progress",
            Self::ClearnetFallbackRequired => "clearnet_fallback_required",
            Self::EmptyUrl => "empty_url",
            Self::MalformedUrl => "malformed_url",
            Self::UnsupportedScheme => "unsupported_scheme",
            Self::ExternalAppLaunch => "external_app_launch",
            Self::FileUrlBlocked => "file_url_blocked",
            Self::ExtensionUrlBlocked => "extension_url_blocked",
            Self::TelemetryEndpointBlocked => "telemetry_endpoint_blocked",
            Self::DownloadHandoffPlaceholder => "download_handoff_placeholder",
            Self::CefEnforcementPlaceholder => "cef_enforcement_placeholder",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NavigationRequest {
    pub raw_url: String,
    pub is_download_placeholder: bool,
    pub user_initiated: bool,
}

impl NavigationRequest {
    pub fn new(raw_url: impl Into<String>) -> Self {
        Self {
            raw_url: raw_url.into(),
            is_download_placeholder: false,
            user_initiated: true,
        }
    }

    pub fn download_placeholder(raw_url: impl Into<String>) -> Self {
        Self {
            raw_url: raw_url.into(),
            is_download_placeholder: true,
            user_initiated: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NavigationContext {
    pub tor_required: bool,
    pub tor_ready: bool,
    pub clearnet_fallback_allowed: bool,
    pub new_identity_wipe_in_progress: bool,
    pub extensions_enabled: bool,
    pub telemetry_enabled: bool,
    pub cef_enforcement_ready: bool,
}

impl NavigationContext {
    pub fn default_placeholder() -> Self {
        Self {
            tor_required: true,
            tor_ready: false,
            clearnet_fallback_allowed: false,
            new_identity_wipe_in_progress: false,
            extensions_enabled: false,
            telemetry_enabled: false,
            cef_enforcement_ready: false,
        }
    }

    pub fn from_tor_status(tor_status: &TorStatus, new_identity_state: NewIdentityState) -> Self {
        Self {
            tor_required: tor_status.tor_required,
            tor_ready: tor_status.kind == TorStatusKind::Ready && tor_status.can_browse(),
            clearnet_fallback_allowed: tor_status.clearnet_fallback_allowed,
            new_identity_wipe_in_progress: matches!(
                new_identity_state,
                NewIdentityState::Planning | NewIdentityState::Wiping
            ),
            extensions_enabled: false,
            telemetry_enabled: false,
            cef_enforcement_ready: false,
        }
    }

    pub fn tor_ready_placeholder() -> Self {
        Self {
            tor_required: true,
            tor_ready: true,
            clearnet_fallback_allowed: false,
            new_identity_wipe_in_progress: false,
            extensions_enabled: false,
            telemetry_enabled: false,
            cef_enforcement_ready: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NavigationPolicy {
    pub tor_required: bool,
    pub clearnet_fallback_allowed: bool,
    pub extensions_enabled: bool,
    pub telemetry_enabled: bool,
    pub allow_file_urls: bool,
    pub allow_http_with_warning: bool,
    pub allow_external_schemes_with_confirmation: bool,
}

impl NavigationPolicy {
    pub fn default_strict() -> Self {
        Self {
            tor_required: true,
            clearnet_fallback_allowed: false,
            extensions_enabled: false,
            telemetry_enabled: false,
            allow_file_urls: false,
            allow_http_with_warning: true,
            allow_external_schemes_with_confirmation: false,
        }
    }

    pub fn from_app_config(config: &AppConfig) -> Self {
        Self {
            tor_required: config.tor_required,
            clearnet_fallback_allowed: config.clearnet_fallback_allowed,
            extensions_enabled: config.extensions_enabled,
            telemetry_enabled: config.telemetry_enabled,
            allow_file_urls: false,
            allow_http_with_warning: true,
            allow_external_schemes_with_confirmation: false,
        }
    }

    pub fn from_default_policy() -> Result<Self, NavigationPolicyError> {
        let document = load_default_policy().map_err(NavigationPolicyError::from_policy_loader)?;
        Ok(Self::from_app_config(&document.config))
    }

    pub fn evaluate(
        &self,
        request: &NavigationRequest,
        context: &NavigationContext,
    ) -> Result<NavigationDecision, NavigationPolicyError> {
        let trimmed = request.raw_url.trim();
        if trimmed.is_empty() {
            return Ok(NavigationDecision::blocked(
                request.raw_url.clone(),
                String::new(),
                NavigationBlockReason::EmptyUrl,
                "Navigation blocked because the address is empty.",
                false,
            ));
        }

        if context.new_identity_wipe_in_progress {
            return Ok(NavigationDecision::blocked(
                request.raw_url.clone(),
                String::new(),
                NavigationBlockReason::NewIdentityWipeInProgress,
                "Navigation is blocked while New Identity wipe is in progress.",
                false,
            ));
        }

        if self.tor_required && !context.tor_ready {
            return Ok(NavigationDecision::blocked(
                request.raw_url.clone(),
                String::new(),
                NavigationBlockReason::TorNotReady,
                "Browsing is locked until Tor is ready.",
                true,
            ));
        }

        if request.is_download_placeholder {
            return Ok(NavigationDecision::deferred(
                request.raw_url.clone(),
                String::new(),
                NavigationBlockReason::DownloadHandoffPlaceholder,
                "Download request handed off to download policy for evaluation. Real download handling is not implemented yet.",
                false,
            ));
        }

        if let Some(scheme) = raw_url_scheme(trimmed) {
            if is_external_app_scheme(scheme) {
                let requires_confirmation = self.allow_external_schemes_with_confirmation;
                return Ok(NavigationDecision::blocked(
                    request.raw_url.clone(),
                    scheme.to_string(),
                    NavigationBlockReason::ExternalAppLaunch,
                    if requires_confirmation {
                        "External app launch requires user confirmation."
                    } else {
                        "External app schemes are blocked by default."
                    },
                    requires_confirmation,
                ));
            }
        }

        let parsed = parse_navigation_url(trimmed)?;

        if is_extension_scheme(parsed.scheme()) && !self.extensions_enabled {
            return Ok(NavigationDecision::blocked(
                request.raw_url.clone(),
                parsed.scheme().to_string(),
                NavigationBlockReason::ExtensionUrlBlocked,
                "Extension URLs are blocked because browser extensions are disabled.",
                false,
            ));
        }

        if parsed.scheme() == "file" && !self.allow_file_urls {
            return Ok(NavigationDecision::blocked(
                request.raw_url.clone(),
                "file".to_string(),
                NavigationBlockReason::FileUrlBlocked,
                "Local file URLs are blocked by default.",
                false,
            ));
        }

        if is_external_app_scheme(parsed.scheme()) {
            let requires_confirmation = self.allow_external_schemes_with_confirmation;
            return Ok(NavigationDecision::blocked(
                request.raw_url.clone(),
                parsed.scheme().to_string(),
                NavigationBlockReason::ExternalAppLaunch,
                if requires_confirmation {
                    "External app links require future user confirmation before opening."
                } else {
                    "External app links are blocked by default."
                },
                false,
            )
            .with_requires_user_confirmation(requires_confirmation));
        }

        if !self.telemetry_enabled && is_telemetry_like_url(&parsed) {
            return Ok(NavigationDecision::blocked(
                request.raw_url.clone(),
                parsed.scheme().to_string(),
                NavigationBlockReason::TelemetryEndpointBlocked,
                "Telemetry, update, and debug endpoints are blocked by default.",
                false,
            ));
        }

        if is_internal_browser_url(&parsed) {
            return Ok(NavigationDecision::allowed(
                request.raw_url.clone(),
                parsed.scheme().to_string(),
                "Internal browser page navigation is allowed.",
            ));
        }

        if !is_supported_web_scheme(parsed.scheme()) {
            return Ok(NavigationDecision::blocked(
                request.raw_url.clone(),
                parsed.scheme().to_string(),
                NavigationBlockReason::UnsupportedScheme,
                "This URL scheme is not supported for navigation.",
                false,
            ));
        }

        if self.tor_required
            && !context.clearnet_fallback_allowed
            && !context.tor_ready
            && requires_clearnet_fallback(&parsed)
        {
            return Ok(NavigationDecision::blocked(
                request.raw_url.clone(),
                parsed.scheme().to_string(),
                NavigationBlockReason::ClearnetFallbackRequired,
                "Navigation would require clear-net fallback, which is disabled.",
                true,
            ));
        }

        if parsed.scheme() == "http" && self.allow_http_with_warning {
            return Ok(NavigationDecision::warn_then_allow(
                request.raw_url.clone(),
                "http".to_string(),
                "HTTP connections may reduce transport security. Future policy may restrict them further.",
            ));
        }

        if parsed.scheme() == "https" || is_onion_url(&parsed) {
            let message = if is_onion_url(&parsed) {
                "Onion service navigation is allowed when Tor is ready."
            } else {
                "HTTPS navigation is allowed when Tor is ready."
            };

            let decision = NavigationDecision::allowed(
                request.raw_url.clone(),
                parsed.scheme().to_string(),
                message,
            );

            if !context.cef_enforcement_ready {
                return Ok(NavigationDecision::deferred(
                    request.raw_url.clone(),
                    parsed.scheme().to_string(),
                    NavigationBlockReason::CefEnforcementPlaceholder,
                    "Navigation is permitted by policy but deferred until CEF enforcement is implemented.",
                    false,
                ));
            }

            return Ok(decision);
        }

        Ok(NavigationDecision::blocked(
            request.raw_url.clone(),
            parsed.scheme().to_string(),
            NavigationBlockReason::UnsupportedScheme,
            "This navigation request is not allowed by the current policy.",
            false,
        ))
    }
}

impl Default for NavigationPolicy {
    fn default() -> Self {
        Self::default_strict()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NavigationDecision {
    pub kind: NavigationDecisionKind,
    pub requested_url: String,
    pub normalized_scheme: String,
    pub block_reason: Option<NavigationBlockReason>,
    pub user_safe_message: String,
    pub can_retry_after_tor_ready: bool,
    pub requires_user_confirmation: bool,
}

impl NavigationDecision {
    pub fn allowed(requested_url: String, scheme: String, message: impl Into<String>) -> Self {
        Self {
            kind: NavigationDecisionKind::Allow,
            requested_url,
            normalized_scheme: scheme,
            block_reason: None,
            user_safe_message: message.into(),
            can_retry_after_tor_ready: false,
            requires_user_confirmation: false,
        }
    }

    pub fn blocked(
        requested_url: String,
        scheme: String,
        reason: NavigationBlockReason,
        message: impl Into<String>,
        can_retry_after_tor_ready: bool,
    ) -> Self {
        Self {
            kind: NavigationDecisionKind::Block,
            requested_url,
            normalized_scheme: scheme,
            block_reason: Some(reason),
            user_safe_message: message.into(),
            can_retry_after_tor_ready,
            requires_user_confirmation: false,
        }
    }

    pub fn deferred(
        requested_url: String,
        scheme: String,
        reason: NavigationBlockReason,
        message: impl Into<String>,
        can_retry_after_tor_ready: bool,
    ) -> Self {
        Self {
            kind: NavigationDecisionKind::Defer,
            requested_url,
            normalized_scheme: scheme,
            block_reason: Some(reason),
            user_safe_message: message.into(),
            can_retry_after_tor_ready,
            requires_user_confirmation: false,
        }
    }

    pub fn warn_then_allow(
        requested_url: String,
        scheme: String,
        message: impl Into<String>,
    ) -> Self {
        Self {
            kind: NavigationDecisionKind::WarnThenAllow,
            requested_url,
            normalized_scheme: scheme,
            block_reason: None,
            user_safe_message: message.into(),
            can_retry_after_tor_ready: false,
            requires_user_confirmation: false,
        }
    }

    pub fn with_requires_user_confirmation(mut self, value: bool) -> Self {
        self.requires_user_confirmation = value;
        self
    }

    pub fn is_navigation_permitted(&self) -> bool {
        matches!(
            self.kind,
            NavigationDecisionKind::Allow | NavigationDecisionKind::WarnThenAllow
        )
    }

    pub fn does_not_claim_guaranteed_anonymity(&self) -> bool {
        text_avoids_guaranteed_anonymity_claims(&self.user_safe_message)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NavigationPolicyError {
    PolicyLoader(String),
    MalformedUrl { url: String, reason: String },
}

impl NavigationPolicyError {
    fn from_policy_loader(error: impl Display) -> Self {
        Self::PolicyLoader(error.to_string())
    }
}

impl Display for NavigationPolicyError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::PolicyLoader(message) => write!(formatter, "policy loader error: {message}"),
            Self::MalformedUrl { url, reason } => {
                write!(formatter, "malformed navigation URL {url}: {reason}")
            }
        }
    }
}

impl std::error::Error for NavigationPolicyError {}

fn parse_navigation_url(raw: &str) -> Result<Url, NavigationPolicyError> {
    let candidate = if looks_like_bare_host(raw) {
        format!("https://{raw}")
    } else {
        raw.to_string()
    };

    Url::parse(&candidate).map_err(|error| NavigationPolicyError::MalformedUrl {
        url: raw.to_string(),
        reason: error.to_string(),
    })
}

fn looks_like_bare_host(raw: &str) -> bool {
    raw_url_scheme(raw).is_none() && !raw.starts_with("about:") && !raw.starts_with("ltor:")
}

fn is_supported_web_scheme(scheme: &str) -> bool {
    matches!(scheme, "http" | "https")
}

fn is_extension_scheme(scheme: &str) -> bool {
    matches!(
        scheme,
        "chrome-extension" | "moz-extension" | "extension" | "ms-browser-extension"
    )
}

fn is_external_app_scheme(scheme: &str) -> bool {
    matches!(
        scheme,
        "mailto" | "tel" | "sms" | "smsto" | "geo" | "intent" | "x-dtgpen" | "callto" | "sip"
    )
}

fn is_internal_browser_url(url: &Url) -> bool {
    match url.scheme() {
        "about" => matches!(url.path(), "/" | "/blank" | "/newtab" | "blank" | "newtab"),
        "ltor" => matches!(url.path(), "/start" | "/settings" | "start" | "settings"),
        _ => false,
    }
}

fn is_onion_url(url: &Url) -> bool {
    url.host_str()
        .map(|host| host.to_ascii_lowercase().ends_with(".onion"))
        .unwrap_or(false)
}

fn is_telemetry_like_url(url: &Url) -> bool {
    let host = url.host_str().unwrap_or_default().to_ascii_lowercase();
    let path = url.path().to_ascii_lowercase();
    let joined = format!("{host}{path}");

    joined.contains("telemetry")
        || joined.contains("metrics")
        || joined.contains("crashreport")
        || joined.contains("safebrowsing")
        || joined.contains("/debug/")
        || joined.contains("update.googleapis.com")
        || joined.contains("clientservices.googleapis.com")
}

fn requires_clearnet_fallback(_url: &Url) -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    fn policy() -> NavigationPolicy {
        NavigationPolicy::default_strict()
    }

    fn tor_not_ready_context() -> NavigationContext {
        NavigationContext::default_placeholder()
    }

    fn tor_ready_context() -> NavigationContext {
        NavigationContext::tor_ready_placeholder()
    }

    #[test]
    fn blocks_https_when_tor_required_and_not_ready() {
        let decision = policy()
            .evaluate(
                &NavigationRequest::new("https://example.com"),
                &tor_not_ready_context(),
            )
            .expect("evaluation should succeed");

        assert_eq!(decision.kind, NavigationDecisionKind::Block);
        assert_eq!(
            decision.block_reason,
            Some(NavigationBlockReason::TorNotReady)
        );
        assert!(decision.can_retry_after_tor_ready);
    }

    #[test]
    fn allows_https_when_tor_ready() {
        let decision = policy()
            .evaluate(
                &NavigationRequest::new("https://example.com"),
                &tor_ready_context(),
            )
            .expect("evaluation should succeed");

        assert_eq!(decision.kind, NavigationDecisionKind::Defer);
        assert_eq!(
            decision.block_reason,
            Some(NavigationBlockReason::CefEnforcementPlaceholder)
        );
    }

    #[test]
    fn allows_onion_when_tor_ready() {
        let decision = policy()
            .evaluate(
                &NavigationRequest::new("https://example.onion"),
                &tor_ready_context(),
            )
            .expect("evaluation should succeed");

        assert_eq!(decision.kind, NavigationDecisionKind::Defer);
        assert_eq!(decision.normalized_scheme, "https");
    }

    #[test]
    fn blocks_empty_and_malformed_urls() {
        let empty = policy()
            .evaluate(&NavigationRequest::new(""), &tor_ready_context())
            .expect("evaluation should succeed");
        assert_eq!(empty.block_reason, Some(NavigationBlockReason::EmptyUrl));

        let malformed = policy().evaluate(
            &NavigationRequest::new("https://[::1"),
            &tor_ready_context(),
        );
        assert!(matches!(
            malformed,
            Err(NavigationPolicyError::MalformedUrl { .. })
        ));
    }

    #[test]
    fn blocks_file_urls_by_default() {
        let decision = policy()
            .evaluate(
                &NavigationRequest::new("file:///etc/passwd"),
                &tor_ready_context(),
            )
            .expect("evaluation should succeed");

        assert_eq!(decision.kind, NavigationDecisionKind::Block);
        assert_eq!(
            decision.block_reason,
            Some(NavigationBlockReason::FileUrlBlocked)
        );
    }

    #[test]
    fn blocks_extension_urls_by_default() {
        let decision = policy()
            .evaluate(
                &NavigationRequest::new("chrome-extension://abc/settings.html"),
                &tor_ready_context(),
            )
            .expect("evaluation should succeed");

        assert_eq!(decision.kind, NavigationDecisionKind::Block);
        assert_eq!(
            decision.block_reason,
            Some(NavigationBlockReason::ExtensionUrlBlocked)
        );
    }

    #[test]
    fn blocks_external_schemes_by_default() {
        let decision = policy()
            .evaluate(
                &NavigationRequest::new("mailto:test@example.com"),
                &tor_ready_context(),
            )
            .expect("evaluation should succeed");

        assert_eq!(decision.kind, NavigationDecisionKind::Block);
        assert_eq!(
            decision.block_reason,
            Some(NavigationBlockReason::ExternalAppLaunch)
        );
    }

    #[test]
    fn blocks_navigation_during_new_identity_wipe() {
        let mut context = tor_ready_context();
        context.new_identity_wipe_in_progress = true;

        let decision = policy()
            .evaluate(&NavigationRequest::new("https://example.com"), &context)
            .expect("evaluation should succeed");

        assert_eq!(
            decision.block_reason,
            Some(NavigationBlockReason::NewIdentityWipeInProgress)
        );
    }

    #[test]
    fn http_uses_warn_then_allow_placeholder_when_tor_ready() {
        let decision = policy()
            .evaluate(
                &NavigationRequest::new("http://example.com"),
                &tor_ready_context(),
            )
            .expect("evaluation should succeed");

        assert_eq!(decision.kind, NavigationDecisionKind::WarnThenAllow);
    }

    #[test]
    fn allows_internal_start_pages_when_tor_ready() {
        let decision = policy()
            .evaluate(&NavigationRequest::new("about:blank"), &tor_ready_context())
            .expect("evaluation should succeed");

        assert_eq!(decision.kind, NavigationDecisionKind::Allow);
    }

    #[test]
    fn user_messages_do_not_claim_guaranteed_anonymity() {
        let decision = policy()
            .evaluate(
                &NavigationRequest::new("https://example.com"),
                &tor_not_ready_context(),
            )
            .expect("evaluation should succeed");

        assert!(decision.does_not_claim_guaranteed_anonymity());
    }
}
