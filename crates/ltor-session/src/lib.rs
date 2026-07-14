use std::fmt::{Display, Formatter};

use ltor_core::{
    load_default_policy, AppConfig, LtorError, LtorResult, DEFAULT_CEF_BACKGROUND_SYNC_ALLOWED,
    DEFAULT_CEF_CACHE_STORAGE_API_ALLOWED, DEFAULT_CEF_CACHE_STORAGE_HANDLER_HOOK_WIRED,
    DEFAULT_CEF_CACHE_STORAGE_PERMISSION_ALLOWS_STORAGE,
    DEFAULT_CEF_CACHE_STORAGE_PERMISSION_DEFAULT,
    DEFAULT_CEF_CACHE_STORAGE_PERMISSION_ENFORCEMENT_MODE,
    DEFAULT_CEF_CACHE_STORAGE_POLICY_PRESENT, DEFAULT_CEF_CLIPBOARD_COPY_COMMAND_ALLOWED,
    DEFAULT_CEF_CLIPBOARD_CUT_COMMAND_ALLOWED, DEFAULT_CEF_CLIPBOARD_HANDLER_HOOK_WIRED,
    DEFAULT_CEF_CLIPBOARD_NATIVE_PERMISSION_PROMPT_ALLOWED,
    DEFAULT_CEF_CLIPBOARD_PASTE_AND_MATCH_STYLE_COMMAND_ALLOWED,
    DEFAULT_CEF_CLIPBOARD_PASTE_COMMAND_ALLOWED, DEFAULT_CEF_CLIPBOARD_PERMISSION_ALLOWS_CLIPBOARD,
    DEFAULT_CEF_CLIPBOARD_PERMISSION_DEFAULT, DEFAULT_CEF_CLIPBOARD_PERMISSION_ENFORCEMENT_MODE,
    DEFAULT_CEF_CLIPBOARD_POLICY_PRESENT, DEFAULT_CEF_CLIPBOARD_READ_ALLOWED,
    DEFAULT_CEF_CLIPBOARD_WRITE_ALLOWED, DEFAULT_CEF_CONTEXT_MENU_COPY_LINK_COMMANDS_ALLOWED,
    DEFAULT_CEF_CONTEXT_MENU_DISPLAY_ALLOWED, DEFAULT_CEF_CONTEXT_MENU_HANDLER_HOOK_WIRED,
    DEFAULT_CEF_CONTEXT_MENU_INSPECT_DEVTOOLS_ALLOWED,
    DEFAULT_CEF_CONTEXT_MENU_NAVIGATION_COMMANDS_ALLOWED,
    DEFAULT_CEF_CONTEXT_MENU_OPEN_NEW_TAB_WINDOW_ALLOWED,
    DEFAULT_CEF_CONTEXT_MENU_PERMISSION_ALLOWS_MENUS, DEFAULT_CEF_CONTEXT_MENU_PERMISSION_DEFAULT,
    DEFAULT_CEF_CONTEXT_MENU_PERMISSION_ENFORCEMENT_MODE, DEFAULT_CEF_CONTEXT_MENU_POLICY_PRESENT,
    DEFAULT_CEF_CONTEXT_MENU_PRINT_VIEW_SOURCE_ALLOWED,
    DEFAULT_CEF_CONTEXT_MENU_SAVE_DOWNLOAD_COMMANDS_ALLOWED,
    DEFAULT_CEF_CONTEXT_MENU_SYSTEM_BROWSER_ALLOWED, DEFAULT_CEF_COOKIE_CLEAR_ALLOWED,
    DEFAULT_CEF_COOKIE_CROSS_SITE_ALLOWED, DEFAULT_CEF_COOKIE_DELETE_ALLOWED,
    DEFAULT_CEF_COOKIE_ENUMERATION_ALLOWED, DEFAULT_CEF_COOKIE_EXPORT_ALLOWED,
    DEFAULT_CEF_COOKIE_HANDLER_HOOK_WIRED, DEFAULT_CEF_COOKIE_IMPORT_ALLOWED,
    DEFAULT_CEF_COOKIE_LOCAL_FILE_READ_ALLOWED, DEFAULT_CEF_COOKIE_LOCAL_FILE_WRITE_ALLOWED,
    DEFAULT_CEF_COOKIE_MANAGER_ACCESS_ALLOWED, DEFAULT_CEF_COOKIE_PERMISSION_ALLOWS_COOKIES,
    DEFAULT_CEF_COOKIE_PERMISSION_DEFAULT, DEFAULT_CEF_COOKIE_PERMISSION_ENFORCEMENT_MODE,
    DEFAULT_CEF_COOKIE_PERSISTENCE_ALLOWED, DEFAULT_CEF_COOKIE_PERSISTENT_ALLOWED,
    DEFAULT_CEF_COOKIE_POLICY_PRESENT, DEFAULT_CEF_COOKIE_READ_ALLOWED,
    DEFAULT_CEF_COOKIE_SAME_SITE_BYPASS_ALLOWED, DEFAULT_CEF_COOKIE_SECURE_DOWNGRADE_ALLOWED,
    DEFAULT_CEF_COOKIE_SESSION_ALLOWED, DEFAULT_CEF_COOKIE_THIRD_PARTY_ALLOWED,
    DEFAULT_CEF_COOKIE_WRITE_ALLOWED, DEFAULT_CEF_DEVTOOLS_DEBUG_UI_ALLOWED,
    DEFAULT_CEF_DEVTOOLS_HANDLER_HOOK_WIRED, DEFAULT_CEF_DEVTOOLS_INSPECT_ELEMENT_ALLOWED,
    DEFAULT_CEF_DEVTOOLS_PERMISSION_ALLOWS_DEVTOOLS, DEFAULT_CEF_DEVTOOLS_PERMISSION_DEFAULT,
    DEFAULT_CEF_DEVTOOLS_PERMISSION_ENFORCEMENT_MODE, DEFAULT_CEF_DEVTOOLS_POLICY_PRESENT,
    DEFAULT_CEF_DEVTOOLS_REMOTE_DEBUGGING_ALLOWED,
    DEFAULT_CEF_DEVTOOLS_REMOTE_DEBUGGING_PORT_EXPOSED, DEFAULT_CEF_DEVTOOLS_SHOW_ALLOWED,
    DEFAULT_CEF_DISK_CACHE_ALLOWED, DEFAULT_CEF_DOM_STORAGE_ALLOWED,
    DEFAULT_CEF_DOWNLOAD_ALLOWS_EXTERNAL_URLS, DEFAULT_CEF_DOWNLOAD_AUTO_OPEN_ALLOWED,
    DEFAULT_CEF_DOWNLOAD_HANDLER_HOOK_WIRED, DEFAULT_CEF_DOWNLOAD_METADATA_PERSISTENCE_ALLOWED,
    DEFAULT_CEF_DOWNLOAD_PERMISSION_ALLOWS_DOWNLOADS, DEFAULT_CEF_DOWNLOAD_PERMISSION_DEFAULT,
    DEFAULT_CEF_DOWNLOAD_PERMISSION_ENFORCEMENT_MODE,
    DEFAULT_CEF_DOWNLOAD_PERMISSION_POLICY_PRESENT, DEFAULT_CEF_DOWNLOAD_POLICY,
    DEFAULT_CEF_DOWNLOAD_SAVE_DIALOG_ALLOWED, DEFAULT_CEF_EXTENSION_BACKGROUND_PAGE_ALLOWED,
    DEFAULT_CEF_EXTENSION_BACKGROUND_WORKER_ALLOWED, DEFAULT_CEF_EXTENSION_CONTENT_SCRIPT_ALLOWED,
    DEFAULT_CEF_EXTENSION_DEVTOOLS_PANEL_ALLOWED, DEFAULT_CEF_EXTENSION_ENUMERATION_ALLOWED,
    DEFAULT_CEF_EXTENSION_EXPORT_ALLOWED, DEFAULT_CEF_EXTENSION_FILE_ACCESS_ALLOWED,
    DEFAULT_CEF_EXTENSION_HANDLER_HOOK_WIRED, DEFAULT_CEF_EXTENSION_IMPORT_ALLOWED,
    DEFAULT_CEF_EXTENSION_INSTALL_ALLOWED, DEFAULT_CEF_EXTENSION_LOAD_ALLOWED,
    DEFAULT_CEF_EXTENSION_LOCAL_FILE_READ_ALLOWED, DEFAULT_CEF_EXTENSION_LOCAL_FILE_WRITE_ALLOWED,
    DEFAULT_CEF_EXTENSION_MANAGEMENT_UI_ALLOWED, DEFAULT_CEF_EXTENSION_NATIVE_MESSAGING_ALLOWED,
    DEFAULT_CEF_EXTENSION_NETWORK_REQUEST_ALLOWED,
    DEFAULT_CEF_EXTENSION_PERMISSION_ALLOWS_EXTENSIONS, DEFAULT_CEF_EXTENSION_PERMISSION_DEFAULT,
    DEFAULT_CEF_EXTENSION_PERMISSION_ENFORCEMENT_MODE,
    DEFAULT_CEF_EXTENSION_PERMISSION_REQUEST_ALLOWED, DEFAULT_CEF_EXTENSION_PERSISTENCE_ALLOWED,
    DEFAULT_CEF_EXTENSION_POLICY_PRESENT, DEFAULT_CEF_EXTENSION_STORAGE_ALLOWED,
    DEFAULT_CEF_EXTENSION_UPDATE_ALLOWED, DEFAULT_CEF_EXTERNAL_PROTOCOL_POLICY,
    DEFAULT_CEF_FILESYSTEM_API_ALLOWED, DEFAULT_CEF_FILE_DIALOG_HANDLER_HOOK_WIRED,
    DEFAULT_CEF_FILE_DIALOG_NATIVE_CHOOSER_ALLOWED, DEFAULT_CEF_FILE_DIALOG_OPEN_DIRECTORY_ALLOWED,
    DEFAULT_CEF_FILE_DIALOG_OPEN_FILE_ALLOWED, DEFAULT_CEF_FILE_DIALOG_OPEN_MULTIPLE_FILES_ALLOWED,
    DEFAULT_CEF_FILE_DIALOG_PERMISSION_ALLOWS_FILE_DIALOGS,
    DEFAULT_CEF_FILE_DIALOG_PERMISSION_DEFAULT,
    DEFAULT_CEF_FILE_DIALOG_PERMISSION_ENFORCEMENT_MODE, DEFAULT_CEF_FILE_DIALOG_POLICY_PRESENT,
    DEFAULT_CEF_FILE_DIALOG_SAVE_FILE_ALLOWED, DEFAULT_CEF_FILE_DIALOG_UPLOAD_FILE_ALLOWED,
    DEFAULT_CEF_HTTP_CACHE_ALLOWED, DEFAULT_CEF_INDEXED_DB_ALLOWED,
    DEFAULT_CEF_JAVASCRIPT_DIALOG_ALERT_ALLOWED,
    DEFAULT_CEF_JAVASCRIPT_DIALOG_BEFOREUNLOAD_ALLOWED,
    DEFAULT_CEF_JAVASCRIPT_DIALOG_CONFIRM_ALLOWED,
    DEFAULT_CEF_JAVASCRIPT_DIALOG_HANDLER_HOOK_WIRED,
    DEFAULT_CEF_JAVASCRIPT_DIALOG_NATIVE_UI_ALLOWED,
    DEFAULT_CEF_JAVASCRIPT_DIALOG_PERMISSION_ALLOWS_DIALOGS,
    DEFAULT_CEF_JAVASCRIPT_DIALOG_PERMISSION_DEFAULT,
    DEFAULT_CEF_JAVASCRIPT_DIALOG_PERMISSION_ENFORCEMENT_MODE,
    DEFAULT_CEF_JAVASCRIPT_DIALOG_POLICY_PRESENT, DEFAULT_CEF_JAVASCRIPT_DIALOG_PROMPT_ALLOWED,
    DEFAULT_CEF_LOCAL_FILE_POLICY, DEFAULT_CEF_LOCAL_STORAGE_ALLOWED,
    DEFAULT_CEF_MEDIA_DEVICE_AUDIO_CAPTURE_ALLOWED, DEFAULT_CEF_MEDIA_DEVICE_CAMERA_ALLOWED,
    DEFAULT_CEF_MEDIA_DEVICE_DISPLAY_CAPTURE_ALLOWED, DEFAULT_CEF_MEDIA_DEVICE_ENUMERATION_ALLOWED,
    DEFAULT_CEF_MEDIA_DEVICE_GET_USER_MEDIA_ALLOWED, DEFAULT_CEF_MEDIA_DEVICE_HANDLER_HOOK_WIRED,
    DEFAULT_CEF_MEDIA_DEVICE_MACOS_PRIVACY_PERMISSIONS_REQUESTED,
    DEFAULT_CEF_MEDIA_DEVICE_MICROPHONE_ALLOWED, DEFAULT_CEF_MEDIA_DEVICE_NATIVE_PROMPT_ALLOWED,
    DEFAULT_CEF_MEDIA_DEVICE_PERMISSION_ALLOWS_MEDIA_DEVICES,
    DEFAULT_CEF_MEDIA_DEVICE_PERMISSION_DEFAULT,
    DEFAULT_CEF_MEDIA_DEVICE_PERMISSION_ENFORCEMENT_MODE, DEFAULT_CEF_MEDIA_DEVICE_POLICY_PRESENT,
    DEFAULT_CEF_MEDIA_DEVICE_SCREEN_CAPTURE_ALLOWED,
    DEFAULT_CEF_MEDIA_DEVICE_VIDEO_CAPTURE_ALLOWED, DEFAULT_CEF_MEMORY_CACHE_PERSISTENCE_ALLOWED,
    DEFAULT_CEF_NAVIGATION_DEFAULT_ACTION, DEFAULT_CEF_NAVIGATION_POLICY_HOOKS_PRESENT,
    DEFAULT_CEF_NOTIFICATION_DISPLAY_ALLOWED, DEFAULT_CEF_OFFLINE_CACHE_ALLOWED,
    DEFAULT_CEF_ORIGIN_STORAGE_ALLOWED, DEFAULT_CEF_PACKED_EXTENSION_LOAD_ALLOWED,
    DEFAULT_CEF_PERIODIC_BACKGROUND_SYNC_ALLOWED, DEFAULT_CEF_PERMISSION_PROMPT_POLICY,
    DEFAULT_CEF_PERMISSION_REQUEST_ALLOWS_PERMISSIONS,
    DEFAULT_CEF_PERMISSION_REQUEST_BACKGROUND_SYNC_ALLOWED,
    DEFAULT_CEF_PERMISSION_REQUEST_BLUETOOTH_ALLOWED,
    DEFAULT_CEF_PERMISSION_REQUEST_CAMERA_ALLOWED, DEFAULT_CEF_PERMISSION_REQUEST_DEFAULT,
    DEFAULT_CEF_PERMISSION_REQUEST_ENFORCEMENT_MODE,
    DEFAULT_CEF_PERMISSION_REQUEST_FULLSCREEN_ALLOWED,
    DEFAULT_CEF_PERMISSION_REQUEST_GEOLOCATION_ALLOWED,
    DEFAULT_CEF_PERMISSION_REQUEST_HANDLER_HOOK_WIRED, DEFAULT_CEF_PERMISSION_REQUEST_HID_ALLOWED,
    DEFAULT_CEF_PERMISSION_REQUEST_IDLE_DETECTION_ALLOWED,
    DEFAULT_CEF_PERMISSION_REQUEST_MEDIA_CAPTURE_ALLOWED,
    DEFAULT_CEF_PERMISSION_REQUEST_MICROPHONE_ALLOWED, DEFAULT_CEF_PERMISSION_REQUEST_MIDI_ALLOWED,
    DEFAULT_CEF_PERMISSION_REQUEST_NATIVE_PROMPT_ALLOWED,
    DEFAULT_CEF_PERMISSION_REQUEST_NOTIFICATIONS_ALLOWED,
    DEFAULT_CEF_PERMISSION_REQUEST_PERSISTENT_STORAGE_ALLOWED,
    DEFAULT_CEF_PERMISSION_REQUEST_POINTER_LOCK_ALLOWED,
    DEFAULT_CEF_PERMISSION_REQUEST_POLICY_PRESENT, DEFAULT_CEF_PERMISSION_REQUEST_SENSORS_ALLOWED,
    DEFAULT_CEF_PERMISSION_REQUEST_SERIAL_ALLOWED, DEFAULT_CEF_POLICY_ALLOWS_EXTERNAL_BROWSING,
    DEFAULT_CEF_POLICY_ENFORCEMENT_MODE, DEFAULT_CEF_POPUP_ALLOWS_EXTERNAL_URLS,
    DEFAULT_CEF_POPUP_HANDLER_HOOK_WIRED, DEFAULT_CEF_POPUP_NEW_TAB_ALLOWED,
    DEFAULT_CEF_POPUP_PERMISSION_ALLOWS_POPUPS, DEFAULT_CEF_POPUP_POLICY,
    DEFAULT_CEF_POPUP_SECONDARY_WINDOW_ALLOWED, DEFAULT_CEF_POPUP_SYSTEM_BROWSER_ALLOWED,
    DEFAULT_CEF_POPUP_TARGET_BLANK_ALLOWED, DEFAULT_CEF_POPUP_WINDOW_PERMISSION_DEFAULT,
    DEFAULT_CEF_POPUP_WINDOW_PERMISSION_ENFORCEMENT_MODE, DEFAULT_CEF_POPUP_WINDOW_POLICY_PRESENT,
    DEFAULT_CEF_PRINTING_DIALOG_ALLOWED, DEFAULT_CEF_PRINTING_FILE_OUTPUT_PATH_ALLOWED,
    DEFAULT_CEF_PRINTING_HANDLER_HOOK_WIRED, DEFAULT_CEF_PRINTING_LOCAL_FILE_OUTPUT_ALLOWED,
    DEFAULT_CEF_PRINTING_NATIVE_PROMPT_ALLOWED, DEFAULT_CEF_PRINTING_PAGE_SETUP_ALLOWED,
    DEFAULT_CEF_PRINTING_PDF_OUTPUT_PATH_ALLOWED, DEFAULT_CEF_PRINTING_PERMISSION_ALLOWS_PRINTING,
    DEFAULT_CEF_PRINTING_PERMISSION_DEFAULT, DEFAULT_CEF_PRINTING_PERMISSION_ENFORCEMENT_MODE,
    DEFAULT_CEF_PRINTING_POLICY_PRESENT, DEFAULT_CEF_PRINTING_PRINT_PREVIEW_ALLOWED,
    DEFAULT_CEF_PRINTING_PRINT_TO_PDF_ALLOWED, DEFAULT_CEF_PRINTING_SILENT_PRINT_ALLOWED,
    DEFAULT_CEF_PRINTING_SYSTEM_PRINTER_ALLOWED, DEFAULT_CEF_PROXY_APPLY_AFTER_LAUNCH,
    DEFAULT_CEF_PROXY_APPLY_BLOCKED_UNTIL_TOR_READY, DEFAULT_CEF_PUSH_NOTIFICATION_ALLOWED,
    DEFAULT_CEF_QUOTA_PERSISTENT_STORAGE_ALLOWED,
    DEFAULT_CEF_REQUEST_RESOURCE_ABOUT_SCHEME_ALLOWED,
    DEFAULT_CEF_REQUEST_RESOURCE_BLOB_SCHEME_ALLOWED,
    DEFAULT_CEF_REQUEST_RESOURCE_CUSTOM_SCHEME_ALLOWED,
    DEFAULT_CEF_REQUEST_RESOURCE_DATA_SCHEME_ALLOWED,
    DEFAULT_CEF_REQUEST_RESOURCE_DIRECT_CLEARNET_ALLOWED,
    DEFAULT_CEF_REQUEST_RESOURCE_EXTERNAL_REQUESTS_ALLOWED,
    DEFAULT_CEF_REQUEST_RESOURCE_FETCH_PERFORMED, DEFAULT_CEF_REQUEST_RESOURCE_FILE_SCHEME_ALLOWED,
    DEFAULT_CEF_REQUEST_RESOURCE_HANDLER_HOOK_WIRED,
    DEFAULT_CEF_REQUEST_RESOURCE_LOCAL_FILE_READ_ALLOWED,
    DEFAULT_CEF_REQUEST_RESOURCE_LOCAL_FILE_WRITE_ALLOWED,
    DEFAULT_CEF_REQUEST_RESOURCE_MIXED_CONTENT_ALLOWED,
    DEFAULT_CEF_REQUEST_RESOURCE_NON_LOCAL_SCHEME_ALLOWED,
    DEFAULT_CEF_REQUEST_RESOURCE_PACKAGED_LOCAL_START_PAGE_ONLY,
    DEFAULT_CEF_REQUEST_RESOURCE_PERMISSION_ALLOWS_EXTERNAL_RESOURCES,
    DEFAULT_CEF_REQUEST_RESOURCE_PERMISSION_DEFAULT,
    DEFAULT_CEF_REQUEST_RESOURCE_PERMISSION_ENFORCEMENT_MODE,
    DEFAULT_CEF_REQUEST_RESOURCE_POLICY_PRESENT,
    DEFAULT_CEF_REQUEST_RESOURCE_REDIRECT_EXTERNAL_ALLOWED,
    DEFAULT_CEF_REQUEST_RESOURCE_SCRIPT_ALLOWED, DEFAULT_CEF_REQUEST_RESOURCE_SUBRESOURCE_ALLOWED,
    DEFAULT_CEF_REQUEST_RESOURCE_THIRD_PARTY_ALLOWED, DEFAULT_CEF_REQUEST_RESOURCE_WEBRTC_ALLOWED,
    DEFAULT_CEF_REQUEST_RESOURCE_WEBSOCKET_ALLOWED, DEFAULT_CEF_REQUEST_RESOURCE_XHR_FETCH_ALLOWED,
    DEFAULT_CEF_RESOURCE_LOAD_POLICY, DEFAULT_CEF_SERVICE_WORKER_ACTIVATION_ALLOWED,
    DEFAULT_CEF_SERVICE_WORKER_CLEAR_ALLOWED, DEFAULT_CEF_SERVICE_WORKER_ENUMERATION_ALLOWED,
    DEFAULT_CEF_SERVICE_WORKER_FETCH_INTERCEPTION_ALLOWED,
    DEFAULT_CEF_SERVICE_WORKER_HANDLER_HOOK_WIRED,
    DEFAULT_CEF_SERVICE_WORKER_LOCAL_FILE_READ_ALLOWED,
    DEFAULT_CEF_SERVICE_WORKER_LOCAL_FILE_WRITE_ALLOWED,
    DEFAULT_CEF_SERVICE_WORKER_PERMISSION_ALLOWS_SERVICE_WORKERS,
    DEFAULT_CEF_SERVICE_WORKER_PERMISSION_DEFAULT,
    DEFAULT_CEF_SERVICE_WORKER_PERMISSION_ENFORCEMENT_MODE,
    DEFAULT_CEF_SERVICE_WORKER_PERSISTENCE_ALLOWED, DEFAULT_CEF_SERVICE_WORKER_POLICY_PRESENT,
    DEFAULT_CEF_SERVICE_WORKER_REGISTRATION_ALLOWED,
    DEFAULT_CEF_SERVICE_WORKER_SCRIPT_LOAD_ALLOWED, DEFAULT_CEF_SERVICE_WORKER_STORAGE_ALLOWED,
    DEFAULT_CEF_SERVICE_WORKER_UNREGISTER_ALLOWED, DEFAULT_CEF_SERVICE_WORKER_UPDATE_ALLOWED,
    DEFAULT_CEF_SESSION_STORAGE_ALLOWED, DEFAULT_CEF_SSL_CERTIFICATE_ERROR_BYPASS_ALLOWED,
    DEFAULT_CEF_SSL_CERTIFICATE_EXCEPTION_ALLOWED, DEFAULT_CEF_SSL_CERTIFICATE_EXPORT_ALLOWED,
    DEFAULT_CEF_SSL_CERTIFICATE_FETCH_ALLOWED, DEFAULT_CEF_SSL_CERTIFICATE_HANDLER_HOOK_WIRED,
    DEFAULT_CEF_SSL_CERTIFICATE_PERMISSION_ALLOWS_BYPASS,
    DEFAULT_CEF_SSL_CERTIFICATE_PERMISSION_DEFAULT,
    DEFAULT_CEF_SSL_CERTIFICATE_PERMISSION_ENFORCEMENT_MODE,
    DEFAULT_CEF_SSL_CERTIFICATE_POLICY_PRESENT, DEFAULT_CEF_SSL_CERTIFICATE_VIEWER_ALLOWED,
    DEFAULT_CEF_SSL_CLIENT_CERTIFICATE_PROMPT_ALLOWED, DEFAULT_CEF_SSL_HSTS_BYPASS_ALLOWED,
    DEFAULT_CEF_SSL_INSECURE_TLS_FALLBACK_ALLOWED, DEFAULT_CEF_SSL_KEYCHAIN_ACCESS_ALLOWED,
    DEFAULT_CEF_SSL_MIXED_CONTENT_BYPASS_ALLOWED, DEFAULT_CEF_SSL_NATIVE_PROMPT_ALLOWED,
    DEFAULT_CEF_SSL_TRUST_STORE_AUTOMATION_ALLOWED, DEFAULT_CEF_STORAGE_BUCKET_ALLOWED,
    DEFAULT_CEF_STORAGE_CLEAR_ALLOWED, DEFAULT_CEF_STORAGE_ENUMERATION_ALLOWED,
    DEFAULT_CEF_STORAGE_LOCAL_FILE_READ_ALLOWED, DEFAULT_CEF_STORAGE_LOCAL_FILE_WRITE_ALLOWED,
    DEFAULT_CEF_STORAGE_PERSISTENCE_ALLOWED, DEFAULT_CEF_THIRD_PARTY_SERVICE_WORKER_ALLOWED,
    DEFAULT_CEF_THIRD_PARTY_STORAGE_ALLOWED,
    DEFAULT_CEF_TOR_OPT_IN_LAUNCH_COMMAND_ENFORCEMENT_MODE,
    DEFAULT_CEF_TOR_OPT_IN_LAUNCH_COMMAND_HANDLER_HOOK_WIRED,
    DEFAULT_CEF_TOR_OPT_IN_LAUNCH_COMMAND_PRESENT, DEFAULT_CEF_TOR_OPT_IN_LAUNCH_ENFORCEMENT_MODE,
    DEFAULT_CEF_TOR_OPT_IN_LAUNCH_HANDLER_HOOK_WIRED, DEFAULT_CEF_TOR_OPT_IN_LAUNCH_PRESENT,
    DEFAULT_CEF_TOR_PROXY_BYPASS_LIST_EMPTY, DEFAULT_CEF_TOR_PROXY_DNS_LEAK_WARNING_PRESENT,
    DEFAULT_CEF_TOR_PROXY_EXTERNAL_BROWSING_BLOCKED_UNTIL_READY,
    DEFAULT_CEF_TOR_PROXY_HANDLER_HOOK_WIRED, DEFAULT_CEF_TOR_PROXY_LIVE_APPLY_ENABLED,
    DEFAULT_CEF_TOR_PROXY_NO_CLEARNET_FALLBACK, DEFAULT_CEF_TOR_PROXY_REQUIRES_TOR_READINESS,
    DEFAULT_CEF_TOR_PROXY_SCHEME, DEFAULT_CEF_TOR_PROXY_SETTINGS_ENFORCEMENT_MODE,
    DEFAULT_CEF_TOR_PROXY_SETTINGS_MODE, DEFAULT_CEF_TOR_PROXY_SETTINGS_PLANNED,
    DEFAULT_CEF_TOR_PROXY_SETTINGS_PRESENT, DEFAULT_CEF_TOR_PROXY_SETTINGS_STATE,
    DEFAULT_CEF_TOR_PROXY_SOCKS_HOST, DEFAULT_CEF_TOR_PROXY_SOCKS_PORT,
    DEFAULT_CEF_TOR_READINESS_GATE_ENFORCEMENT_MODE,
    DEFAULT_CEF_TOR_READINESS_GATE_HANDLER_HOOK_WIRED, DEFAULT_CEF_TOR_READINESS_GATE_PRESENT,
    DEFAULT_CEF_UNPACKED_EXTENSION_LOAD_ALLOWED, DEFAULT_CEF_WEB_SQL_ALLOWED,
    DEFAULT_CLEARNET_FALLBACK_ALLOWED, DEFAULT_EXTERNAL_NAVIGATION_BLOCKED_UNTIL_TOR_READY,
    DEFAULT_NETWORK_VALIDATION_PERFORMED, DEFAULT_PROXY_BYPASS_ALLOWED, DEFAULT_TOR_BINARY_BUNDLED,
    DEFAULT_TOR_BINARY_PATH_CONFIGURED, DEFAULT_TOR_CONTROL_PORT_LABEL,
    DEFAULT_TOR_CONTROL_PORT_USED, DEFAULT_TOR_LAUNCH_NETWORK_VALIDATION_PERFORMED,
    DEFAULT_TOR_LAUNCH_UNLOCKS_EXTERNAL_BROWSING, DEFAULT_TOR_LOCAL_LAUNCH_ENABLED_BY_DEFAULT,
    DEFAULT_TOR_LOCAL_LAUNCH_MANUAL_VALIDATION_ONLY,
    DEFAULT_TOR_LOCAL_LAUNCH_REQUIRES_EXPLICIT_OPT_IN, DEFAULT_TOR_LOCAL_LAUNCH_SCAFFOLD_ENABLED,
    DEFAULT_TOR_LOCAL_LAUNCH_STATE, DEFAULT_TOR_OPT_IN_LAUNCH_APPLIES_CEF_PROXY,
    DEFAULT_TOR_OPT_IN_LAUNCH_COMMAND_ENABLED_BY_DEFAULT,
    DEFAULT_TOR_OPT_IN_LAUNCH_COMMAND_SCAFFOLD_ENABLED, DEFAULT_TOR_OPT_IN_LAUNCH_COMMAND_STATE,
    DEFAULT_TOR_OPT_IN_LAUNCH_CONNECT_ATTEMPTED, DEFAULT_TOR_OPT_IN_LAUNCH_CONTROL_PORT_USED,
    DEFAULT_TOR_OPT_IN_LAUNCH_MANUAL_VALIDATION_ONLY,
    DEFAULT_TOR_OPT_IN_LAUNCH_NETWORK_VALIDATION_PERFORMED,
    DEFAULT_TOR_OPT_IN_LAUNCH_REQUIRES_EXPLICIT_ENV, DEFAULT_TOR_OPT_IN_LAUNCH_SPAWN_ATTEMPTED,
    DEFAULT_TOR_OPT_IN_LAUNCH_UNLOCKS_EXTERNAL_BROWSING, DEFAULT_TOR_PROCESS_SUPERVISION_LIVE,
    DEFAULT_TOR_READINESS_CURRENT_STATE, DEFAULT_TOR_READINESS_GATE_ENABLED,
    DEFAULT_TOR_READINESS_MANUAL_VALIDATION_REQUIRED, DEFAULT_TOR_READINESS_REQUIRED_FOR_CEF_PROXY,
    DEFAULT_TOR_READINESS_REQUIRED_FOR_EXTERNAL_BROWSING, DEFAULT_TOR_SPAWN_ATTEMPTED,
};
use ltor_isolation_policy::{IsolationPolicy, NewIdentityIsolationPlan};
use ltor_storage_policy::{StoragePolicy, StorageScope, WipePlan, WipeResult};
use ltor_tor::{
    detect_passive_tor_configuration, plan_cef_external_browsing_tor_gated_unlock,
    plan_cef_proxy_apply_dry_run_report, plan_cef_proxy_apply_opt_in_manual_path,
    plan_cef_proxy_apply_readiness_guard, plan_cef_tor_proxy_apply_gated_live_readiness,
    plan_macos_private_alpha_tor_enabled_package,
    plan_private_alpha_local_package_manual_validation,
    plan_private_alpha_network_leak_manual_validation, plan_private_alpha_tor_browsing_smoke_test,
    plan_private_alpha_tor_runtime_safety_review, plan_tor_opt_in_launch_command,
    plan_tor_opt_in_local_launch, plan_tor_readiness_gated_runtime,
    plan_tor_runtime_local_binary_detection, plan_tor_runtime_manual_launch_dry_run_report,
    plan_tor_runtime_manual_launch_opt_in_wire_up, plan_tor_runtime_manual_validation,
    plan_tor_runtime_opt_in_launch_execution_gate, plan_tor_runtime_opt_in_process_supervision,
    plan_tor_runtime_private_alpha_bootstrap_progress_parser,
    plan_tor_runtime_private_alpha_launch_plan_review,
    plan_tor_runtime_private_alpha_live_bootstrap_readiness,
    plan_tor_runtime_private_alpha_live_launch_manual_validation,
    plan_tor_runtime_private_alpha_live_output_capture,
    plan_tor_runtime_private_alpha_live_process_handle_capture,
    plan_tor_runtime_private_alpha_live_shutdown_cleanup,
    plan_tor_runtime_private_alpha_live_spawn_execution_implementation,
    plan_tor_runtime_private_alpha_live_spawn_execution_opt_in,
    plan_tor_runtime_private_alpha_live_spawn_implementation_gate,
    plan_tor_runtime_private_alpha_live_spawn_planning,
    plan_tor_runtime_private_alpha_local_execution_design,
    plan_tor_runtime_private_alpha_local_execution_gate,
    plan_tor_runtime_private_alpha_local_process_spawn_opt_in,
    plan_tor_runtime_private_alpha_local_spawn_actual_opt_in_scaffold,
    plan_tor_runtime_private_alpha_local_spawn_dry_run,
    plan_tor_runtime_private_alpha_local_spawn_final_manual_review,
    plan_tor_runtime_private_alpha_local_spawn_live_code_review,
    plan_tor_runtime_private_alpha_local_spawn_live_guard_review,
    plan_tor_runtime_private_alpha_local_spawn_manual_command,
    plan_tor_runtime_private_alpha_local_spawn_manual_command_review,
    plan_tor_runtime_private_alpha_local_spawn_opt_in_implementation,
    plan_tor_runtime_private_alpha_local_spawn_preflight_checks,
    plan_tor_runtime_private_alpha_process_handle_lifecycle,
    plan_tor_runtime_private_alpha_readiness_from_bootstrap,
    plan_tor_runtime_private_alpha_shutdown_cleanup,
    plan_tor_runtime_private_alpha_stdout_stderr_capture,
    plan_tor_runtime_private_alpha_tor_bootstrap_attempt_harness_scaffold,
    plan_tor_runtime_private_alpha_tor_bootstrap_live_enable_scaffold,
    plan_tor_runtime_private_alpha_tor_bootstrap_live_run_command_scaffold,
    plan_tor_runtime_private_alpha_tor_bootstrap_live_run_execution_scaffold,
    plan_tor_runtime_private_alpha_tor_bootstrap_output_capture_scaffold,
    plan_tor_runtime_private_alpha_tor_daemon_lifecycle_scaffold,
    plan_tor_runtime_private_alpha_tor_daemon_shutdown_cleanup_scaffold,
    plan_tor_runtime_readiness_from_local_process, plan_tor_runtime_readiness_status,
    resolve_passive_bootstrap_readiness, supervision_diagnostics_from_manager,
    CefExternalBrowsingTorGatedUnlockDiagnostics, CefProxyApplyDryRunReportDiagnostics,
    CefProxyApplyOptInManualPathDiagnostics, CefProxyApplyReadinessGuardDiagnostics,
    CefTorProxyApplyGatedLiveReadinessDiagnostics, CefTorProxyPlanningDiagnostics,
    MacosPrivateAlphaTorEnabledPackageDiagnostics, NewCircuitRequest, NewCircuitResult,
    PrivateAlphaLocalPackageManualValidationDiagnostics,
    PrivateAlphaNetworkLeakManualValidationDiagnostics,
    PrivateAlphaTorBrowsingSmokeTestDiagnostics, PrivateAlphaTorRuntimeSafetyReviewDiagnostics,
    TorBootstrapReadinessDiagnostics, TorDetectionDiagnostics, TorOptInLaunchCommandDiagnostics,
    TorOptInLocalLaunchDiagnostics, TorProcessConfig, TorProcessManager,
    TorReadinessGatedRuntimeDiagnostics, TorRuntimeLocalBinaryDetectionDiagnostics,
    TorRuntimeManualLaunchDryRunReportDiagnostics, TorRuntimeManualLaunchOptInWireUpDiagnostics,
    TorRuntimeManualValidationPlanDiagnostics, TorRuntimeOptInLaunchExecutionGateDiagnostics,
    TorRuntimeOptInProcessSupervisionDiagnostics,
    TorRuntimePrivateAlphaBootstrapProgressParserDiagnostics,
    TorRuntimePrivateAlphaLaunchPlanReviewDiagnostics,
    TorRuntimePrivateAlphaLiveBootstrapReadinessDiagnostics,
    TorRuntimePrivateAlphaLiveLaunchManualValidationDiagnostics,
    TorRuntimePrivateAlphaLiveOutputCaptureDiagnostics,
    TorRuntimePrivateAlphaLiveProcessHandleCaptureDiagnostics,
    TorRuntimePrivateAlphaLiveShutdownCleanupDiagnostics,
    TorRuntimePrivateAlphaLiveSpawnExecutionImplementationDiagnostics,
    TorRuntimePrivateAlphaLiveSpawnExecutionOptInDiagnostics,
    TorRuntimePrivateAlphaLiveSpawnImplementationGateDiagnostics,
    TorRuntimePrivateAlphaLiveSpawnPlanningDiagnostics,
    TorRuntimePrivateAlphaLocalExecutionDesignDiagnostics,
    TorRuntimePrivateAlphaLocalExecutionGateDiagnostics,
    TorRuntimePrivateAlphaLocalProcessSpawnOptInDiagnostics,
    TorRuntimePrivateAlphaLocalSpawnActualOptInScaffoldDiagnostics,
    TorRuntimePrivateAlphaLocalSpawnDryRunDiagnostics,
    TorRuntimePrivateAlphaLocalSpawnFinalManualReviewDiagnostics,
    TorRuntimePrivateAlphaLocalSpawnLiveCodeReviewDiagnostics,
    TorRuntimePrivateAlphaLocalSpawnLiveGuardReviewDiagnostics,
    TorRuntimePrivateAlphaLocalSpawnManualCommandDiagnostics,
    TorRuntimePrivateAlphaLocalSpawnManualCommandReviewDiagnostics,
    TorRuntimePrivateAlphaLocalSpawnOptInImplementationDiagnostics,
    TorRuntimePrivateAlphaLocalSpawnPreflightChecksDiagnostics,
    TorRuntimePrivateAlphaProcessHandleLifecycleDiagnostics,
    TorRuntimePrivateAlphaReadinessFromBootstrapDiagnostics,
    TorRuntimePrivateAlphaShutdownCleanupDiagnostics,
    TorRuntimePrivateAlphaStdoutStderrCaptureDiagnostics,
    TorRuntimePrivateAlphaTorBootstrapAttemptHarnessScaffoldDiagnostics,
    TorRuntimePrivateAlphaTorBootstrapLiveEnableScaffoldDiagnostics,
    TorRuntimePrivateAlphaTorBootstrapLiveRunCommandScaffoldDiagnostics,
    TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionScaffoldDiagnostics,
    TorRuntimePrivateAlphaTorBootstrapOutputCaptureScaffoldDiagnostics,
    TorRuntimePrivateAlphaTorDaemonLifecycleScaffoldDiagnostics,
    TorRuntimePrivateAlphaTorDaemonShutdownCleanupScaffoldDiagnostics,
    TorRuntimeReadinessFromLocalProcessDiagnostics, TorRuntimeReadinessStatusDiagnostics,
    TorSupervisionDiagnostics,
};

pub mod new_identity;

pub use new_identity::{
    NewIdentityError, NewIdentityPlan, NewIdentityPlanner, NewIdentityRequest, NewIdentityResult,
    NewIdentityState, NewIdentityStep, NEW_IDENTITY_DISCLAIMER,
};

/// Locked CEF navigation/policy hook diagnostics (scaffold only).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CefNavigationPolicyDiagnostics {
    pub cef_navigation_policy_hooks_present: bool,
    pub cef_navigation_default_action: &'static str,
    pub cef_resource_load_policy: &'static str,
    pub cef_popup_policy: &'static str,
    pub cef_download_policy: &'static str,
    pub cef_external_protocol_policy: &'static str,
    pub cef_permission_prompt_policy: &'static str,
    pub cef_local_file_policy: &'static str,
    pub cef_policy_enforcement_mode: &'static str,
    pub cef_policy_allows_external_browsing: bool,
}

impl CefNavigationPolicyDiagnostics {
    pub fn locked_scaffold_defaults() -> Self {
        Self {
            cef_navigation_policy_hooks_present: DEFAULT_CEF_NAVIGATION_POLICY_HOOKS_PRESENT,
            cef_navigation_default_action: DEFAULT_CEF_NAVIGATION_DEFAULT_ACTION,
            cef_resource_load_policy: DEFAULT_CEF_RESOURCE_LOAD_POLICY,
            cef_popup_policy: DEFAULT_CEF_POPUP_POLICY,
            cef_download_policy: DEFAULT_CEF_DOWNLOAD_POLICY,
            cef_external_protocol_policy: DEFAULT_CEF_EXTERNAL_PROTOCOL_POLICY,
            cef_permission_prompt_policy: DEFAULT_CEF_PERMISSION_PROMPT_POLICY,
            cef_local_file_policy: DEFAULT_CEF_LOCAL_FILE_POLICY,
            cef_policy_enforcement_mode: DEFAULT_CEF_POLICY_ENFORCEMENT_MODE,
            cef_policy_allows_external_browsing: DEFAULT_CEF_POLICY_ALLOWS_EXTERNAL_BROWSING,
        }
    }

    pub fn keeps_external_browsing_locked(&self) -> bool {
        !self.cef_policy_allows_external_browsing
            && self.cef_navigation_default_action == "block_external_until_tor_ready"
            && self.cef_resource_load_policy == "block_external_until_tor_ready"
            && self.cef_popup_policy == "block"
            && self.cef_download_policy == "block"
            && self.cef_external_protocol_policy == "block"
            && self.cef_permission_prompt_policy == "deny"
            && self.cef_policy_enforcement_mode == "locked_scaffold"
    }

    pub fn allows_packaged_start_page_only(&self) -> bool {
        self.cef_local_file_policy == "allow_packaged_start_page_only"
    }
}

/// Locked CEF download permission policy diagnostics (scaffold only).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CefDownloadPermissionDiagnostics {
    pub cef_download_permission_policy_present: bool,
    pub cef_download_permission_default: &'static str,
    pub cef_download_permission_enforcement_mode: &'static str,
    pub cef_download_handler_hook_wired: bool,
    pub cef_download_save_dialog_allowed: bool,
    pub cef_download_auto_open_allowed: bool,
    pub cef_download_metadata_persistence_allowed: bool,
    pub cef_download_allows_external_urls: bool,
    pub cef_download_permission_allows_downloads: bool,
}

impl CefDownloadPermissionDiagnostics {
    pub fn locked_scaffold_defaults() -> Self {
        Self {
            cef_download_permission_policy_present: DEFAULT_CEF_DOWNLOAD_PERMISSION_POLICY_PRESENT,
            cef_download_permission_default: DEFAULT_CEF_DOWNLOAD_PERMISSION_DEFAULT,
            cef_download_permission_enforcement_mode:
                DEFAULT_CEF_DOWNLOAD_PERMISSION_ENFORCEMENT_MODE,
            cef_download_handler_hook_wired: DEFAULT_CEF_DOWNLOAD_HANDLER_HOOK_WIRED,
            cef_download_save_dialog_allowed: DEFAULT_CEF_DOWNLOAD_SAVE_DIALOG_ALLOWED,
            cef_download_auto_open_allowed: DEFAULT_CEF_DOWNLOAD_AUTO_OPEN_ALLOWED,
            cef_download_metadata_persistence_allowed:
                DEFAULT_CEF_DOWNLOAD_METADATA_PERSISTENCE_ALLOWED,
            cef_download_allows_external_urls: DEFAULT_CEF_DOWNLOAD_ALLOWS_EXTERNAL_URLS,
            cef_download_permission_allows_downloads:
                DEFAULT_CEF_DOWNLOAD_PERMISSION_ALLOWS_DOWNLOADS,
        }
    }

    pub fn denies_downloads_by_default(&self) -> bool {
        self.cef_download_permission_policy_present
            && self.cef_download_permission_default == "deny"
            && self.cef_download_permission_enforcement_mode == "locked_scaffold"
            && !self.cef_download_handler_hook_wired
            && !self.cef_download_save_dialog_allowed
            && !self.cef_download_auto_open_allowed
            && !self.cef_download_metadata_persistence_allowed
            && !self.cef_download_allows_external_urls
            && !self.cef_download_permission_allows_downloads
    }
}

/// Locked CEF popup/new-window permission policy diagnostics (scaffold only).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CefPopupWindowPolicyDiagnostics {
    pub cef_popup_window_policy_present: bool,
    pub cef_popup_window_permission_default: &'static str,
    pub cef_popup_window_permission_enforcement_mode: &'static str,
    pub cef_popup_handler_hook_wired: bool,
    pub cef_popup_new_tab_allowed: bool,
    pub cef_popup_target_blank_allowed: bool,
    pub cef_popup_secondary_window_allowed: bool,
    pub cef_popup_system_browser_allowed: bool,
    pub cef_popup_allows_external_urls: bool,
    pub cef_popup_permission_allows_popups: bool,
}

impl CefPopupWindowPolicyDiagnostics {
    pub fn locked_scaffold_defaults() -> Self {
        Self {
            cef_popup_window_policy_present: DEFAULT_CEF_POPUP_WINDOW_POLICY_PRESENT,
            cef_popup_window_permission_default: DEFAULT_CEF_POPUP_WINDOW_PERMISSION_DEFAULT,
            cef_popup_window_permission_enforcement_mode:
                DEFAULT_CEF_POPUP_WINDOW_PERMISSION_ENFORCEMENT_MODE,
            cef_popup_handler_hook_wired: DEFAULT_CEF_POPUP_HANDLER_HOOK_WIRED,
            cef_popup_new_tab_allowed: DEFAULT_CEF_POPUP_NEW_TAB_ALLOWED,
            cef_popup_target_blank_allowed: DEFAULT_CEF_POPUP_TARGET_BLANK_ALLOWED,
            cef_popup_secondary_window_allowed: DEFAULT_CEF_POPUP_SECONDARY_WINDOW_ALLOWED,
            cef_popup_system_browser_allowed: DEFAULT_CEF_POPUP_SYSTEM_BROWSER_ALLOWED,
            cef_popup_allows_external_urls: DEFAULT_CEF_POPUP_ALLOWS_EXTERNAL_URLS,
            cef_popup_permission_allows_popups: DEFAULT_CEF_POPUP_PERMISSION_ALLOWS_POPUPS,
        }
    }

    pub fn denies_popups_by_default(&self) -> bool {
        self.cef_popup_window_policy_present
            && self.cef_popup_window_permission_default == "deny"
            && self.cef_popup_window_permission_enforcement_mode == "locked_scaffold"
            && !self.cef_popup_handler_hook_wired
            && !self.cef_popup_new_tab_allowed
            && !self.cef_popup_target_blank_allowed
            && !self.cef_popup_secondary_window_allowed
            && !self.cef_popup_system_browser_allowed
            && !self.cef_popup_allows_external_urls
            && !self.cef_popup_permission_allows_popups
    }
}

/// Locked CEF JavaScript dialog permission policy diagnostics (scaffold only).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CefJavascriptDialogPolicyDiagnostics {
    pub cef_javascript_dialog_policy_present: bool,
    pub cef_javascript_dialog_permission_default: &'static str,
    pub cef_javascript_dialog_permission_enforcement_mode: &'static str,
    pub cef_javascript_dialog_handler_hook_wired: bool,
    pub cef_javascript_dialog_alert_allowed: bool,
    pub cef_javascript_dialog_confirm_allowed: bool,
    pub cef_javascript_dialog_prompt_allowed: bool,
    pub cef_javascript_dialog_beforeunload_allowed: bool,
    pub cef_javascript_dialog_native_ui_allowed: bool,
    pub cef_javascript_dialog_permission_allows_dialogs: bool,
}

impl CefJavascriptDialogPolicyDiagnostics {
    pub fn locked_scaffold_defaults() -> Self {
        Self {
            cef_javascript_dialog_policy_present: DEFAULT_CEF_JAVASCRIPT_DIALOG_POLICY_PRESENT,
            cef_javascript_dialog_permission_default:
                DEFAULT_CEF_JAVASCRIPT_DIALOG_PERMISSION_DEFAULT,
            cef_javascript_dialog_permission_enforcement_mode:
                DEFAULT_CEF_JAVASCRIPT_DIALOG_PERMISSION_ENFORCEMENT_MODE,
            cef_javascript_dialog_handler_hook_wired:
                DEFAULT_CEF_JAVASCRIPT_DIALOG_HANDLER_HOOK_WIRED,
            cef_javascript_dialog_alert_allowed: DEFAULT_CEF_JAVASCRIPT_DIALOG_ALERT_ALLOWED,
            cef_javascript_dialog_confirm_allowed: DEFAULT_CEF_JAVASCRIPT_DIALOG_CONFIRM_ALLOWED,
            cef_javascript_dialog_prompt_allowed: DEFAULT_CEF_JAVASCRIPT_DIALOG_PROMPT_ALLOWED,
            cef_javascript_dialog_beforeunload_allowed:
                DEFAULT_CEF_JAVASCRIPT_DIALOG_BEFOREUNLOAD_ALLOWED,
            cef_javascript_dialog_native_ui_allowed:
                DEFAULT_CEF_JAVASCRIPT_DIALOG_NATIVE_UI_ALLOWED,
            cef_javascript_dialog_permission_allows_dialogs:
                DEFAULT_CEF_JAVASCRIPT_DIALOG_PERMISSION_ALLOWS_DIALOGS,
        }
    }

    pub fn denies_javascript_dialogs_by_default(&self) -> bool {
        self.cef_javascript_dialog_policy_present
            && self.cef_javascript_dialog_permission_default == "auto_dismiss"
            && self.cef_javascript_dialog_permission_enforcement_mode == "locked_scaffold"
            && !self.cef_javascript_dialog_handler_hook_wired
            && !self.cef_javascript_dialog_alert_allowed
            && !self.cef_javascript_dialog_confirm_allowed
            && !self.cef_javascript_dialog_prompt_allowed
            && !self.cef_javascript_dialog_beforeunload_allowed
            && !self.cef_javascript_dialog_native_ui_allowed
            && !self.cef_javascript_dialog_permission_allows_dialogs
    }
}

/// Locked CEF context menu permission policy diagnostics (scaffold only).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CefContextMenuPolicyDiagnostics {
    pub cef_context_menu_policy_present: bool,
    pub cef_context_menu_permission_default: &'static str,
    pub cef_context_menu_permission_enforcement_mode: &'static str,
    pub cef_context_menu_handler_hook_wired: bool,
    pub cef_context_menu_display_allowed: bool,
    pub cef_context_menu_navigation_commands_allowed: bool,
    pub cef_context_menu_save_download_commands_allowed: bool,
    pub cef_context_menu_copy_link_commands_allowed: bool,
    pub cef_context_menu_inspect_devtools_allowed: bool,
    pub cef_context_menu_print_view_source_allowed: bool,
    pub cef_context_menu_open_new_tab_window_allowed: bool,
    pub cef_context_menu_system_browser_allowed: bool,
    pub cef_context_menu_permission_allows_menus: bool,
}

impl CefContextMenuPolicyDiagnostics {
    pub fn locked_scaffold_defaults() -> Self {
        Self {
            cef_context_menu_policy_present: DEFAULT_CEF_CONTEXT_MENU_POLICY_PRESENT,
            cef_context_menu_permission_default: DEFAULT_CEF_CONTEXT_MENU_PERMISSION_DEFAULT,
            cef_context_menu_permission_enforcement_mode:
                DEFAULT_CEF_CONTEXT_MENU_PERMISSION_ENFORCEMENT_MODE,
            cef_context_menu_handler_hook_wired: DEFAULT_CEF_CONTEXT_MENU_HANDLER_HOOK_WIRED,
            cef_context_menu_display_allowed: DEFAULT_CEF_CONTEXT_MENU_DISPLAY_ALLOWED,
            cef_context_menu_navigation_commands_allowed:
                DEFAULT_CEF_CONTEXT_MENU_NAVIGATION_COMMANDS_ALLOWED,
            cef_context_menu_save_download_commands_allowed:
                DEFAULT_CEF_CONTEXT_MENU_SAVE_DOWNLOAD_COMMANDS_ALLOWED,
            cef_context_menu_copy_link_commands_allowed:
                DEFAULT_CEF_CONTEXT_MENU_COPY_LINK_COMMANDS_ALLOWED,
            cef_context_menu_inspect_devtools_allowed:
                DEFAULT_CEF_CONTEXT_MENU_INSPECT_DEVTOOLS_ALLOWED,
            cef_context_menu_print_view_source_allowed:
                DEFAULT_CEF_CONTEXT_MENU_PRINT_VIEW_SOURCE_ALLOWED,
            cef_context_menu_open_new_tab_window_allowed:
                DEFAULT_CEF_CONTEXT_MENU_OPEN_NEW_TAB_WINDOW_ALLOWED,
            cef_context_menu_system_browser_allowed:
                DEFAULT_CEF_CONTEXT_MENU_SYSTEM_BROWSER_ALLOWED,
            cef_context_menu_permission_allows_menus:
                DEFAULT_CEF_CONTEXT_MENU_PERMISSION_ALLOWS_MENUS,
        }
    }

    pub fn suppresses_context_menus_by_default(&self) -> bool {
        self.cef_context_menu_policy_present
            && self.cef_context_menu_permission_default == "suppress"
            && self.cef_context_menu_permission_enforcement_mode == "locked_scaffold"
            && !self.cef_context_menu_handler_hook_wired
            && !self.cef_context_menu_display_allowed
            && !self.cef_context_menu_navigation_commands_allowed
            && !self.cef_context_menu_save_download_commands_allowed
            && !self.cef_context_menu_copy_link_commands_allowed
            && !self.cef_context_menu_inspect_devtools_allowed
            && !self.cef_context_menu_print_view_source_allowed
            && !self.cef_context_menu_open_new_tab_window_allowed
            && !self.cef_context_menu_system_browser_allowed
            && !self.cef_context_menu_permission_allows_menus
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CefDevtoolsPolicyDiagnostics {
    pub cef_devtools_policy_present: bool,
    pub cef_devtools_permission_default: &'static str,
    pub cef_devtools_permission_enforcement_mode: &'static str,
    pub cef_devtools_handler_hook_wired: bool,
    pub cef_devtools_show_allowed: bool,
    pub cef_devtools_inspect_element_allowed: bool,
    pub cef_devtools_remote_debugging_allowed: bool,
    pub cef_devtools_debug_ui_allowed: bool,
    pub cef_devtools_remote_debugging_port_exposed: bool,
    pub cef_devtools_permission_allows_devtools: bool,
}

impl CefDevtoolsPolicyDiagnostics {
    pub fn locked_scaffold_defaults() -> Self {
        Self {
            cef_devtools_policy_present: DEFAULT_CEF_DEVTOOLS_POLICY_PRESENT,
            cef_devtools_permission_default: DEFAULT_CEF_DEVTOOLS_PERMISSION_DEFAULT,
            cef_devtools_permission_enforcement_mode:
                DEFAULT_CEF_DEVTOOLS_PERMISSION_ENFORCEMENT_MODE,
            cef_devtools_handler_hook_wired: DEFAULT_CEF_DEVTOOLS_HANDLER_HOOK_WIRED,
            cef_devtools_show_allowed: DEFAULT_CEF_DEVTOOLS_SHOW_ALLOWED,
            cef_devtools_inspect_element_allowed: DEFAULT_CEF_DEVTOOLS_INSPECT_ELEMENT_ALLOWED,
            cef_devtools_remote_debugging_allowed: DEFAULT_CEF_DEVTOOLS_REMOTE_DEBUGGING_ALLOWED,
            cef_devtools_debug_ui_allowed: DEFAULT_CEF_DEVTOOLS_DEBUG_UI_ALLOWED,
            cef_devtools_remote_debugging_port_exposed:
                DEFAULT_CEF_DEVTOOLS_REMOTE_DEBUGGING_PORT_EXPOSED,
            cef_devtools_permission_allows_devtools:
                DEFAULT_CEF_DEVTOOLS_PERMISSION_ALLOWS_DEVTOOLS,
        }
    }

    pub fn denies_devtools_by_default(&self) -> bool {
        self.cef_devtools_policy_present
            && self.cef_devtools_permission_default == "deny"
            && self.cef_devtools_permission_enforcement_mode == "locked_scaffold"
            && !self.cef_devtools_handler_hook_wired
            && !self.cef_devtools_show_allowed
            && !self.cef_devtools_inspect_element_allowed
            && !self.cef_devtools_remote_debugging_allowed
            && !self.cef_devtools_debug_ui_allowed
            && !self.cef_devtools_remote_debugging_port_exposed
            && !self.cef_devtools_permission_allows_devtools
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CefClipboardPolicyDiagnostics {
    pub cef_clipboard_policy_present: bool,
    pub cef_clipboard_permission_default: &'static str,
    pub cef_clipboard_permission_enforcement_mode: &'static str,
    pub cef_clipboard_handler_hook_wired: bool,
    pub cef_clipboard_read_allowed: bool,
    pub cef_clipboard_write_allowed: bool,
    pub cef_clipboard_copy_command_allowed: bool,
    pub cef_clipboard_cut_command_allowed: bool,
    pub cef_clipboard_paste_command_allowed: bool,
    pub cef_clipboard_paste_and_match_style_command_allowed: bool,
    pub cef_clipboard_native_permission_prompt_allowed: bool,
    pub cef_clipboard_permission_allows_clipboard: bool,
}

impl CefClipboardPolicyDiagnostics {
    pub fn locked_scaffold_defaults() -> Self {
        Self {
            cef_clipboard_policy_present: DEFAULT_CEF_CLIPBOARD_POLICY_PRESENT,
            cef_clipboard_permission_default: DEFAULT_CEF_CLIPBOARD_PERMISSION_DEFAULT,
            cef_clipboard_permission_enforcement_mode:
                DEFAULT_CEF_CLIPBOARD_PERMISSION_ENFORCEMENT_MODE,
            cef_clipboard_handler_hook_wired: DEFAULT_CEF_CLIPBOARD_HANDLER_HOOK_WIRED,
            cef_clipboard_read_allowed: DEFAULT_CEF_CLIPBOARD_READ_ALLOWED,
            cef_clipboard_write_allowed: DEFAULT_CEF_CLIPBOARD_WRITE_ALLOWED,
            cef_clipboard_copy_command_allowed: DEFAULT_CEF_CLIPBOARD_COPY_COMMAND_ALLOWED,
            cef_clipboard_cut_command_allowed: DEFAULT_CEF_CLIPBOARD_CUT_COMMAND_ALLOWED,
            cef_clipboard_paste_command_allowed: DEFAULT_CEF_CLIPBOARD_PASTE_COMMAND_ALLOWED,
            cef_clipboard_paste_and_match_style_command_allowed:
                DEFAULT_CEF_CLIPBOARD_PASTE_AND_MATCH_STYLE_COMMAND_ALLOWED,
            cef_clipboard_native_permission_prompt_allowed:
                DEFAULT_CEF_CLIPBOARD_NATIVE_PERMISSION_PROMPT_ALLOWED,
            cef_clipboard_permission_allows_clipboard:
                DEFAULT_CEF_CLIPBOARD_PERMISSION_ALLOWS_CLIPBOARD,
        }
    }

    pub fn denies_clipboard_by_default(&self) -> bool {
        self.cef_clipboard_policy_present
            && self.cef_clipboard_permission_default == "deny"
            && self.cef_clipboard_permission_enforcement_mode == "locked_scaffold"
            && !self.cef_clipboard_handler_hook_wired
            && !self.cef_clipboard_read_allowed
            && !self.cef_clipboard_write_allowed
            && !self.cef_clipboard_copy_command_allowed
            && !self.cef_clipboard_cut_command_allowed
            && !self.cef_clipboard_paste_command_allowed
            && !self.cef_clipboard_paste_and_match_style_command_allowed
            && !self.cef_clipboard_native_permission_prompt_allowed
            && !self.cef_clipboard_permission_allows_clipboard
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CefFileDialogPolicyDiagnostics {
    pub cef_file_dialog_policy_present: bool,
    pub cef_file_dialog_permission_default: &'static str,
    pub cef_file_dialog_permission_enforcement_mode: &'static str,
    pub cef_file_dialog_handler_hook_wired: bool,
    pub cef_file_dialog_open_file_allowed: bool,
    pub cef_file_dialog_open_multiple_files_allowed: bool,
    pub cef_file_dialog_open_directory_allowed: bool,
    pub cef_file_dialog_save_file_allowed: bool,
    pub cef_file_dialog_upload_file_allowed: bool,
    pub cef_file_dialog_native_chooser_allowed: bool,
    pub cef_file_dialog_permission_allows_file_dialogs: bool,
}

impl CefFileDialogPolicyDiagnostics {
    pub fn locked_scaffold_defaults() -> Self {
        Self {
            cef_file_dialog_policy_present: DEFAULT_CEF_FILE_DIALOG_POLICY_PRESENT,
            cef_file_dialog_permission_default: DEFAULT_CEF_FILE_DIALOG_PERMISSION_DEFAULT,
            cef_file_dialog_permission_enforcement_mode:
                DEFAULT_CEF_FILE_DIALOG_PERMISSION_ENFORCEMENT_MODE,
            cef_file_dialog_handler_hook_wired: DEFAULT_CEF_FILE_DIALOG_HANDLER_HOOK_WIRED,
            cef_file_dialog_open_file_allowed: DEFAULT_CEF_FILE_DIALOG_OPEN_FILE_ALLOWED,
            cef_file_dialog_open_multiple_files_allowed:
                DEFAULT_CEF_FILE_DIALOG_OPEN_MULTIPLE_FILES_ALLOWED,
            cef_file_dialog_open_directory_allowed: DEFAULT_CEF_FILE_DIALOG_OPEN_DIRECTORY_ALLOWED,
            cef_file_dialog_save_file_allowed: DEFAULT_CEF_FILE_DIALOG_SAVE_FILE_ALLOWED,
            cef_file_dialog_upload_file_allowed: DEFAULT_CEF_FILE_DIALOG_UPLOAD_FILE_ALLOWED,
            cef_file_dialog_native_chooser_allowed: DEFAULT_CEF_FILE_DIALOG_NATIVE_CHOOSER_ALLOWED,
            cef_file_dialog_permission_allows_file_dialogs:
                DEFAULT_CEF_FILE_DIALOG_PERMISSION_ALLOWS_FILE_DIALOGS,
        }
    }

    pub fn denies_file_dialogs_by_default(&self) -> bool {
        self.cef_file_dialog_policy_present
            && self.cef_file_dialog_permission_default == "deny"
            && self.cef_file_dialog_permission_enforcement_mode == "locked_scaffold"
            && !self.cef_file_dialog_handler_hook_wired
            && !self.cef_file_dialog_open_file_allowed
            && !self.cef_file_dialog_open_multiple_files_allowed
            && !self.cef_file_dialog_open_directory_allowed
            && !self.cef_file_dialog_save_file_allowed
            && !self.cef_file_dialog_upload_file_allowed
            && !self.cef_file_dialog_native_chooser_allowed
            && !self.cef_file_dialog_permission_allows_file_dialogs
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CefPermissionRequestPolicyDiagnostics {
    pub cef_permission_request_policy_present: bool,
    pub cef_permission_request_default: &'static str,
    pub cef_permission_request_enforcement_mode: &'static str,
    pub cef_permission_request_handler_hook_wired: bool,
    pub cef_permission_request_geolocation_allowed: bool,
    pub cef_permission_request_notifications_allowed: bool,
    pub cef_permission_request_camera_allowed: bool,
    pub cef_permission_request_microphone_allowed: bool,
    pub cef_permission_request_media_capture_allowed: bool,
    pub cef_permission_request_midi_allowed: bool,
    pub cef_permission_request_sensors_allowed: bool,
    pub cef_permission_request_pointer_lock_allowed: bool,
    pub cef_permission_request_fullscreen_allowed: bool,
    pub cef_permission_request_background_sync_allowed: bool,
    pub cef_permission_request_persistent_storage_allowed: bool,
    pub cef_permission_request_idle_detection_allowed: bool,
    pub cef_permission_request_serial_allowed: bool,
    pub cef_permission_request_hid_allowed: bool,
    pub cef_permission_request_bluetooth_allowed: bool,
    pub cef_permission_request_native_prompt_allowed: bool,
    pub cef_permission_request_allows_permissions: bool,
}

impl CefPermissionRequestPolicyDiagnostics {
    pub fn locked_scaffold_defaults() -> Self {
        Self {
            cef_permission_request_policy_present: DEFAULT_CEF_PERMISSION_REQUEST_POLICY_PRESENT,
            cef_permission_request_default: DEFAULT_CEF_PERMISSION_REQUEST_DEFAULT,
            cef_permission_request_enforcement_mode:
                DEFAULT_CEF_PERMISSION_REQUEST_ENFORCEMENT_MODE,
            cef_permission_request_handler_hook_wired:
                DEFAULT_CEF_PERMISSION_REQUEST_HANDLER_HOOK_WIRED,
            cef_permission_request_geolocation_allowed:
                DEFAULT_CEF_PERMISSION_REQUEST_GEOLOCATION_ALLOWED,
            cef_permission_request_notifications_allowed:
                DEFAULT_CEF_PERMISSION_REQUEST_NOTIFICATIONS_ALLOWED,
            cef_permission_request_camera_allowed: DEFAULT_CEF_PERMISSION_REQUEST_CAMERA_ALLOWED,
            cef_permission_request_microphone_allowed:
                DEFAULT_CEF_PERMISSION_REQUEST_MICROPHONE_ALLOWED,
            cef_permission_request_media_capture_allowed:
                DEFAULT_CEF_PERMISSION_REQUEST_MEDIA_CAPTURE_ALLOWED,
            cef_permission_request_midi_allowed: DEFAULT_CEF_PERMISSION_REQUEST_MIDI_ALLOWED,
            cef_permission_request_sensors_allowed: DEFAULT_CEF_PERMISSION_REQUEST_SENSORS_ALLOWED,
            cef_permission_request_pointer_lock_allowed:
                DEFAULT_CEF_PERMISSION_REQUEST_POINTER_LOCK_ALLOWED,
            cef_permission_request_fullscreen_allowed:
                DEFAULT_CEF_PERMISSION_REQUEST_FULLSCREEN_ALLOWED,
            cef_permission_request_background_sync_allowed:
                DEFAULT_CEF_PERMISSION_REQUEST_BACKGROUND_SYNC_ALLOWED,
            cef_permission_request_persistent_storage_allowed:
                DEFAULT_CEF_PERMISSION_REQUEST_PERSISTENT_STORAGE_ALLOWED,
            cef_permission_request_idle_detection_allowed:
                DEFAULT_CEF_PERMISSION_REQUEST_IDLE_DETECTION_ALLOWED,
            cef_permission_request_serial_allowed: DEFAULT_CEF_PERMISSION_REQUEST_SERIAL_ALLOWED,
            cef_permission_request_hid_allowed: DEFAULT_CEF_PERMISSION_REQUEST_HID_ALLOWED,
            cef_permission_request_bluetooth_allowed:
                DEFAULT_CEF_PERMISSION_REQUEST_BLUETOOTH_ALLOWED,
            cef_permission_request_native_prompt_allowed:
                DEFAULT_CEF_PERMISSION_REQUEST_NATIVE_PROMPT_ALLOWED,
            cef_permission_request_allows_permissions:
                DEFAULT_CEF_PERMISSION_REQUEST_ALLOWS_PERMISSIONS,
        }
    }

    pub fn denies_permission_requests_by_default(&self) -> bool {
        self.cef_permission_request_policy_present
            && self.cef_permission_request_default == "deny"
            && self.cef_permission_request_enforcement_mode == "locked_scaffold"
            && !self.cef_permission_request_handler_hook_wired
            && !self.cef_permission_request_geolocation_allowed
            && !self.cef_permission_request_notifications_allowed
            && !self.cef_permission_request_camera_allowed
            && !self.cef_permission_request_microphone_allowed
            && !self.cef_permission_request_media_capture_allowed
            && !self.cef_permission_request_midi_allowed
            && !self.cef_permission_request_sensors_allowed
            && !self.cef_permission_request_pointer_lock_allowed
            && !self.cef_permission_request_fullscreen_allowed
            && !self.cef_permission_request_background_sync_allowed
            && !self.cef_permission_request_persistent_storage_allowed
            && !self.cef_permission_request_idle_detection_allowed
            && !self.cef_permission_request_serial_allowed
            && !self.cef_permission_request_hid_allowed
            && !self.cef_permission_request_bluetooth_allowed
            && !self.cef_permission_request_native_prompt_allowed
            && !self.cef_permission_request_allows_permissions
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CefMediaDevicePolicyDiagnostics {
    pub cef_media_device_policy_present: bool,
    pub cef_media_device_permission_default: &'static str,
    pub cef_media_device_permission_enforcement_mode: &'static str,
    pub cef_media_device_handler_hook_wired: bool,
    pub cef_media_device_camera_allowed: bool,
    pub cef_media_device_microphone_allowed: bool,
    pub cef_media_device_audio_capture_allowed: bool,
    pub cef_media_device_video_capture_allowed: bool,
    pub cef_media_device_screen_capture_allowed: bool,
    pub cef_media_device_display_capture_allowed: bool,
    pub cef_media_device_enumeration_allowed: bool,
    pub cef_media_device_get_user_media_allowed: bool,
    pub cef_media_device_native_prompt_allowed: bool,
    pub cef_media_device_macos_privacy_permissions_requested: bool,
    pub cef_media_device_permission_allows_media_devices: bool,
}

impl CefMediaDevicePolicyDiagnostics {
    pub fn locked_scaffold_defaults() -> Self {
        Self {
            cef_media_device_policy_present: DEFAULT_CEF_MEDIA_DEVICE_POLICY_PRESENT,
            cef_media_device_permission_default: DEFAULT_CEF_MEDIA_DEVICE_PERMISSION_DEFAULT,
            cef_media_device_permission_enforcement_mode:
                DEFAULT_CEF_MEDIA_DEVICE_PERMISSION_ENFORCEMENT_MODE,
            cef_media_device_handler_hook_wired: DEFAULT_CEF_MEDIA_DEVICE_HANDLER_HOOK_WIRED,
            cef_media_device_camera_allowed: DEFAULT_CEF_MEDIA_DEVICE_CAMERA_ALLOWED,
            cef_media_device_microphone_allowed: DEFAULT_CEF_MEDIA_DEVICE_MICROPHONE_ALLOWED,
            cef_media_device_audio_capture_allowed: DEFAULT_CEF_MEDIA_DEVICE_AUDIO_CAPTURE_ALLOWED,
            cef_media_device_video_capture_allowed: DEFAULT_CEF_MEDIA_DEVICE_VIDEO_CAPTURE_ALLOWED,
            cef_media_device_screen_capture_allowed:
                DEFAULT_CEF_MEDIA_DEVICE_SCREEN_CAPTURE_ALLOWED,
            cef_media_device_display_capture_allowed:
                DEFAULT_CEF_MEDIA_DEVICE_DISPLAY_CAPTURE_ALLOWED,
            cef_media_device_enumeration_allowed: DEFAULT_CEF_MEDIA_DEVICE_ENUMERATION_ALLOWED,
            cef_media_device_get_user_media_allowed:
                DEFAULT_CEF_MEDIA_DEVICE_GET_USER_MEDIA_ALLOWED,
            cef_media_device_native_prompt_allowed: DEFAULT_CEF_MEDIA_DEVICE_NATIVE_PROMPT_ALLOWED,
            cef_media_device_macos_privacy_permissions_requested:
                DEFAULT_CEF_MEDIA_DEVICE_MACOS_PRIVACY_PERMISSIONS_REQUESTED,
            cef_media_device_permission_allows_media_devices:
                DEFAULT_CEF_MEDIA_DEVICE_PERMISSION_ALLOWS_MEDIA_DEVICES,
        }
    }

    pub fn denies_media_devices_by_default(&self) -> bool {
        self.cef_media_device_policy_present
            && self.cef_media_device_permission_default == "deny"
            && self.cef_media_device_permission_enforcement_mode == "locked_scaffold"
            && !self.cef_media_device_handler_hook_wired
            && !self.cef_media_device_camera_allowed
            && !self.cef_media_device_microphone_allowed
            && !self.cef_media_device_audio_capture_allowed
            && !self.cef_media_device_video_capture_allowed
            && !self.cef_media_device_screen_capture_allowed
            && !self.cef_media_device_display_capture_allowed
            && !self.cef_media_device_enumeration_allowed
            && !self.cef_media_device_get_user_media_allowed
            && !self.cef_media_device_native_prompt_allowed
            && !self.cef_media_device_macos_privacy_permissions_requested
            && !self.cef_media_device_permission_allows_media_devices
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CefPrintingPolicyDiagnostics {
    pub cef_printing_policy_present: bool,
    pub cef_printing_permission_default: &'static str,
    pub cef_printing_permission_enforcement_mode: &'static str,
    pub cef_printing_handler_hook_wired: bool,
    pub cef_printing_dialog_allowed: bool,
    pub cef_printing_silent_print_allowed: bool,
    pub cef_printing_print_to_pdf_allowed: bool,
    pub cef_printing_system_printer_allowed: bool,
    pub cef_printing_page_setup_allowed: bool,
    pub cef_printing_print_preview_allowed: bool,
    pub cef_printing_file_output_path_allowed: bool,
    pub cef_printing_pdf_output_path_allowed: bool,
    pub cef_printing_native_prompt_allowed: bool,
    pub cef_printing_local_file_output_allowed: bool,
    pub cef_printing_permission_allows_printing: bool,
}

impl CefPrintingPolicyDiagnostics {
    pub fn locked_scaffold_defaults() -> Self {
        Self {
            cef_printing_policy_present: DEFAULT_CEF_PRINTING_POLICY_PRESENT,
            cef_printing_permission_default: DEFAULT_CEF_PRINTING_PERMISSION_DEFAULT,
            cef_printing_permission_enforcement_mode:
                DEFAULT_CEF_PRINTING_PERMISSION_ENFORCEMENT_MODE,
            cef_printing_handler_hook_wired: DEFAULT_CEF_PRINTING_HANDLER_HOOK_WIRED,
            cef_printing_dialog_allowed: DEFAULT_CEF_PRINTING_DIALOG_ALLOWED,
            cef_printing_silent_print_allowed: DEFAULT_CEF_PRINTING_SILENT_PRINT_ALLOWED,
            cef_printing_print_to_pdf_allowed: DEFAULT_CEF_PRINTING_PRINT_TO_PDF_ALLOWED,
            cef_printing_system_printer_allowed: DEFAULT_CEF_PRINTING_SYSTEM_PRINTER_ALLOWED,
            cef_printing_page_setup_allowed: DEFAULT_CEF_PRINTING_PAGE_SETUP_ALLOWED,
            cef_printing_print_preview_allowed: DEFAULT_CEF_PRINTING_PRINT_PREVIEW_ALLOWED,
            cef_printing_file_output_path_allowed: DEFAULT_CEF_PRINTING_FILE_OUTPUT_PATH_ALLOWED,
            cef_printing_pdf_output_path_allowed: DEFAULT_CEF_PRINTING_PDF_OUTPUT_PATH_ALLOWED,
            cef_printing_native_prompt_allowed: DEFAULT_CEF_PRINTING_NATIVE_PROMPT_ALLOWED,
            cef_printing_local_file_output_allowed: DEFAULT_CEF_PRINTING_LOCAL_FILE_OUTPUT_ALLOWED,
            cef_printing_permission_allows_printing:
                DEFAULT_CEF_PRINTING_PERMISSION_ALLOWS_PRINTING,
        }
    }

    pub fn denies_printing_by_default(&self) -> bool {
        self.cef_printing_policy_present
            && self.cef_printing_permission_default == "deny"
            && self.cef_printing_permission_enforcement_mode == "locked_scaffold"
            && !self.cef_printing_handler_hook_wired
            && !self.cef_printing_dialog_allowed
            && !self.cef_printing_silent_print_allowed
            && !self.cef_printing_print_to_pdf_allowed
            && !self.cef_printing_system_printer_allowed
            && !self.cef_printing_page_setup_allowed
            && !self.cef_printing_print_preview_allowed
            && !self.cef_printing_file_output_path_allowed
            && !self.cef_printing_pdf_output_path_allowed
            && !self.cef_printing_native_prompt_allowed
            && !self.cef_printing_local_file_output_allowed
            && !self.cef_printing_permission_allows_printing
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CefSslCertificatePolicyDiagnostics {
    pub cef_ssl_certificate_policy_present: bool,
    pub cef_ssl_certificate_permission_default: &'static str,
    pub cef_ssl_certificate_permission_enforcement_mode: &'static str,
    pub cef_ssl_certificate_handler_hook_wired: bool,
    pub cef_ssl_certificate_error_bypass_allowed: bool,
    pub cef_ssl_certificate_exception_allowed: bool,
    pub cef_ssl_insecure_tls_fallback_allowed: bool,
    pub cef_ssl_mixed_content_bypass_allowed: bool,
    pub cef_ssl_hsts_bypass_allowed: bool,
    pub cef_ssl_client_certificate_prompt_allowed: bool,
    pub cef_ssl_certificate_viewer_allowed: bool,
    pub cef_ssl_certificate_export_allowed: bool,
    pub cef_ssl_keychain_access_allowed: bool,
    pub cef_ssl_trust_store_automation_allowed: bool,
    pub cef_ssl_certificate_fetch_allowed: bool,
    pub cef_ssl_native_prompt_allowed: bool,
    pub cef_ssl_certificate_permission_allows_bypass: bool,
}

impl CefSslCertificatePolicyDiagnostics {
    pub fn locked_scaffold_defaults() -> Self {
        Self {
            cef_ssl_certificate_policy_present: DEFAULT_CEF_SSL_CERTIFICATE_POLICY_PRESENT,
            cef_ssl_certificate_permission_default: DEFAULT_CEF_SSL_CERTIFICATE_PERMISSION_DEFAULT,
            cef_ssl_certificate_permission_enforcement_mode:
                DEFAULT_CEF_SSL_CERTIFICATE_PERMISSION_ENFORCEMENT_MODE,
            cef_ssl_certificate_handler_hook_wired: DEFAULT_CEF_SSL_CERTIFICATE_HANDLER_HOOK_WIRED,
            cef_ssl_certificate_error_bypass_allowed:
                DEFAULT_CEF_SSL_CERTIFICATE_ERROR_BYPASS_ALLOWED,
            cef_ssl_certificate_exception_allowed: DEFAULT_CEF_SSL_CERTIFICATE_EXCEPTION_ALLOWED,
            cef_ssl_insecure_tls_fallback_allowed: DEFAULT_CEF_SSL_INSECURE_TLS_FALLBACK_ALLOWED,
            cef_ssl_mixed_content_bypass_allowed: DEFAULT_CEF_SSL_MIXED_CONTENT_BYPASS_ALLOWED,
            cef_ssl_hsts_bypass_allowed: DEFAULT_CEF_SSL_HSTS_BYPASS_ALLOWED,
            cef_ssl_client_certificate_prompt_allowed:
                DEFAULT_CEF_SSL_CLIENT_CERTIFICATE_PROMPT_ALLOWED,
            cef_ssl_certificate_viewer_allowed: DEFAULT_CEF_SSL_CERTIFICATE_VIEWER_ALLOWED,
            cef_ssl_certificate_export_allowed: DEFAULT_CEF_SSL_CERTIFICATE_EXPORT_ALLOWED,
            cef_ssl_keychain_access_allowed: DEFAULT_CEF_SSL_KEYCHAIN_ACCESS_ALLOWED,
            cef_ssl_trust_store_automation_allowed: DEFAULT_CEF_SSL_TRUST_STORE_AUTOMATION_ALLOWED,
            cef_ssl_certificate_fetch_allowed: DEFAULT_CEF_SSL_CERTIFICATE_FETCH_ALLOWED,
            cef_ssl_native_prompt_allowed: DEFAULT_CEF_SSL_NATIVE_PROMPT_ALLOWED,
            cef_ssl_certificate_permission_allows_bypass:
                DEFAULT_CEF_SSL_CERTIFICATE_PERMISSION_ALLOWS_BYPASS,
        }
    }

    pub fn fails_closed_on_ssl_by_default(&self) -> bool {
        self.cef_ssl_certificate_policy_present
            && self.cef_ssl_certificate_permission_default == "fail_closed"
            && self.cef_ssl_certificate_permission_enforcement_mode == "locked_scaffold"
            && !self.cef_ssl_certificate_handler_hook_wired
            && !self.cef_ssl_certificate_error_bypass_allowed
            && !self.cef_ssl_certificate_exception_allowed
            && !self.cef_ssl_insecure_tls_fallback_allowed
            && !self.cef_ssl_mixed_content_bypass_allowed
            && !self.cef_ssl_hsts_bypass_allowed
            && !self.cef_ssl_client_certificate_prompt_allowed
            && !self.cef_ssl_certificate_viewer_allowed
            && !self.cef_ssl_certificate_export_allowed
            && !self.cef_ssl_keychain_access_allowed
            && !self.cef_ssl_trust_store_automation_allowed
            && !self.cef_ssl_certificate_fetch_allowed
            && !self.cef_ssl_native_prompt_allowed
            && !self.cef_ssl_certificate_permission_allows_bypass
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CefRequestResourcePolicyDiagnostics {
    pub cef_request_resource_policy_present: bool,
    pub cef_request_resource_permission_default: &'static str,
    pub cef_request_resource_permission_enforcement_mode: &'static str,
    pub cef_request_resource_handler_hook_wired: bool,
    pub cef_request_resource_external_requests_allowed: bool,
    pub cef_request_resource_direct_clearnet_allowed: bool,
    pub cef_request_resource_websocket_allowed: bool,
    pub cef_request_resource_webrtc_allowed: bool,
    pub cef_request_resource_redirect_external_allowed: bool,
    pub cef_request_resource_third_party_allowed: bool,
    pub cef_request_resource_mixed_content_allowed: bool,
    pub cef_request_resource_non_local_scheme_allowed: bool,
    pub cef_request_resource_file_scheme_allowed: bool,
    pub cef_request_resource_data_scheme_allowed: bool,
    pub cef_request_resource_blob_scheme_allowed: bool,
    pub cef_request_resource_about_scheme_allowed: bool,
    pub cef_request_resource_custom_scheme_allowed: bool,
    pub cef_request_resource_subresource_allowed: bool,
    pub cef_request_resource_script_allowed: bool,
    pub cef_request_resource_xhr_fetch_allowed: bool,
    pub cef_request_resource_packaged_local_start_page_only: bool,
    pub cef_request_resource_local_file_read_allowed: bool,
    pub cef_request_resource_local_file_write_allowed: bool,
    pub cef_request_resource_fetch_performed: bool,
    pub cef_request_resource_permission_allows_external_resources: bool,
}

impl CefRequestResourcePolicyDiagnostics {
    pub fn locked_scaffold_defaults() -> Self {
        Self {
            cef_request_resource_policy_present: DEFAULT_CEF_REQUEST_RESOURCE_POLICY_PRESENT,
            cef_request_resource_permission_default:
                DEFAULT_CEF_REQUEST_RESOURCE_PERMISSION_DEFAULT,
            cef_request_resource_permission_enforcement_mode:
                DEFAULT_CEF_REQUEST_RESOURCE_PERMISSION_ENFORCEMENT_MODE,
            cef_request_resource_handler_hook_wired:
                DEFAULT_CEF_REQUEST_RESOURCE_HANDLER_HOOK_WIRED,
            cef_request_resource_external_requests_allowed:
                DEFAULT_CEF_REQUEST_RESOURCE_EXTERNAL_REQUESTS_ALLOWED,
            cef_request_resource_direct_clearnet_allowed:
                DEFAULT_CEF_REQUEST_RESOURCE_DIRECT_CLEARNET_ALLOWED,
            cef_request_resource_websocket_allowed: DEFAULT_CEF_REQUEST_RESOURCE_WEBSOCKET_ALLOWED,
            cef_request_resource_webrtc_allowed: DEFAULT_CEF_REQUEST_RESOURCE_WEBRTC_ALLOWED,
            cef_request_resource_redirect_external_allowed:
                DEFAULT_CEF_REQUEST_RESOURCE_REDIRECT_EXTERNAL_ALLOWED,
            cef_request_resource_third_party_allowed:
                DEFAULT_CEF_REQUEST_RESOURCE_THIRD_PARTY_ALLOWED,
            cef_request_resource_mixed_content_allowed:
                DEFAULT_CEF_REQUEST_RESOURCE_MIXED_CONTENT_ALLOWED,
            cef_request_resource_non_local_scheme_allowed:
                DEFAULT_CEF_REQUEST_RESOURCE_NON_LOCAL_SCHEME_ALLOWED,
            cef_request_resource_file_scheme_allowed:
                DEFAULT_CEF_REQUEST_RESOURCE_FILE_SCHEME_ALLOWED,
            cef_request_resource_data_scheme_allowed:
                DEFAULT_CEF_REQUEST_RESOURCE_DATA_SCHEME_ALLOWED,
            cef_request_resource_blob_scheme_allowed:
                DEFAULT_CEF_REQUEST_RESOURCE_BLOB_SCHEME_ALLOWED,
            cef_request_resource_about_scheme_allowed:
                DEFAULT_CEF_REQUEST_RESOURCE_ABOUT_SCHEME_ALLOWED,
            cef_request_resource_custom_scheme_allowed:
                DEFAULT_CEF_REQUEST_RESOURCE_CUSTOM_SCHEME_ALLOWED,
            cef_request_resource_subresource_allowed:
                DEFAULT_CEF_REQUEST_RESOURCE_SUBRESOURCE_ALLOWED,
            cef_request_resource_script_allowed: DEFAULT_CEF_REQUEST_RESOURCE_SCRIPT_ALLOWED,
            cef_request_resource_xhr_fetch_allowed: DEFAULT_CEF_REQUEST_RESOURCE_XHR_FETCH_ALLOWED,
            cef_request_resource_packaged_local_start_page_only:
                DEFAULT_CEF_REQUEST_RESOURCE_PACKAGED_LOCAL_START_PAGE_ONLY,
            cef_request_resource_local_file_read_allowed:
                DEFAULT_CEF_REQUEST_RESOURCE_LOCAL_FILE_READ_ALLOWED,
            cef_request_resource_local_file_write_allowed:
                DEFAULT_CEF_REQUEST_RESOURCE_LOCAL_FILE_WRITE_ALLOWED,
            cef_request_resource_fetch_performed: DEFAULT_CEF_REQUEST_RESOURCE_FETCH_PERFORMED,
            cef_request_resource_permission_allows_external_resources:
                DEFAULT_CEF_REQUEST_RESOURCE_PERMISSION_ALLOWS_EXTERNAL_RESOURCES,
        }
    }

    pub fn blocks_external_resources_by_default(&self) -> bool {
        self.cef_request_resource_policy_present
            && self.cef_request_resource_permission_default == "deny"
            && self.cef_request_resource_permission_enforcement_mode == "locked_scaffold"
            && !self.cef_request_resource_handler_hook_wired
            && !self.cef_request_resource_external_requests_allowed
            && !self.cef_request_resource_direct_clearnet_allowed
            && !self.cef_request_resource_websocket_allowed
            && !self.cef_request_resource_webrtc_allowed
            && !self.cef_request_resource_redirect_external_allowed
            && !self.cef_request_resource_third_party_allowed
            && !self.cef_request_resource_mixed_content_allowed
            && !self.cef_request_resource_non_local_scheme_allowed
            && !self.cef_request_resource_file_scheme_allowed
            && !self.cef_request_resource_data_scheme_allowed
            && !self.cef_request_resource_blob_scheme_allowed
            && !self.cef_request_resource_about_scheme_allowed
            && !self.cef_request_resource_custom_scheme_allowed
            && !self.cef_request_resource_subresource_allowed
            && !self.cef_request_resource_script_allowed
            && !self.cef_request_resource_xhr_fetch_allowed
            && self.cef_request_resource_packaged_local_start_page_only
            && !self.cef_request_resource_local_file_read_allowed
            && !self.cef_request_resource_local_file_write_allowed
            && !self.cef_request_resource_fetch_performed
            && !self.cef_request_resource_permission_allows_external_resources
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CefCookiePolicyDiagnostics {
    pub cef_cookie_policy_present: bool,
    pub cef_cookie_permission_default: &'static str,
    pub cef_cookie_permission_enforcement_mode: &'static str,
    pub cef_cookie_handler_hook_wired: bool,
    pub cef_cookie_read_allowed: bool,
    pub cef_cookie_write_allowed: bool,
    pub cef_cookie_session_allowed: bool,
    pub cef_cookie_persistent_allowed: bool,
    pub cef_cookie_third_party_allowed: bool,
    pub cef_cookie_cross_site_allowed: bool,
    pub cef_cookie_same_site_bypass_allowed: bool,
    pub cef_cookie_secure_downgrade_allowed: bool,
    pub cef_cookie_delete_allowed: bool,
    pub cef_cookie_clear_allowed: bool,
    pub cef_cookie_persistence_allowed: bool,
    pub cef_cookie_manager_access_allowed: bool,
    pub cef_cookie_enumeration_allowed: bool,
    pub cef_cookie_import_allowed: bool,
    pub cef_cookie_export_allowed: bool,
    pub cef_cookie_local_file_read_allowed: bool,
    pub cef_cookie_local_file_write_allowed: bool,
    pub cef_cookie_permission_allows_cookies: bool,
}

impl CefCookiePolicyDiagnostics {
    pub fn locked_scaffold_defaults() -> Self {
        Self {
            cef_cookie_policy_present: DEFAULT_CEF_COOKIE_POLICY_PRESENT,
            cef_cookie_permission_default: DEFAULT_CEF_COOKIE_PERMISSION_DEFAULT,
            cef_cookie_permission_enforcement_mode: DEFAULT_CEF_COOKIE_PERMISSION_ENFORCEMENT_MODE,
            cef_cookie_handler_hook_wired: DEFAULT_CEF_COOKIE_HANDLER_HOOK_WIRED,
            cef_cookie_read_allowed: DEFAULT_CEF_COOKIE_READ_ALLOWED,
            cef_cookie_write_allowed: DEFAULT_CEF_COOKIE_WRITE_ALLOWED,
            cef_cookie_session_allowed: DEFAULT_CEF_COOKIE_SESSION_ALLOWED,
            cef_cookie_persistent_allowed: DEFAULT_CEF_COOKIE_PERSISTENT_ALLOWED,
            cef_cookie_third_party_allowed: DEFAULT_CEF_COOKIE_THIRD_PARTY_ALLOWED,
            cef_cookie_cross_site_allowed: DEFAULT_CEF_COOKIE_CROSS_SITE_ALLOWED,
            cef_cookie_same_site_bypass_allowed: DEFAULT_CEF_COOKIE_SAME_SITE_BYPASS_ALLOWED,
            cef_cookie_secure_downgrade_allowed: DEFAULT_CEF_COOKIE_SECURE_DOWNGRADE_ALLOWED,
            cef_cookie_delete_allowed: DEFAULT_CEF_COOKIE_DELETE_ALLOWED,
            cef_cookie_clear_allowed: DEFAULT_CEF_COOKIE_CLEAR_ALLOWED,
            cef_cookie_persistence_allowed: DEFAULT_CEF_COOKIE_PERSISTENCE_ALLOWED,
            cef_cookie_manager_access_allowed: DEFAULT_CEF_COOKIE_MANAGER_ACCESS_ALLOWED,
            cef_cookie_enumeration_allowed: DEFAULT_CEF_COOKIE_ENUMERATION_ALLOWED,
            cef_cookie_import_allowed: DEFAULT_CEF_COOKIE_IMPORT_ALLOWED,
            cef_cookie_export_allowed: DEFAULT_CEF_COOKIE_EXPORT_ALLOWED,
            cef_cookie_local_file_read_allowed: DEFAULT_CEF_COOKIE_LOCAL_FILE_READ_ALLOWED,
            cef_cookie_local_file_write_allowed: DEFAULT_CEF_COOKIE_LOCAL_FILE_WRITE_ALLOWED,
            cef_cookie_permission_allows_cookies: DEFAULT_CEF_COOKIE_PERMISSION_ALLOWS_COOKIES,
        }
    }

    pub fn blocks_cookies_by_default(&self) -> bool {
        self.cef_cookie_policy_present
            && self.cef_cookie_permission_default == "deny"
            && self.cef_cookie_permission_enforcement_mode == "locked_scaffold"
            && !self.cef_cookie_handler_hook_wired
            && !self.cef_cookie_read_allowed
            && !self.cef_cookie_write_allowed
            && !self.cef_cookie_session_allowed
            && !self.cef_cookie_persistent_allowed
            && !self.cef_cookie_third_party_allowed
            && !self.cef_cookie_cross_site_allowed
            && !self.cef_cookie_same_site_bypass_allowed
            && !self.cef_cookie_secure_downgrade_allowed
            && !self.cef_cookie_delete_allowed
            && !self.cef_cookie_clear_allowed
            && !self.cef_cookie_persistence_allowed
            && !self.cef_cookie_manager_access_allowed
            && !self.cef_cookie_enumeration_allowed
            && !self.cef_cookie_import_allowed
            && !self.cef_cookie_export_allowed
            && !self.cef_cookie_local_file_read_allowed
            && !self.cef_cookie_local_file_write_allowed
            && !self.cef_cookie_permission_allows_cookies
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CefCacheStoragePolicyDiagnostics {
    pub cef_cache_storage_policy_present: bool,
    pub cef_cache_storage_permission_default: &'static str,
    pub cef_cache_storage_permission_enforcement_mode: &'static str,
    pub cef_cache_storage_handler_hook_wired: bool,
    pub cef_http_cache_allowed: bool,
    pub cef_disk_cache_allowed: bool,
    pub cef_memory_cache_persistence_allowed: bool,
    pub cef_local_storage_allowed: bool,
    pub cef_session_storage_allowed: bool,
    pub cef_indexed_db_allowed: bool,
    pub cef_cache_storage_api_allowed: bool,
    pub cef_web_sql_allowed: bool,
    pub cef_dom_storage_allowed: bool,
    pub cef_quota_persistent_storage_allowed: bool,
    pub cef_storage_bucket_allowed: bool,
    pub cef_filesystem_api_allowed: bool,
    pub cef_origin_storage_allowed: bool,
    pub cef_third_party_storage_allowed: bool,
    pub cef_storage_enumeration_allowed: bool,
    pub cef_storage_clear_allowed: bool,
    pub cef_storage_persistence_allowed: bool,
    pub cef_storage_local_file_read_allowed: bool,
    pub cef_storage_local_file_write_allowed: bool,
    pub cef_cache_storage_permission_allows_storage: bool,
}

impl CefCacheStoragePolicyDiagnostics {
    pub fn locked_scaffold_defaults() -> Self {
        Self {
            cef_cache_storage_policy_present: DEFAULT_CEF_CACHE_STORAGE_POLICY_PRESENT,
            cef_cache_storage_permission_default: DEFAULT_CEF_CACHE_STORAGE_PERMISSION_DEFAULT,
            cef_cache_storage_permission_enforcement_mode:
                DEFAULT_CEF_CACHE_STORAGE_PERMISSION_ENFORCEMENT_MODE,
            cef_cache_storage_handler_hook_wired: DEFAULT_CEF_CACHE_STORAGE_HANDLER_HOOK_WIRED,
            cef_http_cache_allowed: DEFAULT_CEF_HTTP_CACHE_ALLOWED,
            cef_disk_cache_allowed: DEFAULT_CEF_DISK_CACHE_ALLOWED,
            cef_memory_cache_persistence_allowed: DEFAULT_CEF_MEMORY_CACHE_PERSISTENCE_ALLOWED,
            cef_local_storage_allowed: DEFAULT_CEF_LOCAL_STORAGE_ALLOWED,
            cef_session_storage_allowed: DEFAULT_CEF_SESSION_STORAGE_ALLOWED,
            cef_indexed_db_allowed: DEFAULT_CEF_INDEXED_DB_ALLOWED,
            cef_cache_storage_api_allowed: DEFAULT_CEF_CACHE_STORAGE_API_ALLOWED,
            cef_web_sql_allowed: DEFAULT_CEF_WEB_SQL_ALLOWED,
            cef_dom_storage_allowed: DEFAULT_CEF_DOM_STORAGE_ALLOWED,
            cef_quota_persistent_storage_allowed: DEFAULT_CEF_QUOTA_PERSISTENT_STORAGE_ALLOWED,
            cef_storage_bucket_allowed: DEFAULT_CEF_STORAGE_BUCKET_ALLOWED,
            cef_filesystem_api_allowed: DEFAULT_CEF_FILESYSTEM_API_ALLOWED,
            cef_origin_storage_allowed: DEFAULT_CEF_ORIGIN_STORAGE_ALLOWED,
            cef_third_party_storage_allowed: DEFAULT_CEF_THIRD_PARTY_STORAGE_ALLOWED,
            cef_storage_enumeration_allowed: DEFAULT_CEF_STORAGE_ENUMERATION_ALLOWED,
            cef_storage_clear_allowed: DEFAULT_CEF_STORAGE_CLEAR_ALLOWED,
            cef_storage_persistence_allowed: DEFAULT_CEF_STORAGE_PERSISTENCE_ALLOWED,
            cef_storage_local_file_read_allowed: DEFAULT_CEF_STORAGE_LOCAL_FILE_READ_ALLOWED,
            cef_storage_local_file_write_allowed: DEFAULT_CEF_STORAGE_LOCAL_FILE_WRITE_ALLOWED,
            cef_cache_storage_permission_allows_storage:
                DEFAULT_CEF_CACHE_STORAGE_PERMISSION_ALLOWS_STORAGE,
        }
    }

    pub fn blocks_cache_storage_by_default(&self) -> bool {
        self.cef_cache_storage_policy_present
            && self.cef_cache_storage_permission_default == "deny"
            && self.cef_cache_storage_permission_enforcement_mode == "locked_scaffold"
            && !self.cef_cache_storage_handler_hook_wired
            && !self.cef_http_cache_allowed
            && !self.cef_disk_cache_allowed
            && !self.cef_memory_cache_persistence_allowed
            && !self.cef_local_storage_allowed
            && !self.cef_session_storage_allowed
            && !self.cef_indexed_db_allowed
            && !self.cef_cache_storage_api_allowed
            && !self.cef_web_sql_allowed
            && !self.cef_dom_storage_allowed
            && !self.cef_quota_persistent_storage_allowed
            && !self.cef_storage_bucket_allowed
            && !self.cef_filesystem_api_allowed
            && !self.cef_origin_storage_allowed
            && !self.cef_third_party_storage_allowed
            && !self.cef_storage_enumeration_allowed
            && !self.cef_storage_clear_allowed
            && !self.cef_storage_persistence_allowed
            && !self.cef_storage_local_file_read_allowed
            && !self.cef_storage_local_file_write_allowed
            && !self.cef_cache_storage_permission_allows_storage
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CefServiceWorkerPolicyDiagnostics {
    pub cef_service_worker_policy_present: bool,
    pub cef_service_worker_permission_default: &'static str,
    pub cef_service_worker_permission_enforcement_mode: &'static str,
    pub cef_service_worker_handler_hook_wired: bool,
    pub cef_service_worker_registration_allowed: bool,
    pub cef_service_worker_activation_allowed: bool,
    pub cef_service_worker_update_allowed: bool,
    pub cef_service_worker_fetch_interception_allowed: bool,
    pub cef_service_worker_script_load_allowed: bool,
    pub cef_service_worker_storage_allowed: bool,
    pub cef_offline_cache_allowed: bool,
    pub cef_background_sync_allowed: bool,
    pub cef_periodic_background_sync_allowed: bool,
    pub cef_push_notification_allowed: bool,
    pub cef_notification_display_allowed: bool,
    pub cef_third_party_service_worker_allowed: bool,
    pub cef_service_worker_enumeration_allowed: bool,
    pub cef_service_worker_unregister_allowed: bool,
    pub cef_service_worker_clear_allowed: bool,
    pub cef_service_worker_persistence_allowed: bool,
    pub cef_service_worker_local_file_read_allowed: bool,
    pub cef_service_worker_local_file_write_allowed: bool,
    pub cef_service_worker_permission_allows_service_workers: bool,
}

impl CefServiceWorkerPolicyDiagnostics {
    pub fn locked_scaffold_defaults() -> Self {
        Self {
            cef_service_worker_policy_present: DEFAULT_CEF_SERVICE_WORKER_POLICY_PRESENT,
            cef_service_worker_permission_default: DEFAULT_CEF_SERVICE_WORKER_PERMISSION_DEFAULT,
            cef_service_worker_permission_enforcement_mode:
                DEFAULT_CEF_SERVICE_WORKER_PERMISSION_ENFORCEMENT_MODE,
            cef_service_worker_handler_hook_wired: DEFAULT_CEF_SERVICE_WORKER_HANDLER_HOOK_WIRED,
            cef_service_worker_registration_allowed:
                DEFAULT_CEF_SERVICE_WORKER_REGISTRATION_ALLOWED,
            cef_service_worker_activation_allowed: DEFAULT_CEF_SERVICE_WORKER_ACTIVATION_ALLOWED,
            cef_service_worker_update_allowed: DEFAULT_CEF_SERVICE_WORKER_UPDATE_ALLOWED,
            cef_service_worker_fetch_interception_allowed:
                DEFAULT_CEF_SERVICE_WORKER_FETCH_INTERCEPTION_ALLOWED,
            cef_service_worker_script_load_allowed: DEFAULT_CEF_SERVICE_WORKER_SCRIPT_LOAD_ALLOWED,
            cef_service_worker_storage_allowed: DEFAULT_CEF_SERVICE_WORKER_STORAGE_ALLOWED,
            cef_offline_cache_allowed: DEFAULT_CEF_OFFLINE_CACHE_ALLOWED,
            cef_background_sync_allowed: DEFAULT_CEF_BACKGROUND_SYNC_ALLOWED,
            cef_periodic_background_sync_allowed: DEFAULT_CEF_PERIODIC_BACKGROUND_SYNC_ALLOWED,
            cef_push_notification_allowed: DEFAULT_CEF_PUSH_NOTIFICATION_ALLOWED,
            cef_notification_display_allowed: DEFAULT_CEF_NOTIFICATION_DISPLAY_ALLOWED,
            cef_third_party_service_worker_allowed: DEFAULT_CEF_THIRD_PARTY_SERVICE_WORKER_ALLOWED,
            cef_service_worker_enumeration_allowed: DEFAULT_CEF_SERVICE_WORKER_ENUMERATION_ALLOWED,
            cef_service_worker_unregister_allowed: DEFAULT_CEF_SERVICE_WORKER_UNREGISTER_ALLOWED,
            cef_service_worker_clear_allowed: DEFAULT_CEF_SERVICE_WORKER_CLEAR_ALLOWED,
            cef_service_worker_persistence_allowed: DEFAULT_CEF_SERVICE_WORKER_PERSISTENCE_ALLOWED,
            cef_service_worker_local_file_read_allowed:
                DEFAULT_CEF_SERVICE_WORKER_LOCAL_FILE_READ_ALLOWED,
            cef_service_worker_local_file_write_allowed:
                DEFAULT_CEF_SERVICE_WORKER_LOCAL_FILE_WRITE_ALLOWED,
            cef_service_worker_permission_allows_service_workers:
                DEFAULT_CEF_SERVICE_WORKER_PERMISSION_ALLOWS_SERVICE_WORKERS,
        }
    }

    pub fn blocks_service_workers_by_default(&self) -> bool {
        self.cef_service_worker_policy_present
            && self.cef_service_worker_permission_default == "deny"
            && self.cef_service_worker_permission_enforcement_mode == "locked_scaffold"
            && !self.cef_service_worker_handler_hook_wired
            && !self.cef_service_worker_registration_allowed
            && !self.cef_service_worker_activation_allowed
            && !self.cef_service_worker_update_allowed
            && !self.cef_service_worker_fetch_interception_allowed
            && !self.cef_service_worker_script_load_allowed
            && !self.cef_service_worker_storage_allowed
            && !self.cef_offline_cache_allowed
            && !self.cef_background_sync_allowed
            && !self.cef_periodic_background_sync_allowed
            && !self.cef_push_notification_allowed
            && !self.cef_notification_display_allowed
            && !self.cef_third_party_service_worker_allowed
            && !self.cef_service_worker_enumeration_allowed
            && !self.cef_service_worker_unregister_allowed
            && !self.cef_service_worker_clear_allowed
            && !self.cef_service_worker_persistence_allowed
            && !self.cef_service_worker_local_file_read_allowed
            && !self.cef_service_worker_local_file_write_allowed
            && !self.cef_service_worker_permission_allows_service_workers
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CefExtensionPolicyDiagnostics {
    pub cef_extension_policy_present: bool,
    pub cef_extension_permission_default: &'static str,
    pub cef_extension_permission_enforcement_mode: &'static str,
    pub cef_extension_handler_hook_wired: bool,
    pub cef_extension_load_allowed: bool,
    pub cef_unpacked_extension_load_allowed: bool,
    pub cef_packed_extension_load_allowed: bool,
    pub cef_extension_install_allowed: bool,
    pub cef_extension_update_allowed: bool,
    pub cef_extension_permission_request_allowed: bool,
    pub cef_extension_background_page_allowed: bool,
    pub cef_extension_background_worker_allowed: bool,
    pub cef_extension_content_script_allowed: bool,
    pub cef_extension_storage_allowed: bool,
    pub cef_extension_network_request_allowed: bool,
    pub cef_extension_native_messaging_allowed: bool,
    pub cef_extension_file_access_allowed: bool,
    pub cef_extension_devtools_panel_allowed: bool,
    pub cef_extension_management_ui_allowed: bool,
    pub cef_extension_enumeration_allowed: bool,
    pub cef_extension_import_allowed: bool,
    pub cef_extension_export_allowed: bool,
    pub cef_extension_persistence_allowed: bool,
    pub cef_extension_local_file_read_allowed: bool,
    pub cef_extension_local_file_write_allowed: bool,
    pub cef_extension_permission_allows_extensions: bool,
}

impl CefExtensionPolicyDiagnostics {
    pub fn locked_scaffold_defaults() -> Self {
        Self {
            cef_extension_policy_present: DEFAULT_CEF_EXTENSION_POLICY_PRESENT,
            cef_extension_permission_default: DEFAULT_CEF_EXTENSION_PERMISSION_DEFAULT,
            cef_extension_permission_enforcement_mode:
                DEFAULT_CEF_EXTENSION_PERMISSION_ENFORCEMENT_MODE,
            cef_extension_handler_hook_wired: DEFAULT_CEF_EXTENSION_HANDLER_HOOK_WIRED,
            cef_extension_load_allowed: DEFAULT_CEF_EXTENSION_LOAD_ALLOWED,
            cef_unpacked_extension_load_allowed: DEFAULT_CEF_UNPACKED_EXTENSION_LOAD_ALLOWED,
            cef_packed_extension_load_allowed: DEFAULT_CEF_PACKED_EXTENSION_LOAD_ALLOWED,
            cef_extension_install_allowed: DEFAULT_CEF_EXTENSION_INSTALL_ALLOWED,
            cef_extension_update_allowed: DEFAULT_CEF_EXTENSION_UPDATE_ALLOWED,
            cef_extension_permission_request_allowed:
                DEFAULT_CEF_EXTENSION_PERMISSION_REQUEST_ALLOWED,
            cef_extension_background_page_allowed: DEFAULT_CEF_EXTENSION_BACKGROUND_PAGE_ALLOWED,
            cef_extension_background_worker_allowed:
                DEFAULT_CEF_EXTENSION_BACKGROUND_WORKER_ALLOWED,
            cef_extension_content_script_allowed: DEFAULT_CEF_EXTENSION_CONTENT_SCRIPT_ALLOWED,
            cef_extension_storage_allowed: DEFAULT_CEF_EXTENSION_STORAGE_ALLOWED,
            cef_extension_network_request_allowed: DEFAULT_CEF_EXTENSION_NETWORK_REQUEST_ALLOWED,
            cef_extension_native_messaging_allowed: DEFAULT_CEF_EXTENSION_NATIVE_MESSAGING_ALLOWED,
            cef_extension_file_access_allowed: DEFAULT_CEF_EXTENSION_FILE_ACCESS_ALLOWED,
            cef_extension_devtools_panel_allowed: DEFAULT_CEF_EXTENSION_DEVTOOLS_PANEL_ALLOWED,
            cef_extension_management_ui_allowed: DEFAULT_CEF_EXTENSION_MANAGEMENT_UI_ALLOWED,
            cef_extension_enumeration_allowed: DEFAULT_CEF_EXTENSION_ENUMERATION_ALLOWED,
            cef_extension_import_allowed: DEFAULT_CEF_EXTENSION_IMPORT_ALLOWED,
            cef_extension_export_allowed: DEFAULT_CEF_EXTENSION_EXPORT_ALLOWED,
            cef_extension_persistence_allowed: DEFAULT_CEF_EXTENSION_PERSISTENCE_ALLOWED,
            cef_extension_local_file_read_allowed: DEFAULT_CEF_EXTENSION_LOCAL_FILE_READ_ALLOWED,
            cef_extension_local_file_write_allowed: DEFAULT_CEF_EXTENSION_LOCAL_FILE_WRITE_ALLOWED,
            cef_extension_permission_allows_extensions:
                DEFAULT_CEF_EXTENSION_PERMISSION_ALLOWS_EXTENSIONS,
        }
    }

    pub fn blocks_extensions_by_default(&self) -> bool {
        self.cef_extension_policy_present
            && self.cef_extension_permission_default == "deny"
            && self.cef_extension_permission_enforcement_mode == "locked_scaffold"
            && !self.cef_extension_handler_hook_wired
            && !self.cef_extension_load_allowed
            && !self.cef_unpacked_extension_load_allowed
            && !self.cef_packed_extension_load_allowed
            && !self.cef_extension_install_allowed
            && !self.cef_extension_update_allowed
            && !self.cef_extension_permission_request_allowed
            && !self.cef_extension_background_page_allowed
            && !self.cef_extension_background_worker_allowed
            && !self.cef_extension_content_script_allowed
            && !self.cef_extension_storage_allowed
            && !self.cef_extension_network_request_allowed
            && !self.cef_extension_native_messaging_allowed
            && !self.cef_extension_file_access_allowed
            && !self.cef_extension_devtools_panel_allowed
            && !self.cef_extension_management_ui_allowed
            && !self.cef_extension_enumeration_allowed
            && !self.cef_extension_import_allowed
            && !self.cef_extension_export_allowed
            && !self.cef_extension_persistence_allowed
            && !self.cef_extension_local_file_read_allowed
            && !self.cef_extension_local_file_write_allowed
            && !self.cef_extension_permission_allows_extensions
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CefTorProxySettingsPolicyDiagnostics {
    pub cef_tor_proxy_settings_present: bool,
    pub cef_tor_proxy_settings_state: &'static str,
    pub cef_tor_proxy_settings_mode: &'static str,
    pub cef_tor_proxy_settings_enforcement_mode: &'static str,
    pub cef_tor_proxy_settings_planned: bool,
    pub cef_tor_proxy_live_apply_enabled: bool,
    pub cef_tor_proxy_requires_tor_readiness: bool,
    pub cef_tor_proxy_no_clearnet_fallback: bool,
    pub cef_tor_proxy_external_browsing_blocked_until_ready: bool,
    pub cef_tor_proxy_bypass_list_empty: bool,
    pub cef_tor_proxy_dns_leak_warning_present: bool,
    pub cef_tor_proxy_socks_host: &'static str,
    pub cef_tor_proxy_socks_port: u16,
    pub cef_tor_proxy_scheme: &'static str,
    pub cef_tor_proxy_handler_hook_wired: bool,
}

impl CefTorProxySettingsPolicyDiagnostics {
    pub fn locked_scaffold_defaults() -> Self {
        Self {
            cef_tor_proxy_settings_present: DEFAULT_CEF_TOR_PROXY_SETTINGS_PRESENT,
            cef_tor_proxy_settings_state: DEFAULT_CEF_TOR_PROXY_SETTINGS_STATE,
            cef_tor_proxy_settings_mode: DEFAULT_CEF_TOR_PROXY_SETTINGS_MODE,
            cef_tor_proxy_settings_enforcement_mode:
                DEFAULT_CEF_TOR_PROXY_SETTINGS_ENFORCEMENT_MODE,
            cef_tor_proxy_settings_planned: DEFAULT_CEF_TOR_PROXY_SETTINGS_PLANNED,
            cef_tor_proxy_live_apply_enabled: DEFAULT_CEF_TOR_PROXY_LIVE_APPLY_ENABLED,
            cef_tor_proxy_requires_tor_readiness: DEFAULT_CEF_TOR_PROXY_REQUIRES_TOR_READINESS,
            cef_tor_proxy_no_clearnet_fallback: DEFAULT_CEF_TOR_PROXY_NO_CLEARNET_FALLBACK,
            cef_tor_proxy_external_browsing_blocked_until_ready:
                DEFAULT_CEF_TOR_PROXY_EXTERNAL_BROWSING_BLOCKED_UNTIL_READY,
            cef_tor_proxy_bypass_list_empty: DEFAULT_CEF_TOR_PROXY_BYPASS_LIST_EMPTY,
            cef_tor_proxy_dns_leak_warning_present: DEFAULT_CEF_TOR_PROXY_DNS_LEAK_WARNING_PRESENT,
            cef_tor_proxy_socks_host: DEFAULT_CEF_TOR_PROXY_SOCKS_HOST,
            cef_tor_proxy_socks_port: DEFAULT_CEF_TOR_PROXY_SOCKS_PORT,
            cef_tor_proxy_scheme: DEFAULT_CEF_TOR_PROXY_SCHEME,
            cef_tor_proxy_handler_hook_wired: DEFAULT_CEF_TOR_PROXY_HANDLER_HOOK_WIRED,
        }
    }

    pub fn blocks_live_proxy_apply_by_default(&self) -> bool {
        self.cef_tor_proxy_settings_present
            && self.cef_tor_proxy_settings_enforcement_mode == "locked_scaffold"
            && !self.cef_tor_proxy_live_apply_enabled
            && !self.cef_tor_proxy_handler_hook_wired
            && self.cef_tor_proxy_external_browsing_blocked_until_ready
            && self.cef_tor_proxy_no_clearnet_fallback
            && self.cef_tor_proxy_bypass_list_empty
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CefTorReadinessGateDiagnostics {
    pub cef_tor_readiness_gate_present: bool,
    pub cef_tor_readiness_gate_enforcement_mode: &'static str,
    pub tor_readiness_gate_enabled: bool,
    pub tor_readiness_required_for_cef_proxy: bool,
    pub tor_readiness_required_for_external_browsing: bool,
    pub tor_readiness_current_state: &'static str,
    pub cef_proxy_apply_blocked_until_tor_ready: bool,
    pub external_navigation_blocked_until_tor_ready: bool,
    pub direct_clearnet_fallback_allowed: bool,
    pub proxy_bypass_allowed: bool,
    pub network_validation_performed: bool,
    pub manual_validation_required: bool,
    pub cef_tor_readiness_gate_handler_hook_wired: bool,
}

impl CefTorReadinessGateDiagnostics {
    pub fn locked_scaffold_defaults() -> Self {
        Self {
            cef_tor_readiness_gate_present: DEFAULT_CEF_TOR_READINESS_GATE_PRESENT,
            cef_tor_readiness_gate_enforcement_mode:
                DEFAULT_CEF_TOR_READINESS_GATE_ENFORCEMENT_MODE,
            tor_readiness_gate_enabled: DEFAULT_TOR_READINESS_GATE_ENABLED,
            tor_readiness_required_for_cef_proxy: DEFAULT_TOR_READINESS_REQUIRED_FOR_CEF_PROXY,
            tor_readiness_required_for_external_browsing:
                DEFAULT_TOR_READINESS_REQUIRED_FOR_EXTERNAL_BROWSING,
            tor_readiness_current_state: DEFAULT_TOR_READINESS_CURRENT_STATE,
            cef_proxy_apply_blocked_until_tor_ready:
                DEFAULT_CEF_PROXY_APPLY_BLOCKED_UNTIL_TOR_READY,
            external_navigation_blocked_until_tor_ready:
                DEFAULT_EXTERNAL_NAVIGATION_BLOCKED_UNTIL_TOR_READY,
            direct_clearnet_fallback_allowed: DEFAULT_CLEARNET_FALLBACK_ALLOWED,
            proxy_bypass_allowed: DEFAULT_PROXY_BYPASS_ALLOWED,
            network_validation_performed: DEFAULT_NETWORK_VALIDATION_PERFORMED,
            manual_validation_required: DEFAULT_TOR_READINESS_MANUAL_VALIDATION_REQUIRED,
            cef_tor_readiness_gate_handler_hook_wired:
                DEFAULT_CEF_TOR_READINESS_GATE_HANDLER_HOOK_WIRED,
        }
    }

    pub fn blocks_runtime_unlock_by_default(&self) -> bool {
        self.cef_tor_readiness_gate_present
            && self.cef_tor_readiness_gate_enforcement_mode == "locked_scaffold"
            && self.tor_readiness_gate_enabled
            && self.cef_proxy_apply_blocked_until_tor_ready
            && self.external_navigation_blocked_until_tor_ready
            && !self.direct_clearnet_fallback_allowed
            && !self.proxy_bypass_allowed
            && !self.network_validation_performed
            && self.manual_validation_required
            && !self.cef_tor_readiness_gate_handler_hook_wired
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CefTorOptInLaunchDiagnostics {
    pub cef_tor_opt_in_launch_present: bool,
    pub cef_tor_opt_in_launch_enforcement_mode: &'static str,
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
    pub tor_control_port_label: &'static str,
    pub tor_launch_network_validation_performed: bool,
    pub tor_launch_unlocks_external_browsing: bool,
    pub cef_proxy_apply_after_launch: bool,
    pub cef_tor_opt_in_launch_handler_hook_wired: bool,
}

impl CefTorOptInLaunchDiagnostics {
    pub fn locked_scaffold_defaults() -> Self {
        let launch = plan_tor_opt_in_local_launch();
        Self {
            cef_tor_opt_in_launch_present: DEFAULT_CEF_TOR_OPT_IN_LAUNCH_PRESENT,
            cef_tor_opt_in_launch_enforcement_mode: DEFAULT_CEF_TOR_OPT_IN_LAUNCH_ENFORCEMENT_MODE,
            tor_local_launch_scaffold_enabled: launch.tor_local_launch_scaffold_enabled,
            tor_local_launch_enabled_by_default: DEFAULT_TOR_LOCAL_LAUNCH_ENABLED_BY_DEFAULT,
            tor_local_launch_requires_explicit_opt_in:
                DEFAULT_TOR_LOCAL_LAUNCH_REQUIRES_EXPLICIT_OPT_IN,
            tor_local_launch_manual_validation_only:
                DEFAULT_TOR_LOCAL_LAUNCH_MANUAL_VALIDATION_ONLY,
            tor_local_launch_state: DEFAULT_TOR_LOCAL_LAUNCH_STATE,
            tor_binary_bundled: DEFAULT_TOR_BINARY_BUNDLED,
            tor_binary_path_configured: DEFAULT_TOR_BINARY_PATH_CONFIGURED,
            tor_spawn_attempted: DEFAULT_TOR_SPAWN_ATTEMPTED,
            tor_process_supervision_live: DEFAULT_TOR_PROCESS_SUPERVISION_LIVE,
            tor_control_port_used: DEFAULT_TOR_CONTROL_PORT_USED,
            tor_socks_port_label: launch.tor_socks_port_label,
            tor_control_port_label: DEFAULT_TOR_CONTROL_PORT_LABEL,
            tor_launch_network_validation_performed:
                DEFAULT_TOR_LAUNCH_NETWORK_VALIDATION_PERFORMED,
            tor_launch_unlocks_external_browsing: DEFAULT_TOR_LAUNCH_UNLOCKS_EXTERNAL_BROWSING,
            cef_proxy_apply_after_launch: DEFAULT_CEF_PROXY_APPLY_AFTER_LAUNCH,
            cef_tor_opt_in_launch_handler_hook_wired:
                DEFAULT_CEF_TOR_OPT_IN_LAUNCH_HANDLER_HOOK_WIRED,
        }
    }

    pub fn blocks_local_launch_by_default(&self) -> bool {
        self.cef_tor_opt_in_launch_present
            && self.cef_tor_opt_in_launch_enforcement_mode == "locked_scaffold"
            && self.tor_local_launch_scaffold_enabled
            && !self.tor_local_launch_enabled_by_default
            && self.tor_local_launch_requires_explicit_opt_in
            && !self.tor_spawn_attempted
            && !self.tor_process_supervision_live
            && !self.tor_control_port_used
            && !self.tor_launch_network_validation_performed
            && !self.tor_launch_unlocks_external_browsing
            && !self.cef_proxy_apply_after_launch
            && !self.cef_tor_opt_in_launch_handler_hook_wired
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CefTorOptInLaunchCommandDiagnostics {
    pub cef_tor_opt_in_launch_command_present: bool,
    pub cef_tor_opt_in_launch_command_enforcement_mode: &'static str,
    pub tor_opt_in_launch_command_scaffold_enabled: bool,
    pub tor_opt_in_launch_command_available_for_manual_validation: bool,
    pub tor_opt_in_launch_command_enabled_by_default: bool,
    pub tor_opt_in_launch_requires_explicit_env: bool,
    pub tor_opt_in_launch_requires_binary_path: bool,
    pub tor_opt_in_launch_command_state: &'static str,
    pub tor_opt_in_launch_env_gate_label: &'static str,
    pub tor_opt_in_launch_binary_env_label: &'static str,
    pub tor_opt_in_launch_binary_bundled: bool,
    pub tor_opt_in_launch_binary_path_configured: bool,
    pub tor_opt_in_launch_spawn_attempted: bool,
    pub tor_opt_in_launch_connect_attempted: bool,
    pub tor_opt_in_launch_control_port_used: bool,
    pub tor_opt_in_launch_network_validation_performed: bool,
    pub tor_opt_in_launch_unlocks_external_browsing: bool,
    pub tor_opt_in_launch_applies_cef_proxy: bool,
    pub tor_opt_in_launch_manual_validation_only: bool,
    pub cef_tor_opt_in_launch_command_handler_hook_wired: bool,
}

impl CefTorOptInLaunchCommandDiagnostics {
    pub fn locked_scaffold_defaults() -> Self {
        let command = plan_tor_opt_in_launch_command();
        Self {
            cef_tor_opt_in_launch_command_present: DEFAULT_CEF_TOR_OPT_IN_LAUNCH_COMMAND_PRESENT,
            cef_tor_opt_in_launch_command_enforcement_mode:
                DEFAULT_CEF_TOR_OPT_IN_LAUNCH_COMMAND_ENFORCEMENT_MODE,
            tor_opt_in_launch_command_scaffold_enabled:
                DEFAULT_TOR_OPT_IN_LAUNCH_COMMAND_SCAFFOLD_ENABLED,
            tor_opt_in_launch_command_available_for_manual_validation: command
                .tor_opt_in_launch_command_available_for_manual_validation,
            tor_opt_in_launch_command_enabled_by_default:
                DEFAULT_TOR_OPT_IN_LAUNCH_COMMAND_ENABLED_BY_DEFAULT,
            tor_opt_in_launch_requires_explicit_env:
                DEFAULT_TOR_OPT_IN_LAUNCH_REQUIRES_EXPLICIT_ENV,
            tor_opt_in_launch_requires_binary_path: command.tor_opt_in_launch_requires_binary_path,
            tor_opt_in_launch_command_state: DEFAULT_TOR_OPT_IN_LAUNCH_COMMAND_STATE,
            tor_opt_in_launch_env_gate_label: command.tor_opt_in_launch_env_gate_label,
            tor_opt_in_launch_binary_env_label: command.tor_opt_in_launch_binary_env_label,
            tor_opt_in_launch_binary_bundled: command.tor_opt_in_launch_binary_bundled,
            tor_opt_in_launch_binary_path_configured: command
                .tor_opt_in_launch_binary_path_configured,
            tor_opt_in_launch_spawn_attempted: DEFAULT_TOR_OPT_IN_LAUNCH_SPAWN_ATTEMPTED,
            tor_opt_in_launch_connect_attempted: DEFAULT_TOR_OPT_IN_LAUNCH_CONNECT_ATTEMPTED,
            tor_opt_in_launch_control_port_used: DEFAULT_TOR_OPT_IN_LAUNCH_CONTROL_PORT_USED,
            tor_opt_in_launch_network_validation_performed:
                DEFAULT_TOR_OPT_IN_LAUNCH_NETWORK_VALIDATION_PERFORMED,
            tor_opt_in_launch_unlocks_external_browsing:
                DEFAULT_TOR_OPT_IN_LAUNCH_UNLOCKS_EXTERNAL_BROWSING,
            tor_opt_in_launch_applies_cef_proxy: command.tor_opt_in_launch_applies_cef_proxy,
            tor_opt_in_launch_manual_validation_only:
                DEFAULT_TOR_OPT_IN_LAUNCH_MANUAL_VALIDATION_ONLY,
            cef_tor_opt_in_launch_command_handler_hook_wired:
                DEFAULT_CEF_TOR_OPT_IN_LAUNCH_COMMAND_HANDLER_HOOK_WIRED,
        }
    }

    pub fn blocks_launch_command_by_default(&self) -> bool {
        self.cef_tor_opt_in_launch_command_present
            && self.cef_tor_opt_in_launch_command_enforcement_mode == "locked_scaffold"
            && self.tor_opt_in_launch_command_scaffold_enabled
            && !self.tor_opt_in_launch_command_enabled_by_default
            && self.tor_opt_in_launch_requires_explicit_env
            && !self.tor_opt_in_launch_spawn_attempted
            && !self.tor_opt_in_launch_connect_attempted
            && !self.tor_opt_in_launch_control_port_used
            && !self.tor_opt_in_launch_network_validation_performed
            && !self.tor_opt_in_launch_unlocks_external_browsing
            && !self.tor_opt_in_launch_applies_cef_proxy
            && self.tor_opt_in_launch_manual_validation_only
            && !self.cef_tor_opt_in_launch_command_handler_hook_wired
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionId(pub String);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SessionState {
    Created,
    WaitingForTor,
    Ready,
    Wiping,
    Closed,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SessionAction {
    Start,
    TorReady,
    NewIdentity,
    Close,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SessionEffect {
    None,
    WaitForTor,
    AllowNavigation,
    ClearActiveBrowserState,
    NewIdentityPlanned(NewIdentityPlan),
    NewIdentityCompleted(NewIdentityResult),
    WipeSession(WipePlan),
    WipeOnClose(WipePlan),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BrowserSession {
    pub id: SessionId,
    pub state: SessionState,
    pub new_identity_state: NewIdentityState,
    pub storage_policy: StoragePolicy,
    pending_wipe: Option<WipePlan>,
    pending_new_identity: Option<NewIdentityPlan>,
}

impl BrowserSession {
    pub fn new_placeholder(id: impl Into<String>, storage_policy: StoragePolicy) -> Self {
        Self {
            id: SessionId(id.into()),
            state: SessionState::Created,
            new_identity_state: NewIdentityState::Idle,
            storage_policy,
            pending_wipe: None,
            pending_new_identity: None,
        }
    }

    pub fn from_default_policies(id: impl Into<String>) -> LtorResult<Self> {
        let document =
            load_default_policy().map_err(|error| LtorError::Policy(error.to_string()))?;
        Ok(Self::new_placeholder(
            id,
            StoragePolicy::from_app_config(&document.config),
        ))
    }

    pub fn wipe_on_close_required(&self) -> bool {
        self.storage_policy.wipe_on_close
    }

    pub fn tor_detection_diagnostics(&self) -> TorDetectionDiagnostics {
        detect_passive_tor_configuration()
    }

    pub fn tor_runtime_local_binary_detection_diagnostics(
        &self,
    ) -> TorRuntimeLocalBinaryDetectionDiagnostics {
        plan_tor_runtime_local_binary_detection()
    }

    pub fn tor_runtime_opt_in_process_supervision_diagnostics(
        &self,
    ) -> TorRuntimeOptInProcessSupervisionDiagnostics {
        plan_tor_runtime_opt_in_process_supervision()
    }

    pub fn tor_runtime_readiness_from_local_process_diagnostics(
        &self,
    ) -> TorRuntimeReadinessFromLocalProcessDiagnostics {
        plan_tor_runtime_readiness_from_local_process()
    }

    pub fn tor_runtime_opt_in_launch_execution_gate_diagnostics(
        &self,
    ) -> TorRuntimeOptInLaunchExecutionGateDiagnostics {
        plan_tor_runtime_opt_in_launch_execution_gate()
    }

    pub fn tor_runtime_manual_launch_dry_run_report_diagnostics(
        &self,
    ) -> TorRuntimeManualLaunchDryRunReportDiagnostics {
        plan_tor_runtime_manual_launch_dry_run_report()
    }

    pub fn tor_runtime_manual_launch_opt_in_wire_up_diagnostics(
        &self,
    ) -> TorRuntimeManualLaunchOptInWireUpDiagnostics {
        plan_tor_runtime_manual_launch_opt_in_wire_up()
    }

    pub fn tor_runtime_private_alpha_launch_plan_review_diagnostics(
        &self,
    ) -> TorRuntimePrivateAlphaLaunchPlanReviewDiagnostics {
        plan_tor_runtime_private_alpha_launch_plan_review()
    }

    pub fn tor_runtime_private_alpha_local_execution_design_diagnostics(
        &self,
    ) -> TorRuntimePrivateAlphaLocalExecutionDesignDiagnostics {
        plan_tor_runtime_private_alpha_local_execution_design()
    }

    pub fn tor_runtime_private_alpha_local_execution_gate_diagnostics(
        &self,
    ) -> TorRuntimePrivateAlphaLocalExecutionGateDiagnostics {
        plan_tor_runtime_private_alpha_local_execution_gate()
    }

    pub fn tor_runtime_private_alpha_local_spawn_dry_run_diagnostics(
        &self,
    ) -> TorRuntimePrivateAlphaLocalSpawnDryRunDiagnostics {
        plan_tor_runtime_private_alpha_local_spawn_dry_run()
    }

    pub fn tor_runtime_private_alpha_local_spawn_opt_in_implementation_diagnostics(
        &self,
    ) -> TorRuntimePrivateAlphaLocalSpawnOptInImplementationDiagnostics {
        plan_tor_runtime_private_alpha_local_spawn_opt_in_implementation()
    }

    pub fn tor_runtime_private_alpha_local_spawn_manual_command_diagnostics(
        &self,
    ) -> TorRuntimePrivateAlphaLocalSpawnManualCommandDiagnostics {
        plan_tor_runtime_private_alpha_local_spawn_manual_command()
    }

    pub fn tor_runtime_private_alpha_local_spawn_manual_command_review_diagnostics(
        &self,
    ) -> TorRuntimePrivateAlphaLocalSpawnManualCommandReviewDiagnostics {
        plan_tor_runtime_private_alpha_local_spawn_manual_command_review()
    }

    pub fn tor_runtime_private_alpha_local_spawn_preflight_checks_diagnostics(
        &self,
    ) -> TorRuntimePrivateAlphaLocalSpawnPreflightChecksDiagnostics {
        plan_tor_runtime_private_alpha_local_spawn_preflight_checks()
    }

    pub fn tor_runtime_private_alpha_local_spawn_live_guard_review_diagnostics(
        &self,
    ) -> TorRuntimePrivateAlphaLocalSpawnLiveGuardReviewDiagnostics {
        plan_tor_runtime_private_alpha_local_spawn_live_guard_review()
    }

    pub fn tor_runtime_private_alpha_local_spawn_final_manual_review_diagnostics(
        &self,
    ) -> TorRuntimePrivateAlphaLocalSpawnFinalManualReviewDiagnostics {
        plan_tor_runtime_private_alpha_local_spawn_final_manual_review()
    }

    pub fn tor_runtime_private_alpha_local_spawn_actual_opt_in_scaffold_diagnostics(
        &self,
    ) -> TorRuntimePrivateAlphaLocalSpawnActualOptInScaffoldDiagnostics {
        plan_tor_runtime_private_alpha_local_spawn_actual_opt_in_scaffold()
    }

    pub fn tor_runtime_private_alpha_live_spawn_planning_diagnostics(
        &self,
    ) -> TorRuntimePrivateAlphaLiveSpawnPlanningDiagnostics {
        plan_tor_runtime_private_alpha_live_spawn_planning()
    }

    pub fn tor_runtime_private_alpha_live_spawn_implementation_gate_diagnostics(
        &self,
    ) -> TorRuntimePrivateAlphaLiveSpawnImplementationGateDiagnostics {
        plan_tor_runtime_private_alpha_live_spawn_implementation_gate()
    }

    pub fn tor_runtime_private_alpha_local_process_spawn_opt_in_diagnostics(
        &self,
    ) -> TorRuntimePrivateAlphaLocalProcessSpawnOptInDiagnostics {
        plan_tor_runtime_private_alpha_local_process_spawn_opt_in()
    }

    pub fn tor_runtime_private_alpha_process_handle_lifecycle_diagnostics(
        &self,
    ) -> TorRuntimePrivateAlphaProcessHandleLifecycleDiagnostics {
        plan_tor_runtime_private_alpha_process_handle_lifecycle()
    }

    pub fn tor_runtime_private_alpha_stdout_stderr_capture_diagnostics(
        &self,
    ) -> TorRuntimePrivateAlphaStdoutStderrCaptureDiagnostics {
        plan_tor_runtime_private_alpha_stdout_stderr_capture()
    }

    pub fn tor_runtime_private_alpha_bootstrap_progress_parser_diagnostics(
        &self,
    ) -> TorRuntimePrivateAlphaBootstrapProgressParserDiagnostics {
        plan_tor_runtime_private_alpha_bootstrap_progress_parser()
    }

    pub fn tor_runtime_private_alpha_readiness_from_bootstrap_diagnostics(
        &self,
    ) -> TorRuntimePrivateAlphaReadinessFromBootstrapDiagnostics {
        plan_tor_runtime_private_alpha_readiness_from_bootstrap()
    }

    pub fn tor_runtime_private_alpha_shutdown_cleanup_diagnostics(
        &self,
    ) -> TorRuntimePrivateAlphaShutdownCleanupDiagnostics {
        plan_tor_runtime_private_alpha_shutdown_cleanup()
    }

    pub fn tor_runtime_private_alpha_live_launch_manual_validation_diagnostics(
        &self,
    ) -> TorRuntimePrivateAlphaLiveLaunchManualValidationDiagnostics {
        plan_tor_runtime_private_alpha_live_launch_manual_validation()
    }

    pub fn tor_runtime_private_alpha_live_spawn_execution_opt_in_diagnostics(
        &self,
    ) -> TorRuntimePrivateAlphaLiveSpawnExecutionOptInDiagnostics {
        plan_tor_runtime_private_alpha_live_spawn_execution_opt_in()
    }

    pub fn tor_runtime_private_alpha_live_spawn_execution_implementation_diagnostics(
        &self,
    ) -> TorRuntimePrivateAlphaLiveSpawnExecutionImplementationDiagnostics {
        plan_tor_runtime_private_alpha_live_spawn_execution_implementation()
    }

    pub fn tor_runtime_private_alpha_live_process_handle_capture_diagnostics(
        &self,
    ) -> TorRuntimePrivateAlphaLiveProcessHandleCaptureDiagnostics {
        plan_tor_runtime_private_alpha_live_process_handle_capture()
    }

    pub fn tor_runtime_private_alpha_live_output_capture_diagnostics(
        &self,
    ) -> TorRuntimePrivateAlphaLiveOutputCaptureDiagnostics {
        plan_tor_runtime_private_alpha_live_output_capture()
    }

    pub fn tor_runtime_private_alpha_live_bootstrap_readiness_diagnostics(
        &self,
    ) -> TorRuntimePrivateAlphaLiveBootstrapReadinessDiagnostics {
        plan_tor_runtime_private_alpha_live_bootstrap_readiness()
    }

    pub fn tor_runtime_private_alpha_live_shutdown_cleanup_diagnostics(
        &self,
    ) -> TorRuntimePrivateAlphaLiveShutdownCleanupDiagnostics {
        plan_tor_runtime_private_alpha_live_shutdown_cleanup()
    }

    pub fn tor_runtime_private_alpha_tor_daemon_lifecycle_scaffold_diagnostics(
        &self,
    ) -> TorRuntimePrivateAlphaTorDaemonLifecycleScaffoldDiagnostics {
        plan_tor_runtime_private_alpha_tor_daemon_lifecycle_scaffold()
    }

    pub fn tor_runtime_private_alpha_tor_bootstrap_output_capture_scaffold_diagnostics(
        &self,
    ) -> TorRuntimePrivateAlphaTorBootstrapOutputCaptureScaffoldDiagnostics {
        plan_tor_runtime_private_alpha_tor_bootstrap_output_capture_scaffold()
    }

    pub fn tor_runtime_private_alpha_tor_daemon_shutdown_cleanup_scaffold_diagnostics(
        &self,
    ) -> TorRuntimePrivateAlphaTorDaemonShutdownCleanupScaffoldDiagnostics {
        plan_tor_runtime_private_alpha_tor_daemon_shutdown_cleanup_scaffold()
    }

    pub fn tor_runtime_private_alpha_tor_bootstrap_attempt_harness_scaffold_diagnostics(
        &self,
    ) -> TorRuntimePrivateAlphaTorBootstrapAttemptHarnessScaffoldDiagnostics {
        plan_tor_runtime_private_alpha_tor_bootstrap_attempt_harness_scaffold()
    }

    pub fn tor_runtime_private_alpha_tor_bootstrap_live_enable_scaffold_diagnostics(
        &self,
    ) -> TorRuntimePrivateAlphaTorBootstrapLiveEnableScaffoldDiagnostics {
        plan_tor_runtime_private_alpha_tor_bootstrap_live_enable_scaffold()
    }

    pub fn tor_runtime_private_alpha_tor_bootstrap_live_run_command_scaffold_diagnostics(
        &self,
    ) -> TorRuntimePrivateAlphaTorBootstrapLiveRunCommandScaffoldDiagnostics {
        plan_tor_runtime_private_alpha_tor_bootstrap_live_run_command_scaffold()
    }

    pub fn tor_runtime_private_alpha_tor_bootstrap_live_run_execution_scaffold_diagnostics(
        &self,
    ) -> TorRuntimePrivateAlphaTorBootstrapLiveRunExecutionScaffoldDiagnostics {
        plan_tor_runtime_private_alpha_tor_bootstrap_live_run_execution_scaffold()
    }

    pub fn tor_runtime_private_alpha_local_spawn_live_code_review_diagnostics(
        &self,
    ) -> TorRuntimePrivateAlphaLocalSpawnLiveCodeReviewDiagnostics {
        plan_tor_runtime_private_alpha_local_spawn_live_code_review()
    }

    pub fn cef_navigation_policy_diagnostics(&self) -> CefNavigationPolicyDiagnostics {
        CefNavigationPolicyDiagnostics::locked_scaffold_defaults()
    }

    pub fn cef_download_permission_diagnostics(&self) -> CefDownloadPermissionDiagnostics {
        CefDownloadPermissionDiagnostics::locked_scaffold_defaults()
    }

    pub fn cef_popup_window_policy_diagnostics(&self) -> CefPopupWindowPolicyDiagnostics {
        CefPopupWindowPolicyDiagnostics::locked_scaffold_defaults()
    }

    pub fn cef_javascript_dialog_policy_diagnostics(&self) -> CefJavascriptDialogPolicyDiagnostics {
        CefJavascriptDialogPolicyDiagnostics::locked_scaffold_defaults()
    }

    pub fn cef_context_menu_policy_diagnostics(&self) -> CefContextMenuPolicyDiagnostics {
        CefContextMenuPolicyDiagnostics::locked_scaffold_defaults()
    }

    pub fn cef_devtools_policy_diagnostics(&self) -> CefDevtoolsPolicyDiagnostics {
        CefDevtoolsPolicyDiagnostics::locked_scaffold_defaults()
    }

    pub fn cef_clipboard_policy_diagnostics(&self) -> CefClipboardPolicyDiagnostics {
        CefClipboardPolicyDiagnostics::locked_scaffold_defaults()
    }

    pub fn cef_file_dialog_policy_diagnostics(&self) -> CefFileDialogPolicyDiagnostics {
        CefFileDialogPolicyDiagnostics::locked_scaffold_defaults()
    }

    pub fn cef_permission_request_policy_diagnostics(
        &self,
    ) -> CefPermissionRequestPolicyDiagnostics {
        CefPermissionRequestPolicyDiagnostics::locked_scaffold_defaults()
    }

    pub fn cef_media_device_policy_diagnostics(&self) -> CefMediaDevicePolicyDiagnostics {
        CefMediaDevicePolicyDiagnostics::locked_scaffold_defaults()
    }

    pub fn cef_printing_policy_diagnostics(&self) -> CefPrintingPolicyDiagnostics {
        CefPrintingPolicyDiagnostics::locked_scaffold_defaults()
    }

    pub fn cef_ssl_certificate_policy_diagnostics(&self) -> CefSslCertificatePolicyDiagnostics {
        CefSslCertificatePolicyDiagnostics::locked_scaffold_defaults()
    }

    pub fn cef_request_resource_policy_diagnostics(&self) -> CefRequestResourcePolicyDiagnostics {
        CefRequestResourcePolicyDiagnostics::locked_scaffold_defaults()
    }

    pub fn cef_cookie_policy_diagnostics(&self) -> CefCookiePolicyDiagnostics {
        CefCookiePolicyDiagnostics::locked_scaffold_defaults()
    }

    pub fn cef_cache_storage_policy_diagnostics(&self) -> CefCacheStoragePolicyDiagnostics {
        CefCacheStoragePolicyDiagnostics::locked_scaffold_defaults()
    }

    pub fn cef_service_worker_policy_diagnostics(&self) -> CefServiceWorkerPolicyDiagnostics {
        CefServiceWorkerPolicyDiagnostics::locked_scaffold_defaults()
    }

    pub fn cef_extension_policy_diagnostics(&self) -> CefExtensionPolicyDiagnostics {
        CefExtensionPolicyDiagnostics::locked_scaffold_defaults()
    }

    pub fn cef_tor_proxy_planning_diagnostics(&self) -> CefTorProxyPlanningDiagnostics {
        CefTorProxyPlanningDiagnostics::scaffold_defaults()
    }

    pub fn cef_tor_proxy_settings_policy_diagnostics(
        &self,
    ) -> CefTorProxySettingsPolicyDiagnostics {
        CefTorProxySettingsPolicyDiagnostics::locked_scaffold_defaults()
    }

    pub fn cef_tor_readiness_gate_diagnostics(&self) -> CefTorReadinessGateDiagnostics {
        CefTorReadinessGateDiagnostics::locked_scaffold_defaults()
    }

    pub fn tor_readiness_gated_runtime_diagnostics(&self) -> TorReadinessGatedRuntimeDiagnostics {
        plan_tor_readiness_gated_runtime()
    }

    pub fn cef_tor_opt_in_launch_diagnostics(&self) -> CefTorOptInLaunchDiagnostics {
        CefTorOptInLaunchDiagnostics::locked_scaffold_defaults()
    }

    pub fn tor_opt_in_local_launch_diagnostics(&self) -> TorOptInLocalLaunchDiagnostics {
        plan_tor_opt_in_local_launch()
    }

    pub fn cef_tor_opt_in_launch_command_diagnostics(&self) -> CefTorOptInLaunchCommandDiagnostics {
        CefTorOptInLaunchCommandDiagnostics::locked_scaffold_defaults()
    }

    pub fn tor_opt_in_launch_command_diagnostics(&self) -> TorOptInLaunchCommandDiagnostics {
        plan_tor_opt_in_launch_command()
    }

    pub fn tor_runtime_manual_validation_plan_diagnostics(
        &self,
    ) -> TorRuntimeManualValidationPlanDiagnostics {
        plan_tor_runtime_manual_validation()
    }

    pub fn tor_runtime_readiness_status_diagnostics(&self) -> TorRuntimeReadinessStatusDiagnostics {
        plan_tor_runtime_readiness_status()
    }

    pub fn cef_proxy_apply_readiness_guard_diagnostics(
        &self,
    ) -> CefProxyApplyReadinessGuardDiagnostics {
        plan_cef_proxy_apply_readiness_guard()
    }

    pub fn cef_proxy_apply_dry_run_report_diagnostics(
        &self,
    ) -> CefProxyApplyDryRunReportDiagnostics {
        plan_cef_proxy_apply_dry_run_report()
    }

    pub fn cef_proxy_apply_opt_in_manual_path_diagnostics(
        &self,
    ) -> CefProxyApplyOptInManualPathDiagnostics {
        plan_cef_proxy_apply_opt_in_manual_path()
    }

    pub fn cef_tor_proxy_apply_gated_live_readiness_diagnostics(
        &self,
    ) -> CefTorProxyApplyGatedLiveReadinessDiagnostics {
        plan_cef_tor_proxy_apply_gated_live_readiness()
    }

    pub fn cef_external_browsing_tor_gated_unlock_diagnostics(
        &self,
    ) -> CefExternalBrowsingTorGatedUnlockDiagnostics {
        plan_cef_external_browsing_tor_gated_unlock()
    }

    pub fn private_alpha_tor_browsing_smoke_test_diagnostics(
        &self,
    ) -> PrivateAlphaTorBrowsingSmokeTestDiagnostics {
        plan_private_alpha_tor_browsing_smoke_test()
    }

    pub fn private_alpha_network_leak_manual_validation_diagnostics(
        &self,
    ) -> PrivateAlphaNetworkLeakManualValidationDiagnostics {
        plan_private_alpha_network_leak_manual_validation()
    }

    pub fn private_alpha_tor_runtime_safety_review_diagnostics(
        &self,
    ) -> PrivateAlphaTorRuntimeSafetyReviewDiagnostics {
        plan_private_alpha_tor_runtime_safety_review()
    }

    pub fn macos_private_alpha_tor_enabled_package_diagnostics(
        &self,
    ) -> MacosPrivateAlphaTorEnabledPackageDiagnostics {
        plan_macos_private_alpha_tor_enabled_package()
    }

    pub fn private_alpha_local_package_manual_validation_diagnostics(
        &self,
    ) -> PrivateAlphaLocalPackageManualValidationDiagnostics {
        plan_private_alpha_local_package_manual_validation()
    }

    pub fn tor_bootstrap_readiness_diagnostics(&self) -> TorBootstrapReadinessDiagnostics {
        resolve_passive_bootstrap_readiness(&self.tor_detection_diagnostics())
    }

    pub fn tor_supervision_diagnostics(&self) -> TorSupervisionDiagnostics {
        let manager = TorProcessManager::new(TorProcessConfig::system_default());
        supervision_diagnostics_from_manager(&manager)
    }

    pub fn browsing_locked_until_tor_ready(&self) -> bool {
        self.tor_supervision_diagnostics()
            .browsing_locked_until_tor_ready
    }

    pub fn begin_wipe(&mut self, scope: StorageScope) -> LtorResult<WipePlan> {
        if self.state == SessionState::Closed {
            return Err(LtorError::Session(
                "cannot begin wipe after session is closed".to_string(),
            ));
        }

        let plan = self
            .storage_policy
            .plan_wipe_for_scope(scope)
            .map_err(|error| LtorError::Session(error.to_string()))?;

        self.state = SessionState::Wiping;
        self.pending_wipe = Some(plan.clone());

        Ok(plan)
    }

    pub fn complete_wipe(&mut self, result: WipeResult) -> LtorResult<()> {
        if self.state != SessionState::Wiping {
            return Err(LtorError::Session(
                "cannot complete wipe when session is not wiping".to_string(),
            ));
        }

        if self.pending_wipe.is_none() {
            return Err(LtorError::Session(
                "cannot complete wipe without a pending wipe plan".to_string(),
            ));
        }

        if !result.succeeded() {
            return Err(LtorError::Session(format!(
                "session wipe did not complete: {}",
                result.errors.join("; ")
            )));
        }

        self.pending_wipe = None;
        self.state = SessionState::Closed;
        Ok(())
    }

    pub fn plan_new_identity(
        &mut self,
        request: NewIdentityRequest,
    ) -> Result<NewIdentityPlan, NewIdentityError> {
        if self.state == SessionState::Closed {
            return Err(NewIdentityError::InvalidSessionState {
                state: self.state.clone(),
            });
        }

        if self.new_identity_state == NewIdentityState::Wiping {
            return Err(NewIdentityError::AlreadyInProgress);
        }

        self.new_identity_state = NewIdentityState::Planning;

        let planner = NewIdentityPlanner::from_default_policies()?;
        let plan = planner.plan(request)?;

        self.pending_new_identity = Some(plan.clone());
        Ok(plan)
    }

    pub fn execute_new_identity_placeholder(
        &mut self,
    ) -> Result<NewIdentityResult, NewIdentityError> {
        let plan = self
            .pending_new_identity
            .clone()
            .ok_or(NewIdentityError::NoPendingPlan)?;

        if self.state == SessionState::Closed {
            return Err(NewIdentityError::InvalidSessionState {
                state: self.state.clone(),
            });
        }

        self.state = SessionState::Wiping;
        self.new_identity_state = NewIdentityState::Wiping;

        let tor_manager = TorProcessManager::new(TorProcessConfig::system_default());
        let circuit_result =
            tor_manager.request_new_circuit_placeholder(NewCircuitRequest::new_identity());

        let result = NewIdentityResult::placeholder_completed(plan, circuit_result);

        self.pending_new_identity = None;
        self.pending_wipe = None;
        self.new_identity_state = NewIdentityState::Complete;
        self.state = SessionState::Ready;

        Ok(result)
    }

    pub fn fail_new_identity(&mut self, reason: impl Into<String>) -> NewIdentityResult {
        let reason = reason.into();
        self.new_identity_state = NewIdentityState::Failed;
        if self.state == SessionState::Wiping {
            self.state = SessionState::Ready;
        }

        NewIdentityResult::failed(self.pending_new_identity.clone(), reason)
    }

    pub fn handle_action_placeholder(
        &mut self,
        action: SessionAction,
    ) -> LtorResult<SessionEffect> {
        match action {
            SessionAction::Start => {
                self.state = SessionState::WaitingForTor;
                Ok(SessionEffect::WaitForTor)
            }
            SessionAction::TorReady => {
                self.state = SessionState::Ready;
                Ok(SessionEffect::AllowNavigation)
            }
            SessionAction::NewIdentity => {
                if self.state == SessionState::Closed {
                    return Err(LtorError::Session(
                        "cannot rotate identity after session is closed".to_string(),
                    ));
                }

                let request = NewIdentityRequest::default_placeholder();
                let _plan = self
                    .plan_new_identity(request)
                    .map_err(|error| LtorError::Session(error.to_string()))?;
                let result = self
                    .execute_new_identity_placeholder()
                    .map_err(|error| LtorError::Session(error.to_string()))?;

                Ok(SessionEffect::NewIdentityCompleted(result))
            }
            SessionAction::Close => {
                if self.storage_policy.wipe_on_close {
                    self.state = SessionState::Wiping;
                } else {
                    self.state = SessionState::Closed;
                }
                Ok(SessionEffect::None)
            }
        }
    }
}

impl Display for SessionState {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Created => write!(formatter, "created"),
            Self::WaitingForTor => write!(formatter, "waiting_for_tor"),
            Self::Ready => write!(formatter, "ready"),
            Self::Wiping => write!(formatter, "wiping"),
            Self::Closed => write!(formatter, "closed"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ltor_storage_policy::StorageCategory;

    #[test]
    fn session_waits_for_tor_before_navigation() {
        let mut session = BrowserSession::new_placeholder("test-session", StoragePolicy::default());

        let effect = session
            .handle_action_placeholder(SessionAction::Start)
            .expect("start should move to waiting state");

        assert_eq!(session.state, SessionState::WaitingForTor);
        assert_eq!(effect, SessionEffect::WaitForTor);
    }

    #[test]
    fn tor_ready_marks_session_ready() {
        let mut session = BrowserSession::new_placeholder("test-session", StoragePolicy::default());
        session
            .handle_action_placeholder(SessionAction::Start)
            .expect("start should succeed");

        let effect = session
            .handle_action_placeholder(SessionAction::TorReady)
            .expect("tor ready should activate session");

        assert_eq!(effect, SessionEffect::AllowNavigation);
        assert_eq!(session.state, SessionState::Ready);
    }

    #[test]
    fn new_identity_plan_includes_storage_and_site_context_wipe() {
        let mut session = BrowserSession::new_placeholder("test-session", StoragePolicy::default());
        session
            .handle_action_placeholder(SessionAction::Start)
            .expect("start should succeed");
        session
            .handle_action_placeholder(SessionAction::TorReady)
            .expect("tor ready should activate session");

        let plan = session
            .plan_new_identity(NewIdentityRequest::default_placeholder())
            .expect("new identity plan should be created");

        assert_eq!(session.new_identity_state, NewIdentityState::Planning);
        assert!(plan.requires_storage_wipe);
        assert!(plan.requires_site_context_wipe);
        assert!(plan.requires_tor_circuit_reset);
        assert!(plan.placeholder_only);
        assert!(plan
            .storage_wipe
            .categories
            .contains(&StorageCategory::DownloadsMetadata));
        assert!(!plan.isolation_plan.scopes_to_clear.is_empty());
        assert!(plan.includes_step(NewIdentityStep::RequestNewTorCircuitPlaceholder));
    }

    #[test]
    fn new_identity_transitions_into_and_out_of_wiping_state() {
        let mut session = BrowserSession::new_placeholder("test-session", StoragePolicy::default());
        session
            .handle_action_placeholder(SessionAction::Start)
            .expect("start should succeed");
        session
            .handle_action_placeholder(SessionAction::TorReady)
            .expect("tor ready should activate session");

        session
            .plan_new_identity(NewIdentityRequest::default_placeholder())
            .expect("plan should succeed");
        assert_eq!(session.new_identity_state, NewIdentityState::Planning);

        let result = session
            .execute_new_identity_placeholder()
            .expect("placeholder execution should succeed");

        assert_eq!(session.state, SessionState::Ready);
        assert_eq!(session.new_identity_state, NewIdentityState::Complete);
        assert!(result.placeholder_only);
        assert!(!result.claims_data_was_deleted());
    }

    #[test]
    fn new_identity_warning_does_not_claim_guaranteed_anonymity() {
        let planner = NewIdentityPlanner::from_default_policies().expect("planner should load");
        let plan = planner
            .plan(NewIdentityRequest::default_placeholder())
            .expect("plan should be created");

        assert!(plan.does_not_claim_guaranteed_anonymity());
        assert!(plan.user_safe_warning.contains(NEW_IDENTITY_DISCLAIMER));
    }

    #[test]
    fn new_identity_includes_future_tor_circuit_reset_placeholder() {
        let planner = NewIdentityPlanner::from_default_policies().expect("planner should load");
        let plan = planner
            .plan(NewIdentityRequest::default_placeholder())
            .expect("plan should be created");

        assert!(plan.requires_tor_circuit_reset);
        assert!(plan.tor_circuit_result.placeholder_only);
        assert!(!plan.tor_circuit_result.succeeded);
    }

    #[test]
    fn wipe_on_close_required_uses_storage_policy() {
        let session = BrowserSession::new_placeholder("test-session", StoragePolicy::default());

        assert!(session.wipe_on_close_required());
    }

    #[test]
    fn session_can_transition_into_and_out_of_wiping_state_on_close() {
        let mut session = BrowserSession::new_placeholder("test-session", StoragePolicy::default());
        let plan = session
            .begin_wipe(test_storage_scope())
            .expect("wipe planning should succeed");

        assert_eq!(session.state, SessionState::Wiping);
        assert!(plan.remove_profile_directory);
        assert!(plan
            .categories
            .contains(&StorageCategory::DownloadsMetadata));
        assert!(plan
            .categories
            .contains(&StorageCategory::PartialDownloadTracking));

        session
            .complete_wipe(plan.placeholder_success())
            .expect("placeholder wipe result should close session");

        assert_eq!(session.state, SessionState::Closed);
    }

    #[test]
    fn session_reports_scaffold_tor_supervision_diagnostics() {
        let session = BrowserSession::new_placeholder("test-session", StoragePolicy::default());
        let diagnostics = session.tor_supervision_diagnostics();

        assert_eq!(diagnostics.tor_supervision_enabled, "scaffold_only");
        assert!(!diagnostics.tor_launch_in_normal_validation);
        assert!(diagnostics.browsing_locked_until_tor_ready);
        assert!(session.browsing_locked_until_tor_ready());
        assert!(session
            .tor_detection_diagnostics()
            .does_not_launch_or_connect());
        assert!(session
            .tor_runtime_local_binary_detection_diagnostics()
            .is_diagnostics_only_and_inert());
        assert!(session
            .tor_runtime_opt_in_process_supervision_diagnostics()
            .is_disabled_and_inert_by_default());
        assert!(session
            .tor_runtime_readiness_from_local_process_diagnostics()
            .is_disabled_and_inert_by_default());
        assert!(session
            .tor_runtime_opt_in_launch_execution_gate_diagnostics()
            .is_disabled_and_inert_by_default());
        assert!(session
            .tor_runtime_manual_launch_dry_run_report_diagnostics()
            .is_dry_run_only_and_inert());
        assert!(session
            .tor_runtime_manual_launch_opt_in_wire_up_diagnostics()
            .is_wire_up_only_and_inert());
        assert!(session
            .tor_runtime_private_alpha_launch_plan_review_diagnostics()
            .is_review_only_and_inert());
        assert!(session
            .tor_runtime_private_alpha_local_execution_design_diagnostics()
            .is_design_only_and_inert());
        assert!(session
            .tor_runtime_private_alpha_local_execution_gate_diagnostics()
            .is_disabled_and_inert_by_default());
        assert!(session
            .tor_runtime_private_alpha_local_spawn_dry_run_diagnostics()
            .is_dry_run_only_and_inert_by_default());
        assert!(session
            .tor_runtime_private_alpha_local_spawn_opt_in_implementation_diagnostics()
            .is_implementation_boundary_inert_by_default());
        assert!(session
            .tor_runtime_private_alpha_local_spawn_manual_command_diagnostics()
            .is_manual_command_scaffold_inert_by_default());
        assert!(session
            .tor_runtime_private_alpha_local_spawn_manual_command_review_diagnostics()
            .is_manual_command_review_inert_by_default());
        assert!(session
            .tor_runtime_private_alpha_local_spawn_preflight_checks_diagnostics()
            .is_preflight_checks_inert_by_default());
        assert!(session
            .tor_runtime_private_alpha_local_spawn_live_guard_review_diagnostics()
            .is_live_guard_review_inert_by_default());
        assert!(session
            .tor_runtime_private_alpha_local_spawn_final_manual_review_diagnostics()
            .is_final_manual_review_inert_by_default());
        assert!(session
            .tor_runtime_private_alpha_local_spawn_actual_opt_in_scaffold_diagnostics()
            .is_actual_opt_in_scaffold_inert_by_default());
        assert!(session
            .tor_runtime_private_alpha_live_spawn_planning_diagnostics()
            .is_live_spawn_planning_inert_by_default());
        assert!(session
            .tor_runtime_private_alpha_live_spawn_implementation_gate_diagnostics()
            .is_live_spawn_implementation_gate_inert_by_default());
        assert!(session
            .tor_runtime_private_alpha_local_process_spawn_opt_in_diagnostics()
            .is_local_process_spawn_opt_in_inert_by_default());
        assert!(session
            .tor_runtime_private_alpha_process_handle_lifecycle_diagnostics()
            .is_process_handle_lifecycle_inert_by_default());
        assert!(session
            .tor_runtime_private_alpha_stdout_stderr_capture_diagnostics()
            .is_stdout_stderr_capture_inert_by_default());
        assert!(session
            .tor_runtime_private_alpha_bootstrap_progress_parser_diagnostics()
            .is_bootstrap_progress_parser_inert_by_default());
        assert!(session
            .tor_runtime_private_alpha_readiness_from_bootstrap_diagnostics()
            .is_readiness_from_bootstrap_inert_by_default());
        assert!(session
            .tor_runtime_private_alpha_shutdown_cleanup_diagnostics()
            .is_shutdown_cleanup_inert_by_default());
        assert!(session
            .tor_runtime_private_alpha_live_launch_manual_validation_diagnostics()
            .is_live_launch_manual_validation_inert_by_default());
        assert!(session
            .tor_runtime_private_alpha_live_spawn_execution_opt_in_diagnostics()
            .is_live_spawn_execution_opt_in_inert_by_default());
        assert!(session
            .tor_runtime_private_alpha_live_spawn_execution_implementation_diagnostics()
            .is_live_spawn_execution_implementation_inert_by_default());
        assert!(session
            .tor_runtime_private_alpha_live_process_handle_capture_diagnostics()
            .is_live_process_handle_capture_inert_by_default());
        assert!(session
            .tor_runtime_private_alpha_live_output_capture_diagnostics()
            .is_live_output_capture_inert_by_default());
        assert!(session
            .tor_runtime_private_alpha_live_bootstrap_readiness_diagnostics()
            .is_live_bootstrap_readiness_inert_by_default());
        assert!(session
            .tor_runtime_private_alpha_live_shutdown_cleanup_diagnostics()
            .is_live_shutdown_cleanup_inert_by_default());
        assert!(session
            .tor_runtime_private_alpha_tor_daemon_lifecycle_scaffold_diagnostics()
            .is_daemon_lifecycle_scaffold_inert_by_default());
        assert!(session
            .tor_runtime_private_alpha_tor_bootstrap_output_capture_scaffold_diagnostics()
            .is_output_capture_scaffold_inert_by_default());
        assert!(session
            .tor_runtime_private_alpha_tor_daemon_shutdown_cleanup_scaffold_diagnostics()
            .is_shutdown_cleanup_scaffold_inert_by_default());
        assert!(session
            .tor_runtime_private_alpha_tor_bootstrap_attempt_harness_scaffold_diagnostics()
            .is_bootstrap_attempt_harness_scaffold_inert_by_default());
        assert!(session
            .tor_runtime_private_alpha_tor_bootstrap_live_enable_scaffold_diagnostics()
            .is_bootstrap_live_enable_scaffold_inert_by_default());
        assert!(session
            .tor_runtime_private_alpha_tor_bootstrap_live_run_command_scaffold_diagnostics()
            .is_bootstrap_live_run_command_scaffold_inert_by_default());
        assert!(session
            .tor_runtime_private_alpha_tor_bootstrap_live_run_execution_scaffold_diagnostics()
            .is_bootstrap_live_run_execution_scaffold_inert_by_default());
        assert!(session
            .tor_runtime_private_alpha_local_spawn_live_code_review_diagnostics()
            .is_live_code_review_inert_by_default());
        assert!(session
            .tor_bootstrap_readiness_diagnostics()
            .does_not_connect_or_verify());
        assert!(session
            .cef_tor_proxy_planning_diagnostics()
            .does_not_apply_or_enable_browsing());
        assert!(session
            .cef_tor_proxy_settings_policy_diagnostics()
            .blocks_live_proxy_apply_by_default());
        assert!(session
            .cef_tor_readiness_gate_diagnostics()
            .blocks_runtime_unlock_by_default());
        assert!(session
            .tor_readiness_gated_runtime_diagnostics()
            .keeps_cef_proxy_apply_blocked());
        assert!(session
            .tor_readiness_gated_runtime_diagnostics()
            .keeps_external_browsing_blocked());
        assert!(session
            .cef_tor_opt_in_launch_diagnostics()
            .blocks_local_launch_by_default());
        assert!(session
            .tor_opt_in_local_launch_diagnostics()
            .does_not_spawn_or_connect_by_default());
        assert!(session
            .cef_tor_opt_in_launch_command_diagnostics()
            .blocks_launch_command_by_default());
        assert!(session
            .tor_opt_in_launch_command_diagnostics()
            .is_planned_only_and_inert_by_default());
        assert!(session
            .tor_runtime_manual_validation_plan_diagnostics()
            .is_docs_and_diagnostics_only());
        assert!(session
            .tor_runtime_readiness_status_diagnostics()
            .is_diagnostics_only_and_inert());
        assert!(session
            .cef_proxy_apply_readiness_guard_diagnostics()
            .is_guarded_and_inert_by_default());
        assert!(session
            .cef_proxy_apply_dry_run_report_diagnostics()
            .is_dry_run_only_and_inert());
        assert!(session
            .cef_proxy_apply_opt_in_manual_path_diagnostics()
            .is_disabled_and_inert_by_default());
        assert!(session
            .cef_tor_proxy_apply_gated_live_readiness_diagnostics()
            .is_gated_live_readiness_inert_by_default());
        assert!(session
            .cef_external_browsing_tor_gated_unlock_diagnostics()
            .is_external_browsing_unlock_inert_by_default());
        assert!(session
            .private_alpha_tor_browsing_smoke_test_diagnostics()
            .is_smoke_test_inert_by_default());
        assert!(session
            .private_alpha_network_leak_manual_validation_diagnostics()
            .is_leak_validation_inert_by_default());
        assert!(session
            .private_alpha_tor_runtime_safety_review_diagnostics()
            .is_safety_review_conservative_and_inert_by_default());
        assert!(session
            .macos_private_alpha_tor_enabled_package_diagnostics()
            .is_macos_private_alpha_tor_enabled_package_conservative_and_inert_by_default());
        assert!(session
            .private_alpha_local_package_manual_validation_diagnostics()
            .is_local_package_manual_validation_conservative_and_inert_by_default());
        assert!(session
            .cef_navigation_policy_diagnostics()
            .keeps_external_browsing_locked());
        assert!(session
            .cef_navigation_policy_diagnostics()
            .allows_packaged_start_page_only());
        assert!(session
            .cef_download_permission_diagnostics()
            .denies_downloads_by_default());
        assert!(session
            .cef_popup_window_policy_diagnostics()
            .denies_popups_by_default());
        assert!(session
            .cef_javascript_dialog_policy_diagnostics()
            .denies_javascript_dialogs_by_default());
        assert!(session
            .cef_context_menu_policy_diagnostics()
            .suppresses_context_menus_by_default());
        assert!(session
            .cef_devtools_policy_diagnostics()
            .denies_devtools_by_default());
        assert!(session
            .cef_clipboard_policy_diagnostics()
            .denies_clipboard_by_default());
        assert!(session
            .cef_file_dialog_policy_diagnostics()
            .denies_file_dialogs_by_default());
        assert!(session
            .cef_permission_request_policy_diagnostics()
            .denies_permission_requests_by_default());
        assert!(session
            .cef_media_device_policy_diagnostics()
            .denies_media_devices_by_default());
        assert!(session
            .cef_printing_policy_diagnostics()
            .denies_printing_by_default());
        assert!(session
            .cef_ssl_certificate_policy_diagnostics()
            .fails_closed_on_ssl_by_default());
        assert!(session
            .cef_request_resource_policy_diagnostics()
            .blocks_external_resources_by_default());
        assert!(session
            .cef_cookie_policy_diagnostics()
            .blocks_cookies_by_default());
        assert!(session
            .cef_cache_storage_policy_diagnostics()
            .blocks_cache_storage_by_default());
        assert!(session
            .cef_service_worker_policy_diagnostics()
            .blocks_service_workers_by_default());
        assert!(session
            .cef_extension_policy_diagnostics()
            .blocks_extensions_by_default());
    }

    #[test]
    fn close_action_enters_wiping_when_wipe_on_close_is_required() {
        let mut session = BrowserSession::new_placeholder("test-session", StoragePolicy::default());
        let effect = session
            .handle_action_placeholder(SessionAction::Close)
            .expect("close should enter wiping state");

        assert_eq!(effect, SessionEffect::None);
        assert_eq!(session.state, SessionState::Wiping);
    }

    fn test_storage_scope() -> StorageScope {
        StorageScope::new(
            "/tmp/ltor-session-storage-test",
            "/tmp/ltor-session-storage-test/profile",
        )
        .expect("test storage scope should be valid")
    }
}
