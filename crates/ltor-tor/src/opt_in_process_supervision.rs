//! Opt-in Tor process supervision (diagnostics/check-only).
//!
//! Models the future supervised Tor process lifecycle for private-alpha manual validation.
//! Does **not** spawn Tor, execute Tor, stream process I/O, connect, use the control port,
//! apply CEF proxy settings, or unlock external browsing.

use ltor_core::{
    DEFAULT_CEF_PROXY_APPLY_PERFORMED, DEFAULT_TOR_BINARY_BUNDLED, DEFAULT_TOR_CONNECT_ATTEMPTED,
    DEFAULT_TOR_CONTROL_PORT_USED, DEFAULT_TOR_LAUNCH_NETWORK_VALIDATION_PERFORMED,
    DEFAULT_TOR_LAUNCH_UNLOCKS_EXTERNAL_BROWSING, DEFAULT_TOR_MANUAL_VALIDATION_REQUIRED,
    DEFAULT_TOR_OPT_IN_PROCESS_SUPERVISION_CHECK_COMMAND,
    DEFAULT_TOR_OPT_IN_PROCESS_SUPERVISION_DECISION,
    DEFAULT_TOR_OPT_IN_PROCESS_SUPERVISION_DIAGNOSTICS_ONLY,
    DEFAULT_TOR_OPT_IN_PROCESS_SUPERVISION_ENABLED,
    DEFAULT_TOR_OPT_IN_PROCESS_SUPERVISION_ENABLED_BY_DEFAULT,
    DEFAULT_TOR_OPT_IN_PROCESS_SUPERVISION_REQUIRES_BINARY_DETECTION,
    DEFAULT_TOR_OPT_IN_PROCESS_SUPERVISION_REQUIRES_EXPLICIT_OPT_IN,
    DEFAULT_TOR_OPT_IN_PROCESS_SUPERVISION_REQUIRES_LAUNCH_COMMAND,
    DEFAULT_TOR_OPT_IN_PROCESS_SUPERVISION_STATE, DEFAULT_TOR_PROCESS_ID_ASSIGNED,
    DEFAULT_TOR_PROCESS_RESTART_POLICY_ACTIVE, DEFAULT_TOR_PROCESS_SHUTDOWN_SIGNAL_SENT,
    DEFAULT_TOR_PROCESS_SPAWNED, DEFAULT_TOR_PROCESS_STDERR_STREAMED,
    DEFAULT_TOR_PROCESS_STDOUT_STREAMED, DEFAULT_TOR_READINESS_DERIVED_FROM_LIVE_PROCESS,
};

use crate::{
    plan_tor_opt_in_launch_command, plan_tor_opt_in_local_launch,
    plan_tor_runtime_local_binary_detection, tor_runtime_tests_enabled,
};

/// Opt-in Tor process supervision lifecycle state (planning only; no live process).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorRuntimeOptInProcessSupervisionState {
    Disabled,
    ExplicitOptInRequired,
    BinaryDetectionRequired,
    LaunchCommandRequired,
    SupervisionPlanned,
    ManualValidationRequired,
    Unknown,
}

impl TorRuntimeOptInProcessSupervisionState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Disabled => "disabled",
            Self::ExplicitOptInRequired => "explicit_opt_in_required",
            Self::BinaryDetectionRequired => "binary_detection_required",
            Self::LaunchCommandRequired => "launch_command_required",
            Self::SupervisionPlanned => "supervision_planned",
            Self::ManualValidationRequired => "manual_validation_required",
            Self::Unknown => "unknown",
        }
    }
}

/// Opt-in Tor process supervision decision for placeholder evaluation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorRuntimeOptInProcessSupervisionDecision {
    Deny,
    Block,
    PlanOnly,
    RequireExplicitPrivateAlphaOptIn,
    AllowFutureSupervisionOnlyWithExplicitOptIn,
}

impl TorRuntimeOptInProcessSupervisionDecision {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Deny => "deny",
            Self::Block => "block",
            Self::PlanOnly => "plan_only",
            Self::RequireExplicitPrivateAlphaOptIn => "require_explicit_private_alpha_opt_in",
            Self::AllowFutureSupervisionOnlyWithExplicitOptIn => {
                "allow_future_supervision_only_with_explicit_opt_in"
            }
        }
    }
}

/// Result from placeholder opt-in Tor process supervision evaluation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorRuntimeOptInProcessSupervisionPlaceholderResult {
    pub state: TorRuntimeOptInProcessSupervisionState,
    pub decision: TorRuntimeOptInProcessSupervisionDecision,
    pub reason_code: &'static str,
    pub user_safe_message: &'static str,
    pub placeholder_only: bool,
    pub process_spawned: bool,
    pub process_id_assigned: bool,
    pub stdout_streamed: bool,
    pub stderr_streamed: bool,
    pub restart_policy_active: bool,
    pub shutdown_signal_sent: bool,
    pub readiness_derived_from_live_process: bool,
    pub external_browsing_unlocked: bool,
    pub cef_proxy_apply_allowed: bool,
    pub network_validation_performed: bool,
}

/// CI-safe opt-in Tor process supervision diagnostics (no spawn, I/O, or network).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorRuntimeOptInProcessSupervisionDiagnostics {
    pub tor_opt_in_process_supervision_enabled: bool,
    pub tor_opt_in_process_supervision_enabled_by_default: bool,
    pub tor_opt_in_process_supervision_diagnostics_only: bool,
    pub tor_opt_in_process_supervision_state: &'static str,
    pub tor_opt_in_process_supervision_decision: &'static str,
    pub tor_opt_in_process_supervision_requires_explicit_opt_in: bool,
    pub tor_opt_in_process_supervision_requires_binary_detection: bool,
    pub tor_opt_in_process_supervision_requires_launch_command: bool,
    pub tor_process_spawned: bool,
    pub tor_process_id_assigned: bool,
    pub tor_process_stdout_streamed: bool,
    pub tor_process_stderr_streamed: bool,
    pub tor_process_restart_policy_active: bool,
    pub tor_process_shutdown_signal_sent: bool,
    pub tor_readiness_derived_from_live_process: bool,
    pub tor_control_port_used: bool,
    pub tor_connect_attempted: bool,
    pub network_validation_performed: bool,
    pub cef_proxy_apply_performed: bool,
    pub external_browsing_unlocked: bool,
    pub manual_validation_required: bool,
    pub tor_binary_detection_prerequisite_met: bool,
    pub tor_launch_command_prerequisite_met: bool,
    pub tor_opt_in_process_supervision_check_command: &'static str,
}

impl TorRuntimeOptInProcessSupervisionDiagnostics {
    pub fn scaffold_defaults() -> Self {
        plan_tor_runtime_opt_in_process_supervision()
    }

    pub fn is_disabled_and_inert_by_default(&self) -> bool {
        self.tor_opt_in_process_supervision_enabled
            && !self.tor_opt_in_process_supervision_enabled_by_default
            && self.tor_opt_in_process_supervision_diagnostics_only
            && self.tor_opt_in_process_supervision_requires_explicit_opt_in
            && self.tor_opt_in_process_supervision_requires_binary_detection
            && self.tor_opt_in_process_supervision_requires_launch_command
            && !self.tor_process_spawned
            && !self.tor_process_id_assigned
            && !self.tor_process_stdout_streamed
            && !self.tor_process_stderr_streamed
            && !self.tor_process_restart_policy_active
            && !self.tor_process_shutdown_signal_sent
            && !self.tor_readiness_derived_from_live_process
            && !self.tor_control_port_used
            && !self.tor_connect_attempted
            && !self.network_validation_performed
            && !self.cef_proxy_apply_performed
            && !self.external_browsing_unlocked
            && self.manual_validation_required
    }

    pub fn prerequisites_documented_but_not_live(&self) -> bool {
        self.tor_opt_in_process_supervision_requires_binary_detection
            && self.tor_opt_in_process_supervision_requires_launch_command
            && !self.tor_process_spawned
    }
}

pub struct TorRuntimeOptInProcessSupervisionScaffold;

impl TorRuntimeOptInProcessSupervisionScaffold {
    pub fn evaluate_tor_opt_in_process_supervision_placeholder(
    ) -> TorRuntimeOptInProcessSupervisionPlaceholderResult {
        plan_only_result(
            TorRuntimeOptInProcessSupervisionState::ExplicitOptInRequired,
            TorRuntimeOptInProcessSupervisionDecision::RequireExplicitPrivateAlphaOptIn,
            "tor_opt_in_process_supervision_disabled_by_default",
            "Opt-in Tor process supervision is scaffold-only and disabled by default.",
        )
    }

    pub fn evaluate_tor_process_spawn_placeholder(
    ) -> TorRuntimeOptInProcessSupervisionPlaceholderResult {
        plan_only_result(
            TorRuntimeOptInProcessSupervisionState::ManualValidationRequired,
            TorRuntimeOptInProcessSupervisionDecision::Deny,
            "tor_process_spawn_denied",
            "Tor process is not spawned by the supervision scaffold.",
        )
    }

    pub fn evaluate_tor_process_io_placeholder(
    ) -> TorRuntimeOptInProcessSupervisionPlaceholderResult {
        plan_only_result(
            TorRuntimeOptInProcessSupervisionState::ManualValidationRequired,
            TorRuntimeOptInProcessSupervisionDecision::Deny,
            "tor_process_io_streaming_denied",
            "Tor process stdout/stderr streaming is not active.",
        )
    }

    pub fn evaluate_tor_process_restart_placeholder(
    ) -> TorRuntimeOptInProcessSupervisionPlaceholderResult {
        plan_only_result(
            TorRuntimeOptInProcessSupervisionState::ManualValidationRequired,
            TorRuntimeOptInProcessSupervisionDecision::Block,
            "tor_process_restart_policy_inactive",
            "Tor process restart and shutdown policies are not active.",
        )
    }

    pub fn evaluate_tor_live_readiness_placeholder(
    ) -> TorRuntimeOptInProcessSupervisionPlaceholderResult {
        plan_only_result(
            TorRuntimeOptInProcessSupervisionState::ManualValidationRequired,
            TorRuntimeOptInProcessSupervisionDecision::Deny,
            "tor_live_readiness_not_derived",
            "Tor readiness is not derived from a live supervised process.",
        )
    }
}

fn plan_only_result(
    state: TorRuntimeOptInProcessSupervisionState,
    decision: TorRuntimeOptInProcessSupervisionDecision,
    reason_code: &'static str,
    user_safe_message: &'static str,
) -> TorRuntimeOptInProcessSupervisionPlaceholderResult {
    TorRuntimeOptInProcessSupervisionPlaceholderResult {
        state,
        decision,
        reason_code,
        user_safe_message,
        placeholder_only: true,
        process_spawned: false,
        process_id_assigned: false,
        stdout_streamed: false,
        stderr_streamed: false,
        restart_policy_active: false,
        shutdown_signal_sent: false,
        readiness_derived_from_live_process: false,
        external_browsing_unlocked: false,
        cef_proxy_apply_allowed: false,
        network_validation_performed: false,
    }
}

fn derive_supervision_state(
    binary_detection_met: bool,
    launch_command_met: bool,
    explicit_opt_in: bool,
) -> TorRuntimeOptInProcessSupervisionState {
    if !explicit_opt_in {
        return TorRuntimeOptInProcessSupervisionState::ExplicitOptInRequired;
    }
    if !binary_detection_met {
        return TorRuntimeOptInProcessSupervisionState::BinaryDetectionRequired;
    }
    if !launch_command_met {
        return TorRuntimeOptInProcessSupervisionState::LaunchCommandRequired;
    }
    TorRuntimeOptInProcessSupervisionState::SupervisionPlanned
}

/// Plans opt-in Tor process supervision labels without spawning or supervising Tor.
pub fn plan_tor_runtime_opt_in_process_supervision() -> TorRuntimeOptInProcessSupervisionDiagnostics
{
    let binary = plan_tor_runtime_local_binary_detection();
    let launch = plan_tor_opt_in_local_launch();
    let command = plan_tor_opt_in_launch_command();

    let binary_detection_met =
        binary.tor_local_binary_detection_enabled && binary.tor_binary_path_label == "detected";
    let launch_command_met = command.tor_opt_in_launch_command_scaffold_enabled
        && launch.tor_local_launch_scaffold_enabled;
    let explicit_opt_in = tor_runtime_tests_enabled();

    let state = derive_supervision_state(binary_detection_met, launch_command_met, explicit_opt_in);

    TorRuntimeOptInProcessSupervisionDiagnostics {
        tor_opt_in_process_supervision_enabled: DEFAULT_TOR_OPT_IN_PROCESS_SUPERVISION_ENABLED,
        tor_opt_in_process_supervision_enabled_by_default:
            DEFAULT_TOR_OPT_IN_PROCESS_SUPERVISION_ENABLED_BY_DEFAULT,
        tor_opt_in_process_supervision_diagnostics_only:
            DEFAULT_TOR_OPT_IN_PROCESS_SUPERVISION_DIAGNOSTICS_ONLY,
        tor_opt_in_process_supervision_state: if state
            == TorRuntimeOptInProcessSupervisionState::ExplicitOptInRequired
            && !explicit_opt_in
        {
            DEFAULT_TOR_OPT_IN_PROCESS_SUPERVISION_STATE
        } else {
            state.as_str()
        },
        tor_opt_in_process_supervision_decision: DEFAULT_TOR_OPT_IN_PROCESS_SUPERVISION_DECISION,
        tor_opt_in_process_supervision_requires_explicit_opt_in:
            DEFAULT_TOR_OPT_IN_PROCESS_SUPERVISION_REQUIRES_EXPLICIT_OPT_IN,
        tor_opt_in_process_supervision_requires_binary_detection:
            DEFAULT_TOR_OPT_IN_PROCESS_SUPERVISION_REQUIRES_BINARY_DETECTION,
        tor_opt_in_process_supervision_requires_launch_command:
            DEFAULT_TOR_OPT_IN_PROCESS_SUPERVISION_REQUIRES_LAUNCH_COMMAND,
        tor_process_spawned: DEFAULT_TOR_PROCESS_SPAWNED,
        tor_process_id_assigned: DEFAULT_TOR_PROCESS_ID_ASSIGNED,
        tor_process_stdout_streamed: DEFAULT_TOR_PROCESS_STDOUT_STREAMED,
        tor_process_stderr_streamed: DEFAULT_TOR_PROCESS_STDERR_STREAMED,
        tor_process_restart_policy_active: DEFAULT_TOR_PROCESS_RESTART_POLICY_ACTIVE,
        tor_process_shutdown_signal_sent: DEFAULT_TOR_PROCESS_SHUTDOWN_SIGNAL_SENT,
        tor_readiness_derived_from_live_process: DEFAULT_TOR_READINESS_DERIVED_FROM_LIVE_PROCESS,
        tor_control_port_used: DEFAULT_TOR_CONTROL_PORT_USED,
        tor_connect_attempted: DEFAULT_TOR_CONNECT_ATTEMPTED,
        network_validation_performed: DEFAULT_TOR_LAUNCH_NETWORK_VALIDATION_PERFORMED,
        cef_proxy_apply_performed: DEFAULT_CEF_PROXY_APPLY_PERFORMED,
        external_browsing_unlocked: DEFAULT_TOR_LAUNCH_UNLOCKS_EXTERNAL_BROWSING,
        manual_validation_required: DEFAULT_TOR_MANUAL_VALIDATION_REQUIRED,
        tor_binary_detection_prerequisite_met: binary_detection_met,
        tor_launch_command_prerequisite_met: launch_command_met,
        tor_opt_in_process_supervision_check_command:
            DEFAULT_TOR_OPT_IN_PROCESS_SUPERVISION_CHECK_COMMAND,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::runtime::BINARY_ENV_VAR;
    use crate::test_env_lock::env_test_lock;

    #[test]
    fn opt_in_process_supervision_remains_disabled_and_inert_by_default() {
        if std::env::var(BINARY_ENV_VAR).is_ok() {
            return;
        }

        let supervision = TorRuntimeOptInProcessSupervisionDiagnostics::scaffold_defaults();
        assert!(supervision.is_disabled_and_inert_by_default());
        assert!(supervision.prerequisites_documented_but_not_live());
        assert!(!supervision.tor_opt_in_process_supervision_enabled_by_default);
        assert!(supervision.tor_opt_in_process_supervision_diagnostics_only);
        assert!(supervision.tor_opt_in_process_supervision_requires_explicit_opt_in);
        assert!(supervision.tor_opt_in_process_supervision_requires_binary_detection);
        assert!(supervision.tor_opt_in_process_supervision_requires_launch_command);
        assert!(!supervision.tor_process_spawned);
        assert!(!supervision.tor_process_id_assigned);
        assert!(!supervision.tor_process_stdout_streamed);
        assert!(!supervision.tor_process_stderr_streamed);
        assert!(!supervision.tor_process_restart_policy_active);
        assert!(!supervision.tor_process_shutdown_signal_sent);
        assert!(!supervision.tor_readiness_derived_from_live_process);
        assert!(!supervision.tor_control_port_used);
        assert!(!supervision.tor_connect_attempted);
        assert!(!supervision.cef_proxy_apply_performed);
        assert!(!supervision.external_browsing_unlocked);
        assert_eq!(
            supervision.tor_opt_in_process_supervision_state,
            "explicit_opt_in_required"
        );
        assert_eq!(
            supervision.tor_opt_in_process_supervision_decision,
            "require_explicit_private_alpha_opt_in"
        );
        assert_eq!(
            supervision.tor_opt_in_process_supervision_check_command,
            "tor-runtime-opt-in-process-supervision-check"
        );
        assert!(!DEFAULT_TOR_BINARY_BUNDLED);
    }

    #[test]
    fn placeholder_evaluators_remain_plan_only_without_spawn() {
        let supervision =
            TorRuntimeOptInProcessSupervisionScaffold::evaluate_tor_opt_in_process_supervision_placeholder(
            );
        assert!(!supervision.process_spawned);
        assert_eq!(
            supervision.decision,
            TorRuntimeOptInProcessSupervisionDecision::RequireExplicitPrivateAlphaOptIn
        );

        let spawn =
            TorRuntimeOptInProcessSupervisionScaffold::evaluate_tor_process_spawn_placeholder();
        assert!(!spawn.process_spawned);
        assert_eq!(
            spawn.decision,
            TorRuntimeOptInProcessSupervisionDecision::Deny
        );

        let io = TorRuntimeOptInProcessSupervisionScaffold::evaluate_tor_process_io_placeholder();
        assert!(!io.stdout_streamed);
        assert!(!io.stderr_streamed);

        let restart =
            TorRuntimeOptInProcessSupervisionScaffold::evaluate_tor_process_restart_placeholder();
        assert!(!restart.restart_policy_active);
        assert!(!restart.shutdown_signal_sent);

        let readiness =
            TorRuntimeOptInProcessSupervisionScaffold::evaluate_tor_live_readiness_placeholder();
        assert!(!readiness.readiness_derived_from_live_process);
    }

    #[test]
    fn supervision_planned_when_prerequisites_met_and_opted_in() {
        let _lock = env_test_lock();
        let original_binary = std::env::var(BINARY_ENV_VAR).ok();
        let temp =
            std::env::temp_dir().join(format!("ltor-supervision-present-{}", std::process::id()));
        std::fs::write(&temp, b"").expect("temp file");
        std::env::set_var(BINARY_ENV_VAR, temp.to_string_lossy().as_ref());
        std::env::set_var("LTOR_RUN_TOR_RUNTIME_TESTS", "1");

        let supervision = plan_tor_runtime_opt_in_process_supervision();

        std::env::remove_var("LTOR_RUN_TOR_RUNTIME_TESTS");
        match original_binary {
            Some(value) => std::env::set_var(BINARY_ENV_VAR, value),
            None => std::env::remove_var(BINARY_ENV_VAR),
        }
        let _ = std::fs::remove_file(temp);

        assert!(supervision.tor_binary_detection_prerequisite_met);
        assert!(supervision.tor_launch_command_prerequisite_met);
        assert_eq!(
            supervision.tor_opt_in_process_supervision_state,
            "supervision_planned"
        );
        assert!(!supervision.tor_process_spawned);
    }
}
