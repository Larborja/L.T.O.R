use ltor_core::{LtorError, LtorResult};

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

    pub fn validate_loopback(&self) -> LtorResult<()> {
        let is_loopback = matches!(self.host.as_str(), "127.0.0.1" | "localhost" | "::1");

        if !is_loopback {
            return Err(LtorError::Tor(
                "Tor SOCKS proxy must be bound to a loopback address by default".to_string(),
            ));
        }

        Ok(())
    }
}

impl Default for SocksProxyConfig {
    fn default() -> Self {
        Self::new("127.0.0.1", 9050)
    }
}
