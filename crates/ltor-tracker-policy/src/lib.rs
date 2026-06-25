use std::fmt::{Display, Formatter};

use ltor_core::{
    AppConfig, DEFAULT_BLOCK_CRYPTOMINERS, DEFAULT_BLOCK_THIRD_PARTY_COOKIES,
    DEFAULT_BLOCK_TRACKING_PIXELS, DEFAULT_EXTERNAL_FILTER_LISTS_ENABLED,
    DEFAULT_TRACKER_BLOCKING_ENABLED, DEFAULT_TRACKER_PROTECTION_LEVEL, DEFAULT_USER_RULES_ENABLED,
};

/// How aggressively L.T.O.R blocks trackers and related content.
///
/// Higher levels block more categories and may break more sites. Policy code
/// verifies that Aggressive and Strict never relax blocking below Standard.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum TrackerProtectionLevel {
    Standard,
    Aggressive,
    Strict,
}

impl TrackerProtectionLevel {
    pub fn parse(value: &str) -> Result<Self, TrackerPolicyError> {
        match value.trim().to_ascii_lowercase().as_str() {
            "standard" => Ok(Self::Standard),
            "aggressive" => Ok(Self::Aggressive),
            "strict" => Ok(Self::Strict),
            other => Err(TrackerPolicyError::InvalidProtectionLevel {
                value: other.to_string(),
            }),
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Standard => "standard",
            Self::Aggressive => "aggressive",
            Self::Strict => "strict",
        }
    }
}

/// Tracker and content-blocking categories modeled after common filter-list semantics.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum TrackerCategory {
    ThirdPartyTrackers,
    ThirdPartyCookies,
    Ads,
    AnalyticsScripts,
    FingerprintingScripts,
    SocialWidgets,
    Cryptominers,
    MalwarePhishingLists,
    TrackingPixels,
    RedirectTrackers,
    BounceTracking,
    CnameCloaking,
}

impl TrackerCategory {
    pub fn all() -> &'static [Self] {
        &[
            Self::ThirdPartyTrackers,
            Self::ThirdPartyCookies,
            Self::Ads,
            Self::AnalyticsScripts,
            Self::FingerprintingScripts,
            Self::SocialWidgets,
            Self::Cryptominers,
            Self::MalwarePhishingLists,
            Self::TrackingPixels,
            Self::RedirectTrackers,
            Self::BounceTracking,
            Self::CnameCloaking,
        ]
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::ThirdPartyTrackers => "third_party_trackers",
            Self::ThirdPartyCookies => "third_party_cookies",
            Self::Ads => "ads",
            Self::AnalyticsScripts => "analytics_scripts",
            Self::FingerprintingScripts => "fingerprinting_scripts",
            Self::SocialWidgets => "social_widgets",
            Self::Cryptominers => "cryptominers",
            Self::MalwarePhishingLists => "malware_phishing_lists",
            Self::TrackingPixels => "tracking_pixels",
            Self::RedirectTrackers => "redirect_trackers",
            Self::BounceTracking => "bounce_tracking",
            Self::CnameCloaking => "cname_cloaking",
        }
    }

    pub fn is_future_placeholder(self) -> bool {
        matches!(
            self,
            Self::MalwarePhishingLists | Self::BounceTracking | Self::CnameCloaking
        )
    }
}

/// What a blocking rule should do to a matching request.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum RuleAction {
    Block,
    Allow,
}

/// Where a blocking rule originates.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuleSource {
    BuiltIn,
    ExternalFilterList,
    UserRule,
    TemporarySession,
}

impl RuleSource {
    pub fn label(self) -> &'static str {
        match self {
            Self::BuiltIn => "built_in",
            Self::ExternalFilterList => "external_filter_list",
            Self::UserRule => "user_rule",
            Self::TemporarySession => "temporary_session",
        }
    }
}

/// Whether a rule is modeled in policy code or still a future integration placeholder.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuleImplementationStatus {
    Modeled,
    Planned,
}

/// A single content-blocking rule in the tracker policy model.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContentBlockingRule {
    pub category: TrackerCategory,
    pub action: RuleAction,
    pub source: RuleSource,
    pub implementation_status: RuleImplementationStatus,
    pub description: &'static str,
}

/// Result of placeholder request evaluation. Does not perform real network blocking.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RuleEvaluation {
    Allow {
        reason: String,
    },
    Block {
        category: TrackerCategory,
        source: RuleSource,
        reason: String,
    },
}

/// Placeholder request metadata for policy evaluation without CEF integration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrackerRequestPlaceholder {
    pub url: String,
    pub resource_type: RequestResourceType,
    pub first_party_host: String,
    pub request_host: String,
    pub is_third_party: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RequestResourceType {
    Document,
    Script,
    Image,
    Xhr,
    Fetch,
    Cookie,
    Redirect,
    Other,
}

/// CEF/Chromium integration surface for tracker blocking.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrackerIntegrationSurface {
    NetworkRequestInterception,
    SubresourceFilter,
    CookieBlocking,
    RedirectChainInspection,
    DnsCnameInspection,
}

impl TrackerIntegrationSurface {
    pub fn all() -> &'static [Self] {
        &[
            Self::NetworkRequestInterception,
            Self::SubresourceFilter,
            Self::CookieBlocking,
            Self::RedirectChainInspection,
            Self::DnsCnameInspection,
        ]
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::NetworkRequestInterception => "network_request_interception",
            Self::SubresourceFilter => "subresource_filter",
            Self::CookieBlocking => "cookie_blocking",
            Self::RedirectChainInspection => "redirect_chain_inspection",
            Self::DnsCnameInspection => "dns_cname_inspection",
        }
    }
}

/// Policy model for tracker blocking and content filtering.
///
/// This crate describes intended controls only. It does not intercept CEF requests yet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrackerPolicy {
    pub enabled: bool,
    pub level: TrackerProtectionLevel,
    pub block_third_party_cookies: bool,
    pub block_tracking_pixels: bool,
    pub block_cryptominers: bool,
    pub external_filter_lists_enabled: bool,
    pub user_rules_enabled: bool,
    pub rules: Vec<ContentBlockingRule>,
}

impl TrackerPolicy {
    pub fn default_standard() -> Self {
        Self::for_level(TrackerProtectionLevel::Standard)
    }

    pub fn for_level(level: TrackerProtectionLevel) -> Self {
        Self {
            enabled: DEFAULT_TRACKER_BLOCKING_ENABLED,
            level,
            block_third_party_cookies: DEFAULT_BLOCK_THIRD_PARTY_COOKIES,
            block_tracking_pixels: DEFAULT_BLOCK_TRACKING_PIXELS,
            block_cryptominers: DEFAULT_BLOCK_CRYPTOMINERS,
            external_filter_lists_enabled: DEFAULT_EXTERNAL_FILTER_LISTS_ENABLED,
            user_rules_enabled: DEFAULT_USER_RULES_ENABLED,
            rules: rules_for_level(level),
        }
    }

    pub fn from_app_config(config: &AppConfig) -> Result<Self, TrackerPolicyError> {
        let level = TrackerProtectionLevel::parse(&config.tracker_protection_level)?;
        let mut policy = Self {
            enabled: config.tracker_blocking_enabled,
            level,
            block_third_party_cookies: config.block_third_party_cookies,
            block_tracking_pixels: config.block_tracking_pixels,
            block_cryptominers: config.block_cryptominers,
            external_filter_lists_enabled: config.external_filter_lists_enabled,
            user_rules_enabled: config.user_rules_enabled,
            rules: rules_for_level(level),
        };

        policy.validate()?;
        Ok(policy)
    }

    pub fn active_block_categories(&self) -> Vec<TrackerCategory> {
        self.rules
            .iter()
            .filter(|rule| {
                rule.action == RuleAction::Block
                    && rule.implementation_status == RuleImplementationStatus::Modeled
            })
            .map(|rule| rule.category)
            .collect()
    }

    pub fn planned_request_controls(&self) -> Vec<ContentBlockingRule> {
        self.rules.clone()
    }

    pub fn surfaces_requiring_cef_integration(&self) -> Vec<TrackerIntegrationSurface> {
        TrackerIntegrationSurface::all().to_vec()
    }

    pub fn evaluate_request_placeholder(
        &self,
        request: &TrackerRequestPlaceholder,
    ) -> Result<RuleEvaluation, TrackerPolicyError> {
        if !self.enabled {
            return Ok(RuleEvaluation::Allow {
                reason: "tracker blocking is disabled".to_string(),
            });
        }

        if self.external_filter_lists_enabled {
            return Err(TrackerPolicyError::ExternalFilterListsNotImplemented);
        }

        if self.user_rules_enabled {
            return Err(TrackerPolicyError::UserRulesNotImplemented);
        }

        for rule in &self.rules {
            if rule.action != RuleAction::Block {
                continue;
            }

            if rule.implementation_status != RuleImplementationStatus::Modeled {
                continue;
            }

            if !category_matches_request(rule.category, request, self) {
                continue;
            }

            return Ok(RuleEvaluation::Block {
                category: rule.category,
                source: rule.source,
                reason: format!(
                    "placeholder evaluation blocked {} for {}",
                    rule.category.label(),
                    request.url
                ),
            });
        }

        Ok(RuleEvaluation::Allow {
            reason: "no modeled built-in rule matched".to_string(),
        })
    }

    pub fn validate(&self) -> Result<(), TrackerPolicyError> {
        if self.external_filter_lists_enabled {
            return Err(TrackerPolicyError::ExternalFilterListsDisabledByDefault);
        }

        if self.user_rules_enabled {
            return Err(TrackerPolicyError::UserRulesDisabledByDefault);
        }

        if !self.enabled {
            return Ok(());
        }

        validate_level_monotonicity()?;
        validate_common_cohort_defaults(self)?;

        Ok(())
    }

    /// Tracker blocking reduces cross-site tracking but does not guarantee anonymity.
    pub fn privacy_claim_disclaimer(&self) -> &'static str {
        "Tracker blocking reduces common cross-site tracking but does not guarantee anonymity against all adversaries."
    }

    pub fn does_not_claim_guaranteed_anonymity(&self) -> bool {
        true
    }
}

impl Default for TrackerPolicy {
    fn default() -> Self {
        Self::default_standard()
    }
}

pub fn rules_for_level(level: TrackerProtectionLevel) -> Vec<ContentBlockingRule> {
    let mut rules = Vec::new();

    for category in categories_blocked_at_level(level) {
        let (description, implementation_status) = rule_metadata(category, level);

        rules.push(ContentBlockingRule {
            category,
            action: RuleAction::Block,
            source: RuleSource::BuiltIn,
            implementation_status,
            description,
        });
    }

    rules
}

fn categories_blocked_at_level(level: TrackerProtectionLevel) -> Vec<TrackerCategory> {
    let mut categories = vec![
        TrackerCategory::Cryptominers,
        TrackerCategory::TrackingPixels,
        TrackerCategory::ThirdPartyCookies,
        TrackerCategory::ThirdPartyTrackers,
    ];

    if level >= TrackerProtectionLevel::Aggressive {
        categories.extend([
            TrackerCategory::Ads,
            TrackerCategory::AnalyticsScripts,
            TrackerCategory::SocialWidgets,
            TrackerCategory::RedirectTrackers,
        ]);
    }

    if level >= TrackerProtectionLevel::Strict {
        categories.push(TrackerCategory::FingerprintingScripts);
        categories.extend([
            TrackerCategory::MalwarePhishingLists,
            TrackerCategory::BounceTracking,
            TrackerCategory::CnameCloaking,
        ]);
    }

    categories.dedup();
    categories
}

fn rule_metadata(
    category: TrackerCategory,
    _level: TrackerProtectionLevel,
) -> (&'static str, RuleImplementationStatus) {
    match category {
        TrackerCategory::ThirdPartyTrackers => (
            "Block known third-party tracker scripts and requests using built-in cohort rules.",
            RuleImplementationStatus::Modeled,
        ),
        TrackerCategory::ThirdPartyCookies => (
            "Block third-party cookies by default to reduce cross-site tracking.",
            RuleImplementationStatus::Modeled,
        ),
        TrackerCategory::TrackingPixels => (
            "Block known one-pixel and beacon tracking image requests.",
            RuleImplementationStatus::Modeled,
        ),
        TrackerCategory::Cryptominers => (
            "Block known in-browser cryptomining scripts and workers.",
            RuleImplementationStatus::Modeled,
        ),
        TrackerCategory::Ads => (
            "Block additional third-party ad resources at Aggressive level and above.",
            RuleImplementationStatus::Modeled,
        ),
        TrackerCategory::AnalyticsScripts => (
            "Block common third-party analytics scripts at Aggressive level and above.",
            RuleImplementationStatus::Modeled,
        ),
        TrackerCategory::SocialWidgets => (
            "Block third-party social embeds and widgets at Aggressive level and above.",
            RuleImplementationStatus::Modeled,
        ),
        TrackerCategory::RedirectTrackers => (
            "Block known redirect-based tracking hops at Aggressive level and above.",
            RuleImplementationStatus::Modeled,
        ),
        TrackerCategory::FingerprintingScripts => (
            "Block additional fingerprinting-oriented scripts at Strict level.",
            RuleImplementationStatus::Modeled,
        ),
        TrackerCategory::MalwarePhishingLists => (
            "Future placeholder for malware and phishing list blocking at Strict level.",
            RuleImplementationStatus::Planned,
        ),
        TrackerCategory::BounceTracking => (
            "Future placeholder for bounce-tracking mitigation at Strict level.",
            RuleImplementationStatus::Planned,
        ),
        TrackerCategory::CnameCloaking => (
            "Future placeholder for CNAME cloaking detection at Strict level.",
            RuleImplementationStatus::Planned,
        ),
    }
}

fn category_matches_request(
    category: TrackerCategory,
    request: &TrackerRequestPlaceholder,
    policy: &TrackerPolicy,
) -> bool {
    match category {
        TrackerCategory::ThirdPartyTrackers => {
            request.is_third_party
                && matches!(
                    request.resource_type,
                    RequestResourceType::Script
                        | RequestResourceType::Xhr
                        | RequestResourceType::Fetch
                )
        }
        TrackerCategory::ThirdPartyCookies => {
            policy.block_third_party_cookies
                && request.is_third_party
                && request.resource_type == RequestResourceType::Cookie
        }
        TrackerCategory::TrackingPixels => {
            policy.block_tracking_pixels
                && request.is_third_party
                && request.resource_type == RequestResourceType::Image
                && is_tracking_pixel_placeholder(&request.url)
        }
        TrackerCategory::Cryptominers => {
            policy.block_cryptominers
                && matches!(
                    request.resource_type,
                    RequestResourceType::Script | RequestResourceType::Fetch
                )
                && is_cryptominer_placeholder(&request.url)
        }
        TrackerCategory::Ads => {
            request.is_third_party
                && matches!(
                    request.resource_type,
                    RequestResourceType::Script | RequestResourceType::Image
                )
                && is_ad_placeholder(&request.url)
        }
        TrackerCategory::AnalyticsScripts => {
            request.is_third_party && request.resource_type == RequestResourceType::Script && {
                is_analytics_placeholder(&request.url)
            }
        }
        TrackerCategory::SocialWidgets => {
            request.is_third_party
                && matches!(
                    request.resource_type,
                    RequestResourceType::Script | RequestResourceType::Image
                )
                && is_social_widget_placeholder(&request.url)
        }
        TrackerCategory::RedirectTrackers => {
            request.resource_type == RequestResourceType::Redirect
                && is_redirect_tracker_placeholder(&request.url)
        }
        TrackerCategory::FingerprintingScripts => {
            request.is_third_party
                && request.resource_type == RequestResourceType::Script
                && is_fingerprinting_script_placeholder(&request.url)
        }
        TrackerCategory::MalwarePhishingLists
        | TrackerCategory::BounceTracking
        | TrackerCategory::CnameCloaking => false,
    }
}

fn is_tracking_pixel_placeholder(url: &str) -> bool {
    let lower = url.to_ascii_lowercase();
    lower.contains("/pixel")
        || lower.contains("/beacon")
        || lower.contains("track.gif")
        || lower.contains("1x1")
}

fn is_cryptominer_placeholder(url: &str) -> bool {
    let lower = url.to_ascii_lowercase();
    lower.contains("coinhive")
        || lower.contains("cryptonight")
        || lower.contains("minero")
        || lower.contains("webmine")
}

fn is_ad_placeholder(url: &str) -> bool {
    let lower = url.to_ascii_lowercase();
    lower.contains("/ads/")
        || lower.contains("doubleclick")
        || lower.contains("adserver")
        || lower.contains("googlesyndication")
}

fn is_analytics_placeholder(url: &str) -> bool {
    let lower = url.to_ascii_lowercase();
    lower.contains("google-analytics")
        || lower.contains("googletagmanager")
        || lower.contains("segment.io")
        || lower.contains("analytics.js")
}

fn is_social_widget_placeholder(url: &str) -> bool {
    let lower = url.to_ascii_lowercase();
    lower.contains("facebook.com/plugins")
        || lower.contains("platform.twitter.com")
        || lower.contains("linkedin.com/embed")
}

fn is_redirect_tracker_placeholder(url: &str) -> bool {
    let lower = url.to_ascii_lowercase();
    lower.contains("click.redirect")
        || lower.contains("/redirect?")
        || lower.contains("track.redirect")
}

fn is_fingerprinting_script_placeholder(url: &str) -> bool {
    let lower = url.to_ascii_lowercase();
    lower.contains("fingerprint") || lower.contains("fpjs") || lower.contains("clientjs")
}

fn validate_level_monotonicity() -> Result<(), TrackerPolicyError> {
    let standard = categories_blocked_at_level(TrackerProtectionLevel::Standard);
    let aggressive = categories_blocked_at_level(TrackerProtectionLevel::Aggressive);
    let strict = categories_blocked_at_level(TrackerProtectionLevel::Strict);

    for category in &standard {
        if !aggressive.contains(category) {
            return Err(TrackerPolicyError::LevelOrderingViolation {
                category: *category,
                stricter_level: "aggressive",
            });
        }
        if !strict.contains(category) {
            return Err(TrackerPolicyError::LevelOrderingViolation {
                category: *category,
                stricter_level: "strict",
            });
        }
    }

    for category in &aggressive {
        if !strict.contains(category) {
            return Err(TrackerPolicyError::LevelOrderingViolation {
                category: *category,
                stricter_level: "strict",
            });
        }
    }

    Ok(())
}

fn validate_common_cohort_defaults(policy: &TrackerPolicy) -> Result<(), TrackerPolicyError> {
    if policy.level != TrackerProtectionLevel::Standard {
        return Ok(());
    }

    if !policy.block_third_party_cookies
        || !policy.block_tracking_pixels
        || !policy.block_cryptominers
    {
        return Err(TrackerPolicyError::UniquelyIdentifyingConfiguration {
            reason: "default Standard policy must block third-party cookies, tracking pixels, and cryptominers to stay in the common cohort",
        });
    }

    Ok(())
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TrackerPolicyError {
    InvalidProtectionLevel {
        value: String,
    },
    ExternalFilterListsDisabledByDefault,
    UserRulesDisabledByDefault,
    ExternalFilterListsNotImplemented,
    UserRulesNotImplemented,
    UniquelyIdentifyingConfiguration {
        reason: &'static str,
    },
    LevelOrderingViolation {
        category: TrackerCategory,
        stricter_level: &'static str,
    },
}

impl Display for TrackerPolicyError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidProtectionLevel { value } => {
                write!(formatter, "invalid tracker protection level: {value}")
            }
            Self::ExternalFilterListsDisabledByDefault => write!(
                formatter,
                "external filter lists are disabled by default to avoid per-user list drift"
            ),
            Self::UserRulesDisabledByDefault => write!(
                formatter,
                "user rules are disabled by default to avoid uniquely identifying custom blocking"
            ),
            Self::ExternalFilterListsNotImplemented => write!(
                formatter,
                "external filter list evaluation is not implemented yet"
            ),
            Self::UserRulesNotImplemented => {
                write!(formatter, "user rule evaluation is not implemented yet")
            }
            Self::UniquelyIdentifyingConfiguration { reason } => {
                write!(formatter, "tracker policy would create a uniquely identifying configuration: {reason}")
            }
            Self::LevelOrderingViolation {
                category,
                stricter_level,
            } => write!(
                formatter,
                "{stricter_level} must block at least the categories blocked by less strict levels (missing {})",
                category.label()
            ),
        }
    }
}

impl std::error::Error for TrackerPolicyError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_tracker_blocking_is_enabled() {
        let policy = TrackerPolicy::default();

        assert!(policy.enabled);
        assert_eq!(policy.level, TrackerProtectionLevel::Standard);
        assert!(policy.validate().is_ok());
    }

    #[test]
    fn standard_blocks_core_tracker_categories() {
        let policy = TrackerPolicy::default_standard();
        let blocked = policy.active_block_categories();

        assert!(blocked.contains(&TrackerCategory::ThirdPartyTrackers));
        assert!(blocked.contains(&TrackerCategory::ThirdPartyCookies));
        assert!(blocked.contains(&TrackerCategory::TrackingPixels));
        assert!(blocked.contains(&TrackerCategory::Cryptominers));
        assert!(!blocked.contains(&TrackerCategory::Ads));
    }

    #[test]
    fn standard_blocks_third_party_tracker_placeholder_request() {
        let policy = TrackerPolicy::default_standard();
        let evaluation = policy
            .evaluate_request_placeholder(&TrackerRequestPlaceholder {
                url: "https://tracker.example.test/script.js".to_string(),
                resource_type: RequestResourceType::Script,
                first_party_host: "news.example.test".to_string(),
                request_host: "tracker.example.test".to_string(),
                is_third_party: true,
            })
            .expect("evaluation should succeed");

        assert!(matches!(
            evaluation,
            RuleEvaluation::Block {
                category: TrackerCategory::ThirdPartyTrackers,
                ..
            }
        ));
    }

    #[test]
    fn standard_blocks_third_party_cookie_placeholder_request() {
        let policy = TrackerPolicy::default_standard();
        let evaluation = policy
            .evaluate_request_placeholder(&TrackerRequestPlaceholder {
                url: "https://tracker.example.test/set-cookie".to_string(),
                resource_type: RequestResourceType::Cookie,
                first_party_host: "news.example.test".to_string(),
                request_host: "tracker.example.test".to_string(),
                is_third_party: true,
            })
            .expect("evaluation should succeed");

        assert!(matches!(
            evaluation,
            RuleEvaluation::Block {
                category: TrackerCategory::ThirdPartyCookies,
                ..
            }
        ));
    }

    #[test]
    fn standard_blocks_tracking_pixel_placeholder_request() {
        let policy = TrackerPolicy::default_standard();
        let evaluation = policy
            .evaluate_request_placeholder(&TrackerRequestPlaceholder {
                url: "https://tracker.example.test/pixel.gif".to_string(),
                resource_type: RequestResourceType::Image,
                first_party_host: "news.example.test".to_string(),
                request_host: "tracker.example.test".to_string(),
                is_third_party: true,
            })
            .expect("evaluation should succeed");

        assert!(matches!(
            evaluation,
            RuleEvaluation::Block {
                category: TrackerCategory::TrackingPixels,
                ..
            }
        ));
    }

    #[test]
    fn standard_blocks_cryptominer_placeholder_request() {
        let policy = TrackerPolicy::default_standard();
        let evaluation = policy
            .evaluate_request_placeholder(&TrackerRequestPlaceholder {
                url: "https://cdn.example.test/coinhive.min.js".to_string(),
                resource_type: RequestResourceType::Script,
                first_party_host: "news.example.test".to_string(),
                request_host: "cdn.example.test".to_string(),
                is_third_party: true,
            })
            .expect("evaluation should succeed");

        assert!(matches!(
            evaluation,
            RuleEvaluation::Block {
                category: TrackerCategory::Cryptominers,
                ..
            }
        ));
    }

    #[test]
    fn aggressive_is_stricter_than_standard() {
        let standard = TrackerPolicy::for_level(TrackerProtectionLevel::Standard);
        let aggressive = TrackerPolicy::for_level(TrackerProtectionLevel::Aggressive);

        let standard_blocked = standard.active_block_categories();
        let aggressive_blocked = aggressive.active_block_categories();

        assert!(aggressive_blocked.len() > standard_blocked.len());
        for category in standard_blocked {
            assert!(aggressive_blocked.contains(&category));
        }

        assert!(aggressive_blocked.contains(&TrackerCategory::Ads));
        assert!(aggressive_blocked.contains(&TrackerCategory::AnalyticsScripts));
        assert!(aggressive_blocked.contains(&TrackerCategory::SocialWidgets));
        assert!(aggressive_blocked.contains(&TrackerCategory::RedirectTrackers));
    }

    #[test]
    fn strict_is_stricter_than_aggressive() {
        let aggressive = TrackerPolicy::for_level(TrackerProtectionLevel::Aggressive);
        let strict = TrackerPolicy::for_level(TrackerProtectionLevel::Strict);

        let aggressive_blocked = aggressive.active_block_categories();
        let strict_blocked = strict.active_block_categories();

        assert!(strict_blocked.len() > aggressive_blocked.len());
        for category in aggressive_blocked {
            assert!(strict_blocked.contains(&category));
        }

        assert!(strict_blocked.contains(&TrackerCategory::FingerprintingScripts));
    }

    #[test]
    fn external_filter_lists_are_disabled_by_default() {
        let policy = TrackerPolicy::default();

        assert!(!policy.external_filter_lists_enabled);
        assert!(policy.validate().is_ok());
    }

    #[test]
    fn enabling_external_filter_lists_fails_validation() {
        let mut policy = TrackerPolicy::default();
        policy.external_filter_lists_enabled = true;

        assert!(matches!(
            policy.validate(),
            Err(TrackerPolicyError::ExternalFilterListsDisabledByDefault)
        ));
    }

    #[test]
    fn user_rules_are_disabled_by_default() {
        let policy = TrackerPolicy::default();

        assert!(!policy.user_rules_enabled);
        assert!(policy.validate().is_ok());
    }

    #[test]
    fn enabling_user_rules_fails_validation() {
        let mut policy = TrackerPolicy::default();
        policy.user_rules_enabled = true;

        assert!(matches!(
            policy.validate(),
            Err(TrackerPolicyError::UserRulesDisabledByDefault)
        ));
    }

    #[test]
    fn policy_does_not_claim_guaranteed_anonymity() {
        let policy = TrackerPolicy::default();

        assert!(policy.does_not_claim_guaranteed_anonymity());
        assert!(policy
            .privacy_claim_disclaimer()
            .contains("does not guarantee anonymity"));
    }

    #[test]
    fn policy_can_be_built_from_app_config() {
        let config = AppConfig::default();
        let policy =
            TrackerPolicy::from_app_config(&config).expect("default app config should map cleanly");

        assert_eq!(policy, TrackerPolicy::default());
    }

    #[test]
    fn planned_request_controls_include_future_placeholders_at_strict() {
        let policy = TrackerPolicy::for_level(TrackerProtectionLevel::Strict);
        let planned = policy.planned_request_controls();

        assert!(planned.iter().any(|rule| {
            rule.category == TrackerCategory::BounceTracking
                && rule.implementation_status == RuleImplementationStatus::Planned
        }));
        assert!(planned.iter().any(|rule| {
            rule.category == TrackerCategory::CnameCloaking
                && rule.implementation_status == RuleImplementationStatus::Planned
        }));
    }

    #[test]
    fn surfaces_requiring_cef_integration_are_documented() {
        let policy = TrackerPolicy::default();

        assert_eq!(
            policy.surfaces_requiring_cef_integration().len(),
            TrackerIntegrationSurface::all().len()
        );
    }
}
