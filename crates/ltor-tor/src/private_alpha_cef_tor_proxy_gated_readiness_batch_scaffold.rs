//! Private-alpha CEF Tor-proxy gated readiness batch — planning only, no CEF launch/apply.
//!
//! Prepares Lethe Browser to apply a local Tor SOCKS proxy configuration
//! (`127.0.0.1:9050`) to CEF/Chromium later after explicit gates.
//! Does **not** launch CEF, **not** apply live proxy settings, **not** unlock browsing,
//! **not** add clearnet fallback or proxy bypass, **not** query control port.

use ltor_core::{
    DEFAULT_CEF_PROXY_APPLY_PERFORMED, DEFAULT_CLEARNET_FALLBACK_ALLOWED,
    DEFAULT_PROXY_BYPASS_ALLOWED, DEFAULT_TOR_CONTROL_PORT_QUERIED, DEFAULT_TOR_CONTROL_PORT_USED,
    DEFAULT_TOR_LAUNCH_UNLOCKS_EXTERNAL_BROWSING,
};

use crate::tor_runtime_tests_enabled;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorRuntimePrivateAlphaCefTorProxyGatedReadinessState {
    CefProxyGatedReadinessNotChecked,
    BootstrapPreconditionMissing,
    SocksPreconditionMissing,
    ProxyGateMissing,
    CefProxyGatedReadinessCheckDeferred,
    CefProxyApplyGatedBlocked,
    CefProxyApplyPlanned,
    LiveCefProxyNotApplied,
}

impl TorRuntimePrivateAlphaCefTorProxyGatedReadinessState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::CefProxyGatedReadinessNotChecked => "cef_proxy_gated_readiness_not_checked",
            Self::BootstrapPreconditionMissing => "bootstrap_precondition_missing",
            Self::SocksPreconditionMissing => "socks_precondition_missing",
            Self::ProxyGateMissing => "proxy_gate_missing",
            Self::CefProxyGatedReadinessCheckDeferred => "cef_proxy_gated_readiness_check_deferred",
            Self::CefProxyApplyGatedBlocked => "cef_proxy_apply_gated_blocked",
            Self::CefProxyApplyPlanned => "cef_proxy_apply_planned",
            Self::LiveCefProxyNotApplied => "live_cef_proxy_not_applied",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorRuntimePrivateAlphaCefTorProxyGatedReadinessDecision {
    BootstrapPreconditionRequired,
    SocksPreconditionRequired,
    ProxyGateRequired,
    CefProxyBlocked,
    CefProxyScaffoldOnly,
    LiveApplyDeferred,
}

impl TorRuntimePrivateAlphaCefTorProxyGatedReadinessDecision {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::BootstrapPreconditionRequired => "bootstrap_precondition_required",
            Self::SocksPreconditionRequired => "socks_precondition_required",
            Self::ProxyGateRequired => "proxy_gate_required",
            Self::CefProxyBlocked => "cef_proxy_blocked",
            Self::CefProxyScaffoldOnly => "cef_proxy_scaffold_only",
            Self::LiveApplyDeferred => "live_apply_deferred",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrivateAlphaCefTorProxyGatedReadinessRequest {
    pub explicit_opt_in: bool,
    pub bootstrap_limited_observed: bool,
    pub socks_ready: bool,
    pub cef_proxy_apply_gate: bool,
    pub control_port_unset: bool,
    pub ci_unset: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorRuntimePrivateAlphaCefTorProxyGatedReadinessBatchResult {
    pub readiness_state: TorRuntimePrivateAlphaCefTorProxyGatedReadinessState,
    pub decision: TorRuntimePrivateAlphaCefTorProxyGatedReadinessDecision,
    pub reason_code: &'static str,
    pub user_safe_message: &'static str,
    pub cef_proxy_readiness_planned: bool,
    pub live_cef_proxy_applied: bool,
    pub cef_proxy_apply_performed: bool,
    pub cef_app_launched: bool,
    pub bootstrap_precondition_satisfied: bool,
    pub socks_precondition_satisfied: bool,
    pub proxy_gate_satisfied: bool,
    pub control_port_used: bool,
    pub socks_port_probed: bool,
    pub external_browsing_unlocked: bool,
    pub direct_clearnet_fallback_allowed: bool,
    pub proxy_bypass_allowed: bool,
    pub cef_proxy_mutation_api_called: bool,
    pub public_release_ready: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorRuntimePrivateAlphaCefTorProxyGatedReadinessBatchDiagnostics {
    pub tor_private_alpha_cef_tor_proxy_gated_readiness_enabled: bool,
    pub tor_private_alpha_cef_tor_proxy_gated_readiness_scaffold_only: bool,
    pub tor_private_alpha_cef_tor_proxy_gated_readiness_state: &'static str,
    pub tor_private_alpha_cef_tor_proxy_gated_readiness_decision: &'static str,
    pub tor_private_alpha_cef_tor_proxy_gated_readiness_bootstrap_precondition_required: bool,
    pub tor_private_alpha_cef_tor_proxy_gated_readiness_socks_precondition_required: bool,
    pub tor_private_alpha_cef_tor_proxy_gated_readiness_proxy_gate_required: bool,
    pub tor_private_alpha_cef_tor_proxy_gated_readiness_live_cef_proxy_applied: bool,
    pub tor_private_alpha_cef_tor_proxy_gated_readiness_check_command: &'static str,
    pub tor_private_alpha_cef_tor_proxy_gated_readiness_doc: &'static str,
    pub cef_proxy_apply_performed: bool,
    pub cef_proxy_mutation_api_called: bool,
    pub external_browsing_unlocked: bool,
    pub direct_clearnet_fallback_allowed: bool,
    pub proxy_bypass_allowed: bool,
    pub tor_control_port_used: bool,
    pub tor_socks_port_probed: bool,
    pub public_release_ready: bool,
}

impl TorRuntimePrivateAlphaCefTorProxyGatedReadinessBatchDiagnostics {
    pub fn scaffold_defaults() -> Self {
        plan_tor_runtime_private_alpha_cef_tor_proxy_gated_readiness_batch()
    }

    pub fn is_cef_proxy_gated_readiness_inert_by_default(&self) -> bool {
        self.tor_private_alpha_cef_tor_proxy_gated_readiness_enabled
            && self.tor_private_alpha_cef_tor_proxy_gated_readiness_scaffold_only
            && !self.tor_private_alpha_cef_tor_proxy_gated_readiness_live_cef_proxy_applied
            && self.tor_private_alpha_cef_tor_proxy_gated_readiness_bootstrap_precondition_required
            && self.tor_private_alpha_cef_tor_proxy_gated_readiness_socks_precondition_required
            && self.tor_private_alpha_cef_tor_proxy_gated_readiness_proxy_gate_required
            && !self.cef_proxy_apply_performed
            && !self.cef_proxy_mutation_api_called
            && !self.external_browsing_unlocked
            && !self.direct_clearnet_fallback_allowed
            && !self.proxy_bypass_allowed
            && !self.tor_control_port_used
            && !self.tor_socks_port_probed
            && !self.public_release_ready
    }

    pub fn does_not_apply_cef_proxy(&self) -> bool {
        !self.tor_private_alpha_cef_tor_proxy_gated_readiness_live_cef_proxy_applied
            && !self.cef_proxy_apply_performed
            && !self.cef_proxy_mutation_api_called
            && !self.external_browsing_unlocked
    }
}

fn blocked_result(
    state: TorRuntimePrivateAlphaCefTorProxyGatedReadinessState,
    decision: TorRuntimePrivateAlphaCefTorProxyGatedReadinessDecision,
    reason_code: &'static str,
    message: &'static str,
    planned: bool,
    bootstrap_ok: bool,
    socks_ok: bool,
    proxy_ok: bool,
) -> TorRuntimePrivateAlphaCefTorProxyGatedReadinessBatchResult {
    TorRuntimePrivateAlphaCefTorProxyGatedReadinessBatchResult {
        readiness_state: state,
        decision,
        reason_code,
        user_safe_message: message,
        cef_proxy_readiness_planned: planned,
        live_cef_proxy_applied: false,
        cef_proxy_apply_performed: DEFAULT_CEF_PROXY_APPLY_PERFORMED,
        cef_app_launched: false,
        bootstrap_precondition_satisfied: bootstrap_ok,
        socks_precondition_satisfied: socks_ok,
        proxy_gate_satisfied: proxy_ok,
        control_port_used: DEFAULT_TOR_CONTROL_PORT_USED,
        socks_port_probed: false,
        external_browsing_unlocked: DEFAULT_TOR_LAUNCH_UNLOCKS_EXTERNAL_BROWSING,
        direct_clearnet_fallback_allowed: DEFAULT_CLEARNET_FALLBACK_ALLOWED,
        proxy_bypass_allowed: DEFAULT_PROXY_BYPASS_ALLOWED,
        cef_proxy_mutation_api_called: false,
        public_release_ready: false,
    }
}

pub fn evaluate_private_alpha_cef_tor_proxy_gated_readiness(
    request: &PrivateAlphaCefTorProxyGatedReadinessRequest,
) -> TorRuntimePrivateAlphaCefTorProxyGatedReadinessBatchResult {
    if !request.explicit_opt_in || !tor_runtime_tests_enabled() {
        return blocked_result(
            TorRuntimePrivateAlphaCefTorProxyGatedReadinessState::CefProxyApplyGatedBlocked,
            TorRuntimePrivateAlphaCefTorProxyGatedReadinessDecision::CefProxyBlocked,
            "explicit_opt_in_required",
            "CEF proxy gated readiness requires LTOR_RUN_TOR_RUNTIME_TESTS=1 and explicit opt-in.",
            false,
            false,
            false,
            false,
        );
    }
    if !request.bootstrap_limited_observed {
        return blocked_result(
            TorRuntimePrivateAlphaCefTorProxyGatedReadinessState::BootstrapPreconditionMissing,
            TorRuntimePrivateAlphaCefTorProxyGatedReadinessDecision::BootstrapPreconditionRequired,
            "bootstrap_precondition_missing",
            "CEF proxy readiness is only allowed after pass_limited_bootstrap_observed.",
            false,
            false,
            false,
            false,
        );
    }
    if !request.socks_ready {
        return blocked_result(
            TorRuntimePrivateAlphaCefTorProxyGatedReadinessState::SocksPreconditionMissing,
            TorRuntimePrivateAlphaCefTorProxyGatedReadinessDecision::SocksPreconditionRequired,
            "socks_precondition_missing",
            "CEF proxy readiness is only allowed after pass_socks_ready.",
            false,
            true,
            false,
            false,
        );
    }
    if !request.cef_proxy_apply_gate {
        return blocked_result(
            TorRuntimePrivateAlphaCefTorProxyGatedReadinessState::ProxyGateMissing,
            TorRuntimePrivateAlphaCefTorProxyGatedReadinessDecision::ProxyGateRequired,
            "proxy_gate_required",
            "CEF proxy readiness requires LTOR_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS=1.",
            false,
            true,
            true,
            false,
        );
    }
    if !request.control_port_unset {
        return blocked_result(
            TorRuntimePrivateAlphaCefTorProxyGatedReadinessState::CefProxyApplyGatedBlocked,
            TorRuntimePrivateAlphaCefTorProxyGatedReadinessDecision::CefProxyBlocked,
            "control_port_must_remain_unset",
            "LTOR_TOR_CONTROL_PORT must remain unset for CEF proxy readiness.",
            false,
            true,
            true,
            true,
        );
    }
    if !request.ci_unset {
        return blocked_result(
            TorRuntimePrivateAlphaCefTorProxyGatedReadinessState::CefProxyApplyGatedBlocked,
            TorRuntimePrivateAlphaCefTorProxyGatedReadinessDecision::CefProxyBlocked,
            "ci_must_remain_unset",
            "CEF proxy readiness must not run in CI.",
            false,
            true,
            true,
            true,
        );
    }
    // All gates for planning satisfied; live apply still not performed on this batch branch
    TorRuntimePrivateAlphaCefTorProxyGatedReadinessBatchResult {
        readiness_state: TorRuntimePrivateAlphaCefTorProxyGatedReadinessState::CefProxyApplyPlanned,
        decision: TorRuntimePrivateAlphaCefTorProxyGatedReadinessDecision::CefProxyScaffoldOnly,
        reason_code: "cef_proxy_apply_planned_live_not_applied",
        user_safe_message: "CEF proxy apply is planned after SOCKS readiness; live apply not performed on this batch branch.",
        cef_proxy_readiness_planned: true,
        live_cef_proxy_applied: false,
        cef_proxy_apply_performed: false,
        cef_app_launched: false,
        bootstrap_precondition_satisfied: true,
        socks_precondition_satisfied: true,
        proxy_gate_satisfied: true,
        control_port_used: false,
        socks_port_probed: false,
        external_browsing_unlocked: false,
        direct_clearnet_fallback_allowed: false,
        proxy_bypass_allowed: false,
        cef_proxy_mutation_api_called: false,
        public_release_ready: false,
    }
}

pub fn plan_tor_runtime_private_alpha_cef_tor_proxy_gated_readiness_batch(
) -> TorRuntimePrivateAlphaCefTorProxyGatedReadinessBatchDiagnostics {
    TorRuntimePrivateAlphaCefTorProxyGatedReadinessBatchDiagnostics {
        tor_private_alpha_cef_tor_proxy_gated_readiness_enabled: true,
        tor_private_alpha_cef_tor_proxy_gated_readiness_scaffold_only: true,
        tor_private_alpha_cef_tor_proxy_gated_readiness_state:
            TorRuntimePrivateAlphaCefTorProxyGatedReadinessState::LiveCefProxyNotApplied.as_str(),
        tor_private_alpha_cef_tor_proxy_gated_readiness_decision:
            TorRuntimePrivateAlphaCefTorProxyGatedReadinessDecision::CefProxyScaffoldOnly.as_str(),
        tor_private_alpha_cef_tor_proxy_gated_readiness_bootstrap_precondition_required: true,
        tor_private_alpha_cef_tor_proxy_gated_readiness_socks_precondition_required: true,
        tor_private_alpha_cef_tor_proxy_gated_readiness_proxy_gate_required: true,
        tor_private_alpha_cef_tor_proxy_gated_readiness_live_cef_proxy_applied: false,
        tor_private_alpha_cef_tor_proxy_gated_readiness_check_command:
            "private-alpha-cef-tor-proxy-gated-readiness-batch-check",
        tor_private_alpha_cef_tor_proxy_gated_readiness_doc:
            "docs/private-alpha-cef-tor-proxy-gated-readiness-batch.md",
        cef_proxy_apply_performed: DEFAULT_CEF_PROXY_APPLY_PERFORMED,
        cef_proxy_mutation_api_called: false,
        external_browsing_unlocked: DEFAULT_TOR_LAUNCH_UNLOCKS_EXTERNAL_BROWSING,
        direct_clearnet_fallback_allowed: DEFAULT_CLEARNET_FALLBACK_ALLOWED,
        proxy_bypass_allowed: DEFAULT_PROXY_BYPASS_ALLOWED,
        tor_control_port_used: DEFAULT_TOR_CONTROL_PORT_USED,
        tor_socks_port_probed: false,
        public_release_ready: false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_env_lock::ClearedTorRuntimeTestEnv;

    fn all_gates_request(
        bootstrap: bool,
        socks: bool,
        proxy_gate: bool,
    ) -> PrivateAlphaCefTorProxyGatedReadinessRequest {
        PrivateAlphaCefTorProxyGatedReadinessRequest {
            explicit_opt_in: true,
            bootstrap_limited_observed: bootstrap,
            socks_ready: socks,
            cef_proxy_apply_gate: proxy_gate,
            control_port_unset: true,
            ci_unset: true,
        }
    }

    #[test]
    fn cef_proxy_gated_readiness_remains_inert_by_default() {
        let diag = plan_tor_runtime_private_alpha_cef_tor_proxy_gated_readiness_batch();
        assert!(diag.is_cef_proxy_gated_readiness_inert_by_default());
        assert!(diag.does_not_apply_cef_proxy());
        assert!(!diag.tor_private_alpha_cef_tor_proxy_gated_readiness_live_cef_proxy_applied);
        assert!(!diag.cef_proxy_apply_performed);
        assert!(!diag.cef_proxy_mutation_api_called);
        assert!(!diag.external_browsing_unlocked);
        assert!(!diag.direct_clearnet_fallback_allowed);
        assert!(!diag.proxy_bypass_allowed);
        assert!(!diag.tor_control_port_used);
        assert!(!diag.tor_socks_port_probed);
        assert_eq!(
            diag.tor_private_alpha_cef_tor_proxy_gated_readiness_check_command,
            "private-alpha-cef-tor-proxy-gated-readiness-batch-check"
        );
    }

    #[test]
    fn missing_opt_in_blocks_cef_proxy() {
        let _env = ClearedTorRuntimeTestEnv::new();
        let result = evaluate_private_alpha_cef_tor_proxy_gated_readiness(&all_gates_request(
            true, true, true,
        ));
        assert!(!result.cef_proxy_readiness_planned);
        assert!(!result.live_cef_proxy_applied);
        assert_eq!(result.reason_code, "explicit_opt_in_required");
        assert!(!result.control_port_used);
        assert!(!result.direct_clearnet_fallback_allowed);
        assert!(!result.proxy_bypass_allowed);
    }

    #[test]
    fn bootstrap_precondition_missing_blocks_proxy() {
        let _env = ClearedTorRuntimeTestEnv::new();
        std::env::set_var("LTOR_RUN_TOR_RUNTIME_TESTS", "1");
        let result = evaluate_private_alpha_cef_tor_proxy_gated_readiness(&all_gates_request(
            false, true, true,
        ));
        assert!(!result.cef_proxy_readiness_planned);
        assert_eq!(result.reason_code, "bootstrap_precondition_missing");
        assert!(!result.bootstrap_precondition_satisfied);
        assert!(!result.live_cef_proxy_applied);
        std::env::remove_var("LTOR_RUN_TOR_RUNTIME_TESTS");
    }

    #[test]
    fn socks_precondition_missing_blocks_proxy() {
        let _env = ClearedTorRuntimeTestEnv::new();
        std::env::set_var("LTOR_RUN_TOR_RUNTIME_TESTS", "1");
        let result = evaluate_private_alpha_cef_tor_proxy_gated_readiness(&all_gates_request(
            true, false, true,
        ));
        assert!(!result.cef_proxy_readiness_planned);
        assert_eq!(result.reason_code, "socks_precondition_missing");
        assert!(!result.socks_precondition_satisfied);
        assert!(!result.live_cef_proxy_applied);
        assert!(!result.cef_proxy_apply_performed);
        std::env::remove_var("LTOR_RUN_TOR_RUNTIME_TESTS");
    }

    #[test]
    fn proxy_gate_required_blocks_apply() {
        let _env = ClearedTorRuntimeTestEnv::new();
        std::env::set_var("LTOR_RUN_TOR_RUNTIME_TESTS", "1");
        let result = evaluate_private_alpha_cef_tor_proxy_gated_readiness(&all_gates_request(
            true, true, false,
        ));
        assert!(!result.cef_proxy_readiness_planned);
        assert_eq!(result.reason_code, "proxy_gate_required");
        assert!(!result.proxy_gate_satisfied);
        assert!(!result.live_cef_proxy_applied);
        std::env::remove_var("LTOR_RUN_TOR_RUNTIME_TESTS");
    }

    #[test]
    fn all_preconditions_satisfied_still_does_not_apply_on_batch_branch() {
        let _env = ClearedTorRuntimeTestEnv::new();
        std::env::set_var("LTOR_RUN_TOR_RUNTIME_TESTS", "1");
        let result = evaluate_private_alpha_cef_tor_proxy_gated_readiness(&all_gates_request(
            true, true, true,
        ));
        assert!(result.cef_proxy_readiness_planned);
        assert!(!result.live_cef_proxy_applied);
        assert!(!result.cef_proxy_apply_performed);
        assert!(!result.cef_proxy_mutation_api_called);
        assert!(!result.cef_app_launched);
        assert!(!result.external_browsing_unlocked);
        assert!(!result.direct_clearnet_fallback_allowed);
        assert!(!result.proxy_bypass_allowed);
        assert_eq!(
            result.reason_code,
            "cef_proxy_apply_planned_live_not_applied"
        );
        std::env::remove_var("LTOR_RUN_TOR_RUNTIME_TESTS");
    }

    #[test]
    fn control_port_set_blocks_proxy() {
        let _env = ClearedTorRuntimeTestEnv::new();
        std::env::set_var("LTOR_RUN_TOR_RUNTIME_TESTS", "1");
        let mut req = all_gates_request(true, true, true);
        req.control_port_unset = false;
        let result = evaluate_private_alpha_cef_tor_proxy_gated_readiness(&req);
        assert_eq!(result.reason_code, "control_port_must_remain_unset");
        assert!(!result.live_cef_proxy_applied);
        assert!(!result.control_port_used);
        std::env::remove_var("LTOR_RUN_TOR_RUNTIME_TESTS");
    }

    #[test]
    fn cef_proxy_never_calls_mutation_api() {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/src/private_alpha_cef_tor_proxy_gated_readiness_batch_scaffold.rs"
        );
        let code = std::fs::read_to_string(path).expect("scaffold source");
        // Ensure no live CEF mutation API is called (e.g., CefProxy, SetProxy, etc.)
        // Check via absence of live apply flag true — use concat to avoid self-match
        let live_true = concat!("live_cef_proxy_applied", ": true");
        let live_false = concat!("live_cef_proxy_applied", ": false");
        assert!(code.contains(live_false));
        assert!(!code.contains(live_true));
    }

    #[test]
    fn cef_proxy_never_unlocks_browsing() {
        let diag = plan_tor_runtime_private_alpha_cef_tor_proxy_gated_readiness_batch();
        assert!(!diag.external_browsing_unlocked);
        assert!(!diag.direct_clearnet_fallback_allowed);
        assert!(!diag.proxy_bypass_allowed);
        let result = evaluate_private_alpha_cef_tor_proxy_gated_readiness(&all_gates_request(
            true, true, true,
        ));
        // Without opt-in, still not unlocked
        assert!(!result.external_browsing_unlocked);
    }

    #[test]
    fn cef_proxy_state_labels_are_stable() {
        assert_eq!(
            TorRuntimePrivateAlphaCefTorProxyGatedReadinessState::CefProxyApplyPlanned.as_str(),
            "cef_proxy_apply_planned"
        );
        assert_eq!(
            TorRuntimePrivateAlphaCefTorProxyGatedReadinessState::SocksPreconditionMissing.as_str(),
            "socks_precondition_missing"
        );
    }
}
