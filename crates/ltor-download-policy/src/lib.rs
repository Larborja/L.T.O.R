use std::fmt::{Display, Formatter};
use std::path::Path;

use ltor_core::{
    load_default_policy, raw_url_scheme, text_avoids_guaranteed_anonymity_claims, AppConfig,
};
use ltor_session::NewIdentityState;
use ltor_storage_policy::{StorageCategory, StoragePolicy};
use ltor_tor::{TorStatus, TorStatusKind};
use url::Url;

pub const DOWNLOAD_PRIVACY_DISCLAIMER: &str =
    "Download policy reduces metadata retention risk but does not guarantee anonymity.";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DownloadDecisionKind {
    Allow,
    Block,
    DeferUntilTorReady,
    WarnThenAllow,
    RequireUserConfirmation,
}

impl DownloadDecisionKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Allow => "allow",
            Self::Block => "block",
            Self::DeferUntilTorReady => "defer_until_tor_ready",
            Self::WarnThenAllow => "warn_then_allow",
            Self::RequireUserConfirmation => "require_user_confirmation",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum DownloadRisk {
    Low,
    Medium,
    High,
    Unknown,
}

impl DownloadRisk {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Low => "low",
            Self::Medium => "medium",
            Self::High => "high",
            Self::Unknown => "unknown",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DownloadResumeMode {
    NoResume,
    SameSessionOnly,
    CrossSessionOptIn,
}

impl DownloadResumeMode {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::NoResume => "no_resume",
            Self::SameSessionOnly => "same_session_only",
            Self::CrossSessionOptIn => "cross_session_opt_in",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DownloadMetadataCategory {
    OriginalUrl,
    FinalUrl,
    Referrer,
    RequestHeaders,
    Cookies,
    ETag,
    LastModified,
    ByteRangeState,
    PartialFilePath,
    CompletedFilePath,
    MimeType,
    FileSize,
    Timestamp,
    SourceSiteContext,
    MalwareScanResultPlaceholder,
}

impl DownloadMetadataCategory {
    pub fn all() -> &'static [Self] {
        &[
            Self::OriginalUrl,
            Self::FinalUrl,
            Self::Referrer,
            Self::RequestHeaders,
            Self::Cookies,
            Self::ETag,
            Self::LastModified,
            Self::ByteRangeState,
            Self::PartialFilePath,
            Self::CompletedFilePath,
            Self::MimeType,
            Self::FileSize,
            Self::Timestamp,
            Self::SourceSiteContext,
            Self::MalwareScanResultPlaceholder,
        ]
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::OriginalUrl => "original_url",
            Self::FinalUrl => "final_url",
            Self::Referrer => "referrer",
            Self::RequestHeaders => "request_headers",
            Self::Cookies => "cookies",
            Self::ETag => "etag",
            Self::LastModified => "last_modified",
            Self::ByteRangeState => "byte_range_state",
            Self::PartialFilePath => "partial_file_path",
            Self::CompletedFilePath => "completed_file_path",
            Self::MimeType => "mime_type",
            Self::FileSize => "file_size",
            Self::Timestamp => "timestamp",
            Self::SourceSiteContext => "source_site_context",
            Self::MalwareScanResultPlaceholder => "malware_scan_result_placeholder",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DownloadMetadataPolicy {
    pub persist_categories: Vec<DownloadMetadataCategory>,
    pub session_only_categories: Vec<DownloadMetadataCategory>,
}

impl DownloadMetadataPolicy {
    pub fn privacy_first_default() -> Self {
        Self {
            persist_categories: Vec::new(),
            session_only_categories: DownloadMetadataCategory::all().to_vec(),
        }
    }

    pub fn metadata_persistence_allowed(&self) -> bool {
        !self.persist_categories.is_empty()
    }

    pub fn category_is_persisted(&self, category: DownloadMetadataCategory) -> bool {
        self.persist_categories.contains(&category)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DownloadResumePolicy {
    pub mode: DownloadResumeMode,
}

impl DownloadResumePolicy {
    pub fn privacy_first_default() -> Self {
        Self {
            mode: DownloadResumeMode::SameSessionOnly,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DownloadStoragePolicy {
    pub user_chosen_destination_allowed: bool,
    pub wipe_partial_on_new_identity: bool,
    pub wipe_partial_on_close: bool,
    pub keep_download_history: bool,
}

impl DownloadStoragePolicy {
    pub fn privacy_first_default() -> Self {
        Self {
            user_chosen_destination_allowed: true,
            wipe_partial_on_new_identity: true,
            wipe_partial_on_close: true,
            keep_download_history: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DownloadPolicy {
    pub tor_required: bool,
    pub metadata_policy: DownloadMetadataPolicy,
    pub resume_policy: DownloadResumePolicy,
    pub storage_policy: DownloadStoragePolicy,
    pub allow_http_with_warning: bool,
    pub allow_file_urls: bool,
    pub security_level: String,
}

impl DownloadPolicy {
    pub fn privacy_first_default() -> Self {
        Self {
            tor_required: true,
            metadata_policy: DownloadMetadataPolicy::privacy_first_default(),
            resume_policy: DownloadResumePolicy::privacy_first_default(),
            storage_policy: DownloadStoragePolicy::privacy_first_default(),
            allow_http_with_warning: true,
            allow_file_urls: false,
            security_level: "standard".to_string(),
        }
    }

    pub fn from_app_config(config: &AppConfig) -> Self {
        let mut policy = Self::privacy_first_default();
        policy.tor_required = config.tor_required;
        policy.security_level = config.security_level.clone();

        if config.resumable_downloads_across_sessions {
            policy.resume_policy.mode = DownloadResumeMode::CrossSessionOptIn;
        } else if config.persist_download_resume_tokens {
            policy.resume_policy.mode = DownloadResumeMode::SameSessionOnly;
        } else {
            policy.resume_policy.mode = DownloadResumeMode::SameSessionOnly;
        }

        if config.persist_downloads_metadata
            || config.persist_download_source_metadata
            || config.persist_partial_download_tracking
            || config.persist_download_resume_tokens
        {
            policy.metadata_policy.persist_categories = DownloadMetadataCategory::all().to_vec();
        }

        policy.storage_policy.keep_download_history = config.persist_downloads_metadata;
        policy
    }

    pub fn from_default_policy() -> Result<Self, DownloadPolicyError> {
        let document = load_default_policy().map_err(DownloadPolicyError::from_policy_loader)?;
        Ok(Self::from_app_config(&document.config))
    }

    pub fn from_storage_policy(storage: &StoragePolicy) -> Self {
        let mut policy = Self::privacy_first_default();
        if storage.resumable_downloads_across_sessions {
            policy.resume_policy.mode = DownloadResumeMode::CrossSessionOptIn;
        }
        if storage.persist_downloads_metadata
            || storage.persist_download_source_metadata
            || storage.persist_partial_download_tracking
            || storage.persist_download_resume_tokens
        {
            policy.metadata_policy.persist_categories = DownloadMetadataCategory::all().to_vec();
        }
        policy.storage_policy.keep_download_history = storage.persist_downloads_metadata;
        policy
    }

    pub fn new_identity_wipe_categories(&self) -> Vec<StorageCategory> {
        let storage = StoragePolicy::default();
        storage
            .categories_to_wipe()
            .into_iter()
            .filter(|category| {
                matches!(
                    category,
                    StorageCategory::DownloadsMetadata
                        | StorageCategory::PartialDownloadTracking
                        | StorageCategory::DownloadSourceMetadata
                        | StorageCategory::DownloadResumeTokens
                )
            })
            .collect()
    }

    pub fn evaluate(
        &self,
        request: &DownloadRequest,
        context: &DownloadContext,
    ) -> Result<DownloadDecision, DownloadPolicyError> {
        let trimmed = request.raw_url.trim();
        if trimmed.is_empty() {
            return Ok(DownloadDecision::blocked(
                request.raw_url.clone(),
                "empty_url",
                "Download blocked because the URL is empty.",
                self,
            ));
        }

        if context.new_identity_wipe_in_progress {
            return Ok(DownloadDecision::blocked(
                request.raw_url.clone(),
                "new_identity_wipe_in_progress",
                "Downloads are blocked while New Identity wipe is in progress.",
                self,
            ));
        }

        if self.tor_required && !context.tor_ready {
            return Ok(DownloadDecision::defer_until_tor_ready(
                request.raw_url.clone(),
                "Downloads are deferred until Tor is ready.",
                self,
            ));
        }

        if let Some(scheme) = raw_url_scheme(trimmed) {
            if is_external_scheme(scheme) {
                return Ok(DownloadDecision::blocked(
                    request.raw_url.clone(),
                    "external_scheme",
                    "External app download schemes are blocked by default.",
                    self,
                )
                .with_requires_user_confirmation(true));
            }
        }

        let parsed = parse_download_url(trimmed)?;
        let scheme = parsed.scheme().to_string();

        if is_external_scheme(&scheme) {
            return Ok(DownloadDecision::blocked(
                request.raw_url.clone(),
                "external_scheme",
                "External app download schemes are blocked by default.",
                self,
            )
            .with_requires_user_confirmation(true));
        }

        if scheme == "file" && !self.allow_file_urls {
            return Ok(DownloadDecision::blocked(
                request.raw_url.clone(),
                "file_url_blocked",
                "Local file downloads are blocked by default.",
                self,
            ));
        }

        if !is_supported_download_scheme(&scheme) && scheme != "file" {
            return Ok(DownloadDecision::blocked(
                request.raw_url.clone(),
                "unsupported_scheme",
                "This download URL scheme is not supported.",
                self,
            ));
        }

        let risk = assess_download_risk(request, &parsed);

        if risk == DownloadRisk::High {
            return Ok(DownloadDecision::require_confirmation(
                request.raw_url.clone(),
                risk,
                "This download type may be dangerous. Future policy may require explicit user confirmation.",
                self,
            ));
        }

        if scheme == "http" && self.allow_http_with_warning {
            return Ok(DownloadDecision::warn_then_allow(
                request.raw_url.clone(),
                risk,
                "HTTP downloads may reduce transport security. Future policy may restrict them further.",
                self,
            ));
        }

        if scheme == "https" || is_onion_url(&parsed) {
            let message = if is_onion_url(&parsed) {
                "Onion service downloads are allowed when Tor is ready."
            } else {
                "HTTPS downloads are allowed when Tor is ready."
            };

            return Ok(DownloadDecision::allowed(
                request.raw_url.clone(),
                risk,
                message,
                self,
            ));
        }

        Ok(DownloadDecision::blocked(
            request.raw_url.clone(),
            "unsupported_scheme",
            "This download request is not allowed by the current policy.",
            self,
        ))
    }
}

impl Default for DownloadPolicy {
    fn default() -> Self {
        Self::privacy_first_default()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DownloadRequest {
    pub raw_url: String,
    pub suggested_filename: Option<String>,
    pub mime_type_hint: Option<String>,
    pub user_initiated: bool,
    pub source_site: Option<String>,
}

impl DownloadRequest {
    pub fn new(raw_url: impl Into<String>) -> Self {
        Self {
            raw_url: raw_url.into(),
            suggested_filename: None,
            mime_type_hint: None,
            user_initiated: true,
            source_site: None,
        }
    }

    pub fn with_filename(mut self, filename: impl Into<String>) -> Self {
        self.suggested_filename = Some(filename.into());
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DownloadContext {
    pub tor_ready: bool,
    pub new_identity_wipe_in_progress: bool,
    pub security_level: String,
}

impl DownloadContext {
    pub fn default_placeholder() -> Self {
        Self {
            tor_ready: false,
            new_identity_wipe_in_progress: false,
            security_level: "standard".to_string(),
        }
    }

    pub fn from_tor_status(tor_status: &TorStatus, new_identity_state: NewIdentityState) -> Self {
        Self {
            tor_ready: tor_status.kind == TorStatusKind::Ready && tor_status.can_browse(),
            new_identity_wipe_in_progress: matches!(
                new_identity_state,
                NewIdentityState::Planning | NewIdentityState::Wiping
            ),
            security_level: "standard".to_string(),
        }
    }

    pub fn tor_ready_placeholder() -> Self {
        Self {
            tor_ready: true,
            new_identity_wipe_in_progress: false,
            security_level: "standard".to_string(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DownloadDecision {
    pub kind: DownloadDecisionKind,
    pub requested_url: String,
    pub risk: DownloadRisk,
    pub resume_mode: DownloadResumeMode,
    pub metadata_persistence_allowed: bool,
    pub user_safe_message: String,
    pub requires_user_confirmation: bool,
    pub wipe_on_new_identity: bool,
    pub block_reason: Option<String>,
}

impl DownloadDecision {
    fn base(policy: &DownloadPolicy, requested_url: String) -> Self {
        Self {
            kind: DownloadDecisionKind::Block,
            requested_url,
            risk: DownloadRisk::Unknown,
            resume_mode: policy.resume_policy.mode,
            metadata_persistence_allowed: policy.metadata_policy.metadata_persistence_allowed(),
            user_safe_message: String::new(),
            requires_user_confirmation: false,
            wipe_on_new_identity: policy.storage_policy.wipe_partial_on_new_identity,
            block_reason: None,
        }
    }

    pub fn allowed(
        requested_url: String,
        risk: DownloadRisk,
        message: impl Into<String>,
        policy: &DownloadPolicy,
    ) -> Self {
        let mut decision = Self::base(policy, requested_url);
        decision.kind = DownloadDecisionKind::Allow;
        decision.risk = risk;
        decision.user_safe_message = message.into();
        decision
    }

    pub fn blocked(
        requested_url: String,
        reason: impl Into<String>,
        message: impl Into<String>,
        policy: &DownloadPolicy,
    ) -> Self {
        let mut decision = Self::base(policy, requested_url);
        decision.kind = DownloadDecisionKind::Block;
        decision.block_reason = Some(reason.into());
        decision.user_safe_message = message.into();
        decision
    }

    pub fn defer_until_tor_ready(
        requested_url: String,
        message: impl Into<String>,
        policy: &DownloadPolicy,
    ) -> Self {
        let mut decision = Self::base(policy, requested_url);
        decision.kind = DownloadDecisionKind::DeferUntilTorReady;
        decision.block_reason = Some("tor_not_ready".to_string());
        decision.user_safe_message = message.into();
        decision
    }

    pub fn warn_then_allow(
        requested_url: String,
        risk: DownloadRisk,
        message: impl Into<String>,
        policy: &DownloadPolicy,
    ) -> Self {
        let mut decision = Self::base(policy, requested_url);
        decision.kind = DownloadDecisionKind::WarnThenAllow;
        decision.risk = risk;
        decision.user_safe_message = message.into();
        decision
    }

    pub fn require_confirmation(
        requested_url: String,
        risk: DownloadRisk,
        message: impl Into<String>,
        policy: &DownloadPolicy,
    ) -> Self {
        let mut decision = Self::base(policy, requested_url);
        decision.kind = DownloadDecisionKind::RequireUserConfirmation;
        decision.risk = risk;
        decision.user_safe_message = message.into();
        decision.requires_user_confirmation = true;
        decision
    }

    pub fn with_requires_user_confirmation(mut self, value: bool) -> Self {
        self.requires_user_confirmation = value;
        self
    }

    pub fn is_download_permitted(&self) -> bool {
        matches!(
            self.kind,
            DownloadDecisionKind::Allow | DownloadDecisionKind::WarnThenAllow
        )
    }

    pub fn does_not_claim_guaranteed_anonymity(&self) -> bool {
        text_avoids_guaranteed_anonymity_claims(&self.user_safe_message)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DownloadPolicyError {
    PolicyLoader(String),
    MalformedUrl { url: String, reason: String },
}

impl DownloadPolicyError {
    fn from_policy_loader(error: impl Display) -> Self {
        Self::PolicyLoader(error.to_string())
    }
}

impl Display for DownloadPolicyError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::PolicyLoader(message) => write!(formatter, "policy loader error: {message}"),
            Self::MalformedUrl { url, reason } => {
                write!(formatter, "malformed download URL {url}: {reason}")
            }
        }
    }
}

impl std::error::Error for DownloadPolicyError {}

fn parse_download_url(raw: &str) -> Result<Url, DownloadPolicyError> {
    let candidate = if looks_like_bare_host(raw) {
        format!("https://{raw}")
    } else {
        raw.to_string()
    };

    Url::parse(&candidate).map_err(|error| DownloadPolicyError::MalformedUrl {
        url: raw.to_string(),
        reason: error.to_string(),
    })
}

fn looks_like_bare_host(raw: &str) -> bool {
    raw_url_scheme(raw).is_none()
}

fn is_supported_download_scheme(scheme: &str) -> bool {
    matches!(scheme, "http" | "https")
}

fn is_external_scheme(scheme: &str) -> bool {
    matches!(
        scheme,
        "mailto" | "tel" | "sms" | "smsto" | "geo" | "intent" | "magnet"
    )
}

fn is_onion_url(url: &Url) -> bool {
    url.host_str()
        .map(|host| host.to_ascii_lowercase().ends_with(".onion"))
        .unwrap_or(false)
}

fn assess_download_risk(request: &DownloadRequest, url: &Url) -> DownloadRisk {
    let filename = request
        .suggested_filename
        .as_deref()
        .or_else(|| {
            url.path_segments()
                .and_then(|segments| segments.last())
                .filter(|segment| !segment.is_empty())
        })
        .unwrap_or_default();

    let extension = Path::new(filename)
        .extension()
        .and_then(|value| value.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();

    if matches!(
        extension.as_str(),
        "exe" | "msi" | "dmg" | "app" | "bat" | "cmd" | "sh" | "apk" | "deb" | "rpm"
    ) {
        return DownloadRisk::High;
    }

    if matches!(
        extension.as_str(),
        "zip" | "rar" | "7z" | "tar" | "gz" | "bz2" | "xz"
    ) {
        return DownloadRisk::Medium;
    }

    if matches!(
        extension.as_str(),
        "pdf" | "doc" | "docx" | "xls" | "xlsx" | "ppt" | "pptx" | "odt"
    ) {
        return DownloadRisk::Medium;
    }

    if request.mime_type_hint.as_deref() == Some("application/octet-stream") {
        return DownloadRisk::Medium;
    }

    DownloadRisk::Low
}

#[cfg(test)]
mod tests {
    use super::*;
    use ltor_storage_policy::StoragePolicy;

    fn policy() -> DownloadPolicy {
        DownloadPolicy::privacy_first_default()
    }

    fn tor_not_ready_context() -> DownloadContext {
        DownloadContext::default_placeholder()
    }

    fn tor_ready_context() -> DownloadContext {
        DownloadContext::tor_ready_placeholder()
    }

    #[test]
    fn default_metadata_persistence_is_disabled() {
        let policy = policy();

        assert!(!policy.metadata_policy.metadata_persistence_allowed());
        assert!(policy.metadata_policy.persist_categories.is_empty());
        assert_eq!(
            policy.resume_policy.mode,
            DownloadResumeMode::SameSessionOnly
        );
        assert!(!policy.storage_policy.keep_download_history);
    }

    #[test]
    fn cross_session_resume_disabled_by_default() {
        let policy = policy();

        assert_ne!(
            policy.resume_policy.mode,
            DownloadResumeMode::CrossSessionOptIn
        );
    }

    #[test]
    fn downloads_deferred_when_tor_not_ready() {
        let decision = policy()
            .evaluate(
                &DownloadRequest::new("https://example.com/file.zip"),
                &tor_not_ready_context(),
            )
            .expect("evaluation should succeed");

        assert_eq!(decision.kind, DownloadDecisionKind::DeferUntilTorReady);
    }

    #[test]
    fn https_download_allowed_when_tor_ready() {
        let decision = policy()
            .evaluate(
                &DownloadRequest::new("https://example.com/report.pdf"),
                &tor_ready_context(),
            )
            .expect("evaluation should succeed");

        assert_eq!(decision.kind, DownloadDecisionKind::Allow);
        assert_eq!(decision.risk, DownloadRisk::Medium);
    }

    #[test]
    fn onion_download_allowed_when_tor_ready() {
        let decision = policy()
            .evaluate(
                &DownloadRequest::new("https://example.onion/archive.zip"),
                &tor_ready_context(),
            )
            .expect("evaluation should succeed");

        assert_eq!(decision.kind, DownloadDecisionKind::Allow);
    }

    #[test]
    fn plain_https_download_allowed_when_tor_ready() {
        let decision = policy()
            .evaluate(
                &DownloadRequest::new("https://example.com/data.bin"),
                &tor_ready_context(),
            )
            .expect("evaluation should succeed");

        assert_eq!(decision.kind, DownloadDecisionKind::Allow);
    }

    #[test]
    fn file_url_download_blocked_by_default() {
        let decision = policy()
            .evaluate(
                &DownloadRequest::new("file:///tmp/example.zip"),
                &tor_ready_context(),
            )
            .expect("evaluation should succeed");

        assert_eq!(decision.kind, DownloadDecisionKind::Block);
        assert_eq!(decision.block_reason, Some("file_url_blocked".to_string()));
    }

    #[test]
    fn external_scheme_blocked_by_default() {
        let decision = policy()
            .evaluate(
                &DownloadRequest::new("magnet:?xt=urn:btih:example"),
                &tor_ready_context(),
            )
            .expect("evaluation should succeed");

        assert_eq!(decision.kind, DownloadDecisionKind::Block);
        assert_eq!(decision.block_reason, Some("external_scheme".to_string()));
    }

    #[test]
    fn executable_downloads_require_confirmation_placeholder() {
        let decision = policy()
            .evaluate(
                &DownloadRequest::new("https://example.com/installer.exe"),
                &tor_ready_context(),
            )
            .expect("evaluation should succeed");

        assert_eq!(decision.kind, DownloadDecisionKind::RequireUserConfirmation);
        assert_eq!(decision.risk, DownloadRisk::High);
    }

    #[test]
    fn new_identity_wipe_includes_partial_download_tracking() {
        let policy = policy();
        let categories = policy.new_identity_wipe_categories();

        assert!(categories.contains(&StorageCategory::PartialDownloadTracking));
        assert!(categories.contains(&StorageCategory::DownloadsMetadata));
    }

    #[test]
    fn storage_policy_defaults_reject_cross_session_resume() {
        assert!(StoragePolicy::default()
            .validate_download_privacy_defaults()
            .is_ok());
    }

    #[test]
    fn user_messages_do_not_claim_guaranteed_anonymity() {
        let decision = policy()
            .evaluate(
                &DownloadRequest::new("https://example.com/file.txt"),
                &tor_not_ready_context(),
            )
            .expect("evaluation should succeed");

        assert!(decision.does_not_claim_guaranteed_anonymity());
        assert!(DOWNLOAD_PRIVACY_DISCLAIMER.contains("does not guarantee anonymity"));
    }
}
