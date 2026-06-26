use ltor_core::{
    DEFAULT_CEF_PROXY_APPLY_BLOCKED_UNTIL_TOR_READY, DEFAULT_CLEARNET_FALLBACK_ALLOWED,
    DEFAULT_EXTERNAL_NAVIGATION_BLOCKED_UNTIL_TOR_READY, DEFAULT_NETWORK_VALIDATION_PERFORMED,
    DEFAULT_PROXY_BYPASS_ALLOWED, DEFAULT_TOR_READINESS_CURRENT_STATE,
    DEFAULT_TOR_READINESS_GATE_ENABLED, DEFAULT_TOR_READINESS_MANUAL_VALIDATION_REQUIRED,
    DEFAULT_TOR_READINESS_REQUIRED_FOR_CEF_PROXY,
    DEFAULT_TOR_READINESS_REQUIRED_FOR_EXTERNAL_BROWSING,
};

use crate::{detect_passive_tor_configuration, resolve_passive_bootstrap_readiness};

/// CI-safe Tor-readiness gated runtime diagnostics (no Tor spawn, no network).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorReadinessGatedRuntimeDiagnostics {
    pub tor_readiness_gate_enabled: bool,
    pub tor_readiness_required_for_cef_proxy: bool,
    pub tor_readiness_required_for_external_browsing: bool,
    pub tor_readiness_current_state: &'static str,
    pub cef_proxy_apply_blocked_until_tor_ready: bool,
    pub external_navigation_blocked_until_tor_ready: bool,
    pub direct_clearnet_fallback_allowed: bool,
    pub proxy_bypass_allowed: bool,
    pub network_validation_performed: bool,
    pub manual_validation_required: bool,
}

impl TorReadinessGatedRuntimeDiagnostics {
    pub fn scaffold_defaults() -> Self {
        plan_tor_readiness_gated_runtime()
    }

    pub fn keeps_cef_proxy_apply_blocked(&self) -> bool {
        self.tor_readiness_gate_enabled
            && self.cef_proxy_apply_blocked_until_tor_ready
            && self.tor_readiness_required_for_cef_proxy
    }

    pub fn keeps_external_browsing_blocked(&self) -> bool {
        self.tor_readiness_gate_enabled
            && self.external_navigation_blocked_until_tor_ready
            && self.tor_readiness_required_for_external_browsing
    }

    pub fn does_not_launch_or_connect(&self) -> bool {
        !self.network_validation_performed
    }
}

/// Plans Tor-readiness gated runtime behavior without applying proxy flags or unlocking browsing.
pub fn plan_tor_readiness_gated_runtime() -> TorReadinessGatedRuntimeDiagnostics {
    let _detection = detect_passive_tor_configuration();
    let _bootstrap = resolve_passive_bootstrap_readiness(&_detection);

    TorReadinessGatedRuntimeDiagnostics {
        tor_readiness_gate_enabled: DEFAULT_TOR_READINESS_GATE_ENABLED,
        tor_readiness_required_for_cef_proxy: DEFAULT_TOR_READINESS_REQUIRED_FOR_CEF_PROXY,
        tor_readiness_required_for_external_browsing:
            DEFAULT_TOR_READINESS_REQUIRED_FOR_EXTERNAL_BROWSING,
        tor_readiness_current_state: DEFAULT_TOR_READINESS_CURRENT_STATE,
        cef_proxy_apply_blocked_until_tor_ready: DEFAULT_CEF_PROXY_APPLY_BLOCKED_UNTIL_TOR_READY,
        external_navigation_blocked_until_tor_ready:
            DEFAULT_EXTERNAL_NAVIGATION_BLOCKED_UNTIL_TOR_READY,
        direct_clearnet_fallback_allowed: DEFAULT_CLEARNET_FALLBACK_ALLOWED,
        proxy_bypass_allowed: DEFAULT_PROXY_BYPASS_ALLOWED,
        network_validation_performed: DEFAULT_NETWORK_VALIDATION_PERFORMED,
        manual_validation_required: DEFAULT_TOR_READINESS_MANUAL_VALIDATION_REQUIRED,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scaffold_defaults_block_proxy_apply_and_external_browsing() {
        let gate = TorReadinessGatedRuntimeDiagnostics::scaffold_defaults();
        assert!(gate.keeps_cef_proxy_apply_blocked());
        assert!(gate.keeps_external_browsing_blocked());
        assert!(gate.does_not_launch_or_connect());
        assert_eq!(gate.tor_readiness_current_state, "not_ready");
        assert!(!gate.direct_clearnet_fallback_allowed);
        assert!(!gate.proxy_bypass_allowed);
        assert!(!gate.network_validation_performed);
        assert!(gate.manual_validation_required);
    }
}
