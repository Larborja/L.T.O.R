//! Tor runtime private-alpha launch plan review (diagnostics/check-only).
//!
//! Review checkpoint before any live local Tor launch work. Verifies that existing Tor
//! launch gates, diagnostics, and safety boundaries are consistent. Does **not** execute
//! Tor, spawn a process, connect, observe a live process, query the control port, probe
//! SOCKS, apply CEF proxy settings, or unlock external browsing.

use ltor_core::{
    DEFAULT_CEF_PROXY_APPLY_BLOCKED_UNTIL_TOR_READY, DEFAULT_CEF_PROXY_APPLY_PERFORMED,
    DEFAULT_CLEARNET_FALLBACK_ALLOWED, DEFAULT_EXTERNAL_NAVIGATION_BLOCKED_UNTIL_TOR_READY,
    DEFAULT_PROXY_BYPASS_ALLOWED, DEFAULT_TOR_BINARY_BUNDLED, DEFAULT_TOR_BINARY_EXECUTED,
    DEFAULT_TOR_CONNECT_ATTEMPTED, DEFAULT_TOR_CONTROL_PORT_QUERIED, DEFAULT_TOR_CONTROL_PORT_USED,
    DEFAULT_TOR_DNS_LEAK_TEST_PERFORMED, DEFAULT_TOR_LAUNCH_NETWORK_VALIDATION_PERFORMED,
    DEFAULT_TOR_LAUNCH_UNLOCKS_EXTERNAL_BROWSING,
    DEFAULT_TOR_MANUAL_LAUNCH_DNS_LEAK_WARNING_PRESENT,
    DEFAULT_TOR_PRIVATE_ALPHA_LAUNCH_PLAN_REVIEW_CHECK_COMMAND,
    DEFAULT_TOR_PRIVATE_ALPHA_LAUNCH_PLAN_REVIEW_DECISION,
    DEFAULT_TOR_PRIVATE_ALPHA_LAUNCH_PLAN_REVIEW_DIAGNOSTICS_ONLY,
    DEFAULT_TOR_PRIVATE_ALPHA_LAUNCH_PLAN_REVIEW_ENABLED,
    DEFAULT_TOR_PRIVATE_ALPHA_LAUNCH_PLAN_REVIEW_ENABLED_BY_DEFAULT,
    DEFAULT_TOR_PRIVATE_ALPHA_LAUNCH_PLAN_REVIEW_STATE,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_EXECUTION_PERFORMED,
    DEFAULT_TOR_PRIVATE_ALPHA_NEXT_STEP_RECOMMENDATION,
    DEFAULT_TOR_PRIVATE_ALPHA_READY_FOR_LIVE_EXECUTION_BY_DEFAULT, DEFAULT_TOR_PROCESS_ID_ASSIGNED,
    DEFAULT_TOR_PROCESS_OUTPUT_PARSED, DEFAULT_TOR_PROCESS_SPAWNED,
    DEFAULT_TOR_READINESS_DERIVED_FROM_LIVE_PROCESS, DEFAULT_TOR_SOCKS_PORT_PROBED,
};

use crate::{
    plan_tor_opt_in_launch_command, plan_tor_opt_in_local_launch,
    plan_tor_runtime_local_binary_detection, plan_tor_runtime_manual_launch_dry_run_report,
    plan_tor_runtime_manual_launch_opt_in_wire_up, plan_tor_runtime_manual_validation,
    plan_tor_runtime_opt_in_launch_execution_gate, plan_tor_runtime_opt_in_process_supervision,
    plan_tor_runtime_readiness_from_local_process, tor_runtime_tests_enabled,
};

/// Private-alpha launch plan review lifecycle state (review only; no execution).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorRuntimePrivateAlphaLaunchPlanReviewState {
    Disabled,
    GatesReviewed,
    ExplicitOptInRequired,
    PrerequisitesIncomplete,
    ManualValidationReviewRequired,
    ExecutionBlockedByDefault,
    Unknown,
}

impl TorRuntimePrivateAlphaLaunchPlanReviewState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Disabled => "disabled",
            Self::GatesReviewed => "gates_reviewed",
            Self::ExplicitOptInRequired => "explicit_opt_in_required",
            Self::PrerequisitesIncomplete => "prerequisites_incomplete",
            Self::ManualValidationReviewRequired => "manual_validation_review_required",
            Self::ExecutionBlockedByDefault => "execution_blocked_by_default",
            Self::Unknown => "unknown",
        }
    }
}

/// Private-alpha launch plan review decision for placeholder evaluation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorRuntimePrivateAlphaLaunchPlanReviewDecision {
    Deny,
    Block,
    ReviewOnly,
    RequireExplicitPrivateAlphaOptIn,
    AllowFutureManualLaunchOnlyAfterAllGates,
}

impl TorRuntimePrivateAlphaLaunchPlanReviewDecision {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Deny => "deny",
            Self::Block => "block",
            Self::ReviewOnly => "review_only",
            Self::RequireExplicitPrivateAlphaOptIn => "require_explicit_private_alpha_opt_in",
            Self::AllowFutureManualLaunchOnlyAfterAllGates => {
                "allow_future_manual_launch_only_after_all_gates"
            }
        }
    }
}

/// Private-alpha next-step recommendation labels (planning only).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorRuntimePrivateAlphaNextStepRecommendation {
    ContinueDryRunReview,
    ManualValidationReviewRequired,
    ReadyForPrivateAlphaLocalExecutionBranch,
    BlockedMissingGates,
    Unknown,
}

impl TorRuntimePrivateAlphaNextStepRecommendation {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::ContinueDryRunReview => "continue_dry_run_review",
            Self::ManualValidationReviewRequired => "manual_validation_review_required",
            Self::ReadyForPrivateAlphaLocalExecutionBranch => {
                "ready_for_private_alpha_local_execution_branch"
            }
            Self::BlockedMissingGates => "blocked_missing_gates",
            Self::Unknown => "unknown",
        }
    }
}

/// Result from placeholder private-alpha launch plan review evaluation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorRuntimePrivateAlphaLaunchPlanReviewPlaceholderResult {
    pub state: TorRuntimePrivateAlphaLaunchPlanReviewState,
    pub decision: TorRuntimePrivateAlphaLaunchPlanReviewDecision,
    pub next_step: TorRuntimePrivateAlphaNextStepRecommendation,
    pub reason_code: &'static str,
    pub user_safe_message: &'static str,
    pub placeholder_only: bool,
    pub all_gates_present: bool,
    pub live_execution_performed: bool,
    pub binary_executed: bool,
    pub process_spawned: bool,
    pub readiness_derived_from_live_process: bool,
    pub cef_proxy_apply_performed: bool,
    pub external_browsing_unlocked: bool,
    pub clearnet_fallback_allowed: bool,
    pub bypass_allowed: bool,
    pub network_validation_performed: bool,
}

/// CI-safe private-alpha launch plan review diagnostics (no execution, spawn, or network).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorRuntimePrivateAlphaLaunchPlanReviewDiagnostics {
    pub tor_private_alpha_launch_plan_review_enabled: bool,
    pub tor_private_alpha_launch_plan_review_diagnostics_only: bool,
    pub tor_private_alpha_launch_plan_review_enabled_by_default: bool,
    pub tor_private_alpha_launch_plan_review_state: &'static str,
    pub tor_private_alpha_launch_plan_review_decision: &'static str,
    pub tor_private_alpha_all_launch_gates_present: bool,
    pub tor_private_alpha_binary_detection_present: bool,
    pub tor_private_alpha_binary_detection_label_only: bool,
    pub tor_private_alpha_launch_command_planning_present: bool,
    pub tor_private_alpha_process_supervision_present: bool,
    pub tor_private_alpha_readiness_from_local_process_present: bool,
    pub tor_private_alpha_readiness_from_local_process_live: bool,
    pub tor_private_alpha_execution_gate_present: bool,
    pub tor_private_alpha_execution_gate_blocked: bool,
    pub tor_private_alpha_manual_launch_dry_run_present: bool,
    pub tor_private_alpha_manual_launch_opt_in_wire_up_present: bool,
    pub tor_private_alpha_manual_validation_plan_present: bool,
    pub tor_private_alpha_ready_for_live_execution_by_default: bool,
    pub tor_private_alpha_live_execution_performed: bool,
    pub tor_binary_executed: bool,
    pub tor_process_spawned: bool,
    pub tor_process_id_assigned: bool,
    pub tor_process_output_parsed: bool,
    pub tor_readiness_derived_from_live_process: bool,
    pub tor_control_port_used: bool,
    pub tor_control_port_queried: bool,
    pub tor_socks_port_probed: bool,
    pub network_validation_performed: bool,
    pub dns_leak_test_performed: bool,
    pub dns_leak_warning_present: bool,
    pub cef_proxy_apply_locked_until_tor_ready: bool,
    pub cef_proxy_apply_performed: bool,
    pub external_browsing_locked_until_tor_ready: bool,
    pub external_browsing_unlocked: bool,
    pub direct_clearnet_fallback_allowed: bool,
    pub proxy_bypass_allowed: bool,
    pub tor_private_alpha_next_step_recommendation: &'static str,
    pub tor_private_alpha_launch_plan_review_check_command: &'static str,
}

impl TorRuntimePrivateAlphaLaunchPlanReviewDiagnostics {
    pub fn scaffold_defaults() -> Self {
        plan_tor_runtime_private_alpha_launch_plan_review()
    }

    pub fn is_review_only_and_inert(&self) -> bool {
        self.tor_private_alpha_launch_plan_review_enabled
            && self.tor_private_alpha_launch_plan_review_diagnostics_only
            && !self.tor_private_alpha_launch_plan_review_enabled_by_default
            && self.tor_private_alpha_all_launch_gates_present
            && self.tor_private_alpha_binary_detection_present
            && self.tor_private_alpha_binary_detection_label_only
            && self.tor_private_alpha_launch_command_planning_present
            && self.tor_private_alpha_process_supervision_present
            && self.tor_private_alpha_readiness_from_local_process_present
            && !self.tor_private_alpha_readiness_from_local_process_live
            && self.tor_private_alpha_execution_gate_present
            && self.tor_private_alpha_execution_gate_blocked
            && self.tor_private_alpha_manual_launch_dry_run_present
            && self.tor_private_alpha_manual_launch_opt_in_wire_up_present
            && self.tor_private_alpha_manual_validation_plan_present
            && !self.tor_private_alpha_ready_for_live_execution_by_default
            && !self.tor_private_alpha_live_execution_performed
            && !self.tor_binary_executed
            && !self.tor_process_spawned
            && !self.tor_process_id_assigned
            && !self.tor_process_output_parsed
            && !self.tor_readiness_derived_from_live_process
            && !self.tor_control_port_used
            && !self.tor_control_port_queried
            && !self.tor_socks_port_probed
            && !self.network_validation_performed
            && !self.dns_leak_test_performed
            && self.dns_leak_warning_present
            && self.cef_proxy_apply_locked_until_tor_ready
            && !self.cef_proxy_apply_performed
            && self.external_browsing_locked_until_tor_ready
            && !self.external_browsing_unlocked
            && !self.direct_clearnet_fallback_allowed
            && !self.proxy_bypass_allowed
            && (self.tor_private_alpha_next_step_recommendation
                == TorRuntimePrivateAlphaNextStepRecommendation::ManualValidationReviewRequired
                    .as_str()
                || self.tor_private_alpha_next_step_recommendation
                    == TorRuntimePrivateAlphaNextStepRecommendation::ContinueDryRunReview.as_str()
                || self.tor_private_alpha_next_step_recommendation
                    == DEFAULT_TOR_PRIVATE_ALPHA_NEXT_STEP_RECOMMENDATION)
    }

    pub fn all_gates_reviewed_without_live_execution(&self) -> bool {
        self.tor_private_alpha_all_launch_gates_present
            && self.tor_private_alpha_manual_launch_dry_run_present
            && self.tor_private_alpha_manual_launch_opt_in_wire_up_present
            && !self.tor_private_alpha_live_execution_performed
    }
}

pub struct TorRuntimePrivateAlphaLaunchPlanReviewScaffold;

impl TorRuntimePrivateAlphaLaunchPlanReviewScaffold {
    pub fn evaluate_tor_private_alpha_launch_plan_review_placeholder(
    ) -> TorRuntimePrivateAlphaLaunchPlanReviewPlaceholderResult {
        review_result(
            TorRuntimePrivateAlphaLaunchPlanReviewState::GatesReviewed,
            TorRuntimePrivateAlphaLaunchPlanReviewDecision::ReviewOnly,
            TorRuntimePrivateAlphaNextStepRecommendation::ManualValidationReviewRequired,
            "tor_private_alpha_launch_plan_review_only",
            "Private-alpha launch plan review is diagnostics-only and disabled by default.",
        )
    }

    pub fn evaluate_tor_private_alpha_launch_gates_placeholder(
    ) -> TorRuntimePrivateAlphaLaunchPlanReviewPlaceholderResult {
        review_result(
            TorRuntimePrivateAlphaLaunchPlanReviewState::GatesReviewed,
            TorRuntimePrivateAlphaLaunchPlanReviewDecision::ReviewOnly,
            TorRuntimePrivateAlphaNextStepRecommendation::ContinueDryRunReview,
            "tor_private_alpha_launch_gates_reviewed",
            "All manual launch gates are present and reviewed as planning labels only.",
        )
    }

    pub fn evaluate_tor_private_alpha_live_execution_readiness_placeholder(
    ) -> TorRuntimePrivateAlphaLaunchPlanReviewPlaceholderResult {
        review_result(
            TorRuntimePrivateAlphaLaunchPlanReviewState::ExecutionBlockedByDefault,
            TorRuntimePrivateAlphaLaunchPlanReviewDecision::Deny,
            TorRuntimePrivateAlphaNextStepRecommendation::ManualValidationReviewRequired,
            "tor_private_alpha_live_execution_not_ready",
            "Live Tor execution is not performed by the launch plan review checkpoint.",
        )
    }

    pub fn evaluate_tor_private_alpha_proxy_unlock_placeholder(
    ) -> TorRuntimePrivateAlphaLaunchPlanReviewPlaceholderResult {
        review_result(
            TorRuntimePrivateAlphaLaunchPlanReviewState::ManualValidationReviewRequired,
            TorRuntimePrivateAlphaLaunchPlanReviewDecision::Deny,
            TorRuntimePrivateAlphaNextStepRecommendation::ManualValidationReviewRequired,
            "tor_private_alpha_proxy_unlock_denied",
            "CEF proxy apply remains locked until Tor readiness.",
        )
    }

    pub fn evaluate_tor_private_alpha_external_unlock_placeholder(
    ) -> TorRuntimePrivateAlphaLaunchPlanReviewPlaceholderResult {
        review_result(
            TorRuntimePrivateAlphaLaunchPlanReviewState::ManualValidationReviewRequired,
            TorRuntimePrivateAlphaLaunchPlanReviewDecision::Deny,
            TorRuntimePrivateAlphaNextStepRecommendation::ManualValidationReviewRequired,
            "tor_private_alpha_external_unlock_denied",
            "External browsing remains locked until Tor readiness.",
        )
    }

    pub fn evaluate_tor_private_alpha_next_step_placeholder(
    ) -> TorRuntimePrivateAlphaLaunchPlanReviewPlaceholderResult {
        review_result(
            TorRuntimePrivateAlphaLaunchPlanReviewState::ManualValidationReviewRequired,
            TorRuntimePrivateAlphaLaunchPlanReviewDecision::Block,
            TorRuntimePrivateAlphaNextStepRecommendation::ManualValidationReviewRequired,
            "tor_private_alpha_next_step_conservative",
            "Next step remains manual validation review; live execution branch not auto-recommended.",
        )
    }
}

fn review_result(
    state: TorRuntimePrivateAlphaLaunchPlanReviewState,
    decision: TorRuntimePrivateAlphaLaunchPlanReviewDecision,
    next_step: TorRuntimePrivateAlphaNextStepRecommendation,
    reason_code: &'static str,
    user_safe_message: &'static str,
) -> TorRuntimePrivateAlphaLaunchPlanReviewPlaceholderResult {
    TorRuntimePrivateAlphaLaunchPlanReviewPlaceholderResult {
        state,
        decision,
        next_step,
        reason_code,
        user_safe_message,
        placeholder_only: true,
        all_gates_present: true,
        live_execution_performed: false,
        binary_executed: false,
        process_spawned: false,
        readiness_derived_from_live_process: false,
        cef_proxy_apply_performed: false,
        external_browsing_unlocked: false,
        clearnet_fallback_allowed: false,
        bypass_allowed: false,
        network_validation_performed: false,
    }
}

fn derive_review_state(
    explicit_opt_in: bool,
    all_gates_present: bool,
    prerequisites_met: bool,
) -> TorRuntimePrivateAlphaLaunchPlanReviewState {
    if !all_gates_present {
        return TorRuntimePrivateAlphaLaunchPlanReviewState::PrerequisitesIncomplete;
    }
    if !explicit_opt_in {
        return TorRuntimePrivateAlphaLaunchPlanReviewState::ExplicitOptInRequired;
    }
    if !prerequisites_met {
        return TorRuntimePrivateAlphaLaunchPlanReviewState::PrerequisitesIncomplete;
    }
    TorRuntimePrivateAlphaLaunchPlanReviewState::ManualValidationReviewRequired
}

fn derive_next_step_recommendation(
    explicit_opt_in: bool,
    all_gates_present: bool,
    prerequisites_met: bool,
) -> TorRuntimePrivateAlphaNextStepRecommendation {
    if !all_gates_present {
        return TorRuntimePrivateAlphaNextStepRecommendation::BlockedMissingGates;
    }
    if !explicit_opt_in {
        return TorRuntimePrivateAlphaNextStepRecommendation::ContinueDryRunReview;
    }
    if !prerequisites_met {
        return TorRuntimePrivateAlphaNextStepRecommendation::ContinueDryRunReview;
    }
    // Conservative: even when gates and prerequisites are met, require manual validation review
    // before any future private-alpha local execution branch — never auto-recommend live execution.
    TorRuntimePrivateAlphaNextStepRecommendation::ManualValidationReviewRequired
}

/// Plans private-alpha launch plan review labels without executing or spawning Tor.
pub fn plan_tor_runtime_private_alpha_launch_plan_review(
) -> TorRuntimePrivateAlphaLaunchPlanReviewDiagnostics {
    let local_launch = plan_tor_opt_in_local_launch();
    let binary = plan_tor_runtime_local_binary_detection();
    let command = plan_tor_opt_in_launch_command();
    let supervision = plan_tor_runtime_opt_in_process_supervision();
    let readiness = plan_tor_runtime_readiness_from_local_process();
    let execution_gate = plan_tor_runtime_opt_in_launch_execution_gate();
    let dry_run = plan_tor_runtime_manual_launch_dry_run_report();
    let wire_up = plan_tor_runtime_manual_launch_opt_in_wire_up();
    let manual_plan = plan_tor_runtime_manual_validation();

    let binary_present = binary.tor_local_binary_detection_enabled;
    let command_present = command.tor_opt_in_launch_command_scaffold_enabled;
    let supervision_present = supervision.tor_opt_in_process_supervision_enabled;
    let readiness_present = readiness.tor_readiness_from_local_process_enabled;
    let execution_gate_present = execution_gate.tor_opt_in_launch_execution_gate_enabled;
    let dry_run_present = dry_run.tor_manual_launch_dry_run_report_enabled;
    let wire_up_present = wire_up.tor_manual_launch_opt_in_wire_up_enabled;
    let manual_plan_present = manual_plan.tor_manual_validation_plan_enabled;
    let local_launch_present = local_launch.tor_local_launch_scaffold_enabled;

    let all_gates_present = local_launch_present
        && binary_present
        && command_present
        && supervision_present
        && readiness_present
        && execution_gate_present
        && dry_run_present
        && wire_up_present
        && manual_plan_present;

    let binary_label_only =
        binary.tor_local_binary_detection_diagnostics_only && !binary.tor_binary_executed;
    let execution_gate_blocked = !execution_gate.tor_launch_execution_allowed_by_default;

    let binary_met =
        binary.tor_local_binary_detection_enabled && binary.tor_binary_path_label == "detected";
    let launch_met = command.tor_opt_in_launch_command_scaffold_enabled;
    let supervision_met = supervision.tor_opt_in_process_supervision_state == "supervision_planned";
    let prerequisites_met = binary_met && launch_met && supervision_met;
    let explicit_opt_in = tor_runtime_tests_enabled();

    let state = derive_review_state(explicit_opt_in, all_gates_present, prerequisites_met);
    let next_step =
        derive_next_step_recommendation(explicit_opt_in, all_gates_present, prerequisites_met);

    TorRuntimePrivateAlphaLaunchPlanReviewDiagnostics {
        tor_private_alpha_launch_plan_review_enabled:
            DEFAULT_TOR_PRIVATE_ALPHA_LAUNCH_PLAN_REVIEW_ENABLED,
        tor_private_alpha_launch_plan_review_diagnostics_only:
            DEFAULT_TOR_PRIVATE_ALPHA_LAUNCH_PLAN_REVIEW_DIAGNOSTICS_ONLY,
        tor_private_alpha_launch_plan_review_enabled_by_default:
            DEFAULT_TOR_PRIVATE_ALPHA_LAUNCH_PLAN_REVIEW_ENABLED_BY_DEFAULT,
        tor_private_alpha_launch_plan_review_state: if !explicit_opt_in && all_gates_present {
            DEFAULT_TOR_PRIVATE_ALPHA_LAUNCH_PLAN_REVIEW_STATE
        } else {
            state.as_str()
        },
        tor_private_alpha_launch_plan_review_decision:
            DEFAULT_TOR_PRIVATE_ALPHA_LAUNCH_PLAN_REVIEW_DECISION,
        tor_private_alpha_all_launch_gates_present: all_gates_present,
        tor_private_alpha_binary_detection_present: binary_present,
        tor_private_alpha_binary_detection_label_only: binary_label_only,
        tor_private_alpha_launch_command_planning_present: command_present,
        tor_private_alpha_process_supervision_present: supervision_present,
        tor_private_alpha_readiness_from_local_process_present: readiness_present,
        tor_private_alpha_readiness_from_local_process_live: readiness
            .tor_readiness_derived_from_live_process,
        tor_private_alpha_execution_gate_present: execution_gate_present,
        tor_private_alpha_execution_gate_blocked: execution_gate_blocked,
        tor_private_alpha_manual_launch_dry_run_present: dry_run_present,
        tor_private_alpha_manual_launch_opt_in_wire_up_present: wire_up_present,
        tor_private_alpha_manual_validation_plan_present: manual_plan_present,
        tor_private_alpha_ready_for_live_execution_by_default:
            DEFAULT_TOR_PRIVATE_ALPHA_READY_FOR_LIVE_EXECUTION_BY_DEFAULT,
        tor_private_alpha_live_execution_performed:
            DEFAULT_TOR_PRIVATE_ALPHA_LIVE_EXECUTION_PERFORMED,
        tor_binary_executed: DEFAULT_TOR_BINARY_EXECUTED,
        tor_process_spawned: DEFAULT_TOR_PROCESS_SPAWNED,
        tor_process_id_assigned: DEFAULT_TOR_PROCESS_ID_ASSIGNED,
        tor_process_output_parsed: DEFAULT_TOR_PROCESS_OUTPUT_PARSED,
        tor_readiness_derived_from_live_process: DEFAULT_TOR_READINESS_DERIVED_FROM_LIVE_PROCESS,
        tor_control_port_used: DEFAULT_TOR_CONTROL_PORT_USED,
        tor_control_port_queried: DEFAULT_TOR_CONTROL_PORT_QUERIED,
        tor_socks_port_probed: DEFAULT_TOR_SOCKS_PORT_PROBED,
        network_validation_performed: DEFAULT_TOR_LAUNCH_NETWORK_VALIDATION_PERFORMED,
        dns_leak_test_performed: DEFAULT_TOR_DNS_LEAK_TEST_PERFORMED,
        dns_leak_warning_present: DEFAULT_TOR_MANUAL_LAUNCH_DNS_LEAK_WARNING_PRESENT,
        cef_proxy_apply_locked_until_tor_ready: DEFAULT_CEF_PROXY_APPLY_BLOCKED_UNTIL_TOR_READY,
        cef_proxy_apply_performed: DEFAULT_CEF_PROXY_APPLY_PERFORMED,
        external_browsing_locked_until_tor_ready:
            DEFAULT_EXTERNAL_NAVIGATION_BLOCKED_UNTIL_TOR_READY,
        external_browsing_unlocked: DEFAULT_TOR_LAUNCH_UNLOCKS_EXTERNAL_BROWSING,
        direct_clearnet_fallback_allowed: DEFAULT_CLEARNET_FALLBACK_ALLOWED,
        proxy_bypass_allowed: DEFAULT_PROXY_BYPASS_ALLOWED,
        tor_private_alpha_next_step_recommendation: if !explicit_opt_in {
            DEFAULT_TOR_PRIVATE_ALPHA_NEXT_STEP_RECOMMENDATION
        } else {
            next_step.as_str()
        },
        tor_private_alpha_launch_plan_review_check_command:
            DEFAULT_TOR_PRIVATE_ALPHA_LAUNCH_PLAN_REVIEW_CHECK_COMMAND,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::runtime::BINARY_ENV_VAR;
    use crate::test_env_lock::env_test_lock;

    #[test]
    fn private_alpha_launch_plan_review_remains_inert_by_default() {
        let _lock = env_test_lock();
        let original_tests = std::env::var("LTOR_RUN_TOR_RUNTIME_TESTS").ok();
        let original_binary = std::env::var(BINARY_ENV_VAR).ok();
        std::env::remove_var("LTOR_RUN_TOR_RUNTIME_TESTS");
        std::env::remove_var(BINARY_ENV_VAR);

        let review = TorRuntimePrivateAlphaLaunchPlanReviewDiagnostics::scaffold_defaults();
        assert!(review.is_review_only_and_inert());
        assert!(review.all_gates_reviewed_without_live_execution());
        assert!(!review.tor_private_alpha_launch_plan_review_enabled_by_default);
        assert!(review.tor_private_alpha_launch_plan_review_diagnostics_only);
        assert!(review.tor_private_alpha_all_launch_gates_present);
        assert!(review.tor_private_alpha_binary_detection_present);
        assert!(review.tor_private_alpha_binary_detection_label_only);
        assert!(review.tor_private_alpha_launch_command_planning_present);
        assert!(review.tor_private_alpha_process_supervision_present);
        assert!(review.tor_private_alpha_readiness_from_local_process_present);
        assert!(!review.tor_private_alpha_readiness_from_local_process_live);
        assert!(review.tor_private_alpha_execution_gate_present);
        assert!(review.tor_private_alpha_execution_gate_blocked);
        assert!(review.tor_private_alpha_manual_launch_dry_run_present);
        assert!(review.tor_private_alpha_manual_launch_opt_in_wire_up_present);
        assert!(review.tor_private_alpha_manual_validation_plan_present);
        assert!(!review.tor_private_alpha_ready_for_live_execution_by_default);
        assert!(!review.tor_private_alpha_live_execution_performed);
        assert!(!review.tor_binary_executed);
        assert!(!review.tor_process_spawned);
        assert!(!review.tor_readiness_derived_from_live_process);
        assert!(!review.cef_proxy_apply_performed);
        assert!(review.cef_proxy_apply_locked_until_tor_ready);
        assert!(!review.external_browsing_unlocked);
        assert!(review.external_browsing_locked_until_tor_ready);
        assert!(review.dns_leak_warning_present);
        assert_eq!(
            review.tor_private_alpha_launch_plan_review_state,
            "gates_reviewed"
        );
        assert_eq!(
            review.tor_private_alpha_launch_plan_review_decision,
            "review_only"
        );
        assert_eq!(
            review.tor_private_alpha_next_step_recommendation,
            "manual_validation_review_required"
        );
        assert_eq!(
            review.tor_private_alpha_launch_plan_review_check_command,
            "tor-runtime-private-alpha-launch-plan-review-check"
        );
        assert!(!DEFAULT_TOR_BINARY_BUNDLED);
        assert!(!DEFAULT_TOR_CONNECT_ATTEMPTED);

        match original_tests {
            Some(value) => std::env::set_var("LTOR_RUN_TOR_RUNTIME_TESTS", value),
            None => std::env::remove_var("LTOR_RUN_TOR_RUNTIME_TESTS"),
        }
        match original_binary {
            Some(value) => std::env::set_var(BINARY_ENV_VAR, value),
            None => std::env::remove_var(BINARY_ENV_VAR),
        }
    }

    #[test]
    fn placeholder_evaluators_remain_review_only_without_execution() {
        let review =
            TorRuntimePrivateAlphaLaunchPlanReviewScaffold::evaluate_tor_private_alpha_launch_plan_review_placeholder(
            );
        assert!(review.all_gates_present);
        assert!(!review.live_execution_performed);
        assert_eq!(
            review.next_step,
            TorRuntimePrivateAlphaNextStepRecommendation::ManualValidationReviewRequired
        );

        let execution =
            TorRuntimePrivateAlphaLaunchPlanReviewScaffold::evaluate_tor_private_alpha_live_execution_readiness_placeholder(
            );
        assert!(!execution.live_execution_performed);
        assert_ne!(
            execution.next_step,
            TorRuntimePrivateAlphaNextStepRecommendation::ReadyForPrivateAlphaLocalExecutionBranch
        );

        let next_step =
            TorRuntimePrivateAlphaLaunchPlanReviewScaffold::evaluate_tor_private_alpha_next_step_placeholder(
            );
        assert_eq!(
            next_step.next_step,
            TorRuntimePrivateAlphaNextStepRecommendation::ManualValidationReviewRequired
        );
    }

    #[test]
    fn next_step_stays_conservative_when_opted_in_and_gates_met() {
        let _lock = env_test_lock();
        let original_binary = std::env::var(BINARY_ENV_VAR).ok();
        let temp =
            std::env::temp_dir().join(format!("ltor-plan-review-present-{}", std::process::id()));
        std::fs::write(&temp, b"").expect("temp file");
        std::env::set_var(BINARY_ENV_VAR, temp.to_string_lossy().as_ref());
        std::env::set_var("LTOR_RUN_TOR_RUNTIME_TESTS", "1");

        let review = plan_tor_runtime_private_alpha_launch_plan_review();

        std::env::remove_var("LTOR_RUN_TOR_RUNTIME_TESTS");
        match original_binary {
            Some(value) => std::env::set_var(BINARY_ENV_VAR, value),
            None => std::env::remove_var(BINARY_ENV_VAR),
        }
        let _ = std::fs::remove_file(temp);

        assert!(review.all_gates_reviewed_without_live_execution());
        assert_eq!(
            review.tor_private_alpha_next_step_recommendation,
            "manual_validation_review_required"
        );
        assert_ne!(
            review.tor_private_alpha_next_step_recommendation,
            "ready_for_private_alpha_local_execution_branch"
        );
        assert!(!review.tor_private_alpha_live_execution_performed);
    }
}
