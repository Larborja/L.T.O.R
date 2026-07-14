//! Private-alpha Tor bootstrap bounded sanitized output-capture scaffold.
//!
//! Plans future observation of Tor daemon stdout/stderr during a human-attended bootstrap
//! attempt. This module does **not** spawn Tor, attach to a live process stream, connect,
//! query the control port, probe SOCKS, apply CEF proxy settings, launch the CEF app, or
//! unlock browsing. Synthetic lines only are accepted for sanitizer/classification tests.

use ltor_core::{
    DEFAULT_CEF_PROXY_APPLY_PERFORMED, DEFAULT_CLEARNET_FALLBACK_ALLOWED,
    DEFAULT_PROXY_BYPASS_ALLOWED, DEFAULT_TOR_CONTROL_PORT_QUERIED, DEFAULT_TOR_CONTROL_PORT_USED,
    DEFAULT_TOR_LAUNCH_UNLOCKS_EXTERNAL_BROWSING,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_OUTPUT_CAPTURE_SCAFFOLD_AUTHORIZES_BROWSING,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_OUTPUT_CAPTURE_SCAFFOLD_AUTHORIZES_CEF_PROXY_APPLY,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_OUTPUT_CAPTURE_SCAFFOLD_AUTHORIZES_READINESS,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_OUTPUT_CAPTURE_SCAFFOLD_BOOTSTRAP_ATTEMPT_ENV_VAR,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_OUTPUT_CAPTURE_SCAFFOLD_CALLED_BY_DEFAULT,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_OUTPUT_CAPTURE_SCAFFOLD_CALLED_IN_CI,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_OUTPUT_CAPTURE_SCAFFOLD_CHECK_COMMAND,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_OUTPUT_CAPTURE_SCAFFOLD_DECISION,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_OUTPUT_CAPTURE_SCAFFOLD_DIAGNOSTICS_ONLY,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_OUTPUT_CAPTURE_SCAFFOLD_DOC,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_OUTPUT_CAPTURE_SCAFFOLD_ENABLED,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_OUTPUT_CAPTURE_SCAFFOLD_ENABLED_BY_DEFAULT,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_OUTPUT_CAPTURE_SCAFFOLD_FUTURE_BRANCH_RECOMMENDATION,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_OUTPUT_CAPTURE_SCAFFOLD_LIVE_CAPTURE_ACTIVE,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_OUTPUT_CAPTURE_SCAFFOLD_MAX_LINES,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_OUTPUT_CAPTURE_SCAFFOLD_MAX_LINE_LEN,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_OUTPUT_CAPTURE_SCAFFOLD_PUBLIC_RELEASE_READY,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_OUTPUT_CAPTURE_SCAFFOLD_REQUIRES_BOOTSTRAP_ATTEMPT_GATE,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_OUTPUT_CAPTURE_SCAFFOLD_REQUIRES_EXPLICIT_OPT_IN,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_OUTPUT_CAPTURE_SCAFFOLD_REQUIRES_LIVE_SPAWN_EXECUTE,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_OUTPUT_CAPTURE_SCAFFOLD_REQUIRES_MANUAL_VALIDATION,
    DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_OUTPUT_CAPTURE_SCAFFOLD_STATE,
    DEFAULT_TOR_SOCKS_PORT_PROBED,
};

use crate::tor_runtime_tests_enabled;

/// Static fake bootstrap progress line for docs/tests only — not live Tor output.
pub const FAKE_NON_LIVE_BOOTSTRAP_PROGRESS_SAMPLE: &str =
    "[FAKE_NON_LIVE_SAMPLE] Bootstrapped 42% (starting): Done (scaffold_only; not live output)";

/// Static fake informational line for docs/tests only — not live Tor output.
pub const FAKE_NON_LIVE_TOR_INFO_SAMPLE: &str =
    "[FAKE_NON_LIVE_SAMPLE] Opening Socks listener on 127.0.0.1:9050 (scaffold_only)";

/// Capture classification states for future Tor bootstrap observation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorRuntimePrivateAlphaTorBootstrapOutputCaptureState {
    CaptureNotConfigured,
    CaptureGatedBlocked,
    CapturePlanned,
    CaptureNotStarted,
    CaptureBounded,
    CaptureSanitized,
    BootstrapProgressNotObserved,
    BootstrapProgressObserved,
    CaptureTimeoutPlanned,
}

impl TorRuntimePrivateAlphaTorBootstrapOutputCaptureState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::CaptureNotConfigured => "capture_not_configured",
            Self::CaptureGatedBlocked => "capture_gated_blocked",
            Self::CapturePlanned => "capture_planned",
            Self::CaptureNotStarted => "capture_not_started",
            Self::CaptureBounded => "capture_bounded",
            Self::CaptureSanitized => "capture_sanitized",
            Self::BootstrapProgressNotObserved => "bootstrap_progress_not_observed",
            Self::BootstrapProgressObserved => "bootstrap_progress_observed",
            Self::CaptureTimeoutPlanned => "capture_timeout_planned",
        }
    }
}

/// High-level scaffold state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorRuntimePrivateAlphaTorBootstrapOutputCaptureScaffoldState {
    OutputCaptureScaffoldOnly,
    ExplicitOptInRequired,
    BootstrapAttemptGateRequired,
    ManualValidationRequired,
    LiveSpawnExecuteRequired,
    CapturePlannedLiveCaptureBlocked,
    NotReadyForBrowsing,
    InertInCi,
}

impl TorRuntimePrivateAlphaTorBootstrapOutputCaptureScaffoldState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::OutputCaptureScaffoldOnly => "output_capture_scaffold_only",
            Self::ExplicitOptInRequired => "explicit_opt_in_required",
            Self::BootstrapAttemptGateRequired => "bootstrap_attempt_gate_required",
            Self::ManualValidationRequired => "manual_validation_required",
            Self::LiveSpawnExecuteRequired => "live_spawn_execute_required",
            Self::CapturePlannedLiveCaptureBlocked => "capture_planned_live_capture_blocked",
            Self::NotReadyForBrowsing => "not_ready_for_browsing",
            Self::InertInCi => "inert_in_ci",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorRuntimePrivateAlphaTorBootstrapOutputCaptureScaffoldDecision {
    Deny,
    Block,
    OutputCaptureScaffoldOnly,
    ExplicitOptInRequired,
    CapturePlannedLiveCaptureBlocked,
    NotReadyForBrowsing,
}

impl TorRuntimePrivateAlphaTorBootstrapOutputCaptureScaffoldDecision {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Deny => "deny",
            Self::Block => "block",
            Self::OutputCaptureScaffoldOnly => "output_capture_scaffold_only",
            Self::ExplicitOptInRequired => "explicit_opt_in_required",
            Self::CapturePlannedLiveCaptureBlocked => "capture_planned_live_capture_blocked",
            Self::NotReadyForBrowsing => "not_ready_for_browsing",
        }
    }
}

/// Inputs used only to *plan* future output capture. Never attaches to a live process.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PrivateAlphaTorBootstrapOutputCapturePlanRequest {
    pub explicit_opt_in: bool,
    pub live_spawn_execute: bool,
    pub bootstrap_attempt_gate: bool,
    pub manual_validation_acknowledged: bool,
    pub control_port_unset: bool,
    pub cef_proxy_apply_env_unset: bool,
}

/// Result of evaluating a capture plan without reading live process output.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorRuntimePrivateAlphaTorBootstrapOutputCapturePlanResult {
    pub capture_state: TorRuntimePrivateAlphaTorBootstrapOutputCaptureState,
    pub scaffold_state: TorRuntimePrivateAlphaTorBootstrapOutputCaptureScaffoldState,
    pub decision: TorRuntimePrivateAlphaTorBootstrapOutputCaptureScaffoldDecision,
    pub reason_code: &'static str,
    pub user_safe_message: &'static str,
    pub capture_planned: bool,
    pub live_capture_active: bool,
    pub live_stream_attached: bool,
    pub raw_output_stored: bool,
    pub timeout_planned: bool,
    pub control_port_used: bool,
    pub socks_port_probed: bool,
    pub cef_proxy_apply_performed: bool,
    pub external_browsing_unlocked: bool,
    pub readiness_authorized: bool,
    pub public_release_ready: bool,
}

/// Bounded sanitize result for synthetic (or future) output lines only.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrivateAlphaTorBootstrapOutputCaptureSanitizeResult {
    pub capture_state: TorRuntimePrivateAlphaTorBootstrapOutputCaptureState,
    pub sanitized_lines: Vec<String>,
    pub lines_accepted: usize,
    pub lines_truncated: usize,
    pub lines_dropped_over_cap: usize,
    pub bootstrap_progress_observed: bool,
    pub timeout_planned_if_no_progress: bool,
    pub live_capture_active: bool,
    pub raw_output_stored: bool,
}

/// CI-safe diagnostics for the output-capture scaffold.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorRuntimePrivateAlphaTorBootstrapOutputCaptureScaffoldDiagnostics {
    pub tor_private_alpha_tor_bootstrap_output_capture_scaffold_enabled: bool,
    pub tor_private_alpha_tor_bootstrap_output_capture_scaffold_enabled_by_default: bool,
    pub tor_private_alpha_tor_bootstrap_output_capture_scaffold_diagnostics_only: bool,
    pub tor_private_alpha_tor_bootstrap_output_capture_scaffold_state: &'static str,
    pub tor_private_alpha_tor_bootstrap_output_capture_scaffold_decision: &'static str,
    pub tor_private_alpha_tor_bootstrap_output_capture_scaffold_capture_state: &'static str,
    pub tor_private_alpha_tor_bootstrap_output_capture_scaffold_requires_explicit_opt_in: bool,
    pub tor_private_alpha_tor_bootstrap_output_capture_scaffold_requires_bootstrap_attempt_gate:
        bool,
    pub tor_private_alpha_tor_bootstrap_output_capture_scaffold_requires_manual_validation: bool,
    pub tor_private_alpha_tor_bootstrap_output_capture_scaffold_requires_live_spawn_execute: bool,
    pub tor_private_alpha_tor_bootstrap_output_capture_scaffold_live_capture_active: bool,
    pub tor_private_alpha_tor_bootstrap_output_capture_scaffold_max_line_len: usize,
    pub tor_private_alpha_tor_bootstrap_output_capture_scaffold_max_lines: usize,
    pub tor_private_alpha_tor_bootstrap_output_capture_scaffold_called_by_default: bool,
    pub tor_private_alpha_tor_bootstrap_output_capture_scaffold_called_in_ci: bool,
    pub tor_private_alpha_tor_bootstrap_output_capture_scaffold_authorizes_cef_proxy_apply: bool,
    pub tor_private_alpha_tor_bootstrap_output_capture_scaffold_authorizes_browsing: bool,
    pub tor_private_alpha_tor_bootstrap_output_capture_scaffold_authorizes_readiness: bool,
    pub tor_private_alpha_tor_bootstrap_output_capture_scaffold_public_release_ready: bool,
    pub tor_private_alpha_tor_bootstrap_output_capture_scaffold_future_branch_recommendation:
        &'static str,
    pub tor_private_alpha_tor_bootstrap_output_capture_scaffold_bootstrap_attempt_env_var:
        &'static str,
    pub tor_private_alpha_tor_bootstrap_output_capture_scaffold_check_command: &'static str,
    pub tor_private_alpha_tor_bootstrap_output_capture_scaffold_doc: &'static str,
    pub tor_control_port_used: bool,
    pub tor_control_port_queried: bool,
    pub tor_socks_port_probed: bool,
    pub cef_proxy_apply_performed: bool,
    pub external_browsing_unlocked: bool,
    pub direct_clearnet_fallback_allowed: bool,
    pub proxy_bypass_allowed: bool,
}

impl TorRuntimePrivateAlphaTorBootstrapOutputCaptureScaffoldDiagnostics {
    pub fn scaffold_defaults() -> Self {
        plan_tor_runtime_private_alpha_tor_bootstrap_output_capture_scaffold()
    }

    pub fn is_output_capture_scaffold_inert_by_default(&self) -> bool {
        self.tor_private_alpha_tor_bootstrap_output_capture_scaffold_enabled
            && !self.tor_private_alpha_tor_bootstrap_output_capture_scaffold_enabled_by_default
            && self.tor_private_alpha_tor_bootstrap_output_capture_scaffold_diagnostics_only
            && self.tor_private_alpha_tor_bootstrap_output_capture_scaffold_requires_explicit_opt_in
            && self
                .tor_private_alpha_tor_bootstrap_output_capture_scaffold_requires_bootstrap_attempt_gate
            && self
                .tor_private_alpha_tor_bootstrap_output_capture_scaffold_requires_manual_validation
            && self
                .tor_private_alpha_tor_bootstrap_output_capture_scaffold_requires_live_spawn_execute
            && !self.tor_private_alpha_tor_bootstrap_output_capture_scaffold_live_capture_active
            && !self.tor_private_alpha_tor_bootstrap_output_capture_scaffold_called_by_default
            && !self.tor_private_alpha_tor_bootstrap_output_capture_scaffold_called_in_ci
            && !self
                .tor_private_alpha_tor_bootstrap_output_capture_scaffold_authorizes_cef_proxy_apply
            && !self.tor_private_alpha_tor_bootstrap_output_capture_scaffold_authorizes_browsing
            && !self.tor_private_alpha_tor_bootstrap_output_capture_scaffold_authorizes_readiness
            && !self.tor_private_alpha_tor_bootstrap_output_capture_scaffold_public_release_ready
            && !self.tor_control_port_used
            && !self.tor_control_port_queried
            && !self.tor_socks_port_probed
            && !self.cef_proxy_apply_performed
            && !self.external_browsing_unlocked
            && !self.direct_clearnet_fallback_allowed
            && !self.proxy_bypass_allowed
    }
}

fn blocked_plan_result(
    capture_state: TorRuntimePrivateAlphaTorBootstrapOutputCaptureState,
    scaffold_state: TorRuntimePrivateAlphaTorBootstrapOutputCaptureScaffoldState,
    decision: TorRuntimePrivateAlphaTorBootstrapOutputCaptureScaffoldDecision,
    reason_code: &'static str,
    user_safe_message: &'static str,
    capture_planned: bool,
) -> TorRuntimePrivateAlphaTorBootstrapOutputCapturePlanResult {
    TorRuntimePrivateAlphaTorBootstrapOutputCapturePlanResult {
        capture_state,
        scaffold_state,
        decision,
        reason_code,
        user_safe_message,
        capture_planned,
        live_capture_active: false,
        live_stream_attached: false,
        raw_output_stored: false,
        timeout_planned: capture_planned,
        control_port_used: false,
        socks_port_probed: false,
        cef_proxy_apply_performed: false,
        external_browsing_unlocked: false,
        readiness_authorized: false,
        public_release_ready: false,
    }
}

/// Evaluates whether output capture may be *planned*. Never activates live capture.
pub fn evaluate_private_alpha_tor_bootstrap_output_capture_plan(
    request: &PrivateAlphaTorBootstrapOutputCapturePlanRequest,
) -> TorRuntimePrivateAlphaTorBootstrapOutputCapturePlanResult {
    if !request.explicit_opt_in || !tor_runtime_tests_enabled() {
        return blocked_plan_result(
            TorRuntimePrivateAlphaTorBootstrapOutputCaptureState::CaptureGatedBlocked,
            TorRuntimePrivateAlphaTorBootstrapOutputCaptureScaffoldState::ExplicitOptInRequired,
            TorRuntimePrivateAlphaTorBootstrapOutputCaptureScaffoldDecision::ExplicitOptInRequired,
            "explicit_opt_in_required",
            "Output capture planning requires LTOR_RUN_TOR_RUNTIME_TESTS=1 and explicit opt-in.",
            false,
        );
    }
    if !request.live_spawn_execute {
        return blocked_plan_result(
            TorRuntimePrivateAlphaTorBootstrapOutputCaptureState::CaptureGatedBlocked,
            TorRuntimePrivateAlphaTorBootstrapOutputCaptureScaffoldState::LiveSpawnExecuteRequired,
            TorRuntimePrivateAlphaTorBootstrapOutputCaptureScaffoldDecision::Block,
            "live_spawn_execute_required",
            "Output capture planning requires LTOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTE=1.",
            false,
        );
    }
    if !request.bootstrap_attempt_gate {
        return blocked_plan_result(
            TorRuntimePrivateAlphaTorBootstrapOutputCaptureState::CaptureGatedBlocked,
            TorRuntimePrivateAlphaTorBootstrapOutputCaptureScaffoldState::BootstrapAttemptGateRequired,
            TorRuntimePrivateAlphaTorBootstrapOutputCaptureScaffoldDecision::Block,
            "bootstrap_attempt_gate_required",
            "Output capture planning requires LTOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_ATTEMPT=1.",
            false,
        );
    }
    if !request.manual_validation_acknowledged {
        return blocked_plan_result(
            TorRuntimePrivateAlphaTorBootstrapOutputCaptureState::CaptureGatedBlocked,
            TorRuntimePrivateAlphaTorBootstrapOutputCaptureScaffoldState::ManualValidationRequired,
            TorRuntimePrivateAlphaTorBootstrapOutputCaptureScaffoldDecision::Block,
            "manual_validation_required",
            "Manual validation acknowledgement is required before output capture planning.",
            false,
        );
    }
    if !request.control_port_unset {
        return blocked_plan_result(
            TorRuntimePrivateAlphaTorBootstrapOutputCaptureState::CaptureGatedBlocked,
            TorRuntimePrivateAlphaTorBootstrapOutputCaptureScaffoldState::OutputCaptureScaffoldOnly,
            TorRuntimePrivateAlphaTorBootstrapOutputCaptureScaffoldDecision::Deny,
            "control_port_must_remain_unset",
            "LTOR_TOR_CONTROL_PORT must remain unset for the default output-capture scaffold.",
            false,
        );
    }
    if !request.cef_proxy_apply_env_unset {
        return blocked_plan_result(
            TorRuntimePrivateAlphaTorBootstrapOutputCaptureState::CaptureGatedBlocked,
            TorRuntimePrivateAlphaTorBootstrapOutputCaptureScaffoldState::NotReadyForBrowsing,
            TorRuntimePrivateAlphaTorBootstrapOutputCaptureScaffoldDecision::NotReadyForBrowsing,
            "cef_proxy_apply_env_must_remain_unset",
            "CEF proxy apply readiness must remain unset during Tor-only output capture planning.",
            false,
        );
    }

    // All gates satisfied for *planning* only. Live capture remains blocked on this scaffold.
    blocked_plan_result(
        TorRuntimePrivateAlphaTorBootstrapOutputCaptureState::CapturePlanned,
        TorRuntimePrivateAlphaTorBootstrapOutputCaptureScaffoldState::CapturePlannedLiveCaptureBlocked,
        TorRuntimePrivateAlphaTorBootstrapOutputCaptureScaffoldDecision::CapturePlannedLiveCaptureBlocked,
        "capture_planned_live_capture_blocked",
        "Output capture bounds and sanitizer are planned; live process capture remains blocked.",
        true,
    )
}

fn looks_like_absolute_path_segment(segment: &str) -> bool {
    if !segment.starts_with('/') || segment.len() < 2 {
        return false;
    }
    // Avoid treating Tor status tags like "/notice" alone as paths when short.
    segment.chars().filter(|c| *c == '/').count() >= 2
}

fn redact_secret_patterns(line: &str) -> String {
    let mut out = line.to_string();
    for needle in [
        "password=",
        "Password=",
        "HashedControlPassword",
        "CookieAuthentication",
        "Authorization:",
        "token=",
        "TOKEN=",
        "secret=",
        "SECRET=",
    ] {
        if let Some(idx) = out.find(needle) {
            let end = out[idx..]
                .find(|c: char| c.is_whitespace())
                .map(|rel| idx + rel)
                .unwrap_or(out.len());
            out.replace_range(idx..end, "<redacted_secret>");
        }
    }
    out
}

fn redact_path_like_tokens(line: &str) -> String {
    let mut parts = Vec::new();
    for token in line.split_whitespace() {
        if looks_like_absolute_path_segment(token) {
            let basename = token
                .rsplit('/')
                .find(|part| !part.is_empty())
                .unwrap_or("path");
            parts.push(format!("<redacted_path:{}>", basename));
        } else {
            parts.push(token.to_string());
        }
    }
    parts.join(" ")
}

/// Sanitizes a single synthetic (or future) output line: bound length, redact secrets/paths.
pub fn sanitize_private_alpha_tor_bootstrap_output_line(line: &str) -> String {
    let max_len = DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_OUTPUT_CAPTURE_SCAFFOLD_MAX_LINE_LEN;
    let without_secrets = redact_secret_patterns(line.trim());
    let redacted = redact_path_like_tokens(&without_secrets);
    if redacted.chars().count() <= max_len {
        redacted
    } else {
        let truncated: String = redacted.chars().take(max_len.saturating_sub(3)).collect();
        format!("{}...", truncated)
    }
}

/// Returns true when a sanitized line looks like Tor bootstrap progress.
pub fn sanitized_line_shows_bootstrap_progress(line: &str) -> bool {
    let lower = line.to_ascii_lowercase();
    lower.contains("bootstrapped") && line.contains('%')
}

/// Classifies and sanitizes synthetic lines only. Does not attach to a live process.
pub fn classify_and_sanitize_private_alpha_tor_bootstrap_output_lines(
    raw_lines: &[&str],
) -> PrivateAlphaTorBootstrapOutputCaptureSanitizeResult {
    let max_lines = DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_OUTPUT_CAPTURE_SCAFFOLD_MAX_LINES;
    let mut sanitized_lines = Vec::new();
    let mut lines_truncated = 0usize;
    let mut lines_dropped_over_cap = 0usize;
    let mut bootstrap_progress_observed = false;

    for (idx, raw) in raw_lines.iter().enumerate() {
        if idx >= max_lines {
            lines_dropped_over_cap = raw_lines.len().saturating_sub(max_lines);
            break;
        }
        let before_len = raw.trim().chars().count();
        let sanitized = sanitize_private_alpha_tor_bootstrap_output_line(raw);
        if sanitized.chars().count() < before_len
            || (before_len
                > DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_OUTPUT_CAPTURE_SCAFFOLD_MAX_LINE_LEN
                && sanitized.ends_with("..."))
        {
            lines_truncated += 1;
        }
        if sanitized_line_shows_bootstrap_progress(&sanitized) {
            bootstrap_progress_observed = true;
        }
        sanitized_lines.push(sanitized);
    }

    let capture_state = if bootstrap_progress_observed {
        TorRuntimePrivateAlphaTorBootstrapOutputCaptureState::BootstrapProgressObserved
    } else if sanitized_lines.is_empty() {
        TorRuntimePrivateAlphaTorBootstrapOutputCaptureState::CaptureTimeoutPlanned
    } else {
        TorRuntimePrivateAlphaTorBootstrapOutputCaptureState::BootstrapProgressNotObserved
    };

    PrivateAlphaTorBootstrapOutputCaptureSanitizeResult {
        capture_state,
        lines_accepted: sanitized_lines.len(),
        sanitized_lines,
        lines_truncated,
        lines_dropped_over_cap,
        bootstrap_progress_observed,
        timeout_planned_if_no_progress: !bootstrap_progress_observed,
        live_capture_active: false,
        raw_output_stored: false,
    }
}

/// Plans output-capture scaffold diagnostics. Never activates live capture.
pub fn plan_tor_runtime_private_alpha_tor_bootstrap_output_capture_scaffold(
) -> TorRuntimePrivateAlphaTorBootstrapOutputCaptureScaffoldDiagnostics {
    TorRuntimePrivateAlphaTorBootstrapOutputCaptureScaffoldDiagnostics {
        tor_private_alpha_tor_bootstrap_output_capture_scaffold_enabled:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_OUTPUT_CAPTURE_SCAFFOLD_ENABLED,
        tor_private_alpha_tor_bootstrap_output_capture_scaffold_enabled_by_default:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_OUTPUT_CAPTURE_SCAFFOLD_ENABLED_BY_DEFAULT,
        tor_private_alpha_tor_bootstrap_output_capture_scaffold_diagnostics_only:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_OUTPUT_CAPTURE_SCAFFOLD_DIAGNOSTICS_ONLY,
        tor_private_alpha_tor_bootstrap_output_capture_scaffold_state:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_OUTPUT_CAPTURE_SCAFFOLD_STATE,
        tor_private_alpha_tor_bootstrap_output_capture_scaffold_decision:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_OUTPUT_CAPTURE_SCAFFOLD_DECISION,
        tor_private_alpha_tor_bootstrap_output_capture_scaffold_capture_state:
            TorRuntimePrivateAlphaTorBootstrapOutputCaptureState::CaptureNotStarted.as_str(),
        tor_private_alpha_tor_bootstrap_output_capture_scaffold_requires_explicit_opt_in:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_OUTPUT_CAPTURE_SCAFFOLD_REQUIRES_EXPLICIT_OPT_IN,
        tor_private_alpha_tor_bootstrap_output_capture_scaffold_requires_bootstrap_attempt_gate:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_OUTPUT_CAPTURE_SCAFFOLD_REQUIRES_BOOTSTRAP_ATTEMPT_GATE,
        tor_private_alpha_tor_bootstrap_output_capture_scaffold_requires_manual_validation:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_OUTPUT_CAPTURE_SCAFFOLD_REQUIRES_MANUAL_VALIDATION,
        tor_private_alpha_tor_bootstrap_output_capture_scaffold_requires_live_spawn_execute:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_OUTPUT_CAPTURE_SCAFFOLD_REQUIRES_LIVE_SPAWN_EXECUTE,
        tor_private_alpha_tor_bootstrap_output_capture_scaffold_live_capture_active:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_OUTPUT_CAPTURE_SCAFFOLD_LIVE_CAPTURE_ACTIVE,
        tor_private_alpha_tor_bootstrap_output_capture_scaffold_max_line_len:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_OUTPUT_CAPTURE_SCAFFOLD_MAX_LINE_LEN,
        tor_private_alpha_tor_bootstrap_output_capture_scaffold_max_lines:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_OUTPUT_CAPTURE_SCAFFOLD_MAX_LINES,
        tor_private_alpha_tor_bootstrap_output_capture_scaffold_called_by_default:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_OUTPUT_CAPTURE_SCAFFOLD_CALLED_BY_DEFAULT,
        tor_private_alpha_tor_bootstrap_output_capture_scaffold_called_in_ci:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_OUTPUT_CAPTURE_SCAFFOLD_CALLED_IN_CI,
        tor_private_alpha_tor_bootstrap_output_capture_scaffold_authorizes_cef_proxy_apply:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_OUTPUT_CAPTURE_SCAFFOLD_AUTHORIZES_CEF_PROXY_APPLY,
        tor_private_alpha_tor_bootstrap_output_capture_scaffold_authorizes_browsing:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_OUTPUT_CAPTURE_SCAFFOLD_AUTHORIZES_BROWSING,
        tor_private_alpha_tor_bootstrap_output_capture_scaffold_authorizes_readiness:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_OUTPUT_CAPTURE_SCAFFOLD_AUTHORIZES_READINESS,
        tor_private_alpha_tor_bootstrap_output_capture_scaffold_public_release_ready:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_OUTPUT_CAPTURE_SCAFFOLD_PUBLIC_RELEASE_READY,
        tor_private_alpha_tor_bootstrap_output_capture_scaffold_future_branch_recommendation:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_OUTPUT_CAPTURE_SCAFFOLD_FUTURE_BRANCH_RECOMMENDATION,
        tor_private_alpha_tor_bootstrap_output_capture_scaffold_bootstrap_attempt_env_var:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_OUTPUT_CAPTURE_SCAFFOLD_BOOTSTRAP_ATTEMPT_ENV_VAR,
        tor_private_alpha_tor_bootstrap_output_capture_scaffold_check_command:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_OUTPUT_CAPTURE_SCAFFOLD_CHECK_COMMAND,
        tor_private_alpha_tor_bootstrap_output_capture_scaffold_doc:
            DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_OUTPUT_CAPTURE_SCAFFOLD_DOC,
        tor_control_port_used: DEFAULT_TOR_CONTROL_PORT_USED,
        tor_control_port_queried: DEFAULT_TOR_CONTROL_PORT_QUERIED,
        tor_socks_port_probed: DEFAULT_TOR_SOCKS_PORT_PROBED,
        cef_proxy_apply_performed: DEFAULT_CEF_PROXY_APPLY_PERFORMED,
        external_browsing_unlocked: DEFAULT_TOR_LAUNCH_UNLOCKS_EXTERNAL_BROWSING,
        direct_clearnet_fallback_allowed: DEFAULT_CLEARNET_FALLBACK_ALLOWED,
        proxy_bypass_allowed: DEFAULT_PROXY_BYPASS_ALLOWED,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_env_lock::ClearedTorRuntimeTestEnv;

    fn all_gates_request() -> PrivateAlphaTorBootstrapOutputCapturePlanRequest {
        PrivateAlphaTorBootstrapOutputCapturePlanRequest {
            explicit_opt_in: true,
            live_spawn_execute: true,
            bootstrap_attempt_gate: true,
            manual_validation_acknowledged: true,
            control_port_unset: true,
            cef_proxy_apply_env_unset: true,
        }
    }

    #[test]
    fn output_capture_scaffold_remains_inert_by_default() {
        let _env = ClearedTorRuntimeTestEnv::new();
        let diagnostics = plan_tor_runtime_private_alpha_tor_bootstrap_output_capture_scaffold();
        assert!(diagnostics.is_output_capture_scaffold_inert_by_default());
        assert!(
            !diagnostics
                .tor_private_alpha_tor_bootstrap_output_capture_scaffold_live_capture_active
        );
        assert!(!diagnostics.tor_control_port_used);
        assert!(!diagnostics.tor_socks_port_probed);
        assert!(!diagnostics.cef_proxy_apply_performed);
        assert!(!diagnostics.external_browsing_unlocked);
        assert_eq!(
            diagnostics.tor_private_alpha_tor_bootstrap_output_capture_scaffold_capture_state,
            "capture_not_started"
        );
        assert_eq!(
            diagnostics.tor_private_alpha_tor_bootstrap_output_capture_scaffold_check_command,
            "private-alpha-tor-bootstrap-output-capture-scaffold-check"
        );
    }

    #[test]
    fn missing_gates_block_capture_plan() {
        let _env = ClearedTorRuntimeTestEnv::new();
        let result = evaluate_private_alpha_tor_bootstrap_output_capture_plan(&all_gates_request());
        assert!(!result.capture_planned);
        assert!(!result.live_capture_active);
        assert_eq!(result.reason_code, "explicit_opt_in_required");
    }

    #[test]
    fn all_gates_plan_capture_but_do_not_activate_live_capture() {
        let _env = ClearedTorRuntimeTestEnv::new();
        std::env::set_var("LTOR_RUN_TOR_RUNTIME_TESTS", "1");
        let result = evaluate_private_alpha_tor_bootstrap_output_capture_plan(&all_gates_request());
        assert!(result.capture_planned);
        assert!(!result.live_capture_active);
        assert!(!result.live_stream_attached);
        assert!(!result.raw_output_stored);
        assert!(result.timeout_planned);
        assert_eq!(result.capture_state.as_str(), "capture_planned");
        assert_eq!(result.reason_code, "capture_planned_live_capture_blocked");
        assert!(!result.readiness_authorized);
        assert!(!result.external_browsing_unlocked);
        std::env::remove_var("LTOR_RUN_TOR_RUNTIME_TESTS");
    }

    #[test]
    fn control_port_set_is_denied_when_opt_in_present() {
        let _env = ClearedTorRuntimeTestEnv::new();
        std::env::set_var("LTOR_RUN_TOR_RUNTIME_TESTS", "1");
        let mut request = all_gates_request();
        request.control_port_unset = false;
        let result = evaluate_private_alpha_tor_bootstrap_output_capture_plan(&request);
        assert_eq!(result.reason_code, "control_port_must_remain_unset");
        assert!(!result.live_capture_active);
        assert!(!result.control_port_used);
        std::env::remove_var("LTOR_RUN_TOR_RUNTIME_TESTS");
    }

    #[test]
    fn sanitize_preserves_bootstrap_progress_and_redacts_paths() {
        let line = "Jul 14 04:00:00.000 [notice] Bootstrapped 50% (loading_descriptors): Loading relay descriptors from /Users/example/ltor-tor-runtime/cached-descriptors";
        let sanitized = sanitize_private_alpha_tor_bootstrap_output_line(line);
        assert!(sanitized_line_shows_bootstrap_progress(&sanitized));
        assert!(sanitized.contains("Bootstrapped 50%"));
        assert!(!sanitized.contains("/Users/example"));
        assert!(sanitized.contains("<redacted_path:"));
    }

    #[test]
    fn sanitize_redacts_secret_patterns() {
        let line = "debug password=super-secret-value Bootstrapped 10%";
        let sanitized = sanitize_private_alpha_tor_bootstrap_output_line(line);
        assert!(!sanitized.contains("super-secret-value"));
        assert!(sanitized.contains("<redacted_secret>"));
        assert!(sanitized_line_shows_bootstrap_progress(&sanitized));
    }

    #[test]
    fn classify_synthetic_lines_marks_progress_without_live_capture() {
        let result = classify_and_sanitize_private_alpha_tor_bootstrap_output_lines(&[
            FAKE_NON_LIVE_TOR_INFO_SAMPLE,
            FAKE_NON_LIVE_BOOTSTRAP_PROGRESS_SAMPLE,
        ]);
        assert!(result.bootstrap_progress_observed);
        assert!(!result.live_capture_active);
        assert!(!result.raw_output_stored);
        assert_eq!(result.capture_state.as_str(), "bootstrap_progress_observed");
        assert_eq!(result.lines_accepted, 2);
    }

    #[test]
    fn classify_synthetic_lines_without_progress_plans_timeout() {
        let result = classify_and_sanitize_private_alpha_tor_bootstrap_output_lines(&[
            FAKE_NON_LIVE_TOR_INFO_SAMPLE,
        ]);
        assert!(!result.bootstrap_progress_observed);
        assert!(result.timeout_planned_if_no_progress);
        assert_eq!(
            result.capture_state.as_str(),
            "bootstrap_progress_not_observed"
        );
    }

    #[test]
    fn classify_enforces_max_line_count() {
        let max = DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_OUTPUT_CAPTURE_SCAFFOLD_MAX_LINES;
        let lines: Vec<String> = (0..(max + 5))
            .map(|i| format!("[FAKE_NON_LIVE_SAMPLE] line {i}"))
            .collect();
        let refs: Vec<&str> = lines.iter().map(String::as_str).collect();
        let result = classify_and_sanitize_private_alpha_tor_bootstrap_output_lines(&refs);
        assert_eq!(result.lines_accepted, max);
        assert_eq!(result.lines_dropped_over_cap, 5);
        assert!(!result.live_capture_active);
    }

    #[test]
    fn capture_state_labels_are_stable() {
        assert_eq!(
            TorRuntimePrivateAlphaTorBootstrapOutputCaptureState::CaptureNotConfigured.as_str(),
            "capture_not_configured"
        );
        assert_eq!(
            TorRuntimePrivateAlphaTorBootstrapOutputCaptureState::CaptureGatedBlocked.as_str(),
            "capture_gated_blocked"
        );
        assert_eq!(
            TorRuntimePrivateAlphaTorBootstrapOutputCaptureState::CapturePlanned.as_str(),
            "capture_planned"
        );
        assert_eq!(
            TorRuntimePrivateAlphaTorBootstrapOutputCaptureState::CaptureNotStarted.as_str(),
            "capture_not_started"
        );
        assert_eq!(
            TorRuntimePrivateAlphaTorBootstrapOutputCaptureState::CaptureBounded.as_str(),
            "capture_bounded"
        );
        assert_eq!(
            TorRuntimePrivateAlphaTorBootstrapOutputCaptureState::CaptureSanitized.as_str(),
            "capture_sanitized"
        );
        assert_eq!(
            TorRuntimePrivateAlphaTorBootstrapOutputCaptureState::BootstrapProgressNotObserved
                .as_str(),
            "bootstrap_progress_not_observed"
        );
        assert_eq!(
            TorRuntimePrivateAlphaTorBootstrapOutputCaptureState::BootstrapProgressObserved
                .as_str(),
            "bootstrap_progress_observed"
        );
        assert_eq!(
            TorRuntimePrivateAlphaTorBootstrapOutputCaptureState::CaptureTimeoutPlanned.as_str(),
            "capture_timeout_planned"
        );
    }

    #[test]
    fn long_lines_are_truncated() {
        let long = format!(
            "Bootstrapped 1% {}",
            "x".repeat(
                DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_OUTPUT_CAPTURE_SCAFFOLD_MAX_LINE_LEN + 40
            )
        );
        let sanitized = sanitize_private_alpha_tor_bootstrap_output_line(&long);
        assert!(
            sanitized.chars().count()
                <= DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_OUTPUT_CAPTURE_SCAFFOLD_MAX_LINE_LEN
        );
        assert!(sanitized.ends_with("..."));
    }
}
