//! Private-alpha Tor SOCKS readiness batch — planning only, no live probe.
//!
//! SOCKS readiness is **not** browsing, **not** anonymity validation, **not** leak testing,
//! and **not** public-release readiness. It only checks whether a repo-owned, gated Tor
//! process can expose the expected local SOCKS endpoint (`127.0.0.1:9050`) after bootstrap.
//!
//! Default/CI/test paths never connect, never open sockets, never use DNS/HTTP/WebRTC/CEF,
//! never query control port, never unlock browsing, and never add proxy bypass/clearnet fallback.

use ltor_core::{
    DEFAULT_CEF_PROXY_APPLY_PERFORMED, DEFAULT_CLEARNET_FALLBACK_ALLOWED,
    DEFAULT_PROXY_BYPASS_ALLOWED, DEFAULT_TOR_CONTROL_PORT_QUERIED, DEFAULT_TOR_CONTROL_PORT_USED,
    DEFAULT_TOR_LAUNCH_UNLOCKS_EXTERNAL_BROWSING, DEFAULT_TOR_SOCKS_PORT_PROBED,
};

use crate::tor_runtime_tests_enabled;

/// SOCKS readiness scaffold state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorRuntimePrivateAlphaSocksReadinessState {
    SocksReadinessNotChecked,
    BootstrapPreconditionMissing,
    BootstrapPreconditionSatisfied,
    SocksEndpointPlanned,
    SocksReadinessCheckDeferred,
    SocksProbeGatedBlocked,
    LiveSocksProbeNotPerformed,
}

impl TorRuntimePrivateAlphaSocksReadinessState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::SocksReadinessNotChecked => "socks_readiness_not_checked",
            Self::BootstrapPreconditionMissing => "bootstrap_precondition_missing",
            Self::BootstrapPreconditionSatisfied => "bootstrap_precondition_satisfied",
            Self::SocksEndpointPlanned => "socks_endpoint_planned",
            Self::SocksReadinessCheckDeferred => "socks_readiness_check_deferred",
            Self::SocksProbeGatedBlocked => "socks_probe_gated_blocked",
            Self::LiveSocksProbeNotPerformed => "live_socks_probe_not_performed",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorRuntimePrivateAlphaSocksReadinessDecision {
    BootstrapPreconditionRequired,
    SocksProbeBlocked,
    SocksReadinessScaffoldOnly,
    LiveProbeDeferred,
}

impl TorRuntimePrivateAlphaSocksReadinessDecision {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::BootstrapPreconditionRequired => "bootstrap_precondition_required",
            Self::SocksProbeBlocked => "socks_probe_blocked",
            Self::SocksReadinessScaffoldOnly => "socks_readiness_scaffold_only",
            Self::LiveProbeDeferred => "live_probe_deferred",
        }
    }
}

/// Request used only to *plan* SOCKS readiness. Never probes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrivateAlphaSocksReadinessPlanRequest {
    pub explicit_opt_in: bool,
    pub bootstrap_limited_observed: bool,
    pub live_socks_probe_gate: bool,
    pub control_port_unset: bool,
    pub cef_proxy_apply_env_unset: bool,
}

/// Result of evaluating SOCKS readiness plan without network.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorRuntimePrivateAlphaSocksReadinessPlanResult {
    pub readiness_state: TorRuntimePrivateAlphaSocksReadinessState,
    pub decision: TorRuntimePrivateAlphaSocksReadinessDecision,
    pub reason_code: &'static str,
    pub user_safe_message: &'static str,
    pub socks_readiness_planned: bool,
    pub live_socks_probe_performed: bool,
    pub socks_endpoint_planned: &'static str,
    pub bootstrap_precondition_satisfied: bool,
    pub bootstrap_precondition_required: bool,
    pub control_port_used: bool,
    pub socks_port_probed: bool,
    pub cef_proxy_apply_performed: bool,
    pub external_browsing_unlocked: bool,
    pub proxy_bypass_allowed: bool,
    pub direct_clearnet_fallback_allowed: bool,
    pub public_release_ready: bool,
}

/// CI-safe diagnostics for SOCKS readiness scaffold.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorRuntimePrivateAlphaSocksReadinessScaffoldDiagnostics {
    pub tor_private_alpha_socks_readiness_enabled: bool,
    pub tor_private_alpha_socks_readiness_scaffold_only: bool,
    pub tor_private_alpha_socks_readiness_state: &'static str,
    pub tor_private_alpha_socks_readiness_decision: &'static str,
    pub tor_private_alpha_socks_readiness_bootstrap_precondition_required: bool,
    pub tor_private_alpha_socks_readiness_live_probe_performed: bool,
    pub tor_private_alpha_socks_readiness_socks_endpoint_planned: &'static str,
    pub tor_private_alpha_socks_readiness_check_command: &'static str,
    pub tor_private_alpha_socks_readiness_doc: &'static str,
    pub tor_private_alpha_socks_readiness_socks_port_probed: bool,
    pub tor_control_port_used: bool,
    pub tor_control_port_queried: bool,
    pub tor_socks_port_probed: bool,
    pub cef_proxy_apply_performed: bool,
    pub external_browsing_unlocked: bool,
    pub direct_clearnet_fallback_allowed: bool,
    pub proxy_bypass_allowed: bool,
    pub public_release_ready: bool,
}

impl TorRuntimePrivateAlphaSocksReadinessScaffoldDiagnostics {
    pub fn scaffold_defaults() -> Self {
        plan_tor_runtime_private_alpha_socks_readiness_scaffold()
    }

    pub fn is_socks_readiness_scaffold_inert_by_default(&self) -> bool {
        self.tor_private_alpha_socks_readiness_enabled
            && self.tor_private_alpha_socks_readiness_scaffold_only
            && !self.tor_private_alpha_socks_readiness_live_probe_performed
            && self.tor_private_alpha_socks_readiness_bootstrap_precondition_required
            && !self.tor_socks_port_probed
            && !self.tor_control_port_used
            && !self.tor_control_port_queried
            && !self.cef_proxy_apply_performed
            && !self.external_browsing_unlocked
            && !self.direct_clearnet_fallback_allowed
            && !self.proxy_bypass_allowed
            && !self.public_release_ready
            && self.tor_private_alpha_socks_readiness_socks_endpoint_planned == "127.0.0.1:9050"
    }

    pub fn does_not_probe_or_use_network(&self) -> bool {
        !self.tor_private_alpha_socks_readiness_live_probe_performed
            && !self.tor_socks_port_probed
            && !self.tor_control_port_used
            && !self.cef_proxy_apply_performed
            && !self.external_browsing_unlocked
    }
}

fn blocked_result(
    state: TorRuntimePrivateAlphaSocksReadinessState,
    decision: TorRuntimePrivateAlphaSocksReadinessDecision,
    reason_code: &'static str,
    message: &'static str,
    planned: bool,
    endpoint: &'static str,
    precondition_satisfied: bool,
) -> TorRuntimePrivateAlphaSocksReadinessPlanResult {
    TorRuntimePrivateAlphaSocksReadinessPlanResult {
        readiness_state: state,
        decision,
        reason_code,
        user_safe_message: message,
        socks_readiness_planned: planned,
        live_socks_probe_performed: false,
        socks_endpoint_planned: endpoint,
        bootstrap_precondition_satisfied: precondition_satisfied,
        bootstrap_precondition_required: true,
        control_port_used: DEFAULT_TOR_CONTROL_PORT_USED,
        socks_port_probed: DEFAULT_TOR_SOCKS_PORT_PROBED,
        cef_proxy_apply_performed: DEFAULT_CEF_PROXY_APPLY_PERFORMED,
        external_browsing_unlocked: DEFAULT_TOR_LAUNCH_UNLOCKS_EXTERNAL_BROWSING,
        proxy_bypass_allowed: DEFAULT_PROXY_BYPASS_ALLOWED,
        direct_clearnet_fallback_allowed: DEFAULT_CLEARNET_FALLBACK_ALLOWED,
        public_release_ready: false,
    }
}

/// Evaluates whether SOCKS readiness may be *planned*. Never probes.
pub fn evaluate_private_alpha_socks_readiness_plan(
    request: &PrivateAlphaSocksReadinessPlanRequest,
) -> TorRuntimePrivateAlphaSocksReadinessPlanResult {
    if !request.explicit_opt_in || !tor_runtime_tests_enabled() {
        return blocked_result(
            TorRuntimePrivateAlphaSocksReadinessState::SocksProbeGatedBlocked,
            TorRuntimePrivateAlphaSocksReadinessDecision::SocksProbeBlocked,
            "explicit_opt_in_required",
            "SOCKS readiness planning requires LTOR_RUN_TOR_RUNTIME_TESTS=1 and explicit opt-in.",
            false,
            "127.0.0.1:9050",
            false,
        );
    }
    if !request.bootstrap_limited_observed {
        return blocked_result(
            TorRuntimePrivateAlphaSocksReadinessState::BootstrapPreconditionMissing,
            TorRuntimePrivateAlphaSocksReadinessDecision::BootstrapPreconditionRequired,
            "bootstrap_precondition_missing",
            "SOCKS readiness is only allowed after pass_limited_bootstrap_observed.",
            false,
            "127.0.0.1:9050",
            false,
        );
    }
    if !request.control_port_unset {
        return blocked_result(
            TorRuntimePrivateAlphaSocksReadinessState::SocksProbeGatedBlocked,
            TorRuntimePrivateAlphaSocksReadinessDecision::SocksProbeBlocked,
            "control_port_must_remain_unset",
            "LTOR_TOR_CONTROL_PORT must remain unset for SOCKS readiness.",
            false,
            "127.0.0.1:9050",
            true,
        );
    }
    if !request.cef_proxy_apply_env_unset {
        return blocked_result(
            TorRuntimePrivateAlphaSocksReadinessState::SocksProbeGatedBlocked,
            TorRuntimePrivateAlphaSocksReadinessDecision::SocksProbeBlocked,
            "cef_proxy_apply_env_must_remain_unset",
            "CEF proxy apply must remain unset during SOCKS readiness.",
            false,
            "127.0.0.1:9050",
            true,
        );
    }
    if !request.live_socks_probe_gate {
        // Planned only, live probe still deferred to human-attended record branch
        return blocked_result(
            TorRuntimePrivateAlphaSocksReadinessState::SocksReadinessCheckDeferred,
            TorRuntimePrivateAlphaSocksReadinessDecision::LiveProbeDeferred,
            "socks_readiness_check_deferred",
            "SOCKS readiness is planned; live probe remains deferred to human-attended record.",
            true,
            "127.0.0.1:9050",
            true,
        );
    }
    // All gates for planning satisfied; live probe still not performed on this batch branch
    TorRuntimePrivateAlphaSocksReadinessPlanResult {
        readiness_state: TorRuntimePrivateAlphaSocksReadinessState::SocksEndpointPlanned,
        decision: TorRuntimePrivateAlphaSocksReadinessDecision::SocksReadinessScaffoldOnly,
        reason_code: "socks_endpoint_planned_live_probe_not_performed",
        user_safe_message:
            "SOCKS endpoint 127.0.0.1:9050 is planned; live SOCKS probe not performed on this branch.",
        socks_readiness_planned: true,
        live_socks_probe_performed: false,
        socks_endpoint_planned: "127.0.0.1:9050",
        bootstrap_precondition_satisfied: true,
        bootstrap_precondition_required: true,
        control_port_used: false,
        socks_port_probed: false,
        cef_proxy_apply_performed: false,
        external_browsing_unlocked: false,
        proxy_bypass_allowed: false,
        direct_clearnet_fallback_allowed: false,
        public_release_ready: false,
    }
}

/// Plans SOCKS readiness scaffold diagnostics. Never probes.
pub fn plan_tor_runtime_private_alpha_socks_readiness_scaffold(
) -> TorRuntimePrivateAlphaSocksReadinessScaffoldDiagnostics {
    TorRuntimePrivateAlphaSocksReadinessScaffoldDiagnostics {
        tor_private_alpha_socks_readiness_enabled: true,
        tor_private_alpha_socks_readiness_scaffold_only: true,
        tor_private_alpha_socks_readiness_state:
            TorRuntimePrivateAlphaSocksReadinessState::LiveSocksProbeNotPerformed.as_str(),
        tor_private_alpha_socks_readiness_decision:
            TorRuntimePrivateAlphaSocksReadinessDecision::SocksReadinessScaffoldOnly.as_str(),
        tor_private_alpha_socks_readiness_bootstrap_precondition_required: true,
        tor_private_alpha_socks_readiness_live_probe_performed: false,
        tor_private_alpha_socks_readiness_socks_endpoint_planned: "127.0.0.1:9050",
        tor_private_alpha_socks_readiness_check_command:
            "private-alpha-tor-socks-readiness-batch-check",
        tor_private_alpha_socks_readiness_doc: "docs/private-alpha-tor-socks-readiness-batch.md",
        tor_private_alpha_socks_readiness_socks_port_probed: false,
        tor_control_port_used: DEFAULT_TOR_CONTROL_PORT_USED,
        tor_control_port_queried: DEFAULT_TOR_CONTROL_PORT_QUERIED,
        tor_socks_port_probed: DEFAULT_TOR_SOCKS_PORT_PROBED,
        cef_proxy_apply_performed: DEFAULT_CEF_PROXY_APPLY_PERFORMED,
        external_browsing_unlocked: DEFAULT_TOR_LAUNCH_UNLOCKS_EXTERNAL_BROWSING,
        direct_clearnet_fallback_allowed: DEFAULT_CLEARNET_FALLBACK_ALLOWED,
        proxy_bypass_allowed: DEFAULT_PROXY_BYPASS_ALLOWED,
        public_release_ready: false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_env_lock::ClearedTorRuntimeTestEnv;

    fn all_gates_request(bootstrap_observed: bool) -> PrivateAlphaSocksReadinessPlanRequest {
        PrivateAlphaSocksReadinessPlanRequest {
            explicit_opt_in: true,
            bootstrap_limited_observed: bootstrap_observed,
            live_socks_probe_gate: false,
            control_port_unset: true,
            cef_proxy_apply_env_unset: true,
        }
    }

    #[test]
    fn socks_readiness_scaffold_remains_inert_by_default() {
        let diagnostics = plan_tor_runtime_private_alpha_socks_readiness_scaffold();
        assert!(diagnostics.is_socks_readiness_scaffold_inert_by_default());
        assert!(diagnostics.does_not_probe_or_use_network());
        assert!(!diagnostics.tor_private_alpha_socks_readiness_live_probe_performed);
        assert!(!diagnostics.tor_socks_port_probed);
        assert!(!diagnostics.tor_control_port_used);
        assert!(!diagnostics.cef_proxy_apply_performed);
        assert!(!diagnostics.external_browsing_unlocked);
        assert_eq!(
            diagnostics.tor_private_alpha_socks_readiness_socks_endpoint_planned,
            "127.0.0.1:9050"
        );
        assert_eq!(
            diagnostics.tor_private_alpha_socks_readiness_check_command,
            "private-alpha-tor-socks-readiness-batch-check"
        );
    }

    #[test]
    fn missing_opt_in_blocks_socks_plan() {
        let _env = ClearedTorRuntimeTestEnv::new();
        let result = evaluate_private_alpha_socks_readiness_plan(&all_gates_request(true));
        assert!(!result.socks_readiness_planned);
        assert!(!result.live_socks_probe_performed);
        assert_eq!(result.reason_code, "explicit_opt_in_required");
        assert!(!result.control_port_used);
        assert!(!result.socks_port_probed);
    }

    #[test]
    fn bootstrap_precondition_missing_blocks_socks() {
        let _env = ClearedTorRuntimeTestEnv::new();
        std::env::set_var("LTOR_RUN_TOR_RUNTIME_TESTS", "1");
        let result = evaluate_private_alpha_socks_readiness_plan(&all_gates_request(false));
        assert!(!result.socks_readiness_planned);
        assert_eq!(result.reason_code, "bootstrap_precondition_missing");
        assert!(!result.bootstrap_precondition_satisfied);
        assert!(!result.live_socks_probe_performed);
        assert!(!result.socks_port_probed);
        assert!(!result.control_port_used);
        std::env::remove_var("LTOR_RUN_TOR_RUNTIME_TESTS");
    }

    #[test]
    fn bootstrap_precondition_satisfied_allows_planned_but_not_probe() {
        let _env = ClearedTorRuntimeTestEnv::new();
        std::env::set_var("LTOR_RUN_TOR_RUNTIME_TESTS", "1");
        let result = evaluate_private_alpha_socks_readiness_plan(&all_gates_request(true));
        assert!(result.socks_readiness_planned);
        assert!(!result.live_socks_probe_performed);
        assert!(result.bootstrap_precondition_satisfied);
        assert_eq!(result.socks_endpoint_planned, "127.0.0.1:9050");
        assert_eq!(result.reason_code, "socks_readiness_check_deferred");
        assert!(!result.socks_port_probed);
        assert!(!result.control_port_used);
        assert!(!result.cef_proxy_apply_performed);
        assert!(!result.external_browsing_unlocked);
        std::env::remove_var("LTOR_RUN_TOR_RUNTIME_TESTS");
    }

    #[test]
    fn live_probe_gate_still_does_not_perform_probe_on_batch_branch() {
        let _env = ClearedTorRuntimeTestEnv::new();
        std::env::set_var("LTOR_RUN_TOR_RUNTIME_TESTS", "1");
        let mut request = all_gates_request(true);
        request.live_socks_probe_gate = true;
        let result = evaluate_private_alpha_socks_readiness_plan(&request);
        assert!(result.socks_readiness_planned);
        assert!(!result.live_socks_probe_performed);
        assert_eq!(
            result.reason_code,
            "socks_endpoint_planned_live_probe_not_performed"
        );
        assert!(!result.socks_port_probed);
        assert!(!result.control_port_used);
        std::env::remove_var("LTOR_RUN_TOR_RUNTIME_TESTS");
    }

    #[test]
    fn control_port_set_is_denied_even_when_bootstrap_satisfied() {
        let _env = ClearedTorRuntimeTestEnv::new();
        std::env::set_var("LTOR_RUN_TOR_RUNTIME_TESTS", "1");
        let mut request = all_gates_request(true);
        request.control_port_unset = false;
        let result = evaluate_private_alpha_socks_readiness_plan(&request);
        assert_eq!(result.reason_code, "control_port_must_remain_unset");
        assert!(!result.live_socks_probe_performed);
        assert!(!result.control_port_used);
        std::env::remove_var("LTOR_RUN_TOR_RUNTIME_TESTS");
    }

    #[test]
    fn socks_readiness_never_uses_network_apis() {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/src/private_alpha_tor_socks_readiness_scaffold.rs"
        );
        let code = std::fs::read_to_string(path).expect("scaffold source");
        let tcp = concat!("Tcp", "Stream");
        let udp = concat!("Udp", "Socket");
        let net = concat!("std::", "net");
        assert!(!code.contains(tcp), "scaffold must not use Tcp Stream");
        assert!(!code.contains(udp), "scaffold must not use Udp Socket");
        assert!(!code.contains(net), "scaffold must not use std net");
        let req = concat!("req", "west");
        let hyp = concat!("hyp", "er");
        assert!(
            !code.contains(req) && !code.contains(hyp),
            "scaffold must not use HTTP"
        );
    }

    #[test]
    fn socks_readiness_never_touches_cef_or_browsing() {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/src/private_alpha_tor_socks_readiness_scaffold.rs"
        );
        let code = std::fs::read_to_string(path).expect("scaffold source");
        let lower = code.to_ascii_lowercase();
        let needle1 = concat!("cef_proxy_apply_performed", ": true");
        let needle2 = concat!("external_browsing_unlocked", ": true");
        assert!(!lower.contains(needle1));
        assert!(!lower.contains(needle2));
    }

    #[test]
    fn socks_state_labels_are_stable() {
        assert_eq!(
            TorRuntimePrivateAlphaSocksReadinessState::SocksReadinessNotChecked.as_str(),
            "socks_readiness_not_checked"
        );
        assert_eq!(
            TorRuntimePrivateAlphaSocksReadinessState::BootstrapPreconditionMissing.as_str(),
            "bootstrap_precondition_missing"
        );
        assert_eq!(
            TorRuntimePrivateAlphaSocksReadinessState::SocksEndpointPlanned.as_str(),
            "socks_endpoint_planned"
        );
    }
}
