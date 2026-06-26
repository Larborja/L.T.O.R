//! Conservative Tor runtime manual validation plan (labels/diagnostics only).
//!
//! Documents the local-only private-alpha validation path for future Tor launch and
//! readiness checks. Does **not** spawn Tor, connect to Tor, apply CEF proxy settings,
//! unlock external browsing, or perform DNS/network/leak tests.

use ltor_core::{
    DEFAULT_CEF_PROXY_APPLY_BLOCKED_UNTIL_TOR_READY, DEFAULT_CEF_TOR_PROXY_LIVE_APPLY_ENABLED,
    DEFAULT_CLEARNET_FALLBACK_ALLOWED, DEFAULT_EXTERNAL_NAVIGATION_BLOCKED_UNTIL_TOR_READY,
    DEFAULT_NETWORK_VALIDATION_PERFORMED, DEFAULT_PROXY_BYPASS_ALLOWED, DEFAULT_TOR_BINARY_BUNDLED,
    DEFAULT_TOR_LOCAL_LAUNCH_ENABLED_BY_DEFAULT, DEFAULT_TOR_MANUAL_VALIDATION_PLAN_CHECK_COMMAND,
    DEFAULT_TOR_MANUAL_VALIDATION_PLAN_DOC, DEFAULT_TOR_MANUAL_VALIDATION_PLAN_ENABLED,
    DEFAULT_TOR_OPT_IN_LAUNCH_BINARY_ENV_LABEL,
    DEFAULT_TOR_OPT_IN_LAUNCH_COMMAND_ENABLED_BY_DEFAULT,
    DEFAULT_TOR_OPT_IN_LAUNCH_CONNECT_ATTEMPTED, DEFAULT_TOR_OPT_IN_LAUNCH_CONTROL_PORT_USED,
    DEFAULT_TOR_OPT_IN_LAUNCH_ENV_GATE_LABEL, DEFAULT_TOR_OPT_IN_LAUNCH_SPAWN_ATTEMPTED,
};

use crate::{
    detect_passive_tor_configuration, plan_cef_tor_proxy_settings, plan_tor_opt_in_launch_command,
    plan_tor_opt_in_local_launch, plan_tor_readiness_gated_runtime, safe_tor_binary_path_label,
    tor_runtime_tests_enabled, SocksProxyConfig, TorRuntimeEnvConfig,
};

/// Manual validation plan phase (planning labels only; no live validation).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorRuntimeManualValidationPhase {
    /// Default — plan documented; no manual validation performed by scaffold.
    DocumentedOnly,
    /// Env labels may be present locally; still no spawn/connect in this scaffold.
    EnvLabelsPresentPlanningOnly,
    /// Reserved for future explicit private-alpha manual pass; inactive in locked scaffold.
    PrivateAlphaManualPassDeferred,
    Unknown,
}

impl TorRuntimeManualValidationPhase {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::DocumentedOnly => "documented_only",
            Self::EnvLabelsPresentPlanningOnly => "env_labels_present_planning_only",
            Self::PrivateAlphaManualPassDeferred => "private_alpha_manual_pass_deferred",
            Self::Unknown => "unknown",
        }
    }
}

/// CI-safe manual validation plan diagnostics (labels only; no Tor spawn, no network).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorRuntimeManualValidationPlanDiagnostics {
    pub tor_manual_validation_plan_enabled: bool,
    pub tor_manual_validation_plan_phase: &'static str,
    pub tor_manual_validation_plan_doc: &'static str,
    pub tor_manual_validation_plan_check_command: &'static str,
    pub tor_manual_validation_required: bool,
    pub tor_binary_bundled: bool,
    pub tor_binary_path_label: &'static str,
    pub tor_runtime_tests_opt_in_enabled: bool,
    pub tor_spawn_in_default_runtime: bool,
    pub tor_connect_attempted: bool,
    pub tor_control_port_used: bool,
    pub network_validation_performed: bool,
    pub dns_leak_validation_deferred: bool,
    pub tor_readiness_gate_enabled: bool,
    pub tor_readiness_current_state: &'static str,
    pub cef_proxy_live_apply_enabled: bool,
    pub cef_proxy_apply_blocked_until_tor_ready: bool,
    pub external_navigation_blocked_until_tor_ready: bool,
    pub external_browsing_unlocked: bool,
    pub direct_clearnet_fallback_allowed: bool,
    pub proxy_bypass_allowed: bool,
    pub tor_local_launch_enabled_by_default: bool,
    pub tor_local_launch_state: &'static str,
    pub tor_opt_in_launch_command_enabled_by_default: bool,
    pub tor_opt_in_launch_command_state: &'static str,
    pub explicit_opt_in_env_gate_label: &'static str,
    pub tor_binary_env_label: &'static str,
}

impl TorRuntimeManualValidationPlanDiagnostics {
    pub fn scaffold_defaults() -> Self {
        plan_tor_runtime_manual_validation()
    }

    pub fn is_docs_and_diagnostics_only(&self) -> bool {
        self.tor_manual_validation_plan_enabled
            && !self.tor_spawn_in_default_runtime
            && !self.tor_connect_attempted
            && !self.tor_control_port_used
            && !self.network_validation_performed
            && !self.cef_proxy_live_apply_enabled
            && !self.external_browsing_unlocked
            && !self.direct_clearnet_fallback_allowed
            && !self.proxy_bypass_allowed
            && self.tor_manual_validation_required
            && self.dns_leak_validation_deferred
    }

    pub fn keeps_runtime_locked_by_default(&self) -> bool {
        !self.tor_local_launch_enabled_by_default
            && !self.tor_opt_in_launch_command_enabled_by_default
            && self.cef_proxy_apply_blocked_until_tor_ready
            && self.external_navigation_blocked_until_tor_ready
    }
}

/// Plans conservative Tor runtime manual validation labels without spawning or connecting.
pub fn plan_tor_runtime_manual_validation() -> TorRuntimeManualValidationPlanDiagnostics {
    let env = TorRuntimeEnvConfig::from_env();
    let _detection = detect_passive_tor_configuration();
    let readiness = plan_tor_readiness_gated_runtime();
    let proxy = plan_cef_tor_proxy_settings(&SocksProxyConfig::default());
    let local_launch = plan_tor_opt_in_local_launch();
    let launch_command = plan_tor_opt_in_launch_command();

    let phase = if tor_runtime_tests_enabled() || env.binary_path.is_some() {
        TorRuntimeManualValidationPhase::EnvLabelsPresentPlanningOnly
    } else {
        TorRuntimeManualValidationPhase::DocumentedOnly
    };

    TorRuntimeManualValidationPlanDiagnostics {
        tor_manual_validation_plan_enabled: DEFAULT_TOR_MANUAL_VALIDATION_PLAN_ENABLED,
        tor_manual_validation_plan_phase: phase.as_str(),
        tor_manual_validation_plan_doc: DEFAULT_TOR_MANUAL_VALIDATION_PLAN_DOC,
        tor_manual_validation_plan_check_command: DEFAULT_TOR_MANUAL_VALIDATION_PLAN_CHECK_COMMAND,
        tor_manual_validation_required: readiness.manual_validation_required,
        tor_binary_bundled: DEFAULT_TOR_BINARY_BUNDLED,
        tor_binary_path_label: safe_tor_binary_path_label(&env),
        tor_runtime_tests_opt_in_enabled: tor_runtime_tests_enabled(),
        tor_spawn_in_default_runtime: DEFAULT_TOR_OPT_IN_LAUNCH_SPAWN_ATTEMPTED,
        tor_connect_attempted: DEFAULT_TOR_OPT_IN_LAUNCH_CONNECT_ATTEMPTED,
        tor_control_port_used: DEFAULT_TOR_OPT_IN_LAUNCH_CONTROL_PORT_USED,
        network_validation_performed: DEFAULT_NETWORK_VALIDATION_PERFORMED,
        dns_leak_validation_deferred: true,
        tor_readiness_gate_enabled: readiness.tor_readiness_gate_enabled,
        tor_readiness_current_state: readiness.tor_readiness_current_state,
        cef_proxy_live_apply_enabled: DEFAULT_CEF_TOR_PROXY_LIVE_APPLY_ENABLED,
        cef_proxy_apply_blocked_until_tor_ready: DEFAULT_CEF_PROXY_APPLY_BLOCKED_UNTIL_TOR_READY,
        external_navigation_blocked_until_tor_ready:
            DEFAULT_EXTERNAL_NAVIGATION_BLOCKED_UNTIL_TOR_READY,
        external_browsing_unlocked: proxy.cef_external_browsing_unlocked,
        direct_clearnet_fallback_allowed: DEFAULT_CLEARNET_FALLBACK_ALLOWED,
        proxy_bypass_allowed: DEFAULT_PROXY_BYPASS_ALLOWED,
        tor_local_launch_enabled_by_default: DEFAULT_TOR_LOCAL_LAUNCH_ENABLED_BY_DEFAULT,
        tor_local_launch_state: local_launch.tor_local_launch_state,
        tor_opt_in_launch_command_enabled_by_default:
            DEFAULT_TOR_OPT_IN_LAUNCH_COMMAND_ENABLED_BY_DEFAULT,
        tor_opt_in_launch_command_state: launch_command.tor_opt_in_launch_command_state,
        explicit_opt_in_env_gate_label: DEFAULT_TOR_OPT_IN_LAUNCH_ENV_GATE_LABEL,
        tor_binary_env_label: DEFAULT_TOR_OPT_IN_LAUNCH_BINARY_ENV_LABEL,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{BINARY_ENV_VAR, ENABLE_ENV_VAR};

    #[test]
    fn manual_validation_plan_remains_docs_and_diagnostics_only() {
        let plan = TorRuntimeManualValidationPlanDiagnostics::scaffold_defaults();
        assert!(plan.is_docs_and_diagnostics_only());
        assert!(plan.keeps_runtime_locked_by_default());
        assert!(!plan.tor_binary_bundled);
        assert!(!plan.tor_spawn_in_default_runtime);
        assert!(!plan.tor_connect_attempted);
        assert!(!plan.tor_control_port_used);
        assert!(!plan.network_validation_performed);
        assert!(!plan.cef_proxy_live_apply_enabled);
        assert!(!plan.external_browsing_unlocked);
        assert!(!plan.direct_clearnet_fallback_allowed);
        assert!(!plan.proxy_bypass_allowed);
        assert!(plan.tor_manual_validation_required);
        assert!(plan.dns_leak_validation_deferred);
        assert_eq!(plan.explicit_opt_in_env_gate_label, ENABLE_ENV_VAR);
        assert_eq!(plan.tor_binary_env_label, BINARY_ENV_VAR);
        assert_eq!(
            plan.tor_manual_validation_plan_doc,
            "docs/tor-runtime-manual-validation-plan.md"
        );
    }
}
