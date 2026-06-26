//! CEF proxy-apply readiness guard (diagnostics/check-only).
//!
//! Models guarded CEF proxy apply after Tor readiness without live proxy application,
//! Tor spawn, network validation, or external browsing unlock.

use ltor_core::{
    DEFAULT_CEF_PROXY_APPLY_BLOCKED_UNTIL_TOR_READY, DEFAULT_CEF_PROXY_APPLY_CURRENT_STATE,
    DEFAULT_CEF_PROXY_APPLY_DIRECT_CLEARNET_FALLBACK_ALLOWED,
    DEFAULT_CEF_PROXY_APPLY_GUARD_CHECK_COMMAND, DEFAULT_CEF_PROXY_APPLY_GUARD_ENABLED,
    DEFAULT_CEF_PROXY_APPLY_LIVE_ENABLED_BY_DEFAULT,
    DEFAULT_CEF_PROXY_APPLY_MANUAL_VALIDATION_REQUIRED,
    DEFAULT_CEF_PROXY_APPLY_NETWORK_VALIDATION_PERFORMED, DEFAULT_CEF_PROXY_APPLY_PERFORMED,
    DEFAULT_CEF_PROXY_APPLY_PROXY_BYPASS_ALLOWED, DEFAULT_CEF_PROXY_APPLY_READY_LABEL_ONLY,
    DEFAULT_CEF_PROXY_APPLY_REQUESTED, DEFAULT_CEF_PROXY_APPLY_REQUIRES_TOR_READINESS,
    DEFAULT_CEF_PROXY_APPLY_UNLOCKS_EXTERNAL_BROWSING, DEFAULT_TOR_READINESS_CURRENT_STATE,
};

use crate::{plan_tor_readiness_gated_runtime, plan_tor_runtime_readiness_status};

/// CEF proxy-apply guard lifecycle state (planning only; no live apply).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CefProxyApplyReadinessGuardState {
    NotRequested,
    Planned,
    BlockedUntilTorReady,
    ReadyLabelOnly,
    ManualValidationRequired,
    Unknown,
}

impl CefProxyApplyReadinessGuardState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::NotRequested => "not_requested",
            Self::Planned => "planned",
            Self::BlockedUntilTorReady => "blocked_until_tor_ready",
            Self::ReadyLabelOnly => "ready_label_only",
            Self::ManualValidationRequired => "manual_validation_required",
            Self::Unknown => "unknown",
        }
    }
}

/// CEF proxy-apply guard decision for placeholder evaluation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CefProxyApplyReadinessGuardDecision {
    Deny,
    Block,
    AllowOnlyWhenTorReady,
    AllowPrivateAlphaManualOverride,
}

impl CefProxyApplyReadinessGuardDecision {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Deny => "deny",
            Self::Block => "block",
            Self::AllowOnlyWhenTorReady => "allow_only_when_tor_ready",
            Self::AllowPrivateAlphaManualOverride => "allow_private_alpha_manual_override",
        }
    }
}

/// Result from placeholder CEF proxy-apply guard evaluation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CefProxyApplyReadinessGuardPlaceholderResult {
    pub state: CefProxyApplyReadinessGuardState,
    pub decision: CefProxyApplyReadinessGuardDecision,
    pub reason_code: &'static str,
    pub user_safe_message: &'static str,
    pub placeholder_only: bool,
    pub live_apply_allowed: bool,
    pub external_browsing_unlocked: bool,
    pub clearnet_fallback_allowed: bool,
    pub bypass_allowed: bool,
    pub network_validation_performed: bool,
}

/// CI-safe CEF proxy-apply readiness guard diagnostics (no live apply, no network).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CefProxyApplyReadinessGuardDiagnostics {
    pub cef_proxy_apply_guard_enabled: bool,
    pub cef_proxy_apply_requested: bool,
    pub cef_proxy_apply_live_enabled_by_default: bool,
    pub cef_proxy_apply_requires_tor_readiness: bool,
    pub cef_proxy_apply_current_state: &'static str,
    pub cef_proxy_apply_blocked_until_tor_ready: bool,
    pub cef_proxy_apply_ready_label_only: bool,
    pub cef_proxy_apply_performed: bool,
    pub cef_proxy_apply_network_validation_performed: bool,
    pub cef_proxy_apply_unlocks_external_browsing: bool,
    pub cef_proxy_apply_direct_clearnet_fallback_allowed: bool,
    pub cef_proxy_apply_proxy_bypass_allowed: bool,
    pub cef_proxy_apply_manual_validation_required: bool,
    pub tor_readiness_planned_state: &'static str,
    pub tor_readiness_gate_enabled: bool,
    pub cef_proxy_apply_guard_check_command: &'static str,
}

impl CefProxyApplyReadinessGuardDiagnostics {
    pub fn scaffold_defaults() -> Self {
        plan_cef_proxy_apply_readiness_guard()
    }

    pub fn is_guarded_and_inert_by_default(&self) -> bool {
        self.cef_proxy_apply_guard_enabled
            && !self.cef_proxy_apply_live_enabled_by_default
            && self.cef_proxy_apply_requires_tor_readiness
            && self.cef_proxy_apply_blocked_until_tor_ready
            && !self.cef_proxy_apply_ready_label_only
            && !self.cef_proxy_apply_performed
            && !self.cef_proxy_apply_network_validation_performed
            && !self.cef_proxy_apply_unlocks_external_browsing
            && !self.cef_proxy_apply_direct_clearnet_fallback_allowed
            && !self.cef_proxy_apply_proxy_bypass_allowed
            && self.cef_proxy_apply_manual_validation_required
    }

    pub fn keeps_proxy_apply_blocked_until_tor_ready(&self) -> bool {
        self.cef_proxy_apply_blocked_until_tor_ready
            && self.tor_readiness_planned_state == "not_ready"
            && self.tor_readiness_gate_enabled
    }
}

pub struct CefProxyApplyReadinessGuardScaffold;

impl CefProxyApplyReadinessGuardScaffold {
    pub fn evaluate_cef_proxy_apply_guard_placeholder(
    ) -> CefProxyApplyReadinessGuardPlaceholderResult {
        blocked_result(
            CefProxyApplyReadinessGuardState::BlockedUntilTorReady,
            "cef_proxy_apply_guard_blocked_by_default",
            "CEF proxy-apply readiness guard is scaffold-only; live apply blocked by default.",
        )
    }

    pub fn evaluate_cef_proxy_apply_request_placeholder(
    ) -> CefProxyApplyReadinessGuardPlaceholderResult {
        blocked_result(
            CefProxyApplyReadinessGuardState::Planned,
            "cef_proxy_apply_request_planned_only",
            "CEF proxy apply is planned only; live proxy flags are not applied.",
        )
    }

    pub fn evaluate_cef_proxy_apply_tor_readiness_placeholder(
    ) -> CefProxyApplyReadinessGuardPlaceholderResult {
        blocked_result(
            CefProxyApplyReadinessGuardState::BlockedUntilTorReady,
            "cef_proxy_apply_requires_tor_readiness",
            "CEF proxy apply requires Tor readiness; Tor is not ready by default.",
        )
    }

    pub fn evaluate_cef_proxy_apply_external_unlock_placeholder(
    ) -> CefProxyApplyReadinessGuardPlaceholderResult {
        blocked_result(
            CefProxyApplyReadinessGuardState::BlockedUntilTorReady,
            "cef_proxy_apply_external_browsing_locked",
            "CEF proxy apply does not unlock external browsing in this scaffold.",
        )
    }

    pub fn evaluate_cef_proxy_apply_network_validation_placeholder(
    ) -> CefProxyApplyReadinessGuardPlaceholderResult {
        blocked_result(
            CefProxyApplyReadinessGuardState::ManualValidationRequired,
            "cef_proxy_apply_network_validation_deferred",
            "No DNS/network/leak validation is performed by the proxy-apply guard.",
        )
    }
}

fn blocked_result(
    state: CefProxyApplyReadinessGuardState,
    reason_code: &'static str,
    user_safe_message: &'static str,
) -> CefProxyApplyReadinessGuardPlaceholderResult {
    CefProxyApplyReadinessGuardPlaceholderResult {
        state,
        decision: CefProxyApplyReadinessGuardDecision::Block,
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

/// Plans CEF proxy-apply readiness guard labels without live proxy application.
pub fn plan_cef_proxy_apply_readiness_guard() -> CefProxyApplyReadinessGuardDiagnostics {
    let gate = plan_tor_readiness_gated_runtime();
    let _status = plan_tor_runtime_readiness_status();

    CefProxyApplyReadinessGuardDiagnostics {
        cef_proxy_apply_guard_enabled: DEFAULT_CEF_PROXY_APPLY_GUARD_ENABLED,
        cef_proxy_apply_requested: DEFAULT_CEF_PROXY_APPLY_REQUESTED,
        cef_proxy_apply_live_enabled_by_default: DEFAULT_CEF_PROXY_APPLY_LIVE_ENABLED_BY_DEFAULT,
        cef_proxy_apply_requires_tor_readiness: DEFAULT_CEF_PROXY_APPLY_REQUIRES_TOR_READINESS,
        cef_proxy_apply_current_state: DEFAULT_CEF_PROXY_APPLY_CURRENT_STATE,
        cef_proxy_apply_blocked_until_tor_ready: DEFAULT_CEF_PROXY_APPLY_BLOCKED_UNTIL_TOR_READY,
        cef_proxy_apply_ready_label_only: DEFAULT_CEF_PROXY_APPLY_READY_LABEL_ONLY,
        cef_proxy_apply_performed: DEFAULT_CEF_PROXY_APPLY_PERFORMED,
        cef_proxy_apply_network_validation_performed:
            DEFAULT_CEF_PROXY_APPLY_NETWORK_VALIDATION_PERFORMED,
        cef_proxy_apply_unlocks_external_browsing:
            DEFAULT_CEF_PROXY_APPLY_UNLOCKS_EXTERNAL_BROWSING,
        cef_proxy_apply_direct_clearnet_fallback_allowed:
            DEFAULT_CEF_PROXY_APPLY_DIRECT_CLEARNET_FALLBACK_ALLOWED,
        cef_proxy_apply_proxy_bypass_allowed: DEFAULT_CEF_PROXY_APPLY_PROXY_BYPASS_ALLOWED,
        cef_proxy_apply_manual_validation_required:
            DEFAULT_CEF_PROXY_APPLY_MANUAL_VALIDATION_REQUIRED,
        tor_readiness_planned_state: gate.tor_readiness_current_state,
        tor_readiness_gate_enabled: gate.tor_readiness_gate_enabled,
        cef_proxy_apply_guard_check_command: DEFAULT_CEF_PROXY_APPLY_GUARD_CHECK_COMMAND,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn proxy_apply_guard_remains_inert_by_default() {
        let guard = CefProxyApplyReadinessGuardDiagnostics::scaffold_defaults();
        assert!(guard.is_guarded_and_inert_by_default());
        assert!(guard.keeps_proxy_apply_blocked_until_tor_ready());
        assert!(!guard.cef_proxy_apply_live_enabled_by_default);
        assert!(!guard.cef_proxy_apply_performed);
        assert!(!guard.cef_proxy_apply_network_validation_performed);
        assert!(!guard.cef_proxy_apply_unlocks_external_browsing);
        assert!(!guard.cef_proxy_apply_direct_clearnet_fallback_allowed);
        assert!(!guard.cef_proxy_apply_proxy_bypass_allowed);
        assert_eq!(
            guard.tor_readiness_planned_state,
            DEFAULT_TOR_READINESS_CURRENT_STATE
        );
        assert_eq!(
            guard.cef_proxy_apply_guard_check_command,
            "cef-proxy-apply-readiness-guard-check"
        );
    }

    #[test]
    fn proxy_apply_guard_placeholder_evaluators_block_live_apply() {
        let guard =
            CefProxyApplyReadinessGuardScaffold::evaluate_cef_proxy_apply_guard_placeholder();
        assert!(!guard.live_apply_allowed);

        let readiness =
            CefProxyApplyReadinessGuardScaffold::evaluate_cef_proxy_apply_tor_readiness_placeholder(
            );
        assert!(!readiness.live_apply_allowed);

        let unlock =
            CefProxyApplyReadinessGuardScaffold::evaluate_cef_proxy_apply_external_unlock_placeholder(
            );
        assert!(!unlock.external_browsing_unlocked);

        let network =
            CefProxyApplyReadinessGuardScaffold::evaluate_cef_proxy_apply_network_validation_placeholder(
            );
        assert!(!network.network_validation_performed);
    }
}
