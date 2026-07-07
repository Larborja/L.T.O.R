use ltor_core::{
    DEFAULT_TOR_OPT_IN_LAUNCH_APPLIES_CEF_PROXY, DEFAULT_TOR_OPT_IN_LAUNCH_BINARY_BUNDLED,
    DEFAULT_TOR_OPT_IN_LAUNCH_BINARY_ENV_LABEL,
    DEFAULT_TOR_OPT_IN_LAUNCH_COMMAND_AVAILABLE_FOR_MANUAL_VALIDATION,
    DEFAULT_TOR_OPT_IN_LAUNCH_COMMAND_ENABLED_BY_DEFAULT,
    DEFAULT_TOR_OPT_IN_LAUNCH_COMMAND_SCAFFOLD_ENABLED, DEFAULT_TOR_OPT_IN_LAUNCH_COMMAND_STATE,
    DEFAULT_TOR_OPT_IN_LAUNCH_CONNECT_ATTEMPTED, DEFAULT_TOR_OPT_IN_LAUNCH_CONTROL_PORT_USED,
    DEFAULT_TOR_OPT_IN_LAUNCH_ENV_GATE_LABEL, DEFAULT_TOR_OPT_IN_LAUNCH_MANUAL_VALIDATION_ONLY,
    DEFAULT_TOR_OPT_IN_LAUNCH_NETWORK_VALIDATION_PERFORMED,
    DEFAULT_TOR_OPT_IN_LAUNCH_REQUIRES_BINARY_PATH,
    DEFAULT_TOR_OPT_IN_LAUNCH_REQUIRES_EXPLICIT_ENV, DEFAULT_TOR_OPT_IN_LAUNCH_SPAWN_ATTEMPTED,
    DEFAULT_TOR_OPT_IN_LAUNCH_UNLOCKS_EXTERNAL_BROWSING,
};

use crate::{
    detect_passive_tor_configuration, tor_runtime_tests_enabled, TorRuntimeEnvConfig,
    BINARY_ENV_VAR, ENABLE_ENV_VAR,
};

/// Explicit opt-in Tor launch command lifecycle state (planning only; no spawn by default).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorOptInLaunchCommandState {
    Disabled,
    NotConfigured,
    ExplicitOptInRequired,
    ManualValidationOnly,
    CommandPlanned,
    LaunchBlockedByDefault,
    Unknown,
}

impl TorOptInLaunchCommandState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Disabled => "disabled",
            Self::NotConfigured => "not_configured",
            Self::ExplicitOptInRequired => "explicit_opt_in_required",
            Self::ManualValidationOnly => "manual_validation_only",
            Self::CommandPlanned => "command_planned",
            Self::LaunchBlockedByDefault => "launch_blocked_by_default",
            Self::Unknown => "unknown",
        }
    }
}

/// Explicit opt-in Tor launch command decision for placeholder evaluation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorOptInLaunchCommandDecision {
    Deny,
    Block,
    AllowOnlyWithExplicitPrivateAlphaOptIn,
    /// Reserved for future manual private-alpha override flows; inactive in locked scaffold.
    AllowPrivateAlphaManualOverride,
}

impl TorOptInLaunchCommandDecision {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Deny => "deny",
            Self::Block => "block",
            Self::AllowOnlyWithExplicitPrivateAlphaOptIn => {
                "allow_only_with_explicit_private_alpha_opt_in"
            }
            Self::AllowPrivateAlphaManualOverride => "allow_private_alpha_manual_override",
        }
    }
}

/// CI-safe explicit opt-in Tor launch command diagnostics (no Tor spawn, no network).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorOptInLaunchCommandDiagnostics {
    pub tor_opt_in_launch_command_scaffold_enabled: bool,
    pub tor_opt_in_launch_command_available_for_manual_validation: bool,
    pub tor_opt_in_launch_command_enabled_by_default: bool,
    pub tor_opt_in_launch_requires_explicit_env: bool,
    pub tor_opt_in_launch_requires_binary_path: bool,
    pub tor_opt_in_launch_command_state: &'static str,
    pub tor_opt_in_launch_env_gate_label: &'static str,
    pub tor_opt_in_launch_binary_env_label: &'static str,
    pub tor_opt_in_launch_binary_bundled: bool,
    pub tor_opt_in_launch_binary_path_configured: bool,
    pub tor_opt_in_launch_spawn_attempted: bool,
    pub tor_opt_in_launch_connect_attempted: bool,
    pub tor_opt_in_launch_control_port_used: bool,
    pub tor_opt_in_launch_network_validation_performed: bool,
    pub tor_opt_in_launch_unlocks_external_browsing: bool,
    pub tor_opt_in_launch_applies_cef_proxy: bool,
    pub tor_opt_in_launch_manual_validation_only: bool,
}

/// Result from placeholder opt-in Tor launch command evaluation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorOptInLaunchCommandPlaceholderResult {
    pub state: TorOptInLaunchCommandState,
    pub decision: TorOptInLaunchCommandDecision,
    pub reason_code: &'static str,
    pub user_safe_message: &'static str,
    pub placeholder_only: bool,
    pub spawn_allowed: bool,
    pub connect_allowed: bool,
    pub external_browsing_unlocked: bool,
    pub cef_proxy_apply_allowed: bool,
}

impl TorOptInLaunchCommandDiagnostics {
    pub fn scaffold_defaults() -> Self {
        plan_tor_opt_in_launch_command()
    }

    pub fn is_planned_only_and_inert_by_default(&self) -> bool {
        self.tor_opt_in_launch_command_scaffold_enabled
            && !self.tor_opt_in_launch_command_enabled_by_default
            && self.tor_opt_in_launch_requires_explicit_env
            && !self.tor_opt_in_launch_spawn_attempted
            && !self.tor_opt_in_launch_connect_attempted
            && !self.tor_opt_in_launch_control_port_used
            && !self.tor_opt_in_launch_network_validation_performed
            && !self.tor_opt_in_launch_unlocks_external_browsing
            && !self.tor_opt_in_launch_applies_cef_proxy
            && self.tor_opt_in_launch_manual_validation_only
    }

    pub fn keeps_command_blocked_by_default(&self) -> bool {
        self.tor_opt_in_launch_command_state == "launch_blocked_by_default"
            || self.tor_opt_in_launch_command_state == "explicit_opt_in_required"
    }
}

/// Documents future explicit opt-in Tor launch command wiring without spawning Tor.
pub struct TorOptInLaunchCommandScaffold;

impl TorOptInLaunchCommandScaffold {
    pub fn evaluate_tor_opt_in_launch_command_placeholder() -> TorOptInLaunchCommandPlaceholderResult
    {
        blocked_result(
            TorOptInLaunchCommandState::LaunchBlockedByDefault,
            "tor_opt_in_launch_command_blocked_by_default",
            "Explicit opt-in Tor launch command is scaffold-only and blocked by default.",
        )
    }

    pub fn evaluate_tor_opt_in_launch_env_gate_placeholder(
    ) -> TorOptInLaunchCommandPlaceholderResult {
        blocked_result(
            TorOptInLaunchCommandState::ExplicitOptInRequired,
            "tor_opt_in_launch_env_gate_required",
            "Tor launch command requires explicit private-alpha env opt-in; not enabled by default.",
        )
    }

    pub fn evaluate_tor_opt_in_launch_binary_path_placeholder(
    ) -> TorOptInLaunchCommandPlaceholderResult {
        blocked_result(
            TorOptInLaunchCommandState::ExplicitOptInRequired,
            "tor_opt_in_launch_binary_path_planning_only",
            "Tor binary path is planning-only; no Tor binary is bundled or required by default.",
        )
    }

    pub fn evaluate_tor_opt_in_launch_spawn_placeholder() -> TorOptInLaunchCommandPlaceholderResult
    {
        blocked_result(
            TorOptInLaunchCommandState::LaunchBlockedByDefault,
            "tor_opt_in_launch_spawn_not_attempted",
            "Tor launch command does not spawn Tor in CI or default runtime.",
        )
    }

    pub fn evaluate_tor_opt_in_launch_external_unlock_placeholder(
    ) -> TorOptInLaunchCommandPlaceholderResult {
        blocked_result(
            TorOptInLaunchCommandState::LaunchBlockedByDefault,
            "tor_opt_in_launch_external_browsing_locked",
            "Tor launch command does not unlock external browsing in this scaffold.",
        )
    }
}

fn blocked_result(
    state: TorOptInLaunchCommandState,
    reason_code: &'static str,
    user_safe_message: &'static str,
) -> TorOptInLaunchCommandPlaceholderResult {
    TorOptInLaunchCommandPlaceholderResult {
        state,
        decision: TorOptInLaunchCommandDecision::Block,
        reason_code,
        user_safe_message,
        placeholder_only: true,
        spawn_allowed: false,
        connect_allowed: false,
        external_browsing_unlocked: false,
        cef_proxy_apply_allowed: false,
    }
}

/// Plans explicit opt-in Tor launch command behavior without spawning Tor or connecting.
pub fn plan_tor_opt_in_launch_command() -> TorOptInLaunchCommandDiagnostics {
    let env = TorRuntimeEnvConfig::from_env();
    let detection = detect_passive_tor_configuration();

    let command_state = if tor_runtime_tests_enabled() && env.binary_path.is_some() {
        "command_planned"
    } else if tor_runtime_tests_enabled() {
        "explicit_opt_in_required"
    } else {
        DEFAULT_TOR_OPT_IN_LAUNCH_COMMAND_STATE
    };

    TorOptInLaunchCommandDiagnostics {
        tor_opt_in_launch_command_scaffold_enabled:
            DEFAULT_TOR_OPT_IN_LAUNCH_COMMAND_SCAFFOLD_ENABLED,
        tor_opt_in_launch_command_available_for_manual_validation:
            DEFAULT_TOR_OPT_IN_LAUNCH_COMMAND_AVAILABLE_FOR_MANUAL_VALIDATION,
        tor_opt_in_launch_command_enabled_by_default:
            DEFAULT_TOR_OPT_IN_LAUNCH_COMMAND_ENABLED_BY_DEFAULT,
        tor_opt_in_launch_requires_explicit_env: DEFAULT_TOR_OPT_IN_LAUNCH_REQUIRES_EXPLICIT_ENV,
        tor_opt_in_launch_requires_binary_path: DEFAULT_TOR_OPT_IN_LAUNCH_REQUIRES_BINARY_PATH,
        tor_opt_in_launch_command_state: command_state,
        tor_opt_in_launch_env_gate_label: DEFAULT_TOR_OPT_IN_LAUNCH_ENV_GATE_LABEL,
        tor_opt_in_launch_binary_env_label: DEFAULT_TOR_OPT_IN_LAUNCH_BINARY_ENV_LABEL,
        tor_opt_in_launch_binary_bundled: DEFAULT_TOR_OPT_IN_LAUNCH_BINARY_BUNDLED,
        tor_opt_in_launch_binary_path_configured: env.binary_path.is_some()
            || detection.tor_binary_configured,
        tor_opt_in_launch_spawn_attempted: DEFAULT_TOR_OPT_IN_LAUNCH_SPAWN_ATTEMPTED,
        tor_opt_in_launch_connect_attempted: DEFAULT_TOR_OPT_IN_LAUNCH_CONNECT_ATTEMPTED,
        tor_opt_in_launch_control_port_used: DEFAULT_TOR_OPT_IN_LAUNCH_CONTROL_PORT_USED,
        tor_opt_in_launch_network_validation_performed:
            DEFAULT_TOR_OPT_IN_LAUNCH_NETWORK_VALIDATION_PERFORMED,
        tor_opt_in_launch_unlocks_external_browsing:
            DEFAULT_TOR_OPT_IN_LAUNCH_UNLOCKS_EXTERNAL_BROWSING,
        tor_opt_in_launch_applies_cef_proxy: DEFAULT_TOR_OPT_IN_LAUNCH_APPLIES_CEF_PROXY,
        tor_opt_in_launch_manual_validation_only: DEFAULT_TOR_OPT_IN_LAUNCH_MANUAL_VALIDATION_ONLY,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_env_lock::ClearedTorRuntimeTestEnv;

    #[test]
    fn command_scaffold_defaults_remain_inert() {
        let _env = ClearedTorRuntimeTestEnv::new();
        let command = TorOptInLaunchCommandDiagnostics::scaffold_defaults();
        assert!(command.is_planned_only_and_inert_by_default());
        assert!(command.keeps_command_blocked_by_default());
        assert!(!command.tor_opt_in_launch_command_enabled_by_default);
        assert!(command.tor_opt_in_launch_requires_explicit_env);
        assert!(!command.tor_opt_in_launch_binary_bundled);
        assert!(!command.tor_opt_in_launch_spawn_attempted);
        assert!(!command.tor_opt_in_launch_connect_attempted);
        assert!(!command.tor_opt_in_launch_control_port_used);
        assert!(!command.tor_opt_in_launch_network_validation_performed);
        assert!(!command.tor_opt_in_launch_unlocks_external_browsing);
        assert!(!command.tor_opt_in_launch_applies_cef_proxy);
        assert!(command.tor_opt_in_launch_manual_validation_only);
        assert_eq!(command.tor_opt_in_launch_env_gate_label, ENABLE_ENV_VAR);
        assert_eq!(command.tor_opt_in_launch_binary_env_label, BINARY_ENV_VAR);
    }

    #[test]
    fn command_placeholder_evaluators_block_spawn_and_unlock() {
        let command =
            TorOptInLaunchCommandScaffold::evaluate_tor_opt_in_launch_command_placeholder();
        assert!(!command.spawn_allowed);
        assert_eq!(command.decision, TorOptInLaunchCommandDecision::Block);

        let env_gate =
            TorOptInLaunchCommandScaffold::evaluate_tor_opt_in_launch_env_gate_placeholder();
        assert!(!env_gate.spawn_allowed);

        let spawn = TorOptInLaunchCommandScaffold::evaluate_tor_opt_in_launch_spawn_placeholder();
        assert!(!spawn.spawn_allowed);
        assert!(!spawn.connect_allowed);

        let unlock =
            TorOptInLaunchCommandScaffold::evaluate_tor_opt_in_launch_external_unlock_placeholder();
        assert!(!unlock.external_browsing_unlocked);
        assert!(!unlock.cef_proxy_apply_allowed);
    }
}
