use ltor_core::{
    DEFAULT_CEF_PROXY_APPLY_AFTER_LAUNCH, DEFAULT_TOR_BINARY_BUNDLED,
    DEFAULT_TOR_CONTROL_PORT_LABEL, DEFAULT_TOR_CONTROL_PORT_USED,
    DEFAULT_TOR_LAUNCH_NETWORK_VALIDATION_PERFORMED, DEFAULT_TOR_LAUNCH_UNLOCKS_EXTERNAL_BROWSING,
    DEFAULT_TOR_LOCAL_LAUNCH_ENABLED_BY_DEFAULT, DEFAULT_TOR_LOCAL_LAUNCH_MANUAL_VALIDATION_ONLY,
    DEFAULT_TOR_LOCAL_LAUNCH_REQUIRES_EXPLICIT_OPT_IN, DEFAULT_TOR_LOCAL_LAUNCH_SCAFFOLD_ENABLED,
    DEFAULT_TOR_LOCAL_LAUNCH_STATE, DEFAULT_TOR_PROCESS_SUPERVISION_LIVE,
    DEFAULT_TOR_SPAWN_ATTEMPTED,
};

use crate::{
    detect_passive_tor_configuration, tor_control_port_from_env, tor_runtime_tests_enabled,
    TorRuntimeEnvConfig,
};

/// Opt-in local Tor launch lifecycle state (planning only; no spawn by default).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorOptInLocalLaunchState {
    Disabled,
    NotConfigured,
    OptInRequired,
    Planned,
    ManualValidationOnly,
    LaunchBlockedByDefault,
    Unknown,
}

impl TorOptInLocalLaunchState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Disabled => "disabled",
            Self::NotConfigured => "not_configured",
            Self::OptInRequired => "opt_in_required",
            Self::Planned => "planned",
            Self::ManualValidationOnly => "manual_validation_only",
            Self::LaunchBlockedByDefault => "launch_blocked_by_default",
            Self::Unknown => "unknown",
        }
    }
}

/// Opt-in local Tor launch decision for placeholder evaluation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorOptInLocalLaunchDecision {
    Deny,
    Block,
    AllowOnlyWithExplicitPrivateAlphaOptIn,
    /// Reserved for future manual private-alpha override flows; inactive in locked scaffold.
    AllowPrivateAlphaManualOverride,
}

impl TorOptInLocalLaunchDecision {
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

/// CI-safe opt-in local Tor launch diagnostics (no Tor spawn, no network).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorOptInLocalLaunchDiagnostics {
    pub tor_local_launch_scaffold_enabled: bool,
    pub tor_local_launch_enabled_by_default: bool,
    pub tor_local_launch_requires_explicit_opt_in: bool,
    pub tor_local_launch_manual_validation_only: bool,
    pub tor_local_launch_state: &'static str,
    pub tor_binary_bundled: bool,
    pub tor_binary_path_configured: bool,
    pub tor_spawn_attempted: bool,
    pub tor_process_supervision_live: bool,
    pub tor_control_port_used: bool,
    pub tor_socks_port_label: String,
    pub tor_control_port_label: String,
    pub tor_launch_network_validation_performed: bool,
    pub tor_launch_unlocks_external_browsing: bool,
    pub cef_proxy_apply_after_launch: bool,
}

/// Result from placeholder opt-in local Tor launch evaluation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorOptInLocalLaunchPlaceholderResult {
    pub state: TorOptInLocalLaunchState,
    pub decision: TorOptInLocalLaunchDecision,
    pub reason_code: &'static str,
    pub user_safe_message: &'static str,
    pub placeholder_only: bool,
    pub spawn_allowed: bool,
    pub external_browsing_unlocked: bool,
    pub cef_proxy_apply_allowed: bool,
}

impl TorOptInLocalLaunchDiagnostics {
    pub fn scaffold_defaults() -> Self {
        plan_tor_opt_in_local_launch()
    }

    pub fn does_not_spawn_or_connect_by_default(&self) -> bool {
        self.tor_local_launch_scaffold_enabled
            && !self.tor_local_launch_enabled_by_default
            && self.tor_local_launch_requires_explicit_opt_in
            && !self.tor_spawn_attempted
            && !self.tor_process_supervision_live
            && !self.tor_control_port_used
            && !self.tor_launch_network_validation_performed
            && !self.tor_launch_unlocks_external_browsing
            && !self.cef_proxy_apply_after_launch
    }

    pub fn keeps_launch_blocked_by_default(&self) -> bool {
        self.tor_local_launch_state == "launch_blocked_by_default"
            || self.tor_local_launch_state == "opt_in_required"
    }
}

/// Documents future opt-in local Tor launch wiring without spawning Tor.
pub struct TorOptInLocalLaunchScaffold;

impl TorOptInLocalLaunchScaffold {
    pub fn evaluate_tor_local_launch_placeholder() -> TorOptInLocalLaunchPlaceholderResult {
        blocked_result(
            TorOptInLocalLaunchState::LaunchBlockedByDefault,
            "tor_local_launch_blocked_by_default",
            "Local Tor launch is scaffold-only and blocked by default; explicit private-alpha opt-in required.",
        )
    }

    pub fn evaluate_tor_binary_path_placeholder() -> TorOptInLocalLaunchPlaceholderResult {
        blocked_result(
            TorOptInLocalLaunchState::OptInRequired,
            "tor_binary_path_planning_only",
            "Tor binary path planning is passive only; no Tor binary is bundled or required by default.",
        )
    }

    pub fn evaluate_tor_process_supervision_placeholder() -> TorOptInLocalLaunchPlaceholderResult {
        blocked_result(
            TorOptInLocalLaunchState::LaunchBlockedByDefault,
            "tor_process_supervision_not_live",
            "Tor process supervision is scaffold-only; no live Tor process is spawned.",
        )
    }

    pub fn evaluate_tor_launch_network_validation_placeholder(
    ) -> TorOptInLocalLaunchPlaceholderResult {
        blocked_result(
            TorOptInLocalLaunchState::ManualValidationOnly,
            "tor_launch_network_validation_deferred",
            "Tor launch network validation is deferred; no DNS or network checks in normal validation.",
        )
    }

    pub fn evaluate_external_browsing_unlock_after_launch_placeholder(
    ) -> TorOptInLocalLaunchPlaceholderResult {
        blocked_result(
            TorOptInLocalLaunchState::LaunchBlockedByDefault,
            "external_browsing_locked_after_launch",
            "External browsing remains blocked; Tor launch does not unlock browsing in this scaffold.",
        )
    }
}

fn blocked_result(
    state: TorOptInLocalLaunchState,
    reason_code: &'static str,
    user_safe_message: &'static str,
) -> TorOptInLocalLaunchPlaceholderResult {
    TorOptInLocalLaunchPlaceholderResult {
        state,
        decision: TorOptInLocalLaunchDecision::Block,
        reason_code,
        user_safe_message,
        placeholder_only: true,
        spawn_allowed: false,
        external_browsing_unlocked: false,
        cef_proxy_apply_allowed: false,
    }
}

/// Plans opt-in local Tor launch behavior without spawning Tor or connecting to Tor.
pub fn plan_tor_opt_in_local_launch() -> TorOptInLocalLaunchDiagnostics {
    let env = TorRuntimeEnvConfig::from_env();
    let detection = detect_passive_tor_configuration();
    let control_port_label = tor_control_port_from_env()
        .map(|port| port.to_string())
        .unwrap_or_else(|| DEFAULT_TOR_CONTROL_PORT_LABEL.to_string());

    let launch_state = if tor_runtime_tests_enabled() {
        "opt_in_required"
    } else {
        DEFAULT_TOR_LOCAL_LAUNCH_STATE
    };

    TorOptInLocalLaunchDiagnostics {
        tor_local_launch_scaffold_enabled: DEFAULT_TOR_LOCAL_LAUNCH_SCAFFOLD_ENABLED,
        tor_local_launch_enabled_by_default: DEFAULT_TOR_LOCAL_LAUNCH_ENABLED_BY_DEFAULT,
        tor_local_launch_requires_explicit_opt_in:
            DEFAULT_TOR_LOCAL_LAUNCH_REQUIRES_EXPLICIT_OPT_IN,
        tor_local_launch_manual_validation_only: DEFAULT_TOR_LOCAL_LAUNCH_MANUAL_VALIDATION_ONLY,
        tor_local_launch_state: launch_state,
        tor_binary_bundled: DEFAULT_TOR_BINARY_BUNDLED,
        tor_binary_path_configured: env.binary_path.is_some() || detection.tor_binary_configured,
        tor_spawn_attempted: DEFAULT_TOR_SPAWN_ATTEMPTED,
        tor_process_supervision_live: DEFAULT_TOR_PROCESS_SUPERVISION_LIVE,
        tor_control_port_used: DEFAULT_TOR_CONTROL_PORT_USED,
        tor_socks_port_label: env.socks_port.to_string(),
        tor_control_port_label: control_port_label,
        tor_launch_network_validation_performed: DEFAULT_TOR_LAUNCH_NETWORK_VALIDATION_PERFORMED,
        tor_launch_unlocks_external_browsing: DEFAULT_TOR_LAUNCH_UNLOCKS_EXTERNAL_BROWSING,
        cef_proxy_apply_after_launch: DEFAULT_CEF_PROXY_APPLY_AFTER_LAUNCH,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scaffold_defaults_do_not_spawn_or_connect() {
        let launch = TorOptInLocalLaunchDiagnostics::scaffold_defaults();
        assert!(launch.does_not_spawn_or_connect_by_default());
        assert!(launch.keeps_launch_blocked_by_default());
        assert!(!launch.tor_local_launch_enabled_by_default);
        assert!(launch.tor_local_launch_requires_explicit_opt_in);
        assert!(launch.tor_local_launch_manual_validation_only);
        assert!(!launch.tor_binary_bundled);
        assert!(!launch.tor_spawn_attempted);
        assert!(!launch.tor_process_supervision_live);
        assert!(!launch.tor_control_port_used);
        assert!(!launch.tor_launch_network_validation_performed);
        assert!(!launch.tor_launch_unlocks_external_browsing);
        assert!(!launch.cef_proxy_apply_after_launch);
    }

    #[test]
    fn placeholder_evaluators_block_launch_and_unlock() {
        let launch = TorOptInLocalLaunchScaffold::evaluate_tor_local_launch_placeholder();
        assert!(!launch.spawn_allowed);
        assert_eq!(launch.decision, TorOptInLocalLaunchDecision::Block);

        let supervision =
            TorOptInLocalLaunchScaffold::evaluate_tor_process_supervision_placeholder();
        assert!(!supervision.spawn_allowed);

        let unlock =
            TorOptInLocalLaunchScaffold::evaluate_external_browsing_unlock_after_launch_placeholder(
            );
        assert!(!unlock.external_browsing_unlocked);
        assert!(!unlock.cef_proxy_apply_allowed);
    }
}
