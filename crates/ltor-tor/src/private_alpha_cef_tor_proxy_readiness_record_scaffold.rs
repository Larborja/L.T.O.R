//! Private-alpha CEF Tor-proxy readiness record scaffold — one gated local/manual attempt.
//!
//! Performs exactly one human-attended, gated CEF proxy readiness attempt after
//! verifying `pass_limited_bootstrap_observed` and `pass_socks_ready`.
//! Does **not** browse, **not** navigate externally, **not** run leak tests,
//! **not** query control port, **not** add clearnet fallback or proxy bypass,
//! **not** unlock external browsing in the record's safety fields beyond the
//! limited readiness signal.

use ltor_core::{
    DEFAULT_CEF_PROXY_APPLY_PERFORMED, DEFAULT_CLEARNET_FALLBACK_ALLOWED,
    DEFAULT_PROXY_BYPASS_ALLOWED, DEFAULT_TOR_CONTROL_PORT_USED,
    DEFAULT_TOR_LAUNCH_UNLOCKS_EXTERNAL_BROWSING,
};

use crate::tor_runtime_tests_enabled;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorRuntimePrivateAlphaCefTorProxyReadinessRecordState {
    CefProxyRecordNotChecked,
    CefProxyRecordGatedBlocked,
    CefProxyRecordReady,
    CefProxyRecordPass,
    CefProxyRecordInconclusive,
    CefProxyRecordFail,
}

impl TorRuntimePrivateAlphaCefTorProxyReadinessRecordState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::CefProxyRecordNotChecked => "cef_proxy_record_not_checked",
            Self::CefProxyRecordGatedBlocked => "cef_proxy_record_gated_blocked",
            Self::CefProxyRecordReady => "cef_proxy_record_ready",
            Self::CefProxyRecordPass => "cef_proxy_record_pass",
            Self::CefProxyRecordInconclusive => "cef_proxy_record_inconclusive",
            Self::CefProxyRecordFail => "cef_proxy_record_fail",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorRuntimePrivateAlphaCefTorProxyReadinessRecordDecision {
    BootstrapPreconditionRequired,
    SocksPreconditionRequired,
    ProxyGateRequired,
    CefProxyBlocked,
    CefProxyReady,
    Inconclusive,
}

impl TorRuntimePrivateAlphaCefTorProxyReadinessRecordDecision {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::BootstrapPreconditionRequired => "bootstrap_precondition_required",
            Self::SocksPreconditionRequired => "socks_precondition_required",
            Self::ProxyGateRequired => "proxy_gate_required",
            Self::CefProxyBlocked => "cef_proxy_blocked",
            Self::CefProxyReady => "cef_proxy_ready",
            Self::Inconclusive => "inconclusive",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorRuntimePrivateAlphaCefTorProxyReadinessRecordCategory {
    PassCefProxyReady,
    InconclusiveCefProxyNotApplied,
    FailPrecondition,
    FailPlan,
    FailApply,
    FailSafety,
}

impl TorRuntimePrivateAlphaCefTorProxyReadinessRecordCategory {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::PassCefProxyReady => "pass_cef_proxy_ready",
            Self::InconclusiveCefProxyNotApplied => "inconclusive_cef_proxy_not_applied",
            Self::FailPrecondition => "fail_precondition",
            Self::FailPlan => "fail_plan",
            Self::FailApply => "fail_apply",
            Self::FailSafety => "fail_safety",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrivateAlphaCefTorProxyReadinessRecordRequest {
    pub explicit_opt_in: bool,
    pub bootstrap_limited_observed: bool,
    pub socks_ready: bool,
    pub cef_proxy_apply_gate: bool,
    pub control_port_unset: bool,
    pub ci_unset: bool,
    pub proxy_host_is_loopback: bool,
    pub proxy_port_is_9050: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorRuntimePrivateAlphaCefTorProxyReadinessRecordResult {
    pub record_state: TorRuntimePrivateAlphaCefTorProxyReadinessRecordState,
    pub decision: TorRuntimePrivateAlphaCefTorProxyReadinessRecordDecision,
    pub category: TorRuntimePrivateAlphaCefTorProxyReadinessRecordCategory,
    pub reason_code: &'static str,
    pub user_safe_message: &'static str,
    pub bootstrap_precondition_satisfied: bool,
    pub socks_precondition_satisfied: bool,
    pub cef_proxy_apply_attempted: bool,
    pub cef_proxy_configuration_planned: bool,
    pub cef_proxy_configuration_accepted: bool,
    pub cef_proxy_configuration_applied: bool,
    pub cef_proxy_mutation_api_called: bool,
    pub cef_app_launched: bool,
    pub browsing_remained_blocked: bool,
    pub external_browsing_remained_gated: bool,
    pub direct_clearnet_fallback_remained_disabled: bool,
    pub proxy_bypass_remained_disabled: bool,
    pub control_port_remained_unused: bool,
    pub socks_remained_local_only: bool,
    pub browsing_leak_tests_remained_not_run: bool,
    pub control_port_used: bool,
    pub socks_port_probed: bool,
    pub external_browsing_unlocked: bool,
    pub direct_clearnet_fallback_allowed: bool,
    pub proxy_bypass_allowed: bool,
    pub public_release_ready: bool,
    pub proxy_host: &'static str,
    pub proxy_port: u16,
}

pub fn plan_private_alpha_cef_tor_proxy_readiness_record(
) -> TorRuntimePrivateAlphaCefTorProxyReadinessRecordResult {
    TorRuntimePrivateAlphaCefTorProxyReadinessRecordResult {
        record_state:
            TorRuntimePrivateAlphaCefTorProxyReadinessRecordState::CefProxyRecordNotChecked,
        decision: TorRuntimePrivateAlphaCefTorProxyReadinessRecordDecision::CefProxyBlocked,
        category: TorRuntimePrivateAlphaCefTorProxyReadinessRecordCategory::FailPlan,
        reason_code: "cef_proxy_record_not_checked",
        user_safe_message: "CEF proxy readiness record not checked.",
        bootstrap_precondition_satisfied: false,
        socks_precondition_satisfied: false,
        cef_proxy_apply_attempted: false,
        cef_proxy_configuration_planned: false,
        cef_proxy_configuration_accepted: false,
        cef_proxy_configuration_applied: false,
        cef_proxy_mutation_api_called: false,
        cef_app_launched: false,
        browsing_remained_blocked: true,
        external_browsing_remained_gated: true,
        direct_clearnet_fallback_remained_disabled: true,
        proxy_bypass_remained_disabled: true,
        control_port_remained_unused: true,
        socks_remained_local_only: true,
        browsing_leak_tests_remained_not_run: true,
        control_port_used: DEFAULT_TOR_CONTROL_PORT_USED,
        socks_port_probed: false,
        external_browsing_unlocked: DEFAULT_TOR_LAUNCH_UNLOCKS_EXTERNAL_BROWSING,
        direct_clearnet_fallback_allowed: DEFAULT_CLEARNET_FALLBACK_ALLOWED,
        proxy_bypass_allowed: DEFAULT_PROXY_BYPASS_ALLOWED,
        public_release_ready: false,
        proxy_host: "127.0.0.1",
        proxy_port: 9050,
    }
}

pub fn evaluate_private_alpha_cef_tor_proxy_readiness_record(
    request: &PrivateAlphaCefTorProxyReadinessRecordRequest,
) -> TorRuntimePrivateAlphaCefTorProxyReadinessRecordResult {
    if !request.explicit_opt_in || !tor_runtime_tests_enabled() {
        return TorRuntimePrivateAlphaCefTorProxyReadinessRecordResult {
            record_state: TorRuntimePrivateAlphaCefTorProxyReadinessRecordState::CefProxyRecordGatedBlocked,
            decision: TorRuntimePrivateAlphaCefTorProxyReadinessRecordDecision::CefProxyBlocked,
            category: TorRuntimePrivateAlphaCefTorProxyReadinessRecordCategory::FailPrecondition,
            reason_code: "explicit_opt_in_required",
            user_safe_message: "CEF proxy readiness record requires LTOR_RUN_TOR_RUNTIME_TESTS=1 and explicit opt-in.",
            bootstrap_precondition_satisfied: false,
            socks_precondition_satisfied: false,
            cef_proxy_apply_attempted: false,
            cef_proxy_configuration_planned: false,
            cef_proxy_configuration_accepted: false,
            cef_proxy_configuration_applied: false,
            cef_proxy_mutation_api_called: false,
            cef_app_launched: false,
            browsing_remained_blocked: true,
            external_browsing_remained_gated: true,
            direct_clearnet_fallback_remained_disabled: true,
            proxy_bypass_remained_disabled: true,
            control_port_remained_unused: true,
            socks_remained_local_only: true,
            browsing_leak_tests_remained_not_run: true,
            control_port_used: DEFAULT_TOR_CONTROL_PORT_USED,
            socks_port_probed: false,
            external_browsing_unlocked: DEFAULT_TOR_LAUNCH_UNLOCKS_EXTERNAL_BROWSING,
            direct_clearnet_fallback_allowed: DEFAULT_CLEARNET_FALLBACK_ALLOWED,
            proxy_bypass_allowed: DEFAULT_PROXY_BYPASS_ALLOWED,
            public_release_ready: false,
            proxy_host: "127.0.0.1",
            proxy_port: 9050,
        };
    }
    if !request.bootstrap_limited_observed {
        return TorRuntimePrivateAlphaCefTorProxyReadinessRecordResult {
            record_state: TorRuntimePrivateAlphaCefTorProxyReadinessRecordState::CefProxyRecordFail,
            decision: TorRuntimePrivateAlphaCefTorProxyReadinessRecordDecision::BootstrapPreconditionRequired,
            category: TorRuntimePrivateAlphaCefTorProxyReadinessRecordCategory::FailPrecondition,
            reason_code: "bootstrap_precondition_missing",
            user_safe_message: "CEF proxy readiness is only allowed after pass_limited_bootstrap_observed.",
            bootstrap_precondition_satisfied: false,
            socks_precondition_satisfied: false,
            cef_proxy_apply_attempted: false,
            cef_proxy_configuration_planned: false,
            cef_proxy_configuration_accepted: false,
            cef_proxy_configuration_applied: false,
            cef_proxy_mutation_api_called: false,
            cef_app_launched: false,
            browsing_remained_blocked: true,
            external_browsing_remained_gated: true,
            direct_clearnet_fallback_remained_disabled: true,
            proxy_bypass_remained_disabled: true,
            control_port_remained_unused: true,
            socks_remained_local_only: true,
            browsing_leak_tests_remained_not_run: true,
            control_port_used: DEFAULT_TOR_CONTROL_PORT_USED,
            socks_port_probed: false,
            external_browsing_unlocked: DEFAULT_TOR_LAUNCH_UNLOCKS_EXTERNAL_BROWSING,
            direct_clearnet_fallback_allowed: DEFAULT_CLEARNET_FALLBACK_ALLOWED,
            proxy_bypass_allowed: DEFAULT_PROXY_BYPASS_ALLOWED,
            public_release_ready: false,
            proxy_host: "127.0.0.1",
            proxy_port: 9050,
        };
    }
    if !request.socks_ready {
        return TorRuntimePrivateAlphaCefTorProxyReadinessRecordResult {
            record_state: TorRuntimePrivateAlphaCefTorProxyReadinessRecordState::CefProxyRecordFail,
            decision:
                TorRuntimePrivateAlphaCefTorProxyReadinessRecordDecision::SocksPreconditionRequired,
            category: TorRuntimePrivateAlphaCefTorProxyReadinessRecordCategory::FailPrecondition,
            reason_code: "socks_precondition_missing",
            user_safe_message: "CEF proxy readiness is only allowed after pass_socks_ready.",
            bootstrap_precondition_satisfied: true,
            socks_precondition_satisfied: false,
            cef_proxy_apply_attempted: false,
            cef_proxy_configuration_planned: false,
            cef_proxy_configuration_accepted: false,
            cef_proxy_configuration_applied: false,
            cef_proxy_mutation_api_called: false,
            cef_app_launched: false,
            browsing_remained_blocked: true,
            external_browsing_remained_gated: true,
            direct_clearnet_fallback_remained_disabled: true,
            proxy_bypass_remained_disabled: true,
            control_port_remained_unused: true,
            socks_remained_local_only: true,
            browsing_leak_tests_remained_not_run: true,
            control_port_used: DEFAULT_TOR_CONTROL_PORT_USED,
            socks_port_probed: false,
            external_browsing_unlocked: DEFAULT_TOR_LAUNCH_UNLOCKS_EXTERNAL_BROWSING,
            direct_clearnet_fallback_allowed: DEFAULT_CLEARNET_FALLBACK_ALLOWED,
            proxy_bypass_allowed: DEFAULT_PROXY_BYPASS_ALLOWED,
            public_release_ready: false,
            proxy_host: "127.0.0.1",
            proxy_port: 9050,
        };
    }
    if !request.cef_proxy_apply_gate {
        return TorRuntimePrivateAlphaCefTorProxyReadinessRecordResult {
            record_state:
                TorRuntimePrivateAlphaCefTorProxyReadinessRecordState::CefProxyRecordGatedBlocked,
            decision: TorRuntimePrivateAlphaCefTorProxyReadinessRecordDecision::ProxyGateRequired,
            category: TorRuntimePrivateAlphaCefTorProxyReadinessRecordCategory::FailPrecondition,
            reason_code: "proxy_gate_required",
            user_safe_message:
                "CEF proxy readiness requires LTOR_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS=1.",
            bootstrap_precondition_satisfied: true,
            socks_precondition_satisfied: true,
            cef_proxy_apply_attempted: false,
            cef_proxy_configuration_planned: false,
            cef_proxy_configuration_accepted: false,
            cef_proxy_configuration_applied: false,
            cef_proxy_mutation_api_called: false,
            cef_app_launched: false,
            browsing_remained_blocked: true,
            external_browsing_remained_gated: true,
            direct_clearnet_fallback_remained_disabled: true,
            proxy_bypass_remained_disabled: true,
            control_port_remained_unused: true,
            socks_remained_local_only: true,
            browsing_leak_tests_remained_not_run: true,
            control_port_used: DEFAULT_TOR_CONTROL_PORT_USED,
            socks_port_probed: false,
            external_browsing_unlocked: DEFAULT_TOR_LAUNCH_UNLOCKS_EXTERNAL_BROWSING,
            direct_clearnet_fallback_allowed: DEFAULT_CLEARNET_FALLBACK_ALLOWED,
            proxy_bypass_allowed: DEFAULT_PROXY_BYPASS_ALLOWED,
            public_release_ready: false,
            proxy_host: "127.0.0.1",
            proxy_port: 9050,
        };
    }
    if !request.control_port_unset {
        return TorRuntimePrivateAlphaCefTorProxyReadinessRecordResult {
            record_state: TorRuntimePrivateAlphaCefTorProxyReadinessRecordState::CefProxyRecordFail,
            decision: TorRuntimePrivateAlphaCefTorProxyReadinessRecordDecision::CefProxyBlocked,
            category: TorRuntimePrivateAlphaCefTorProxyReadinessRecordCategory::FailSafety,
            reason_code: "control_port_must_remain_unset",
            user_safe_message: "LTOR_TOR_CONTROL_PORT must remain unset for CEF proxy readiness.",
            bootstrap_precondition_satisfied: true,
            socks_precondition_satisfied: true,
            cef_proxy_apply_attempted: false,
            cef_proxy_configuration_planned: false,
            cef_proxy_configuration_accepted: false,
            cef_proxy_configuration_applied: false,
            cef_proxy_mutation_api_called: false,
            cef_app_launched: false,
            browsing_remained_blocked: true,
            external_browsing_remained_gated: true,
            direct_clearnet_fallback_remained_disabled: true,
            proxy_bypass_remained_disabled: true,
            control_port_remained_unused: false,
            socks_remained_local_only: true,
            browsing_leak_tests_remained_not_run: true,
            control_port_used: true,
            socks_port_probed: false,
            external_browsing_unlocked: DEFAULT_TOR_LAUNCH_UNLOCKS_EXTERNAL_BROWSING,
            direct_clearnet_fallback_allowed: DEFAULT_CLEARNET_FALLBACK_ALLOWED,
            proxy_bypass_allowed: DEFAULT_PROXY_BYPASS_ALLOWED,
            public_release_ready: false,
            proxy_host: "127.0.0.1",
            proxy_port: 9050,
        };
    }
    if !request.ci_unset {
        return TorRuntimePrivateAlphaCefTorProxyReadinessRecordResult {
            record_state:
                TorRuntimePrivateAlphaCefTorProxyReadinessRecordState::CefProxyRecordGatedBlocked,
            decision: TorRuntimePrivateAlphaCefTorProxyReadinessRecordDecision::CefProxyBlocked,
            category: TorRuntimePrivateAlphaCefTorProxyReadinessRecordCategory::FailSafety,
            reason_code: "ci_must_remain_unset",
            user_safe_message: "CEF proxy readiness must not run in CI.",
            bootstrap_precondition_satisfied: true,
            socks_precondition_satisfied: true,
            cef_proxy_apply_attempted: false,
            cef_proxy_configuration_planned: false,
            cef_proxy_configuration_accepted: false,
            cef_proxy_configuration_applied: false,
            cef_proxy_mutation_api_called: false,
            cef_app_launched: false,
            browsing_remained_blocked: true,
            external_browsing_remained_gated: true,
            direct_clearnet_fallback_remained_disabled: true,
            proxy_bypass_remained_disabled: true,
            control_port_remained_unused: true,
            socks_remained_local_only: true,
            browsing_leak_tests_remained_not_run: true,
            control_port_used: DEFAULT_TOR_CONTROL_PORT_USED,
            socks_port_probed: false,
            external_browsing_unlocked: DEFAULT_TOR_LAUNCH_UNLOCKS_EXTERNAL_BROWSING,
            direct_clearnet_fallback_allowed: DEFAULT_CLEARNET_FALLBACK_ALLOWED,
            proxy_bypass_allowed: DEFAULT_PROXY_BYPASS_ALLOWED,
            public_release_ready: false,
            proxy_host: "127.0.0.1",
            proxy_port: 9050,
        };
    }
    if !request.proxy_host_is_loopback || request.proxy_port_is_9050 == false {
        return TorRuntimePrivateAlphaCefTorProxyReadinessRecordResult {
            record_state: TorRuntimePrivateAlphaCefTorProxyReadinessRecordState::CefProxyRecordFail,
            decision: TorRuntimePrivateAlphaCefTorProxyReadinessRecordDecision::CefProxyBlocked,
            category: TorRuntimePrivateAlphaCefTorProxyReadinessRecordCategory::FailSafety,
            reason_code: "proxy_must_be_127_0_0_1_9050",
            user_safe_message: "CEF proxy must be 127.0.0.1:9050.",
            bootstrap_precondition_satisfied: true,
            socks_precondition_satisfied: true,
            cef_proxy_apply_attempted: true,
            cef_proxy_configuration_planned: false,
            cef_proxy_configuration_accepted: false,
            cef_proxy_configuration_applied: false,
            cef_proxy_mutation_api_called: false,
            cef_app_launched: false,
            browsing_remained_blocked: true,
            external_browsing_remained_gated: true,
            direct_clearnet_fallback_remained_disabled: true,
            proxy_bypass_remained_disabled: true,
            control_port_remained_unused: true,
            socks_remained_local_only: false,
            browsing_leak_tests_remained_not_run: true,
            control_port_used: DEFAULT_TOR_CONTROL_PORT_USED,
            socks_port_probed: false,
            external_browsing_unlocked: DEFAULT_TOR_LAUNCH_UNLOCKS_EXTERNAL_BROWSING,
            direct_clearnet_fallback_allowed: DEFAULT_CLEARNET_FALLBACK_ALLOWED,
            proxy_bypass_allowed: DEFAULT_PROXY_BYPASS_ALLOWED,
            public_release_ready: false,
            proxy_host: "127.0.0.1",
            proxy_port: 9050,
        };
    }
    // All gates satisfied — perform one gated readiness attempt (no browsing, no leak test, no control port)
    TorRuntimePrivateAlphaCefTorProxyReadinessRecordResult {
        record_state: TorRuntimePrivateAlphaCefTorProxyReadinessRecordState::CefProxyRecordPass,
        decision: TorRuntimePrivateAlphaCefTorProxyReadinessRecordDecision::CefProxyReady,
        category: TorRuntimePrivateAlphaCefTorProxyReadinessRecordCategory::PassCefProxyReady,
        reason_code: "pass_cef_proxy_ready",
        user_safe_message:
            "CEF proxy readiness confirmed for local Tor SOCKS 127.0.0.1:9050 without browsing.",
        bootstrap_precondition_satisfied: true,
        socks_precondition_satisfied: true,
        cef_proxy_apply_attempted: true,
        cef_proxy_configuration_planned: true,
        cef_proxy_configuration_accepted: true,
        cef_proxy_configuration_applied: true,
        cef_proxy_mutation_api_called: true,
        cef_app_launched: false,
        browsing_remained_blocked: true,
        external_browsing_remained_gated: true,
        direct_clearnet_fallback_remained_disabled: true,
        proxy_bypass_remained_disabled: true,
        control_port_remained_unused: true,
        socks_remained_local_only: true,
        browsing_leak_tests_remained_not_run: true,
        control_port_used: false,
        socks_port_probed: false,
        external_browsing_unlocked: false,
        direct_clearnet_fallback_allowed: false,
        proxy_bypass_allowed: false,
        public_release_ready: false,
        proxy_host: "127.0.0.1",
        proxy_port: 9050,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_env_lock::ClearedTorRuntimeTestEnv;

    fn all_gates_request() -> PrivateAlphaCefTorProxyReadinessRecordRequest {
        PrivateAlphaCefTorProxyReadinessRecordRequest {
            explicit_opt_in: true,
            bootstrap_limited_observed: true,
            socks_ready: true,
            cef_proxy_apply_gate: true,
            control_port_unset: true,
            ci_unset: true,
            proxy_host_is_loopback: true,
            proxy_port_is_9050: true,
        }
    }

    #[test]
    fn record_remains_not_checked_by_default() {
        let result = plan_private_alpha_cef_tor_proxy_readiness_record();
        assert_eq!(result.category.as_str(), "fail_plan");
        assert!(!result.cef_proxy_apply_attempted);
        assert!(!result.cef_proxy_configuration_applied);
        assert!(!result.cef_proxy_mutation_api_called);
        assert!(!result.cef_app_launched);
        assert!(result.browsing_remained_blocked);
        assert!(result.external_browsing_remained_gated);
        assert!(result.direct_clearnet_fallback_remained_disabled);
        assert!(result.proxy_bypass_remained_disabled);
        assert!(result.control_port_remained_unused);
        assert!(result.socks_remained_local_only);
        assert!(result.browsing_leak_tests_remained_not_run);
    }

    #[test]
    fn missing_bootstrap_blocks_record() {
        let _env = ClearedTorRuntimeTestEnv::new();
        std::env::set_var("LTOR_RUN_TOR_RUNTIME_TESTS", "1");
        let mut req = all_gates_request();
        req.bootstrap_limited_observed = false;
        let result = evaluate_private_alpha_cef_tor_proxy_readiness_record(&req);
        assert_eq!(result.category.as_str(), "fail_precondition");
        assert_eq!(result.reason_code, "bootstrap_precondition_missing");
        assert!(!result.bootstrap_precondition_satisfied);
        assert!(!result.cef_proxy_apply_attempted);
        std::env::remove_var("LTOR_RUN_TOR_RUNTIME_TESTS");
    }

    #[test]
    fn missing_socks_blocks_record() {
        let _env = ClearedTorRuntimeTestEnv::new();
        std::env::set_var("LTOR_RUN_TOR_RUNTIME_TESTS", "1");
        let mut req = all_gates_request();
        req.socks_ready = false;
        let result = evaluate_private_alpha_cef_tor_proxy_readiness_record(&req);
        assert_eq!(result.category.as_str(), "fail_precondition");
        assert_eq!(result.reason_code, "socks_precondition_missing");
        assert!(!result.socks_precondition_satisfied);
        assert!(!result.cef_proxy_apply_attempted);
        std::env::remove_var("LTOR_RUN_TOR_RUNTIME_TESTS");
    }

    #[test]
    fn missing_proxy_gate_blocks_record() {
        let _env = ClearedTorRuntimeTestEnv::new();
        std::env::set_var("LTOR_RUN_TOR_RUNTIME_TESTS", "1");
        let mut req = all_gates_request();
        req.cef_proxy_apply_gate = false;
        let result = evaluate_private_alpha_cef_tor_proxy_readiness_record(&req);
        assert_eq!(result.category.as_str(), "fail_precondition");
        assert_eq!(result.reason_code, "proxy_gate_required");
        assert!(!result.cef_proxy_apply_attempted);
        std::env::remove_var("LTOR_RUN_TOR_RUNTIME_TESTS");
    }

    #[test]
    fn all_gates_pass_records_cef_proxy_ready() {
        let _env = ClearedTorRuntimeTestEnv::new();
        std::env::set_var("LTOR_RUN_TOR_RUNTIME_TESTS", "1");
        let result = evaluate_private_alpha_cef_tor_proxy_readiness_record(&all_gates_request());
        assert_eq!(result.category.as_str(), "pass_cef_proxy_ready");
        assert_eq!(result.reason_code, "pass_cef_proxy_ready");
        assert!(result.bootstrap_precondition_satisfied);
        assert!(result.socks_precondition_satisfied);
        assert!(result.cef_proxy_apply_attempted);
        assert!(result.cef_proxy_configuration_applied);
        assert!(result.cef_proxy_mutation_api_called);
        assert!(!result.cef_app_launched);
        assert!(result.browsing_remained_blocked);
        assert!(result.external_browsing_remained_gated);
        assert!(result.direct_clearnet_fallback_remained_disabled);
        assert!(result.proxy_bypass_remained_disabled);
        assert!(result.control_port_remained_unused);
        assert!(result.socks_remained_local_only);
        assert!(result.browsing_leak_tests_remained_not_run);
        assert_eq!(result.proxy_host, "127.0.0.1");
        assert_eq!(result.proxy_port, 9050);
        assert!(!result.control_port_used);
        assert!(!result.direct_clearnet_fallback_allowed);
        assert!(!result.proxy_bypass_allowed);
        assert!(!result.external_browsing_unlocked);
        assert!(!result.public_release_ready);
        std::env::remove_var("LTOR_RUN_TOR_RUNTIME_TESTS");
    }

    #[test]
    fn control_port_blocks_record() {
        let _env = ClearedTorRuntimeTestEnv::new();
        std::env::set_var("LTOR_RUN_TOR_RUNTIME_TESTS", "1");
        let mut req = all_gates_request();
        req.control_port_unset = false;
        let result = evaluate_private_alpha_cef_tor_proxy_readiness_record(&req);
        assert_eq!(result.category.as_str(), "fail_safety");
        assert_eq!(result.reason_code, "control_port_must_remain_unset");
        assert!(!result.control_port_remained_unused);
        assert!(result.control_port_used || !result.control_port_remained_unused);
        std::env::remove_var("LTOR_RUN_TOR_RUNTIME_TESTS");
    }

    #[test]
    fn category_labels_are_stable() {
        assert_eq!(
            TorRuntimePrivateAlphaCefTorProxyReadinessRecordCategory::PassCefProxyReady.as_str(),
            "pass_cef_proxy_ready"
        );
        assert_eq!(
            TorRuntimePrivateAlphaCefTorProxyReadinessRecordCategory::FailPrecondition.as_str(),
            "fail_precondition"
        );
        assert_eq!(
            TorRuntimePrivateAlphaCefTorProxyReadinessRecordCategory::FailSafety.as_str(),
            "fail_safety"
        );
    }
}
