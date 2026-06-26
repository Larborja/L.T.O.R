//! CEF Tor SOCKS proxy settings scaffold — CI-safe model for future Chromium proxy wiring.

use serde::{Deserialize, Serialize};

use crate::{
    tor_readiness::TorReadinessState, wire_local_tor_readiness, NativeBridgeError,
    NativeTorRuntimeSummary,
};
use ltor_core::{DEFAULT_TOR_SOCKS_HOST, DEFAULT_TOR_SOCKS_PORT};
use ltor_tor::{plan_cef_tor_proxy_settings, SocksProxyConfig};

pub const DEFAULT_CEF_TOR_PROXY_SUMMARY_RELATIVE_PATH: &str =
    "apps/desktop/native/generated/cef_tor_proxy_summary.json";

/// Planned proxy lifecycle for local CEF builds (not active until runtime wiring exists).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CefTorProxyMode {
    Disabled,
    TorSocksPlanned,
    TorSocksConfigured,
    TorSocksReady,
    Unavailable,
}

impl CefTorProxyMode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Disabled => "disabled",
            Self::TorSocksPlanned => "tor_socks_planned",
            Self::TorSocksConfigured => "tor_socks_configured",
            Self::TorSocksReady => "tor_socks_ready",
            Self::Unavailable => "unavailable",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "disabled" => Some(Self::Disabled),
            "tor_socks_planned" => Some(Self::TorSocksPlanned),
            "tor_socks_configured" => Some(Self::TorSocksConfigured),
            "tor_socks_ready" => Some(Self::TorSocksReady),
            "unavailable" => Some(Self::Unavailable),
            _ => None,
        }
    }
}

/// Resolved Tor SOCKS proxy settings for CEF/Chromium (scaffold only).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CefTorProxySettings {
    pub proxy_mode: String,
    pub socks_host: String,
    pub socks_port: u16,
    pub socks_endpoint: String,
    pub dns_over_socks: bool,
    pub clearnet_fallback_allowed: bool,
    pub proxy_bypass_list: Vec<String>,
    pub source: String,
    pub tor_readiness_state: String,
    pub browsing_locked: bool,
    pub external_browsing_allowed: bool,
    pub placeholder_only: bool,
    pub reason_code: String,
    pub intended_proxy_server_flag: String,
    pub intended_host_resolver_rules: String,
    pub intended_proxy_enforcement: String,
    pub cef_proxy_mode: String,
    pub cef_proxy_scheme: String,
    pub cef_proxy_host_label: String,
    pub cef_proxy_port_label: String,
    pub cef_proxy_dns_mode: String,
    pub cef_proxy_bypass_list_policy: String,
    pub cef_proxy_applied_to_command_line: bool,
    pub cef_proxy_enforcement_enabled: bool,
    pub cef_proxy_requires_tor_bootstrap: bool,
    pub cef_proxy_waits_for_tor_ready: bool,
    pub cef_external_browsing_unlocked: bool,
}

impl CefTorProxySettings {
    pub fn mode(&self) -> Option<CefTorProxyMode> {
        CefTorProxyMode::parse(&self.proxy_mode)
    }

    pub fn does_not_claim_guaranteed_anonymity(&self) -> bool {
        ltor_core::text_avoids_guaranteed_anonymity_claims(&self.intended_proxy_enforcement)
    }
}

/// Summary for JSON bridges, integration reports, and local demos.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CefTorProxySummary {
    pub proxy_mode: String,
    pub socks_host: String,
    pub socks_port: u16,
    pub socks_endpoint: String,
    pub dns_over_socks: bool,
    pub clearnet_fallback_allowed: bool,
    pub proxy_bypass_list: Vec<String>,
    pub source: String,
    pub tor_readiness_state: String,
    pub tor_can_browse: bool,
    pub browsing_locked: bool,
    pub external_browsing_allowed: bool,
    pub placeholder_only: bool,
    pub reason_code: String,
    pub intended_proxy_server_flag: String,
    pub intended_host_resolver_rules: String,
    pub intended_proxy_enforcement: String,
    pub cef_proxy_mode: String,
    pub cef_proxy_scheme: String,
    pub cef_proxy_host_label: String,
    pub cef_proxy_port_label: String,
    pub cef_proxy_dns_mode: String,
    pub cef_proxy_bypass_list_policy: String,
    pub cef_proxy_applied_to_command_line: bool,
    pub cef_proxy_enforcement_enabled: bool,
    pub cef_proxy_requires_tor_bootstrap: bool,
    pub cef_proxy_waits_for_tor_ready: bool,
    pub cef_external_browsing_unlocked: bool,
}

/// Builds Tor SOCKS proxy settings for future local CEF runtime wiring.
pub struct CefTorProxyAdapter {
    tor_readiness_state: String,
    tor_can_browse: bool,
    socks_host: String,
    socks_port: u16,
    source: String,
}

impl CefTorProxyAdapter {
    pub fn from_wired_local_readiness() -> Result<Self, NativeBridgeError> {
        let (readiness, _tor_status) = wire_local_tor_readiness()?;
        let tor_runtime = NativeTorRuntimeSummary::from_current_env();
        Ok(Self::from_components(
            readiness.readiness_state,
            readiness.can_browse,
            &tor_runtime,
        ))
    }

    pub fn from_components(
        tor_readiness_state: String,
        tor_can_browse: bool,
        tor_runtime: &NativeTorRuntimeSummary,
    ) -> Self {
        let (socks_host, socks_port, source) = if !tor_runtime.socks_host.is_empty() {
            (
                tor_runtime.socks_host.clone(),
                tor_runtime.socks_port,
                "tor_runtime_env".to_string(),
            )
        } else {
            (
                DEFAULT_TOR_SOCKS_HOST.to_string(),
                DEFAULT_TOR_SOCKS_PORT,
                "default".to_string(),
            )
        };

        Self {
            tor_readiness_state,
            tor_can_browse,
            socks_host,
            socks_port,
            source,
        }
    }

    pub fn default_placeholder_summary() -> Result<CefTorProxySummary, NativeBridgeError> {
        Ok(Self::from_wired_local_readiness()?.build_summary())
    }

    pub fn build_settings(&self) -> CefTorProxySettings {
        let (proxy_mode, reason_code) = resolve_proxy_mode(&self.tor_readiness_state);
        let socks_config = SocksProxyConfig::new(self.socks_host.clone(), self.socks_port);
        let planning = plan_cef_tor_proxy_settings(&socks_config);

        CefTorProxySettings {
            proxy_mode: proxy_mode.as_str().to_string(),
            socks_host: self.socks_host.clone(),
            socks_port: self.socks_port,
            socks_endpoint: socks_config.endpoint(),
            dns_over_socks: true,
            clearnet_fallback_allowed: false,
            proxy_bypass_list: Vec::new(),
            source: self.source.clone(),
            tor_readiness_state: self.tor_readiness_state.clone(),
            browsing_locked: true,
            external_browsing_allowed: false,
            placeholder_only: true,
            reason_code: reason_code.to_string(),
            intended_proxy_server_flag: planning.intended_proxy_server_flag,
            intended_host_resolver_rules: planning.intended_host_resolver_rules.to_string(),
            intended_proxy_enforcement: "placeholder_only".to_string(),
            cef_proxy_mode: planning.cef_proxy_mode.to_string(),
            cef_proxy_scheme: planning.cef_proxy_scheme.to_string(),
            cef_proxy_host_label: planning.cef_proxy_host_label,
            cef_proxy_port_label: planning.cef_proxy_port_label,
            cef_proxy_dns_mode: planning.cef_proxy_dns_mode.to_string(),
            cef_proxy_bypass_list_policy: planning.cef_proxy_bypass_list_policy.to_string(),
            cef_proxy_applied_to_command_line: planning.cef_proxy_applied_to_command_line,
            cef_proxy_enforcement_enabled: planning.cef_proxy_enforcement_enabled,
            cef_proxy_requires_tor_bootstrap: planning.cef_proxy_requires_tor_bootstrap,
            cef_proxy_waits_for_tor_ready: planning.cef_proxy_waits_for_tor_ready,
            cef_external_browsing_unlocked: planning.cef_external_browsing_unlocked,
        }
    }

    pub fn build_summary(&self) -> CefTorProxySummary {
        let settings = self.build_settings();
        CefTorProxySummary {
            proxy_mode: settings.proxy_mode,
            socks_host: settings.socks_host,
            socks_port: settings.socks_port,
            socks_endpoint: settings.socks_endpoint,
            dns_over_socks: settings.dns_over_socks,
            clearnet_fallback_allowed: settings.clearnet_fallback_allowed,
            proxy_bypass_list: settings.proxy_bypass_list,
            source: settings.source,
            tor_readiness_state: settings.tor_readiness_state,
            tor_can_browse: self.tor_can_browse,
            browsing_locked: settings.browsing_locked,
            external_browsing_allowed: settings.external_browsing_allowed,
            placeholder_only: settings.placeholder_only,
            reason_code: settings.reason_code,
            intended_proxy_server_flag: settings.intended_proxy_server_flag,
            intended_host_resolver_rules: settings.intended_host_resolver_rules,
            intended_proxy_enforcement: settings.intended_proxy_enforcement,
            cef_proxy_mode: settings.cef_proxy_mode,
            cef_proxy_scheme: settings.cef_proxy_scheme,
            cef_proxy_host_label: settings.cef_proxy_host_label,
            cef_proxy_port_label: settings.cef_proxy_port_label,
            cef_proxy_dns_mode: settings.cef_proxy_dns_mode,
            cef_proxy_bypass_list_policy: settings.cef_proxy_bypass_list_policy,
            cef_proxy_applied_to_command_line: settings.cef_proxy_applied_to_command_line,
            cef_proxy_enforcement_enabled: settings.cef_proxy_enforcement_enabled,
            cef_proxy_requires_tor_bootstrap: settings.cef_proxy_requires_tor_bootstrap,
            cef_proxy_waits_for_tor_ready: settings.cef_proxy_waits_for_tor_ready,
            cef_external_browsing_unlocked: settings.cef_external_browsing_unlocked,
        }
    }

    pub fn format_local_demo_report(&self) -> String {
        let summary = self.build_summary();
        let mut output = String::new();
        output.push_str("L.T.O.R CEF Tor proxy settings report\n");
        output.push_str("Experimental prototype — does not guarantee anonymity.\n");
        output.push_str(
            "Placeholder path: future CefInitialize proxy flags -> CefTorProxyAdapter\n\n",
        );

        output.push_str("== Proxy mode ==\n");
        output.push_str(&format!("  proxy_mode: {}\n", summary.proxy_mode));
        output.push_str(&format!("  reason_code: {}\n", summary.reason_code));
        output.push_str(&format!("  source: {}\n", summary.source));
        output.push_str(&format!(
            "  clearnet_fallback_allowed: {}\n",
            summary.clearnet_fallback_allowed
        ));
        output.push_str(&format!(
            "  proxy_bypass_list: {}\n",
            if summary.proxy_bypass_list.is_empty() {
                "(empty)".to_string()
            } else {
                summary.proxy_bypass_list.join(", ")
            }
        ));
        output.push_str(&format!("  dns_over_socks: {}\n\n", summary.dns_over_socks));

        output.push_str("== SOCKS endpoint ==\n");
        output.push_str(&format!("  socks_host: {}\n", summary.socks_host));
        output.push_str(&format!("  socks_port: {}\n", summary.socks_port));
        output.push_str(&format!("  socks_endpoint: {}\n\n", summary.socks_endpoint));

        output.push_str("== Readiness ==\n");
        output.push_str(&format!(
            "  tor_readiness_state: {}\n",
            summary.tor_readiness_state
        ));
        output.push_str(&format!("  tor_can_browse: {}\n", summary.tor_can_browse));
        output.push_str(&format!("  browsing_locked: {}\n", summary.browsing_locked));
        output.push_str(&format!(
            "  external_browsing_allowed: {}\n\n",
            summary.external_browsing_allowed
        ));

        output.push_str("== Intended CEF/Chromium settings (not applied yet) ==\n");
        output.push_str(&format!(
            "  intended_proxy_server_flag: {}\n",
            summary.intended_proxy_server_flag
        ));
        output.push_str(&format!(
            "  intended_host_resolver_rules: {}\n",
            summary.intended_host_resolver_rules
        ));
        output.push_str(&format!(
            "  intended_proxy_enforcement: {}\n",
            summary.intended_proxy_enforcement
        ));

        output.push_str("\n== CEF proxy scaffold (not applied yet) ==\n");
        output.push_str(&format!("  cef_proxy_mode: {}\n", summary.cef_proxy_mode));
        output.push_str(&format!(
            "  cef_proxy_scheme: {}\n",
            summary.cef_proxy_scheme
        ));
        output.push_str(&format!(
            "  cef_proxy_dns_mode: {}\n",
            summary.cef_proxy_dns_mode
        ));
        output.push_str(&format!(
            "  cef_proxy_bypass_list_policy: {}\n",
            summary.cef_proxy_bypass_list_policy
        ));
        output.push_str(&format!(
            "  cef_proxy_applied_to_command_line: {}\n",
            summary.cef_proxy_applied_to_command_line
        ));
        output.push_str(&format!(
            "  cef_proxy_enforcement_enabled: {}\n",
            summary.cef_proxy_enforcement_enabled
        ));
        output.push_str(&format!(
            "  cef_external_browsing_unlocked: {}\n",
            summary.cef_external_browsing_unlocked
        ));

        output.push_str("\nPrivacy note: proxy scaffolding does not enforce Tor routing until runtime leak validation exists.\n");
        output.push_str(
            "External navigation and downloads remain gated by action-gate placeholders.\n",
        );
        output
    }
}

fn resolve_proxy_mode(tor_readiness_state: &str) -> (CefTorProxyMode, &'static str) {
    match TorReadinessState::parse(tor_readiness_state) {
        Some(TorReadinessState::ReadyFromStatusFile)
        | Some(TorReadinessState::ReadyFromOptInCheck) => {
            (CefTorProxyMode::TorSocksReady, "tor_socks_endpoint_ready")
        }
        Some(TorReadinessState::BinaryConfigured) | Some(TorReadinessState::RuntimePlanned) => {
            (CefTorProxyMode::TorSocksConfigured, "tor_proxy_not_ready")
        }
        Some(TorReadinessState::Unavailable) => {
            (CefTorProxyMode::Unavailable, "tor_proxy_not_ready")
        }
        Some(TorReadinessState::NotConfigured) | None => {
            (CefTorProxyMode::TorSocksPlanned, "proxy_not_configured")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_proxy_mode_is_planned_not_active() {
        let summary =
            CefTorProxyAdapter::default_placeholder_summary().expect("summary should build");

        assert_eq!(summary.proxy_mode, "tor_socks_planned");
        assert!(summary.placeholder_only);
        assert_eq!(summary.reason_code, "proxy_not_configured");
    }

    #[test]
    fn default_socks_endpoint_is_loopback() {
        let summary =
            CefTorProxyAdapter::default_placeholder_summary().expect("summary should build");

        assert_eq!(summary.socks_host, DEFAULT_TOR_SOCKS_HOST);
        assert_eq!(summary.socks_port, DEFAULT_TOR_SOCKS_PORT);
        assert!(summary.socks_endpoint.starts_with("127.0.0.1:"));
    }

    #[test]
    fn clearnet_fallback_is_false_by_default() {
        let summary =
            CefTorProxyAdapter::default_placeholder_summary().expect("summary should build");

        assert!(!summary.clearnet_fallback_allowed);
        assert!(!summary.cef_proxy_applied_to_command_line);
        assert!(!summary.cef_proxy_enforcement_enabled);
        assert!(!summary.cef_external_browsing_unlocked);
        assert_eq!(summary.cef_proxy_bypass_list_policy, "no_bypass_planned");
    }

    #[test]
    fn missing_tor_readiness_keeps_proxy_not_ready() {
        let tor_runtime = NativeTorRuntimeSummary::default_placeholder_summary();
        let adapter =
            CefTorProxyAdapter::from_components("not_configured".to_string(), false, &tor_runtime);
        let summary = adapter.build_summary();

        assert_eq!(summary.proxy_mode, "tor_socks_planned");
        assert_eq!(summary.reason_code, "proxy_not_configured");
        assert!(!summary.tor_can_browse);
    }

    #[test]
    fn explicit_readiness_updates_proxy_status_without_unlocking_browsing() {
        let tor_runtime = NativeTorRuntimeSummary::default_placeholder_summary();
        let adapter = CefTorProxyAdapter::from_components(
            "ready_from_opt_in_check".to_string(),
            true,
            &tor_runtime,
        );
        let summary = adapter.build_summary();

        assert_eq!(summary.proxy_mode, "tor_socks_ready");
        assert!(summary.tor_can_browse);
        assert!(summary.browsing_locked);
        assert!(!summary.external_browsing_allowed);
        assert!(!summary.clearnet_fallback_allowed);
    }

    #[test]
    fn bypass_list_is_empty_by_default() {
        let summary =
            CefTorProxyAdapter::default_placeholder_summary().expect("summary should build");

        assert!(summary.proxy_bypass_list.is_empty());
    }

    #[test]
    fn proxy_report_avoids_unsafe_wording() {
        let adapter =
            CefTorProxyAdapter::from_wired_local_readiness().expect("adapter should build");
        let report = adapter.format_local_demo_report();

        assert!(adapter
            .build_settings()
            .does_not_claim_guaranteed_anonymity());
        assert!(report.contains("does not guarantee anonymity"));
        assert!(!report.to_ascii_lowercase().contains("untraceable"));
        assert!(!report.to_ascii_lowercase().contains("guaranteed anonymous"));
    }

    #[test]
    fn proxy_summary_json_fields_are_stable() {
        let summary =
            CefTorProxyAdapter::default_placeholder_summary().expect("summary should build");
        let json = serde_json::to_string(&summary).expect("json should serialize");
        let parsed: CefTorProxySummary =
            serde_json::from_str(&json).expect("json should deserialize");

        assert_eq!(parsed, summary);
        assert!(json.contains("\"proxy_mode\""));
        assert!(json.contains("\"clearnet_fallback_allowed\""));
        assert!(json.contains("\"intended_proxy_server_flag\""));
    }
}
