pub mod bootstrap;
pub mod bootstrap_readiness;
pub mod cef_external_browsing_tor_gated_unlock;
pub mod cef_tor_proxy_apply_gated_live_readiness;
pub mod circuit;
pub mod detection;
pub mod error;
pub mod local_binary_detection;
pub mod macos_private_alpha_tor_enabled_package;
pub mod manual_launch_dry_run_report;
pub mod manual_launch_opt_in_wire_up;
pub mod manual_validation_plan;
pub mod opt_in_launch;
pub mod opt_in_launch_command;
pub mod opt_in_launch_execution_gate;
pub mod opt_in_process_supervision;
pub mod private_alpha_bootstrap_progress_parser;
pub mod private_alpha_cef_tor_proxy_gated_readiness_batch_scaffold;
pub mod private_alpha_cef_tor_proxy_readiness_record_scaffold;
pub mod private_alpha_launch_plan_review;
pub mod private_alpha_live_bootstrap_readiness;
pub mod private_alpha_live_launch_manual_validation;
pub mod private_alpha_live_output_capture;
pub mod private_alpha_live_process_handle_capture;
pub mod private_alpha_live_shutdown_cleanup;
pub mod private_alpha_live_spawn_execution_implementation;
pub mod private_alpha_live_spawn_execution_opt_in;
pub mod private_alpha_live_spawn_implementation_gate;
pub mod private_alpha_live_spawn_planning;
pub mod private_alpha_local_app_tor_proxy_smoke_scaffold;
pub mod private_alpha_local_execution_design;
pub mod private_alpha_local_execution_gate;
pub mod private_alpha_local_package_manual_validation;
pub mod private_alpha_local_process_spawn_opt_in;
pub mod private_alpha_local_spawn_actual_opt_in_scaffold;
pub mod private_alpha_local_spawn_dry_run;
pub mod private_alpha_local_spawn_final_manual_review;
pub mod private_alpha_local_spawn_live_code_review;
pub mod private_alpha_local_spawn_live_guard_review;
pub mod private_alpha_local_spawn_manual_command;
pub mod private_alpha_local_spawn_manual_command_review;
pub mod private_alpha_local_spawn_opt_in_implementation;
pub mod private_alpha_local_spawn_preflight_checks;
pub mod private_alpha_network_leak_manual_validation;
pub mod private_alpha_process_handle_lifecycle;
pub mod private_alpha_readiness_from_bootstrap;
pub mod private_alpha_shutdown_cleanup;
pub mod private_alpha_stdout_stderr_capture;
pub mod private_alpha_tor_bootstrap_attempt_harness_scaffold;
pub mod private_alpha_tor_bootstrap_live_enable_scaffold;
pub mod private_alpha_tor_bootstrap_live_run_command_scaffold;
pub mod private_alpha_tor_bootstrap_live_run_execution_scaffold;
pub mod private_alpha_tor_bootstrap_output_capture_scaffold;
pub mod private_alpha_tor_browsing_smoke_test;
pub mod private_alpha_tor_daemon_lifecycle_scaffold;
pub mod private_alpha_tor_daemon_shutdown_cleanup_scaffold;
pub mod private_alpha_tor_runtime_safety_review;
pub mod private_alpha_tor_socks_readiness_scaffold;
pub mod process;
pub mod proxy;
pub mod proxy_apply_dry_run_report;
pub mod proxy_apply_opt_in_manual_path;
pub mod proxy_apply_readiness_guard;
pub mod readiness_from_local_process;
pub mod readiness_gate;
pub mod readiness_status;
pub mod runtime;
pub mod status;
pub mod supervision;

#[cfg(test)]
mod test_env_lock;

pub use bootstrap::TorBootstrapStatus;
pub use bootstrap_readiness::{
    readiness_state_from_bootstrap_status, readiness_state_from_supervision_bootstrap_label,
    resolve_passive_bootstrap_readiness, TorBootstrapReadinessDiagnostics,
    TorBootstrapReadinessState, BOOTSTRAP_CHECK_MODE_SCAFFOLD_ONLY,
};
pub use cef_external_browsing_tor_gated_unlock::{
    attempt_cef_external_browsing_tor_gated_unlock, plan_cef_external_browsing_tor_gated_unlock,
    CefExternalBrowsingTorGatedUnlockAttemptResult, CefExternalBrowsingTorGatedUnlockDiagnostics,
    CefExternalBrowsingTorGatedUnlockRequest,
};
pub use cef_tor_proxy_apply_gated_live_readiness::{
    attempt_cef_tor_proxy_apply_gated_live_readiness,
    plan_cef_tor_proxy_apply_gated_live_readiness, CefTorProxyApplyGatedLiveReadinessAttemptResult,
    CefTorProxyApplyGatedLiveReadinessDecision, CefTorProxyApplyGatedLiveReadinessDiagnostics,
    CefTorProxyApplyGatedLiveReadinessGateSummary,
    CefTorProxyApplyGatedLiveReadinessPlaceholderResult, CefTorProxyApplyGatedLiveReadinessRequest,
    CefTorProxyApplyGatedLiveReadinessScaffold, CefTorProxyApplyGatedLiveReadinessState,
};
pub use circuit::{NewCircuitRequest, NewCircuitResult};
pub use detection::{
    detect_passive_tor_configuration, tor_binary_file_detected_passively, TorConfigSource,
    TorDetectionDiagnostics, DETECTION_MODE_PASSIVE_ONLY,
};
pub use error::{TorError, TorResult};
pub use local_binary_detection::{
    plan_tor_runtime_local_binary_detection, TorRuntimeLocalBinaryDetectionDecision,
    TorRuntimeLocalBinaryDetectionDiagnostics, TorRuntimeLocalBinaryDetectionPlaceholderResult,
    TorRuntimeLocalBinaryDetectionScaffold, TorRuntimeLocalBinaryDetectionState,
};
pub use macos_private_alpha_tor_enabled_package::{
    plan_macos_private_alpha_tor_enabled_package, MacosPrivateAlphaTorEnabledPackageDiagnostics,
};
pub use manual_launch_dry_run_report::{
    plan_tor_runtime_manual_launch_dry_run_report, TorRuntimeManualLaunchDryRunReportDecision,
    TorRuntimeManualLaunchDryRunReportDiagnostics,
    TorRuntimeManualLaunchDryRunReportPlaceholderResult,
    TorRuntimeManualLaunchDryRunReportScaffold, TorRuntimeManualLaunchDryRunReportState,
};
pub use manual_launch_opt_in_wire_up::{
    plan_tor_runtime_manual_launch_opt_in_wire_up, TorRuntimeManualLaunchOptInWireUpDecision,
    TorRuntimeManualLaunchOptInWireUpDiagnostics,
    TorRuntimeManualLaunchOptInWireUpPlaceholderResult, TorRuntimeManualLaunchOptInWireUpScaffold,
    TorRuntimeManualLaunchOptInWireUpState,
};
pub use manual_validation_plan::{
    plan_tor_runtime_manual_validation, TorRuntimeManualValidationPhase,
    TorRuntimeManualValidationPlanDiagnostics,
};
pub use opt_in_launch::{
    plan_tor_opt_in_local_launch, TorOptInLocalLaunchDecision, TorOptInLocalLaunchDiagnostics,
    TorOptInLocalLaunchPlaceholderResult, TorOptInLocalLaunchScaffold, TorOptInLocalLaunchState,
};
pub use opt_in_launch_command::{
    plan_tor_opt_in_launch_command, TorOptInLaunchCommandDecision,
    TorOptInLaunchCommandDiagnostics, TorOptInLaunchCommandPlaceholderResult,
    TorOptInLaunchCommandScaffold, TorOptInLaunchCommandState,
};
pub use opt_in_launch_execution_gate::{
    plan_tor_runtime_opt_in_launch_execution_gate, TorRuntimeOptInLaunchExecutionGateDecision,
    TorRuntimeOptInLaunchExecutionGateDiagnostics,
    TorRuntimeOptInLaunchExecutionGatePlaceholderResult,
    TorRuntimeOptInLaunchExecutionGateScaffold, TorRuntimeOptInLaunchExecutionGateState,
};
pub use opt_in_process_supervision::{
    plan_tor_runtime_opt_in_process_supervision, TorRuntimeOptInProcessSupervisionDecision,
    TorRuntimeOptInProcessSupervisionDiagnostics,
    TorRuntimeOptInProcessSupervisionPlaceholderResult, TorRuntimeOptInProcessSupervisionScaffold,
    TorRuntimeOptInProcessSupervisionState,
};
pub use private_alpha_bootstrap_progress_parser::{
    parse_fake_non_live_tor_bootstrap_progress_line,
    plan_tor_runtime_private_alpha_bootstrap_progress_parser,
    TorRuntimePrivateAlphaBootstrapProgressParserDecision,
    TorRuntimePrivateAlphaBootstrapProgressParserDiagnostics,
    TorRuntimePrivateAlphaBootstrapProgressParserPlaceholderResult,
    TorRuntimePrivateAlphaBootstrapProgressParserScaffold,
    TorRuntimePrivateAlphaBootstrapProgressParserState,
    FAKE_NON_LIVE_TOR_BOOTSTRAP_PROGRESS_COMPLETE_SAMPLE,
    FAKE_NON_LIVE_TOR_BOOTSTRAP_PROGRESS_SAMPLE, FAKE_NON_LIVE_TOR_BOOTSTRAP_PROGRESS_ZERO_SAMPLE,
};
pub use private_alpha_cef_tor_proxy_gated_readiness_batch_scaffold::{
    evaluate_private_alpha_cef_tor_proxy_gated_readiness,
    plan_tor_runtime_private_alpha_cef_tor_proxy_gated_readiness_batch,
    PrivateAlphaCefTorProxyGatedReadinessRequest,
    TorRuntimePrivateAlphaCefTorProxyGatedReadinessBatchDiagnostics,
    TorRuntimePrivateAlphaCefTorProxyGatedReadinessBatchResult,
    TorRuntimePrivateAlphaCefTorProxyGatedReadinessState,
};
pub use private_alpha_cef_tor_proxy_readiness_record_scaffold::{
    evaluate_private_alpha_cef_tor_proxy_readiness_record,
    plan_private_alpha_cef_tor_proxy_readiness_record,
    PrivateAlphaCefTorProxyReadinessRecordRequest,
    TorRuntimePrivateAlphaCefTorProxyReadinessRecordCategory,
    TorRuntimePrivateAlphaCefTorProxyReadinessRecordResult,
};
pub use private_alpha_launch_plan_review::{
    plan_tor_runtime_private_alpha_launch_plan_review,
    TorRuntimePrivateAlphaLaunchPlanReviewDecision,
    TorRuntimePrivateAlphaLaunchPlanReviewDiagnostics,
    TorRuntimePrivateAlphaLaunchPlanReviewPlaceholderResult,
    TorRuntimePrivateAlphaLaunchPlanReviewScaffold, TorRuntimePrivateAlphaLaunchPlanReviewState,
    TorRuntimePrivateAlphaNextStepRecommendation,
};
pub use private_alpha_live_bootstrap_readiness::{
    attempt_private_alpha_live_bootstrap_readiness, parse_sanitized_live_bootstrap_progress_line,
    plan_tor_runtime_private_alpha_live_bootstrap_readiness,
    PrivateAlphaLiveBootstrapReadinessRequest,
    TorRuntimePrivateAlphaLiveBootstrapReadinessAttemptResult,
    TorRuntimePrivateAlphaLiveBootstrapReadinessDecision,
    TorRuntimePrivateAlphaLiveBootstrapReadinessDiagnostics,
    TorRuntimePrivateAlphaLiveBootstrapReadinessPlaceholderResult,
    TorRuntimePrivateAlphaLiveBootstrapReadinessScaffold,
    TorRuntimePrivateAlphaLiveBootstrapReadinessSignal,
    TorRuntimePrivateAlphaLiveBootstrapReadinessState,
};
pub use private_alpha_live_launch_manual_validation::{
    plan_tor_runtime_private_alpha_live_launch_manual_validation,
    TorRuntimePrivateAlphaLiveLaunchManualValidationDecision,
    TorRuntimePrivateAlphaLiveLaunchManualValidationDiagnostics,
    TorRuntimePrivateAlphaLiveLaunchManualValidationPlaceholderResult,
    TorRuntimePrivateAlphaLiveLaunchManualValidationScaffold,
    TorRuntimePrivateAlphaLiveLaunchManualValidationState,
};
pub use private_alpha_live_output_capture::{
    attempt_private_alpha_live_output_capture, plan_tor_runtime_private_alpha_live_output_capture,
    PrivateAlphaLiveOutputCaptureRequest, TorRuntimePrivateAlphaLiveOutputCaptureAttemptResult,
    TorRuntimePrivateAlphaLiveOutputCaptureDecision,
    TorRuntimePrivateAlphaLiveOutputCaptureDiagnostics,
    TorRuntimePrivateAlphaLiveOutputCapturePlaceholderResult,
    TorRuntimePrivateAlphaLiveOutputCaptureScaffold, TorRuntimePrivateAlphaLiveOutputCaptureState,
    TorRuntimePrivateAlphaLiveOutputCaptureSummary,
};
pub use private_alpha_live_process_handle_capture::{
    attempt_private_alpha_live_process_handle_capture,
    plan_tor_runtime_private_alpha_live_process_handle_capture,
    PrivateAlphaLiveCapturedProcessHandle, PrivateAlphaLiveProcessHandleCaptureRequest,
    TorRuntimePrivateAlphaLiveProcessHandleCaptureAttemptResult,
    TorRuntimePrivateAlphaLiveProcessHandleCaptureDecision,
    TorRuntimePrivateAlphaLiveProcessHandleCaptureDiagnostics,
    TorRuntimePrivateAlphaLiveProcessHandleCaptureMetadata,
    TorRuntimePrivateAlphaLiveProcessHandleCapturePlaceholderResult,
    TorRuntimePrivateAlphaLiveProcessHandleCaptureScaffold,
    TorRuntimePrivateAlphaLiveProcessHandleCaptureState,
};
pub use private_alpha_live_shutdown_cleanup::{
    attempt_private_alpha_live_shutdown_cleanup,
    plan_tor_runtime_private_alpha_live_shutdown_cleanup, PrivateAlphaLiveShutdownCleanupRequest,
    TorRuntimePrivateAlphaLiveShutdownCleanupAttemptResult,
    TorRuntimePrivateAlphaLiveShutdownCleanupDecision,
    TorRuntimePrivateAlphaLiveShutdownCleanupDiagnostics,
    TorRuntimePrivateAlphaLiveShutdownCleanupPlaceholderResult,
    TorRuntimePrivateAlphaLiveShutdownCleanupPlaceholderSummary,
    TorRuntimePrivateAlphaLiveShutdownCleanupScaffold,
    TorRuntimePrivateAlphaLiveShutdownCleanupState,
};
pub use private_alpha_live_spawn_execution_implementation::{
    attempt_private_alpha_live_spawn_execution_implementation,
    plan_tor_runtime_private_alpha_live_spawn_execution_implementation,
    PrivateAlphaLiveSpawnExecutionRequest,
    TorRuntimePrivateAlphaLiveSpawnExecutionImplementationAttemptResult,
    TorRuntimePrivateAlphaLiveSpawnExecutionImplementationDecision,
    TorRuntimePrivateAlphaLiveSpawnExecutionImplementationDiagnostics,
    TorRuntimePrivateAlphaLiveSpawnExecutionImplementationPlaceholderResult,
    TorRuntimePrivateAlphaLiveSpawnExecutionImplementationScaffold,
    TorRuntimePrivateAlphaLiveSpawnExecutionImplementationState,
};
pub use private_alpha_live_spawn_execution_opt_in::{
    attempt_private_alpha_live_spawn_execution_opt_in_boundary,
    plan_tor_runtime_private_alpha_live_spawn_execution_opt_in,
    TorRuntimePrivateAlphaLiveSpawnExecutionOptInBoundaryResult,
    TorRuntimePrivateAlphaLiveSpawnExecutionOptInDecision,
    TorRuntimePrivateAlphaLiveSpawnExecutionOptInDiagnostics,
    TorRuntimePrivateAlphaLiveSpawnExecutionOptInPlaceholderResult,
    TorRuntimePrivateAlphaLiveSpawnExecutionOptInScaffold,
    TorRuntimePrivateAlphaLiveSpawnExecutionOptInState,
};
pub use private_alpha_live_spawn_implementation_gate::{
    plan_tor_runtime_private_alpha_live_spawn_implementation_gate,
    TorRuntimePrivateAlphaLiveSpawnImplementationGateDecision,
    TorRuntimePrivateAlphaLiveSpawnImplementationGateDiagnostics,
    TorRuntimePrivateAlphaLiveSpawnImplementationGatePlaceholderResult,
    TorRuntimePrivateAlphaLiveSpawnImplementationGateScaffold,
    TorRuntimePrivateAlphaLiveSpawnImplementationGateState,
};
pub use private_alpha_live_spawn_planning::{
    plan_tor_runtime_private_alpha_live_spawn_planning,
    TorRuntimePrivateAlphaLiveSpawnPlanningDecision,
    TorRuntimePrivateAlphaLiveSpawnPlanningDiagnostics,
    TorRuntimePrivateAlphaLiveSpawnPlanningPlaceholderResult,
    TorRuntimePrivateAlphaLiveSpawnPlanningScaffold, TorRuntimePrivateAlphaLiveSpawnPlanningState,
};
pub use private_alpha_local_app_tor_proxy_smoke_scaffold::{
    evaluate_private_alpha_local_app_tor_proxy_smoke,
    plan_tor_runtime_private_alpha_local_app_tor_proxy_smoke,
    PrivateAlphaLocalAppTorProxySmokeRequest, TorRuntimePrivateAlphaLocalAppSmokeState,
    TorRuntimePrivateAlphaLocalAppTorProxySmokeDiagnostics,
    TorRuntimePrivateAlphaLocalAppTorProxySmokeResult,
};
pub use private_alpha_local_execution_design::{
    plan_tor_runtime_private_alpha_local_execution_design,
    TorRuntimePrivateAlphaLocalExecutionDesignDecision,
    TorRuntimePrivateAlphaLocalExecutionDesignDiagnostics,
    TorRuntimePrivateAlphaLocalExecutionDesignNextStep,
    TorRuntimePrivateAlphaLocalExecutionDesignPlaceholderResult,
    TorRuntimePrivateAlphaLocalExecutionDesignScaffold,
    TorRuntimePrivateAlphaLocalExecutionDesignState,
};
pub use private_alpha_local_execution_gate::{
    plan_tor_runtime_private_alpha_local_execution_gate,
    TorRuntimePrivateAlphaLocalExecutionGateDecision,
    TorRuntimePrivateAlphaLocalExecutionGateDiagnostics,
    TorRuntimePrivateAlphaLocalExecutionGatePlaceholderResult,
    TorRuntimePrivateAlphaLocalExecutionGateScaffold,
    TorRuntimePrivateAlphaLocalExecutionGateState,
};
pub use private_alpha_local_package_manual_validation::{
    plan_private_alpha_local_package_manual_validation,
    PrivateAlphaLocalPackageManualValidationDiagnostics,
};
pub use private_alpha_local_process_spawn_opt_in::{
    attempt_tor_private_alpha_local_process_spawn_opt_in,
    plan_tor_runtime_private_alpha_local_process_spawn_opt_in,
    TorRuntimePrivateAlphaLocalProcessSpawnOptInAttemptRequest,
    TorRuntimePrivateAlphaLocalProcessSpawnOptInAttemptResult,
    TorRuntimePrivateAlphaLocalProcessSpawnOptInDecision,
    TorRuntimePrivateAlphaLocalProcessSpawnOptInDiagnostics,
    TorRuntimePrivateAlphaLocalProcessSpawnOptInPlaceholderResult,
    TorRuntimePrivateAlphaLocalProcessSpawnOptInScaffold,
    TorRuntimePrivateAlphaLocalProcessSpawnOptInState,
};
pub use private_alpha_local_spawn_actual_opt_in_scaffold::{
    plan_tor_runtime_private_alpha_local_spawn_actual_opt_in_scaffold,
    TorRuntimePrivateAlphaLocalSpawnActualOptInScaffold,
    TorRuntimePrivateAlphaLocalSpawnActualOptInScaffoldDecision,
    TorRuntimePrivateAlphaLocalSpawnActualOptInScaffoldDiagnostics,
    TorRuntimePrivateAlphaLocalSpawnActualOptInScaffoldPlaceholderResult,
    TorRuntimePrivateAlphaLocalSpawnActualOptInScaffoldState,
};
pub use private_alpha_local_spawn_dry_run::{
    plan_tor_runtime_private_alpha_local_spawn_dry_run,
    TorRuntimePrivateAlphaLocalSpawnDryRunDecision,
    TorRuntimePrivateAlphaLocalSpawnDryRunDiagnostics,
    TorRuntimePrivateAlphaLocalSpawnDryRunPlaceholderResult,
    TorRuntimePrivateAlphaLocalSpawnDryRunScaffold, TorRuntimePrivateAlphaLocalSpawnDryRunState,
};
pub use private_alpha_local_spawn_final_manual_review::{
    plan_tor_runtime_private_alpha_local_spawn_final_manual_review,
    TorRuntimePrivateAlphaLocalSpawnFinalManualReviewDecision,
    TorRuntimePrivateAlphaLocalSpawnFinalManualReviewDiagnostics,
    TorRuntimePrivateAlphaLocalSpawnFinalManualReviewPlaceholderResult,
    TorRuntimePrivateAlphaLocalSpawnFinalManualReviewScaffold,
    TorRuntimePrivateAlphaLocalSpawnFinalManualReviewState,
};
pub use private_alpha_local_spawn_live_code_review::{
    plan_tor_runtime_private_alpha_local_spawn_live_code_review,
    TorRuntimePrivateAlphaLocalSpawnLiveCodeReviewDecision,
    TorRuntimePrivateAlphaLocalSpawnLiveCodeReviewDiagnostics,
    TorRuntimePrivateAlphaLocalSpawnLiveCodeReviewPlaceholderResult,
    TorRuntimePrivateAlphaLocalSpawnLiveCodeReviewScaffold,
    TorRuntimePrivateAlphaLocalSpawnLiveCodeReviewState,
};
pub use private_alpha_local_spawn_live_guard_review::{
    plan_tor_runtime_private_alpha_local_spawn_live_guard_review,
    TorRuntimePrivateAlphaLocalSpawnLiveGuardReviewDecision,
    TorRuntimePrivateAlphaLocalSpawnLiveGuardReviewDiagnostics,
    TorRuntimePrivateAlphaLocalSpawnLiveGuardReviewPlaceholderResult,
    TorRuntimePrivateAlphaLocalSpawnLiveGuardReviewScaffold,
    TorRuntimePrivateAlphaLocalSpawnLiveGuardReviewState,
};
pub use private_alpha_local_spawn_manual_command::{
    plan_tor_runtime_private_alpha_local_spawn_manual_command,
    TorRuntimePrivateAlphaLocalSpawnManualCommandDecision,
    TorRuntimePrivateAlphaLocalSpawnManualCommandDiagnostics,
    TorRuntimePrivateAlphaLocalSpawnManualCommandPlaceholderResult,
    TorRuntimePrivateAlphaLocalSpawnManualCommandScaffold,
    TorRuntimePrivateAlphaLocalSpawnManualCommandState,
};
pub use private_alpha_local_spawn_manual_command_review::{
    plan_tor_runtime_private_alpha_local_spawn_manual_command_review,
    TorRuntimePrivateAlphaLocalSpawnManualCommandReviewDecision,
    TorRuntimePrivateAlphaLocalSpawnManualCommandReviewDiagnostics,
    TorRuntimePrivateAlphaLocalSpawnManualCommandReviewPlaceholderResult,
    TorRuntimePrivateAlphaLocalSpawnManualCommandReviewScaffold,
    TorRuntimePrivateAlphaLocalSpawnManualCommandReviewState,
};
pub use private_alpha_local_spawn_opt_in_implementation::{
    plan_tor_runtime_private_alpha_local_spawn_opt_in_implementation,
    TorRuntimePrivateAlphaLocalSpawnOptInImplementationDecision,
    TorRuntimePrivateAlphaLocalSpawnOptInImplementationDiagnostics,
    TorRuntimePrivateAlphaLocalSpawnOptInImplementationPlaceholderResult,
    TorRuntimePrivateAlphaLocalSpawnOptInImplementationScaffold,
    TorRuntimePrivateAlphaLocalSpawnOptInImplementationState,
};
pub use private_alpha_local_spawn_preflight_checks::{
    plan_tor_runtime_private_alpha_local_spawn_preflight_checks,
    TorRuntimePrivateAlphaLocalSpawnFutureBranchRecommendation,
    TorRuntimePrivateAlphaLocalSpawnPreflightChecksDecision,
    TorRuntimePrivateAlphaLocalSpawnPreflightChecksDiagnostics,
    TorRuntimePrivateAlphaLocalSpawnPreflightChecksPlaceholderResult,
    TorRuntimePrivateAlphaLocalSpawnPreflightChecksScaffold,
    TorRuntimePrivateAlphaLocalSpawnPreflightChecksState,
};
pub use private_alpha_network_leak_manual_validation::{
    attempt_private_alpha_network_leak_manual_validation,
    plan_private_alpha_network_leak_manual_validation,
    PrivateAlphaNetworkLeakManualValidationAttemptResult,
    PrivateAlphaNetworkLeakManualValidationDiagnostics,
    PrivateAlphaNetworkLeakManualValidationRequest,
};
pub use private_alpha_process_handle_lifecycle::{
    placeholder_tor_private_alpha_process_handle_lifecycle_handle,
    plan_tor_runtime_private_alpha_process_handle_lifecycle,
    TorRuntimePrivateAlphaProcessHandleLifecycleDecision,
    TorRuntimePrivateAlphaProcessHandleLifecycleDiagnostics,
    TorRuntimePrivateAlphaProcessHandleLifecyclePlaceholderHandle,
    TorRuntimePrivateAlphaProcessHandleLifecyclePlaceholderResult,
    TorRuntimePrivateAlphaProcessHandleLifecyclePlannedPhase,
    TorRuntimePrivateAlphaProcessHandleLifecycleScaffold,
    TorRuntimePrivateAlphaProcessHandleLifecycleState,
};
pub use private_alpha_readiness_from_bootstrap::{
    evaluate_fake_non_live_bootstrap_readiness,
    evaluate_fake_non_live_bootstrap_readiness_from_sample_line,
    plan_tor_runtime_private_alpha_readiness_from_bootstrap,
    FakeNonLiveBootstrapReadinessEvaluation, FakeNonLiveBootstrapReadinessLabel,
    TorRuntimePrivateAlphaReadinessFromBootstrapDecision,
    TorRuntimePrivateAlphaReadinessFromBootstrapDiagnostics,
    TorRuntimePrivateAlphaReadinessFromBootstrapPlaceholderResult,
    TorRuntimePrivateAlphaReadinessFromBootstrapScaffold,
    TorRuntimePrivateAlphaReadinessFromBootstrapState,
};
pub use private_alpha_shutdown_cleanup::{
    evaluate_planned_shutdown_cleanup, plan_tor_runtime_private_alpha_shutdown_cleanup,
    PlannedShutdownCleanupEvaluation, PlannedShutdownCleanupLabel,
    TorRuntimePrivateAlphaShutdownCleanupDecision,
    TorRuntimePrivateAlphaShutdownCleanupDiagnostics,
    TorRuntimePrivateAlphaShutdownCleanupPlaceholderResult,
    TorRuntimePrivateAlphaShutdownCleanupScaffold, TorRuntimePrivateAlphaShutdownCleanupState,
};
pub use private_alpha_stdout_stderr_capture::{
    plan_tor_runtime_private_alpha_stdout_stderr_capture,
    sanitized_fake_non_live_tor_output_summary, TorRuntimePrivateAlphaStdoutStderrCaptureDecision,
    TorRuntimePrivateAlphaStdoutStderrCaptureDiagnostics,
    TorRuntimePrivateAlphaStdoutStderrCapturePlaceholderResult,
    TorRuntimePrivateAlphaStdoutStderrCaptureSanitizedSummary,
    TorRuntimePrivateAlphaStdoutStderrCaptureScaffold,
    TorRuntimePrivateAlphaStdoutStderrCaptureState, FAKE_NON_LIVE_TOR_STDERR_SAMPLE,
    FAKE_NON_LIVE_TOR_STDOUT_SAMPLE,
};
pub use private_alpha_tor_bootstrap_attempt_harness_scaffold::{
    evaluate_private_alpha_tor_bootstrap_attempt_harness_plan,
    plan_tor_runtime_private_alpha_tor_bootstrap_attempt_harness_scaffold,
    PrivateAlphaTorBootstrapAttemptHarnessPlanRequest,
    TorRuntimePrivateAlphaTorBootstrapAttemptHarnessPlanResult,
    TorRuntimePrivateAlphaTorBootstrapAttemptHarnessScaffoldDecision,
    TorRuntimePrivateAlphaTorBootstrapAttemptHarnessScaffoldDiagnostics,
    TorRuntimePrivateAlphaTorBootstrapAttemptHarnessScaffoldState,
    TorRuntimePrivateAlphaTorBootstrapAttemptHarnessState,
};
pub use private_alpha_tor_bootstrap_live_enable_scaffold::{
    evaluate_private_alpha_tor_bootstrap_live_enable_plan,
    plan_tor_runtime_private_alpha_tor_bootstrap_live_enable_scaffold,
    PrivateAlphaTorBootstrapLiveEnablePlanRequest,
    TorRuntimePrivateAlphaTorBootstrapLiveEnablePlanResult,
    TorRuntimePrivateAlphaTorBootstrapLiveEnableScaffoldDecision,
    TorRuntimePrivateAlphaTorBootstrapLiveEnableScaffoldDiagnostics,
    TorRuntimePrivateAlphaTorBootstrapLiveEnableScaffoldState,
    TorRuntimePrivateAlphaTorBootstrapLiveEnableState,
};
pub use private_alpha_tor_bootstrap_live_run_command_scaffold::{
    attempt_private_alpha_tor_bootstrap_live_run_command_execute,
    evaluate_private_alpha_tor_bootstrap_live_run_command_plan,
    plan_tor_runtime_private_alpha_tor_bootstrap_live_run_command_scaffold,
    PrivateAlphaTorBootstrapLiveRunCommandRequest,
    TorRuntimePrivateAlphaTorBootstrapLiveRunCommandResult,
    TorRuntimePrivateAlphaTorBootstrapLiveRunCommandScaffoldDecision,
    TorRuntimePrivateAlphaTorBootstrapLiveRunCommandScaffoldDiagnostics,
    TorRuntimePrivateAlphaTorBootstrapLiveRunCommandScaffoldState,
    TorRuntimePrivateAlphaTorBootstrapLiveRunCommandState,
};
pub use private_alpha_tor_bootstrap_live_run_execution_scaffold::{
    attempt_private_alpha_tor_bootstrap_live_run_execution,
    build_fixed_private_alpha_tor_daemon_argv, evaluate_live_run_execution_cleanup_path_policy,
    plan_tor_runtime_private_alpha_tor_bootstrap_live_run_execution_scaffold,
    PrivateAlphaTorBootstrapLiveRunExecutionRequest,
    TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionResult,
    TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionResultCategory,
    TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionScaffoldDecision,
    TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionScaffoldDiagnostics,
    TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionScaffoldState,
    TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionState,
};
pub use private_alpha_tor_bootstrap_output_capture_scaffold::{
    classify_and_sanitize_private_alpha_tor_bootstrap_output_lines,
    evaluate_private_alpha_tor_bootstrap_output_capture_plan,
    plan_tor_runtime_private_alpha_tor_bootstrap_output_capture_scaffold,
    sanitize_private_alpha_tor_bootstrap_output_line, sanitized_line_shows_bootstrap_progress,
    PrivateAlphaTorBootstrapOutputCapturePlanRequest,
    PrivateAlphaTorBootstrapOutputCaptureSanitizeResult,
    TorRuntimePrivateAlphaTorBootstrapOutputCapturePlanResult,
    TorRuntimePrivateAlphaTorBootstrapOutputCaptureScaffoldDecision,
    TorRuntimePrivateAlphaTorBootstrapOutputCaptureScaffoldDiagnostics,
    TorRuntimePrivateAlphaTorBootstrapOutputCaptureScaffoldState,
    TorRuntimePrivateAlphaTorBootstrapOutputCaptureState, FAKE_NON_LIVE_BOOTSTRAP_PROGRESS_SAMPLE,
    FAKE_NON_LIVE_TOR_INFO_SAMPLE,
};
pub use private_alpha_tor_browsing_smoke_test::{
    attempt_private_alpha_tor_browsing_smoke_test, plan_private_alpha_tor_browsing_smoke_test,
    PrivateAlphaTorBrowsingSmokeTestAttemptResult, PrivateAlphaTorBrowsingSmokeTestDiagnostics,
    PrivateAlphaTorBrowsingSmokeTestRequest,
};
pub use private_alpha_tor_daemon_lifecycle_scaffold::{
    data_dir_contains_approved_marker, evaluate_private_alpha_tor_daemon_lifecycle_plan,
    plan_tor_runtime_private_alpha_tor_daemon_lifecycle_scaffold,
    planned_private_alpha_tor_daemon_command_shape, private_alpha_tor_bootstrap_attempt_enabled,
    socks_host_is_required_loopback, socks_port_is_required, PlannedPrivateAlphaTorDaemonCommand,
    PrivateAlphaTorDaemonLifecyclePlanRequest, TorRuntimePrivateAlphaTorDaemonLifecyclePlanResult,
    TorRuntimePrivateAlphaTorDaemonLifecycleScaffoldDecision,
    TorRuntimePrivateAlphaTorDaemonLifecycleScaffoldDiagnostics,
    TorRuntimePrivateAlphaTorDaemonLifecycleScaffoldState,
    TorRuntimePrivateAlphaTorDaemonLifecycleStage,
};
pub use private_alpha_tor_daemon_shutdown_cleanup_scaffold::{
    evaluate_private_alpha_tor_daemon_cleanup_data_dir_policy,
    evaluate_private_alpha_tor_daemon_shutdown_cleanup_plan,
    plan_tor_runtime_private_alpha_tor_daemon_shutdown_cleanup_scaffold,
    PrivateAlphaTorDaemonCleanupDataDirPolicyResult,
    PrivateAlphaTorDaemonShutdownCleanupPlanRequest, TorRuntimePrivateAlphaTorDaemonCleanupState,
    TorRuntimePrivateAlphaTorDaemonShutdownCleanupPlanResult,
    TorRuntimePrivateAlphaTorDaemonShutdownCleanupScaffoldDecision,
    TorRuntimePrivateAlphaTorDaemonShutdownCleanupScaffoldDiagnostics,
    TorRuntimePrivateAlphaTorDaemonShutdownCleanupScaffoldState,
    TorRuntimePrivateAlphaTorDaemonShutdownState, FAKE_NON_LIVE_APPROVED_TEMP_DATA_DIR_SAMPLE,
    FAKE_NON_LIVE_REJECTED_HOME_DATA_DIR_SAMPLE,
};
pub use private_alpha_tor_runtime_safety_review::{
    plan_private_alpha_tor_runtime_safety_review, PrivateAlphaTorRuntimeSafetyReviewDiagnostics,
};
pub use private_alpha_tor_socks_readiness_scaffold::{
    evaluate_private_alpha_socks_readiness_plan,
    plan_tor_runtime_private_alpha_socks_readiness_scaffold, PrivateAlphaSocksReadinessPlanRequest,
    TorRuntimePrivateAlphaSocksReadinessDecision, TorRuntimePrivateAlphaSocksReadinessPlanResult,
    TorRuntimePrivateAlphaSocksReadinessScaffoldDiagnostics,
    TorRuntimePrivateAlphaSocksReadinessState,
};
pub use process::{TorLaunchMode, TorProcessConfig, TorProcessManager, TorRuntimeState};
pub use proxy::{plan_cef_tor_proxy_settings, CefTorProxyPlanningDiagnostics, SocksProxyConfig};
pub use proxy_apply_dry_run_report::{
    plan_cef_proxy_apply_dry_run_report, CefProxyApplyDryRunReportDecision,
    CefProxyApplyDryRunReportDiagnostics, CefProxyApplyDryRunReportPlaceholderResult,
    CefProxyApplyDryRunReportScaffold, CefProxyApplyDryRunReportState,
};
pub use proxy_apply_opt_in_manual_path::{
    plan_cef_proxy_apply_opt_in_manual_path, CefProxyApplyOptInManualPathDecision,
    CefProxyApplyOptInManualPathDiagnostics, CefProxyApplyOptInManualPathPlaceholderResult,
    CefProxyApplyOptInManualPathScaffold, CefProxyApplyOptInManualPathState,
};
pub use proxy_apply_readiness_guard::{
    plan_cef_proxy_apply_readiness_guard, CefProxyApplyReadinessGuardDecision,
    CefProxyApplyReadinessGuardDiagnostics, CefProxyApplyReadinessGuardPlaceholderResult,
    CefProxyApplyReadinessGuardScaffold, CefProxyApplyReadinessGuardState,
};
pub use readiness_from_local_process::{
    plan_tor_runtime_readiness_from_local_process, TorRuntimeReadinessFromLocalProcessDecision,
    TorRuntimeReadinessFromLocalProcessDiagnostics,
    TorRuntimeReadinessFromLocalProcessPlaceholderResult,
    TorRuntimeReadinessFromLocalProcessScaffold, TorRuntimeReadinessFromLocalProcessState,
};
pub use readiness_gate::{plan_tor_readiness_gated_runtime, TorReadinessGatedRuntimeDiagnostics};
pub use readiness_status::{
    plan_tor_runtime_readiness_status, TorRuntimeReadinessStatusDiagnostics,
    TorRuntimeReadinessStatusPlaceholderResult, TorRuntimeReadinessStatusScaffold,
    TorRuntimeReadinessStatusState,
};
pub use runtime::{
    attempt_runtime_launch_scaffold, build_launch_plan, detect_tor_binary_from_env,
    safe_tor_binary_path_label, skip_reason_for_disabled_tor_runtime_tests,
    tor_binary_exists_at_configured_path, tor_control_port_from_env, tor_runtime_tests_enabled,
    tor_socks_host_from_env, tor_socks_port_from_env, tor_spawn_enabled, validate_data_directory,
    TorRuntimeEnvConfig, TorRuntimeError, TorRuntimeLaunchPhase, TorRuntimeLaunchPlan,
    TorRuntimeResult, APPROVED_DATA_DIR_PREFIX, BINARY_ENV_VAR, CONTROL_PORT_ENV_VAR,
    DATA_DIR_ENV_VAR, ENABLE_ENV_VAR, RUNTIME_LAUNCH_MODE, SOCKS_HOST_ENV_VAR, SOCKS_PORT_ENV_VAR,
};
pub use status::{
    sanitize_user_message, TorBootstrapProgress, TorStatus, TorStatusError, TorStatusKind,
    TorStatusMessage,
};
pub use supervision::{
    supervision_diagnostics_from_manager, supervision_state_from_manager,
    supervision_state_from_tor_status, TorBrowsingGateDecision, TorSupervisionDiagnostics,
    TorSupervisionState,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_socks_proxy_is_loopback() {
        let proxy = SocksProxyConfig::default();

        assert_eq!(proxy.endpoint(), "127.0.0.1:9050");
        assert!(proxy.validate_loopback().is_ok());
    }

    #[test]
    fn app_managed_start_requires_binary_path() {
        let mut manager = TorProcessManager::new(TorProcessConfig::app_managed_without_binary(
            "configs/tor/torrc",
        ));
        let result = manager.start();

        assert_eq!(result, Err(TorError::MissingBinaryPath));
        assert!(matches!(
            manager.status(),
            TorRuntimeState::Failed { reason } if reason.contains("binary path")
        ));
    }

    #[test]
    fn process_manager_does_not_fake_successful_start() {
        let mut manager = TorProcessManager::new(TorProcessConfig::system_default());
        let result = manager.start();

        assert!(matches!(result, Err(TorError::StartNotImplemented(_))));
        assert!(matches!(manager.status(), TorRuntimeState::Failed { .. }));
    }

    #[test]
    fn manager_reports_socks_proxy_address() {
        let manager = TorProcessManager::new(TorProcessConfig::system_default());

        assert_eq!(manager.socks_proxy_addr(), "127.0.0.1:9050");
    }

    #[test]
    fn new_circuit_placeholder_does_not_claim_success() {
        let manager = TorProcessManager::new(TorProcessConfig::system_default());
        let result = manager.request_new_circuit_placeholder(NewCircuitRequest::new_identity());

        assert!(result.placeholder_only);
        assert!(!result.succeeded);
        assert!(result.does_not_claim_guaranteed_anonymity());
    }

    #[test]
    fn non_loopback_socks_proxy_is_rejected() {
        let mut config = TorProcessConfig::system_default();
        config.socks_proxy = SocksProxyConfig::new("192.0.2.10", 9050);
        let mut manager = TorProcessManager::new(config);

        assert!(matches!(
            manager.start(),
            Err(TorError::InvalidSocksProxy(_))
        ));
    }
}
