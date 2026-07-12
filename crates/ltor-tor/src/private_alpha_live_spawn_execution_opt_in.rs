//! Tor runtime private-alpha live spawn execution opt-in gate (diagnostics/check-only).
//!
//! Introduces the first explicitly opt-in live spawn execution boundary while keeping CI/default
//! runtime inert. Models the execution path and strict conditions required to reach it without
//! spawning Tor, executing Tor, connecting, querying the control port, probing SOCKS, applying CEF
//! proxy settings, or unlocking browsing in CI/default runtime.

use ltor_core::{
    DEFAULT_CEF_PROXY_APPLY_PERFORMED, DEFAULT_CLEARNET_FALLBACK_ALLOWED,
    DEFAULT_PROXY_BYPASS_ALLOWED, DEFAULT_TOR_BINARY_EXECUTED,
    DEFAULT_TOR_BOOTSTRAP_PROGRESS_PARSED_FROM_LIVE_OUTPUT, DEFAULT_TOR_CONTROL_PORT_QUERIED,
    DEFAULT_TOR_CONTROL_PORT_USED, DEFAULT_TOR_DNS_LEAK_TEST_PERFORMED, DEFAULT_TOR_KILL_ATTEMPTED,
    DEFAULT_TOR_LAUNCH_NETWORK_VALIDATION_PERFORMED, DEFAULT_TOR_LAUNCH_UNLOCKS_EXTERNAL_BROWSING,
    DEFAULT_TOR_MANUAL_LAUNCH_DNS_LEAK_WARNING_PRESENT,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_OPT_IN_AUTHORIZES_BROWSING,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_OPT_IN_AUTHORIZES_CEF_PROXY_APPLY,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_OPT_IN_BLOCKED_BY_DEFAULT,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_OPT_IN_BOUNDARY_ADDED,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_OPT_IN_BOUNDARY_CALLED_BY_DEFAULT,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_OPT_IN_BOUNDARY_CALLED_IN_CI,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_OPT_IN_BUNDLED_TOR_BINARY_ALLOWED,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_OPT_IN_CHECK_COMMAND,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_OPT_IN_DECISION,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_OPT_IN_DIAGNOSTICS_ONLY,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_OPT_IN_ENABLED,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_OPT_IN_ENABLED_BY_DEFAULT,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_OPT_IN_FUTURE_BRANCH_RECOMMENDATION,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_OPT_IN_LOCAL_TOR_BINARY_MUST_BE_DEVELOPER_SUPPLIED,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_OPT_IN_PUBLIC_RELEASE_READY,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_OPT_IN_REQUIRES_EXPLICIT_OPT_IN,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_OPT_IN_REQUIRES_IMPLEMENTATION_GATE,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_OPT_IN_REQUIRES_LAUNCH_COMMAND,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_OPT_IN_REQUIRES_LOCAL_BINARY_DETECTION,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_OPT_IN_REQUIRES_MANUAL_VALIDATION,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_OPT_IN_REQUIRES_PROCESS_SUPERVISION,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_OPT_IN_REQUIRES_SHUTDOWN_CLEANUP,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_OPT_IN_STATE, DEFAULT_TOR_PROCESS_ID_ASSIGNED,
    DEFAULT_TOR_PROCESS_OUTPUT_PARSED, DEFAULT_TOR_PROCESS_SPAWNED,
    DEFAULT_TOR_PROCESS_STDERR_STREAMED, DEFAULT_TOR_PROCESS_STDOUT_STREAMED,
    DEFAULT_TOR_READINESS_DERIVED_FROM_LIVE_OUTPUT,
    DEFAULT_TOR_READINESS_DERIVED_FROM_LIVE_PROCESS, DEFAULT_TOR_RUNTIME_DIRECTORY_DELETED,
    DEFAULT_TOR_SHUTDOWN_SIGNAL_SENT, DEFAULT_TOR_SOCKS_PORT_PROBED, DEFAULT_TOR_WAIT_ATTEMPTED,
};

use crate::{
    plan_tor_opt_in_launch_command, plan_tor_runtime_local_binary_detection,
    plan_tor_runtime_opt_in_process_supervision,
    plan_tor_runtime_private_alpha_live_launch_manual_validation,
    plan_tor_runtime_private_alpha_live_spawn_implementation_gate,
    plan_tor_runtime_private_alpha_shutdown_cleanup, tor_runtime_tests_enabled,
    TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorRuntimePrivateAlphaLiveSpawnExecutionOptInState {
    LiveSpawnExecutionOptInScaffoldOnly,
    ExecutionBoundaryBlockedByDefault,
    ExplicitOptInRequired,
    ManualValidationRequired,
    DeveloperSuppliedTorBinaryRequired,
    NotReadyForBrowsing,
    InertInCi,
    Unknown,
}

impl TorRuntimePrivateAlphaLiveSpawnExecutionOptInState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::LiveSpawnExecutionOptInScaffoldOnly => {
                "live_spawn_execution_opt_in_scaffold_only"
            }
            Self::ExecutionBoundaryBlockedByDefault => "execution_boundary_blocked_by_default",
            Self::ExplicitOptInRequired => "explicit_opt_in_required",
            Self::ManualValidationRequired => "manual_validation_required",
            Self::DeveloperSuppliedTorBinaryRequired => "developer_supplied_tor_binary_required",
            Self::NotReadyForBrowsing => "not_ready_for_browsing",
            Self::InertInCi => "inert_in_ci",
            Self::Unknown => "unknown",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorRuntimePrivateAlphaLiveSpawnExecutionOptInDecision {
    Deny,
    Block,
    LiveSpawnExecutionOptInScaffoldOnly,
    ExecutionBoundaryBlockedByDefault,
    ExplicitOptInRequired,
    ManualValidationRequired,
    NotReadyForBrowsing,
}

impl TorRuntimePrivateAlphaLiveSpawnExecutionOptInDecision {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Deny => "deny",
            Self::Block => "block",
            Self::LiveSpawnExecutionOptInScaffoldOnly => {
                "live_spawn_execution_opt_in_scaffold_only"
            }
            Self::ExecutionBoundaryBlockedByDefault => "execution_boundary_blocked_by_default",
            Self::ExplicitOptInRequired => "explicit_opt_in_required",
            Self::ManualValidationRequired => "manual_validation_required",
            Self::NotReadyForBrowsing => "not_ready_for_browsing",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorRuntimePrivateAlphaLiveSpawnExecutionOptInPlaceholderResult {
    pub state: TorRuntimePrivateAlphaLiveSpawnExecutionOptInState,
    pub decision: TorRuntimePrivateAlphaLiveSpawnExecutionOptInDecision,
    pub future_branch_recommendation: TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation,
    pub reason_code: &'static str,
    pub user_safe_message: &'static str,
    pub placeholder_only: bool,
    pub boundary_added: bool,
    pub boundary_called: bool,
    pub execution_blocked: bool,
    pub execution_allowed: bool,
    pub manual_validation_required: bool,
    pub local_tor_binary_must_be_developer_supplied: bool,
    pub bundled_tor_binary_allowed: bool,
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

/// Result from the private-alpha live spawn execution opt-in boundary (denied by default).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorRuntimePrivateAlphaLiveSpawnExecutionOptInBoundaryResult {
    pub boundary_called: bool,
    pub execution_allowed: bool,
    pub execution_blocked: bool,
    pub blocked_reason: &'static str,
    pub user_safe_message: &'static str,
    pub explicit_opt_in_required: bool,
    pub manual_validation_required: bool,
    pub developer_supplied_tor_binary_required: bool,
    pub binary_executed: bool,
    pub process_spawned: bool,
    pub process_id_assigned: bool,
    pub stdout_streamed: bool,
    pub stderr_streamed: bool,
    pub process_output_parsed: bool,
    pub bootstrap_progress_parsed_from_live_output: bool,
    pub readiness_derived_from_live_process: bool,
    pub readiness_derived_from_live_output: bool,
    pub control_port_used: bool,
    pub control_port_queried: bool,
    pub socks_port_probed: bool,
    pub cef_proxy_apply_performed: bool,
    pub external_browsing_unlocked: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorRuntimePrivateAlphaLiveSpawnExecutionOptInDiagnostics {
    pub tor_private_alpha_live_spawn_execution_opt_in_enabled: bool,
    pub tor_private_alpha_live_spawn_execution_opt_in_enabled_by_default: bool,
    pub tor_private_alpha_live_spawn_execution_opt_in_diagnostics_only: bool,
    pub tor_private_alpha_live_spawn_execution_opt_in_state: &'static str,
    pub tor_private_alpha_live_spawn_execution_opt_in_decision: &'static str,
    pub tor_private_alpha_live_spawn_execution_opt_in_requires_explicit_opt_in: bool,
    pub tor_private_alpha_live_spawn_execution_opt_in_requires_manual_validation: bool,
    pub tor_private_alpha_live_spawn_execution_opt_in_requires_local_binary_detection: bool,
    pub tor_private_alpha_live_spawn_execution_opt_in_requires_launch_command: bool,
    pub tor_private_alpha_live_spawn_execution_opt_in_requires_process_supervision: bool,
    pub tor_private_alpha_live_spawn_execution_opt_in_requires_shutdown_cleanup: bool,
    pub tor_private_alpha_live_spawn_execution_opt_in_requires_implementation_gate: bool,
    pub tor_private_alpha_live_spawn_execution_opt_in_local_tor_binary_must_be_developer_supplied:
        bool,
    pub tor_private_alpha_live_spawn_execution_opt_in_bundled_tor_binary_allowed: bool,
    pub tor_private_alpha_live_spawn_execution_opt_in_boundary_added: bool,
    pub tor_private_alpha_live_spawn_execution_opt_in_boundary_called_by_default: bool,
    pub tor_private_alpha_live_spawn_execution_opt_in_boundary_called_in_ci: bool,
    pub tor_private_alpha_live_spawn_execution_opt_in_blocked_by_default: bool,
    pub tor_private_alpha_live_spawn_execution_opt_in_authorizes_cef_proxy_apply: bool,
    pub tor_private_alpha_live_spawn_execution_opt_in_authorizes_browsing: bool,
    pub tor_private_alpha_live_spawn_execution_opt_in_public_release_ready: bool,
    pub tor_private_alpha_live_spawn_execution_opt_in_future_branch_recommendation: &'static str,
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
    pub tor_upstream_live_spawn_execution_opt_in_prerequisites_met: bool,
    pub tor_private_alpha_live_spawn_execution_opt_in_check_command: &'static str,
}

impl TorRuntimePrivateAlphaLiveSpawnExecutionOptInDiagnostics {
    pub fn scaffold_defaults() -> Self {
        plan_tor_runtime_private_alpha_live_spawn_execution_opt_in()
    }

    pub fn is_live_spawn_execution_opt_in_inert_by_default(&self) -> bool {
        self.tor_private_alpha_live_spawn_execution_opt_in_enabled
            && !self.tor_private_alpha_live_spawn_execution_opt_in_enabled_by_default
            && self.tor_private_alpha_live_spawn_execution_opt_in_diagnostics_only
            && self.tor_private_alpha_live_spawn_execution_opt_in_requires_explicit_opt_in
            && self.tor_private_alpha_live_spawn_execution_opt_in_requires_manual_validation
            && self.tor_private_alpha_live_spawn_execution_opt_in_requires_local_binary_detection
            && self.tor_private_alpha_live_spawn_execution_opt_in_requires_launch_command
            && self.tor_private_alpha_live_spawn_execution_opt_in_requires_process_supervision
            && self.tor_private_alpha_live_spawn_execution_opt_in_requires_shutdown_cleanup
            && self.tor_private_alpha_live_spawn_execution_opt_in_requires_implementation_gate
            && self.tor_private_alpha_live_spawn_execution_opt_in_local_tor_binary_must_be_developer_supplied
            && !self.tor_private_alpha_live_spawn_execution_opt_in_bundled_tor_binary_allowed
            && self.tor_private_alpha_live_spawn_execution_opt_in_boundary_added
            && !self.tor_private_alpha_live_spawn_execution_opt_in_boundary_called_by_default
            && !self.tor_private_alpha_live_spawn_execution_opt_in_boundary_called_in_ci
            && self.tor_private_alpha_live_spawn_execution_opt_in_blocked_by_default
            && !self.tor_private_alpha_live_spawn_execution_opt_in_authorizes_cef_proxy_apply
            && !self.tor_private_alpha_live_spawn_execution_opt_in_authorizes_browsing
            && !self.tor_private_alpha_live_spawn_execution_opt_in_public_release_ready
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
            && self.tor_upstream_live_spawn_execution_opt_in_prerequisites_met
    }

    pub fn live_spawn_execution_opt_in_blocks_spawn_and_not_ready_for_browsing(&self) -> bool {
        self.tor_upstream_live_spawn_execution_opt_in_prerequisites_met
            && self.tor_private_alpha_live_spawn_execution_opt_in_blocked_by_default
            && !self.tor_private_alpha_live_spawn_execution_opt_in_authorizes_browsing
            && !self.tor_private_alpha_live_spawn_execution_opt_in_authorizes_cef_proxy_apply
            && !self.tor_private_alpha_live_spawn_execution_opt_in_public_release_ready
            && (self.tor_private_alpha_live_spawn_execution_opt_in_decision
                == "live_spawn_execution_opt_in_scaffold_only"
                || self.tor_private_alpha_live_spawn_execution_opt_in_decision
                    == "execution_boundary_blocked_by_default"
                || self.tor_private_alpha_live_spawn_execution_opt_in_decision
                    == "explicit_opt_in_required"
                || self.tor_private_alpha_live_spawn_execution_opt_in_decision
                    == "manual_validation_required"
                || self.tor_private_alpha_live_spawn_execution_opt_in_decision
                    == "not_ready_for_browsing")
    }
}

pub struct TorRuntimePrivateAlphaLiveSpawnExecutionOptInScaffold;

impl TorRuntimePrivateAlphaLiveSpawnExecutionOptInScaffold {
    pub fn evaluate_tor_private_alpha_live_spawn_execution_opt_in_placeholder(
    ) -> TorRuntimePrivateAlphaLiveSpawnExecutionOptInPlaceholderResult {
        execution_opt_in_scaffold_only_result(
            TorRuntimePrivateAlphaLiveSpawnExecutionOptInState::LiveSpawnExecutionOptInScaffoldOnly,
            TorRuntimePrivateAlphaLiveSpawnExecutionOptInDecision::LiveSpawnExecutionOptInScaffoldOnly,
            TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::FutureLiveSpawnRequiresExplicitBranch,
            "tor_private_alpha_live_spawn_execution_opt_in_scaffold_only",
            "Private-alpha live spawn execution opt-in is diagnostics-only and disabled by default.",
        )
    }

    pub fn evaluate_tor_private_alpha_live_spawn_execution_opt_in_prerequisites_placeholder(
    ) -> TorRuntimePrivateAlphaLiveSpawnExecutionOptInPlaceholderResult {
        execution_opt_in_scaffold_only_result(
            TorRuntimePrivateAlphaLiveSpawnExecutionOptInState::ExplicitOptInRequired,
            TorRuntimePrivateAlphaLiveSpawnExecutionOptInDecision::Block,
            TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::ManualValidationRequired,
            "tor_private_alpha_live_spawn_execution_opt_in_prerequisites_required",
            "Live spawn execution opt-in requires explicit private-alpha opt-in and upstream scaffolds.",
        )
    }

    pub fn evaluate_tor_private_alpha_live_spawn_execution_opt_in_ci_inertness_placeholder(
    ) -> TorRuntimePrivateAlphaLiveSpawnExecutionOptInPlaceholderResult {
        execution_opt_in_scaffold_only_result(
            TorRuntimePrivateAlphaLiveSpawnExecutionOptInState::InertInCi,
            TorRuntimePrivateAlphaLiveSpawnExecutionOptInDecision::Deny,
            TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::Blocked,
            "tor_private_alpha_live_spawn_execution_opt_in_inert_in_ci",
            "Live spawn execution opt-in remains inert in CI and default runtime.",
        )
    }

    pub fn evaluate_tor_private_alpha_live_spawn_execution_opt_in_boundary_placeholder(
    ) -> TorRuntimePrivateAlphaLiveSpawnExecutionOptInPlaceholderResult {
        execution_opt_in_scaffold_only_result(
            TorRuntimePrivateAlphaLiveSpawnExecutionOptInState::ExecutionBoundaryBlockedByDefault,
            TorRuntimePrivateAlphaLiveSpawnExecutionOptInDecision::ExecutionBoundaryBlockedByDefault,
            TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::FutureLiveCodeRequiresExplicitBranch,
            "tor_private_alpha_live_spawn_execution_opt_in_boundary_blocked",
            "Live spawn execution boundary is blocked by default and does not spawn Tor.",
        )
    }

    pub fn evaluate_tor_private_alpha_live_spawn_execution_opt_in_unlock_placeholder(
    ) -> TorRuntimePrivateAlphaLiveSpawnExecutionOptInPlaceholderResult {
        execution_opt_in_scaffold_only_result(
            TorRuntimePrivateAlphaLiveSpawnExecutionOptInState::NotReadyForBrowsing,
            TorRuntimePrivateAlphaLiveSpawnExecutionOptInDecision::Deny,
            TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::Blocked,
            "tor_private_alpha_live_spawn_execution_opt_in_unlock_denied",
            "Live spawn execution opt-in does not unlock CEF proxy apply, readiness, or external browsing.",
        )
    }
}

fn execution_opt_in_scaffold_only_result(
    state: TorRuntimePrivateAlphaLiveSpawnExecutionOptInState,
    decision: TorRuntimePrivateAlphaLiveSpawnExecutionOptInDecision,
    future_branch_recommendation: TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation,
    reason_code: &'static str,
    user_safe_message: &'static str,
) -> TorRuntimePrivateAlphaLiveSpawnExecutionOptInPlaceholderResult {
    TorRuntimePrivateAlphaLiveSpawnExecutionOptInPlaceholderResult {
        state,
        decision,
        future_branch_recommendation,
        reason_code,
        user_safe_message,
        placeholder_only: true,
        boundary_added: DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_OPT_IN_BOUNDARY_ADDED,
        boundary_called: false,
        execution_blocked: true,
        execution_allowed: false,
        manual_validation_required: true,
        local_tor_binary_must_be_developer_supplied: true,
        bundled_tor_binary_allowed: false,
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

fn derive_execution_opt_in_state(
    explicit_opt_in: bool,
    all_met: bool,
    developer_binary_required: bool,
) -> TorRuntimePrivateAlphaLiveSpawnExecutionOptInState {
    if !all_met {
        return TorRuntimePrivateAlphaLiveSpawnExecutionOptInState::ManualValidationRequired;
    }
    if !explicit_opt_in {
        return TorRuntimePrivateAlphaLiveSpawnExecutionOptInState::LiveSpawnExecutionOptInScaffoldOnly;
    }
    if developer_binary_required {
        return TorRuntimePrivateAlphaLiveSpawnExecutionOptInState::DeveloperSuppliedTorBinaryRequired;
    }
    TorRuntimePrivateAlphaLiveSpawnExecutionOptInState::ExecutionBoundaryBlockedByDefault
}

fn derive_future_branch_recommendation(
    explicit_opt_in: bool,
    all_met: bool,
) -> TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation {
    if !all_met {
        return TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::ManualValidationRequired;
    }
    if !explicit_opt_in {
        return TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::FutureLiveSpawnRequiresExplicitBranch;
    }
    TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::FutureLiveCodeRequiresExplicitBranch
}

/// Private-alpha live spawn execution opt-in boundary (denied by default; not called from planner/CI).
///
/// Models the explicit execution path without spawning Tor. Must only be invoked from explicit
/// opt-in contexts — never from default runtime, CI, or validation scripts.
pub fn attempt_private_alpha_live_spawn_execution_opt_in_boundary(
    explicit_opt_in: bool,
    diagnostics: &TorRuntimePrivateAlphaLiveSpawnExecutionOptInDiagnostics,
) -> TorRuntimePrivateAlphaLiveSpawnExecutionOptInBoundaryResult {
    let manual_validation_required =
        diagnostics.tor_private_alpha_live_spawn_execution_opt_in_requires_manual_validation;
    let developer_binary_required = diagnostics
        .tor_private_alpha_live_spawn_execution_opt_in_local_tor_binary_must_be_developer_supplied
        && !diagnostics.tor_private_alpha_live_spawn_execution_opt_in_bundled_tor_binary_allowed;
    let prerequisites_met = diagnostics.tor_upstream_live_spawn_execution_opt_in_prerequisites_met;

    let (blocked_reason, user_safe_message) = if !explicit_opt_in {
        (
            "explicit_opt_in_required",
            "Private-alpha live spawn execution requires explicit opt-in.",
        )
    } else if !prerequisites_met {
        (
            "prerequisites_not_met",
            "Live spawn execution prerequisites are not satisfied.",
        )
    } else if manual_validation_required {
        (
            "manual_validation_required",
            "Manual validation checkpoint must be completed before live spawn execution.",
        )
    } else if developer_binary_required {
        (
            "developer_supplied_tor_binary_required",
            "Developer-supplied Tor binary is required; bundled binary is not allowed.",
        )
    } else if diagnostics.tor_private_alpha_live_spawn_execution_opt_in_blocked_by_default {
        (
            "execution_boundary_blocked_by_default",
            "Live spawn execution boundary remains blocked by default.",
        )
    } else {
        (
            "execution_denied",
            "Live spawn execution is denied in this scaffold branch.",
        )
    };

    TorRuntimePrivateAlphaLiveSpawnExecutionOptInBoundaryResult {
        boundary_called: true,
        execution_allowed: false,
        execution_blocked: true,
        blocked_reason,
        user_safe_message,
        explicit_opt_in_required: !explicit_opt_in,
        manual_validation_required,
        developer_supplied_tor_binary_required: developer_binary_required,
        binary_executed: false,
        process_spawned: false,
        process_id_assigned: false,
        stdout_streamed: false,
        stderr_streamed: false,
        process_output_parsed: false,
        bootstrap_progress_parsed_from_live_output: false,
        readiness_derived_from_live_process: false,
        readiness_derived_from_live_output: false,
        control_port_used: false,
        control_port_queried: false,
        socks_port_probed: false,
        cef_proxy_apply_performed: false,
        external_browsing_unlocked: false,
    }
}

/// Plans private-alpha live spawn execution opt-in labels without calling the execution boundary.
pub fn plan_tor_runtime_private_alpha_live_spawn_execution_opt_in(
) -> TorRuntimePrivateAlphaLiveSpawnExecutionOptInDiagnostics {
    let manual_validation = plan_tor_runtime_private_alpha_live_launch_manual_validation();
    let implementation_gate = plan_tor_runtime_private_alpha_live_spawn_implementation_gate();
    let binary = plan_tor_runtime_local_binary_detection();
    let command = plan_tor_opt_in_launch_command();
    let supervision = plan_tor_runtime_opt_in_process_supervision();
    let cleanup = plan_tor_runtime_private_alpha_shutdown_cleanup();

    let manual_validation_met = manual_validation
        .tor_upstream_live_launch_manual_validation_prerequisites_met
        && manual_validation.is_live_launch_manual_validation_inert_by_default()
        && DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_OPT_IN_REQUIRES_MANUAL_VALIDATION;
    let implementation_gate_met = implementation_gate
        .tor_upstream_live_spawn_implementation_gate_prerequisites_checked
        && DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_OPT_IN_REQUIRES_IMPLEMENTATION_GATE;
    let binary_met = binary.tor_local_binary_detection_enabled
        && DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_OPT_IN_REQUIRES_LOCAL_BINARY_DETECTION;
    let launch_met = command.tor_opt_in_launch_command_scaffold_enabled
        && DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_OPT_IN_REQUIRES_LAUNCH_COMMAND;
    let supervision_met = supervision.tor_opt_in_process_supervision_enabled
        && DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_OPT_IN_REQUIRES_PROCESS_SUPERVISION;
    let cleanup_met = cleanup.tor_upstream_shutdown_cleanup_prerequisites_met
        && DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_OPT_IN_REQUIRES_SHUTDOWN_CLEANUP;

    let all_met = manual_validation_met
        && implementation_gate_met
        && binary_met
        && launch_met
        && supervision_met
        && cleanup_met;

    let explicit_opt_in = tor_runtime_tests_enabled();
    let developer_binary_required =
        DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_OPT_IN_LOCAL_TOR_BINARY_MUST_BE_DEVELOPER_SUPPLIED;
    let state = derive_execution_opt_in_state(explicit_opt_in, all_met, developer_binary_required);
    let future_branch = derive_future_branch_recommendation(explicit_opt_in, all_met);

    TorRuntimePrivateAlphaLiveSpawnExecutionOptInDiagnostics {
        tor_private_alpha_live_spawn_execution_opt_in_enabled:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_OPT_IN_ENABLED,
        tor_private_alpha_live_spawn_execution_opt_in_enabled_by_default:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_OPT_IN_ENABLED_BY_DEFAULT,
        tor_private_alpha_live_spawn_execution_opt_in_diagnostics_only:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_OPT_IN_DIAGNOSTICS_ONLY,
        tor_private_alpha_live_spawn_execution_opt_in_state: if !explicit_opt_in && all_met {
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_OPT_IN_STATE
        } else {
            state.as_str()
        },
        tor_private_alpha_live_spawn_execution_opt_in_decision:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_OPT_IN_DECISION,
        tor_private_alpha_live_spawn_execution_opt_in_requires_explicit_opt_in:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_OPT_IN_REQUIRES_EXPLICIT_OPT_IN,
        tor_private_alpha_live_spawn_execution_opt_in_requires_manual_validation:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_OPT_IN_REQUIRES_MANUAL_VALIDATION,
        tor_private_alpha_live_spawn_execution_opt_in_requires_local_binary_detection:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_OPT_IN_REQUIRES_LOCAL_BINARY_DETECTION,
        tor_private_alpha_live_spawn_execution_opt_in_requires_launch_command:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_OPT_IN_REQUIRES_LAUNCH_COMMAND,
        tor_private_alpha_live_spawn_execution_opt_in_requires_process_supervision:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_OPT_IN_REQUIRES_PROCESS_SUPERVISION,
        tor_private_alpha_live_spawn_execution_opt_in_requires_shutdown_cleanup:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_OPT_IN_REQUIRES_SHUTDOWN_CLEANUP,
        tor_private_alpha_live_spawn_execution_opt_in_requires_implementation_gate:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_OPT_IN_REQUIRES_IMPLEMENTATION_GATE,
        tor_private_alpha_live_spawn_execution_opt_in_local_tor_binary_must_be_developer_supplied:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_OPT_IN_LOCAL_TOR_BINARY_MUST_BE_DEVELOPER_SUPPLIED,
        tor_private_alpha_live_spawn_execution_opt_in_bundled_tor_binary_allowed:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_OPT_IN_BUNDLED_TOR_BINARY_ALLOWED,
        tor_private_alpha_live_spawn_execution_opt_in_boundary_added:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_OPT_IN_BOUNDARY_ADDED,
        tor_private_alpha_live_spawn_execution_opt_in_boundary_called_by_default:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_OPT_IN_BOUNDARY_CALLED_BY_DEFAULT,
        tor_private_alpha_live_spawn_execution_opt_in_boundary_called_in_ci:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_OPT_IN_BOUNDARY_CALLED_IN_CI,
        tor_private_alpha_live_spawn_execution_opt_in_blocked_by_default:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_OPT_IN_BLOCKED_BY_DEFAULT,
        tor_private_alpha_live_spawn_execution_opt_in_authorizes_cef_proxy_apply:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_OPT_IN_AUTHORIZES_CEF_PROXY_APPLY,
        tor_private_alpha_live_spawn_execution_opt_in_authorizes_browsing:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_OPT_IN_AUTHORIZES_BROWSING,
        tor_private_alpha_live_spawn_execution_opt_in_public_release_ready:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_OPT_IN_PUBLIC_RELEASE_READY,
        tor_private_alpha_live_spawn_execution_opt_in_future_branch_recommendation: if !explicit_opt_in
        {
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_OPT_IN_FUTURE_BRANCH_RECOMMENDATION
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
        tor_upstream_live_spawn_execution_opt_in_prerequisites_met: all_met,
        tor_private_alpha_live_spawn_execution_opt_in_check_command:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_OPT_IN_CHECK_COMMAND,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_env_lock::ClearedTorRuntimeTestEnv;

    #[test]
    fn live_spawn_execution_opt_in_remains_inert_by_default() {
        let _env = ClearedTorRuntimeTestEnv::new();

        let opt_in = TorRuntimePrivateAlphaLiveSpawnExecutionOptInDiagnostics::scaffold_defaults();
        assert!(opt_in.is_live_spawn_execution_opt_in_inert_by_default());
        assert!(opt_in.live_spawn_execution_opt_in_blocks_spawn_and_not_ready_for_browsing());
        assert!(!opt_in.tor_private_alpha_live_spawn_execution_opt_in_enabled_by_default);
        assert!(opt_in.tor_private_alpha_live_spawn_execution_opt_in_diagnostics_only);
        assert!(opt_in.tor_private_alpha_live_spawn_execution_opt_in_requires_explicit_opt_in);
        assert!(opt_in.tor_private_alpha_live_spawn_execution_opt_in_requires_manual_validation);
        assert!(
            opt_in.tor_private_alpha_live_spawn_execution_opt_in_requires_local_binary_detection
        );
        assert!(opt_in.tor_private_alpha_live_spawn_execution_opt_in_requires_launch_command);
        assert!(opt_in.tor_private_alpha_live_spawn_execution_opt_in_requires_process_supervision);
        assert!(opt_in.tor_private_alpha_live_spawn_execution_opt_in_requires_shutdown_cleanup);
        assert!(opt_in.tor_private_alpha_live_spawn_execution_opt_in_requires_implementation_gate);
        assert!(
            opt_in.tor_private_alpha_live_spawn_execution_opt_in_local_tor_binary_must_be_developer_supplied
        );
        assert!(!opt_in.tor_private_alpha_live_spawn_execution_opt_in_bundled_tor_binary_allowed);
        assert!(opt_in.tor_private_alpha_live_spawn_execution_opt_in_boundary_added);
        assert!(!opt_in.tor_private_alpha_live_spawn_execution_opt_in_boundary_called_by_default);
        assert!(!opt_in.tor_private_alpha_live_spawn_execution_opt_in_boundary_called_in_ci);
        assert!(opt_in.tor_private_alpha_live_spawn_execution_opt_in_blocked_by_default);
        assert!(!opt_in.tor_private_alpha_live_spawn_execution_opt_in_authorizes_cef_proxy_apply);
        assert!(!opt_in.tor_private_alpha_live_spawn_execution_opt_in_authorizes_browsing);
        assert!(!opt_in.tor_private_alpha_live_spawn_execution_opt_in_public_release_ready);
        assert!(!opt_in.tor_binary_executed);
        assert!(!opt_in.tor_process_spawned);
        assert!(!opt_in.tor_process_id_assigned);
        assert!(!opt_in.tor_process_stdout_streamed);
        assert!(!opt_in.tor_process_stderr_streamed);
        assert!(!opt_in.tor_process_output_parsed);
        assert!(!opt_in.tor_bootstrap_progress_parsed_from_live_output);
        assert!(!opt_in.tor_readiness_derived_from_live_process);
        assert!(!opt_in.tor_readiness_derived_from_live_output);
        assert!(!opt_in.tor_shutdown_signal_sent);
        assert!(!opt_in.tor_kill_attempted);
        assert!(!opt_in.tor_wait_attempted);
        assert!(!opt_in.tor_runtime_directory_deleted);
        assert!(!opt_in.tor_control_port_used);
        assert!(!opt_in.tor_control_port_queried);
        assert!(!opt_in.tor_socks_port_probed);
        assert!(!opt_in.cef_proxy_apply_performed);
        assert!(!opt_in.external_browsing_unlocked);
        assert!(opt_in.tor_upstream_live_spawn_execution_opt_in_prerequisites_met);
        assert_eq!(
            opt_in.tor_private_alpha_live_spawn_execution_opt_in_state,
            "live_spawn_execution_opt_in_scaffold_only"
        );
        assert_eq!(
            opt_in.tor_private_alpha_live_spawn_execution_opt_in_decision,
            "live_spawn_execution_opt_in_scaffold_only"
        );
        assert_eq!(
            opt_in.tor_private_alpha_live_spawn_execution_opt_in_future_branch_recommendation,
            "implementation_required"
        );
        assert_eq!(
            opt_in.tor_private_alpha_live_spawn_execution_opt_in_check_command,
            "tor-runtime-private-alpha-live-spawn-execution-opt-in-check"
        );
    }

    #[test]
    fn placeholder_evaluators_remain_diagnostics_only() {
        let placeholder =
            TorRuntimePrivateAlphaLiveSpawnExecutionOptInScaffold::evaluate_tor_private_alpha_live_spawn_execution_opt_in_placeholder();
        assert!(placeholder.placeholder_only);
        assert!(placeholder.boundary_added);
        assert!(!placeholder.boundary_called);
        assert!(placeholder.execution_blocked);
        assert!(!placeholder.execution_allowed);
        assert!(!placeholder.process_spawned);
        assert!(!placeholder.binary_executed);

        let boundary =
            TorRuntimePrivateAlphaLiveSpawnExecutionOptInScaffold::evaluate_tor_private_alpha_live_spawn_execution_opt_in_boundary_placeholder();
        assert!(boundary.execution_blocked);
        assert!(!boundary.process_spawned);

        let unlock =
            TorRuntimePrivateAlphaLiveSpawnExecutionOptInScaffold::evaluate_tor_private_alpha_live_spawn_execution_opt_in_unlock_placeholder();
        assert!(!unlock.authorizes_browsing);
        assert!(!unlock.authorizes_cef_proxy_apply);
    }

    #[test]
    fn execution_boundary_blocked_without_explicit_opt_in() {
        let _env = ClearedTorRuntimeTestEnv::new();
        let diagnostics =
            TorRuntimePrivateAlphaLiveSpawnExecutionOptInDiagnostics::scaffold_defaults();
        let result =
            attempt_private_alpha_live_spawn_execution_opt_in_boundary(false, &diagnostics);
        assert!(result.boundary_called);
        assert!(result.execution_blocked);
        assert!(!result.execution_allowed);
        assert!(!result.process_spawned);
        assert!(!result.binary_executed);
        assert!(result.explicit_opt_in_required);
    }

    #[test]
    fn execution_boundary_still_blocked_with_explicit_opt_in() {
        let _env = ClearedTorRuntimeTestEnv::new();
        std::env::set_var("LTOR_RUN_TOR_RUNTIME_TESTS", "1");
        let diagnostics =
            TorRuntimePrivateAlphaLiveSpawnExecutionOptInDiagnostics::scaffold_defaults();
        let result = attempt_private_alpha_live_spawn_execution_opt_in_boundary(true, &diagnostics);
        assert!(result.boundary_called);
        assert!(result.execution_blocked);
        assert!(!result.execution_allowed);
        assert!(!result.process_spawned);
        assert!(!result.binary_executed);
        std::env::remove_var("LTOR_RUN_TOR_RUNTIME_TESTS");
    }
}
