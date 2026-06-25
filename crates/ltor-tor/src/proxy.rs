use ltor_core::{DEFAULT_TOR_SOCKS_HOST, DEFAULT_TOR_SOCKS_PORT};

use crate::{TorError, TorResult};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SocksProxyConfig {
    pub host: String,
    pub port: u16,
}

impl SocksProxyConfig {
    pub fn new(host: impl Into<String>, port: u16) -> Self {
        Self {
            host: host.into(),
            port,
        }
    }

    pub fn endpoint(&self) -> String {
        format!("{}:{}", self.host, self.port)
    }
}

impl Default for SocksProxyConfig {
    fn default() -> Self {
        Self::new(DEFAULT_TOR_SOCKS_HOST, DEFAULT_TOR_SOCKS_PORT)
    }
}

impl SocksProxyConfig {
    pub fn validate_loopback(&self) -> TorResult<()> {
        let is_loopback = matches!(self.host.as_str(), "127.0.0.1" | "localhost" | "::1");

        if !is_loopback {
            return Err(TorError::InvalidSocksProxy(
                "Tor SOCKS proxy must be bound to a loopback address by default".to_string(),
            ));
        }

        Ok(())
    }
}
