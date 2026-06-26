pub mod config;
pub mod error;
pub mod policy;
pub mod policy_config;
pub mod url_privacy;

pub use config::{
    AppConfig, PrivacyDefaults, DEFAULT_AUTOFILL_ENABLED, DEFAULT_BLOCK_CRYPTOMINERS,
    DEFAULT_BLOCK_THIRD_PARTY_COOKIES, DEFAULT_BLOCK_TRACKING_PIXELS,
    DEFAULT_BROWSING_LOCKED_UNTIL_TOR_READY, DEFAULT_CEF_CONTEXT_MENU_COPY_LINK_COMMANDS_ALLOWED,
    DEFAULT_CEF_CONTEXT_MENU_DISPLAY_ALLOWED, DEFAULT_CEF_CONTEXT_MENU_HANDLER_HOOK_WIRED,
    DEFAULT_CEF_CONTEXT_MENU_INSPECT_DEVTOOLS_ALLOWED,
    DEFAULT_CEF_CONTEXT_MENU_NAVIGATION_COMMANDS_ALLOWED,
    DEFAULT_CEF_CONTEXT_MENU_OPEN_NEW_TAB_WINDOW_ALLOWED,
    DEFAULT_CEF_CONTEXT_MENU_PERMISSION_ALLOWS_MENUS, DEFAULT_CEF_CONTEXT_MENU_PERMISSION_DEFAULT,
    DEFAULT_CEF_CONTEXT_MENU_PERMISSION_ENFORCEMENT_MODE, DEFAULT_CEF_CONTEXT_MENU_POLICY_PRESENT,
    DEFAULT_CEF_CONTEXT_MENU_PRINT_VIEW_SOURCE_ALLOWED,
    DEFAULT_CEF_CONTEXT_MENU_SAVE_DOWNLOAD_COMMANDS_ALLOWED,
    DEFAULT_CEF_CONTEXT_MENU_SYSTEM_BROWSER_ALLOWED, DEFAULT_CEF_DOWNLOAD_ALLOWS_EXTERNAL_URLS,
    DEFAULT_CEF_DOWNLOAD_AUTO_OPEN_ALLOWED, DEFAULT_CEF_DOWNLOAD_HANDLER_HOOK_WIRED,
    DEFAULT_CEF_DOWNLOAD_METADATA_PERSISTENCE_ALLOWED,
    DEFAULT_CEF_DOWNLOAD_PERMISSION_ALLOWS_DOWNLOADS, DEFAULT_CEF_DOWNLOAD_PERMISSION_DEFAULT,
    DEFAULT_CEF_DOWNLOAD_PERMISSION_ENFORCEMENT_MODE,
    DEFAULT_CEF_DOWNLOAD_PERMISSION_POLICY_PRESENT, DEFAULT_CEF_DOWNLOAD_POLICY,
    DEFAULT_CEF_DOWNLOAD_SAVE_DIALOG_ALLOWED, DEFAULT_CEF_EXTERNAL_BROWSING_UNLOCKED,
    DEFAULT_CEF_EXTERNAL_PROTOCOL_POLICY, DEFAULT_CEF_JAVASCRIPT_DIALOG_ALERT_ALLOWED,
    DEFAULT_CEF_JAVASCRIPT_DIALOG_BEFOREUNLOAD_ALLOWED,
    DEFAULT_CEF_JAVASCRIPT_DIALOG_CONFIRM_ALLOWED,
    DEFAULT_CEF_JAVASCRIPT_DIALOG_HANDLER_HOOK_WIRED,
    DEFAULT_CEF_JAVASCRIPT_DIALOG_NATIVE_UI_ALLOWED,
    DEFAULT_CEF_JAVASCRIPT_DIALOG_PERMISSION_ALLOWS_DIALOGS,
    DEFAULT_CEF_JAVASCRIPT_DIALOG_PERMISSION_DEFAULT,
    DEFAULT_CEF_JAVASCRIPT_DIALOG_PERMISSION_ENFORCEMENT_MODE,
    DEFAULT_CEF_JAVASCRIPT_DIALOG_POLICY_PRESENT, DEFAULT_CEF_JAVASCRIPT_DIALOG_PROMPT_ALLOWED,
    DEFAULT_CEF_LOCAL_FILE_POLICY, DEFAULT_CEF_NAVIGATION_DEFAULT_ACTION,
    DEFAULT_CEF_NAVIGATION_POLICY_HOOKS_PRESENT, DEFAULT_CEF_PERMISSION_PROMPT_POLICY,
    DEFAULT_CEF_POLICY_ALLOWS_EXTERNAL_BROWSING, DEFAULT_CEF_POLICY_ENFORCEMENT_MODE,
    DEFAULT_CEF_POPUP_ALLOWS_EXTERNAL_URLS, DEFAULT_CEF_POPUP_HANDLER_HOOK_WIRED,
    DEFAULT_CEF_POPUP_NEW_TAB_ALLOWED, DEFAULT_CEF_POPUP_PERMISSION_ALLOWS_POPUPS,
    DEFAULT_CEF_POPUP_POLICY, DEFAULT_CEF_POPUP_SECONDARY_WINDOW_ALLOWED,
    DEFAULT_CEF_POPUP_SYSTEM_BROWSER_ALLOWED, DEFAULT_CEF_POPUP_TARGET_BLANK_ALLOWED,
    DEFAULT_CEF_POPUP_WINDOW_PERMISSION_DEFAULT,
    DEFAULT_CEF_POPUP_WINDOW_PERMISSION_ENFORCEMENT_MODE, DEFAULT_CEF_POPUP_WINDOW_POLICY_PRESENT,
    DEFAULT_CEF_PROXY_APPLIED_TO_COMMAND_LINE, DEFAULT_CEF_PROXY_BYPASS_LIST_POLICY,
    DEFAULT_CEF_PROXY_DNS_MODE, DEFAULT_CEF_PROXY_ENFORCEMENT_ENABLED, DEFAULT_CEF_PROXY_MODE,
    DEFAULT_CEF_PROXY_REQUIRES_TOR_BOOTSTRAP, DEFAULT_CEF_PROXY_SCHEME,
    DEFAULT_CEF_PROXY_WAITS_FOR_TOR_READY, DEFAULT_CEF_RESOURCE_LOAD_POLICY,
    DEFAULT_CLEARNET_FALLBACK_ALLOWED, DEFAULT_CROSS_SITE_COOKIES_ALLOWED,
    DEFAULT_EXTENSIONS_ENABLED, DEFAULT_EXTERNAL_FILTER_LISTS_ENABLED,
    DEFAULT_FINGERPRINT_PROTECTION_LEVEL, DEFAULT_FIRST_PARTY_ISOLATION_ENABLED,
    DEFAULT_ISOLATION_LEVEL, DEFAULT_JAVASCRIPT_RESTRICTION_LEVEL, DEFAULT_MEDIA_DEVICES_DEFAULT,
    DEFAULT_NEW_IDENTITY_CLEARS_SITE_CONTEXTS, DEFAULT_NORMALIZED_LANGUAGE,
    DEFAULT_NORMALIZED_TIMEZONE, DEFAULT_PERSIST_CACHE, DEFAULT_PERSIST_COOKIES,
    DEFAULT_PERSIST_CRASH_REPORTS, DEFAULT_PERSIST_DOWNLOADS_METADATA,
    DEFAULT_PERSIST_DOWNLOAD_RESUME_TOKENS, DEFAULT_PERSIST_DOWNLOAD_SOURCE_METADATA,
    DEFAULT_PERSIST_HISTORY, DEFAULT_PERSIST_INDEXED_DB, DEFAULT_PERSIST_LOCAL_STORAGE,
    DEFAULT_PERSIST_PARTIAL_DOWNLOAD_TRACKING, DEFAULT_PERSIST_SERVICE_WORKERS,
    DEFAULT_PERSIST_SITE_PERMISSIONS, DEFAULT_RESUMABLE_DOWNLOADS_ACROSS_SESSIONS,
    DEFAULT_SAVE_PASSWORDS, DEFAULT_SECURITY_LEVEL, DEFAULT_SITE_ISOLATION_ENABLED,
    DEFAULT_SITE_PERMISSIONS_PERSIST, DEFAULT_STORAGE_PARTITIONS_PERSIST,
    DEFAULT_TELEMETRY_ENABLED, DEFAULT_THIRD_PARTY_STORAGE_POLICY, DEFAULT_TOR_BINARY_BUNDLED,
    DEFAULT_TOR_BOOTSTRAP_CHECK_MODE, DEFAULT_TOR_BOOTSTRAP_VERIFIED,
    DEFAULT_TOR_BROWSING_UNLOCKED_BY_BOOTSTRAP, DEFAULT_TOR_CIRCUIT_ISOLATION_ENABLED,
    DEFAULT_TOR_CONTROL_AUTH_ATTEMPTED, DEFAULT_TOR_CONTROL_CONNECTION_ATTEMPTED,
    DEFAULT_TOR_DETECTION_LAUNCHES_PROCESS, DEFAULT_TOR_DETECTION_MAKES_NETWORK_CALLS,
    DEFAULT_TOR_DETECTION_MODE, DEFAULT_TOR_LAUNCH_IN_NORMAL_VALIDATION, DEFAULT_TOR_REQUIRED,
    DEFAULT_TOR_SOCKS_HOST, DEFAULT_TOR_SOCKS_PORT, DEFAULT_TOR_SUPERVISION_MODE,
    DEFAULT_TRACKER_BLOCKING_ENABLED, DEFAULT_TRACKER_PROTECTION_LEVEL, DEFAULT_USER_RULES_ENABLED,
    DEFAULT_WEBRTC_ENABLED, DEFAULT_WIPE_ON_CLOSE,
};
pub use error::{LtorError, LtorResult};
pub use policy::{
    load_default_policy, load_policy_from_path, PolicyDocument, PolicyLoadRequest, PolicySource,
};
pub use policy_config::{
    PolicyConfig, PolicyConfigError, PolicyConfigLoader, PolicyOverridePlaceholder,
    DEFAULT_POLICY_RELATIVE_PATH,
};
pub use url_privacy::{raw_url_scheme, text_avoids_guaranteed_anonymity_claims};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config_uses_privacy_baseline() {
        let config = AppConfig::default();

        assert!(config.tor_required);
        assert!(!config.clearnet_fallback_allowed);
        assert!(DEFAULT_BROWSING_LOCKED_UNTIL_TOR_READY);
        assert!(!DEFAULT_TOR_LAUNCH_IN_NORMAL_VALIDATION);
        assert!(!DEFAULT_TOR_BINARY_BUNDLED);
        assert!(!DEFAULT_TOR_BOOTSTRAP_VERIFIED);
        assert_eq!(DEFAULT_TOR_BOOTSTRAP_CHECK_MODE, "scaffold_only");
        assert!(!DEFAULT_TOR_CONTROL_CONNECTION_ATTEMPTED);
        assert!(!DEFAULT_TOR_CONTROL_AUTH_ATTEMPTED);
        assert!(!DEFAULT_TOR_BROWSING_UNLOCKED_BY_BOOTSTRAP);
        assert_eq!(DEFAULT_CEF_PROXY_MODE, "tor_socks_planned");
        assert_eq!(DEFAULT_CEF_PROXY_SCHEME, "socks5");
        assert!(!DEFAULT_CEF_PROXY_APPLIED_TO_COMMAND_LINE);
        assert!(!DEFAULT_CEF_PROXY_ENFORCEMENT_ENABLED);
        assert!(!DEFAULT_CEF_EXTERNAL_BROWSING_UNLOCKED);
        assert!(DEFAULT_CEF_NAVIGATION_POLICY_HOOKS_PRESENT);
        assert!(!DEFAULT_CEF_POLICY_ALLOWS_EXTERNAL_BROWSING);
        assert_eq!(DEFAULT_CEF_POLICY_ENFORCEMENT_MODE, "locked_scaffold");
        assert!(DEFAULT_CEF_DOWNLOAD_PERMISSION_POLICY_PRESENT);
        assert_eq!(DEFAULT_CEF_DOWNLOAD_PERMISSION_DEFAULT, "deny");
        assert_eq!(
            DEFAULT_CEF_DOWNLOAD_PERMISSION_ENFORCEMENT_MODE,
            "locked_scaffold"
        );
        assert!(!DEFAULT_CEF_DOWNLOAD_HANDLER_HOOK_WIRED);
        assert!(!DEFAULT_CEF_DOWNLOAD_SAVE_DIALOG_ALLOWED);
        assert!(!DEFAULT_CEF_DOWNLOAD_AUTO_OPEN_ALLOWED);
        assert!(!DEFAULT_CEF_DOWNLOAD_METADATA_PERSISTENCE_ALLOWED);
        assert!(!DEFAULT_CEF_DOWNLOAD_ALLOWS_EXTERNAL_URLS);
        assert!(!DEFAULT_CEF_DOWNLOAD_PERMISSION_ALLOWS_DOWNLOADS);
        assert!(DEFAULT_CEF_POPUP_WINDOW_POLICY_PRESENT);
        assert_eq!(DEFAULT_CEF_POPUP_WINDOW_PERMISSION_DEFAULT, "deny");
        assert_eq!(
            DEFAULT_CEF_POPUP_WINDOW_PERMISSION_ENFORCEMENT_MODE,
            "locked_scaffold"
        );
        assert!(!DEFAULT_CEF_POPUP_HANDLER_HOOK_WIRED);
        assert!(!DEFAULT_CEF_POPUP_NEW_TAB_ALLOWED);
        assert!(!DEFAULT_CEF_POPUP_TARGET_BLANK_ALLOWED);
        assert!(!DEFAULT_CEF_POPUP_SECONDARY_WINDOW_ALLOWED);
        assert!(!DEFAULT_CEF_POPUP_SYSTEM_BROWSER_ALLOWED);
        assert!(!DEFAULT_CEF_POPUP_ALLOWS_EXTERNAL_URLS);
        assert!(!DEFAULT_CEF_POPUP_PERMISSION_ALLOWS_POPUPS);
        assert!(DEFAULT_CEF_JAVASCRIPT_DIALOG_POLICY_PRESENT);
        assert_eq!(
            DEFAULT_CEF_JAVASCRIPT_DIALOG_PERMISSION_DEFAULT,
            "auto_dismiss"
        );
        assert_eq!(
            DEFAULT_CEF_JAVASCRIPT_DIALOG_PERMISSION_ENFORCEMENT_MODE,
            "locked_scaffold"
        );
        assert!(!DEFAULT_CEF_JAVASCRIPT_DIALOG_HANDLER_HOOK_WIRED);
        assert!(!DEFAULT_CEF_JAVASCRIPT_DIALOG_ALERT_ALLOWED);
        assert!(!DEFAULT_CEF_JAVASCRIPT_DIALOG_CONFIRM_ALLOWED);
        assert!(!DEFAULT_CEF_JAVASCRIPT_DIALOG_PROMPT_ALLOWED);
        assert!(!DEFAULT_CEF_JAVASCRIPT_DIALOG_BEFOREUNLOAD_ALLOWED);
        assert!(!DEFAULT_CEF_JAVASCRIPT_DIALOG_NATIVE_UI_ALLOWED);
        assert!(!DEFAULT_CEF_JAVASCRIPT_DIALOG_PERMISSION_ALLOWS_DIALOGS);
        assert!(DEFAULT_CEF_CONTEXT_MENU_POLICY_PRESENT);
        assert_eq!(DEFAULT_CEF_CONTEXT_MENU_PERMISSION_DEFAULT, "suppress");
        assert_eq!(
            DEFAULT_CEF_CONTEXT_MENU_PERMISSION_ENFORCEMENT_MODE,
            "locked_scaffold"
        );
        assert!(!DEFAULT_CEF_CONTEXT_MENU_HANDLER_HOOK_WIRED);
        assert!(!DEFAULT_CEF_CONTEXT_MENU_DISPLAY_ALLOWED);
        assert!(!DEFAULT_CEF_CONTEXT_MENU_NAVIGATION_COMMANDS_ALLOWED);
        assert!(!DEFAULT_CEF_CONTEXT_MENU_SAVE_DOWNLOAD_COMMANDS_ALLOWED);
        assert!(!DEFAULT_CEF_CONTEXT_MENU_COPY_LINK_COMMANDS_ALLOWED);
        assert!(!DEFAULT_CEF_CONTEXT_MENU_INSPECT_DEVTOOLS_ALLOWED);
        assert!(!DEFAULT_CEF_CONTEXT_MENU_PRINT_VIEW_SOURCE_ALLOWED);
        assert!(!DEFAULT_CEF_CONTEXT_MENU_OPEN_NEW_TAB_WINDOW_ALLOWED);
        assert!(!DEFAULT_CEF_CONTEXT_MENU_SYSTEM_BROWSER_ALLOWED);
        assert!(!DEFAULT_CEF_CONTEXT_MENU_PERMISSION_ALLOWS_MENUS);
        assert_eq!(DEFAULT_TOR_SUPERVISION_MODE, "scaffold_only");
        assert!(!config.persist_history);
        assert!(!config.persist_cookies);
        assert!(!config.persist_cache);
        assert!(!config.persist_local_storage);
        assert!(!config.persist_indexed_db);
        assert!(!config.persist_service_workers);
        assert!(!config.persist_site_permissions);
        assert!(!config.persist_downloads_metadata);
        assert!(!config.persist_partial_download_tracking);
        assert!(!config.persist_download_source_metadata);
        assert!(!config.persist_download_resume_tokens);
        assert!(!config.resumable_downloads_across_sessions);
        assert!(!config.persist_crash_reports);
        assert!(!config.save_passwords);
        assert!(!config.autofill_enabled);
        assert!(!config.webrtc_enabled);
        assert_eq!(
            config.fingerprint_protection_level,
            DEFAULT_FINGERPRINT_PROTECTION_LEVEL
        );
        assert!(config.tracker_blocking_enabled);
        assert_eq!(
            config.tracker_protection_level,
            DEFAULT_TRACKER_PROTECTION_LEVEL
        );
        assert!(config.block_third_party_cookies);
        assert!(config.block_tracking_pixels);
        assert!(config.block_cryptominers);
        assert!(!config.external_filter_lists_enabled);
        assert!(!config.user_rules_enabled);
        assert!(config.site_isolation_enabled);
        assert_eq!(config.isolation_level, DEFAULT_ISOLATION_LEVEL);
        assert!(config.first_party_isolation_enabled);
        assert_eq!(
            config.third_party_storage_policy,
            DEFAULT_THIRD_PARTY_STORAGE_POLICY
        );
        assert!(!config.cross_site_cookies_allowed);
        assert!(!config.site_permissions_persist);
        assert!(!config.storage_partitions_persist);
        assert!(!config.tor_circuit_isolation_enabled);
        assert!(config.new_identity_clears_site_contexts);
        assert_eq!(config.security_level, DEFAULT_SECURITY_LEVEL);
        assert_eq!(
            config.javascript_restriction_level,
            DEFAULT_JAVASCRIPT_RESTRICTION_LEVEL
        );
        assert_eq!(config.media_devices_default, DEFAULT_MEDIA_DEVICES_DEFAULT);
        assert!(!config.telemetry_enabled);
        assert!(!config.extensions_enabled);
        assert!(config.wipe_on_close);
    }

    #[test]
    fn default_policy_validates() {
        let policy = load_default_policy().expect("default policy should be valid");

        assert!(matches!(
            policy.source,
            PolicySource::FilePath(ref label) if label == "default-policy.json"
        ));
        assert!(policy.config.tor_required);
        assert_eq!(policy.config.security_level, DEFAULT_SECURITY_LEVEL);
    }

    #[test]
    fn default_policy_matches_privacy_defaults() {
        let loaded = load_default_policy().expect("default policy should load");
        let defaults = AppConfig::privacy_defaults();

        assert_eq!(loaded.config, defaults);
    }
}
