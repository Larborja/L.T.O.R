//! Tor runtime private-alpha live spawn execution implementation (planner is diagnostics/check-only).
//!
//! Introduces the first narrowly gated local Tor process spawn path for private-alpha developer
//! validation only. The planner does not spawn. The explicit execution function
//! [`attempt_private_alpha_live_spawn_execution_implementation`] may call `std::process::Command`
//! only when every explicit opt-in/live execution gate passes and a dedicated manual execute env
//! var is set. CI, default runtime, prototype checks, and normal validation remain inert and must
//! not spawn or execute Tor. This does not connect to Tor, query the control port, probe SOCKS,
//! parse live output, apply CEF proxy settings, or unlock browsing.

use std::path::Path;

use ltor_core::{
    DEFAULT_CEF_PROXY_APPLY_PERFORMED, DEFAULT_CLEARNET_FALLBACK_ALLOWED,
    DEFAULT_PROXY_BYPASS_ALLOWED, DEFAULT_TOR_CONTROL_PORT_QUERIED, DEFAULT_TOR_CONTROL_PORT_USED,
    DEFAULT_TOR_DNS_LEAK_TEST_PERFORMED, DEFAULT_TOR_LAUNCH_NETWORK_VALIDATION_PERFORMED,
    DEFAULT_TOR_LAUNCH_UNLOCKS_EXTERNAL_BROWSING,
    DEFAULT_TOR_MANUAL_LAUNCH_DNS_LEAK_WARNING_PRESENT,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_IMPLEMENTATION_AUTHORIZES_BROWSING,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_IMPLEMENTATION_AUTHORIZES_CEF_PROXY_APPLY,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_IMPLEMENTATION_BUNDLED_TOR_BINARY_ALLOWED,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_IMPLEMENTATION_CHECK_COMMAND,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_IMPLEMENTATION_DECISION,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_IMPLEMENTATION_ENABLED,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_IMPLEMENTATION_ENABLED_BY_DEFAULT,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_IMPLEMENTATION_FUTURE_BRANCH_RECOMMENDATION,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_IMPLEMENTATION_LOCAL_TOR_BINARY_MUST_BE_DEVELOPER_SUPPLIED,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_IMPLEMENTATION_MANUAL_EXECUTE_ENV_VAR,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_IMPLEMENTATION_PLANNER_DIAGNOSTICS_ONLY,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_IMPLEMENTATION_PUBLIC_RELEASE_READY,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_IMPLEMENTATION_REQUIRES_EXECUTION_OPT_IN_GATE,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_IMPLEMENTATION_REQUIRES_EXPLICIT_OPT_IN,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_IMPLEMENTATION_REQUIRES_LAUNCH_COMMAND,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_IMPLEMENTATION_REQUIRES_LAUNCH_EXECUTION_GATE,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_IMPLEMENTATION_REQUIRES_LOCAL_BINARY_DETECTION,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_IMPLEMENTATION_REQUIRES_MANUAL_VALIDATION,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_IMPLEMENTATION_REQUIRES_PROCESS_SUPERVISION,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_IMPLEMENTATION_REQUIRES_SHUTDOWN_CLEANUP,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_IMPLEMENTATION_SPAWN_BLOCKED_WITHOUT_OPT_IN,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_IMPLEMENTATION_SPAWN_FUNCTION_ADDED,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_IMPLEMENTATION_SPAWN_FUNCTION_CALLED_BY_DEFAULT,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_IMPLEMENTATION_SPAWN_FUNCTION_CALLED_IN_CI,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_IMPLEMENTATION_STATE,
    DEFAULT_TOR_SOCKS_PORT_PROBED,
};

use crate::{
    plan_tor_opt_in_launch_command, plan_tor_runtime_local_binary_detection,
    plan_tor_runtime_opt_in_process_supervision,
    plan_tor_runtime_private_alpha_live_launch_manual_validation,
    plan_tor_runtime_private_alpha_live_spawn_execution_opt_in,
    plan_tor_runtime_private_alpha_shutdown_cleanup, tor_runtime_tests_enabled,
    TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorRuntimePrivateAlphaLiveSpawnExecutionImplementationState {
    LiveSpawnExecutionImplementationScaffoldOnly,
    ExplicitOptInRequired,
    ManualPrivateAlphaOnly,
    SpawnBlockedWithoutOptIn,
    DeveloperSuppliedTorBinaryRequired,
    NotReadyForBrowsing,
    InertInCi,
    Unknown,
}

impl TorRuntimePrivateAlphaLiveSpawnExecutionImplementationState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::LiveSpawnExecutionImplementationScaffoldOnly => {
                "live_spawn_execution_implementation_scaffold_only"
            }
            Self::ExplicitOptInRequired => "explicit_opt_in_required",
            Self::ManualPrivateAlphaOnly => "manual_private_alpha_only",
            Self::SpawnBlockedWithoutOptIn => "spawn_blocked_without_opt_in",
            Self::DeveloperSuppliedTorBinaryRequired => "developer_supplied_tor_binary_required",
            Self::NotReadyForBrowsing => "not_ready_for_browsing",
            Self::InertInCi => "inert_in_ci",
            Self::Unknown => "unknown",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorRuntimePrivateAlphaLiveSpawnExecutionImplementationDecision {
    Deny,
    Block,
    LiveSpawnExecutionImplementationScaffoldOnly,
    ExplicitOptInRequired,
    ManualPrivateAlphaOnly,
    SpawnBlockedWithoutOptIn,
    NotReadyForBrowsing,
}

impl TorRuntimePrivateAlphaLiveSpawnExecutionImplementationDecision {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Deny => "deny",
            Self::Block => "block",
            Self::LiveSpawnExecutionImplementationScaffoldOnly => {
                "live_spawn_execution_implementation_scaffold_only"
            }
            Self::ExplicitOptInRequired => "explicit_opt_in_required",
            Self::ManualPrivateAlphaOnly => "manual_private_alpha_only",
            Self::SpawnBlockedWithoutOptIn => "spawn_blocked_without_opt_in",
            Self::NotReadyForBrowsing => "not_ready_for_browsing",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorRuntimePrivateAlphaLiveSpawnExecutionImplementationPlaceholderResult {
    pub state: TorRuntimePrivateAlphaLiveSpawnExecutionImplementationState,
    pub decision: TorRuntimePrivateAlphaLiveSpawnExecutionImplementationDecision,
    pub future_branch_recommendation: TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation,
    pub reason_code: &'static str,
    pub user_safe_message: &'static str,
    pub placeholder_only: bool,
    pub spawn_function_added: bool,
    pub spawn_function_called: bool,
    pub spawn_blocked_without_opt_in: bool,
    pub manual_validation_required: bool,
    pub local_tor_binary_must_be_developer_supplied: bool,
    pub bundled_tor_binary_allowed: bool,
    pub authorizes_browsing: bool,
    pub authorizes_cef_proxy_apply: bool,
    pub public_release_ready: bool,
}

/// Request describing an explicit private-alpha manual live spawn attempt.
///
/// Every field must be explicitly supplied by a developer performing manual private-alpha
/// validation. Defaults are conservative (no opt-in, no acknowledgement, no binary path).
#[derive(Debug, Clone, Default)]
pub struct PrivateAlphaLiveSpawnExecutionRequest {
    pub explicit_opt_in: bool,
    pub manual_validation_acknowledged: bool,
    pub developer_supplied_binary_path: Option<String>,
}

/// Result of an explicit live spawn execution attempt (blocked unless every gate passes).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorRuntimePrivateAlphaLiveSpawnExecutionImplementationAttemptResult {
    pub attempted: bool,
    pub execution_allowed: bool,
    pub execution_blocked: bool,
    pub blocked_reason: &'static str,
    pub user_safe_message: &'static str,
    pub explicit_opt_in_missing: bool,
    pub manual_validation_missing: bool,
    pub developer_binary_missing: bool,
    pub binary_bundled_in_repo: bool,
    pub prerequisites_met: bool,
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

impl TorRuntimePrivateAlphaLiveSpawnExecutionImplementationAttemptResult {
    fn blocked(
        blocked_reason: &'static str,
        user_safe_message: &'static str,
        explicit_opt_in_missing: bool,
        manual_validation_missing: bool,
        developer_binary_missing: bool,
        binary_bundled_in_repo: bool,
        prerequisites_met: bool,
    ) -> Self {
        Self {
            attempted: true,
            execution_allowed: false,
            execution_blocked: true,
            blocked_reason,
            user_safe_message,
            explicit_opt_in_missing,
            manual_validation_missing,
            developer_binary_missing,
            binary_bundled_in_repo,
            prerequisites_met,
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
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorRuntimePrivateAlphaLiveSpawnExecutionImplementationDiagnostics {
    pub tor_private_alpha_live_spawn_execution_implementation_enabled: bool,
    pub tor_private_alpha_live_spawn_execution_implementation_enabled_by_default: bool,
    pub tor_private_alpha_live_spawn_execution_implementation_planner_diagnostics_only: bool,
    pub tor_private_alpha_live_spawn_execution_implementation_state: &'static str,
    pub tor_private_alpha_live_spawn_execution_implementation_decision: &'static str,
    pub tor_private_alpha_live_spawn_execution_implementation_requires_explicit_opt_in: bool,
    pub tor_private_alpha_live_spawn_execution_implementation_requires_manual_validation: bool,
    pub tor_private_alpha_live_spawn_execution_implementation_requires_execution_opt_in_gate: bool,
    pub tor_private_alpha_live_spawn_execution_implementation_requires_local_binary_detection: bool,
    pub tor_private_alpha_live_spawn_execution_implementation_requires_launch_command: bool,
    pub tor_private_alpha_live_spawn_execution_implementation_requires_launch_execution_gate: bool,
    pub tor_private_alpha_live_spawn_execution_implementation_requires_process_supervision: bool,
    pub tor_private_alpha_live_spawn_execution_implementation_requires_shutdown_cleanup: bool,
    pub tor_private_alpha_live_spawn_execution_implementation_local_tor_binary_must_be_developer_supplied:
        bool,
    pub tor_private_alpha_live_spawn_execution_implementation_bundled_tor_binary_allowed: bool,
    pub tor_private_alpha_live_spawn_execution_implementation_spawn_function_added: bool,
    pub tor_private_alpha_live_spawn_execution_implementation_spawn_function_called_by_default:
        bool,
    pub tor_private_alpha_live_spawn_execution_implementation_spawn_function_called_in_ci: bool,
    pub tor_private_alpha_live_spawn_execution_implementation_spawn_blocked_without_opt_in: bool,
    pub tor_private_alpha_live_spawn_execution_implementation_authorizes_cef_proxy_apply: bool,
    pub tor_private_alpha_live_spawn_execution_implementation_authorizes_browsing: bool,
    pub tor_private_alpha_live_spawn_execution_implementation_public_release_ready: bool,
    pub tor_private_alpha_live_spawn_execution_implementation_future_branch_recommendation:
        &'static str,
    pub tor_binary_executed_in_ci_or_default: bool,
    pub tor_process_spawned_in_ci_or_default: bool,
    pub tor_process_id_assigned_in_ci_or_default: bool,
    pub tor_process_stdout_streamed_in_ci_or_default: bool,
    pub tor_process_stderr_streamed_in_ci_or_default: bool,
    pub tor_process_output_parsed_in_ci_or_default: bool,
    pub tor_bootstrap_progress_parsed_from_live_output_in_ci_or_default: bool,
    pub tor_readiness_derived_from_live_process_in_ci_or_default: bool,
    pub tor_readiness_derived_from_live_output_in_ci_or_default: bool,
    pub tor_shutdown_signal_sent_in_ci_or_default: bool,
    pub tor_kill_attempted_in_ci_or_default: bool,
    pub tor_wait_attempted_in_ci_or_default: bool,
    pub tor_runtime_directory_deleted_in_ci_or_default: bool,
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
    pub tor_upstream_live_spawn_execution_implementation_prerequisites_met: bool,
    pub tor_private_alpha_live_spawn_execution_implementation_check_command: &'static str,
}

impl TorRuntimePrivateAlphaLiveSpawnExecutionImplementationDiagnostics {
    pub fn scaffold_defaults() -> Self {
        plan_tor_runtime_private_alpha_live_spawn_execution_implementation()
    }

    pub fn is_live_spawn_execution_implementation_inert_by_default(&self) -> bool {
        self.tor_private_alpha_live_spawn_execution_implementation_enabled
            && !self.tor_private_alpha_live_spawn_execution_implementation_enabled_by_default
            && self.tor_private_alpha_live_spawn_execution_implementation_planner_diagnostics_only
            && self.tor_private_alpha_live_spawn_execution_implementation_requires_explicit_opt_in
            && self.tor_private_alpha_live_spawn_execution_implementation_requires_manual_validation
            && self
                .tor_private_alpha_live_spawn_execution_implementation_requires_execution_opt_in_gate
            && self
                .tor_private_alpha_live_spawn_execution_implementation_requires_local_binary_detection
            && self.tor_private_alpha_live_spawn_execution_implementation_requires_launch_command
            && self
                .tor_private_alpha_live_spawn_execution_implementation_requires_launch_execution_gate
            && self
                .tor_private_alpha_live_spawn_execution_implementation_requires_process_supervision
            && self.tor_private_alpha_live_spawn_execution_implementation_requires_shutdown_cleanup
            && self
                .tor_private_alpha_live_spawn_execution_implementation_local_tor_binary_must_be_developer_supplied
            && !self.tor_private_alpha_live_spawn_execution_implementation_bundled_tor_binary_allowed
            && self.tor_private_alpha_live_spawn_execution_implementation_spawn_function_added
            && !self
                .tor_private_alpha_live_spawn_execution_implementation_spawn_function_called_by_default
            && !self
                .tor_private_alpha_live_spawn_execution_implementation_spawn_function_called_in_ci
            && self
                .tor_private_alpha_live_spawn_execution_implementation_spawn_blocked_without_opt_in
            && !self.tor_private_alpha_live_spawn_execution_implementation_authorizes_cef_proxy_apply
            && !self.tor_private_alpha_live_spawn_execution_implementation_authorizes_browsing
            && !self.tor_private_alpha_live_spawn_execution_implementation_public_release_ready
            && !self.tor_binary_executed_in_ci_or_default
            && !self.tor_process_spawned_in_ci_or_default
            && !self.tor_process_id_assigned_in_ci_or_default
            && !self.tor_process_stdout_streamed_in_ci_or_default
            && !self.tor_process_stderr_streamed_in_ci_or_default
            && !self.tor_process_output_parsed_in_ci_or_default
            && !self.tor_bootstrap_progress_parsed_from_live_output_in_ci_or_default
            && !self.tor_readiness_derived_from_live_process_in_ci_or_default
            && !self.tor_readiness_derived_from_live_output_in_ci_or_default
            && !self.tor_shutdown_signal_sent_in_ci_or_default
            && !self.tor_kill_attempted_in_ci_or_default
            && !self.tor_wait_attempted_in_ci_or_default
            && !self.tor_runtime_directory_deleted_in_ci_or_default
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
            && self.tor_upstream_live_spawn_execution_implementation_prerequisites_met
    }

    pub fn live_spawn_execution_implementation_blocks_spawn_and_not_ready_for_browsing(
        &self,
    ) -> bool {
        self.tor_upstream_live_spawn_execution_implementation_prerequisites_met
            && self
                .tor_private_alpha_live_spawn_execution_implementation_spawn_blocked_without_opt_in
            && !self.tor_process_spawned_in_ci_or_default
            && !self.tor_binary_executed_in_ci_or_default
            && !self.tor_private_alpha_live_spawn_execution_implementation_authorizes_browsing
            && !self
                .tor_private_alpha_live_spawn_execution_implementation_authorizes_cef_proxy_apply
            && !self.tor_private_alpha_live_spawn_execution_implementation_public_release_ready
    }
}

pub struct TorRuntimePrivateAlphaLiveSpawnExecutionImplementationScaffold;

impl TorRuntimePrivateAlphaLiveSpawnExecutionImplementationScaffold {
    pub fn evaluate_tor_private_alpha_live_spawn_execution_implementation_placeholder(
    ) -> TorRuntimePrivateAlphaLiveSpawnExecutionImplementationPlaceholderResult {
        implementation_scaffold_only_result(
            TorRuntimePrivateAlphaLiveSpawnExecutionImplementationState::LiveSpawnExecutionImplementationScaffoldOnly,
            TorRuntimePrivateAlphaLiveSpawnExecutionImplementationDecision::LiveSpawnExecutionImplementationScaffoldOnly,
            TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::FutureLiveCodeRequiresExplicitBranch,
            "tor_private_alpha_live_spawn_execution_implementation_scaffold_only",
            "Private-alpha live spawn execution implementation planner is diagnostics-only and disabled by default.",
        )
    }

    pub fn evaluate_tor_private_alpha_live_spawn_execution_implementation_prerequisites_placeholder(
    ) -> TorRuntimePrivateAlphaLiveSpawnExecutionImplementationPlaceholderResult {
        implementation_scaffold_only_result(
            TorRuntimePrivateAlphaLiveSpawnExecutionImplementationState::ExplicitOptInRequired,
            TorRuntimePrivateAlphaLiveSpawnExecutionImplementationDecision::Block,
            TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::ManualValidationRequired,
            "tor_private_alpha_live_spawn_execution_implementation_prerequisites_required",
            "Live spawn execution implementation requires explicit private-alpha opt-in and all upstream gates.",
        )
    }

    pub fn evaluate_tor_private_alpha_live_spawn_execution_implementation_ci_inertness_placeholder(
    ) -> TorRuntimePrivateAlphaLiveSpawnExecutionImplementationPlaceholderResult {
        implementation_scaffold_only_result(
            TorRuntimePrivateAlphaLiveSpawnExecutionImplementationState::InertInCi,
            TorRuntimePrivateAlphaLiveSpawnExecutionImplementationDecision::Deny,
            TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::Blocked,
            "tor_private_alpha_live_spawn_execution_implementation_inert_in_ci",
            "Live spawn execution implementation remains inert in CI and default runtime.",
        )
    }

    pub fn evaluate_tor_private_alpha_live_spawn_execution_implementation_spawn_placeholder(
    ) -> TorRuntimePrivateAlphaLiveSpawnExecutionImplementationPlaceholderResult {
        implementation_scaffold_only_result(
            TorRuntimePrivateAlphaLiveSpawnExecutionImplementationState::SpawnBlockedWithoutOptIn,
            TorRuntimePrivateAlphaLiveSpawnExecutionImplementationDecision::SpawnBlockedWithoutOptIn,
            TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::FutureLiveCodeRequiresExplicitBranch,
            "tor_private_alpha_live_spawn_execution_implementation_spawn_blocked",
            "Spawn function is blocked without explicit private-alpha opt-in and manual execution.",
        )
    }

    pub fn evaluate_tor_private_alpha_live_spawn_execution_implementation_unlock_placeholder(
    ) -> TorRuntimePrivateAlphaLiveSpawnExecutionImplementationPlaceholderResult {
        implementation_scaffold_only_result(
            TorRuntimePrivateAlphaLiveSpawnExecutionImplementationState::NotReadyForBrowsing,
            TorRuntimePrivateAlphaLiveSpawnExecutionImplementationDecision::Deny,
            TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation::Blocked,
            "tor_private_alpha_live_spawn_execution_implementation_unlock_denied",
            "Live spawn execution implementation does not unlock CEF proxy apply or external browsing.",
        )
    }
}

fn implementation_scaffold_only_result(
    state: TorRuntimePrivateAlphaLiveSpawnExecutionImplementationState,
    decision: TorRuntimePrivateAlphaLiveSpawnExecutionImplementationDecision,
    future_branch_recommendation: TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation,
    reason_code: &'static str,
    user_safe_message: &'static str,
) -> TorRuntimePrivateAlphaLiveSpawnExecutionImplementationPlaceholderResult {
    TorRuntimePrivateAlphaLiveSpawnExecutionImplementationPlaceholderResult {
        state,
        decision,
        future_branch_recommendation,
        reason_code,
        user_safe_message,
        placeholder_only: true,
        spawn_function_added: true,
        spawn_function_called: false,
        spawn_blocked_without_opt_in: true,
        manual_validation_required: true,
        local_tor_binary_must_be_developer_supplied: true,
        bundled_tor_binary_allowed: false,
        authorizes_browsing: false,
        authorizes_cef_proxy_apply: false,
        public_release_ready: false,
    }
}

/// Returns true when the path is inside this repository (bundled/vendored), which is disallowed.
fn binary_path_is_bundled_in_repo(path: &Path) -> bool {
    let repo_markers = ["/crates/", "/ltor-browser-code/", "/target/"];
    let text = path.to_string_lossy();
    repo_markers.iter().any(|marker| text.contains(marker))
}

/// Explicit private-alpha manual live spawn execution.
///
/// This is the only function in the workspace permitted to call `std::process::Command::spawn`
/// for Tor. It is **never** called from default runtime, session diagnostics, prototype checks,
/// normal validation scripts, or CI. It blocks unless every gate passes AND the dedicated manual
/// execute environment variable is set. It uses a fixed executable path plus fixed args (no shell,
/// no user-controlled command string), does not stream/parse output, does not connect to Tor, does
/// not query the control port, does not probe SOCKS, does not apply CEF proxy, and does not unlock
/// browsing.
pub fn attempt_private_alpha_live_spawn_execution_implementation(
    request: &PrivateAlphaLiveSpawnExecutionRequest,
) -> TorRuntimePrivateAlphaLiveSpawnExecutionImplementationAttemptResult {
    let diagnostics = plan_tor_runtime_private_alpha_live_spawn_execution_implementation();
    let prerequisites_met =
        diagnostics.tor_upstream_live_spawn_execution_implementation_prerequisites_met;

    // Gate 1: explicit opt-in argument AND environment opt-in.
    if !request.explicit_opt_in || !tor_runtime_tests_enabled() {
        return TorRuntimePrivateAlphaLiveSpawnExecutionImplementationAttemptResult::blocked(
            "explicit_opt_in_required",
            "Private-alpha live spawn execution requires explicit opt-in.",
            true,
            false,
            false,
            false,
            prerequisites_met,
        );
    }

    // Gate 2: manual validation checkpoint acknowledged.
    if !request.manual_validation_acknowledged {
        return TorRuntimePrivateAlphaLiveSpawnExecutionImplementationAttemptResult::blocked(
            "manual_validation_required",
            "Manual validation checkpoint must be acknowledged before live spawn execution.",
            false,
            true,
            false,
            false,
            prerequisites_met,
        );
    }

    // Gate 3: upstream prerequisites satisfied.
    if !prerequisites_met {
        return TorRuntimePrivateAlphaLiveSpawnExecutionImplementationAttemptResult::blocked(
            "prerequisites_not_met",
            "Live spawn execution prerequisites are not satisfied.",
            false,
            false,
            false,
            false,
            prerequisites_met,
        );
    }

    // Gate 4: developer-supplied binary path present and existing.
    let binary_path = match request.developer_supplied_binary_path.as_deref() {
        Some(path) if !path.trim().is_empty() => path.trim().to_string(),
        _ => {
            return TorRuntimePrivateAlphaLiveSpawnExecutionImplementationAttemptResult::blocked(
                "developer_supplied_tor_binary_required",
                "Developer-supplied Tor binary path is required.",
                false,
                false,
                true,
                false,
                prerequisites_met,
            );
        }
    };
    let path = Path::new(&binary_path);

    // Gate 5: binary must not be bundled/vendored into the repository.
    if binary_path_is_bundled_in_repo(path) {
        return TorRuntimePrivateAlphaLiveSpawnExecutionImplementationAttemptResult::blocked(
            "bundled_tor_binary_not_allowed",
            "Bundled or vendored Tor binaries are not allowed; supply a developer-local path.",
            false,
            false,
            false,
            true,
            prerequisites_met,
        );
    }

    // Gate 6: binary must exist on disk as a file.
    if !path.is_file() {
        return TorRuntimePrivateAlphaLiveSpawnExecutionImplementationAttemptResult::blocked(
            "binary_detection_failed",
            "Configured Tor binary path does not point to an existing file.",
            false,
            false,
            true,
            false,
            prerequisites_met,
        );
    }

    // Gate 7: dedicated manual execute env var must be set. Tests and CI never set it, so the
    // spawn below is unreachable outside a deliberate manual private-alpha developer run.
    let manual_execute = std::env::var(
        DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_IMPLEMENTATION_MANUAL_EXECUTE_ENV_VAR,
    )
    .map(|value| value == "1")
    .unwrap_or(false);
    if !manual_execute {
        return TorRuntimePrivateAlphaLiveSpawnExecutionImplementationAttemptResult::blocked(
            "manual_execute_env_var_required",
            "Set the dedicated manual execute env var to perform a private-alpha live spawn.",
            false,
            false,
            false,
            false,
            prerequisites_met,
        );
    }

    // All gates passed under an explicit manual private-alpha developer run. Spawn the developer
    // binary with a fixed, non-networked argument, without shell, without output capture. We do not
    // connect, query the control port, probe SOCKS, parse output, or wait here.
    perform_gated_manual_spawn(path, prerequisites_met)
}

#[cfg(not(test))]
fn perform_gated_manual_spawn(
    path: &Path,
    prerequisites_met: bool,
) -> TorRuntimePrivateAlphaLiveSpawnExecutionImplementationAttemptResult {
    use std::process::{Command, Stdio};

    // Fixed args only; `--version` validates the developer binary launches without starting the
    // Tor network daemon, connecting, opening the control port, or the SOCKS port.
    let spawn_result = Command::new(path)
        .arg("--version")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();

    match spawn_result {
        Ok(child) => {
            let process_id_assigned = child.id() != 0;
            TorRuntimePrivateAlphaLiveSpawnExecutionImplementationAttemptResult {
                attempted: true,
                execution_allowed: true,
                execution_blocked: false,
                blocked_reason: "manual_private_alpha_spawn_performed",
                user_safe_message:
                    "Private-alpha manual live spawn performed for developer validation only.",
                explicit_opt_in_missing: false,
                manual_validation_missing: false,
                developer_binary_missing: false,
                binary_bundled_in_repo: false,
                prerequisites_met,
                binary_executed: true,
                process_spawned: true,
                process_id_assigned,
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
        Err(_) => TorRuntimePrivateAlphaLiveSpawnExecutionImplementationAttemptResult::blocked(
            "spawn_failed",
            "Private-alpha manual live spawn failed to start the developer binary.",
            false,
            false,
            false,
            false,
            prerequisites_met,
        ),
    }
}

// In test builds the spawn body is compiled out entirely so no Tor process can ever be spawned by
// the test suite, even if every gate were somehow satisfied.
#[cfg(test)]
fn perform_gated_manual_spawn(
    _path: &Path,
    prerequisites_met: bool,
) -> TorRuntimePrivateAlphaLiveSpawnExecutionImplementationAttemptResult {
    TorRuntimePrivateAlphaLiveSpawnExecutionImplementationAttemptResult::blocked(
        "spawn_disabled_in_test_build",
        "Live spawn is compiled out of test builds.",
        false,
        false,
        false,
        false,
        prerequisites_met,
    )
}

fn derive_implementation_state(
    explicit_opt_in: bool,
    all_met: bool,
) -> TorRuntimePrivateAlphaLiveSpawnExecutionImplementationState {
    if !all_met {
        return TorRuntimePrivateAlphaLiveSpawnExecutionImplementationState::SpawnBlockedWithoutOptIn;
    }
    if !explicit_opt_in {
        return TorRuntimePrivateAlphaLiveSpawnExecutionImplementationState::LiveSpawnExecutionImplementationScaffoldOnly;
    }
    TorRuntimePrivateAlphaLiveSpawnExecutionImplementationState::ManualPrivateAlphaOnly
}

/// Plans private-alpha live spawn execution implementation labels without spawning Tor.
pub fn plan_tor_runtime_private_alpha_live_spawn_execution_implementation(
) -> TorRuntimePrivateAlphaLiveSpawnExecutionImplementationDiagnostics {
    let execution_opt_in = plan_tor_runtime_private_alpha_live_spawn_execution_opt_in();
    let manual_validation = plan_tor_runtime_private_alpha_live_launch_manual_validation();
    let binary = plan_tor_runtime_local_binary_detection();
    let command = plan_tor_opt_in_launch_command();
    let supervision = plan_tor_runtime_opt_in_process_supervision();
    let cleanup = plan_tor_runtime_private_alpha_shutdown_cleanup();

    let execution_opt_in_met = execution_opt_in
        .is_live_spawn_execution_opt_in_inert_by_default()
        && DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_IMPLEMENTATION_REQUIRES_EXECUTION_OPT_IN_GATE;
    let manual_validation_met = manual_validation
        .is_live_launch_manual_validation_inert_by_default()
        && DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_IMPLEMENTATION_REQUIRES_MANUAL_VALIDATION;
    let binary_met = binary.tor_local_binary_detection_enabled
        && DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_IMPLEMENTATION_REQUIRES_LOCAL_BINARY_DETECTION;
    let launch_met = command.tor_opt_in_launch_command_scaffold_enabled
        && DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_IMPLEMENTATION_REQUIRES_LAUNCH_COMMAND;
    let execution_gate_met =
        DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_IMPLEMENTATION_REQUIRES_LAUNCH_EXECUTION_GATE;
    let supervision_met = supervision.tor_opt_in_process_supervision_enabled
        && DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_IMPLEMENTATION_REQUIRES_PROCESS_SUPERVISION;
    let cleanup_met = cleanup.tor_upstream_shutdown_cleanup_prerequisites_met
        && DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_IMPLEMENTATION_REQUIRES_SHUTDOWN_CLEANUP;

    let all_met = execution_opt_in_met
        && manual_validation_met
        && binary_met
        && launch_met
        && execution_gate_met
        && supervision_met
        && cleanup_met;

    let explicit_opt_in = tor_runtime_tests_enabled();
    let state = derive_implementation_state(explicit_opt_in, all_met);

    TorRuntimePrivateAlphaLiveSpawnExecutionImplementationDiagnostics {
        tor_private_alpha_live_spawn_execution_implementation_enabled:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_IMPLEMENTATION_ENABLED,
        tor_private_alpha_live_spawn_execution_implementation_enabled_by_default:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_IMPLEMENTATION_ENABLED_BY_DEFAULT,
        tor_private_alpha_live_spawn_execution_implementation_planner_diagnostics_only:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_IMPLEMENTATION_PLANNER_DIAGNOSTICS_ONLY,
        tor_private_alpha_live_spawn_execution_implementation_state: if !explicit_opt_in && all_met {
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_IMPLEMENTATION_STATE
        } else {
            state.as_str()
        },
        tor_private_alpha_live_spawn_execution_implementation_decision:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_IMPLEMENTATION_DECISION,
        tor_private_alpha_live_spawn_execution_implementation_requires_explicit_opt_in:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_IMPLEMENTATION_REQUIRES_EXPLICIT_OPT_IN,
        tor_private_alpha_live_spawn_execution_implementation_requires_manual_validation:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_IMPLEMENTATION_REQUIRES_MANUAL_VALIDATION,
        tor_private_alpha_live_spawn_execution_implementation_requires_execution_opt_in_gate:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_IMPLEMENTATION_REQUIRES_EXECUTION_OPT_IN_GATE,
        tor_private_alpha_live_spawn_execution_implementation_requires_local_binary_detection:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_IMPLEMENTATION_REQUIRES_LOCAL_BINARY_DETECTION,
        tor_private_alpha_live_spawn_execution_implementation_requires_launch_command:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_IMPLEMENTATION_REQUIRES_LAUNCH_COMMAND,
        tor_private_alpha_live_spawn_execution_implementation_requires_launch_execution_gate:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_IMPLEMENTATION_REQUIRES_LAUNCH_EXECUTION_GATE,
        tor_private_alpha_live_spawn_execution_implementation_requires_process_supervision:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_IMPLEMENTATION_REQUIRES_PROCESS_SUPERVISION,
        tor_private_alpha_live_spawn_execution_implementation_requires_shutdown_cleanup:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_IMPLEMENTATION_REQUIRES_SHUTDOWN_CLEANUP,
        tor_private_alpha_live_spawn_execution_implementation_local_tor_binary_must_be_developer_supplied:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_IMPLEMENTATION_LOCAL_TOR_BINARY_MUST_BE_DEVELOPER_SUPPLIED,
        tor_private_alpha_live_spawn_execution_implementation_bundled_tor_binary_allowed:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_IMPLEMENTATION_BUNDLED_TOR_BINARY_ALLOWED,
        tor_private_alpha_live_spawn_execution_implementation_spawn_function_added:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_IMPLEMENTATION_SPAWN_FUNCTION_ADDED,
        tor_private_alpha_live_spawn_execution_implementation_spawn_function_called_by_default:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_IMPLEMENTATION_SPAWN_FUNCTION_CALLED_BY_DEFAULT,
        tor_private_alpha_live_spawn_execution_implementation_spawn_function_called_in_ci:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_IMPLEMENTATION_SPAWN_FUNCTION_CALLED_IN_CI,
        tor_private_alpha_live_spawn_execution_implementation_spawn_blocked_without_opt_in:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_IMPLEMENTATION_SPAWN_BLOCKED_WITHOUT_OPT_IN,
        tor_private_alpha_live_spawn_execution_implementation_authorizes_cef_proxy_apply:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_IMPLEMENTATION_AUTHORIZES_CEF_PROXY_APPLY,
        tor_private_alpha_live_spawn_execution_implementation_authorizes_browsing:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_IMPLEMENTATION_AUTHORIZES_BROWSING,
        tor_private_alpha_live_spawn_execution_implementation_public_release_ready:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_IMPLEMENTATION_PUBLIC_RELEASE_READY,
        tor_private_alpha_live_spawn_execution_implementation_future_branch_recommendation:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_IMPLEMENTATION_FUTURE_BRANCH_RECOMMENDATION,
        tor_binary_executed_in_ci_or_default: false,
        tor_process_spawned_in_ci_or_default: false,
        tor_process_id_assigned_in_ci_or_default: false,
        tor_process_stdout_streamed_in_ci_or_default: false,
        tor_process_stderr_streamed_in_ci_or_default: false,
        tor_process_output_parsed_in_ci_or_default: false,
        tor_bootstrap_progress_parsed_from_live_output_in_ci_or_default: false,
        tor_readiness_derived_from_live_process_in_ci_or_default: false,
        tor_readiness_derived_from_live_output_in_ci_or_default: false,
        tor_shutdown_signal_sent_in_ci_or_default: false,
        tor_kill_attempted_in_ci_or_default: false,
        tor_wait_attempted_in_ci_or_default: false,
        tor_runtime_directory_deleted_in_ci_or_default: false,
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
        tor_upstream_live_spawn_execution_implementation_prerequisites_met: all_met,
        tor_private_alpha_live_spawn_execution_implementation_check_command:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTION_IMPLEMENTATION_CHECK_COMMAND,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_env_lock::ClearedTorRuntimeTestEnv;

    #[test]
    fn live_spawn_execution_implementation_remains_inert_by_default() {
        let _env = ClearedTorRuntimeTestEnv::new();

        let impl_diag =
            TorRuntimePrivateAlphaLiveSpawnExecutionImplementationDiagnostics::scaffold_defaults();
        assert!(impl_diag.is_live_spawn_execution_implementation_inert_by_default());
        assert!(
            impl_diag.live_spawn_execution_implementation_blocks_spawn_and_not_ready_for_browsing()
        );
        assert!(
            !impl_diag.tor_private_alpha_live_spawn_execution_implementation_enabled_by_default
        );
        assert!(
            impl_diag
                .tor_private_alpha_live_spawn_execution_implementation_planner_diagnostics_only
        );
        assert!(
            impl_diag.tor_private_alpha_live_spawn_execution_implementation_spawn_function_added
        );
        assert!(
            !impl_diag.tor_private_alpha_live_spawn_execution_implementation_spawn_function_called_by_default
        );
        assert!(
            !impl_diag
                .tor_private_alpha_live_spawn_execution_implementation_spawn_function_called_in_ci
        );
        assert!(
            impl_diag
                .tor_private_alpha_live_spawn_execution_implementation_spawn_blocked_without_opt_in
        );
        assert!(
            impl_diag.tor_private_alpha_live_spawn_execution_implementation_local_tor_binary_must_be_developer_supplied
        );
        assert!(
            !impl_diag
                .tor_private_alpha_live_spawn_execution_implementation_bundled_tor_binary_allowed
        );
        assert!(
            !impl_diag.tor_private_alpha_live_spawn_execution_implementation_authorizes_browsing
        );
        assert!(
            !impl_diag
                .tor_private_alpha_live_spawn_execution_implementation_authorizes_cef_proxy_apply
        );
        assert!(
            !impl_diag.tor_private_alpha_live_spawn_execution_implementation_public_release_ready
        );
        assert!(!impl_diag.tor_binary_executed_in_ci_or_default);
        assert!(!impl_diag.tor_process_spawned_in_ci_or_default);
        assert!(!impl_diag.tor_process_id_assigned_in_ci_or_default);
        assert!(!impl_diag.tor_control_port_used);
        assert!(!impl_diag.tor_control_port_queried);
        assert!(!impl_diag.tor_socks_port_probed);
        assert!(!impl_diag.cef_proxy_apply_performed);
        assert!(!impl_diag.external_browsing_unlocked);
        assert!(impl_diag.tor_upstream_live_spawn_execution_implementation_prerequisites_met);
        assert_eq!(
            impl_diag.tor_private_alpha_live_spawn_execution_implementation_state,
            "live_spawn_execution_implementation_scaffold_only"
        );
        assert_eq!(
            impl_diag.tor_private_alpha_live_spawn_execution_implementation_decision,
            "live_spawn_execution_implementation_scaffold_only"
        );
        assert_eq!(
            impl_diag.tor_private_alpha_live_spawn_execution_implementation_check_command,
            "tor-runtime-private-alpha-live-spawn-execution-implementation-check"
        );
    }

    #[test]
    fn attempt_blocked_without_explicit_opt_in() {
        let _env = ClearedTorRuntimeTestEnv::new();
        let request = PrivateAlphaLiveSpawnExecutionRequest::default();
        let result = attempt_private_alpha_live_spawn_execution_implementation(&request);
        assert!(result.attempted);
        assert!(result.execution_blocked);
        assert!(!result.execution_allowed);
        assert!(!result.process_spawned);
        assert!(!result.binary_executed);
        assert!(result.explicit_opt_in_missing);
        assert_eq!(result.blocked_reason, "explicit_opt_in_required");
    }

    #[test]
    fn attempt_blocked_without_manual_validation_even_with_opt_in() {
        let _env = ClearedTorRuntimeTestEnv::new();
        std::env::set_var("LTOR_RUN_TOR_RUNTIME_TESTS", "1");
        let request = PrivateAlphaLiveSpawnExecutionRequest {
            explicit_opt_in: true,
            manual_validation_acknowledged: false,
            developer_supplied_binary_path: Some("/tmp/definitely-not-real-tor".to_string()),
        };
        let result = attempt_private_alpha_live_spawn_execution_implementation(&request);
        assert!(result.execution_blocked);
        assert!(!result.execution_allowed);
        assert!(!result.process_spawned);
        assert!(!result.binary_executed);
        assert_eq!(result.blocked_reason, "manual_validation_required");
        std::env::remove_var("LTOR_RUN_TOR_RUNTIME_TESTS");
    }

    #[test]
    fn attempt_blocked_for_bundled_binary_path() {
        let _env = ClearedTorRuntimeTestEnv::new();
        std::env::set_var("LTOR_RUN_TOR_RUNTIME_TESTS", "1");
        let request = PrivateAlphaLiveSpawnExecutionRequest {
            explicit_opt_in: true,
            manual_validation_acknowledged: true,
            developer_supplied_binary_path: Some(
                "/Users/dev/ltor-browser-code/crates/ltor-tor/tor".to_string(),
            ),
        };
        let result = attempt_private_alpha_live_spawn_execution_implementation(&request);
        assert!(result.execution_blocked);
        assert!(!result.process_spawned);
        assert!(!result.binary_executed);
        assert!(result.binary_bundled_in_repo);
        assert_eq!(result.blocked_reason, "bundled_tor_binary_not_allowed");
        std::env::remove_var("LTOR_RUN_TOR_RUNTIME_TESTS");
    }

    #[test]
    fn attempt_never_spawns_in_test_build_even_when_gates_pass() {
        // Spawn body is compiled out of test builds; verify no process is spawned regardless.
        let _env = ClearedTorRuntimeTestEnv::new();
        let result = perform_gated_manual_spawn(Path::new("/tmp/whatever"), true);
        assert!(result.execution_blocked);
        assert!(!result.process_spawned);
        assert!(!result.binary_executed);
        assert_eq!(result.blocked_reason, "spawn_disabled_in_test_build");
    }
}
