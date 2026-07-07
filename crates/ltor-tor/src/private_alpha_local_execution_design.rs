//! Tor runtime private-alpha local execution design (diagnostics/check-only).
//!
//! Documents the exact design for the first carefully gated local Tor execution branch.
//! Does **not** execute Tor, spawn a process, connect, observe a live process, parse
//! output, query the control port, probe SOCKS, apply CEF proxy settings, or unlock
//! external browsing.

use ltor_core::{
    DEFAULT_CEF_PROXY_APPLY_PERFORMED, DEFAULT_CLEARNET_FALLBACK_ALLOWED,
    DEFAULT_PROXY_BYPASS_ALLOWED, DEFAULT_TOR_BINARY_BUNDLED, DEFAULT_TOR_BINARY_EXECUTED,
    DEFAULT_TOR_CONNECT_ATTEMPTED, DEFAULT_TOR_CONTROL_PORT_QUERIED, DEFAULT_TOR_CONTROL_PORT_USED,
    DEFAULT_TOR_DNS_LEAK_TEST_PERFORMED, DEFAULT_TOR_LAUNCH_NETWORK_VALIDATION_PERFORMED,
    DEFAULT_TOR_LAUNCH_UNLOCKS_EXTERNAL_BROWSING,
    DEFAULT_TOR_MANUAL_LAUNCH_DNS_LEAK_WARNING_PRESENT,
    DEFAULT_TOR_PRIVATE_ALPHA_LIVE_EXECUTION_PERFORMED,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_EXECUTION_DESIGN_CHECK_COMMAND,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_EXECUTION_DESIGN_DECISION,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_EXECUTION_DESIGN_DIAGNOSTICS_ONLY,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_EXECUTION_DESIGN_ENABLED,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_EXECUTION_DESIGN_ENABLED_BY_DEFAULT,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_EXECUTION_DESIGN_ENV_GATES_DOCUMENTED,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_EXECUTION_DESIGN_FAILURE_MODES_DOCUMENTED,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_EXECUTION_DESIGN_NEXT_STEP_RECOMMENDATION,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_EXECUTION_DESIGN_PREREQUISITES_DOCUMENTED,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_EXECUTION_DESIGN_PROCESS_SUPERVISION_DOCUMENTED,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_EXECUTION_DESIGN_ROLLBACK_PLAN_DOCUMENTED,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_EXECUTION_DESIGN_SHUTDOWN_PLAN_DOCUMENTED,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_EXECUTION_DESIGN_STATE,
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_EXECUTION_DESIGN_VALIDATION_CHECKLIST_DOCUMENTED,
    DEFAULT_TOR_PROCESS_ID_ASSIGNED, DEFAULT_TOR_PROCESS_OUTPUT_PARSED,
    DEFAULT_TOR_PROCESS_SPAWNED, DEFAULT_TOR_READINESS_DERIVED_FROM_LIVE_PROCESS,
    DEFAULT_TOR_SOCKS_PORT_PROBED,
};

use crate::{plan_tor_runtime_private_alpha_launch_plan_review, tor_runtime_tests_enabled};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorRuntimePrivateAlphaLocalExecutionDesignState {
    Disabled,
    DesignDocumented,
    ExplicitOptInRequired,
    DesignIncomplete,
    ManualValidationReviewRequired,
    Unknown,
}

impl TorRuntimePrivateAlphaLocalExecutionDesignState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Disabled => "disabled",
            Self::DesignDocumented => "design_documented",
            Self::ExplicitOptInRequired => "explicit_opt_in_required",
            Self::DesignIncomplete => "design_incomplete",
            Self::ManualValidationReviewRequired => "manual_validation_review_required",
            Self::Unknown => "unknown",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorRuntimePrivateAlphaLocalExecutionDesignDecision {
    Deny,
    Block,
    DesignOnly,
    RequireExplicitPrivateAlphaOptIn,
    AllowFutureCarefullyGatedExecutionOnly,
}

impl TorRuntimePrivateAlphaLocalExecutionDesignDecision {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Deny => "deny",
            Self::Block => "block",
            Self::DesignOnly => "design_only",
            Self::RequireExplicitPrivateAlphaOptIn => "require_explicit_private_alpha_opt_in",
            Self::AllowFutureCarefullyGatedExecutionOnly => {
                "allow_future_carefully_gated_execution_only"
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorRuntimePrivateAlphaLocalExecutionDesignNextStep {
    ContinueDesignReview,
    ManualValidationReviewRequired,
    ReadyForCarefullyGatedLocalExecutionBranch,
    BlockedMissingDesignRequirements,
    Unknown,
}

impl TorRuntimePrivateAlphaLocalExecutionDesignNextStep {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::ContinueDesignReview => "continue_design_review",
            Self::ManualValidationReviewRequired => "manual_validation_review_required",
            Self::ReadyForCarefullyGatedLocalExecutionBranch => {
                "ready_for_carefully_gated_local_execution_branch"
            }
            Self::BlockedMissingDesignRequirements => "blocked_missing_design_requirements",
            Self::Unknown => "unknown",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorRuntimePrivateAlphaLocalExecutionDesignPlaceholderResult {
    pub state: TorRuntimePrivateAlphaLocalExecutionDesignState,
    pub decision: TorRuntimePrivateAlphaLocalExecutionDesignDecision,
    pub next_step: TorRuntimePrivateAlphaLocalExecutionDesignNextStep,
    pub reason_code: &'static str,
    pub user_safe_message: &'static str,
    pub placeholder_only: bool,
    pub design_documented: bool,
    pub live_execution_performed: bool,
    pub binary_executed: bool,
    pub process_spawned: bool,
    pub cef_proxy_apply_performed: bool,
    pub external_browsing_unlocked: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorRuntimePrivateAlphaLocalExecutionDesignDiagnostics {
    pub tor_private_alpha_local_execution_design_enabled: bool,
    pub tor_private_alpha_local_execution_design_diagnostics_only: bool,
    pub tor_private_alpha_local_execution_design_enabled_by_default: bool,
    pub tor_private_alpha_local_execution_design_state: &'static str,
    pub tor_private_alpha_local_execution_design_decision: &'static str,
    pub tor_private_alpha_local_execution_design_prerequisites_documented: bool,
    pub tor_private_alpha_local_execution_design_env_gates_documented: bool,
    pub tor_private_alpha_local_execution_design_process_supervision_documented: bool,
    pub tor_private_alpha_local_execution_design_shutdown_plan_documented: bool,
    pub tor_private_alpha_local_execution_design_failure_modes_documented: bool,
    pub tor_private_alpha_local_execution_design_rollback_plan_documented: bool,
    pub tor_private_alpha_local_execution_design_validation_checklist_documented: bool,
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
    pub cef_proxy_apply_performed: bool,
    pub external_browsing_unlocked: bool,
    pub direct_clearnet_fallback_allowed: bool,
    pub proxy_bypass_allowed: bool,
    pub dns_leak_warning_present: bool,
    pub next_step_recommendation: &'static str,
    pub tor_private_alpha_local_execution_design_check_command: &'static str,
}

impl TorRuntimePrivateAlphaLocalExecutionDesignDiagnostics {
    pub fn scaffold_defaults() -> Self {
        plan_tor_runtime_private_alpha_local_execution_design()
    }

    pub fn is_design_only_and_inert(&self) -> bool {
        self.tor_private_alpha_local_execution_design_enabled
            && self.tor_private_alpha_local_execution_design_diagnostics_only
            && !self.tor_private_alpha_local_execution_design_enabled_by_default
            && self.tor_private_alpha_local_execution_design_prerequisites_documented
            && self.tor_private_alpha_local_execution_design_env_gates_documented
            && self.tor_private_alpha_local_execution_design_process_supervision_documented
            && self.tor_private_alpha_local_execution_design_shutdown_plan_documented
            && self.tor_private_alpha_local_execution_design_failure_modes_documented
            && self.tor_private_alpha_local_execution_design_rollback_plan_documented
            && self.tor_private_alpha_local_execution_design_validation_checklist_documented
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
            && !self.cef_proxy_apply_performed
            && !self.external_browsing_unlocked
            && !self.direct_clearnet_fallback_allowed
            && !self.proxy_bypass_allowed
            && self.dns_leak_warning_present
            && (self.next_step_recommendation
                == TorRuntimePrivateAlphaLocalExecutionDesignNextStep::ManualValidationReviewRequired
                    .as_str()
                || self.next_step_recommendation
                    == TorRuntimePrivateAlphaLocalExecutionDesignNextStep::ContinueDesignReview
                        .as_str()
                || self.next_step_recommendation
                    == DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_EXECUTION_DESIGN_NEXT_STEP_RECOMMENDATION)
    }
}

pub struct TorRuntimePrivateAlphaLocalExecutionDesignScaffold;

impl TorRuntimePrivateAlphaLocalExecutionDesignScaffold {
    pub fn evaluate_tor_private_alpha_local_execution_design_placeholder(
    ) -> TorRuntimePrivateAlphaLocalExecutionDesignPlaceholderResult {
        design_result(
            TorRuntimePrivateAlphaLocalExecutionDesignState::DesignDocumented,
            TorRuntimePrivateAlphaLocalExecutionDesignDecision::DesignOnly,
            TorRuntimePrivateAlphaLocalExecutionDesignNextStep::ManualValidationReviewRequired,
            "tor_private_alpha_local_execution_design_only",
            "Private-alpha local execution design is docs/check-only and disabled by default.",
        )
    }

    pub fn evaluate_tor_private_alpha_local_execution_prerequisites_placeholder(
    ) -> TorRuntimePrivateAlphaLocalExecutionDesignPlaceholderResult {
        design_result(
            TorRuntimePrivateAlphaLocalExecutionDesignState::DesignDocumented,
            TorRuntimePrivateAlphaLocalExecutionDesignDecision::DesignOnly,
            TorRuntimePrivateAlphaLocalExecutionDesignNextStep::ContinueDesignReview,
            "tor_private_alpha_local_execution_prerequisites_documented",
            "Prerequisites and env gates are documented; live execution remains blocked.",
        )
    }

    pub fn evaluate_tor_private_alpha_local_execution_failure_modes_placeholder(
    ) -> TorRuntimePrivateAlphaLocalExecutionDesignPlaceholderResult {
        design_result(
            TorRuntimePrivateAlphaLocalExecutionDesignState::ManualValidationReviewRequired,
            TorRuntimePrivateAlphaLocalExecutionDesignDecision::Block,
            TorRuntimePrivateAlphaLocalExecutionDesignNextStep::ManualValidationReviewRequired,
            "tor_private_alpha_local_execution_failure_modes_documented",
            "Failure modes are documented; no live execution is performed.",
        )
    }

    pub fn evaluate_tor_private_alpha_local_execution_rollback_placeholder(
    ) -> TorRuntimePrivateAlphaLocalExecutionDesignPlaceholderResult {
        design_result(
            TorRuntimePrivateAlphaLocalExecutionDesignState::ManualValidationReviewRequired,
            TorRuntimePrivateAlphaLocalExecutionDesignDecision::Deny,
            TorRuntimePrivateAlphaLocalExecutionDesignNextStep::ManualValidationReviewRequired,
            "tor_private_alpha_local_execution_rollback_documented",
            "Rollback plan is documented; live execution remains blocked.",
        )
    }

    pub fn evaluate_tor_private_alpha_local_execution_next_step_placeholder(
    ) -> TorRuntimePrivateAlphaLocalExecutionDesignPlaceholderResult {
        design_result(
            TorRuntimePrivateAlphaLocalExecutionDesignState::ManualValidationReviewRequired,
            TorRuntimePrivateAlphaLocalExecutionDesignDecision::Block,
            TorRuntimePrivateAlphaLocalExecutionDesignNextStep::ManualValidationReviewRequired,
            "tor_private_alpha_local_execution_next_step_conservative",
            "Next step remains manual validation review; live execution branch not auto-recommended.",
        )
    }
}

fn design_result(
    state: TorRuntimePrivateAlphaLocalExecutionDesignState,
    decision: TorRuntimePrivateAlphaLocalExecutionDesignDecision,
    next_step: TorRuntimePrivateAlphaLocalExecutionDesignNextStep,
    reason_code: &'static str,
    user_safe_message: &'static str,
) -> TorRuntimePrivateAlphaLocalExecutionDesignPlaceholderResult {
    TorRuntimePrivateAlphaLocalExecutionDesignPlaceholderResult {
        state,
        decision,
        next_step,
        reason_code,
        user_safe_message,
        placeholder_only: true,
        design_documented: true,
        live_execution_performed: false,
        binary_executed: false,
        process_spawned: false,
        cef_proxy_apply_performed: false,
        external_browsing_unlocked: false,
    }
}

fn all_design_sections_documented() -> bool {
    DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_EXECUTION_DESIGN_PREREQUISITES_DOCUMENTED
        && DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_EXECUTION_DESIGN_ENV_GATES_DOCUMENTED
        && DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_EXECUTION_DESIGN_PROCESS_SUPERVISION_DOCUMENTED
        && DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_EXECUTION_DESIGN_SHUTDOWN_PLAN_DOCUMENTED
        && DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_EXECUTION_DESIGN_FAILURE_MODES_DOCUMENTED
        && DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_EXECUTION_DESIGN_ROLLBACK_PLAN_DOCUMENTED
        && DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_EXECUTION_DESIGN_VALIDATION_CHECKLIST_DOCUMENTED
}

fn derive_next_step(
    explicit_opt_in: bool,
    design_complete: bool,
    launch_gates_present: bool,
) -> TorRuntimePrivateAlphaLocalExecutionDesignNextStep {
    if !design_complete {
        return TorRuntimePrivateAlphaLocalExecutionDesignNextStep::BlockedMissingDesignRequirements;
    }
    if !launch_gates_present {
        return TorRuntimePrivateAlphaLocalExecutionDesignNextStep::BlockedMissingDesignRequirements;
    }
    if !explicit_opt_in {
        return TorRuntimePrivateAlphaLocalExecutionDesignNextStep::ContinueDesignReview;
    }
    TorRuntimePrivateAlphaLocalExecutionDesignNextStep::ManualValidationReviewRequired
}

pub fn plan_tor_runtime_private_alpha_local_execution_design(
) -> TorRuntimePrivateAlphaLocalExecutionDesignDiagnostics {
    let review = plan_tor_runtime_private_alpha_launch_plan_review();
    let design_complete = all_design_sections_documented();
    let launch_gates_present = review.tor_private_alpha_all_launch_gates_present;
    let explicit_opt_in = tor_runtime_tests_enabled();
    let next_step = derive_next_step(explicit_opt_in, design_complete, launch_gates_present);

    let state = if !design_complete {
        TorRuntimePrivateAlphaLocalExecutionDesignState::DesignIncomplete
    } else if !explicit_opt_in {
        TorRuntimePrivateAlphaLocalExecutionDesignState::DesignDocumented
    } else if !launch_gates_present {
        TorRuntimePrivateAlphaLocalExecutionDesignState::DesignIncomplete
    } else {
        TorRuntimePrivateAlphaLocalExecutionDesignState::ManualValidationReviewRequired
    };

    TorRuntimePrivateAlphaLocalExecutionDesignDiagnostics {
        tor_private_alpha_local_execution_design_enabled:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_EXECUTION_DESIGN_ENABLED,
        tor_private_alpha_local_execution_design_diagnostics_only:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_EXECUTION_DESIGN_DIAGNOSTICS_ONLY,
        tor_private_alpha_local_execution_design_enabled_by_default:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_EXECUTION_DESIGN_ENABLED_BY_DEFAULT,
        tor_private_alpha_local_execution_design_state: if !explicit_opt_in && design_complete {
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_EXECUTION_DESIGN_STATE
        } else {
            state.as_str()
        },
        tor_private_alpha_local_execution_design_decision:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_EXECUTION_DESIGN_DECISION,
        tor_private_alpha_local_execution_design_prerequisites_documented:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_EXECUTION_DESIGN_PREREQUISITES_DOCUMENTED,
        tor_private_alpha_local_execution_design_env_gates_documented:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_EXECUTION_DESIGN_ENV_GATES_DOCUMENTED,
        tor_private_alpha_local_execution_design_process_supervision_documented:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_EXECUTION_DESIGN_PROCESS_SUPERVISION_DOCUMENTED,
        tor_private_alpha_local_execution_design_shutdown_plan_documented:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_EXECUTION_DESIGN_SHUTDOWN_PLAN_DOCUMENTED,
        tor_private_alpha_local_execution_design_failure_modes_documented:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_EXECUTION_DESIGN_FAILURE_MODES_DOCUMENTED,
        tor_private_alpha_local_execution_design_rollback_plan_documented:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_EXECUTION_DESIGN_ROLLBACK_PLAN_DOCUMENTED,
        tor_private_alpha_local_execution_design_validation_checklist_documented:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_EXECUTION_DESIGN_VALIDATION_CHECKLIST_DOCUMENTED,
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
        cef_proxy_apply_performed: DEFAULT_CEF_PROXY_APPLY_PERFORMED,
        external_browsing_unlocked: DEFAULT_TOR_LAUNCH_UNLOCKS_EXTERNAL_BROWSING,
        direct_clearnet_fallback_allowed: DEFAULT_CLEARNET_FALLBACK_ALLOWED,
        proxy_bypass_allowed: DEFAULT_PROXY_BYPASS_ALLOWED,
        dns_leak_warning_present: DEFAULT_TOR_MANUAL_LAUNCH_DNS_LEAK_WARNING_PRESENT,
        next_step_recommendation: if !explicit_opt_in {
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_EXECUTION_DESIGN_NEXT_STEP_RECOMMENDATION
        } else {
            next_step.as_str()
        },
        tor_private_alpha_local_execution_design_check_command:
            DEFAULT_TOR_PRIVATE_ALPHA_LOCAL_EXECUTION_DESIGN_CHECK_COMMAND,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::runtime::BINARY_ENV_VAR;
    use crate::test_env_lock::env_test_lock;

    #[test]
    fn local_execution_design_remains_inert_by_default() {
        let _lock = env_test_lock();
        let original_tests = std::env::var("LTOR_RUN_TOR_RUNTIME_TESTS").ok();
        let original_binary = std::env::var(BINARY_ENV_VAR).ok();
        std::env::remove_var("LTOR_RUN_TOR_RUNTIME_TESTS");
        std::env::remove_var(BINARY_ENV_VAR);

        let design = TorRuntimePrivateAlphaLocalExecutionDesignDiagnostics::scaffold_defaults();
        assert!(design.is_design_only_and_inert());
        assert!(!design.tor_private_alpha_local_execution_design_enabled_by_default);
        assert!(design.tor_private_alpha_local_execution_design_prerequisites_documented);
        assert!(design.tor_private_alpha_local_execution_design_env_gates_documented);
        assert!(design.tor_private_alpha_local_execution_design_process_supervision_documented);
        assert!(design.tor_private_alpha_local_execution_design_shutdown_plan_documented);
        assert!(design.tor_private_alpha_local_execution_design_failure_modes_documented);
        assert!(design.tor_private_alpha_local_execution_design_rollback_plan_documented);
        assert!(design.tor_private_alpha_local_execution_design_validation_checklist_documented);
        assert!(!design.tor_private_alpha_live_execution_performed);
        assert_eq!(
            design.tor_private_alpha_local_execution_design_state,
            "design_documented"
        );
        assert_eq!(
            design.next_step_recommendation,
            "manual_validation_review_required"
        );
        assert_eq!(
            design.tor_private_alpha_local_execution_design_check_command,
            "tor-runtime-private-alpha-local-execution-design-check"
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
    fn placeholder_evaluators_remain_design_only() {
        let design = TorRuntimePrivateAlphaLocalExecutionDesignScaffold::evaluate_tor_private_alpha_local_execution_design_placeholder();
        assert!(design.design_documented);
        assert!(!design.live_execution_performed);

        let next_step = TorRuntimePrivateAlphaLocalExecutionDesignScaffold::evaluate_tor_private_alpha_local_execution_next_step_placeholder();
        assert_eq!(
            next_step.next_step,
            TorRuntimePrivateAlphaLocalExecutionDesignNextStep::ManualValidationReviewRequired
        );
        assert_ne!(
            next_step.next_step,
            TorRuntimePrivateAlphaLocalExecutionDesignNextStep::ReadyForCarefullyGatedLocalExecutionBranch
        );
    }

    #[test]
    fn next_step_stays_conservative_when_opted_in() {
        let _lock = env_test_lock();
        let original_binary = std::env::var(BINARY_ENV_VAR).ok();
        let temp = std::env::temp_dir().join(format!("ltor-exec-design-{}", std::process::id()));
        std::fs::write(&temp, b"").expect("temp file");
        std::env::set_var(BINARY_ENV_VAR, temp.to_string_lossy().as_ref());
        std::env::set_var("LTOR_RUN_TOR_RUNTIME_TESTS", "1");

        let design = plan_tor_runtime_private_alpha_local_execution_design();

        std::env::remove_var("LTOR_RUN_TOR_RUNTIME_TESTS");
        match original_binary {
            Some(value) => std::env::set_var(BINARY_ENV_VAR, value),
            None => std::env::remove_var(BINARY_ENV_VAR),
        }
        let _ = std::fs::remove_file(temp);

        assert_eq!(
            design.next_step_recommendation,
            "manual_validation_review_required"
        );
        assert_ne!(
            design.next_step_recommendation,
            "ready_for_carefully_gated_local_execution_branch"
        );
    }
}
