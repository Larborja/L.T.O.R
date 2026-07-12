//! Tor runtime private-alpha live launch manual validation checkpoint (diagnostics/check-only).
//!
//! Consolidates the live-spawn scaffold chain and documents manual validation required before any
//! future branch may spawn Tor locally. Does not spawn Tor, execute Tor, connect, query the control
//! port, probe SOCKS, apply CEF proxy settings, or unlock browsing in CI/default runtime.

use ltor_core::{
    DEFAULT_CEF_PROXY_APPLY_PERFORMED, DEFAULT_CLEARNET_FALLBACK_ALLOWED,
    DEFAULT_PROXY_BYPASS_ALLOWED, DEFAULT_TOR_BINARY_EXECUTED,
    DEFAULT_TOR_BOOTSTRAP_PROGRESS_PARSED_FROM_LIVE_OUTPUT, DEFAULT_TOR_CONTROL_PORT_QUERIED,
    DEFAULT_TOR_CONTROL_PORT_USED, DEFAULT_TOR_DNS_LEAK_TEST_PERFORMED, DEFAULT_TOR_KILL_ATTEMPTED,
    DEFAULT_TOR_LAUNCH_NETWORK_VALIDATION_PERFORMED, DEFAULT_TOR_LAUNCH_UNLOCKS_EXTERNAL_BROWSING,
    DEFAULT_TOR_MANUAL_LAUNCH_DNS_LEAK_WARNING_PRESENT,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_LAUNCH_MANUAL_VALIDATION_AUTHORIZES_BROWSING,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_LAUNCH_MANUAL_VALIDATION_AUTHORIZES_CEF_PROXY_APPLY,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_LAUNCH_MANUAL_VALIDATION_AUTHORIZES_LIVE_SPAWN,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_LAUNCH_MANUAL_VALIDATION_AUTHORIZES_READINESS,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_LAUNCH_MANUAL_VALIDATION_BUNDLED_TOR_BINARY_ALLOWED,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_LAUNCH_MANUAL_VALIDATION_CHECK_COMMAND,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_LAUNCH_MANUAL_VALIDATION_DECISION,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_LAUNCH_MANUAL_VALIDATION_DIAGNOSTICS_ONLY,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_LAUNCH_MANUAL_VALIDATION_ENABLED,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_LAUNCH_MANUAL_VALIDATION_ENABLED_BY_DEFAULT,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_LAUNCH_MANUAL_VALIDATION_FUTURE_BRANCH_RECOMMENDATION,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_LAUNCH_MANUAL_VALIDATION_LOCAL_TOR_BINARY_MUST_BE_DEVELOPER_SUPPLIED,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_LAUNCH_MANUAL_VALIDATION_MANUAL_VALIDATION_REQUIRED_BEFORE_LIVE_SPAWN,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_LAUNCH_MANUAL_VALIDATION_PUBLIC_RELEASE_READY,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_LAUNCH_MANUAL_VALIDATION_REQUIRES_BOOTSTRAP_PROGRESS_PARSER,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_LAUNCH_MANUAL_VALIDATION_REQUIRES_EXPLICIT_OPT_IN,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_LAUNCH_MANUAL_VALIDATION_REQUIRES_FUTURE_LIVE_SPAWN_BRANCH,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_LAUNCH_MANUAL_VALIDATION_REQUIRES_IMPLEMENTATION_GATE,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_LAUNCH_MANUAL_VALIDATION_REQUIRES_LIVE_SPAWN_PLANNING,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_LAUNCH_MANUAL_VALIDATION_REQUIRES_LOCAL_PROCESS_SPAWN_OPT_IN,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_LAUNCH_MANUAL_VALIDATION_REQUIRES_PROCESS_HANDLE_LIFECYCLE,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_LAUNCH_MANUAL_VALIDATION_REQUIRES_READINESS_FROM_BOOTSTRAP,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_LAUNCH_MANUAL_VALIDATION_REQUIRES_SHUTDOWN_CLEANUP,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_LAUNCH_MANUAL_VALIDATION_REQUIRES_STDOUT_STDERR_CAPTURE,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_LAUNCH_MANUAL_VALIDATION_STATE, DEFAULT_TOR_PROCESS_ID_ASSIGNED,
    DEFAULT_TOR_PROCESS_OUTPUT_PARSED, DEFAULT_TOR_PROCESS_SPAWNED,
    DEFAULT_TOR_PROCESS_STDERR_STREAMED, DEFAULT_TOR_PROCESS_STDOUT_STREAMED,
    DEFAULT_TOR_READINESS_DERIVED_FROM_LIVE_OUTPUT,
    DEFAULT_TOR_READINESS_DERIVED_FROM_LIVE_PROCESS, DEFAULT_TOR_RUNTIME_DIRECTORY_DELETED,
    DEFAULT_TOR_SHUTDOWN_SIGNAL_SENT, DEFAULT_TOR_SOCKS_PORT_PROBED, DEFAULT_TOR_WAIT_ATTEMPTED,
};

use crate::{
    plan_tor_runtime_private_alpha_bootstrap_progress_parser,
    plan_tor_runtime_private_alpha_live_spawn_implementation_gate,
    plan_tor_runtime_private_alpha_live_spawn_planning,
    plan_tor_runtime_private_alpha_local_process_spawn_opt_in,
    plan_tor_runtime_private_alpha_process_handle_lifecycle,
    plan_tor_runtime_private_alpha_readiness_from_bootstrap,
    plan_tor_runtime_private_alpha_shutdown_cleanup,
    plan_tor_runtime_private_alpha_stdout_stderr_capture, tor_runtime_tests_enabled,
    TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorRuntimePrivateAlphaLiveLaunchManualValidationState {
    LiveLaunchManualValidationCheckpointOnly,
    ManualValidationRequiredBeforeLiveSpawn,
    FutureLiveSpawnBranchRequired,
    ExplicitOptInRequired,
    NotReadyForLiveSpawn,
    NotReadyForBrowsing,
    InertInCi,
    Unknown,
}

impl TorRuntimePrivateAlphaLiveLaunchManualValidationState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::LiveLaunchManualValidationCheckpointOnly => {
                "live_launch_manual_validation_checkpoint_only"
            }
            Self::ManualValidationRequiredBeforeLiveSpawn => {
                "manual_validation_required_before_live_spawn"
            }
            Self::FutureLiveSpawnBranchRequired => "future_live_spawn_branch_required",
            Self::ExplicitOptInRequired => "explicit_opt_in_required",
            Self::NotReadyForLiveSpawn => "not_ready_for_live_spawn",
            Self::NotReadyForBrowsing => "not_ready_for_browsing",
            Self::InertInCi => "inert_in_ci",
            Self::Unknown => "unknown",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorRuntimePrivateAlphaLiveLaunchManualValidationDecision {
    Deny,
    Block,
    LiveLaunchManualValidationCheckpointOnly,
    ManualValidationRequiredBeforeLiveSpawn,
    FutureLiveSpawnBranchRequired,
    NotReadyForLiveSpawn,
    NotReadyForBrowsing,
}

impl TorRuntimePrivateAlphaLiveLaunchManualValidationDecision {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Deny => "deny",
            Self::Block => "block",
            Self::LiveLaunchManualValidationCheckpointOnly => {
                "live_launch_manual_validation_checkpoint_only"
            }
            Self::ManualValidationRequiredBeforeLiveSpawn => {
                "manual_validation_required_before_live_spawn"
            }
            Self::FutureLiveSpawnBranchRequired => "future_live_spawn_branch_required",
            Self::NotReadyForLiveSpawn => "not_ready_for_live_spawn",
            Self::NotReadyForBrowsing => "not_ready_for_browsing",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorRuntimePrivateAlphaLiveLaunchManualValidationPlaceholderResult {
    pub state: TorRuntimePrivateAlphaLiveLaunchManualValidationState,
    pub decision: TorRuntimePrivateAlphaLiveLaunchManualValidationDecision,
    pub future_branch_recommendation: TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation,
    pub reason_code: &'static str,
    pub user_safe_message: &'static str,
    pub placeholder_only: bool,
    pub manual_validation_required_before_live_spawn: bool,
    pub local_tor_binary_must_be_developer_supplied: bool,
    pub bundled_tor_binary_allowed: bool,
    pub authorizes_live_spawn: bool,
    pub authorizes_readiness: bool,
    pub authorizes_browsing: bool,
    pub authorizes_cef_proxy_apply: bool,
    pub public_release_ready: bool,
    pub binary_executed: bool,
    pub process_spawned: bool,
    pub process_id_assigned: bool,
    pub stdout_streamed: bool,
    pub stderr_streamed: bool,
    pub process_output_parsed: bool,
    pub bootstrap_progress_parsed_from_live_output: bool,
    pub readiness_derived_from_live_process: bool,
    pub readiness_derived_from_live_output: bool,
    pub shutdown_signal_sent: bool,
    pub kill_attempted: bool,
    pub wait_attempted: bool,
    pub runtime_directory_deleted: bool,
    pub control_port_used: bool,
    pub control_port_queried: bool,
    pub socks_port_probed: bool,
    pub external_browsing_unlocked: bool,
    pub cef_proxy_apply_performed: bool,
    pub network_validation_performed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorRuntimePrivateAlphaLiveLaunchManualValidationDiagnostics {
    pub tor_private_alpha_live_launch_manual_validation_enabled: bool,
    pub tor_private_alpha_live_launch_manual_validation_enabled_by_default: bool,
    pub tor_private_alpha_live_launch_manual_validation_diagnostics_only: bool,
    pub tor_private_alpha_live_launch_manual_validation_state: &'static str,
    pub tor_private_alpha_live_launch_manual_validation_decision: &'static str,
    pub tor_private_alpha_live_launch_manual_validation_requires_explicit_opt_in: bool,
    pub tor_private_alpha_live_launch_manual_validation_requires_shutdown_cleanup: bool,
    pub tor_private_alpha_live_launch_manual_validation_requires_readiness_from_bootstrap: bool,
    pub tor_private_alpha_live_launch_manual_validation_requires_bootstrap_progress_parser: bool,
    pub tor_private_alpha_live_launch_manual_validation_requires_stdout_stderr_capture: bool,
    pub tor_private_alpha_live_launch_manual_validation_requires_process_handle_lifecycle: bool,
    pub tor_private_alpha_live_launch_manual_validation_requires_local_process_spawn_opt_in: bool,
    pub tor_private_alpha_live_launch_manual_validation_requires_implementation_gate: bool,
    pub tor_private_alpha_live_launch_manual_validation_requires_live_spawn_planning: bool,
    pub tor_private_alpha_live_launch_manual_validation_requires_future_live_spawn_branch: bool,
    pub tor_private_alpha_live_launch_manual_validation_manual_validation_required_before_live_spawn:
        bool,
    pub tor_private_alpha_live_launch_manual_validation_local_tor_binary_must_be_developer_supplied:
        bool,
    pub tor_private_alpha_live_launch_manual_validation_bundled_tor_binary_allowed: bool,
    pub tor_private_alpha_live_launch_manual_validation_authorizes_live_spawn: bool,
    pub tor_private_alpha_live_launch_manual_validation_authorizes_readiness: bool,
    pub tor_private_alpha_live_launch_manual_validation_authorizes_browsing: bool,
    pub tor_private_alpha_live_launch_manual_validation_authorizes_cef_proxy_apply: bool,
    pub tor_private_alpha_live_launch_manual_validation_public_release_ready: bool,
    pub tor_private_alpha_live_launch_manual_validation_future_branch_recommendation: &'static str,
    pub tor_binary_executed: bool,
    pub tor_process_spawned: bool,
    pub tor_process_id_assigned: bool,
    pub tor_process_stdout_streamed: bool,
    pub tor_process_stderr_streamed: bool,
    pub tor_process_output_parsed: bool,
    pub tor_bootstrap_progress_parsed_from_live_output: bool,
    pub tor_readiness_derived_from_live_process: bool,
    pub tor_readiness_derived_from_live_output: bool,
    pub tor_shutdown_signal_sent: bool,
    pub tor_kill_attempted: bool,
    pub tor_wait_attempted: bool,
    pub tor_runtime_directory_deleted: bool,
    pub tor_control_port_used: bool,
    pub tor_control_port_queried: bool,
    pub tor_socks_port_probed: bool,
    pub network_validation_performed: bool,
    pub dns_leak_test_performed: bool,
    pub cef_proxy_apply_performed: bool,
    pub external_browsing_unlocked: bool,
    pub direct_clearnet_fallback_allowed: bool,
    pub proxy_bypass_allowed: bool,
    pub dns_leak_warning_present: bool,
    pub tor_upstream_live_launch_manual_validation_prerequisites_met: bool,
    pub tor_private_alpha_live_launch_manual_validation_check_command: &'static str,
}

impl TorRuntimePrivateAlphaLiveLaunchManualValidationDiagnostics {
    pub fn scaffold_defaults() -> Self {
        plan_tor_runtime_private_alpha_live_launch_manual_validation()
    }

    pub fn is_live_launch_manual_validation_inert_by_default(&self) -> bool {
        self.tor_private_alpha_live_launch_manual_validation_enabled
            && !self.tor_private_alpha_live_launch_manual_validation_enabled_by_default
            && self.tor_private_alpha_live_launch_manual_validation_diagnostics_only
            && self.tor_private_alpha_live_launch_manual_validation_requires_explicit_opt_in
            && self.tor_private_alpha_live_launch_manual_validation_requires_shutdown_cleanup
            && self
                .tor_private_alpha_live_launch_manual_validation_requires_readiness_from_bootstrap
            && self
                .tor_private_alpha_live_launch_manual_validation_requires_bootstrap_progress_parser
            && self.tor_private_alpha_live_launch_manual_validation_requires_stdout_stderr_capture
            && self.tor_private_alpha_live_launch_manual_validation_requires_process_handle_lifecycle
            && self
                .tor_private_alpha_live_launch_manual_validation_requires_local_process_spawn_opt_in
            && self.tor_private_alpha_live_launch_manual_validation_requires_implementation_gate
            && self.tor_private_alpha_live_launch_manual_validation_requires_live_spawn_planning
            && self
                .tor_private_alpha_live_launch_manual_validation_requires_future_live_spawn_branch
            && self
                .tor_private_alpha_live_launch_manual_validation_manual_validation_required_before_live_spawn
            && self
                .tor_private_alpha_live_launch_manual_validation_local_tor_binary_must_be_developer_supplied
            && !self.tor_private_alpha_live_launch_manual_validation_bundled_tor_binary_allowed
            && !self.tor_private_alpha_live_launch_manual_validation_authorizes_live_spawn
            && !self.tor_private_alpha_live_launch_manual_validation_authorizes_readiness
            && !self.tor_private_alpha_live_launch_manual_validation_authorizes_browsing
            && !self.tor_private_alpha_live_launch_manual_validation_authorizes_cef_proxy_apply
            && !self.tor_private_alpha_live_launch_manual_validation_public_release_ready
            && !self.tor_binary_executed
            && !self.tor_process_spawned
            && !self.tor_process_id_assigned
            && !self.tor_process_stdout_streamed
            && !self.tor_process_stderr_streamed
            && !self.tor_process_output_parsed
            && !self.tor_bootstrap_progress_parsed_from_live_output
            && !self.tor_readiness_derived_from_live_process
            && !self.tor_readiness_derived_from_live_output
            && !self.tor_shutdown_signal_sent
            && !self.tor_kill_attempted
            && !self.tor_wait_attempted
            && !self.tor_runtime_directory_deleted
            && !self.tor_control_port_used
            && !self.tor_control_port_queried
            && !self.tor_socks_port_probed
            && !self.network_validation_performed
            && !self.dns_leak_test_performed
            && !self.cef_proxy_apply_performed
            && !self.external_browsing_unlocked
            && !self.direct_clearnet_fallback_allowed
            && !self.proxy_bypass_allowed
            && self.dns_leak_warning_present
            && self.tor_upstream_live_launch_manual_validation_prerequisites_met
    }

    pub fn live_launch_manual_validation_blocks_spawn_and_not_ready_for_browsing(&self) -> bool {
        self.tor_upstream_live_launch_manual_validation_prerequisites_met
            && self
                .tor_private_alpha_live_launch_manual_validation_manual_validation_required_before_live_spawn
            && !self.tor_private_alpha_live_launch_manual_validation_authorizes_live_spawn
            && !self.tor_private_alpha_live_launch_manual_validation_authorizes_readiness
            && !self.tor_private_alpha_live_launch_manual_validation_authorizes_browsing
            && !self.tor_private_alpha_live_launch_manual_validation_authorizes_cef_proxy_apply
            && !self.tor_private_alpha_live_launch_manual_validation_public_release_ready
            && (self.tor_private_alpha_live_launch_manual_validation_decision
                == "live_launch_manual_validation_checkpoint_only"
                || self.tor_private_alpha_live_launch_manual_validation_decision
                    == "manual_validation_required_before_live_spawn"
                || self.tor_private_alpha_live_launch_manual_validation_decision
                    == "future_live_spawn_branch_required"
                || self.tor_private_alpha_live_launch_manual_validation_decision
                    == "not_ready_for_live_spawn"
                || self.tor_private_alpha_live_launch_manual_validation_decision
                    == "not_ready_for_browsing")
    }
}

pub struct TorRuntimePrivateAlphaLiveLaunchManualValidationScaffold;

impl TorRuntimePrivateAlphaLiveLaunchManualValidationScaffold {
    pub fn evaluate_tor_private_alpha_live_launch_manual_validation_placeholder(
    ) -> TorRuntimePrivateAlphaLiveLaunchManualValidationPlaceholderResult {
        manual_validation_scaffold_only_result(
            TorRuntimePrivateAlphaLiveLaunchManualValidationState::LiveLaunchManualValidationCheckpointOnly,
            TorRuntimePrivateAlphaLiveLaunchManualValidationDecision::LiveLaunchManualValidationCheckpointOnly,
            TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::ManualValidationRequired,
            "tor_private_alpha_live_launch_manual_validation_checkpoint_only",
            "Private-alpha live launch manual validation checkpoint is diagnostics-only and disabled by default.",
        )
    }

    pub fn evaluate_tor_private_alpha_live_launch_manual_validation_prerequisites_placeholder(
    ) -> TorRuntimePrivateAlphaLiveLaunchManualValidationPlaceholderResult {
        manual_validation_scaffold_only_result(
            TorRuntimePrivateAlphaLiveLaunchManualValidationState::ExplicitOptInRequired,
            TorRuntimePrivateAlphaLiveLaunchManualValidationDecision::Block,
            TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::ManualValidationRequired,
            "tor_private_alpha_live_launch_manual_validation_prerequisites_required",
            "Live launch manual validation requires explicit private-alpha opt-in and upstream scaffolds.",
        )
    }

    pub fn evaluate_tor_private_alpha_live_launch_manual_validation_ci_inertness_placeholder(
    ) -> TorRuntimePrivateAlphaLiveLaunchManualValidationPlaceholderResult {
        manual_validation_scaffold_only_result(
            TorRuntimePrivateAlphaLiveLaunchManualValidationState::InertInCi,
            TorRuntimePrivateAlphaLiveLaunchManualValidationDecision::Deny,
            TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::Blocked,
            "tor_private_alpha_live_launch_manual_validation_inert_in_ci",
            "Live launch manual validation remains inert in CI and default runtime.",
        )
    }

    pub fn evaluate_tor_private_alpha_live_launch_manual_validation_release_readiness_placeholder(
    ) -> TorRuntimePrivateAlphaLiveLaunchManualValidationPlaceholderResult {
        manual_validation_scaffold_only_result(
            TorRuntimePrivateAlphaLiveLaunchManualValidationState::ManualValidationRequiredBeforeLiveSpawn,
            TorRuntimePrivateAlphaLiveLaunchManualValidationDecision::ManualValidationRequiredBeforeLiveSpawn,
            TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::NotReadyForLiveSpawn,
            "tor_private_alpha_live_launch_manual_validation_release_not_ready",
            "Public release remains not ready; manual validation is required before any live spawn branch.",
        )
    }

    pub fn evaluate_tor_private_alpha_live_launch_manual_validation_unlock_placeholder(
    ) -> TorRuntimePrivateAlphaLiveLaunchManualValidationPlaceholderResult {
        manual_validation_scaffold_only_result(
            TorRuntimePrivateAlphaLiveLaunchManualValidationState::NotReadyForBrowsing,
            TorRuntimePrivateAlphaLiveLaunchManualValidationDecision::Deny,
            TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::Blocked,
            "tor_private_alpha_live_launch_manual_validation_unlock_denied",
            "Live launch manual validation does not unlock live spawn, CEF proxy apply, readiness, or external browsing.",
        )
    }
}

fn manual_validation_scaffold_only_result(
    state: TorRuntimePrivateAlphaLiveLaunchManualValidationState,
    decision: TorRuntimePrivateAlphaLiveLaunchManualValidationDecision,
    future_branch_recommendation: TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation,
    reason_code: &'static str,
    user_safe_message: &'static str,
) -> TorRuntimePrivateAlphaLiveLaunchManualValidationPlaceholderResult {
    TorRuntimePrivateAlphaLiveLaunchManualValidationPlaceholderResult {
        state,
        decision,
        future_branch_recommendation,
        reason_code,
        user_safe_message,
        placeholder_only: true,
        manual_validation_required_before_live_spawn: true,
        local_tor_binary_must_be_developer_supplied: true,
        bundled_tor_binary_allowed: false,
        authorizes_live_spawn: false,
        authorizes_readiness: false,
        authorizes_browsing: false,
        authorizes_cef_proxy_apply: false,
        public_release_ready: false,
        binary_executed: false,
        process_spawned: false,
        process_id_assigned: false,
        stdout_streamed: false,
        stderr_streamed: false,
        process_output_parsed: false,
        bootstrap_progress_parsed_from_live_output: false,
        readiness_derived_from_live_process: false,
        readiness_derived_from_live_output: false,
        shutdown_signal_sent: false,
        kill_attempted: false,
        wait_attempted: false,
        runtime_directory_deleted: false,
        control_port_used: false,
        control_port_queried: false,
        socks_port_probed: false,
        external_browsing_unlocked: false,
        cef_proxy_apply_performed: false,
        network_validation_performed: false,
    }
}

fn derive_validation_state(
    explicit_opt_in: bool,
    all_met: bool,
    manual_validation_required: bool,
) -> TorRuntimePrivateAlphaLiveLaunchManualValidationState {
    if !all_met {
        return TorRuntimePrivateAlphaLiveLaunchManualValidationState::NotReadyForLiveSpawn;
    }
    if !explicit_opt_in {
        return TorRuntimePrivateAlphaLiveLaunchManualValidationState::LiveLaunchManualValidationCheckpointOnly;
    }
    if manual_validation_required {
        return TorRuntimePrivateAlphaLiveLaunchManualValidationState::FutureLiveSpawnBranchRequired;
    }
    TorRuntimePrivateAlphaLiveLaunchManualValidationState::NotReadyForBrowsing
}

fn derive_future_branch_recommendation(
    explicit_opt_in: bool,
    all_met: bool,
    manual_validation_required: bool,
) -> TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation {
    if !all_met {
        return TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::NotReadyForLiveSpawn;
    }
    if !explicit_opt_in {
        return TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::ManualValidationRequired;
    }
    if manual_validation_required {
        return TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::FutureLiveSpawnRequiresExplicitBranch;
    }
    TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::NotReadyForLiveSpawn
}

/// Plans private-alpha live launch manual validation labels without authorizing live spawn.
pub fn plan_tor_runtime_private_alpha_live_launch_manual_validation(
) -> TorRuntimePrivateAlphaLiveLaunchManualValidationDiagnostics {
    let cleanup = plan_tor_runtime_private_alpha_shutdown_cleanup();
    let readiness = plan_tor_runtime_private_alpha_readiness_from_bootstrap();
    let parser = plan_tor_runtime_private_alpha_bootstrap_progress_parser();
    let capture = plan_tor_runtime_private_alpha_stdout_stderr_capture();
    let lifecycle = plan_tor_runtime_private_alpha_process_handle_lifecycle();
    let local_spawn = plan_tor_runtime_private_alpha_local_process_spawn_opt_in();
    let implementation_gate = plan_tor_runtime_private_alpha_live_spawn_implementation_gate();
    let planning = plan_tor_runtime_private_alpha_live_spawn_planning();

    let shutdown_cleanup_met = cleanup.tor_upstream_shutdown_cleanup_prerequisites_met
        && DEFAULT_TOR_PRIVATE_ALPHA_LIVE_LAUNCH_MANUAL_VALIDATION_REQUIRES_SHUTDOWN_CLEANUP;
    let readiness_met = readiness.tor_upstream_readiness_from_bootstrap_prerequisites_met
        && DEFAULT_TOR_PRIVATE_ALPHA_LIVE_LAUNCH_MANUAL_VALIDATION_REQUIRES_READINESS_FROM_BOOTSTRAP;
    let parser_met = parser.tor_upstream_bootstrap_progress_parser_prerequisites_met
        && DEFAULT_TOR_PRIVATE_ALPHA_LIVE_LAUNCH_MANUAL_VALIDATION_REQUIRES_BOOTSTRAP_PROGRESS_PARSER;
    let capture_met = capture.tor_upstream_stdout_stderr_capture_prerequisites_met
        && DEFAULT_TOR_PRIVATE_ALPHA_LIVE_LAUNCH_MANUAL_VALIDATION_REQUIRES_STDOUT_STDERR_CAPTURE;
    let lifecycle_met = lifecycle.tor_upstream_process_handle_lifecycle_prerequisites_met
        && DEFAULT_TOR_PRIVATE_ALPHA_LIVE_LAUNCH_MANUAL_VALIDATION_REQUIRES_PROCESS_HANDLE_LIFECYCLE;
    let local_spawn_met = local_spawn.tor_upstream_local_process_spawn_opt_in_prerequisites_met
        && DEFAULT_TOR_PRIVATE_ALPHA_LIVE_LAUNCH_MANUAL_VALIDATION_REQUIRES_LOCAL_PROCESS_SPAWN_OPT_IN;
    let implementation_gate_met = implementation_gate
        .tor_upstream_live_spawn_implementation_gate_prerequisites_checked
        && DEFAULT_TOR_PRIVATE_ALPHA_LIVE_LAUNCH_MANUAL_VALIDATION_REQUIRES_IMPLEMENTATION_GATE;
    let planning_met = planning.tor_upstream_live_spawn_planning_prerequisites_checked
        && DEFAULT_TOR_PRIVATE_ALPHA_LIVE_LAUNCH_MANUAL_VALIDATION_REQUIRES_LIVE_SPAWN_PLANNING;
    let future_branch_met =
        DEFAULT_TOR_PRIVATE_ALPHA_LIVE_LAUNCH_MANUAL_VALIDATION_REQUIRES_FUTURE_LIVE_SPAWN_BRANCH;

    let all_met = shutdown_cleanup_met
        && readiness_met
        && parser_met
        && capture_met
        && lifecycle_met
        && local_spawn_met
        && implementation_gate_met
        && planning_met
        && future_branch_met;

    let explicit_opt_in = tor_runtime_tests_enabled();
    let manual_validation_required =
        DEFAULT_TOR_PRIVATE_ALPHA_LIVE_LAUNCH_MANUAL_VALIDATION_MANUAL_VALIDATION_REQUIRED_BEFORE_LIVE_SPAWN;
    let state = derive_validation_state(explicit_opt_in, all_met, manual_validation_required);
    let future_branch =
        derive_future_branch_recommendation(explicit_opt_in, all_met, manual_validation_required);

    TorRuntimePrivateAlphaLiveLaunchManualValidationDiagnostics {
        tor_private_alpha_live_launch_manual_validation_enabled:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_LAUNCH_MANUAL_VALIDATION_ENABLED,
        tor_private_alpha_live_launch_manual_validation_enabled_by_default:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_LAUNCH_MANUAL_VALIDATION_ENABLED_BY_DEFAULT,
        tor_private_alpha_live_launch_manual_validation_diagnostics_only:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_LAUNCH_MANUAL_VALIDATION_DIAGNOSTICS_ONLY,
        tor_private_alpha_live_launch_manual_validation_state: if !explicit_opt_in && all_met {
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_LAUNCH_MANUAL_VALIDATION_STATE
        } else {
            state.as_str()
        },
        tor_private_alpha_live_launch_manual_validation_decision:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_LAUNCH_MANUAL_VALIDATION_DECISION,
        tor_private_alpha_live_launch_manual_validation_requires_explicit_opt_in:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_LAUNCH_MANUAL_VALIDATION_REQUIRES_EXPLICIT_OPT_IN,
        tor_private_alpha_live_launch_manual_validation_requires_shutdown_cleanup:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_LAUNCH_MANUAL_VALIDATION_REQUIRES_SHUTDOWN_CLEANUP,
        tor_private_alpha_live_launch_manual_validation_requires_readiness_from_bootstrap:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_LAUNCH_MANUAL_VALIDATION_REQUIRES_READINESS_FROM_BOOTSTRAP,
        tor_private_alpha_live_launch_manual_validation_requires_bootstrap_progress_parser:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_LAUNCH_MANUAL_VALIDATION_REQUIRES_BOOTSTRAP_PROGRESS_PARSER,
        tor_private_alpha_live_launch_manual_validation_requires_stdout_stderr_capture:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_LAUNCH_MANUAL_VALIDATION_REQUIRES_STDOUT_STDERR_CAPTURE,
        tor_private_alpha_live_launch_manual_validation_requires_process_handle_lifecycle:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_LAUNCH_MANUAL_VALIDATION_REQUIRES_PROCESS_HANDLE_LIFECYCLE,
        tor_private_alpha_live_launch_manual_validation_requires_local_process_spawn_opt_in:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_LAUNCH_MANUAL_VALIDATION_REQUIRES_LOCAL_PROCESS_SPAWN_OPT_IN,
        tor_private_alpha_live_launch_manual_validation_requires_implementation_gate:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_LAUNCH_MANUAL_VALIDATION_REQUIRES_IMPLEMENTATION_GATE,
        tor_private_alpha_live_launch_manual_validation_requires_live_spawn_planning:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_LAUNCH_MANUAL_VALIDATION_REQUIRES_LIVE_SPAWN_PLANNING,
        tor_private_alpha_live_launch_manual_validation_requires_future_live_spawn_branch:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_LAUNCH_MANUAL_VALIDATION_REQUIRES_FUTURE_LIVE_SPAWN_BRANCH,
        tor_private_alpha_live_launch_manual_validation_manual_validation_required_before_live_spawn:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_LAUNCH_MANUAL_VALIDATION_MANUAL_VALIDATION_REQUIRED_BEFORE_LIVE_SPAWN,
        tor_private_alpha_live_launch_manual_validation_local_tor_binary_must_be_developer_supplied:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_LAUNCH_MANUAL_VALIDATION_LOCAL_TOR_BINARY_MUST_BE_DEVELOPER_SUPPLIED,
        tor_private_alpha_live_launch_manual_validation_bundled_tor_binary_allowed:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_LAUNCH_MANUAL_VALIDATION_BUNDLED_TOR_BINARY_ALLOWED,
        tor_private_alpha_live_launch_manual_validation_authorizes_live_spawn:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_LAUNCH_MANUAL_VALIDATION_AUTHORIZES_LIVE_SPAWN,
        tor_private_alpha_live_launch_manual_validation_authorizes_readiness:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_LAUNCH_MANUAL_VALIDATION_AUTHORIZES_READINESS,
        tor_private_alpha_live_launch_manual_validation_authorizes_browsing:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_LAUNCH_MANUAL_VALIDATION_AUTHORIZES_BROWSING,
        tor_private_alpha_live_launch_manual_validation_authorizes_cef_proxy_apply:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_LAUNCH_MANUAL_VALIDATION_AUTHORIZES_CEF_PROXY_APPLY,
        tor_private_alpha_live_launch_manual_validation_public_release_ready:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_LAUNCH_MANUAL_VALIDATION_PUBLIC_RELEASE_READY,
        tor_private_alpha_live_launch_manual_validation_future_branch_recommendation: if !explicit_opt_in
        {
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_LAUNCH_MANUAL_VALIDATION_FUTURE_BRANCH_RECOMMENDATION
        } else {
            future_branch.as_str()
        },
        tor_binary_executed: DEFAULT_TOR_BINARY_EXECUTED,
        tor_process_spawned: DEFAULT_TOR_PROCESS_SPAWNED,
        tor_process_id_assigned: DEFAULT_TOR_PROCESS_ID_ASSIGNED,
        tor_process_stdout_streamed: DEFAULT_TOR_PROCESS_STDOUT_STREAMED,
        tor_process_stderr_streamed: DEFAULT_TOR_PROCESS_STDERR_STREAMED,
        tor_process_output_parsed: DEFAULT_TOR_PROCESS_OUTPUT_PARSED,
        tor_bootstrap_progress_parsed_from_live_output:
            DEFAULT_TOR_BOOTSTRAP_PROGRESS_PARSED_FROM_LIVE_OUTPUT,
        tor_readiness_derived_from_live_process: DEFAULT_TOR_READINESS_DERIVED_FROM_LIVE_PROCESS,
        tor_readiness_derived_from_live_output: DEFAULT_TOR_READINESS_DERIVED_FROM_LIVE_OUTPUT,
        tor_shutdown_signal_sent: DEFAULT_TOR_SHUTDOWN_SIGNAL_SENT,
        tor_kill_attempted: DEFAULT_TOR_KILL_ATTEMPTED,
        tor_wait_attempted: DEFAULT_TOR_WAIT_ATTEMPTED,
        tor_runtime_directory_deleted: DEFAULT_TOR_RUNTIME_DIRECTORY_DELETED,
        tor_control_port_used: DEFAULT_TOR_CONTROL_PORT_USED,
        tor_control_port_queried: DEFAULT_TOR_CONTROL_PORT_QUERIED,
        tor_socks_port_probed: DEFAULT_TOR_SOCKS_PORT_PROBED,
        network_validation_performed: DEFAULT_TOR_LAUNCH_NETWORK_VALIDATION_PERFORMED,
        dns_leak_test_performed: DEFAULT_TOR_DNS_LEAK_TEST_PERFORMED,
        cef_proxy_apply_performed: DEFAULT_CEF_PROXY_APPLY_PERFORMED,
        external_browsing_unlocked: DEFAULT_TOR_LAUNCH_UNLOCKS_EXTERNAL_BROWSING,
        direct_clearnet_fallback_allowed: DEFAULT_CLEARNET_FALLBACK_ALLOWED,
        proxy_bypass_allowed: DEFAULT_PROXY_BYPASS_ALLOWED,
        dns_leak_warning_present: DEFAULT_TOR_MANUAL_LAUNCH_DNS_LEAK_WARNING_PRESENT,
        tor_upstream_live_launch_manual_validation_prerequisites_met: all_met,
        tor_private_alpha_live_launch_manual_validation_check_command:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_LAUNCH_MANUAL_VALIDATION_CHECK_COMMAND,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_env_lock::ClearedTorRuntimeTestEnv;

    #[test]
    fn live_launch_manual_validation_remains_inert_by_default() {
        let _env = ClearedTorRuntimeTestEnv::new();

        let validation =
            TorRuntimePrivateAlphaLiveLaunchManualValidationDiagnostics::scaffold_defaults();
        assert!(validation.is_live_launch_manual_validation_inert_by_default());
        assert!(validation.live_launch_manual_validation_blocks_spawn_and_not_ready_for_browsing());
        assert!(!validation.tor_private_alpha_live_launch_manual_validation_enabled_by_default);
        assert!(validation.tor_private_alpha_live_launch_manual_validation_diagnostics_only);
        assert!(
            validation.tor_private_alpha_live_launch_manual_validation_requires_explicit_opt_in
        );
        assert!(
            validation.tor_private_alpha_live_launch_manual_validation_requires_shutdown_cleanup
        );
        assert!(
            validation
                .tor_private_alpha_live_launch_manual_validation_requires_readiness_from_bootstrap
        );
        assert!(
            validation
                .tor_private_alpha_live_launch_manual_validation_requires_bootstrap_progress_parser
        );
        assert!(
            validation
                .tor_private_alpha_live_launch_manual_validation_requires_stdout_stderr_capture
        );
        assert!(
            validation
                .tor_private_alpha_live_launch_manual_validation_requires_process_handle_lifecycle
        );
        assert!(
            validation.tor_private_alpha_live_launch_manual_validation_requires_local_process_spawn_opt_in
        );
        assert!(
            validation.tor_private_alpha_live_launch_manual_validation_requires_implementation_gate
        );
        assert!(
            validation.tor_private_alpha_live_launch_manual_validation_requires_live_spawn_planning
        );
        assert!(
            validation
                .tor_private_alpha_live_launch_manual_validation_requires_future_live_spawn_branch
        );
        assert!(
            validation.tor_private_alpha_live_launch_manual_validation_manual_validation_required_before_live_spawn
        );
        assert!(
            validation.tor_private_alpha_live_launch_manual_validation_local_tor_binary_must_be_developer_supplied
        );
        assert!(
            !validation.tor_private_alpha_live_launch_manual_validation_bundled_tor_binary_allowed
        );
        assert!(!validation.tor_private_alpha_live_launch_manual_validation_authorizes_live_spawn);
        assert!(!validation.tor_private_alpha_live_launch_manual_validation_authorizes_readiness);
        assert!(!validation.tor_private_alpha_live_launch_manual_validation_authorizes_browsing);
        assert!(
            !validation.tor_private_alpha_live_launch_manual_validation_authorizes_cef_proxy_apply
        );
        assert!(!validation.tor_private_alpha_live_launch_manual_validation_public_release_ready);
        assert!(!validation.tor_binary_executed);
        assert!(!validation.tor_process_spawned);
        assert!(!validation.tor_process_id_assigned);
        assert!(!validation.tor_process_stdout_streamed);
        assert!(!validation.tor_process_stderr_streamed);
        assert!(!validation.tor_process_output_parsed);
        assert!(!validation.tor_bootstrap_progress_parsed_from_live_output);
        assert!(!validation.tor_readiness_derived_from_live_process);
        assert!(!validation.tor_readiness_derived_from_live_output);
        assert!(!validation.tor_shutdown_signal_sent);
        assert!(!validation.tor_kill_attempted);
        assert!(!validation.tor_wait_attempted);
        assert!(!validation.tor_runtime_directory_deleted);
        assert!(!validation.tor_control_port_used);
        assert!(!validation.tor_control_port_queried);
        assert!(!validation.tor_socks_port_probed);
        assert!(!validation.cef_proxy_apply_performed);
        assert!(!validation.external_browsing_unlocked);
        assert!(validation.tor_upstream_live_launch_manual_validation_prerequisites_met);
        assert_eq!(
            validation.tor_private_alpha_live_launch_manual_validation_state,
            "live_launch_manual_validation_checkpoint_only"
        );
        assert_eq!(
            validation.tor_private_alpha_live_launch_manual_validation_decision,
            "live_launch_manual_validation_checkpoint_only"
        );
        assert_eq!(
            validation.tor_private_alpha_live_launch_manual_validation_future_branch_recommendation,
            "manual_validation_required"
        );
        assert_eq!(
            validation.tor_private_alpha_live_launch_manual_validation_check_command,
            "tor-runtime-private-alpha-live-launch-manual-validation-check"
        );
    }

    #[test]
    fn placeholder_evaluators_remain_manual_validation_checkpoint_without_live_spawn() {
        let validation = TorRuntimePrivateAlphaLiveLaunchManualValidationScaffold::evaluate_tor_private_alpha_live_launch_manual_validation_placeholder();
        assert!(validation.manual_validation_required_before_live_spawn);
        assert!(validation.local_tor_binary_must_be_developer_supplied);
        assert!(!validation.bundled_tor_binary_allowed);
        assert!(!validation.authorizes_live_spawn);
        assert_eq!(
            validation.state.as_str(),
            "live_launch_manual_validation_checkpoint_only"
        );

        let release = TorRuntimePrivateAlphaLiveLaunchManualValidationScaffold::evaluate_tor_private_alpha_live_launch_manual_validation_release_readiness_placeholder();
        assert!(!release.public_release_ready);
        assert_eq!(
            release.decision.as_str(),
            "manual_validation_required_before_live_spawn"
        );

        let unlock = TorRuntimePrivateAlphaLiveLaunchManualValidationScaffold::evaluate_tor_private_alpha_live_launch_manual_validation_unlock_placeholder();
        assert!(!unlock.authorizes_browsing);
        assert!(!unlock.authorizes_cef_proxy_apply);
    }

    #[test]
    fn live_launch_manual_validation_remains_blocked_when_opted_in() {
        let _env = ClearedTorRuntimeTestEnv::new();
        std::env::set_var("LTOR_RUN_TOR_RUNTIME_TESTS", "1");

        let validation = plan_tor_runtime_private_alpha_live_launch_manual_validation();
        assert!(validation.tor_upstream_live_launch_manual_validation_prerequisites_met);
        assert!(
            validation.tor_private_alpha_live_launch_manual_validation_manual_validation_required_before_live_spawn
        );
        assert!(!validation.tor_private_alpha_live_launch_manual_validation_authorizes_live_spawn);
        assert!(!validation.tor_process_spawned);
        assert_eq!(
            validation.tor_private_alpha_live_launch_manual_validation_decision,
            "live_launch_manual_validation_checkpoint_only"
        );
        assert_eq!(
            validation.tor_private_alpha_live_launch_manual_validation_state,
            "future_live_spawn_branch_required"
        );

        std::env::remove_var("LTOR_RUN_TOR_RUNTIME_TESTS");
    }
}
