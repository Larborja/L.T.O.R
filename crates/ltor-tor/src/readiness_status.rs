//! Conservative Tor runtime readiness status (diagnostics/check-only).
//!
//! Aggregates planned Tor readiness, gating, opt-in launch, and CEF lock labels without
//! spawning Tor, connecting to Tor, applying CEF proxy settings, or unlocking browsing.

use ltor_core::{
    DEFAULT_CLEARNET_FALLBACK_ALLOWED, DEFAULT_NETWORK_VALIDATION_PERFORMED,
    DEFAULT_PROXY_BYPASS_ALLOWED, DEFAULT_TOR_DNS_LEAK_TEST_PERFORMED,
    DEFAULT_TOR_MANUAL_VALIDATION_REQUIRED, DEFAULT_TOR_OPT_IN_LAUNCH_CONNECT_ATTEMPTED,
    DEFAULT_TOR_OPT_IN_LAUNCH_CONTROL_PORT_USED, DEFAULT_TOR_OPT_IN_LAUNCH_SPAWN_ATTEMPTED,
    DEFAULT_TOR_READINESS_STATUS_CHECK_COMMAND,
    DEFAULT_TOR_READINESS_STATUS_COMMAND_DIAGNOSTICS_ONLY,
    DEFAULT_TOR_READINESS_STATUS_COMMAND_ENABLED,
};

use crate::{
    plan_tor_opt_in_launch_command, plan_tor_opt_in_local_launch, plan_tor_readiness_gated_runtime,
    plan_tor_runtime_manual_validation,
};

/// Planned Tor readiness status label (diagnostics only; no live readiness claim).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorRuntimeReadinessStatusState {
    Unknown,
    NotReady,
    ReadyLabelOnly,
    BlockedUntilReady,
    ManualValidationRequired,
    DiagnosticsOnly,
}

impl TorRuntimeReadinessStatusState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Unknown => "unknown",
            Self::NotReady => "not_ready",
            Self::ReadyLabelOnly => "ready_label_only",
            Self::BlockedUntilReady => "blocked_until_ready",
            Self::ManualValidationRequired => "manual_validation_required",
            Self::DiagnosticsOnly => "diagnostics_only",
        }
    }
}

/// Result from placeholder Tor readiness status evaluation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorRuntimeReadinessStatusPlaceholderResult {
    pub state: TorRuntimeReadinessStatusState,
    pub reason_code: &'static str,
    pub user_safe_message: &'static str,
    pub placeholder_only: bool,
    pub spawn_allowed: bool,
    pub connect_allowed: bool,
    pub external_browsing_unlocked: bool,
    pub cef_proxy_apply_allowed: bool,
    pub network_validation_performed: bool,
}

/// CI-safe Tor runtime readiness status diagnostics (no Tor spawn, no network).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorRuntimeReadinessStatusDiagnostics {
    pub tor_readiness_status_command_enabled: bool,
    pub tor_readiness_status_command_diagnostics_only: bool,
    pub tor_readiness_status_current_state: &'static str,
    pub tor_readiness_gate_enabled: bool,
    pub tor_readiness_required_for_cef_proxy: bool,
    pub tor_readiness_required_for_external_browsing: bool,
    pub tor_readiness_planned_state: &'static str,
    pub cef_proxy_apply_blocked_until_tor_ready: bool,
    pub external_browsing_blocked_until_tor_ready: bool,
    pub tor_opt_in_launch_disabled_by_default: bool,
    pub tor_opt_in_launch_command_disabled_by_default: bool,
    pub tor_manual_validation_plan_available: bool,
    pub tor_manual_validation_plan_phase: &'static str,
    pub tor_spawn_attempted: bool,
    pub tor_connect_attempted: bool,
    pub tor_control_port_used: bool,
    pub network_validation_performed: bool,
    pub dns_leak_test_performed: bool,
    pub direct_clearnet_fallback_allowed: bool,
    pub proxy_bypass_allowed: bool,
    pub manual_validation_required: bool,
    pub tor_readiness_status_check_command: &'static str,
}

impl TorRuntimeReadinessStatusDiagnostics {
    pub fn scaffold_defaults() -> Self {
        plan_tor_runtime_readiness_status()
    }

    pub fn is_diagnostics_only_and_inert(&self) -> bool {
        self.tor_readiness_status_command_enabled
            && self.tor_readiness_status_command_diagnostics_only
            && !self.tor_spawn_attempted
            && !self.tor_connect_attempted
            && !self.tor_control_port_used
            && !self.network_validation_performed
            && !self.dns_leak_test_performed
            && !self.direct_clearnet_fallback_allowed
            && !self.proxy_bypass_allowed
            && self.manual_validation_required
            && self.tor_opt_in_launch_disabled_by_default
            && self.tor_opt_in_launch_command_disabled_by_default
    }

    pub fn keeps_gates_and_locks_active(&self) -> bool {
        self.tor_readiness_gate_enabled
            && self.cef_proxy_apply_blocked_until_tor_ready
            && self.external_browsing_blocked_until_tor_ready
            && self.tor_readiness_required_for_cef_proxy
            && self.tor_readiness_required_for_external_browsing
    }
}

pub struct TorRuntimeReadinessStatusScaffold;

impl TorRuntimeReadinessStatusScaffold {
    pub fn evaluate_tor_readiness_status_placeholder() -> TorRuntimeReadinessStatusPlaceholderResult
    {
        blocked_result(
            TorRuntimeReadinessStatusState::DiagnosticsOnly,
            "tor_readiness_status_diagnostics_only",
            "Tor readiness status is diagnostics-only; does not claim live Tor readiness.",
        )
    }

    pub fn evaluate_tor_readiness_status_gate_placeholder(
    ) -> TorRuntimeReadinessStatusPlaceholderResult {
        blocked_result(
            TorRuntimeReadinessStatusState::BlockedUntilReady,
            "tor_readiness_gate_blocks_unlock",
            "CEF proxy apply and external browsing remain blocked until Tor readiness.",
        )
    }

    pub fn evaluate_tor_readiness_status_external_unlock_placeholder(
    ) -> TorRuntimeReadinessStatusPlaceholderResult {
        blocked_result(
            TorRuntimeReadinessStatusState::BlockedUntilReady,
            "tor_readiness_external_browsing_locked",
            "Readiness status does not unlock external browsing in this scaffold.",
        )
    }

    pub fn evaluate_tor_readiness_status_network_validation_placeholder(
    ) -> TorRuntimeReadinessStatusPlaceholderResult {
        blocked_result(
            TorRuntimeReadinessStatusState::ManualValidationRequired,
            "tor_readiness_network_validation_deferred",
            "No DNS/network/leak validation is performed by the readiness status command.",
        )
    }
}

fn blocked_result(
    state: TorRuntimeReadinessStatusState,
    reason_code: &'static str,
    user_safe_message: &'static str,
) -> TorRuntimeReadinessStatusPlaceholderResult {
    TorRuntimeReadinessStatusPlaceholderResult {
        state,
        reason_code,
        user_safe_message,
        placeholder_only: true,
        spawn_allowed: false,
        connect_allowed: false,
        external_browsing_unlocked: false,
        cef_proxy_apply_allowed: false,
        network_validation_performed: false,
    }
}

fn resolve_status_state(
    gate: &crate::TorReadinessGatedRuntimeDiagnostics,
    manual_plan: &crate::TorRuntimeManualValidationPlanDiagnostics,
) -> TorRuntimeReadinessStatusState {
    if gate.manual_validation_required {
        return TorRuntimeReadinessStatusState::ManualValidationRequired;
    }
    if gate.cef_proxy_apply_blocked_until_tor_ready
        && gate.external_navigation_blocked_until_tor_ready
    {
        return TorRuntimeReadinessStatusState::BlockedUntilReady;
    }
    if manual_plan.tor_manual_validation_plan_phase == "documented_only" {
        return TorRuntimeReadinessStatusState::DiagnosticsOnly;
    }
    if gate.tor_readiness_current_state == "not_ready" {
        return TorRuntimeReadinessStatusState::NotReady;
    }
    TorRuntimeReadinessStatusState::Unknown
}

/// Plans conservative Tor runtime readiness status labels without spawning or connecting.
pub fn plan_tor_runtime_readiness_status() -> TorRuntimeReadinessStatusDiagnostics {
    let gate = plan_tor_readiness_gated_runtime();
    let local_launch = plan_tor_opt_in_local_launch();
    let launch_command = plan_tor_opt_in_launch_command();
    let manual_plan = plan_tor_runtime_manual_validation();
    let status_state = resolve_status_state(&gate, &manual_plan);

    TorRuntimeReadinessStatusDiagnostics {
        tor_readiness_status_command_enabled: DEFAULT_TOR_READINESS_STATUS_COMMAND_ENABLED,
        tor_readiness_status_command_diagnostics_only:
            DEFAULT_TOR_READINESS_STATUS_COMMAND_DIAGNOSTICS_ONLY,
        tor_readiness_status_current_state: status_state.as_str(),
        tor_readiness_gate_enabled: gate.tor_readiness_gate_enabled,
        tor_readiness_required_for_cef_proxy: gate.tor_readiness_required_for_cef_proxy,
        tor_readiness_required_for_external_browsing: gate
            .tor_readiness_required_for_external_browsing,
        tor_readiness_planned_state: gate.tor_readiness_current_state,
        cef_proxy_apply_blocked_until_tor_ready: gate.cef_proxy_apply_blocked_until_tor_ready,
        external_browsing_blocked_until_tor_ready: gate.external_navigation_blocked_until_tor_ready,
        tor_opt_in_launch_disabled_by_default: !local_launch.tor_local_launch_enabled_by_default,
        tor_opt_in_launch_command_disabled_by_default: !launch_command
            .tor_opt_in_launch_command_enabled_by_default,
        tor_manual_validation_plan_available: manual_plan.tor_manual_validation_plan_enabled,
        tor_manual_validation_plan_phase: manual_plan.tor_manual_validation_plan_phase,
        tor_spawn_attempted: DEFAULT_TOR_OPT_IN_LAUNCH_SPAWN_ATTEMPTED,
        tor_connect_attempted: DEFAULT_TOR_OPT_IN_LAUNCH_CONNECT_ATTEMPTED,
        tor_control_port_used: DEFAULT_TOR_OPT_IN_LAUNCH_CONTROL_PORT_USED,
        network_validation_performed: DEFAULT_NETWORK_VALIDATION_PERFORMED,
        dns_leak_test_performed: DEFAULT_TOR_DNS_LEAK_TEST_PERFORMED,
        direct_clearnet_fallback_allowed: DEFAULT_CLEARNET_FALLBACK_ALLOWED,
        proxy_bypass_allowed: DEFAULT_PROXY_BYPASS_ALLOWED,
        manual_validation_required: DEFAULT_TOR_MANUAL_VALIDATION_REQUIRED,
        tor_readiness_status_check_command: DEFAULT_TOR_READINESS_STATUS_CHECK_COMMAND,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn readiness_status_remains_diagnostics_only_and_inert() {
        let status = TorRuntimeReadinessStatusDiagnostics::scaffold_defaults();
        assert!(status.is_diagnostics_only_and_inert());
        assert!(status.keeps_gates_and_locks_active());
        assert!(status.tor_readiness_status_command_enabled);
        assert!(status.tor_readiness_status_command_diagnostics_only);
        assert!(!status.tor_spawn_attempted);
        assert!(!status.tor_connect_attempted);
        assert!(!status.tor_control_port_used);
        assert!(!status.network_validation_performed);
        assert!(!status.dns_leak_test_performed);
        assert!(!status.direct_clearnet_fallback_allowed);
        assert!(!status.proxy_bypass_allowed);
        assert!(status.manual_validation_required);
        assert!(status.tor_opt_in_launch_disabled_by_default);
        assert!(status.tor_opt_in_launch_command_disabled_by_default);
        assert!(status.tor_manual_validation_plan_available);
        assert_eq!(status.tor_readiness_planned_state, "not_ready");
        assert_eq!(
            status.tor_readiness_status_check_command,
            "tor-runtime-readiness-status-check"
        );
    }

    #[test]
    fn readiness_status_placeholder_evaluators_block_unlock_and_network() {
        let status = TorRuntimeReadinessStatusScaffold::evaluate_tor_readiness_status_placeholder();
        assert!(!status.spawn_allowed);
        assert!(!status.connect_allowed);

        let gate =
            TorRuntimeReadinessStatusScaffold::evaluate_tor_readiness_status_gate_placeholder();
        assert!(!gate.cef_proxy_apply_allowed);
        assert!(!gate.external_browsing_unlocked);

        let unlock =
            TorRuntimeReadinessStatusScaffold::evaluate_tor_readiness_status_external_unlock_placeholder();
        assert!(!unlock.external_browsing_unlocked);

        let network =
            TorRuntimeReadinessStatusScaffold::evaluate_tor_readiness_status_network_validation_placeholder(
            );
        assert!(!network.network_validation_performed);
    }
}
