use crate::{LtorError, LtorResult};

pub const DEFAULT_TOR_SOCKS_HOST: &str = "127.0.0.1";
pub const DEFAULT_TOR_SOCKS_PORT: u16 = 9050;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppConfig {
    pub tor_required: bool,
    pub clearnet_fallback_allowed: bool,
    pub persist_history: bool,
    pub persist_cookies: bool,
    pub persist_cache: bool,
    pub save_passwords: bool,
    pub autofill_enabled: bool,
    pub webrtc_enabled: bool,
    pub telemetry_enabled: bool,
    pub extensions_enabled: bool,
    pub wipe_on_close: bool,
}

impl AppConfig {
    pub fn privacy_defaults() -> Self {
        Self {
            tor_required: true,
            clearnet_fallback_allowed: false,
            persist_history: false,
            persist_cookies: false,
            persist_cache: false,
            save_passwords: false,
            autofill_enabled: false,
            webrtc_enabled: false,
            telemetry_enabled: false,
            extensions_enabled: false,
            wipe_on_close: true,
        }
    }

    pub fn validate_privacy_baseline(&self) -> LtorResult<()> {
        if !self.tor_required {
            return Err(LtorError::Policy(
                "tor_required must be true for the default L.T.O.R policy".to_string(),
            ));
        }

        if self.clearnet_fallback_allowed {
            return Err(LtorError::Policy(
                "clear-net fallback is not allowed by the default L.T.O.R policy".to_string(),
            ));
        }

        if self.webrtc_enabled {
            return Err(LtorError::Policy(
                "WebRTC must stay disabled until leak tests prove the policy safe".to_string(),
            ));
        }

        if !self.wipe_on_close {
            return Err(LtorError::Policy(
                "wipe_on_close must be enabled for the default ephemeral policy".to_string(),
            ));
        }

        Ok(())
    }
}

impl Default for AppConfig {
    fn default() -> Self {
        Self::privacy_defaults()
    }
}

pub struct PrivacyDefaults;

impl PrivacyDefaults {
    pub fn browser_policy() -> AppConfig {
        AppConfig::privacy_defaults()
    }

    pub fn tor_socks_host() -> &'static str {
        DEFAULT_TOR_SOCKS_HOST
    }

    pub fn tor_socks_port() -> u16 {
        DEFAULT_TOR_SOCKS_PORT
    }
}
