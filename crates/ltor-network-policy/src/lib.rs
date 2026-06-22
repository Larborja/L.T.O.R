use ltor_core::{LtorError, LtorResult};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProxyPolicy {
    pub socks_host: String,
    pub socks_port: u16,
}

impl ProxyPolicy {
    pub fn tor_socks_default() -> Self {
        Self {
            socks_host: "127.0.0.1".to_string(),
            socks_port: 9050,
        }
    }

    pub fn endpoint(&self) -> String {
        format!("socks5://{}:{}", self.socks_host, self.socks_port)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NetworkPolicy {
    pub tor_required: bool,
    pub clearnet_fallback_allowed: bool,
    pub proxy: ProxyPolicy,
}

impl NetworkPolicy {
    pub fn tor_only_default() -> Self {
        Self {
            tor_required: true,
            clearnet_fallback_allowed: false,
            proxy: ProxyPolicy::tor_socks_default(),
        }
    }

    pub fn validate(&self) -> LtorResult<()> {
        if !self.tor_required {
            return Err(LtorError::Policy(
                "network policy must require Tor by default".to_string(),
            ));
        }

        if self.clearnet_fallback_allowed {
            return Err(LtorError::Policy(
                "clear-net fallback is forbidden by the default network policy".to_string(),
            ));
        }

        Ok(())
    }

    pub fn route_for_navigation_placeholder(&self, url: &str) -> LtorResult<RouteDecision> {
        self.validate()?;

        Ok(RouteDecision {
            url: url.to_string(),
            proxy_endpoint: self.proxy.endpoint(),
            direct_connection_allowed: false,
        })
    }
}

impl Default for NetworkPolicy {
    fn default() -> Self {
        Self::tor_only_default()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RouteDecision {
    pub url: String,
    pub proxy_endpoint: String,
    pub direct_connection_allowed: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_policy_requires_tor_without_fallback() {
        let policy = NetworkPolicy::default();

        assert!(policy.tor_required);
        assert!(!policy.clearnet_fallback_allowed);
        assert!(policy.validate().is_ok());
    }

    #[test]
    fn route_decision_never_allows_direct_connection_by_default() {
        let policy = NetworkPolicy::default();
        let decision = policy
            .route_for_navigation_placeholder("https://example.test")
            .expect("default route should be representable");

        assert_eq!(decision.proxy_endpoint, "socks5://127.0.0.1:9050");
        assert!(!decision.direct_connection_allowed);
    }
}
