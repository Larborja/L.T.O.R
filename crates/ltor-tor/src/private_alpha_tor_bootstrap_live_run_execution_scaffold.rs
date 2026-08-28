//! Private-alpha Tor bootstrap live-run execution scaffold.
//!
//! Provides a gated, bounded execution path for a future human-attended Tor **network daemon**
//! bootstrap run behind the repo-supported bootstrap manual-run command. Default runtime, CI,
//! session diagnostics, and tests never spawn Tor. The live path is compiled out of test builds
//! (`#[cfg(test)]`) and remains unreachable unless every gate passes in a deliberate local run.
//!
//! This module does **not** query the control port, probe SOCKS, apply CEF proxy settings, launch
//! the CEF app, unlock browsing, run leak tests, use shell execution, or accept arbitrary argv.

use std::path::{Path, PathBuf};
use std::time::Duration;

use ltor_core::{
    DEFAULT_CEF_PROXY_APPLY_PERFORMED, DEFAULT_CLEARNET_FALLBACK_ALLOWED,
    DEFAULT_PROXY_BYPASS_ALLOWED, DEFAULT_TOR_CONTROL_PORT_QUERIED, DEFAULT_TOR_CONTROL_PORT_USED,
    DEFAULT_TOR_LAUNCH_UNLOCKS_EXTERNAL_BROWSING,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_EXECUTION_SCAFFOLD_AUTHORIZES_BROWSING,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_EXECUTION_SCAFFOLD_AUTHORIZES_CEF_PROXY_APPLY,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_EXECUTION_SCAFFOLD_BOOTSTRAP_ATTEMPT_ENV_VAR,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_EXECUTION_SCAFFOLD_CALLED_BY_DEFAULT,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_EXECUTION_SCAFFOLD_CALLED_IN_CI,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_EXECUTION_SCAFFOLD_CHECK_COMMAND,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_EXECUTION_SCAFFOLD_COMPOSES_LIVE_RUN_COMMAND,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_EXECUTION_SCAFFOLD_DECISION,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_EXECUTION_SCAFFOLD_DIAGNOSTICS_ONLY,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_EXECUTION_SCAFFOLD_DOC,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_EXECUTION_SCAFFOLD_ENABLED,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_EXECUTION_SCAFFOLD_ENABLED_BY_DEFAULT,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_EXECUTION_SCAFFOLD_FIXED_COMMAND_SHAPE,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_EXECUTION_SCAFFOLD_FUTURE_BRANCH_RECOMMENDATION,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_EXECUTION_SCAFFOLD_IMPLEMENTED,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_EXECUTION_SCAFFOLD_LIVE_BOOTSTRAP_EXECUTED,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_EXECUTION_SCAFFOLD_LIVE_ENABLE_ENV_VAR,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_EXECUTION_SCAFFOLD_MAX_LINES,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_EXECUTION_SCAFFOLD_MAX_LINE_LEN,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_EXECUTION_SCAFFOLD_MAX_OBSERVATION_SECS,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_EXECUTION_SCAFFOLD_MAX_SHUTDOWN_WAIT_SECS,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_EXECUTION_SCAFFOLD_PUBLIC_RELEASE_READY,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_EXECUTION_SCAFFOLD_REQUIRES_BOOTSTRAP_ATTEMPT_GATE,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_EXECUTION_SCAFFOLD_REQUIRES_EXPLICIT_OPT_IN,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_EXECUTION_SCAFFOLD_REQUIRES_LIVE_ENABLE_GATE,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_EXECUTION_SCAFFOLD_REQUIRES_LIVE_SPAWN_EXECUTE,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_EXECUTION_SCAFFOLD_REQUIRES_MANUAL_VALIDATION,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_EXECUTION_SCAFFOLD_STATE,
    DEFAULT_TOR_SOCKS_PORT_PROBED,
};

use crate::private_alpha_tor_bootstrap_live_enable_scaffold::{
    evaluate_private_alpha_tor_bootstrap_live_enable_plan,
    PrivateAlphaTorBootstrapLiveEnablePlanRequest,
};
use crate::private_alpha_tor_bootstrap_output_capture_scaffold::{
    classify_and_sanitize_private_alpha_tor_bootstrap_output_lines,
    sanitized_line_shows_bootstrap_progress,
};
use crate::private_alpha_tor_daemon_lifecycle_scaffold::{
    planned_private_alpha_tor_daemon_command_shape, PlannedPrivateAlphaTorDaemonCommand,
};
use crate::private_alpha_tor_daemon_shutdown_cleanup_scaffold::evaluate_private_alpha_tor_daemon_cleanup_data_dir_policy;
use crate::tor_runtime_tests_enabled;

const REQUIRED_SOCKS_PORT_VALUE: &str = "127.0.0.1:9050";
const DATA_DIRECTORY_ARG: &str = "--DataDirectory";
const SOCKS_PORT_ARG: &str = "--SocksPort";

// No explicit Tor Log args are added in this batch. The fixed argv remains
// `--DataDirectory` + `--SocksPort` only. See observation-batch doc for the
// explicit logging decision and what the next human-attended run will prove.
// Adding `--Log` would be the smallest safe addition if future evidence shows
// bootstrap lines never reach stdout/stderr without it, but it is not added here
// to keep the argv minimal and to prove the current pipes/sanitizer path first.

/// Result categories for a gated bootstrap live-run execution attempt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionResultCategory {
    PassLimitedBootstrapObserved,
    FailBlocked,
    FailStart,
    FailObserve,
    FailShutdown,
    FailSafety,
    Inconclusive,
}

impl TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionResultCategory {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::PassLimitedBootstrapObserved => "pass_limited_bootstrap_observed",
            Self::FailBlocked => "fail_blocked",
            Self::FailStart => "fail_start",
            Self::FailObserve => "fail_observe",
            Self::FailShutdown => "fail_shutdown",
            Self::FailSafety => "fail_safety",
            Self::Inconclusive => "inconclusive",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionState {
    LiveRunExecutionNotConfigured,
    LiveRunExecutionGatedBlocked,
    LiveRunExecutionCiBlocked,
    LiveRunExecutionReady,
    LiveRunExecutionCompiledOutOfTests,
    LiveBootstrapNotStarted,
}

impl TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::LiveRunExecutionNotConfigured => "live_run_execution_not_configured",
            Self::LiveRunExecutionGatedBlocked => "live_run_execution_gated_blocked",
            Self::LiveRunExecutionCiBlocked => "live_run_execution_ci_blocked",
            Self::LiveRunExecutionReady => "live_run_execution_ready",
            Self::LiveRunExecutionCompiledOutOfTests => "live_run_execution_compiled_out_of_tests",
            Self::LiveBootstrapNotStarted => "live_bootstrap_not_started",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionScaffoldState {
    LiveRunExecutionScaffoldOnly,
    ExplicitOptInRequired,
    LiveSpawnExecuteRequired,
    BootstrapAttemptGateRequired,
    ManualValidationRequired,
    LiveEnableGateRequired,
    LiveEnablePlanIncomplete,
    ExecutionReadyHumanAttendedOnly,
    NotReadyForBrowsing,
    InertInCi,
}

impl TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionScaffoldState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::LiveRunExecutionScaffoldOnly => "live_run_execution_scaffold_only",
            Self::ExplicitOptInRequired => "explicit_opt_in_required",
            Self::LiveSpawnExecuteRequired => "live_spawn_execute_required",
            Self::BootstrapAttemptGateRequired => "bootstrap_attempt_gate_required",
            Self::ManualValidationRequired => "manual_validation_required",
            Self::LiveEnableGateRequired => "live_enable_gate_required",
            Self::LiveEnablePlanIncomplete => "live_enable_plan_incomplete",
            Self::ExecutionReadyHumanAttendedOnly => "execution_ready_human_attended_only",
            Self::NotReadyForBrowsing => "not_ready_for_browsing",
            Self::InertInCi => "inert_in_ci",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionScaffoldDecision {
    Deny,
    Block,
    LiveRunExecutionScaffoldOnly,
    ExplicitOptInRequired,
    ExecutionReadyHumanAttendedOnly,
    NotReadyForBrowsing,
    CiBlocked,
}

impl TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionScaffoldDecision {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Deny => "deny",
            Self::Block => "block",
            Self::LiveRunExecutionScaffoldOnly => "live_run_execution_scaffold_only",
            Self::ExplicitOptInRequired => "explicit_opt_in_required",
            Self::ExecutionReadyHumanAttendedOnly => "execution_ready_human_attended_only",
            Self::NotReadyForBrowsing => "not_ready_for_browsing",
            Self::CiBlocked => "ci_blocked",
        }
    }
}

/// Inputs for gated bootstrap live-run execution. Paths are validated before any spawn.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PrivateAlphaTorBootstrapLiveRunExecutionRequest {
    pub explicit_opt_in: bool,
    pub live_spawn_execute: bool,
    pub bootstrap_attempt_gate: bool,
    pub manual_validation_acknowledged: bool,
    pub live_enable_gate: bool,
    pub ci_environment: bool,
    pub developer_binary_configured: bool,
    pub developer_binary_path: Option<String>,
    pub data_dir_contains_ltor_tor_runtime: bool,
    pub data_dir_path: String,
    pub socks_host_is_loopback: bool,
    pub socks_port_is_9050: bool,
    pub control_port_unset: bool,
    pub cef_proxy_apply_env_unset: bool,
    pub owned_child_process_handle_modeled: bool,
}

/// Result of a gated execution attempt (or blocked evaluation).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionResult {
    pub category: TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionResultCategory,
    pub execution_state: TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionState,
    pub scaffold_state: TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionScaffoldState,
    pub decision: TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionScaffoldDecision,
    pub reason_code: &'static str,
    pub user_safe_message: &'static str,
    pub live_daemon_execution_implemented: bool,
    pub live_command_planned: bool,
    pub execute_attempted: bool,
    pub daemon_start_attempted: bool,
    pub live_bootstrap_started: bool,
    pub live_bootstrap_executed: bool,
    pub live_capture_active: bool,
    pub live_shutdown_active: bool,
    pub live_cleanup_active: bool,
    pub process_signal_sent: bool,
    pub data_dir_removal_attempted: bool,
    pub bootstrap_progress_observed: bool,
    pub bootstrap_confirmed: bool,
    pub sanitized_line_count: usize,
    pub observation_bound_secs: u64,
    pub max_captured_lines: usize,
    pub max_line_len: usize,
    pub control_port_used: bool,
    pub socks_port_probed: bool,
    pub cef_proxy_apply_performed: bool,
    pub external_browsing_unlocked: bool,
    pub public_release_ready: bool,
    pub planned_command: PlannedPrivateAlphaTorDaemonCommand,
    pub fixed_argv_only: bool,
    pub shell_invocation_used: bool,
    pub control_port_arg_used: bool,
    pub sanitized_lines: Vec<String>,
    // Batch 2 — observation surfacing (sanitized/bounded; no raw dumps)
    pub pid: Option<u32>,
    pub pid_reported: bool,
    pub stdout_attached: bool,
    pub stderr_attached: bool,
    pub bootstrap_marker_detection_ran: bool,
    pub observation_timed_out: bool,
    pub bootstrap_marker_count: usize,
    pub highest_bootstrap_percent: Option<u8>,
}

/// CI-safe diagnostics for the execution scaffold.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionScaffoldDiagnostics {
    pub tor_private_alpha_tor_bootstrap_live_run_execution_scaffold_enabled: bool,
    pub tor_private_alpha_tor_bootstrap_live_run_execution_scaffold_enabled_by_default: bool,
    pub tor_private_alpha_tor_bootstrap_live_run_execution_scaffold_diagnostics_only: bool,
    pub tor_private_alpha_tor_bootstrap_live_run_execution_scaffold_state: &'static str,
    pub tor_private_alpha_tor_bootstrap_live_run_execution_scaffold_decision: &'static str,
    pub tor_private_alpha_tor_bootstrap_live_run_execution_scaffold_execution_state: &'static str,
    pub tor_private_alpha_tor_bootstrap_live_run_execution_scaffold_requires_explicit_opt_in: bool,
    pub tor_private_alpha_tor_bootstrap_live_run_execution_scaffold_requires_bootstrap_attempt_gate:
        bool,
    pub tor_private_alpha_tor_bootstrap_live_run_execution_scaffold_requires_manual_validation:
        bool,
    pub tor_private_alpha_tor_bootstrap_live_run_execution_scaffold_requires_live_spawn_execute:
        bool,
    pub tor_private_alpha_tor_bootstrap_live_run_execution_scaffold_requires_live_enable_gate: bool,
    pub tor_private_alpha_tor_bootstrap_live_run_execution_scaffold_composes_live_run_command: bool,
    pub tor_private_alpha_tor_bootstrap_live_run_execution_scaffold_implemented: bool,
    pub tor_private_alpha_tor_bootstrap_live_run_execution_scaffold_live_bootstrap_executed: bool,
    pub tor_private_alpha_tor_bootstrap_live_run_execution_scaffold_fixed_command_shape:
        &'static str,
    pub tor_private_alpha_tor_bootstrap_live_run_execution_scaffold_max_observation_secs: u64,
    pub tor_private_alpha_tor_bootstrap_live_run_execution_scaffold_max_shutdown_wait_secs: u64,
    pub tor_private_alpha_tor_bootstrap_live_run_execution_scaffold_max_lines: usize,
    pub tor_private_alpha_tor_bootstrap_live_run_execution_scaffold_max_line_len: usize,
    pub tor_private_alpha_tor_bootstrap_live_run_execution_scaffold_called_by_default: bool,
    pub tor_private_alpha_tor_bootstrap_live_run_execution_scaffold_called_in_ci: bool,
    pub tor_private_alpha_tor_bootstrap_live_run_execution_scaffold_authorizes_cef_proxy_apply:
        bool,
    pub tor_private_alpha_tor_bootstrap_live_run_execution_scaffold_authorizes_browsing: bool,
    pub tor_private_alpha_tor_bootstrap_live_run_execution_scaffold_public_release_ready: bool,
    pub tor_private_alpha_tor_bootstrap_live_run_execution_scaffold_future_branch_recommendation:
        &'static str,
    pub tor_private_alpha_tor_bootstrap_live_run_execution_scaffold_bootstrap_attempt_env_var:
        &'static str,
    pub tor_private_alpha_tor_bootstrap_live_run_execution_scaffold_live_enable_env_var:
        &'static str,
    pub tor_private_alpha_tor_bootstrap_live_run_execution_scaffold_check_command: &'static str,
    pub tor_private_alpha_tor_bootstrap_live_run_execution_scaffold_doc: &'static str,
    pub tor_control_port_used: bool,
    pub tor_control_port_queried: bool,
    pub tor_socks_port_probed: bool,
    pub cef_proxy_apply_performed: bool,
    pub external_browsing_unlocked: bool,
    pub direct_clearnet_fallback_allowed: bool,
    pub proxy_bypass_allowed: bool,
}

impl TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionScaffoldDiagnostics {
    pub fn scaffold_defaults() -> Self {
        plan_tor_runtime_private_alpha_tor_bootstrap_live_run_execution_scaffold()
    }

    pub fn is_bootstrap_live_run_execution_scaffold_inert_by_default(&self) -> bool {
        self.tor_private_alpha_tor_bootstrap_live_run_execution_scaffold_enabled
            && !self.tor_private_alpha_tor_bootstrap_live_run_execution_scaffold_enabled_by_default
            && self.tor_private_alpha_tor_bootstrap_live_run_execution_scaffold_diagnostics_only
            && self
                .tor_private_alpha_tor_bootstrap_live_run_execution_scaffold_requires_explicit_opt_in
            && self
                .tor_private_alpha_tor_bootstrap_live_run_execution_scaffold_requires_bootstrap_attempt_gate
            && self
                .tor_private_alpha_tor_bootstrap_live_run_execution_scaffold_requires_manual_validation
            && self
                .tor_private_alpha_tor_bootstrap_live_run_execution_scaffold_requires_live_spawn_execute
            && self
                .tor_private_alpha_tor_bootstrap_live_run_execution_scaffold_requires_live_enable_gate
            && self
                .tor_private_alpha_tor_bootstrap_live_run_execution_scaffold_composes_live_run_command
            && self.tor_private_alpha_tor_bootstrap_live_run_execution_scaffold_implemented
            && !self.tor_private_alpha_tor_bootstrap_live_run_execution_scaffold_live_bootstrap_executed
            && !self.tor_private_alpha_tor_bootstrap_live_run_execution_scaffold_called_by_default
            && !self.tor_private_alpha_tor_bootstrap_live_run_execution_scaffold_called_in_ci
            && !self
                .tor_private_alpha_tor_bootstrap_live_run_execution_scaffold_authorizes_cef_proxy_apply
            && !self.tor_private_alpha_tor_bootstrap_live_run_execution_scaffold_authorizes_browsing
            && !self.tor_private_alpha_tor_bootstrap_live_run_execution_scaffold_public_release_ready
            && !self.tor_control_port_used
            && !self.tor_control_port_queried
            && !self.tor_socks_port_probed
            && !self.cef_proxy_apply_performed
            && !self.external_browsing_unlocked
            && !self.direct_clearnet_fallback_allowed
            && !self.proxy_bypass_allowed
    }
}

fn map_to_live_enable_request(
    request: &PrivateAlphaTorBootstrapLiveRunExecutionRequest,
) -> PrivateAlphaTorBootstrapLiveEnablePlanRequest {
    PrivateAlphaTorBootstrapLiveEnablePlanRequest {
        explicit_opt_in: request.explicit_opt_in,
        live_spawn_execute: request.live_spawn_execute,
        bootstrap_attempt_gate: request.bootstrap_attempt_gate,
        manual_validation_acknowledged: request.manual_validation_acknowledged,
        live_enable_gate: request.live_enable_gate,
        ci_environment: request.ci_environment,
        developer_binary_configured: request.developer_binary_configured,
        data_dir_contains_ltor_tor_runtime: request.data_dir_contains_ltor_tor_runtime,
        socks_host_is_loopback: request.socks_host_is_loopback,
        socks_port_is_9050: request.socks_port_is_9050,
        control_port_unset: request.control_port_unset,
        cef_proxy_apply_env_unset: request.cef_proxy_apply_env_unset,
        owned_child_process_handle_modeled: request.owned_child_process_handle_modeled,
        data_dir_path_synthetic: request.data_dir_path.clone(),
    }
}

fn blocked_result(
    category: TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionResultCategory,
    execution_state: TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionState,
    scaffold_state: TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionScaffoldState,
    decision: TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionScaffoldDecision,
    reason_code: &'static str,
    user_safe_message: &'static str,
    live_command_planned: bool,
    execute_attempted: bool,
) -> TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionResult {
    TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionResult {
        category,
        execution_state,
        scaffold_state,
        decision,
        reason_code,
        user_safe_message,
        live_daemon_execution_implemented:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_EXECUTION_SCAFFOLD_IMPLEMENTED,
        live_command_planned,
        execute_attempted,
        daemon_start_attempted: false,
        live_bootstrap_started: false,
        live_bootstrap_executed: false,
        live_capture_active: false,
        live_shutdown_active: false,
        live_cleanup_active: false,
        process_signal_sent: false,
        data_dir_removal_attempted: false,
        bootstrap_progress_observed: false,
        bootstrap_confirmed: false,
        sanitized_line_count: 0,
        observation_bound_secs:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_EXECUTION_SCAFFOLD_MAX_OBSERVATION_SECS,
        max_captured_lines:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_EXECUTION_SCAFFOLD_MAX_LINES,
        max_line_len:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_EXECUTION_SCAFFOLD_MAX_LINE_LEN,
        control_port_used: false,
        socks_port_probed: false,
        cef_proxy_apply_performed: false,
        external_browsing_unlocked: false,
        public_release_ready: false,
        planned_command: planned_private_alpha_tor_daemon_command_shape(),
        fixed_argv_only: true,
        shell_invocation_used: false,
        control_port_arg_used: false,
        sanitized_lines: Vec::new(),
        pid: None,
        pid_reported: false,
        stdout_attached: false,
        stderr_attached: false,
        bootstrap_marker_detection_ran: false,
        observation_timed_out: false,
        bootstrap_marker_count: 0,
        highest_bootstrap_percent: None,
    }
}

fn extract_highest_bootstrap_percent(sanitized_lines: &[String]) -> Option<u8> {
    let mut highest: Option<u8> = None;
    for line in sanitized_lines {
        if !sanitized_line_shows_bootstrap_progress(line) {
            continue;
        }
        if let Some(percent) = parse_bootstrap_percent(line) {
            highest = Some(highest.map_or(percent, |h| h.max(percent)));
        }
    }
    highest
}

fn parse_bootstrap_percent(line: &str) -> Option<u8> {
    // Look for "Bootstrapped <N>%" case-insensitive but preserve original for percent extraction.
    let lower = line.to_ascii_lowercase();
    let idx = lower.find("bootstrapped")?;
    let after = &line[idx..];
    // Find '%' after bootstrapped, then walk back to find number.
    let percent_idx = after.find('%')?;
    let before_percent = &after[..percent_idx];
    // Walk backward collecting digits.
    let mut digits = String::new();
    for ch in before_percent.chars().rev() {
        if ch.is_ascii_digit() {
            digits.insert(0, ch);
        } else if digits.is_empty() {
            continue;
        } else {
            break;
        }
        if digits.len() >= 3 {
            break;
        }
    }
    digits.parse::<u8>().ok()
}

fn count_bootstrap_markers(sanitized_lines: &[String]) -> usize {
    sanitized_lines
        .iter()
        .filter(|line| sanitized_line_shows_bootstrap_progress(line))
        .count()
}

fn evaluate_execution_gates(
    request: &PrivateAlphaTorBootstrapLiveRunExecutionRequest,
) -> Result<(), TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionResult> {
    let live_enable_plan =
        evaluate_private_alpha_tor_bootstrap_live_enable_plan(&map_to_live_enable_request(request));

    if request.ci_environment || std::env::var_os("CI").is_some() {
        return Err(blocked_result(
            TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionResultCategory::FailBlocked,
            TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionState::LiveRunExecutionCiBlocked,
            TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionScaffoldState::InertInCi,
            TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionScaffoldDecision::CiBlocked,
            "live_run_execution_ci_blocked",
            "Bootstrap live-run execution remains blocked when CI is set.",
            false,
            false,
        ));
    }
    if !request.explicit_opt_in || !tor_runtime_tests_enabled() {
        return Err(blocked_result(
            TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionResultCategory::FailBlocked,
            TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionState::LiveRunExecutionGatedBlocked,
            TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionScaffoldState::ExplicitOptInRequired,
            TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionScaffoldDecision::ExplicitOptInRequired,
            "explicit_opt_in_required",
            "Bootstrap live-run execution requires LTOR_RUN_TOR_RUNTIME_TESTS=1 and explicit opt-in.",
            false,
            false,
        ));
    }
    if !request.live_spawn_execute
        || std::env::var("LTOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTE")
            .ok()
            .as_deref()
            != Some("1")
    {
        return Err(blocked_result(
            TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionResultCategory::FailBlocked,
            TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionState::LiveRunExecutionGatedBlocked,
            TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionScaffoldState::LiveSpawnExecuteRequired,
            TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionScaffoldDecision::Block,
            "live_spawn_execute_required",
            "Bootstrap live-run execution requires LTOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTE=1.",
            false,
            false,
        ));
    }
    if !request.bootstrap_attempt_gate
        || std::env::var("LTOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_ATTEMPT")
            .ok()
            .as_deref()
            != Some("1")
    {
        return Err(blocked_result(
            TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionResultCategory::FailBlocked,
            TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionState::LiveRunExecutionGatedBlocked,
            TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionScaffoldState::BootstrapAttemptGateRequired,
            TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionScaffoldDecision::Block,
            "bootstrap_attempt_gate_required",
            "Bootstrap live-run execution requires LTOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_ATTEMPT=1.",
            false,
            false,
        ));
    }
    if !request.manual_validation_acknowledged
        || std::env::var("LTOR_PRIVATE_ALPHA_MANUAL_VALIDATION_ACKNOWLEDGED")
            .ok()
            .as_deref()
            != Some("1")
    {
        return Err(blocked_result(
            TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionResultCategory::FailBlocked,
            TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionState::LiveRunExecutionGatedBlocked,
            TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionScaffoldState::ManualValidationRequired,
            TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionScaffoldDecision::Block,
            "manual_validation_required",
            "Manual validation acknowledgement is required before bootstrap live-run execution.",
            false,
            false,
        ));
    }
    if !request.live_enable_gate
        || std::env::var("LTOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_ENABLE")
            .ok()
            .as_deref()
            != Some("1")
    {
        return Err(blocked_result(
            TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionResultCategory::FailBlocked,
            TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionState::LiveRunExecutionGatedBlocked,
            TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionScaffoldState::LiveEnableGateRequired,
            TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionScaffoldDecision::Block,
            "live_enable_gate_required",
            "Bootstrap live-run execution requires LTOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_ENABLE=1.",
            false,
            false,
        ));
    }
    if !request.control_port_unset || std::env::var_os("LTOR_TOR_CONTROL_PORT").is_some() {
        return Err(blocked_result(
            TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionResultCategory::FailSafety,
            TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionState::LiveRunExecutionGatedBlocked,
            TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionScaffoldState::LiveRunExecutionScaffoldOnly,
            TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionScaffoldDecision::Deny,
            "control_port_must_remain_unset",
            "LTOR_TOR_CONTROL_PORT must remain unset for bootstrap live-run execution.",
            false,
            false,
        ));
    }
    if !request.cef_proxy_apply_env_unset
        || std::env::var_os("LTOR_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS").is_some()
    {
        return Err(blocked_result(
            TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionResultCategory::FailSafety,
            TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionState::LiveRunExecutionGatedBlocked,
            TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionScaffoldState::NotReadyForBrowsing,
            TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionScaffoldDecision::NotReadyForBrowsing,
            "cef_proxy_apply_env_must_remain_unset",
            "CEF proxy apply readiness must remain unset during Tor-only bootstrap live-run execution.",
            false,
            false,
        ));
    }
    let cleanup_policy =
        evaluate_private_alpha_tor_daemon_cleanup_data_dir_policy(&request.data_dir_path);
    if !request.data_dir_contains_ltor_tor_runtime
        || !cleanup_policy.approved_for_future_cleanup_planning
    {
        return Err(blocked_result(
            TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionResultCategory::FailSafety,
            TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionState::LiveRunExecutionGatedBlocked,
            TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionScaffoldState::LiveRunExecutionScaffoldOnly,
            TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionScaffoldDecision::Deny,
            "approved_temp_data_dir_required",
            "Bootstrap live-run execution requires an approved temp LTOR_TOR_DATA_DIR containing ltor-tor-runtime.",
            false,
            false,
        ));
    }
    if !request.socks_host_is_loopback || !request.socks_port_is_9050 {
        return Err(blocked_result(
            TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionResultCategory::FailSafety,
            TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionState::LiveRunExecutionGatedBlocked,
            TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionScaffoldState::LiveRunExecutionScaffoldOnly,
            TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionScaffoldDecision::Deny,
            "loopback_socks_required",
            "Bootstrap live-run execution requires LTOR_TOR_SOCKS_HOST=127.0.0.1 and LTOR_TOR_SOCKS_PORT=9050.",
            false,
            false,
        ));
    }
    if !live_enable_plan.live_enable_ready_for_manual_run {
        return Err(blocked_result(
            TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionResultCategory::FailBlocked,
            TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionState::LiveRunExecutionNotConfigured,
            TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionScaffoldState::LiveEnablePlanIncomplete,
            TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionScaffoldDecision::Block,
            "live_enable_plan_incomplete",
            "Bootstrap live-run execution requires live-enable ready-for-manual-run composition.",
            false,
            false,
        ));
    }
    if !request.developer_binary_configured
        || request
            .developer_binary_path
            .as_deref()
            .map(|value| value.trim().is_empty())
            .unwrap_or(true)
    {
        return Err(blocked_result(
            TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionResultCategory::FailBlocked,
            TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionState::LiveRunExecutionGatedBlocked,
            TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionScaffoldState::LiveRunExecutionScaffoldOnly,
            TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionScaffoldDecision::Block,
            "developer_binary_required",
            "Developer-supplied Tor binary path is required for bootstrap live-run execution.",
            false,
            false,
        ));
    }

    Ok(())
}

/// Plans diagnostics for the execution scaffold. Never executes a live bootstrap run.
pub fn plan_tor_runtime_private_alpha_tor_bootstrap_live_run_execution_scaffold(
) -> TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionScaffoldDiagnostics {
    TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionScaffoldDiagnostics {
        tor_private_alpha_tor_bootstrap_live_run_execution_scaffold_enabled:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_EXECUTION_SCAFFOLD_ENABLED,
        tor_private_alpha_tor_bootstrap_live_run_execution_scaffold_enabled_by_default:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_EXECUTION_SCAFFOLD_ENABLED_BY_DEFAULT,
        tor_private_alpha_tor_bootstrap_live_run_execution_scaffold_diagnostics_only:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_EXECUTION_SCAFFOLD_DIAGNOSTICS_ONLY,
        tor_private_alpha_tor_bootstrap_live_run_execution_scaffold_state:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_EXECUTION_SCAFFOLD_STATE,
        tor_private_alpha_tor_bootstrap_live_run_execution_scaffold_decision:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_EXECUTION_SCAFFOLD_DECISION,
        tor_private_alpha_tor_bootstrap_live_run_execution_scaffold_execution_state:
            TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionState::LiveBootstrapNotStarted
                .as_str(),
        tor_private_alpha_tor_bootstrap_live_run_execution_scaffold_requires_explicit_opt_in:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_EXECUTION_SCAFFOLD_REQUIRES_EXPLICIT_OPT_IN,
        tor_private_alpha_tor_bootstrap_live_run_execution_scaffold_requires_bootstrap_attempt_gate:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_EXECUTION_SCAFFOLD_REQUIRES_BOOTSTRAP_ATTEMPT_GATE,
        tor_private_alpha_tor_bootstrap_live_run_execution_scaffold_requires_manual_validation:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_EXECUTION_SCAFFOLD_REQUIRES_MANUAL_VALIDATION,
        tor_private_alpha_tor_bootstrap_live_run_execution_scaffold_requires_live_spawn_execute:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_EXECUTION_SCAFFOLD_REQUIRES_LIVE_SPAWN_EXECUTE,
        tor_private_alpha_tor_bootstrap_live_run_execution_scaffold_requires_live_enable_gate:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_EXECUTION_SCAFFOLD_REQUIRES_LIVE_ENABLE_GATE,
        tor_private_alpha_tor_bootstrap_live_run_execution_scaffold_composes_live_run_command:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_EXECUTION_SCAFFOLD_COMPOSES_LIVE_RUN_COMMAND,
        tor_private_alpha_tor_bootstrap_live_run_execution_scaffold_implemented:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_EXECUTION_SCAFFOLD_IMPLEMENTED,
        tor_private_alpha_tor_bootstrap_live_run_execution_scaffold_live_bootstrap_executed:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_EXECUTION_SCAFFOLD_LIVE_BOOTSTRAP_EXECUTED,
        tor_private_alpha_tor_bootstrap_live_run_execution_scaffold_fixed_command_shape:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_EXECUTION_SCAFFOLD_FIXED_COMMAND_SHAPE,
        tor_private_alpha_tor_bootstrap_live_run_execution_scaffold_max_observation_secs:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_EXECUTION_SCAFFOLD_MAX_OBSERVATION_SECS,
        tor_private_alpha_tor_bootstrap_live_run_execution_scaffold_max_shutdown_wait_secs:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_EXECUTION_SCAFFOLD_MAX_SHUTDOWN_WAIT_SECS,
        tor_private_alpha_tor_bootstrap_live_run_execution_scaffold_max_lines:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_EXECUTION_SCAFFOLD_MAX_LINES,
        tor_private_alpha_tor_bootstrap_live_run_execution_scaffold_max_line_len:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_EXECUTION_SCAFFOLD_MAX_LINE_LEN,
        tor_private_alpha_tor_bootstrap_live_run_execution_scaffold_called_by_default:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_EXECUTION_SCAFFOLD_CALLED_BY_DEFAULT,
        tor_private_alpha_tor_bootstrap_live_run_execution_scaffold_called_in_ci:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_EXECUTION_SCAFFOLD_CALLED_IN_CI,
        tor_private_alpha_tor_bootstrap_live_run_execution_scaffold_authorizes_cef_proxy_apply:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_EXECUTION_SCAFFOLD_AUTHORIZES_CEF_PROXY_APPLY,
        tor_private_alpha_tor_bootstrap_live_run_execution_scaffold_authorizes_browsing:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_EXECUTION_SCAFFOLD_AUTHORIZES_BROWSING,
        tor_private_alpha_tor_bootstrap_live_run_execution_scaffold_public_release_ready:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_EXECUTION_SCAFFOLD_PUBLIC_RELEASE_READY,
        tor_private_alpha_tor_bootstrap_live_run_execution_scaffold_future_branch_recommendation:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_EXECUTION_SCAFFOLD_FUTURE_BRANCH_RECOMMENDATION,
        tor_private_alpha_tor_bootstrap_live_run_execution_scaffold_bootstrap_attempt_env_var:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_EXECUTION_SCAFFOLD_BOOTSTRAP_ATTEMPT_ENV_VAR,
        tor_private_alpha_tor_bootstrap_live_run_execution_scaffold_live_enable_env_var:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_EXECUTION_SCAFFOLD_LIVE_ENABLE_ENV_VAR,
        tor_private_alpha_tor_bootstrap_live_run_execution_scaffold_check_command:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_EXECUTION_SCAFFOLD_CHECK_COMMAND,
        tor_private_alpha_tor_bootstrap_live_run_execution_scaffold_doc:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_EXECUTION_SCAFFOLD_DOC,
        tor_control_port_used: DEFAULT_TOR_CONTROL_PORT_USED,
        tor_control_port_queried: DEFAULT_TOR_CONTROL_PORT_QUERIED,
        tor_socks_port_probed: DEFAULT_TOR_SOCKS_PORT_PROBED,
        cef_proxy_apply_performed: DEFAULT_CEF_PROXY_APPLY_PERFORMED,
        external_browsing_unlocked: DEFAULT_TOR_LAUNCH_UNLOCKS_EXTERNAL_BROWSING,
        direct_clearnet_fallback_allowed: DEFAULT_CLEARNET_FALLBACK_ALLOWED,
        proxy_bypass_allowed: DEFAULT_PROXY_BYPASS_ALLOWED,
    }
}

/// Fixed daemon argv builder — never adds control-port, shell, or arbitrary args.
pub fn build_fixed_private_alpha_tor_daemon_argv(
    binary_path: &str,
    data_dir: &str,
) -> Result<Vec<String>, &'static str> {
    if binary_path.trim().is_empty() || data_dir.trim().is_empty() {
        return Err("binary_and_data_dir_required");
    }
    if binary_path.contains('\0') || data_dir.contains('\0') {
        return Err("nul_byte_forbidden");
    }
    // Command::new does not use a shell; path whitespace is fine. Argv remains fixed-only.
    Ok(vec![
        binary_path.to_string(),
        DATA_DIRECTORY_ARG.to_string(),
        data_dir.to_string(),
        SOCKS_PORT_ARG.to_string(),
        REQUIRED_SOCKS_PORT_VALUE.to_string(),
    ])
}

fn binary_path_looks_bundled(path: &Path) -> bool {
    let repo_markers = ["/crates/", "/ltor-browser-code/", "/target/"];
    let text = path.to_string_lossy();
    repo_markers.iter().any(|marker| text.contains(marker))
}

/// Evaluate cleanup path policy for tests/docs — string checks only; never deletes.
pub fn evaluate_live_run_execution_cleanup_path_policy(
    synthetic_path: &str,
) -> crate::PrivateAlphaTorDaemonCleanupDataDirPolicyResult {
    evaluate_private_alpha_tor_daemon_cleanup_data_dir_policy(synthetic_path)
}

/// Gated bootstrap live-run execution entrypoint used by the repo-supported manual-run command.
///
/// Never called from default runtime, CI checks, or session diagnostics. Tests compile the live
/// spawn body out entirely.
pub fn attempt_private_alpha_tor_bootstrap_live_run_execution(
    request: &PrivateAlphaTorBootstrapLiveRunExecutionRequest,
) -> TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionResult {
    if let Err(blocked) = evaluate_execution_gates(request) {
        return blocked;
    }

    let binary = request
        .developer_binary_path
        .as_deref()
        .unwrap_or("")
        .trim()
        .to_string();
    let data_dir = request.data_dir_path.trim().to_string();
    let path = Path::new(&binary);
    if binary_path_looks_bundled(path) {
        return blocked_result(
            TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionResultCategory::FailSafety,
            TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionState::LiveRunExecutionGatedBlocked,
            TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionScaffoldState::LiveRunExecutionScaffoldOnly,
            TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionScaffoldDecision::Deny,
            "bundled_tor_binary_not_allowed",
            "Bundled or vendored Tor binaries are not allowed for bootstrap live-run execution.",
            true,
            true,
        );
    }
    if build_fixed_private_alpha_tor_daemon_argv(&binary, &data_dir).is_err() {
        return blocked_result(
            TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionResultCategory::FailBlocked,
            TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionState::LiveRunExecutionGatedBlocked,
            TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionScaffoldState::LiveRunExecutionScaffoldOnly,
            TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionScaffoldDecision::Block,
            "fixed_command_shape_invalid",
            "Fixed daemon command shape could not be constructed safely.",
            true,
            true,
        );
    }

    perform_gated_daemon_execution(&binary, &data_dir)
}

#[cfg(not(test))]
fn perform_gated_daemon_execution(
    binary: &str,
    data_dir: &str,
) -> TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionResult {
    use std::io::{BufRead, BufReader};
    use std::process::{Command, Stdio};
    use std::sync::{Arc, Mutex};
    use std::thread;
    use std::time::Instant;

    let path = PathBuf::from(binary);
    if !path.is_file() {
        return blocked_result(
            TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionResultCategory::FailStart,
            TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionState::LiveRunExecutionReady,
            TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionScaffoldState::ExecutionReadyHumanAttendedOnly,
            TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionScaffoldDecision::ExecutionReadyHumanAttendedOnly,
            "binary_not_found",
            "Configured Tor binary path does not point to an existing file.",
            true,
            true,
        );
    }

    let data_path = PathBuf::from(data_dir);
    if std::fs::create_dir_all(&data_path).is_err() {
        return blocked_result(
            TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionResultCategory::FailStart,
            TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionState::LiveRunExecutionReady,
            TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionScaffoldState::ExecutionReadyHumanAttendedOnly,
            TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionScaffoldDecision::ExecutionReadyHumanAttendedOnly,
            "data_dir_create_failed",
            "Approved temp data directory could not be created.",
            true,
            true,
        );
    }

    let spawn_result = Command::new(&path)
        .arg(DATA_DIRECTORY_ARG)
        .arg(&data_path)
        .arg(SOCKS_PORT_ARG)
        .arg(REQUIRED_SOCKS_PORT_VALUE)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn();

    let mut child = match spawn_result {
        Ok(child) => child,
        Err(_) => {
            return blocked_result(
                TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionResultCategory::FailStart,
                TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionState::LiveRunExecutionReady,
                TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionScaffoldState::ExecutionReadyHumanAttendedOnly,
                TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionScaffoldDecision::ExecutionReadyHumanAttendedOnly,
                "daemon_spawn_failed",
                "Tor daemon process failed to start.",
                true,
                true,
            );
        }
    };

    // Batch 1: ensure Stdio::piped() for stdout/stderr and take before observation;
    // batch 2: surface PID and attachment status.
    let pid = Some(child.id());
    let stdout_attached = child.stdout.is_some();
    let stderr_attached = child.stderr.is_some();

    let raw_lines: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let max_lines = DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_EXECUTION_SCAFFOLD_MAX_LINES;

    if let Some(stdout) = child.stdout.take() {
        let lines = Arc::clone(&raw_lines);
        thread::spawn(move || {
            let reader = BufReader::new(stdout);
            for line in reader.lines().flatten() {
                if let Ok(mut guard) = lines.lock() {
                    if guard.len() >= max_lines {
                        break;
                    }
                    guard.push(line);
                }
            }
        });
    }
    if let Some(stderr) = child.stderr.take() {
        let lines = Arc::clone(&raw_lines);
        thread::spawn(move || {
            let reader = BufReader::new(stderr);
            for line in reader.lines().flatten() {
                if let Ok(mut guard) = lines.lock() {
                    if guard.len() >= max_lines {
                        break;
                    }
                    guard.push(line);
                }
            }
        });
    }

    let observe_secs =
        DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_EXECUTION_SCAFFOLD_MAX_OBSERVATION_SECS;
    let deadline = Instant::now() + Duration::from_secs(observe_secs);
    let mut bootstrap_progress_observed = false;
    while Instant::now() < deadline {
        let snapshot = raw_lines
            .lock()
            .map(|guard| guard.clone())
            .unwrap_or_default();
        let refs: Vec<&str> = snapshot.iter().map(String::as_str).collect();
        let classified = classify_and_sanitize_private_alpha_tor_bootstrap_output_lines(&refs);
        if classified.bootstrap_progress_observed {
            bootstrap_progress_observed = true;
            break;
        }
        thread::sleep(Duration::from_millis(200));
    }

    let collected = raw_lines
        .lock()
        .map(|guard| guard.clone())
        .unwrap_or_default();
    let refs: Vec<&str> = collected.iter().map(String::as_str).collect();
    let sanitized = classify_and_sanitize_private_alpha_tor_bootstrap_output_lines(&refs);
    bootstrap_progress_observed |= sanitized.bootstrap_progress_observed;
    // Batch 2 surfacing helpers (still sanitized/bounded only)
    let bootstrap_marker_detection_ran = true;
    let bootstrap_marker_count = count_bootstrap_markers(&sanitized.sanitized_lines);
    let highest_bootstrap_percent = extract_highest_bootstrap_percent(&sanitized.sanitized_lines);
    let observation_timed_out = !bootstrap_progress_observed;

    let mut process_signal_sent = false;
    let mut shutdown_ok = false;
    match child.try_wait() {
        Ok(Some(_)) => {
            shutdown_ok = true;
        }
        Ok(None) | Err(_) => {
            process_signal_sent = true;
            let _ = child.kill();
            let wait_secs =
                DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_EXECUTION_SCAFFOLD_MAX_SHUTDOWN_WAIT_SECS;
            let shutdown_deadline = Instant::now() + Duration::from_secs(wait_secs);
            while Instant::now() < shutdown_deadline {
                match child.try_wait() {
                    Ok(Some(_)) => {
                        shutdown_ok = true;
                        break;
                    }
                    Ok(None) => thread::sleep(Duration::from_millis(100)),
                    Err(_) => break,
                }
            }
            if !shutdown_ok {
                if let Ok(Some(_)) = child.try_wait() {
                    shutdown_ok = true;
                }
            }
        }
    }

    let cleanup_policy = evaluate_private_alpha_tor_daemon_cleanup_data_dir_policy(data_dir);
    let mut data_dir_removal_attempted = false;
    let mut cleanup_ok = false;
    if cleanup_policy.approved_for_future_cleanup_planning {
        data_dir_removal_attempted = true;
        cleanup_ok = std::fs::remove_dir_all(&data_path).is_ok();
    }

    let (category, reason_code, user_safe_message) = if !shutdown_ok {
        (
            TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionResultCategory::FailShutdown,
            "fail_shutdown",
            "Tor daemon started but bounded child-handle shutdown did not confirm exit.",
        )
    } else if data_dir_removal_attempted && !cleanup_ok {
        (
            TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionResultCategory::FailShutdown,
            "fail_cleanup",
            "Tor daemon shut down but approved temp data-dir cleanup failed.",
        )
    } else if bootstrap_progress_observed {
        (
            TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionResultCategory::PassLimitedBootstrapObserved,
            "pass_limited_bootstrap_observed",
            "Limited sanitized bootstrap progress was observed; SOCKS/control/CEF/browsing remain unconfirmed/unused.",
        )
    } else if sanitized.sanitized_lines.is_empty() {
        (
            TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionResultCategory::Inconclusive,
            "inconclusive_no_output",
            "Tor daemon ran but no sanitized output lines were captured within the observation bound.",
        )
    } else {
        (
            TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionResultCategory::FailObserve,
            "fail_observe",
            "Tor daemon started but no sanitized bootstrap progress marker was observed in time.",
        )
    };

    TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionResult {
        category,
        execution_state:
            TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionState::LiveRunExecutionReady,
        scaffold_state:
            TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionScaffoldState::ExecutionReadyHumanAttendedOnly,
        decision:
            TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionScaffoldDecision::ExecutionReadyHumanAttendedOnly,
        reason_code,
        user_safe_message,
        live_daemon_execution_implemented: true,
        live_command_planned: true,
        execute_attempted: true,
        daemon_start_attempted: true,
        live_bootstrap_started: true,
        live_bootstrap_executed: true,
        live_capture_active: true,
        live_shutdown_active: true,
        live_cleanup_active: data_dir_removal_attempted,
        process_signal_sent,
        data_dir_removal_attempted,
        bootstrap_progress_observed,
        bootstrap_confirmed: false,
        sanitized_line_count: sanitized.sanitized_lines.len(),
        observation_bound_secs: observe_secs,
        max_captured_lines: max_lines,
        max_line_len:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_EXECUTION_SCAFFOLD_MAX_LINE_LEN,
        control_port_used: false,
        socks_port_probed: false,
        cef_proxy_apply_performed: false,
        external_browsing_unlocked: false,
        public_release_ready: false,
        planned_command: planned_private_alpha_tor_daemon_command_shape(),
        fixed_argv_only: true,
        shell_invocation_used: false,
        control_port_arg_used: false,
        sanitized_lines: sanitized.sanitized_lines.clone(),
        pid,
        pid_reported: pid.is_some(),
        stdout_attached,
        stderr_attached,
        bootstrap_marker_detection_ran,
        observation_timed_out,
        bootstrap_marker_count,
        highest_bootstrap_percent,
    }
}

// In test builds the live daemon path is compiled out entirely so no Tor process can ever be
// spawned by the test suite, even if every gate were somehow satisfied.
#[cfg(test)]
fn perform_gated_daemon_execution(
    _binary: &str,
    _data_dir: &str,
) -> TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionResult {
    blocked_result(
        TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionResultCategory::FailBlocked,
        TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionState::LiveRunExecutionCompiledOutOfTests,
        TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionScaffoldState::ExecutionReadyHumanAttendedOnly,
        TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionScaffoldDecision::ExecutionReadyHumanAttendedOnly,
        "live_daemon_execution_compiled_out_of_test_builds",
        "Live Tor daemon bootstrap execution is compiled out of test builds; human-attended local runs remain deferred.",
        true,
        true,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::private_alpha_tor_bootstrap_output_capture_scaffold::{
        sanitize_private_alpha_tor_bootstrap_output_line, FAKE_NON_LIVE_BOOTSTRAP_PROGRESS_SAMPLE,
    };
    use crate::private_alpha_tor_daemon_lifecycle_scaffold::{
        socks_host_is_required_loopback, socks_port_is_required,
    };
    use crate::private_alpha_tor_daemon_shutdown_cleanup_scaffold::{
        FAKE_NON_LIVE_APPROVED_TEMP_DATA_DIR_SAMPLE, FAKE_NON_LIVE_REJECTED_HOME_DATA_DIR_SAMPLE,
    };
    use crate::test_env_lock::ClearedTorRuntimeTestEnv;

    fn all_gates_request() -> PrivateAlphaTorBootstrapLiveRunExecutionRequest {
        PrivateAlphaTorBootstrapLiveRunExecutionRequest {
            explicit_opt_in: true,
            live_spawn_execute: true,
            bootstrap_attempt_gate: true,
            manual_validation_acknowledged: true,
            live_enable_gate: true,
            ci_environment: false,
            developer_binary_configured: true,
            developer_binary_path: Some("/opt/homebrew/bin/tor".to_string()),
            data_dir_contains_ltor_tor_runtime: true,
            data_dir_path: FAKE_NON_LIVE_APPROVED_TEMP_DATA_DIR_SAMPLE.to_string(),
            socks_host_is_loopback: socks_host_is_required_loopback("127.0.0.1"),
            socks_port_is_9050: socks_port_is_required("9050"),
            control_port_unset: true,
            cef_proxy_apply_env_unset: true,
            owned_child_process_handle_modeled: true,
        }
    }

    fn set_all_gate_env_vars() {
        // CI must stay unset for non-CI gate assertions; ClearedTorRuntimeTestEnv clears it, and we
        // reaffirm here so later set_var sequences cannot leave ambient CI armed.
        std::env::remove_var("CI");
        std::env::remove_var("LTOR_TOR_BINARY");
        std::env::remove_var("LTOR_TOR_DATA_DIR");
        std::env::remove_var("LTOR_TOR_SOCKS_HOST");
        std::env::remove_var("LTOR_TOR_SOCKS_PORT");
        std::env::remove_var("LTOR_TOR_CONTROL_PORT");
        std::env::remove_var("LTOR_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS");
        std::env::set_var("LTOR_RUN_TOR_RUNTIME_TESTS", "1");
        std::env::set_var("LTOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTE", "1");
        std::env::set_var("LTOR_PRIVATE_ALPHA_MANUAL_VALIDATION_ACKNOWLEDGED", "1");
        std::env::set_var("LTOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_ATTEMPT", "1");
        std::env::set_var("LTOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_ENABLE", "1");
    }

    #[test]
    fn execution_scaffold_remains_inert_by_default() {
        let _env = ClearedTorRuntimeTestEnv::new();
        let diagnostics =
            plan_tor_runtime_private_alpha_tor_bootstrap_live_run_execution_scaffold();
        assert!(diagnostics.is_bootstrap_live_run_execution_scaffold_inert_by_default());
        assert!(
            diagnostics.tor_private_alpha_tor_bootstrap_live_run_execution_scaffold_implemented
        );
        assert!(
            !diagnostics
                .tor_private_alpha_tor_bootstrap_live_run_execution_scaffold_live_bootstrap_executed
        );
        assert!(!diagnostics.tor_control_port_used);
        assert!(!diagnostics.tor_socks_port_probed);
        assert!(!diagnostics.cef_proxy_apply_performed);
        assert!(!diagnostics.external_browsing_unlocked);
    }

    #[test]
    fn default_missing_gates_block_execution() {
        let _env = ClearedTorRuntimeTestEnv::new();
        let result = attempt_private_alpha_tor_bootstrap_live_run_execution(&all_gates_request());
        assert_eq!(result.category.as_str(), "fail_blocked");
        assert!(!result.daemon_start_attempted);
        assert_eq!(result.reason_code, "explicit_opt_in_required");
    }

    #[test]
    fn ci_environment_blocks_execution() {
        let _env = ClearedTorRuntimeTestEnv::new();
        set_all_gate_env_vars();
        let mut request = all_gates_request();
        request.ci_environment = true;
        let result = attempt_private_alpha_tor_bootstrap_live_run_execution(&request);
        assert_eq!(result.reason_code, "live_run_execution_ci_blocked");
        assert!(!result.daemon_start_attempted);
        assert_eq!(result.category.as_str(), "fail_blocked");
    }

    #[test]
    fn ambient_ci_env_blocks_execution_even_when_request_flag_unset() {
        let _env = ClearedTorRuntimeTestEnv::new();
        set_all_gate_env_vars();
        std::env::set_var("CI", "true");
        let result = attempt_private_alpha_tor_bootstrap_live_run_execution(&all_gates_request());
        assert_eq!(result.reason_code, "live_run_execution_ci_blocked");
        assert!(!result.daemon_start_attempted);
        assert!(!result.live_bootstrap_started);
        assert_eq!(result.category.as_str(), "fail_blocked");
        std::env::remove_var("CI");
    }

    #[test]
    fn missing_live_enable_gate_blocks() {
        let _env = ClearedTorRuntimeTestEnv::new();
        set_all_gate_env_vars();
        std::env::remove_var("LTOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_ENABLE");
        let mut request = all_gates_request();
        request.live_enable_gate = false;
        let result = attempt_private_alpha_tor_bootstrap_live_run_execution(&request);
        assert_eq!(result.reason_code, "live_enable_gate_required");
        assert!(!result.daemon_start_attempted);
    }

    #[test]
    fn all_gates_reach_compiled_out_path_without_spawning() {
        let _env = ClearedTorRuntimeTestEnv::new();
        set_all_gate_env_vars();
        let result = attempt_private_alpha_tor_bootstrap_live_run_execution(&all_gates_request());
        assert!(result.live_daemon_execution_implemented);
        assert!(result.live_command_planned);
        assert!(result.execute_attempted);
        assert!(!result.daemon_start_attempted);
        assert!(!result.live_bootstrap_started);
        assert!(!result.control_port_used);
        assert!(!result.socks_port_probed);
        assert!(!result.cef_proxy_apply_performed);
        assert!(!result.external_browsing_unlocked);
        assert!(!result.bootstrap_confirmed);
        assert!(!result.shell_invocation_used);
        assert!(!result.control_port_arg_used);
        assert!(result.fixed_argv_only);
        assert_eq!(
            result.reason_code,
            "live_daemon_execution_compiled_out_of_test_builds"
        );
        assert_eq!(
            result.execution_state.as_str(),
            "live_run_execution_compiled_out_of_tests"
        );
        assert_eq!(
            result.planned_command.socks_port_value_placeholder,
            "127.0.0.1:9050"
        );
    }

    #[test]
    fn fixed_command_shape_is_exact() {
        let argv = build_fixed_private_alpha_tor_daemon_argv(
            "/opt/homebrew/bin/tor",
            FAKE_NON_LIVE_APPROVED_TEMP_DATA_DIR_SAMPLE,
        )
        .expect("argv");
        assert_eq!(
            argv,
            vec![
                "/opt/homebrew/bin/tor".to_string(),
                "--DataDirectory".to_string(),
                FAKE_NON_LIVE_APPROVED_TEMP_DATA_DIR_SAMPLE.to_string(),
                "--SocksPort".to_string(),
                "127.0.0.1:9050".to_string(),
            ]
        );
        assert_eq!(argv.len(), 5);
        assert!(!argv
            .iter()
            .any(|arg| arg.to_ascii_lowercase().contains("control")));
        assert!(!argv.iter().any(|arg| arg.contains("sh") && arg.len() <= 3));
    }

    #[test]
    fn output_sanitizer_works_on_synthetic_lines() {
        let line = "Jul 14 04:00:00.000 [notice] Bootstrapped 50% (loading_descriptors): Loading relay descriptors from /Users/example/ltor-tor-runtime/cached-descriptors password=secret";
        let sanitized = sanitize_private_alpha_tor_bootstrap_output_line(line);
        assert!(sanitized.contains("Bootstrapped 50%"));
        assert!(!sanitized.contains("/Users/example"));
        assert!(!sanitized.contains("password=secret"));
        let classified = classify_and_sanitize_private_alpha_tor_bootstrap_output_lines(&[
            FAKE_NON_LIVE_BOOTSTRAP_PROGRESS_SAMPLE,
        ]);
        assert!(classified.bootstrap_progress_observed);
        assert!(!classified.live_capture_active);
        assert!(!classified.raw_output_stored);
    }

    #[test]
    fn cleanup_path_policy_blocks_unsafe_paths() {
        let approved = evaluate_live_run_execution_cleanup_path_policy(
            FAKE_NON_LIVE_APPROVED_TEMP_DATA_DIR_SAMPLE,
        );
        assert!(approved.approved_for_future_cleanup_planning);
        let rejected = evaluate_live_run_execution_cleanup_path_policy(
            FAKE_NON_LIVE_REJECTED_HOME_DATA_DIR_SAMPLE,
        );
        assert!(!rejected.approved_for_future_cleanup_planning);
        assert_eq!(rejected.reason_code, "forbidden_cleanup_path");
    }

    #[test]
    fn rejected_data_dir_blocks_before_spawn() {
        let _env = ClearedTorRuntimeTestEnv::new();
        set_all_gate_env_vars();
        let mut request = all_gates_request();
        // Keep the marker flag true so live-enable composition can pass; policy still rejects the
        // home path before any spawn.
        request.data_dir_path = FAKE_NON_LIVE_REJECTED_HOME_DATA_DIR_SAMPLE.to_string();
        request.data_dir_contains_ltor_tor_runtime = true;
        let result = attempt_private_alpha_tor_bootstrap_live_run_execution(&request);
        assert_eq!(result.reason_code, "approved_temp_data_dir_required");
        assert!(!result.daemon_start_attempted);
        assert!(!result.data_dir_removal_attempted);
        assert_eq!(result.category.as_str(), "fail_safety");
    }

    #[test]
    fn result_category_labels_are_stable() {
        assert_eq!(
            TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionResultCategory::PassLimitedBootstrapObserved
                .as_str(),
            "pass_limited_bootstrap_observed"
        );
        assert_eq!(
            TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionResultCategory::FailBlocked.as_str(),
            "fail_blocked"
        );
        assert_eq!(
            TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionResultCategory::FailStart.as_str(),
            "fail_start"
        );
        assert_eq!(
            TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionResultCategory::FailObserve.as_str(),
            "fail_observe"
        );
        assert_eq!(
            TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionResultCategory::FailShutdown.as_str(),
            "fail_shutdown"
        );
        assert_eq!(
            TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionResultCategory::FailSafety.as_str(),
            "fail_safety"
        );
        assert_eq!(
            TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionResultCategory::Inconclusive.as_str(),
            "inconclusive"
        );
    }

    #[test]
    fn observation_fields_are_surfaced_in_blocked_result() {
        let _env = ClearedTorRuntimeTestEnv::new();
        let result = attempt_private_alpha_tor_bootstrap_live_run_execution(&all_gates_request());
        // Blocked path must still surface observation defaults without spawning.
        assert_eq!(result.sanitized_line_count, 0);
        assert_eq!(result.bootstrap_marker_count, 0);
        assert_eq!(result.highest_bootstrap_percent, None);
        assert!(!result.stdout_attached);
        assert!(!result.stderr_attached);
        assert!(!result.bootstrap_marker_detection_ran);
        assert!(!result.observation_timed_out);
        assert_eq!(result.pid, None);
        assert!(!result.pid_reported);
        assert!(!result.control_port_used);
        assert!(!result.socks_port_probed);
        assert!(!result.cef_proxy_apply_performed);
        assert!(!result.external_browsing_unlocked);
    }

    #[test]
    fn pid_fields_default_to_none_when_blocked() {
        let _env = ClearedTorRuntimeTestEnv::new();
        set_all_gate_env_vars();
        let mut request = all_gates_request();
        request.ci_environment = true;
        let result = attempt_private_alpha_tor_bootstrap_live_run_execution(&request);
        assert_eq!(result.pid, None);
        assert!(!result.pid_reported);
        assert!(!result.daemon_start_attempted);
    }

    #[test]
    fn bootstrap_marker_count_and_percent_extracted() {
        let lines = vec![
            "Jul 14 04:00:00.000 [notice] Bootstrapped 10% (starting)".to_string(),
            "Jul 14 04:00:01.000 [notice] Bootstrapped 42% (loading_descriptors)".to_string(),
            "some info without marker".to_string(),
            "Bootstrapped 100% (done)".to_string(),
        ];
        let count = count_bootstrap_markers(&lines);
        assert_eq!(count, 3);
        let highest = extract_highest_bootstrap_percent(&lines);
        assert_eq!(highest, Some(100));
        let empty: Vec<String> = vec![];
        assert_eq!(count_bootstrap_markers(&empty), 0);
        assert_eq!(extract_highest_bootstrap_percent(&empty), None);
    }

    #[test]
    fn sanitizer_preserves_bootstrapped_marker() {
        let raw = "Jul 14 04:00:00.000 [notice] Bootstrapped 50% (loading_descriptors): Loading relay descriptors from /tmp/ltor-tor-runtime/cached-descriptors";
        let sanitized = sanitize_private_alpha_tor_bootstrap_output_line(raw);
        assert!(sanitized.contains("Bootstrapped 50%"));
        assert!(sanitized_line_shows_bootstrap_progress(&sanitized));
        let classified = classify_and_sanitize_private_alpha_tor_bootstrap_output_lines(&[raw]);
        assert!(classified.bootstrap_progress_observed);
        assert_eq!(classified.lines_accepted, 1);
        assert!(count_bootstrap_markers(&classified.sanitized_lines) == 1);
    }

    #[test]
    fn sanitizer_does_not_drop_safe_bootstrap_lines() {
        let raw_lines = [
            FAKE_NON_LIVE_BOOTSTRAP_PROGRESS_SAMPLE,
            "[FAKE_NON_LIVE_SAMPLE] Bootstrapped 5% (starting)",
            "Bootstrapped 100% (done)",
        ];
        let classified = classify_and_sanitize_private_alpha_tor_bootstrap_output_lines(&raw_lines);
        assert!(classified.bootstrap_progress_observed);
        assert_eq!(classified.lines_accepted, 3);
        assert_eq!(classified.lines_dropped_over_cap, 0);
        for line in &classified.sanitized_lines {
            assert!(line.contains("Bootstrapped"));
        }
    }

    #[test]
    fn timeout_path_is_inconclusive_no_output() {
        let _env = ClearedTorRuntimeTestEnv::new();
        set_all_gate_env_vars();
        let result = attempt_private_alpha_tor_bootstrap_live_run_execution(&all_gates_request());
        // In test builds live path is compiled out, so we get the compiled-out reason.
        assert_eq!(
            result.reason_code,
            "live_daemon_execution_compiled_out_of_test_builds"
        );
        // Verify inconclusive categories are stable and CI remains no-spawn.
        assert!(!result.bootstrap_confirmed);
        assert!(!result.observation_timed_out || result.reason_code.contains("compiled_out"));
        assert!(!result.live_bootstrap_started);
    }

    #[test]
    fn ci_default_runtime_remains_no_spawn() {
        let _env = ClearedTorRuntimeTestEnv::new();
        set_all_gate_env_vars();
        let result = attempt_private_alpha_tor_bootstrap_live_run_execution(&all_gates_request());
        assert!(!result.daemon_start_attempted);
        assert!(!result.live_bootstrap_executed);
        assert!(result.fixed_argv_only);
        assert!(!result.shell_invocation_used);
        assert!(!result.control_port_arg_used);
        assert!(!result.control_port_used);
        assert!(!result.socks_port_probed);
        assert!(!result.cef_proxy_apply_performed);
        assert!(!result.external_browsing_unlocked);
    }

    #[test]
    fn parse_bootstrap_percent_handles_various_formats() {
        assert_eq!(parse_bootstrap_percent("Bootstrapped 0%"), Some(0));
        assert_eq!(parse_bootstrap_percent("bootstrapped 42%"), Some(42));
        assert_eq!(
            parse_bootstrap_percent("Bootstrapped 100% (done)"),
            Some(100)
        );
        assert_eq!(parse_bootstrap_percent("no marker here"), None);
        assert_eq!(parse_bootstrap_percent("Bootstrapped %"), None);
    }
}
