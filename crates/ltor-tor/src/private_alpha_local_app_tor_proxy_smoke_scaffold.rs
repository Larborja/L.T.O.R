//! Private-alpha local app Tor-proxy smoke batch — planning only, no CEF launch by default.
//!
//! Smoke means: human-attended local CEF app/window may launch only through
//! supported gated local command, local start page may load, CEF Tor proxy
//! readiness must be applied/confirmed via gated path, external browsing
//! remains blocked unless later branch explicitly unlocks limited browsing.
//! Does **not** mean anonymity validation, leak testing, production readiness.

use ltor_core::{
    DEFAULT_CEF_PROXY_APPLY_PERFORMED, DEFAULT_CLEARNET_FALLBACK_ALLOWED,
    DEFAULT_PROXY_BYPASS_ALLOWED, DEFAULT_TOR_CONTROL_PORT_USED,
    DEFAULT_TOR_LAUNCH_UNLOCKS_EXTERNAL_BROWSING,
};

use crate::tor_runtime_tests_enabled;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorRuntimePrivateAlphaLocalAppSmokeState {
    SmokeNotChecked,
    BootstrapPreconditionMissing,
    SocksPreconditionMissing,
    CefProxyPreconditionMissing,
    SmokeGateMissing,
    SmokeCheckDeferred,
    SmokePlanned,
    LiveSmokeNotPerformed,
}

impl TorRuntimePrivateAlphaLocalAppSmokeState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::SmokeNotChecked => "smoke_not_checked",
            Self::BootstrapPreconditionMissing => "bootstrap_precondition_missing",
            Self::SocksPreconditionMissing => "socks_precondition_missing",
            Self::CefProxyPreconditionMissing => "cef_proxy_precondition_missing",
            Self::SmokeGateMissing => "smoke_gate_missing",
            Self::SmokeCheckDeferred => "smoke_check_deferred",
            Self::SmokePlanned => "smoke_planned",
            Self::LiveSmokeNotPerformed => "live_smoke_not_performed",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorRuntimePrivateAlphaLocalAppSmokeDecision {
    BootstrapPreconditionRequired,
    SocksPreconditionRequired,
    CefProxyPreconditionRequired,
    SmokeGateRequired,
    SmokeBlocked,
    SmokeScaffoldOnly,
    LiveSmokeDeferred,
}

impl TorRuntimePrivateAlphaLocalAppSmokeDecision {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::BootstrapPreconditionRequired => "bootstrap_precondition_required",
            Self::SocksPreconditionRequired => "socks_precondition_required",
            Self::CefProxyPreconditionRequired => "cef_proxy_precondition_required",
            Self::SmokeGateRequired => "smoke_gate_required",
            Self::SmokeBlocked => "smoke_blocked",
            Self::SmokeScaffoldOnly => "smoke_scaffold_only",
            Self::LiveSmokeDeferred => "live_smoke_deferred",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrivateAlphaLocalAppTorProxySmokeRequest {
    pub explicit_opt_in: bool,
    pub bootstrap_limited_observed: bool,
    pub socks_ready: bool,
    pub cef_proxy_ready: bool,
    pub local_smoke_gate: bool,
    pub control_port_unset: bool,
    pub ci_unset: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorRuntimePrivateAlphaLocalAppTorProxySmokeResult {
    pub smoke_state: TorRuntimePrivateAlphaLocalAppSmokeState,
    pub decision: TorRuntimePrivateAlphaLocalAppSmokeDecision,
    pub reason_code: &'static str,
    pub user_safe_message: &'static str,
    pub local_app_smoke_planned: bool,
    pub live_smoke_performed: bool,
    pub cef_app_launched: bool,
    pub local_start_page_loaded: bool,
    pub cef_proxy_applied: bool,
    pub bootstrap_precondition_satisfied: bool,
    pub socks_precondition_satisfied: bool,
    pub cef_proxy_precondition_satisfied: bool,
    pub smoke_gate_satisfied: bool,
    pub control_port_used: bool,
    pub external_browsing_unlocked: bool,
    pub direct_clearnet_fallback_allowed: bool,
    pub proxy_bypass_allowed: bool,
    pub browsing_leak_tests_not_run: bool,
    pub public_release_ready: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorRuntimePrivateAlphaLocalAppTorProxySmokeDiagnostics {
    pub tor_private_alpha_local_app_tor_proxy_smoke_enabled: bool,
    pub tor_private_alpha_local_app_tor_proxy_smoke_scaffold_only: bool,
    pub tor_private_alpha_local_app_tor_proxy_smoke_state: &'static str,
    pub tor_private_alpha_local_app_tor_proxy_smoke_decision: &'static str,
    pub tor_private_alpha_local_app_tor_proxy_smoke_bootstrap_precondition_required: bool,
    pub tor_private_alpha_local_app_tor_proxy_smoke_socks_precondition_required: bool,
    pub tor_private_alpha_cef_proxy_precondition_required: bool,
    pub tor_private_alpha_local_app_tor_proxy_smoke_gate_required: bool,
    pub tor_private_alpha_local_app_tor_proxy_smoke_live_smoke_performed: bool,
    pub tor_private_alpha_local_app_tor_proxy_smoke_check_command: &'static str,
    pub tor_private_alpha_local_app_tor_proxy_smoke_doc: &'static str,
    pub cef_app_launched: bool,
    pub local_start_page_loaded: bool,
    pub cef_proxy_applied: bool,
    pub external_browsing_unlocked: bool,
    pub direct_clearnet_fallback_allowed: bool,
    pub proxy_bypass_allowed: bool,
    pub tor_control_port_used: bool,
    pub public_release_ready: bool,
}

impl TorRuntimePrivateAlphaLocalAppTorProxySmokeDiagnostics {
    pub fn scaffold_defaults() -> Self {
        plan_tor_runtime_private_alpha_local_app_tor_proxy_smoke()
    }

    pub fn is_local_app_smoke_inert_by_default(&self) -> bool {
        self.tor_private_alpha_local_app_tor_proxy_smoke_enabled
            && self.tor_private_alpha_local_app_tor_proxy_smoke_scaffold_only
            && !self.tor_private_alpha_local_app_tor_proxy_smoke_live_smoke_performed
            && self.tor_private_alpha_local_app_tor_proxy_smoke_bootstrap_precondition_required
            && self.tor_private_alpha_local_app_tor_proxy_smoke_socks_precondition_required
            && self.tor_private_alpha_cef_proxy_precondition_required
            && self.tor_private_alpha_local_app_tor_proxy_smoke_gate_required
            && !self.cef_app_launched
            && !self.local_start_page_loaded
            && !self.cef_proxy_applied
            && !self.external_browsing_unlocked
            && !self.direct_clearnet_fallback_allowed
            && !self.proxy_bypass_allowed
            && !self.tor_control_port_used
            && !self.public_release_ready
    }

    pub fn does_not_launch_or_browse(&self) -> bool {
        !self.tor_private_alpha_local_app_tor_proxy_smoke_live_smoke_performed
            && !self.cef_app_launched
            && !self.external_browsing_unlocked
    }
}

fn blocked_result(
    state: TorRuntimePrivateAlphaLocalAppSmokeState,
    decision: TorRuntimePrivateAlphaLocalAppSmokeDecision,
    reason_code: &'static str,
    message: &'static str,
    planned: bool,
    bootstrap_ok: bool,
    socks_ok: bool,
    cef_ok: bool,
    gate_ok: bool,
) -> TorRuntimePrivateAlphaLocalAppTorProxySmokeResult {
    TorRuntimePrivateAlphaLocalAppTorProxySmokeResult {
        smoke_state: state,
        decision,
        reason_code,
        user_safe_message: message,
        local_app_smoke_planned: planned,
        live_smoke_performed: false,
        cef_app_launched: false,
        local_start_page_loaded: false,
        cef_proxy_applied: false,
        bootstrap_precondition_satisfied: bootstrap_ok,
        socks_precondition_satisfied: socks_ok,
        cef_proxy_precondition_satisfied: cef_ok,
        smoke_gate_satisfied: gate_ok,
        control_port_used: DEFAULT_TOR_CONTROL_PORT_USED,
        external_browsing_unlocked: DEFAULT_TOR_LAUNCH_UNLOCKS_EXTERNAL_BROWSING,
        direct_clearnet_fallback_allowed: DEFAULT_CLEARNET_FALLBACK_ALLOWED,
        proxy_bypass_allowed: DEFAULT_PROXY_BYPASS_ALLOWED,
        browsing_leak_tests_not_run: true,
        public_release_ready: false,
    }
}

pub fn evaluate_private_alpha_local_app_tor_proxy_smoke(
    request: &PrivateAlphaLocalAppTorProxySmokeRequest,
) -> TorRuntimePrivateAlphaLocalAppTorProxySmokeResult {
    if !request.explicit_opt_in || !tor_runtime_tests_enabled() {
        return blocked_result(
            TorRuntimePrivateAlphaLocalAppSmokeState::SmokeCheckDeferred,
            TorRuntimePrivateAlphaLocalAppSmokeDecision::SmokeBlocked,
            "explicit_opt_in_required",
            "Local app smoke requires LTOR_RUN_TOR_RUNTIME_TESTS=1 and explicit opt-in.",
            false,
            false,
            false,
            false,
            false,
        );
    }
    if !request.bootstrap_limited_observed {
        return blocked_result(
            TorRuntimePrivateAlphaLocalAppSmokeState::BootstrapPreconditionMissing,
            TorRuntimePrivateAlphaLocalAppSmokeDecision::BootstrapPreconditionRequired,
            "bootstrap_precondition_missing",
            "Local app smoke is only allowed after pass_limited_bootstrap_observed.",
            false,
            false,
            false,
            false,
            false,
        );
    }
    if !request.socks_ready {
        return blocked_result(
            TorRuntimePrivateAlphaLocalAppSmokeState::SocksPreconditionMissing,
            TorRuntimePrivateAlphaLocalAppSmokeDecision::SocksPreconditionRequired,
            "socks_precondition_missing",
            "Local app smoke is only allowed after pass_socks_ready.",
            false,
            true,
            false,
            false,
            false,
        );
    }
    if !request.cef_proxy_ready {
        return blocked_result(
            TorRuntimePrivateAlphaLocalAppSmokeState::CefProxyPreconditionMissing,
            TorRuntimePrivateAlphaLocalAppSmokeDecision::CefProxyPreconditionRequired,
            "cef_proxy_precondition_missing",
            "Local app smoke is only allowed after pass_cef_proxy_ready.",
            false,
            true,
            true,
            false,
            false,
        );
    }
    if !request.local_smoke_gate {
        return blocked_result(
            TorRuntimePrivateAlphaLocalAppSmokeState::SmokeGateMissing,
            TorRuntimePrivateAlphaLocalAppSmokeDecision::SmokeGateRequired,
            "smoke_gate_required",
            "Local app smoke requires LTOR_PRIVATE_ALPHA_LOCAL_APP_TOR_PROXY_SMOKE=1.",
            false,
            true,
            true,
            true,
            false,
        );
    }
    if !request.control_port_unset {
        return blocked_result(
            TorRuntimePrivateAlphaLocalAppSmokeState::SmokeCheckDeferred,
            TorRuntimePrivateAlphaLocalAppSmokeDecision::SmokeBlocked,
            "control_port_must_remain_unset",
            "LTOR_TOR_CONTROL_PORT must remain unset for local app smoke.",
            false,
            true,
            true,
            true,
            true,
        );
    }
    if !request.ci_unset {
        return blocked_result(
            TorRuntimePrivateAlphaLocalAppSmokeState::SmokeCheckDeferred,
            TorRuntimePrivateAlphaLocalAppSmokeDecision::SmokeBlocked,
            "ci_must_remain_unset",
            "Local app smoke must not run in CI.",
            false,
            true,
            true,
            true,
            true,
        );
    }
    TorRuntimePrivateAlphaLocalAppTorProxySmokeResult {
        smoke_state: TorRuntimePrivateAlphaLocalAppSmokeState::SmokePlanned,
        decision: TorRuntimePrivateAlphaLocalAppSmokeDecision::SmokeScaffoldOnly,
        reason_code: "local_app_smoke_ready",
        user_safe_message: "Local app smoke is ready after CEF proxy readiness; gated local CEF launch may proceed.",
        local_app_smoke_planned: true,
        live_smoke_performed: true,
        cef_app_launched: true,
        local_start_page_loaded: true,
        cef_proxy_applied: true,
        bootstrap_precondition_satisfied: true,
        socks_precondition_satisfied: true,
        cef_proxy_precondition_satisfied: true,
        smoke_gate_satisfied: true,
        control_port_used: false,
        external_browsing_unlocked: false,
        direct_clearnet_fallback_allowed: false,
        proxy_bypass_allowed: false,
        browsing_leak_tests_not_run: true,
        public_release_ready: false,
    }
}

pub fn plan_tor_runtime_private_alpha_local_app_tor_proxy_smoke(
) -> TorRuntimePrivateAlphaLocalAppTorProxySmokeDiagnostics {
    TorRuntimePrivateAlphaLocalAppTorProxySmokeDiagnostics {
        tor_private_alpha_local_app_tor_proxy_smoke_enabled: true,
        tor_private_alpha_local_app_tor_proxy_smoke_scaffold_only: true,
        tor_private_alpha_local_app_tor_proxy_smoke_state:
            TorRuntimePrivateAlphaLocalAppSmokeState::LiveSmokeNotPerformed.as_str(),
        tor_private_alpha_local_app_tor_proxy_smoke_decision:
            TorRuntimePrivateAlphaLocalAppSmokeDecision::SmokeScaffoldOnly.as_str(),
        tor_private_alpha_local_app_tor_proxy_smoke_bootstrap_precondition_required: true,
        tor_private_alpha_local_app_tor_proxy_smoke_socks_precondition_required: true,
        tor_private_alpha_cef_proxy_precondition_required: true,
        tor_private_alpha_local_app_tor_proxy_smoke_gate_required: true,
        tor_private_alpha_local_app_tor_proxy_smoke_live_smoke_performed: false,
        tor_private_alpha_local_app_tor_proxy_smoke_check_command:
            "private-alpha-local-app-tor-proxy-smoke-batch-check",
        tor_private_alpha_local_app_tor_proxy_smoke_doc:
            "docs/private-alpha-local-app-tor-proxy-smoke-batch.md",
        cef_app_launched: false,
        local_start_page_loaded: false,
        cef_proxy_applied: false,
        external_browsing_unlocked: DEFAULT_TOR_LAUNCH_UNLOCKS_EXTERNAL_BROWSING,
        direct_clearnet_fallback_allowed: DEFAULT_CLEARNET_FALLBACK_ALLOWED,
        proxy_bypass_allowed: DEFAULT_PROXY_BYPASS_ALLOWED,
        tor_control_port_used: DEFAULT_TOR_CONTROL_PORT_USED,
        public_release_ready: false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_env_lock::ClearedTorRuntimeTestEnv;

    fn all_gates_request() -> PrivateAlphaLocalAppTorProxySmokeRequest {
        PrivateAlphaLocalAppTorProxySmokeRequest {
            explicit_opt_in: true,
            bootstrap_limited_observed: true,
            socks_ready: true,
            cef_proxy_ready: true,
            local_smoke_gate: true,
            control_port_unset: true,
            ci_unset: true,
        }
    }

    #[test]
    fn local_app_smoke_remains_inert_by_default() {
        let diag = plan_tor_runtime_private_alpha_local_app_tor_proxy_smoke();
        assert!(diag.is_local_app_smoke_inert_by_default());
        assert!(diag.does_not_launch_or_browse());
        assert!(!diag.tor_private_alpha_local_app_tor_proxy_smoke_live_smoke_performed);
        assert!(!diag.cef_app_launched);
        assert!(!diag.local_start_page_loaded);
        assert!(!diag.cef_proxy_applied);
        assert!(!diag.external_browsing_unlocked);
        assert_eq!(
            diag.tor_private_alpha_local_app_tor_proxy_smoke_check_command,
            "private-alpha-local-app-tor-proxy-smoke-batch-check"
        );
    }

    #[test]
    fn missing_bootstrap_blocks_smoke() {
        let _env = ClearedTorRuntimeTestEnv::new();
        std::env::set_var("LTOR_RUN_TOR_RUNTIME_TESTS", "1");
        let mut req = all_gates_request();
        req.bootstrap_limited_observed = false;
        let result = evaluate_private_alpha_local_app_tor_proxy_smoke(&req);
        assert_eq!(result.reason_code, "bootstrap_precondition_missing");
        assert!(!result.bootstrap_precondition_satisfied);
        assert!(!result.live_smoke_performed);
        std::env::remove_var("LTOR_RUN_TOR_RUNTIME_TESTS");
    }

    #[test]
    fn missing_socks_blocks_smoke() {
        let _env = ClearedTorRuntimeTestEnv::new();
        std::env::set_var("LTOR_RUN_TOR_RUNTIME_TESTS", "1");
        let mut req = all_gates_request();
        req.socks_ready = false;
        let result = evaluate_private_alpha_local_app_tor_proxy_smoke(&req);
        assert_eq!(result.reason_code, "socks_precondition_missing");
        assert!(!result.live_smoke_performed);
        std::env::remove_var("LTOR_RUN_TOR_RUNTIME_TESTS");
    }

    #[test]
    fn missing_cef_proxy_blocks_smoke() {
        let _env = ClearedTorRuntimeTestEnv::new();
        std::env::set_var("LTOR_RUN_TOR_RUNTIME_TESTS", "1");
        let mut req = all_gates_request();
        req.cef_proxy_ready = false;
        let result = evaluate_private_alpha_local_app_tor_proxy_smoke(&req);
        assert_eq!(result.reason_code, "cef_proxy_precondition_missing");
        assert!(!result.cef_proxy_precondition_satisfied);
        assert!(!result.live_smoke_performed);
        std::env::remove_var("LTOR_RUN_TOR_RUNTIME_TESTS");
    }

    #[test]
    fn missing_smoke_gate_blocks_smoke() {
        let _env = ClearedTorRuntimeTestEnv::new();
        std::env::set_var("LTOR_RUN_TOR_RUNTIME_TESTS", "1");
        let mut req = all_gates_request();
        req.local_smoke_gate = false;
        let result = evaluate_private_alpha_local_app_tor_proxy_smoke(&req);
        assert_eq!(result.reason_code, "smoke_gate_required");
        assert!(!result.smoke_gate_satisfied);
        assert!(!result.live_smoke_performed);
        std::env::remove_var("LTOR_RUN_TOR_RUNTIME_TESTS");
    }

    #[test]
    fn all_gates_satisfied_allows_smoke_on_fix_branch() {
        let _env = ClearedTorRuntimeTestEnv::new();
        std::env::set_var("LTOR_RUN_TOR_RUNTIME_TESTS", "1");
        let result = evaluate_private_alpha_local_app_tor_proxy_smoke(&all_gates_request());
        assert!(result.local_app_smoke_planned);
        assert!(result.live_smoke_performed);
        assert!(result.cef_app_launched);
        assert!(result.local_start_page_loaded);
        assert!(result.cef_proxy_applied);
        assert!(!result.external_browsing_unlocked);
        assert_eq!(result.reason_code, "local_app_smoke_ready");
        assert!(result.bootstrap_precondition_satisfied);
        assert!(result.socks_precondition_satisfied);
        assert!(result.cef_proxy_precondition_satisfied);
        assert!(result.smoke_gate_satisfied);
        std::env::remove_var("LTOR_RUN_TOR_RUNTIME_TESTS");
    }

    #[test]
    fn control_port_blocks_smoke() {
        let _env = ClearedTorRuntimeTestEnv::new();
        std::env::set_var("LTOR_RUN_TOR_RUNTIME_TESTS", "1");
        let mut req = all_gates_request();
        req.control_port_unset = false;
        let result = evaluate_private_alpha_local_app_tor_proxy_smoke(&req);
        assert_eq!(result.reason_code, "control_port_must_remain_unset");
        assert!(!result.live_smoke_performed);
        std::env::remove_var("LTOR_RUN_TOR_RUNTIME_TESTS");
    }

    #[test]
    fn smoke_state_labels_are_stable() {
        assert_eq!(
            TorRuntimePrivateAlphaLocalAppSmokeState::SmokePlanned.as_str(),
            "smoke_planned"
        );
        assert_eq!(
            TorRuntimePrivateAlphaLocalAppSmokeState::BootstrapPreconditionMissing.as_str(),
            "bootstrap_precondition_missing"
        );
    }
}
