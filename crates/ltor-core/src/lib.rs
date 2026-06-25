pub mod config;
pub mod error;
pub mod policy;

pub use config::{AppConfig, PrivacyDefaults, DEFAULT_TOR_SOCKS_HOST, DEFAULT_TOR_SOCKS_PORT};
pub use error::{LtorError, LtorResult};
pub use policy::{load_default_policy, PolicyDocument, PolicyLoadRequest, PolicySource};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config_uses_privacy_baseline() {
        let config = AppConfig::default();

        assert!(config.tor_required);
        assert!(!config.clearnet_fallback_allowed);
        assert!(!config.persist_history);
        assert!(!config.persist_cookies);
        assert!(!config.persist_cache);
        assert!(!config.save_passwords);
        assert!(!config.autofill_enabled);
        assert!(!config.webrtc_enabled);
        assert!(!config.telemetry_enabled);
        assert!(!config.extensions_enabled);
        assert!(config.wipe_on_close);
    }

    #[test]
    fn default_policy_validates() {
        let policy = load_default_policy().expect("default policy should be valid");

        assert_eq!(policy.source, PolicySource::BuiltInDefault);
        assert!(policy.config.tor_required);
    }
}
