//! CEF proxy-apply opt-in/manual path (diagnostics/check-only).
//!
//! Models future guarded CEF proxy apply after explicit private-alpha opt-in and Tor
//! readiness without live proxy application, Tor spawn, network validation, or external
//! browsing unlock.

use ltor_core::{
    DEFAULT_CEF_PROXY_APPLY_DIRECT_CLEARNET_FALLBACK_ALLOWED,
    DEFAULT_CEF_PROXY_APPLY_DNS_LEAK_WARNING_PRESENT,
    DEFAULT_CEF_PROXY_APPLY_LIVE_MUTATION_API_CALLED,
    DEFAULT_CEF_PROXY_APPLY_MANUAL_VALIDATION_REQUIRED,
    DEFAULT_CEF_PROXY_APPLY_NETWORK_VALIDATION_PERFORMED,
    DEFAULT_CEF_PROXY_APPLY_OPT_IN_MANUAL_PATH_CHECK_COMMAND,
    DEFAULT_CEF_PROXY_APPLY_OPT_IN_MANUAL_PATH_CURRENT_STATE,
    DEFAULT_CEF_PROXY_APPLY_OPT_IN_MANUAL_PATH_ENABLED,
    DEFAULT_CEF_PROXY_APPLY_OPT_IN_MANUAL_PATH_ENABLED_BY_DEFAULT,
    DEFAULT_CEF_PROXY_APPLY_OPT_IN_REQUIRED, DEFAULT_CEF_PROXY_APPLY_PERFORMED,
    DEFAULT_CEF_PROXY_APPLY_PROXY_BYPASS_ALLOWED, DEFAULT_CEF_PROXY_APPLY_REQUIRES_DRY_RUN_REPORT,
    DEFAULT_CEF_PROXY_APPLY_REQUIRES_TOR_READINESS,
    DEFAULT_CEF_PROXY_APPLY_UNLOCKS_EXTERNAL_BROWSING, DEFAULT_TOR_READINESS_CURRENT_STATE,
};

use crate::{plan_cef_proxy_apply_dry_run_report, plan_tor_readiness_gated_runtime};

/// CEF proxy-apply opt-in/manual path lifecycle state (planning only; no live apply).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CefProxyApplyOptInManualPathState {
    Disabled,
    NotRequested,
    ExplicitOptInRequired,
    BlockedUntilTorReady,
    DryRunRequired,
    ManualValidationRequired,
    Unknown,
}

impl CefProxyApplyOptInManualPathState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Disabled => "disabled",
            Self::NotRequested => "not_requested",
            Self::ExplicitOptInRequired => "explicit_opt_in_required",
            Self::BlockedUntilTorReady => "blocked_until_tor_ready",
            Self::DryRunRequired => "dry_run_required",
            Self::ManualValidationRequired => "manual_validation_required",
            Self::Unknown => "unknown",
        }
    }
}

/// CEF proxy-apply opt-in/manual path decision for placeholder evaluation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CefProxyApplyOptInManualPathDecision {
    Deny,
    Block,
    RequireExplicitPrivateAlphaOptIn,
    AllowOnlyWhenOptedInAndTorReady,
    AllowPrivateAlphaManualOverride,
}

impl CefProxyApplyOptInManualPathDecision {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Deny => "deny",
            Self::Block => "block",
            Self::RequireExplicitPrivateAlphaOptIn => "require_explicit_private_alpha_opt_in",
            Self::AllowOnlyWhenOptedInAndTorReady => "allow_only_when_opted_in_and_tor_ready",
            Self::AllowPrivateAlphaManualOverride => "allow_private_alpha_manual_override",
        }
    }
}

/// Result from placeholder CEF proxy-apply opt-in/manual path evaluation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CefProxyApplyOptInManualPathPlaceholderResult {
    pub state: CefProxyApplyOptInManualPathState,
    pub decision: CefProxyApplyOptInManualPathDecision,
    pub reason_code: &'static str,
    pub user_safe_message: &'static str,
    pub placeholder_only: bool,
    pub live_apply_allowed: bool,
    pub live_mutation_api_called: bool,
    pub external_browsing_unlocked: bool,
    pub clearnet_fallback_allowed: bool,
    pub bypass_allowed: bool,
    pub network_validation_performed: bool,
}

/// CI-safe CEF proxy-apply opt-in/manual path diagnostics (no live apply, no network).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CefProxyApplyOptInManualPathDiagnostics {
    pub cef_proxy_apply_opt_in_manual_path_enabled: bool,
    pub cef_proxy_apply_opt_in_manual_path_enabled_by_default: bool,
    pub cef_proxy_apply_opt_in_required: bool,
    pub cef_proxy_apply_manual_validation_required: bool,
    pub cef_proxy_apply_requires_tor_readiness: bool,
    pub cef_proxy_apply_requires_dry_run_report: bool,
    pub cef_proxy_apply_current_state: &'static str,
    pub cef_proxy_apply_performed: bool,
    pub cef_proxy_apply_live_mutation_api_called: bool,
    pub cef_proxy_apply_unlocks_external_browsing: bool,
    pub cef_proxy_apply_direct_clearnet_fallback_allowed: bool,
    pub cef_proxy_apply_proxy_bypass_allowed: bool,
    pub cef_proxy_apply_network_validation_performed: bool,
    pub cef_proxy_apply_dns_leak_warning_present: bool,
    pub tor_readiness_planned_state: &'static str,
    pub dry_run_report_required_state: &'static str,
    pub cef_proxy_apply_opt_in_manual_path_check_command: &'static str,
}

impl CefProxyApplyOptInManualPathDiagnostics {
    pub fn scaffold_defaults() -> Self {
        plan_cef_proxy_apply_opt_in_manual_path()
    }

    pub fn is_disabled_and_inert_by_default(&self) -> bool {
        self.cef_proxy_apply_opt_in_manual_path_enabled
            && !self.cef_proxy_apply_opt_in_manual_path_enabled_by_default
            && self.cef_proxy_apply_opt_in_required
            && self.cef_proxy_apply_requires_tor_readiness
            && self.cef_proxy_apply_requires_dry_run_report
            && !self.cef_proxy_apply_performed
            && !self.cef_proxy_apply_live_mutation_api_called
            && !self.cef_proxy_apply_unlocks_external_browsing
            && !self.cef_proxy_apply_direct_clearnet_fallback_allowed
            && !self.cef_proxy_apply_proxy_bypass_allowed
            && !self.cef_proxy_apply_network_validation_performed
            && self.cef_proxy_apply_dns_leak_warning_present
            && self.cef_proxy_apply_manual_validation_required
    }

    pub fn requires_explicit_opt_in_and_tor_readiness(&self) -> bool {
        self.cef_proxy_apply_opt_in_required
            && self.cef_proxy_apply_requires_tor_readiness
            && self.tor_readiness_planned_state == DEFAULT_TOR_READINESS_CURRENT_STATE
    }
}

pub struct CefProxyApplyOptInManualPathScaffold;

impl CefProxyApplyOptInManualPathScaffold {
    pub fn evaluate_cef_proxy_apply_opt_in_manual_path_placeholder(
    ) -> CefProxyApplyOptInManualPathPlaceholderResult {
        blocked_result(
            CefProxyApplyOptInManualPathState::ExplicitOptInRequired,
            CefProxyApplyOptInManualPathDecision::RequireExplicitPrivateAlphaOptIn,
            "cef_proxy_apply_opt_in_manual_path_disabled_by_default",
            "CEF proxy-apply opt-in/manual path is scaffold-only and disabled by default.",
        )
    }

    pub fn evaluate_cef_proxy_apply_manual_opt_in_placeholder(
    ) -> CefProxyApplyOptInManualPathPlaceholderResult {
        blocked_result(
            CefProxyApplyOptInManualPathState::ExplicitOptInRequired,
            CefProxyApplyOptInManualPathDecision::RequireExplicitPrivateAlphaOptIn,
            "cef_proxy_apply_manual_opt_in_required",
            "Explicit private-alpha opt-in is required before future CEF proxy apply.",
        )
    }

    pub fn evaluate_cef_proxy_apply_manual_tor_readiness_placeholder(
    ) -> CefProxyApplyOptInManualPathPlaceholderResult {
        blocked_result(
            CefProxyApplyOptInManualPathState::BlockedUntilTorReady,
            CefProxyApplyOptInManualPathDecision::Block,
            "cef_proxy_apply_manual_tor_readiness_required",
            "Tor readiness is required before future CEF proxy apply.",
        )
    }

    pub fn evaluate_cef_proxy_apply_manual_dry_run_required_placeholder(
    ) -> CefProxyApplyOptInManualPathPlaceholderResult {
        blocked_result(
            CefProxyApplyOptInManualPathState::DryRunRequired,
            CefProxyApplyOptInManualPathDecision::Block,
            "cef_proxy_apply_manual_dry_run_required",
            "Dry-run report must be reviewed before future CEF proxy apply.",
        )
    }

    pub fn evaluate_cef_proxy_apply_manual_live_mutation_placeholder(
    ) -> CefProxyApplyOptInManualPathPlaceholderResult {
        blocked_result(
            CefProxyApplyOptInManualPathState::ManualValidationRequired,
            CefProxyApplyOptInManualPathDecision::Deny,
            "cef_proxy_apply_manual_live_mutation_denied",
            "Live CEF proxy mutation APIs are not called by the opt-in/manual path scaffold.",
        )
    }
}

fn blocked_result(
    state: CefProxyApplyOptInManualPathState,
    decision: CefProxyApplyOptInManualPathDecision,
    reason_code: &'static str,
    user_safe_message: &'static str,
) -> CefProxyApplyOptInManualPathPlaceholderResult {
    CefProxyApplyOptInManualPathPlaceholderResult {
        state,
        decision,
        reason_code,
        user_safe_message,
        placeholder_only: true,
        live_apply_allowed: false,
        live_mutation_api_called: false,
        external_browsing_unlocked: false,
        clearnet_fallback_allowed: false,
        bypass_allowed: false,
        network_validation_performed: false,
    }
}

/// Plans CEF proxy-apply opt-in/manual path labels without live proxy application.
pub fn plan_cef_proxy_apply_opt_in_manual_path() -> CefProxyApplyOptInManualPathDiagnostics {
    let gate = plan_tor_readiness_gated_runtime();
    let dry_run = plan_cef_proxy_apply_dry_run_report();

    CefProxyApplyOptInManualPathDiagnostics {
        cef_proxy_apply_opt_in_manual_path_enabled:
            DEFAULT_CEF_PROXY_APPLY_OPT_IN_MANUAL_PATH_ENABLED,
        cef_proxy_apply_opt_in_manual_path_enabled_by_default:
            DEFAULT_CEF_PROXY_APPLY_OPT_IN_MANUAL_PATH_ENABLED_BY_DEFAULT,
        cef_proxy_apply_opt_in_required: DEFAULT_CEF_PROXY_APPLY_OPT_IN_REQUIRED,
        cef_proxy_apply_manual_validation_required:
            DEFAULT_CEF_PROXY_APPLY_MANUAL_VALIDATION_REQUIRED,
        cef_proxy_apply_requires_tor_readiness: DEFAULT_CEF_PROXY_APPLY_REQUIRES_TOR_READINESS,
        cef_proxy_apply_requires_dry_run_report: DEFAULT_CEF_PROXY_APPLY_REQUIRES_DRY_RUN_REPORT,
        cef_proxy_apply_current_state: DEFAULT_CEF_PROXY_APPLY_OPT_IN_MANUAL_PATH_CURRENT_STATE,
        cef_proxy_apply_performed: DEFAULT_CEF_PROXY_APPLY_PERFORMED,
        cef_proxy_apply_live_mutation_api_called: DEFAULT_CEF_PROXY_APPLY_LIVE_MUTATION_API_CALLED,
        cef_proxy_apply_unlocks_external_browsing:
            DEFAULT_CEF_PROXY_APPLY_UNLOCKS_EXTERNAL_BROWSING,
        cef_proxy_apply_direct_clearnet_fallback_allowed:
            DEFAULT_CEF_PROXY_APPLY_DIRECT_CLEARNET_FALLBACK_ALLOWED,
        cef_proxy_apply_proxy_bypass_allowed: DEFAULT_CEF_PROXY_APPLY_PROXY_BYPASS_ALLOWED,
        cef_proxy_apply_network_validation_performed:
            DEFAULT_CEF_PROXY_APPLY_NETWORK_VALIDATION_PERFORMED,
        cef_proxy_apply_dns_leak_warning_present: DEFAULT_CEF_PROXY_APPLY_DNS_LEAK_WARNING_PRESENT,
        tor_readiness_planned_state: gate.tor_readiness_current_state,
        dry_run_report_required_state: dry_run.cef_proxy_apply_current_state,
        cef_proxy_apply_opt_in_manual_path_check_command:
            DEFAULT_CEF_PROXY_APPLY_OPT_IN_MANUAL_PATH_CHECK_COMMAND,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opt_in_manual_path_remains_disabled_and_inert_by_default() {
        let path = CefProxyApplyOptInManualPathDiagnostics::scaffold_defaults();
        assert!(path.is_disabled_and_inert_by_default());
        assert!(path.requires_explicit_opt_in_and_tor_readiness());
        assert!(!path.cef_proxy_apply_opt_in_manual_path_enabled_by_default);
        assert!(path.cef_proxy_apply_opt_in_required);
        assert!(path.cef_proxy_apply_requires_dry_run_report);
        assert!(!path.cef_proxy_apply_performed);
        assert!(!path.cef_proxy_apply_live_mutation_api_called);
        assert!(!path.cef_proxy_apply_unlocks_external_browsing);
        assert!(!path.cef_proxy_apply_proxy_bypass_allowed);
        assert!(!path.cef_proxy_apply_network_validation_performed);
        assert!(path.cef_proxy_apply_dns_leak_warning_present);
        assert_eq!(
            path.tor_readiness_planned_state,
            DEFAULT_TOR_READINESS_CURRENT_STATE
        );
        assert_eq!(
            path.cef_proxy_apply_opt_in_manual_path_check_command,
            "cef-proxy-apply-opt-in-manual-path-check"
        );
        assert_eq!(
            path.cef_proxy_apply_current_state,
            "explicit_opt_in_required"
        );
    }

    #[test]
    fn opt_in_manual_path_placeholder_evaluators_block_live_apply() {
        let path =
            CefProxyApplyOptInManualPathScaffold::evaluate_cef_proxy_apply_opt_in_manual_path_placeholder(
            );
        assert!(!path.live_apply_allowed);
        assert!(!path.live_mutation_api_called);
        assert_eq!(
            path.decision,
            CefProxyApplyOptInManualPathDecision::RequireExplicitPrivateAlphaOptIn
        );

        let opt_in =
            CefProxyApplyOptInManualPathScaffold::evaluate_cef_proxy_apply_manual_opt_in_placeholder(
            );
        assert!(!opt_in.live_apply_allowed);

        let tor =
            CefProxyApplyOptInManualPathScaffold::evaluate_cef_proxy_apply_manual_tor_readiness_placeholder(
            );
        assert_eq!(
            tor.state,
            CefProxyApplyOptInManualPathState::BlockedUntilTorReady
        );

        let dry_run =
            CefProxyApplyOptInManualPathScaffold::evaluate_cef_proxy_apply_manual_dry_run_required_placeholder(
            );
        assert_eq!(
            dry_run.state,
            CefProxyApplyOptInManualPathState::DryRunRequired
        );

        let mutation =
            CefProxyApplyOptInManualPathScaffold::evaluate_cef_proxy_apply_manual_live_mutation_placeholder(
            );
        assert!(!mutation.live_mutation_api_called);
        assert_eq!(
            mutation.decision,
            CefProxyApplyOptInManualPathDecision::Deny
        );
    }
}
