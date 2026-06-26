use ltor_core::{
    DEFAULT_CEF_EXTERNAL_BROWSING_UNLOCKED, DEFAULT_CEF_PROXY_APPLIED_TO_COMMAND_LINE,
    DEFAULT_CEF_PROXY_BYPASS_LIST_POLICY, DEFAULT_CEF_PROXY_DNS_MODE,
    DEFAULT_CEF_PROXY_ENFORCEMENT_ENABLED, DEFAULT_CEF_PROXY_MODE,
    DEFAULT_CEF_PROXY_REQUIRES_TOR_BOOTSTRAP, DEFAULT_CEF_PROXY_SCHEME,
    DEFAULT_CEF_PROXY_WAITS_FOR_TOR_READY, DEFAULT_TOR_SOCKS_HOST, DEFAULT_TOR_SOCKS_PORT,
};

use crate::{TorError, TorResult};

/// CI-safe CEF Tor SOCKS proxy planning diagnostics (no CEF runtime, no network).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CefTorProxyPlanningDiagnostics {
    pub cef_proxy_mode: &'static str,
    pub cef_proxy_scheme: &'static str,
    pub cef_proxy_host_label: String,
    pub cef_proxy_port_label: String,
    pub cef_proxy_dns_mode: &'static str,
    pub cef_proxy_bypass_list_policy: &'static str,
    pub cef_proxy_applied_to_command_line: bool,
    pub cef_proxy_enforcement_enabled: bool,
    pub cef_proxy_requires_tor_bootstrap: bool,
    pub cef_proxy_waits_for_tor_ready: bool,
    pub cef_external_browsing_unlocked: bool,
    pub intended_proxy_server_flag: String,
    pub intended_host_resolver_rules: &'static str,
}

impl CefTorProxyPlanningDiagnostics {
    pub fn scaffold_defaults() -> Self {
        plan_cef_tor_proxy_settings(&SocksProxyConfig::default())
    }

    pub fn does_not_apply_or_enable_browsing(&self) -> bool {
        !self.cef_proxy_applied_to_command_line
            && !self.cef_proxy_enforcement_enabled
            && !self.cef_external_browsing_unlocked
            && self.cef_proxy_bypass_list_policy == "no_bypass_planned"
    }

    pub fn does_not_claim_tor_routing_active(&self) -> bool {
        self.cef_proxy_mode == "tor_socks_planned" && !self.cef_proxy_enforcement_enabled
    }
}

/// Plans future CEF command-line Tor SOCKS settings without applying them.
pub fn plan_cef_tor_proxy_settings(config: &SocksProxyConfig) -> CefTorProxyPlanningDiagnostics {
    let endpoint = config.endpoint();
    CefTorProxyPlanningDiagnostics {
        cef_proxy_mode: DEFAULT_CEF_PROXY_MODE,
        cef_proxy_scheme: DEFAULT_CEF_PROXY_SCHEME,
        cef_proxy_host_label: config.host.clone(),
        cef_proxy_port_label: config.port.to_string(),
        cef_proxy_dns_mode: DEFAULT_CEF_PROXY_DNS_MODE,
        cef_proxy_bypass_list_policy: DEFAULT_CEF_PROXY_BYPASS_LIST_POLICY,
        cef_proxy_applied_to_command_line: DEFAULT_CEF_PROXY_APPLIED_TO_COMMAND_LINE,
        cef_proxy_enforcement_enabled: DEFAULT_CEF_PROXY_ENFORCEMENT_ENABLED,
        cef_proxy_requires_tor_bootstrap: DEFAULT_CEF_PROXY_REQUIRES_TOR_BOOTSTRAP,
        cef_proxy_waits_for_tor_ready: DEFAULT_CEF_PROXY_WAITS_FOR_TOR_READY,
        cef_external_browsing_unlocked: DEFAULT_CEF_EXTERNAL_BROWSING_UNLOCKED,
        intended_proxy_server_flag: format!("--proxy-server=socks5://{endpoint}"),
        intended_host_resolver_rules: "MAP * ~NOTFOUND , EXCLUDE localhost",
    }
}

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

#[cfg(test)]
mod tests {
    use super::*;
    use ltor_core::DEFAULT_TOR_SOCKS_PORT;

    #[test]
    fn scaffold_defaults_do_not_apply_proxy_or_unlock_browsing() {
        let planning = CefTorProxyPlanningDiagnostics::scaffold_defaults();
        assert!(planning.does_not_apply_or_enable_browsing());
        assert!(planning.does_not_claim_tor_routing_active());
        assert_eq!(planning.cef_proxy_mode, "tor_socks_planned");
        assert_eq!(planning.cef_proxy_scheme, "socks5");
        assert_eq!(planning.cef_proxy_dns_mode, "socks5_remote_dns_required");
        assert_eq!(planning.cef_proxy_bypass_list_policy, "no_bypass_planned");
        assert!(!planning.cef_proxy_applied_to_command_line);
        assert!(!planning.cef_proxy_enforcement_enabled);
        assert!(planning.cef_proxy_requires_tor_bootstrap);
        assert!(planning.cef_proxy_waits_for_tor_ready);
        assert!(!planning.cef_external_browsing_unlocked);
    }

    #[test]
    fn intended_proxy_flag_uses_socks5_scheme() {
        let planning = plan_cef_tor_proxy_settings(&SocksProxyConfig::default());
        assert_eq!(
            planning.intended_proxy_server_flag,
            "--proxy-server=socks5://127.0.0.1:9050"
        );
        assert_eq!(planning.cef_proxy_host_label, "127.0.0.1");
        assert_eq!(
            planning.cef_proxy_port_label,
            DEFAULT_TOR_SOCKS_PORT.to_string()
        );
    }
}
