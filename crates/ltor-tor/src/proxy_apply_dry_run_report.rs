//! CEF proxy-apply dry-run report (diagnostics/check-only).
//!
//! Reports planned future CEF Tor proxy settings without live application,
//! Tor spawn, network validation, or external browsing unlock.

use ltor_core::{
    DEFAULT_CEF_PROXY_APPLY_CURRENT_STATE,
    DEFAULT_CEF_PROXY_APPLY_DIRECT_CLEARNET_FALLBACK_ALLOWED,
    DEFAULT_CEF_PROXY_APPLY_DNS_LEAK_WARNING_PRESENT,
    DEFAULT_CEF_PROXY_APPLY_DRY_RUN_CURRENT_STATE, DEFAULT_CEF_PROXY_APPLY_DRY_RUN_ONLY,
    DEFAULT_CEF_PROXY_APPLY_DRY_RUN_REPORT_CHECK_COMMAND,
    DEFAULT_CEF_PROXY_APPLY_DRY_RUN_REPORT_ENABLED,
    DEFAULT_CEF_PROXY_APPLY_FUTURE_BYPASS_LIST_EMPTY, DEFAULT_CEF_PROXY_APPLY_FUTURE_MODE,
    DEFAULT_CEF_PROXY_APPLY_FUTURE_SCHEME, DEFAULT_CEF_PROXY_APPLY_FUTURE_SOCKS_HOST,
    DEFAULT_CEF_PROXY_APPLY_FUTURE_SOCKS_PORT, DEFAULT_CEF_PROXY_APPLY_MANUAL_VALIDATION_REQUIRED,
    DEFAULT_CEF_PROXY_APPLY_NETWORK_VALIDATION_PERFORMED, DEFAULT_CEF_PROXY_APPLY_PERFORMED,
    DEFAULT_CEF_PROXY_APPLY_PLANNED, DEFAULT_CEF_PROXY_APPLY_REQUIRES_TOR_READINESS,
    DEFAULT_CEF_PROXY_APPLY_UNLOCKS_EXTERNAL_BROWSING, DEFAULT_TOR_READINESS_CURRENT_STATE,
    DEFAULT_TOR_SOCKS_PORT,
};

use crate::{plan_cef_tor_proxy_settings, plan_tor_readiness_gated_runtime, SocksProxyConfig};

/// CEF proxy-apply dry-run report lifecycle state (report only; no live apply).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CefProxyApplyDryRunReportState {
    NotRequested,
    DryRunOnly,
    BlockedUntilTorReady,
    ReadyLabelOnly,
    ManualValidationRequired,
    Unknown,
}

impl CefProxyApplyDryRunReportState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::NotRequested => "not_requested",
            Self::DryRunOnly => "dry_run_only",
            Self::BlockedUntilTorReady => "blocked_until_tor_ready",
            Self::ReadyLabelOnly => "ready_label_only",
            Self::ManualValidationRequired => "manual_validation_required",
            Self::Unknown => "unknown",
        }
    }
}

/// CEF proxy-apply dry-run report decision for placeholder evaluation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CefProxyApplyDryRunReportDecision {
    Deny,
    Block,
    ReportOnly,
    AllowApplyOnlyWhenTorReady,
    AllowPrivateAlphaManualOverride,
}

impl CefProxyApplyDryRunReportDecision {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Deny => "deny",
            Self::Block => "block",
            Self::ReportOnly => "report_only",
            Self::AllowApplyOnlyWhenTorReady => "allow_apply_only_when_tor_ready",
            Self::AllowPrivateAlphaManualOverride => "allow_private_alpha_manual_override",
        }
    }
}

/// Result from placeholder CEF proxy-apply dry-run report evaluation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CefProxyApplyDryRunReportPlaceholderResult {
    pub state: CefProxyApplyDryRunReportState,
    pub decision: CefProxyApplyDryRunReportDecision,
    pub reason_code: &'static str,
    pub user_safe_message: &'static str,
    pub placeholder_only: bool,
    pub live_apply_allowed: bool,
    pub external_browsing_unlocked: bool,
    pub clearnet_fallback_allowed: bool,
    pub bypass_allowed: bool,
    pub network_validation_performed: bool,
}

/// CI-safe CEF proxy-apply dry-run report diagnostics (no live apply, no network).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CefProxyApplyDryRunReportDiagnostics {
    pub cef_proxy_apply_dry_run_report_enabled: bool,
    pub cef_proxy_apply_dry_run_only: bool,
    pub cef_proxy_apply_planned: bool,
    pub cef_proxy_apply_performed: bool,
    pub cef_proxy_apply_requires_tor_readiness: bool,
    pub cef_proxy_apply_current_state: &'static str,
    pub cef_proxy_apply_future_mode: &'static str,
    pub cef_proxy_apply_future_socks_host: &'static str,
    pub cef_proxy_apply_future_socks_port_label: String,
    pub cef_proxy_apply_future_scheme: &'static str,
    pub cef_proxy_apply_future_bypass_list_empty: bool,
    pub cef_proxy_apply_direct_clearnet_fallback_allowed: bool,
    pub cef_proxy_apply_unlocks_external_browsing: bool,
    pub cef_proxy_apply_network_validation_performed: bool,
    pub cef_proxy_apply_dns_leak_warning_present: bool,
    pub cef_proxy_apply_manual_validation_required: bool,
    pub tor_readiness_planned_state: &'static str,
    pub intended_proxy_server_flag: String,
    pub intended_host_resolver_rules: &'static str,
    pub cef_proxy_apply_dry_run_report_check_command: &'static str,
}

impl CefProxyApplyDryRunReportDiagnostics {
    pub fn scaffold_defaults() -> Self {
        plan_cef_proxy_apply_dry_run_report()
    }

    pub fn is_dry_run_only_and_inert(&self) -> bool {
        self.cef_proxy_apply_dry_run_report_enabled
            && self.cef_proxy_apply_dry_run_only
            && self.cef_proxy_apply_planned
            && !self.cef_proxy_apply_performed
            && self.cef_proxy_apply_requires_tor_readiness
            && self.cef_proxy_apply_future_bypass_list_empty
            && !self.cef_proxy_apply_direct_clearnet_fallback_allowed
            && !self.cef_proxy_apply_unlocks_external_browsing
            && !self.cef_proxy_apply_network_validation_performed
            && self.cef_proxy_apply_dns_leak_warning_present
            && self.cef_proxy_apply_manual_validation_required
    }

    pub fn reports_planned_settings_without_apply(&self) -> bool {
        self.cef_proxy_apply_dry_run_only
            && !self.cef_proxy_apply_performed
            && self.tor_readiness_planned_state == "not_ready"
    }
}

pub struct CefProxyApplyDryRunReportScaffold;

impl CefProxyApplyDryRunReportScaffold {
    pub fn evaluate_cef_proxy_apply_dry_run_report_placeholder(
    ) -> CefProxyApplyDryRunReportPlaceholderResult {
        report_only_result(
            CefProxyApplyDryRunReportState::DryRunOnly,
            "cef_proxy_apply_dry_run_report_only",
            "CEF proxy-apply dry-run report is scaffold-only; live proxy settings are not applied.",
        )
    }

    pub fn evaluate_cef_proxy_apply_planned_settings_placeholder(
    ) -> CefProxyApplyDryRunReportPlaceholderResult {
        report_only_result(
            CefProxyApplyDryRunReportState::DryRunOnly,
            "cef_proxy_apply_planned_settings_reported",
            "Dry-run report shows planned future CEF Tor SOCKS proxy settings only.",
        )
    }

    pub fn evaluate_cef_proxy_apply_future_bypass_placeholder(
    ) -> CefProxyApplyDryRunReportPlaceholderResult {
        report_only_result(
            CefProxyApplyDryRunReportState::BlockedUntilTorReady,
            "cef_proxy_apply_future_bypass_denied",
            "Future proxy bypass list remains empty; no proxy bypass rules.",
        )
    }

    pub fn evaluate_cef_proxy_apply_future_external_unlock_placeholder(
    ) -> CefProxyApplyDryRunReportPlaceholderResult {
        report_only_result(
            CefProxyApplyDryRunReportState::BlockedUntilTorReady,
            "cef_proxy_apply_dry_run_external_browsing_locked",
            "Dry-run report does not unlock external browsing.",
        )
    }

    pub fn evaluate_cef_proxy_apply_future_network_validation_placeholder(
    ) -> CefProxyApplyDryRunReportPlaceholderResult {
        report_only_result(
            CefProxyApplyDryRunReportState::ManualValidationRequired,
            "cef_proxy_apply_dry_run_network_validation_deferred",
            "No DNS/network/leak validation is performed by the dry-run report.",
        )
    }
}

fn report_only_result(
    state: CefProxyApplyDryRunReportState,
    reason_code: &'static str,
    user_safe_message: &'static str,
) -> CefProxyApplyDryRunReportPlaceholderResult {
    CefProxyApplyDryRunReportPlaceholderResult {
        state,
        decision: CefProxyApplyDryRunReportDecision::ReportOnly,
        reason_code,
        user_safe_message,
        placeholder_only: true,
        live_apply_allowed: false,
        external_browsing_unlocked: false,
        clearnet_fallback_allowed: false,
        bypass_allowed: false,
        network_validation_performed: false,
    }
}

/// Plans CEF proxy-apply dry-run report labels without live proxy application.
pub fn plan_cef_proxy_apply_dry_run_report() -> CefProxyApplyDryRunReportDiagnostics {
    let gate = plan_tor_readiness_gated_runtime();
    let proxy = plan_cef_tor_proxy_settings(&SocksProxyConfig::default());

    CefProxyApplyDryRunReportDiagnostics {
        cef_proxy_apply_dry_run_report_enabled: DEFAULT_CEF_PROXY_APPLY_DRY_RUN_REPORT_ENABLED,
        cef_proxy_apply_dry_run_only: DEFAULT_CEF_PROXY_APPLY_DRY_RUN_ONLY,
        cef_proxy_apply_planned: DEFAULT_CEF_PROXY_APPLY_PLANNED,
        cef_proxy_apply_performed: DEFAULT_CEF_PROXY_APPLY_PERFORMED,
        cef_proxy_apply_requires_tor_readiness: DEFAULT_CEF_PROXY_APPLY_REQUIRES_TOR_READINESS,
        cef_proxy_apply_current_state: DEFAULT_CEF_PROXY_APPLY_DRY_RUN_CURRENT_STATE,
        cef_proxy_apply_future_mode: DEFAULT_CEF_PROXY_APPLY_FUTURE_MODE,
        cef_proxy_apply_future_socks_host: DEFAULT_CEF_PROXY_APPLY_FUTURE_SOCKS_HOST,
        cef_proxy_apply_future_socks_port_label: DEFAULT_CEF_PROXY_APPLY_FUTURE_SOCKS_PORT
            .to_string(),
        cef_proxy_apply_future_scheme: DEFAULT_CEF_PROXY_APPLY_FUTURE_SCHEME,
        cef_proxy_apply_future_bypass_list_empty: DEFAULT_CEF_PROXY_APPLY_FUTURE_BYPASS_LIST_EMPTY,
        cef_proxy_apply_direct_clearnet_fallback_allowed:
            DEFAULT_CEF_PROXY_APPLY_DIRECT_CLEARNET_FALLBACK_ALLOWED,
        cef_proxy_apply_unlocks_external_browsing:
            DEFAULT_CEF_PROXY_APPLY_UNLOCKS_EXTERNAL_BROWSING,
        cef_proxy_apply_network_validation_performed:
            DEFAULT_CEF_PROXY_APPLY_NETWORK_VALIDATION_PERFORMED,
        cef_proxy_apply_dns_leak_warning_present: DEFAULT_CEF_PROXY_APPLY_DNS_LEAK_WARNING_PRESENT,
        cef_proxy_apply_manual_validation_required:
            DEFAULT_CEF_PROXY_APPLY_MANUAL_VALIDATION_REQUIRED,
        tor_readiness_planned_state: gate.tor_readiness_current_state,
        intended_proxy_server_flag: proxy.intended_proxy_server_flag,
        intended_host_resolver_rules: proxy.intended_host_resolver_rules,
        cef_proxy_apply_dry_run_report_check_command:
            DEFAULT_CEF_PROXY_APPLY_DRY_RUN_REPORT_CHECK_COMMAND,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dry_run_report_remains_inert_by_default() {
        let report = CefProxyApplyDryRunReportDiagnostics::scaffold_defaults();
        assert!(report.is_dry_run_only_and_inert());
        assert!(report.reports_planned_settings_without_apply());
        assert!(!report.cef_proxy_apply_performed);
        assert!(report.cef_proxy_apply_dry_run_only);
        assert!(report.cef_proxy_apply_planned);
        assert!(report.cef_proxy_apply_requires_tor_readiness);
        assert!(report.cef_proxy_apply_future_bypass_list_empty);
        assert!(!report.cef_proxy_apply_direct_clearnet_fallback_allowed);
        assert!(!report.cef_proxy_apply_unlocks_external_browsing);
        assert!(!report.cef_proxy_apply_network_validation_performed);
        assert!(report.cef_proxy_apply_dns_leak_warning_present);
        assert_eq!(
            report.tor_readiness_planned_state,
            DEFAULT_TOR_READINESS_CURRENT_STATE
        );
        assert_eq!(
            report.cef_proxy_apply_dry_run_report_check_command,
            "cef-proxy-apply-dry-run-report-check"
        );
        assert!(report.intended_proxy_server_flag.contains("socks5://"));
    }

    #[test]
    fn dry_run_report_placeholder_evaluators_are_report_only() {
        let report =
            CefProxyApplyDryRunReportScaffold::evaluate_cef_proxy_apply_dry_run_report_placeholder(
            );
        assert!(!report.live_apply_allowed);
        assert_eq!(
            report.decision,
            CefProxyApplyDryRunReportDecision::ReportOnly
        );

        let settings =
            CefProxyApplyDryRunReportScaffold::evaluate_cef_proxy_apply_planned_settings_placeholder();
        assert!(!settings.live_apply_allowed);

        let bypass =
            CefProxyApplyDryRunReportScaffold::evaluate_cef_proxy_apply_future_bypass_placeholder();
        assert!(!bypass.bypass_allowed);

        let unlock =
            CefProxyApplyDryRunReportScaffold::evaluate_cef_proxy_apply_future_external_unlock_placeholder(
            );
        assert!(!unlock.external_browsing_unlocked);

        let network =
            CefProxyApplyDryRunReportScaffold::evaluate_cef_proxy_apply_future_network_validation_placeholder(
            );
        assert!(!network.network_validation_performed);
    }
}
