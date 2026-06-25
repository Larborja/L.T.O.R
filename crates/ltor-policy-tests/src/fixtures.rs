use ltor_core::{load_default_policy, AppConfig};
use ltor_download_policy::{DownloadContext, DownloadPolicy};
use ltor_navigation_policy::{NavigationContext, NavigationPolicy};
use ltor_session::{NewIdentityPlanner, NewIdentityRequest};
use ltor_tracker_policy::{RequestResourceType, TrackerPolicy, TrackerRequestPlaceholder};

pub const HTTPS_EXAMPLE: &str = "https://example.com";
pub const ONION_EXAMPLE: &str = "https://example.onion";
pub const FILE_ETC_PASSWD: &str = "file:///etc/passwd";
pub const MAILTO_TEST: &str = "mailto:test@example.com";
pub const MAGNET_EXAMPLE: &str = "magnet:?xt=urn:btih:example";
pub const TRACKER_SCRIPT_URL: &str = "https://cdn.example.test/tracker.js";
pub const CRYPTOMINER_SCRIPT_URL: &str = "https://cdn.example.test/coinhive.min.js";

pub fn default_safe_app_config() -> AppConfig {
    AppConfig::privacy_defaults()
}

pub fn default_safe_app_config_from_policy_file() -> AppConfig {
    load_default_policy()
        .expect("default policy JSON should load")
        .config
}

pub fn unsafe_clearnet_fallback_config() -> AppConfig {
    let mut config = default_safe_app_config();
    config.clearnet_fallback_allowed = true;
    config
}

pub fn unsafe_persistent_history_config() -> AppConfig {
    let mut config = default_safe_app_config();
    config.persist_history = true;
    config
}

pub fn unsafe_telemetry_enabled_config() -> AppConfig {
    let mut config = default_safe_app_config();
    config.telemetry_enabled = true;
    config
}

pub fn unsafe_external_filter_lists_config() -> AppConfig {
    let mut config = default_safe_app_config();
    config.external_filter_lists_enabled = true;
    config
}

pub fn default_navigation_policy() -> NavigationPolicy {
    NavigationPolicy::from_app_config(&default_safe_app_config())
}

pub fn default_download_policy() -> DownloadPolicy {
    DownloadPolicy::from_app_config(&default_safe_app_config())
}

pub fn default_tracker_policy() -> TrackerPolicy {
    TrackerPolicy::default_standard()
}

pub fn tor_ready_navigation_context() -> NavigationContext {
    NavigationContext::tor_ready_placeholder()
}

pub fn tor_not_ready_navigation_context() -> NavigationContext {
    NavigationContext::default_placeholder()
}

pub fn tor_ready_download_context() -> DownloadContext {
    DownloadContext {
        tor_ready: true,
        new_identity_wipe_in_progress: false,
        security_level: "standard".to_string(),
    }
}

pub fn tor_not_ready_download_context() -> DownloadContext {
    DownloadContext::default_placeholder()
}

pub fn tracker_third_party_script(url: &str) -> TrackerRequestPlaceholder {
    TrackerRequestPlaceholder {
        url: url.to_string(),
        resource_type: RequestResourceType::Script,
        first_party_host: "news.example.test".to_string(),
        request_host: "cdn.example.test".to_string(),
        is_third_party: true,
    }
}

pub fn default_new_identity_plan() -> ltor_session::NewIdentityPlan {
    let planner =
        NewIdentityPlanner::from_default_policies().expect("default new identity planner");
    planner
        .plan(NewIdentityRequest::default_placeholder())
        .expect("default new identity plan")
}
