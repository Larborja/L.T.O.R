#include "ltor_cef/cef_browser_runtime.hpp"

#include "ltor_cef/cef_browser_runtime_window.hpp"
#include "ltor_cef/cef_sdk_validation.hpp"

#include <iostream>

#ifndef LTOR_CEF_ROOT_PATH
#define LTOR_CEF_ROOT_PATH ""
#endif

#ifndef LTOR_APP_VERSION
#define LTOR_APP_VERSION "0.1.0"
#endif

#ifdef LTOR_CEF_NAVIGATION_GATE_WIRED
#include "ltor_desktop/action_gate_bridge.hpp"
#include "ltor_desktop/navigation_gate.hpp"
#endif
#ifdef LTOR_CEF_DOWNLOAD_GATE_WIRED
#include "ltor_desktop/download_gate.hpp"
#endif
#ifdef LTOR_CEF_PERMISSION_GATE_WIRED
#include "ltor_desktop/permission_gate.hpp"
#endif
#ifdef LTOR_CEF_PROTOCOL_GATE_WIRED
#include "ltor_desktop/protocol_gate.hpp"
#endif
#include "ltor_cef/cef_navigation_policy_hooks.hpp"
#include "ltor_cef/cef_download_permission_policy.hpp"
#include "ltor_cef/cef_popup_window_policy.hpp"
#include "ltor_cef/cef_javascript_dialog_policy.hpp"
#include "ltor_cef/cef_context_menu_policy.hpp"
#include "ltor_cef/cef_devtools_policy.hpp"
#include "ltor_cef/cef_clipboard_policy.hpp"
#include "ltor_cef/cef_file_dialog_policy.hpp"
#include "ltor_cef/cef_permission_request_policy.hpp"
#include "ltor_cef/cef_media_device_policy.hpp"
#include "ltor_cef/cef_printing_policy.hpp"
#include "ltor_cef/cef_ssl_certificate_policy.hpp"
#include "ltor_cef/cef_keychain_safe_storage_avoidance.hpp"
#include "ltor_cef/cef_request_resource_policy.hpp"
#include "ltor_cef/cef_cookie_policy.hpp"
#include "ltor_cef/cef_cache_storage_policy.hpp"
#include "ltor_cef/cef_service_worker_policy.hpp"
#include "ltor_cef/cef_extension_policy.hpp"
#include "ltor_cef/cef_proxy_settings.hpp"
#include "ltor_cef/cef_tor_proxy_settings.hpp"
#include "ltor_cef/cef_tor_readiness_gate.hpp"
#include "ltor_cef/cef_proxy_apply_opt_in_manual_path.hpp"
#include "ltor_cef/cef_proxy_apply_dry_run_report.hpp"
#include "ltor_cef/cef_proxy_apply_readiness_guard.hpp"
#include "ltor_cef/cef_tor_opt_in_launch.hpp"
#include "ltor_cef/cef_tor_opt_in_launch_command.hpp"
#ifdef LTOR_CEF_STORAGE_SETTINGS_WIRED
#include "ltor_cef/cef_ephemeral_storage.hpp"
#include "ltor_cef/cef_storage_settings.hpp"
#endif
#ifdef LTOR_CEF_FINGERPRINT_PREFERENCES_WIRED
#include "ltor_cef/cef_fingerprint_preferences.hpp"
#endif

namespace ltor_cef {

namespace {

#ifdef LTOR_CEF_NAVIGATION_GATE_WIRED
ltor_desktop::ActionGateSummary action_gate_summary_from_config(
    const CefBrowserRuntimeConfig& config) {
  ltor_desktop::ActionGateSummary summary = ltor_desktop::default_action_gate_summary();
  summary.policy_loaded = true;
  summary.tor_can_browse = config.tor_can_browse;
  summary.session_wipe_in_progress = config.session_wipe_in_progress;
  summary.sample_navigation_https_decision = "defer";
  summary.sample_navigation_https_reason =
      config.tor_can_browse ? "cef_enforcement_placeholder" : "tor_not_ready";
  summary.sample_navigation_file_decision =
      config.tor_can_browse ? "block" : "defer";
  summary.sample_navigation_file_reason =
      config.tor_can_browse ? "file_url_blocked" : "tor_not_ready";
  return summary;
}

NavigationGatePlaceholderResult from_navigation_gate_decision(
    const ltor_desktop::NavigationGateDecision& decision) {
  return NavigationGatePlaceholderResult{
      decision.decision == ltor_desktop::CefHookDecision::Allow,
      decision.decision == ltor_desktop::CefHookDecision::Defer,
      decision.decision == ltor_desktop::CefHookDecision::Block,
      decision.reason_code,
      decision.user_safe_message,
      decision.placeholder_only,
      decision.tor_readiness_required,
  };
}
#endif

void apply_policy_hooks_to_runtime_summary(
    CefRuntimeConfigSummary& summary,
    const CefNavigationPolicyHooksSummary& policy) {
  summary.cef_navigation_policy_hooks_present = policy.cef_navigation_policy_hooks_present;
  summary.cef_navigation_default_action = policy.cef_navigation_default_action;
  summary.cef_resource_load_policy = policy.cef_resource_load_policy;
  summary.cef_popup_policy = policy.cef_popup_policy;
  summary.cef_download_policy = policy.cef_download_policy;
  summary.cef_external_protocol_policy = policy.cef_external_protocol_policy;
  summary.cef_permission_prompt_policy = policy.cef_permission_prompt_policy;
  summary.cef_local_file_policy = policy.cef_local_file_policy;
  summary.cef_policy_enforcement_mode = policy.cef_policy_enforcement_mode;
  summary.cef_policy_allows_external_browsing = policy.cef_policy_allows_external_browsing;
}

void apply_download_permission_policy_to_runtime_summary(
    CefRuntimeConfigSummary& summary,
    const CefDownloadPermissionPolicySummary& policy) {
  summary.cef_download_permission_policy_present = policy.cef_download_permission_policy_present;
  summary.cef_download_permission_default = policy.cef_download_permission_default;
  summary.cef_download_permission_enforcement_mode =
      policy.cef_download_permission_enforcement_mode;
  summary.cef_download_handler_hook_wired = policy.cef_download_handler_hook_wired;
  summary.cef_download_save_dialog_allowed = policy.cef_download_save_dialog_allowed;
  summary.cef_download_auto_open_allowed = policy.cef_download_auto_open_allowed;
  summary.cef_download_metadata_persistence_allowed =
      policy.cef_download_metadata_persistence_allowed;
  summary.cef_download_allows_external_urls = policy.cef_download_allows_external_urls;
  summary.cef_download_permission_allows_downloads =
      policy.cef_download_permission_allows_downloads;
}

void apply_popup_window_policy_to_runtime_summary(
    CefRuntimeConfigSummary& summary,
    const CefPopupWindowPolicySummary& policy) {
  summary.cef_popup_window_policy_present = policy.cef_popup_window_policy_present;
  summary.cef_popup_window_permission_default = policy.cef_popup_window_permission_default;
  summary.cef_popup_window_permission_enforcement_mode =
      policy.cef_popup_window_permission_enforcement_mode;
  summary.cef_popup_handler_hook_wired = policy.cef_popup_handler_hook_wired;
  summary.cef_popup_new_tab_allowed = policy.cef_popup_new_tab_allowed;
  summary.cef_popup_target_blank_allowed = policy.cef_popup_target_blank_allowed;
  summary.cef_popup_secondary_window_allowed = policy.cef_popup_secondary_window_allowed;
  summary.cef_popup_system_browser_allowed = policy.cef_popup_system_browser_allowed;
  summary.cef_popup_allows_external_urls = policy.cef_popup_allows_external_urls;
  summary.cef_popup_permission_allows_popups = policy.cef_popup_permission_allows_popups;
}

void apply_javascript_dialog_policy_to_runtime_summary(
    CefRuntimeConfigSummary& summary,
    const CefJavascriptDialogPolicySummary& policy) {
  summary.cef_javascript_dialog_policy_present = policy.cef_javascript_dialog_policy_present;
  summary.cef_javascript_dialog_permission_default =
      policy.cef_javascript_dialog_permission_default;
  summary.cef_javascript_dialog_permission_enforcement_mode =
      policy.cef_javascript_dialog_permission_enforcement_mode;
  summary.cef_javascript_dialog_handler_hook_wired = policy.cef_javascript_dialog_handler_hook_wired;
  summary.cef_javascript_dialog_alert_allowed = policy.cef_javascript_dialog_alert_allowed;
  summary.cef_javascript_dialog_confirm_allowed = policy.cef_javascript_dialog_confirm_allowed;
  summary.cef_javascript_dialog_prompt_allowed = policy.cef_javascript_dialog_prompt_allowed;
  summary.cef_javascript_dialog_beforeunload_allowed =
      policy.cef_javascript_dialog_beforeunload_allowed;
  summary.cef_javascript_dialog_native_ui_allowed = policy.cef_javascript_dialog_native_ui_allowed;
  summary.cef_javascript_dialog_permission_allows_dialogs =
      policy.cef_javascript_dialog_permission_allows_dialogs;
}

void apply_context_menu_policy_to_runtime_summary(
    CefRuntimeConfigSummary& summary,
    const CefContextMenuPolicySummary& policy) {
  summary.cef_context_menu_policy_present = policy.cef_context_menu_policy_present;
  summary.cef_context_menu_permission_default = policy.cef_context_menu_permission_default;
  summary.cef_context_menu_permission_enforcement_mode =
      policy.cef_context_menu_permission_enforcement_mode;
  summary.cef_context_menu_handler_hook_wired = policy.cef_context_menu_handler_hook_wired;
  summary.cef_context_menu_display_allowed = policy.cef_context_menu_display_allowed;
  summary.cef_context_menu_navigation_commands_allowed =
      policy.cef_context_menu_navigation_commands_allowed;
  summary.cef_context_menu_save_download_commands_allowed =
      policy.cef_context_menu_save_download_commands_allowed;
  summary.cef_context_menu_copy_link_commands_allowed =
      policy.cef_context_menu_copy_link_commands_allowed;
  summary.cef_context_menu_inspect_devtools_allowed =
      policy.cef_context_menu_inspect_devtools_allowed;
  summary.cef_context_menu_print_view_source_allowed =
      policy.cef_context_menu_print_view_source_allowed;
  summary.cef_context_menu_open_new_tab_window_allowed =
      policy.cef_context_menu_open_new_tab_window_allowed;
  summary.cef_context_menu_system_browser_allowed = policy.cef_context_menu_system_browser_allowed;
  summary.cef_context_menu_permission_allows_menus = policy.cef_context_menu_permission_allows_menus;
}

void apply_devtools_policy_to_runtime_summary(CefRuntimeConfigSummary& summary,
                                              const CefDevtoolsPolicySummary& policy) {
  summary.cef_devtools_policy_present = policy.cef_devtools_policy_present;
  summary.cef_devtools_permission_default = policy.cef_devtools_permission_default;
  summary.cef_devtools_permission_enforcement_mode = policy.cef_devtools_permission_enforcement_mode;
  summary.cef_devtools_handler_hook_wired = policy.cef_devtools_handler_hook_wired;
  summary.cef_devtools_show_allowed = policy.cef_devtools_show_allowed;
  summary.cef_devtools_inspect_element_allowed = policy.cef_devtools_inspect_element_allowed;
  summary.cef_devtools_remote_debugging_allowed = policy.cef_devtools_remote_debugging_allowed;
  summary.cef_devtools_debug_ui_allowed = policy.cef_devtools_debug_ui_allowed;
  summary.cef_devtools_remote_debugging_port_exposed =
      policy.cef_devtools_remote_debugging_port_exposed;
  summary.cef_devtools_permission_allows_devtools = policy.cef_devtools_permission_allows_devtools;
}

void apply_clipboard_policy_to_runtime_summary(CefRuntimeConfigSummary& summary,
                                               const CefClipboardPolicySummary& policy) {
  summary.cef_clipboard_policy_present = policy.cef_clipboard_policy_present;
  summary.cef_clipboard_permission_default = policy.cef_clipboard_permission_default;
  summary.cef_clipboard_permission_enforcement_mode =
      policy.cef_clipboard_permission_enforcement_mode;
  summary.cef_clipboard_handler_hook_wired = policy.cef_clipboard_handler_hook_wired;
  summary.cef_clipboard_read_allowed = policy.cef_clipboard_read_allowed;
  summary.cef_clipboard_write_allowed = policy.cef_clipboard_write_allowed;
  summary.cef_clipboard_copy_command_allowed = policy.cef_clipboard_copy_command_allowed;
  summary.cef_clipboard_cut_command_allowed = policy.cef_clipboard_cut_command_allowed;
  summary.cef_clipboard_paste_command_allowed = policy.cef_clipboard_paste_command_allowed;
  summary.cef_clipboard_paste_and_match_style_command_allowed =
      policy.cef_clipboard_paste_and_match_style_command_allowed;
  summary.cef_clipboard_native_permission_prompt_allowed =
      policy.cef_clipboard_native_permission_prompt_allowed;
  summary.cef_clipboard_permission_allows_clipboard =
      policy.cef_clipboard_permission_allows_clipboard;
}

void apply_file_dialog_policy_to_runtime_summary(CefRuntimeConfigSummary& summary,
                                                 const CefFileDialogPolicySummary& policy) {
  summary.cef_file_dialog_policy_present = policy.cef_file_dialog_policy_present;
  summary.cef_file_dialog_permission_default = policy.cef_file_dialog_permission_default;
  summary.cef_file_dialog_permission_enforcement_mode =
      policy.cef_file_dialog_permission_enforcement_mode;
  summary.cef_file_dialog_handler_hook_wired = policy.cef_file_dialog_handler_hook_wired;
  summary.cef_file_dialog_open_file_allowed = policy.cef_file_dialog_open_file_allowed;
  summary.cef_file_dialog_open_multiple_files_allowed =
      policy.cef_file_dialog_open_multiple_files_allowed;
  summary.cef_file_dialog_open_directory_allowed = policy.cef_file_dialog_open_directory_allowed;
  summary.cef_file_dialog_save_file_allowed = policy.cef_file_dialog_save_file_allowed;
  summary.cef_file_dialog_upload_file_allowed = policy.cef_file_dialog_upload_file_allowed;
  summary.cef_file_dialog_native_chooser_allowed = policy.cef_file_dialog_native_chooser_allowed;
  summary.cef_file_dialog_permission_allows_file_dialogs =
      policy.cef_file_dialog_permission_allows_file_dialogs;
}

void apply_permission_request_policy_to_runtime_summary(
    CefRuntimeConfigSummary& summary,
    const CefPermissionRequestPolicySummary& policy) {
  summary.cef_permission_request_policy_present = policy.cef_permission_request_policy_present;
  summary.cef_permission_request_default = policy.cef_permission_request_default;
  summary.cef_permission_request_enforcement_mode =
      policy.cef_permission_request_enforcement_mode;
  summary.cef_permission_request_handler_hook_wired = policy.cef_permission_request_handler_hook_wired;
  summary.cef_permission_request_geolocation_allowed =
      policy.cef_permission_request_geolocation_allowed;
  summary.cef_permission_request_notifications_allowed =
      policy.cef_permission_request_notifications_allowed;
  summary.cef_permission_request_camera_allowed = policy.cef_permission_request_camera_allowed;
  summary.cef_permission_request_microphone_allowed =
      policy.cef_permission_request_microphone_allowed;
  summary.cef_permission_request_media_capture_allowed =
      policy.cef_permission_request_media_capture_allowed;
  summary.cef_permission_request_midi_allowed = policy.cef_permission_request_midi_allowed;
  summary.cef_permission_request_sensors_allowed = policy.cef_permission_request_sensors_allowed;
  summary.cef_permission_request_pointer_lock_allowed =
      policy.cef_permission_request_pointer_lock_allowed;
  summary.cef_permission_request_fullscreen_allowed =
      policy.cef_permission_request_fullscreen_allowed;
  summary.cef_permission_request_background_sync_allowed =
      policy.cef_permission_request_background_sync_allowed;
  summary.cef_permission_request_persistent_storage_allowed =
      policy.cef_permission_request_persistent_storage_allowed;
  summary.cef_permission_request_idle_detection_allowed =
      policy.cef_permission_request_idle_detection_allowed;
  summary.cef_permission_request_serial_allowed = policy.cef_permission_request_serial_allowed;
  summary.cef_permission_request_hid_allowed = policy.cef_permission_request_hid_allowed;
  summary.cef_permission_request_bluetooth_allowed =
      policy.cef_permission_request_bluetooth_allowed;
  summary.cef_permission_request_native_prompt_allowed =
      policy.cef_permission_request_native_prompt_allowed;
  summary.cef_permission_request_allows_permissions =
      policy.cef_permission_request_allows_permissions;
}

void apply_media_device_policy_to_runtime_summary(CefRuntimeConfigSummary& summary,
                                                  const CefMediaDevicePolicySummary& policy) {
  summary.cef_media_device_policy_present = policy.cef_media_device_policy_present;
  summary.cef_media_device_permission_default = policy.cef_media_device_permission_default;
  summary.cef_media_device_permission_enforcement_mode =
      policy.cef_media_device_permission_enforcement_mode;
  summary.cef_media_device_handler_hook_wired = policy.cef_media_device_handler_hook_wired;
  summary.cef_media_device_camera_allowed = policy.cef_media_device_camera_allowed;
  summary.cef_media_device_microphone_allowed = policy.cef_media_device_microphone_allowed;
  summary.cef_media_device_audio_capture_allowed = policy.cef_media_device_audio_capture_allowed;
  summary.cef_media_device_video_capture_allowed = policy.cef_media_device_video_capture_allowed;
  summary.cef_media_device_screen_capture_allowed = policy.cef_media_device_screen_capture_allowed;
  summary.cef_media_device_display_capture_allowed =
      policy.cef_media_device_display_capture_allowed;
  summary.cef_media_device_enumeration_allowed = policy.cef_media_device_enumeration_allowed;
  summary.cef_media_device_get_user_media_allowed =
      policy.cef_media_device_get_user_media_allowed;
  summary.cef_media_device_native_prompt_allowed = policy.cef_media_device_native_prompt_allowed;
  summary.cef_media_device_macos_privacy_permissions_requested =
      policy.cef_media_device_macos_privacy_permissions_requested;
  summary.cef_media_device_permission_allows_media_devices =
      policy.cef_media_device_permission_allows_media_devices;
}

void apply_printing_policy_to_runtime_summary(CefRuntimeConfigSummary& summary,
                                              const CefPrintingPolicySummary& policy) {
  summary.cef_printing_policy_present = policy.cef_printing_policy_present;
  summary.cef_printing_permission_default = policy.cef_printing_permission_default;
  summary.cef_printing_permission_enforcement_mode =
      policy.cef_printing_permission_enforcement_mode;
  summary.cef_printing_handler_hook_wired = policy.cef_printing_handler_hook_wired;
  summary.cef_printing_dialog_allowed = policy.cef_printing_dialog_allowed;
  summary.cef_printing_silent_print_allowed = policy.cef_printing_silent_print_allowed;
  summary.cef_printing_print_to_pdf_allowed = policy.cef_printing_print_to_pdf_allowed;
  summary.cef_printing_system_printer_allowed = policy.cef_printing_system_printer_allowed;
  summary.cef_printing_page_setup_allowed = policy.cef_printing_page_setup_allowed;
  summary.cef_printing_print_preview_allowed = policy.cef_printing_print_preview_allowed;
  summary.cef_printing_file_output_path_allowed = policy.cef_printing_file_output_path_allowed;
  summary.cef_printing_pdf_output_path_allowed = policy.cef_printing_pdf_output_path_allowed;
  summary.cef_printing_native_prompt_allowed = policy.cef_printing_native_prompt_allowed;
  summary.cef_printing_local_file_output_allowed = policy.cef_printing_local_file_output_allowed;
  summary.cef_printing_permission_allows_printing = policy.cef_printing_permission_allows_printing;
}

void apply_ssl_certificate_policy_to_runtime_summary(
    CefRuntimeConfigSummary& summary,
    const CefSslCertificatePolicySummary& policy) {
  summary.cef_ssl_certificate_policy_present = policy.cef_ssl_certificate_policy_present;
  summary.cef_ssl_certificate_permission_default = policy.cef_ssl_certificate_permission_default;
  summary.cef_ssl_certificate_permission_enforcement_mode =
      policy.cef_ssl_certificate_permission_enforcement_mode;
  summary.cef_ssl_certificate_handler_hook_wired = policy.cef_ssl_certificate_handler_hook_wired;
  summary.cef_ssl_certificate_error_bypass_allowed =
      policy.cef_ssl_certificate_error_bypass_allowed;
  summary.cef_ssl_certificate_exception_allowed = policy.cef_ssl_certificate_exception_allowed;
  summary.cef_ssl_insecure_tls_fallback_allowed = policy.cef_ssl_insecure_tls_fallback_allowed;
  summary.cef_ssl_mixed_content_bypass_allowed = policy.cef_ssl_mixed_content_bypass_allowed;
  summary.cef_ssl_hsts_bypass_allowed = policy.cef_ssl_hsts_bypass_allowed;
  summary.cef_ssl_client_certificate_prompt_allowed =
      policy.cef_ssl_client_certificate_prompt_allowed;
  summary.cef_ssl_certificate_viewer_allowed = policy.cef_ssl_certificate_viewer_allowed;
  summary.cef_ssl_certificate_export_allowed = policy.cef_ssl_certificate_export_allowed;
  summary.cef_ssl_keychain_access_allowed = policy.cef_ssl_keychain_access_allowed;
  summary.cef_ssl_trust_store_automation_allowed = policy.cef_ssl_trust_store_automation_allowed;
  summary.cef_ssl_certificate_fetch_allowed = policy.cef_ssl_certificate_fetch_allowed;
  summary.cef_ssl_native_prompt_allowed = policy.cef_ssl_native_prompt_allowed;
  summary.cef_ssl_certificate_permission_allows_bypass =
      policy.cef_ssl_certificate_permission_allows_bypass;
}

void apply_request_resource_policy_to_runtime_summary(
    CefRuntimeConfigSummary& summary,
    const CefRequestResourcePolicySummary& policy) {
  summary.cef_request_resource_policy_present = policy.cef_request_resource_policy_present;
  summary.cef_request_resource_permission_default = policy.cef_request_resource_permission_default;
  summary.cef_request_resource_permission_enforcement_mode =
      policy.cef_request_resource_permission_enforcement_mode;
  summary.cef_request_resource_handler_hook_wired = policy.cef_request_resource_handler_hook_wired;
  summary.cef_request_resource_external_requests_allowed =
      policy.cef_request_resource_external_requests_allowed;
  summary.cef_request_resource_direct_clearnet_allowed =
      policy.cef_request_resource_direct_clearnet_allowed;
  summary.cef_request_resource_websocket_allowed = policy.cef_request_resource_websocket_allowed;
  summary.cef_request_resource_webrtc_allowed = policy.cef_request_resource_webrtc_allowed;
  summary.cef_request_resource_redirect_external_allowed =
      policy.cef_request_resource_redirect_external_allowed;
  summary.cef_request_resource_third_party_allowed =
      policy.cef_request_resource_third_party_allowed;
  summary.cef_request_resource_mixed_content_allowed =
      policy.cef_request_resource_mixed_content_allowed;
  summary.cef_request_resource_non_local_scheme_allowed =
      policy.cef_request_resource_non_local_scheme_allowed;
  summary.cef_request_resource_file_scheme_allowed =
      policy.cef_request_resource_file_scheme_allowed;
  summary.cef_request_resource_data_scheme_allowed =
      policy.cef_request_resource_data_scheme_allowed;
  summary.cef_request_resource_blob_scheme_allowed =
      policy.cef_request_resource_blob_scheme_allowed;
  summary.cef_request_resource_about_scheme_allowed =
      policy.cef_request_resource_about_scheme_allowed;
  summary.cef_request_resource_custom_scheme_allowed =
      policy.cef_request_resource_custom_scheme_allowed;
  summary.cef_request_resource_subresource_allowed =
      policy.cef_request_resource_subresource_allowed;
  summary.cef_request_resource_script_allowed = policy.cef_request_resource_script_allowed;
  summary.cef_request_resource_xhr_fetch_allowed = policy.cef_request_resource_xhr_fetch_allowed;
  summary.cef_request_resource_packaged_local_start_page_only =
      policy.cef_request_resource_packaged_local_start_page_only;
  summary.cef_request_resource_local_file_read_allowed =
      policy.cef_request_resource_local_file_read_allowed;
  summary.cef_request_resource_local_file_write_allowed =
      policy.cef_request_resource_local_file_write_allowed;
  summary.cef_request_resource_fetch_performed = policy.cef_request_resource_fetch_performed;
  summary.cef_request_resource_permission_allows_external_resources =
      policy.cef_request_resource_permission_allows_external_resources;
}

void apply_cookie_policy_to_runtime_summary(CefRuntimeConfigSummary& summary,
                                            const CefCookiePolicySummary& policy) {
  summary.cef_cookie_policy_present = policy.cef_cookie_policy_present;
  summary.cef_cookie_permission_default = policy.cef_cookie_permission_default;
  summary.cef_cookie_permission_enforcement_mode = policy.cef_cookie_permission_enforcement_mode;
  summary.cef_cookie_handler_hook_wired = policy.cef_cookie_handler_hook_wired;
  summary.cef_cookie_read_allowed = policy.cef_cookie_read_allowed;
  summary.cef_cookie_write_allowed = policy.cef_cookie_write_allowed;
  summary.cef_cookie_session_allowed = policy.cef_cookie_session_allowed;
  summary.cef_cookie_persistent_allowed = policy.cef_cookie_persistent_allowed;
  summary.cef_cookie_third_party_allowed = policy.cef_cookie_third_party_allowed;
  summary.cef_cookie_cross_site_allowed = policy.cef_cookie_cross_site_allowed;
  summary.cef_cookie_same_site_bypass_allowed = policy.cef_cookie_same_site_bypass_allowed;
  summary.cef_cookie_secure_downgrade_allowed = policy.cef_cookie_secure_downgrade_allowed;
  summary.cef_cookie_delete_allowed = policy.cef_cookie_delete_allowed;
  summary.cef_cookie_clear_allowed = policy.cef_cookie_clear_allowed;
  summary.cef_cookie_persistence_allowed = policy.cef_cookie_persistence_allowed;
  summary.cef_cookie_manager_access_allowed = policy.cef_cookie_manager_access_allowed;
  summary.cef_cookie_enumeration_allowed = policy.cef_cookie_enumeration_allowed;
  summary.cef_cookie_import_allowed = policy.cef_cookie_import_allowed;
  summary.cef_cookie_export_allowed = policy.cef_cookie_export_allowed;
  summary.cef_cookie_local_file_read_allowed = policy.cef_cookie_local_file_read_allowed;
  summary.cef_cookie_local_file_write_allowed = policy.cef_cookie_local_file_write_allowed;
  summary.cef_cookie_permission_allows_cookies = policy.cef_cookie_permission_allows_cookies;
}

void apply_cache_storage_policy_to_runtime_summary(
    CefRuntimeConfigSummary& summary,
    const CefCacheStoragePolicySummary& policy) {
  summary.cef_cache_storage_policy_present = policy.cef_cache_storage_policy_present;
  summary.cef_cache_storage_permission_default = policy.cef_cache_storage_permission_default;
  summary.cef_cache_storage_permission_enforcement_mode =
      policy.cef_cache_storage_permission_enforcement_mode;
  summary.cef_cache_storage_handler_hook_wired = policy.cef_cache_storage_handler_hook_wired;
  summary.cef_http_cache_allowed = policy.cef_http_cache_allowed;
  summary.cef_disk_cache_allowed = policy.cef_disk_cache_allowed;
  summary.cef_memory_cache_persistence_allowed = policy.cef_memory_cache_persistence_allowed;
  summary.cef_local_storage_allowed = policy.cef_local_storage_allowed;
  summary.cef_session_storage_allowed = policy.cef_session_storage_allowed;
  summary.cef_indexed_db_allowed = policy.cef_indexed_db_allowed;
  summary.cef_cache_storage_api_allowed = policy.cef_cache_storage_api_allowed;
  summary.cef_web_sql_allowed = policy.cef_web_sql_allowed;
  summary.cef_dom_storage_allowed = policy.cef_dom_storage_allowed;
  summary.cef_quota_persistent_storage_allowed = policy.cef_quota_persistent_storage_allowed;
  summary.cef_storage_bucket_allowed = policy.cef_storage_bucket_allowed;
  summary.cef_filesystem_api_allowed = policy.cef_filesystem_api_allowed;
  summary.cef_origin_storage_allowed = policy.cef_origin_storage_allowed;
  summary.cef_third_party_storage_allowed = policy.cef_third_party_storage_allowed;
  summary.cef_storage_enumeration_allowed = policy.cef_storage_enumeration_allowed;
  summary.cef_storage_clear_allowed = policy.cef_storage_clear_allowed;
  summary.cef_storage_persistence_allowed = policy.cef_storage_persistence_allowed;
  summary.cef_storage_local_file_read_allowed = policy.cef_storage_local_file_read_allowed;
  summary.cef_storage_local_file_write_allowed = policy.cef_storage_local_file_write_allowed;
  summary.cef_cache_storage_permission_allows_storage =
      policy.cef_cache_storage_permission_allows_storage;
}

void apply_service_worker_policy_to_runtime_summary(
    CefRuntimeConfigSummary& summary,
    const CefServiceWorkerPolicySummary& policy) {
  summary.cef_service_worker_policy_present = policy.cef_service_worker_policy_present;
  summary.cef_service_worker_permission_default = policy.cef_service_worker_permission_default;
  summary.cef_service_worker_permission_enforcement_mode =
      policy.cef_service_worker_permission_enforcement_mode;
  summary.cef_service_worker_handler_hook_wired = policy.cef_service_worker_handler_hook_wired;
  summary.cef_service_worker_registration_allowed = policy.cef_service_worker_registration_allowed;
  summary.cef_service_worker_activation_allowed = policy.cef_service_worker_activation_allowed;
  summary.cef_service_worker_update_allowed = policy.cef_service_worker_update_allowed;
  summary.cef_service_worker_fetch_interception_allowed =
      policy.cef_service_worker_fetch_interception_allowed;
  summary.cef_service_worker_script_load_allowed = policy.cef_service_worker_script_load_allowed;
  summary.cef_service_worker_storage_allowed = policy.cef_service_worker_storage_allowed;
  summary.cef_offline_cache_allowed = policy.cef_offline_cache_allowed;
  summary.cef_background_sync_allowed = policy.cef_background_sync_allowed;
  summary.cef_periodic_background_sync_allowed = policy.cef_periodic_background_sync_allowed;
  summary.cef_push_notification_allowed = policy.cef_push_notification_allowed;
  summary.cef_notification_display_allowed = policy.cef_notification_display_allowed;
  summary.cef_third_party_service_worker_allowed = policy.cef_third_party_service_worker_allowed;
  summary.cef_service_worker_enumeration_allowed = policy.cef_service_worker_enumeration_allowed;
  summary.cef_service_worker_unregister_allowed = policy.cef_service_worker_unregister_allowed;
  summary.cef_service_worker_clear_allowed = policy.cef_service_worker_clear_allowed;
  summary.cef_service_worker_persistence_allowed = policy.cef_service_worker_persistence_allowed;
  summary.cef_service_worker_local_file_read_allowed =
      policy.cef_service_worker_local_file_read_allowed;
  summary.cef_service_worker_local_file_write_allowed =
      policy.cef_service_worker_local_file_write_allowed;
  summary.cef_service_worker_permission_allows_service_workers =
      policy.cef_service_worker_permission_allows_service_workers;
}

void apply_extension_policy_to_runtime_summary(CefRuntimeConfigSummary& summary,
                                             const CefExtensionPolicySummary& policy) {
  summary.cef_extension_policy_present = policy.cef_extension_policy_present;
  summary.cef_extension_permission_default = policy.cef_extension_permission_default;
  summary.cef_extension_permission_enforcement_mode =
      policy.cef_extension_permission_enforcement_mode;
  summary.cef_extension_handler_hook_wired = policy.cef_extension_handler_hook_wired;
  summary.cef_extension_load_allowed = policy.cef_extension_load_allowed;
  summary.cef_unpacked_extension_load_allowed = policy.cef_unpacked_extension_load_allowed;
  summary.cef_packed_extension_load_allowed = policy.cef_packed_extension_load_allowed;
  summary.cef_extension_install_allowed = policy.cef_extension_install_allowed;
  summary.cef_extension_update_allowed = policy.cef_extension_update_allowed;
  summary.cef_extension_permission_request_allowed = policy.cef_extension_permission_request_allowed;
  summary.cef_extension_background_page_allowed = policy.cef_extension_background_page_allowed;
  summary.cef_extension_background_worker_allowed = policy.cef_extension_background_worker_allowed;
  summary.cef_extension_content_script_allowed = policy.cef_extension_content_script_allowed;
  summary.cef_extension_storage_allowed = policy.cef_extension_storage_allowed;
  summary.cef_extension_network_request_allowed = policy.cef_extension_network_request_allowed;
  summary.cef_extension_native_messaging_allowed = policy.cef_extension_native_messaging_allowed;
  summary.cef_extension_file_access_allowed = policy.cef_extension_file_access_allowed;
  summary.cef_extension_devtools_panel_allowed = policy.cef_extension_devtools_panel_allowed;
  summary.cef_extension_management_ui_allowed = policy.cef_extension_management_ui_allowed;
  summary.cef_extension_enumeration_allowed = policy.cef_extension_enumeration_allowed;
  summary.cef_extension_import_allowed = policy.cef_extension_import_allowed;
  summary.cef_extension_export_allowed = policy.cef_extension_export_allowed;
  summary.cef_extension_persistence_allowed = policy.cef_extension_persistence_allowed;
  summary.cef_extension_local_file_read_allowed = policy.cef_extension_local_file_read_allowed;
  summary.cef_extension_local_file_write_allowed = policy.cef_extension_local_file_write_allowed;
  summary.cef_extension_permission_allows_extensions =
      policy.cef_extension_permission_allows_extensions;
}

void apply_tor_proxy_settings_policy_to_runtime_summary(
    CefRuntimeConfigSummary& summary,
    const CefTorProxySettingsPolicySummary& policy) {
  summary.cef_tor_proxy_settings_present = policy.cef_tor_proxy_settings_present;
  summary.cef_tor_proxy_settings_state = policy.cef_tor_proxy_settings_state;
  summary.cef_tor_proxy_settings_mode = policy.cef_tor_proxy_settings_mode;
  summary.cef_tor_proxy_settings_enforcement_mode = policy.cef_tor_proxy_settings_enforcement_mode;
  summary.cef_tor_proxy_settings_planned = policy.cef_tor_proxy_settings_planned;
  summary.cef_tor_proxy_live_apply_enabled = policy.cef_tor_proxy_live_apply_enabled;
  summary.cef_tor_proxy_requires_tor_readiness = policy.cef_tor_proxy_requires_tor_readiness;
  summary.cef_tor_proxy_no_clearnet_fallback = policy.cef_tor_proxy_no_clearnet_fallback;
  summary.cef_tor_proxy_external_browsing_blocked_until_ready =
      policy.cef_tor_proxy_external_browsing_blocked_until_ready;
  summary.cef_tor_proxy_bypass_list_empty = policy.cef_tor_proxy_bypass_list_empty;
  summary.cef_tor_proxy_dns_leak_warning_present = policy.cef_tor_proxy_dns_leak_warning_present;
  summary.cef_tor_proxy_socks_host = policy.cef_tor_proxy_socks_host;
  summary.cef_tor_proxy_socks_port = policy.cef_tor_proxy_socks_port;
  summary.cef_tor_proxy_scheme = policy.cef_tor_proxy_scheme;
  summary.cef_tor_proxy_handler_hook_wired = policy.cef_tor_proxy_handler_hook_wired;
}

void apply_tor_readiness_gate_to_runtime_summary(CefRuntimeConfigSummary& summary,
                                                 const CefTorReadinessGateSummary& gate) {
  summary.cef_tor_readiness_gate_present = gate.cef_tor_readiness_gate_present;
  summary.cef_tor_readiness_gate_enforcement_mode = gate.cef_tor_readiness_gate_enforcement_mode;
  summary.tor_readiness_gate_enabled = gate.tor_readiness_gate_enabled;
  summary.tor_readiness_required_for_cef_proxy = gate.tor_readiness_required_for_cef_proxy;
  summary.tor_readiness_required_for_external_browsing =
      gate.tor_readiness_required_for_external_browsing;
  summary.tor_readiness_current_state = gate.tor_readiness_current_state;
  summary.cef_proxy_apply_blocked_until_tor_ready = gate.cef_proxy_apply_blocked_until_tor_ready;
  summary.external_navigation_blocked_until_tor_ready =
      gate.external_navigation_blocked_until_tor_ready;
  summary.direct_clearnet_fallback_allowed = gate.direct_clearnet_fallback_allowed;
  summary.proxy_bypass_allowed = gate.proxy_bypass_allowed;
  summary.network_validation_performed = gate.network_validation_performed;
  summary.manual_validation_required = gate.manual_validation_required;
  summary.cef_tor_readiness_gate_handler_hook_wired = gate.cef_tor_readiness_gate_handler_hook_wired;
}

void apply_cef_proxy_apply_readiness_guard_to_runtime_summary(
    CefRuntimeConfigSummary& summary,
    const CefProxyApplyReadinessGuardSummary& guard) {
  summary.cef_proxy_apply_guard_present = guard.cef_proxy_apply_guard_present;
  summary.cef_proxy_apply_guard_enforcement_mode = guard.cef_proxy_apply_guard_enforcement_mode;
  summary.cef_proxy_apply_guard_enabled = guard.cef_proxy_apply_guard_enabled;
  summary.cef_proxy_apply_requested = guard.cef_proxy_apply_requested;
  summary.cef_proxy_apply_live_enabled_by_default = guard.cef_proxy_apply_live_enabled_by_default;
  summary.cef_proxy_apply_requires_tor_readiness = guard.cef_proxy_apply_requires_tor_readiness;
  summary.cef_proxy_apply_current_state = guard.cef_proxy_apply_current_state;
  summary.cef_proxy_apply_guard_blocked_until_tor_ready = guard.cef_proxy_apply_blocked_until_tor_ready;
  summary.cef_proxy_apply_ready_label_only = guard.cef_proxy_apply_ready_label_only;
  summary.cef_proxy_apply_performed = guard.cef_proxy_apply_performed;
  summary.cef_proxy_apply_network_validation_performed =
      guard.cef_proxy_apply_network_validation_performed;
  summary.cef_proxy_apply_unlocks_external_browsing = guard.cef_proxy_apply_unlocks_external_browsing;
  summary.cef_proxy_apply_direct_clearnet_fallback_allowed =
      guard.cef_proxy_apply_direct_clearnet_fallback_allowed;
  summary.cef_proxy_apply_proxy_bypass_allowed = guard.cef_proxy_apply_proxy_bypass_allowed;
  summary.cef_proxy_apply_manual_validation_required = guard.cef_proxy_apply_manual_validation_required;
  summary.cef_proxy_apply_guard_handler_hook_wired = guard.cef_proxy_apply_guard_handler_hook_wired;
}

void apply_cef_proxy_apply_dry_run_report_to_runtime_summary(
    CefRuntimeConfigSummary& summary,
    const CefProxyApplyDryRunReportSummary& report) {
  summary.cef_proxy_apply_dry_run_report_present = report.cef_proxy_apply_dry_run_report_present;
  summary.cef_proxy_apply_dry_run_report_enforcement_mode =
      report.cef_proxy_apply_dry_run_report_enforcement_mode;
  summary.cef_proxy_apply_dry_run_report_enabled = report.cef_proxy_apply_dry_run_report_enabled;
  summary.cef_proxy_apply_dry_run_only = report.cef_proxy_apply_dry_run_only;
  summary.cef_proxy_apply_planned = report.cef_proxy_apply_planned;
  summary.cef_proxy_apply_future_mode = report.cef_proxy_apply_future_mode;
  summary.cef_proxy_apply_future_socks_host = report.cef_proxy_apply_future_socks_host;
  summary.cef_proxy_apply_future_socks_port = report.cef_proxy_apply_future_socks_port;
  summary.cef_proxy_apply_future_scheme = report.cef_proxy_apply_future_scheme;
  summary.cef_proxy_apply_future_bypass_list_empty = report.cef_proxy_apply_future_bypass_list_empty;
  summary.cef_proxy_apply_dns_leak_warning_present = report.cef_proxy_apply_dns_leak_warning_present;
  summary.cef_proxy_apply_dry_run_intended_proxy_server_flag = report.intended_proxy_server_flag;
  summary.cef_proxy_apply_dry_run_intended_host_resolver_rules = report.intended_host_resolver_rules;
  summary.cef_proxy_apply_dry_run_report_handler_hook_wired =
      report.cef_proxy_apply_dry_run_report_handler_hook_wired;
}

void apply_cef_proxy_apply_opt_in_manual_path_to_runtime_summary(
    CefRuntimeConfigSummary& summary,
    const CefProxyApplyOptInManualPathSummary& path) {
  summary.cef_proxy_apply_opt_in_manual_path_present = path.cef_proxy_apply_opt_in_manual_path_present;
  summary.cef_proxy_apply_opt_in_manual_path_enforcement_mode =
      path.cef_proxy_apply_opt_in_manual_path_enforcement_mode;
  summary.cef_proxy_apply_opt_in_manual_path_enabled = path.cef_proxy_apply_opt_in_manual_path_enabled;
  summary.cef_proxy_apply_opt_in_manual_path_enabled_by_default =
      path.cef_proxy_apply_opt_in_manual_path_enabled_by_default;
  summary.cef_proxy_apply_opt_in_required = path.cef_proxy_apply_opt_in_required;
  summary.cef_proxy_apply_requires_dry_run_report = path.cef_proxy_apply_requires_dry_run_report;
  summary.cef_proxy_apply_live_mutation_api_called = path.cef_proxy_apply_live_mutation_api_called;
  summary.cef_proxy_apply_opt_in_manual_path_handler_hook_wired =
      path.cef_proxy_apply_opt_in_manual_path_handler_hook_wired;
}

void apply_tor_opt_in_launch_to_runtime_summary(CefRuntimeConfigSummary& summary,
                                                const CefTorOptInLaunchSummary& launch) {
  summary.cef_tor_opt_in_launch_present = launch.cef_tor_opt_in_launch_present;
  summary.cef_tor_opt_in_launch_enforcement_mode = launch.cef_tor_opt_in_launch_enforcement_mode;
  summary.tor_local_launch_scaffold_enabled = launch.tor_local_launch_scaffold_enabled;
  summary.tor_local_launch_enabled_by_default = launch.tor_local_launch_enabled_by_default;
  summary.tor_local_launch_requires_explicit_opt_in =
      launch.tor_local_launch_requires_explicit_opt_in;
  summary.tor_local_launch_manual_validation_only = launch.tor_local_launch_manual_validation_only;
  summary.tor_local_launch_state = launch.tor_local_launch_state;
  summary.tor_binary_bundled = launch.tor_binary_bundled;
  summary.tor_binary_path_configured = launch.tor_binary_path_configured;
  summary.tor_spawn_attempted = launch.tor_spawn_attempted;
  summary.tor_process_supervision_live = launch.tor_process_supervision_live;
  summary.tor_control_port_used = launch.tor_control_port_used;
  summary.tor_socks_port_label = launch.tor_socks_port_label;
  summary.tor_control_port_label = launch.tor_control_port_label;
  summary.tor_launch_network_validation_performed = launch.tor_launch_network_validation_performed;
  summary.tor_launch_unlocks_external_browsing = launch.tor_launch_unlocks_external_browsing;
  summary.cef_proxy_apply_after_launch = launch.cef_proxy_apply_after_launch;
  summary.cef_tor_opt_in_launch_handler_hook_wired = launch.cef_tor_opt_in_launch_handler_hook_wired;
}

void apply_tor_opt_in_launch_command_to_runtime_summary(
    CefRuntimeConfigSummary& summary,
    const CefTorOptInLaunchCommandSummary& command) {
  summary.cef_tor_opt_in_launch_command_present = command.cef_tor_opt_in_launch_command_present;
  summary.cef_tor_opt_in_launch_command_enforcement_mode =
      command.cef_tor_opt_in_launch_command_enforcement_mode;
  summary.tor_opt_in_launch_command_scaffold_enabled =
      command.tor_opt_in_launch_command_scaffold_enabled;
  summary.tor_opt_in_launch_command_available_for_manual_validation =
      command.tor_opt_in_launch_command_available_for_manual_validation;
  summary.tor_opt_in_launch_command_enabled_by_default =
      command.tor_opt_in_launch_command_enabled_by_default;
  summary.tor_opt_in_launch_requires_explicit_env = command.tor_opt_in_launch_requires_explicit_env;
  summary.tor_opt_in_launch_requires_binary_path = command.tor_opt_in_launch_requires_binary_path;
  summary.tor_opt_in_launch_command_state = command.tor_opt_in_launch_command_state;
  summary.tor_opt_in_launch_env_gate_label = command.tor_opt_in_launch_env_gate_label;
  summary.tor_opt_in_launch_binary_env_label = command.tor_opt_in_launch_binary_env_label;
  summary.tor_opt_in_launch_binary_bundled = command.tor_opt_in_launch_binary_bundled;
  summary.tor_opt_in_launch_binary_path_configured = command.tor_opt_in_launch_binary_path_configured;
  summary.tor_opt_in_launch_spawn_attempted = command.tor_opt_in_launch_spawn_attempted;
  summary.tor_opt_in_launch_connect_attempted = command.tor_opt_in_launch_connect_attempted;
  summary.tor_opt_in_launch_control_port_used = command.tor_opt_in_launch_control_port_used;
  summary.tor_opt_in_launch_network_validation_performed =
      command.tor_opt_in_launch_network_validation_performed;
  summary.tor_opt_in_launch_unlocks_external_browsing =
      command.tor_opt_in_launch_unlocks_external_browsing;
  summary.tor_opt_in_launch_applies_cef_proxy = command.tor_opt_in_launch_applies_cef_proxy;
  summary.tor_opt_in_launch_manual_validation_only = command.tor_opt_in_launch_manual_validation_only;
  summary.cef_tor_opt_in_launch_command_handler_hook_wired =
      command.cef_tor_opt_in_launch_command_handler_hook_wired;
}

}  // namespace

const char* cef_browser_runtime_phase_label(CefBrowserRuntimePhase phase) {
  switch (phase) {
    case CefBrowserRuntimePhase::Uninitialized:
      return "uninitialized";
    case CefBrowserRuntimePhase::CefInitPlaceholder:
      return "cef_init_placeholder";
    case CefBrowserRuntimePhase::WindowCreatePlaceholder:
      return "window_create_placeholder";
    case CefBrowserRuntimePhase::TorGatePlaceholder:
      return "tor_gate_placeholder";
    case CefBrowserRuntimePhase::ActionGatePlaceholder:
      return "action_gate_placeholder";
    case CefBrowserRuntimePhase::StartPagePlaceholder:
      return "start_page_placeholder";
    case CefBrowserRuntimePhase::ReadyForFutureNavigation:
      return "ready_for_future_navigation";
    case CefBrowserRuntimePhase::ShutdownPlaceholder:
      return "shutdown_placeholder";
    case CefBrowserRuntimePhase::Failed:
      return "failed";
  }
  return "unknown";
}

bool local_cef_runtime_scaffold_compiled() {
#ifdef LTOR_CEF_LOCAL_RUNTIME_SCAFFOLD
  return true;
#else
  return false;
#endif
}

CefBrowserRuntimeConfig default_runtime_config() {
  CefBrowserRuntimeConfig config;
  config.cef_root = LTOR_CEF_ROOT_PATH;
  config.app_name = "L.T.O.R";
  config.app_version = LTOR_APP_VERSION;
  config.start_page_url = "about:blank";
  config.configured_start_page = "about:blank";
  config.resolved_start_page_target = "about:blank";
  config.start_page_source = "about_blank";
  config.start_page_load_mode = "placeholder_only";
  config.start_page_gate_decision = "allow";
  config.start_page_gate_reason = "internal_start_page";
  config.ui_entry_point = "apps/desktop/ui/dist/index.html";
  config.tor_can_browse = false;
  config.tor_required = true;
  config.session_wipe_in_progress = false;
  config.socks_host = "127.0.0.1";
  config.socks_port = 9050;
  config.tor_readiness_state = "not_configured";
  resolve_runtime_paths(config);
  return config;
}

void resolve_runtime_paths(CefBrowserRuntimeConfig& config) {
  if (config.resources_path.empty() && !config.cef_root.empty()) {
    const std::string resolved = resolve_cef_resources_path(config.cef_root);
    config.resources_path =
        resolved.empty() ? config.cef_root + "/Resources" : resolved;
  }
  if (config.subprocess_path.empty() && !config.cef_root.empty()) {
    config.subprocess_path = config.cef_root + "/Release/ltor-cef-subprocess";
  }
}

CefBrowserRuntime::CefBrowserRuntime(CefBrowserRuntimeConfig config)
    : config_(std::move(config)),
      phase_(CefBrowserRuntimePhase::Uninitialized),
      cef_initialized_placeholder_(false),
      window_created_placeholder_(false),
      hook_interface_connected_placeholder_(false),
      shutdown_complete_(false),
      browser_window_launch_status_("placeholder_only"),
      start_page_load_mode_status_("placeholder_only"),
      first_window_attempt_requested_(false),
      cef_initialize_called_(false),
      browser_window_created_(false),
      cef_message_loop_entered_(false),
      close_requested_(false),
      cef_shutdown_called_(false),
      shutdown_clean_(false) {}

int CefBrowserRuntime::run(int argc, char** argv) {
  print_scaffold_report(std::cout);

  if (!initialize_cef_placeholder()) {
    phase_ = CefBrowserRuntimePhase::Failed;
    return 2;
  }

  if (!create_browser_window_placeholder()) {
    phase_ = CefBrowserRuntimePhase::Failed;
    shutdown_placeholder();
    return 3;
  }

  phase_ = CefBrowserRuntimePhase::TorGatePlaceholder;
  if (!tor_gate_allows_loading()) {
    std::cout << "Tor gate placeholder: general browsing locked until Tor is ready.\n";
    std::cout << "Internal start pages may still pass the navigation gate placeholder.\n";
  }

  if (!connect_hook_interface_placeholder()) {
    phase_ = CefBrowserRuntimePhase::Failed;
    shutdown_placeholder();
    return 5;
  }

#ifdef LTOR_CEF_NAVIGATION_GATE_WIRED
  const auto gate_summary = action_gate_summary_from_config(config_);
  const ltor_desktop::NavigationGate navigation_gate(gate_summary);
  ltor_desktop::print_sample_navigation_gate_decisions(std::cout, gate_summary);

  const std::string& start_page_target = config_.resolved_start_page_target.empty()
                                             ? config_.start_page_url
                                             : config_.resolved_start_page_target;
  const auto gate_decision =
      navigation_gate.handle_start_page_navigation_placeholder(start_page_target);
  config_.start_page_gate_decision = ltor_desktop::cef_hook_decision_label(gate_decision.decision);
  config_.start_page_gate_reason = gate_decision.reason_code;
  std::cout << "Navigation gate (start page): "
            << ltor_desktop::cef_hook_decision_label(gate_decision.decision) << " ("
            << gate_decision.reason_code << ") — " << gate_decision.user_safe_message << '\n';

  if (gate_decision.decision == ltor_desktop::CefHookDecision::Block) {
    shutdown_placeholder();
    return 6;
  }

  if (gate_decision.decision == ltor_desktop::CefHookDecision::Defer) {
    std::cout << "Start page deferred by action gate; scaffold stops before page load.\n";
    shutdown_placeholder();
    return 4;
  }
#else
  const auto gate = evaluate_action_gate_before_navigation(config_.start_page_url);
  std::cout << "Action gate placeholder (before navigation): "
            << gate.reason_code << " — " << gate.user_safe_message << '\n';

  if (gate.blocked) {
    shutdown_placeholder();
    return 6;
  }
#endif

#ifdef LTOR_CEF_DOWNLOAD_GATE_WIRED
  const auto download_gate_summary = action_gate_summary_from_config(config_);
  ltor_desktop::print_sample_download_gate_decisions(std::cout, download_gate_summary);
  const auto download_permission_summary = build_cef_download_permission_policy_summary();
  print_cef_download_permission_policy_report(std::cout, download_permission_summary);
  const auto sample_download_permission =
      CefDownloadPermissionPolicyScaffold::evaluate_on_before_download_placeholder(
          "https://example.com/report.pdf");
  std::cout << "Download permission placeholder (OnBeforeDownload scaffold): "
            << cef_download_permission_decision_label(sample_download_permission.decision)
            << " (" << sample_download_permission.reason_code << ") — "
            << sample_download_permission.user_safe_message << '\n';
#endif
#ifdef LTOR_CEF_PERMISSION_GATE_WIRED
  const auto permission_gate_summary = action_gate_summary_from_config(config_);
  ltor_desktop::print_sample_permission_gate_decisions(std::cout, permission_gate_summary);
  const auto popup_window_policy_summary = build_cef_popup_window_policy_summary();
  print_cef_popup_window_policy_report(std::cout, popup_window_policy_summary);
  const auto sample_popup_permission =
      CefPopupWindowPolicyScaffold::evaluate_on_before_popup_placeholder(
          "https://example.com/popup",
          "file:///generated/ltor-start-page.html");
  std::cout << "Popup/new-window permission placeholder (OnBeforePopup scaffold): "
            << cef_popup_window_permission_decision_label(sample_popup_permission.decision)
            << " (" << sample_popup_permission.reason_code << ") — "
            << sample_popup_permission.user_safe_message << '\n';
  const auto javascript_dialog_policy_summary = build_cef_javascript_dialog_policy_summary();
  print_cef_javascript_dialog_policy_report(std::cout, javascript_dialog_policy_summary);
  const auto sample_alert_dialog =
      CefJavascriptDialogPolicyScaffold::evaluate_on_js_dialog_placeholder(
          CefJavascriptDialogKind::Alert,
          "Example alert from page script");
  const auto sample_beforeunload_dialog =
      CefJavascriptDialogPolicyScaffold::evaluate_on_before_unload_dialog_placeholder(
          "Leave this page?",
          false);
  std::cout << "JavaScript dialog placeholder (OnJSDialog scaffold): "
            << cef_javascript_dialog_permission_decision_label(sample_alert_dialog.decision)
            << " (" << sample_alert_dialog.reason_code << ") — "
            << sample_alert_dialog.user_safe_message << '\n';
  std::cout << "Beforeunload dialog placeholder (OnBeforeUnloadDialog scaffold): "
            << cef_javascript_dialog_permission_decision_label(
                   sample_beforeunload_dialog.decision)
            << " (" << sample_beforeunload_dialog.reason_code << ") — "
            << sample_beforeunload_dialog.user_safe_message << '\n';
  const auto context_menu_policy_summary = build_cef_context_menu_policy_summary();
  print_cef_context_menu_policy_report(std::cout, context_menu_policy_summary);
  const auto sample_before_context_menu =
      CefContextMenuPolicyScaffold::evaluate_on_before_context_menu_placeholder(
          "file:///generated/ltor-start-page.html");
  const auto sample_context_menu_command =
      CefContextMenuPolicyScaffold::evaluate_on_context_menu_command_placeholder(
          CefContextMenuCommandKind::OpenLink,
          "https://example.com");
  std::cout << "Context menu placeholder (OnBeforeContextMenu scaffold): "
            << cef_context_menu_permission_decision_label(sample_before_context_menu.decision)
            << " (" << sample_before_context_menu.reason_code << ") — "
            << sample_before_context_menu.user_safe_message << '\n';
  std::cout << "Context menu command placeholder (OnContextMenuCommand scaffold): "
            << cef_context_menu_permission_decision_label(sample_context_menu_command.decision)
            << " (" << sample_context_menu_command.reason_code << ") — "
            << sample_context_menu_command.user_safe_message << '\n';
  const auto devtools_policy_summary = build_cef_devtools_policy_summary();
  print_cef_devtools_policy_report(std::cout, devtools_policy_summary);
  const auto sample_show_devtools =
      CefDevtoolsPolicyScaffold::evaluate_show_devtools_placeholder("keyboard_shortcut");
  const auto sample_inspect_element =
      CefDevtoolsPolicyScaffold::evaluate_inspect_element_placeholder(120, 240);
  const auto sample_remote_debugging =
      CefDevtoolsPolicyScaffold::evaluate_remote_debugging_placeholder(9222);
  std::cout << "DevTools placeholder (ShowDevTools scaffold): "
            << cef_devtools_permission_decision_label(sample_show_devtools.decision) << " ("
            << sample_show_devtools.reason_code << ") — " << sample_show_devtools.user_safe_message
            << '\n';
  std::cout << "Inspect element placeholder: "
            << cef_devtools_permission_decision_label(sample_inspect_element.decision) << " ("
            << sample_inspect_element.reason_code << ") — "
            << sample_inspect_element.user_safe_message << '\n';
  std::cout << "Remote debugging placeholder: "
            << cef_devtools_permission_decision_label(sample_remote_debugging.decision) << " ("
            << sample_remote_debugging.reason_code << ") — "
            << sample_remote_debugging.user_safe_message << '\n';
  const auto clipboard_policy_summary = build_cef_clipboard_policy_summary();
  print_cef_clipboard_policy_report(std::cout, clipboard_policy_summary);
  const auto sample_clipboard_read =
      CefClipboardPolicyScaffold::evaluate_clipboard_read_placeholder("packaged_start_page");
  const auto sample_clipboard_write =
      CefClipboardPolicyScaffold::evaluate_clipboard_write_placeholder("packaged_start_page");
  const auto sample_copy_command =
      CefClipboardPolicyScaffold::evaluate_clipboard_command_placeholder(
          CefClipboardOperation::Copy);
  const auto sample_paste_command =
      CefClipboardPolicyScaffold::evaluate_clipboard_command_placeholder(
          CefClipboardOperation::Paste);
  std::cout << "Clipboard read placeholder: "
            << cef_clipboard_permission_decision_label(sample_clipboard_read.decision) << " ("
            << sample_clipboard_read.reason_code << ") — "
            << sample_clipboard_read.user_safe_message << '\n';
  std::cout << "Clipboard write placeholder: "
            << cef_clipboard_permission_decision_label(sample_clipboard_write.decision) << " ("
            << sample_clipboard_write.reason_code << ") — "
            << sample_clipboard_write.user_safe_message << '\n';
  std::cout << "Clipboard copy command placeholder: "
            << cef_clipboard_permission_decision_label(sample_copy_command.decision) << " ("
            << sample_copy_command.reason_code << ") — " << sample_copy_command.user_safe_message
            << '\n';
  std::cout << "Clipboard paste command placeholder: "
            << cef_clipboard_permission_decision_label(sample_paste_command.decision) << " ("
            << sample_paste_command.reason_code << ") — "
            << sample_paste_command.user_safe_message << '\n';
  const auto file_dialog_policy_summary = build_cef_file_dialog_policy_summary();
  print_cef_file_dialog_policy_report(std::cout, file_dialog_policy_summary);
  const auto sample_open_file =
      CefFileDialogPolicyScaffold::evaluate_file_dialog_placeholder(
          CefFileDialogOperation::OpenFile);
  const auto sample_file_upload =
      CefFileDialogPolicyScaffold::evaluate_file_upload_placeholder("packaged_start_page");
  const auto sample_save_dialog =
      CefFileDialogPolicyScaffold::evaluate_save_dialog_placeholder("download.bin");
  std::cout << "File dialog placeholder (open file): "
            << cef_file_dialog_permission_decision_label(sample_open_file.decision) << " ("
            << sample_open_file.reason_code << ") — " << sample_open_file.user_safe_message
            << '\n';
  std::cout << "File upload placeholder: "
            << cef_file_dialog_permission_decision_label(sample_file_upload.decision) << " ("
            << sample_file_upload.reason_code << ") — " << sample_file_upload.user_safe_message
            << '\n';
  std::cout << "Save dialog placeholder: "
            << cef_file_dialog_permission_decision_label(sample_save_dialog.decision) << " ("
            << sample_save_dialog.reason_code << ") — " << sample_save_dialog.user_safe_message
            << '\n';
  const auto permission_request_policy_summary = build_cef_permission_request_policy_summary();
  print_cef_permission_request_policy_report(std::cout, permission_request_policy_summary);
  const auto sample_geolocation =
      CefPermissionRequestPolicyScaffold::evaluate_permission_request_placeholder(
          CefPermissionRequestKind::Geolocation,
          "packaged_start_page");
  const auto sample_camera =
      CefPermissionRequestPolicyScaffold::evaluate_media_permission_placeholder(
          CefPermissionRequestKind::Camera,
          "packaged_start_page");
  const auto sample_unknown_permission =
      CefPermissionRequestPolicyScaffold::evaluate_unknown_permission_placeholder(
          "experimental-feature");
  std::cout << "Permission request placeholder (geolocation): "
            << cef_permission_request_decision_label(sample_geolocation.decision) << " ("
            << sample_geolocation.reason_code << ") — " << sample_geolocation.user_safe_message
            << '\n';
  std::cout << "Media permission placeholder (camera): "
            << cef_permission_request_decision_label(sample_camera.decision) << " ("
            << sample_camera.reason_code << ") — " << sample_camera.user_safe_message << '\n';
  std::cout << "Unknown permission placeholder: "
            << cef_permission_request_decision_label(sample_unknown_permission.decision) << " ("
            << sample_unknown_permission.reason_code << ") — "
            << sample_unknown_permission.user_safe_message << '\n';
  const auto media_device_policy_summary = build_cef_media_device_policy_summary();
  print_cef_media_device_policy_report(std::cout, media_device_policy_summary);
  const auto sample_get_user_media =
      CefMediaDevicePolicyScaffold::evaluate_get_user_media_placeholder(
          "packaged_start_page",
          true,
          true);
  const auto sample_device_enumeration =
      CefMediaDevicePolicyScaffold::evaluate_device_enumeration_placeholder(
          "packaged_start_page");
  const auto sample_screen_capture =
      CefMediaDevicePolicyScaffold::evaluate_screen_capture_placeholder("packaged_start_page");
  std::cout << "getUserMedia placeholder: "
            << cef_media_device_permission_decision_label(sample_get_user_media.decision) << " ("
            << sample_get_user_media.reason_code << ") — "
            << sample_get_user_media.user_safe_message << '\n';
  std::cout << "Device enumeration placeholder: "
            << cef_media_device_permission_decision_label(sample_device_enumeration.decision)
            << " (" << sample_device_enumeration.reason_code << ") — "
            << sample_device_enumeration.user_safe_message << '\n';
  std::cout << "Screen capture placeholder: "
            << cef_media_device_permission_decision_label(sample_screen_capture.decision) << " ("
            << sample_screen_capture.reason_code << ") — "
            << sample_screen_capture.user_safe_message << '\n';
  const auto printing_policy_summary = build_cef_printing_policy_summary();
  print_cef_printing_policy_report(std::cout, printing_policy_summary);
  const auto sample_print_dialog =
      CefPrintingPolicyScaffold::evaluate_print_dialog_placeholder("packaged_start_page");
  const auto sample_print_to_pdf =
      CefPrintingPolicyScaffold::evaluate_print_to_pdf_placeholder(
          "packaged_start_page",
          "build/local-cef-demo/output/print.pdf");
  const auto sample_system_printer =
      CefPrintingPolicyScaffold::evaluate_system_printer_placeholder("packaged_start_page");
  std::cout << "Print dialog placeholder: "
            << cef_printing_permission_decision_label(sample_print_dialog.decision) << " ("
            << sample_print_dialog.reason_code << ") — " << sample_print_dialog.user_safe_message
            << '\n';
  std::cout << "Print-to-PDF placeholder: "
            << cef_printing_permission_decision_label(sample_print_to_pdf.decision) << " ("
            << sample_print_to_pdf.reason_code << ") — " << sample_print_to_pdf.user_safe_message
            << '\n';
  std::cout << "System printer placeholder: "
            << cef_printing_permission_decision_label(sample_system_printer.decision) << " ("
            << sample_system_printer.reason_code << ") — "
            << sample_system_printer.user_safe_message << '\n';
  const auto ssl_certificate_policy_summary = build_cef_ssl_certificate_policy_summary();
  print_cef_ssl_certificate_policy_report(std::cout, ssl_certificate_policy_summary);
  const auto sample_certificate_error =
      CefSslCertificatePolicyScaffold::evaluate_certificate_error_placeholder(
          CefSslCertificateOperation::HostnameMismatch,
          "packaged_start_page");
  const auto sample_mixed_content =
      CefSslCertificatePolicyScaffold::evaluate_mixed_content_placeholder("packaged_start_page");
  const auto sample_hsts_bypass =
      CefSslCertificatePolicyScaffold::evaluate_hsts_bypass_placeholder("packaged_start_page");
  const auto sample_client_certificate =
      CefSslCertificatePolicyScaffold::evaluate_client_certificate_prompt_placeholder(
          "packaged_start_page");
  std::cout << "Certificate error placeholder: "
            << cef_ssl_certificate_permission_decision_label(sample_certificate_error.decision)
            << " (" << sample_certificate_error.reason_code << ") — "
            << sample_certificate_error.user_safe_message << '\n';
  std::cout << "Mixed content placeholder: "
            << cef_ssl_certificate_permission_decision_label(sample_mixed_content.decision) << " ("
            << sample_mixed_content.reason_code << ") — " << sample_mixed_content.user_safe_message
            << '\n';
  std::cout << "HSTS bypass placeholder: "
            << cef_ssl_certificate_permission_decision_label(sample_hsts_bypass.decision) << " ("
            << sample_hsts_bypass.reason_code << ") — " << sample_hsts_bypass.user_safe_message
            << '\n';
  std::cout << "Client certificate prompt placeholder: "
            << cef_ssl_certificate_permission_decision_label(sample_client_certificate.decision)
            << " (" << sample_client_certificate.reason_code << ") — "
            << sample_client_certificate.user_safe_message << '\n';
  const auto keychain_safe_storage_avoidance_summary =
      build_cef_keychain_safe_storage_avoidance_summary();
  print_cef_keychain_safe_storage_avoidance_report(std::cout,
                                                   keychain_safe_storage_avoidance_summary);
  const auto request_resource_policy_summary = build_cef_request_resource_policy_summary();
  print_cef_request_resource_policy_report(std::cout, request_resource_policy_summary);
  const auto sample_main_frame =
      CefRequestResourcePolicyScaffold::evaluate_main_frame_request_placeholder(
          config_.resolved_start_page_target.empty() ? config_.start_page_url
                                                     : config_.resolved_start_page_target,
          "packaged_start_page");
  const auto sample_external_main_frame =
      CefRequestResourcePolicyScaffold::evaluate_main_frame_request_placeholder(
          "https://example.com/",
          "external_probe");
  const auto sample_xhr_fetch =
      CefRequestResourcePolicyScaffold::evaluate_xhr_fetch_placeholder(
          "https://example.com/api",
          "packaged_start_page");
  const auto sample_websocket =
      CefRequestResourcePolicyScaffold::evaluate_subresource_request_placeholder(
          CefRequestResourceOperation::Websocket,
          "wss://example.com/socket",
          "packaged_start_page");
  std::cout << "Main-frame request placeholder: "
            << cef_request_resource_permission_decision_label(sample_main_frame.decision) << " ("
            << sample_main_frame.reason_code << ") — " << sample_main_frame.user_safe_message
            << '\n';
  std::cout << "External main-frame placeholder: "
            << cef_request_resource_permission_decision_label(sample_external_main_frame.decision)
            << " (" << sample_external_main_frame.reason_code << ") — "
            << sample_external_main_frame.user_safe_message << '\n';
  std::cout << "XHR/fetch placeholder: "
            << cef_request_resource_permission_decision_label(sample_xhr_fetch.decision) << " ("
            << sample_xhr_fetch.reason_code << ") — " << sample_xhr_fetch.user_safe_message
            << '\n';
  std::cout << "WebSocket placeholder: "
            << cef_request_resource_permission_decision_label(sample_websocket.decision) << " ("
            << sample_websocket.reason_code << ") — " << sample_websocket.user_safe_message
            << '\n';
  const auto cookie_policy_summary = build_cef_cookie_policy_summary();
  print_cef_cookie_policy_report(std::cout, cookie_policy_summary);
  const auto sample_cookie_read =
      CefCookiePolicyScaffold::evaluate_cookie_read_placeholder("packaged_start_page");
  const auto sample_cookie_write =
      CefCookiePolicyScaffold::evaluate_cookie_write_placeholder("packaged_start_page");
  const auto sample_third_party_cookie =
      CefCookiePolicyScaffold::evaluate_third_party_cookie_placeholder("external_probe");
  const auto sample_cookie_persistence =
      CefCookiePolicyScaffold::evaluate_cookie_persistence_placeholder("packaged_start_page");
  const auto sample_cookie_manager_access =
      CefCookiePolicyScaffold::evaluate_cookie_manager_access_placeholder("packaged_start_page");
  std::cout << "Cookie read placeholder: "
            << cef_cookie_permission_decision_label(sample_cookie_read.decision) << " ("
            << sample_cookie_read.reason_code << ") — " << sample_cookie_read.user_safe_message
            << '\n';
  std::cout << "Cookie write placeholder: "
            << cef_cookie_permission_decision_label(sample_cookie_write.decision) << " ("
            << sample_cookie_write.reason_code << ") — " << sample_cookie_write.user_safe_message
            << '\n';
  std::cout << "Third-party cookie placeholder: "
            << cef_cookie_permission_decision_label(sample_third_party_cookie.decision) << " ("
            << sample_third_party_cookie.reason_code << ") — "
            << sample_third_party_cookie.user_safe_message << '\n';
  std::cout << "Cookie persistence placeholder: "
            << cef_cookie_permission_decision_label(sample_cookie_persistence.decision) << " ("
            << sample_cookie_persistence.reason_code << ") — "
            << sample_cookie_persistence.user_safe_message << '\n';
  std::cout << "Cookie manager access placeholder: "
            << cef_cookie_permission_decision_label(sample_cookie_manager_access.decision) << " ("
            << sample_cookie_manager_access.reason_code << ") — "
            << sample_cookie_manager_access.user_safe_message << '\n';
  const auto cache_storage_policy_summary = build_cef_cache_storage_policy_summary();
  print_cef_cache_storage_policy_report(std::cout, cache_storage_policy_summary);
  const auto sample_disk_cache =
      CefCacheStoragePolicyScaffold::evaluate_cache_operation_placeholder("packaged_start_page");
  const auto sample_local_storage =
      CefCacheStoragePolicyScaffold::evaluate_local_storage_placeholder("packaged_start_page");
  const auto sample_indexed_db =
      CefCacheStoragePolicyScaffold::evaluate_indexed_db_placeholder("packaged_start_page");
  const auto sample_cache_storage_api =
      CefCacheStoragePolicyScaffold::evaluate_cache_storage_api_placeholder("packaged_start_page");
  const auto sample_persistent_storage =
      CefCacheStoragePolicyScaffold::evaluate_persistent_storage_placeholder("packaged_start_page");
  const auto sample_storage_enumeration =
      CefCacheStoragePolicyScaffold::evaluate_storage_enumeration_placeholder("packaged_start_page");
  std::cout << "Disk cache placeholder: "
            << cef_cache_storage_permission_decision_label(sample_disk_cache.decision) << " ("
            << sample_disk_cache.reason_code << ") — " << sample_disk_cache.user_safe_message
            << '\n';
  std::cout << "localStorage placeholder: "
            << cef_cache_storage_permission_decision_label(sample_local_storage.decision) << " ("
            << sample_local_storage.reason_code << ") — " << sample_local_storage.user_safe_message
            << '\n';
  std::cout << "IndexedDB placeholder: "
            << cef_cache_storage_permission_decision_label(sample_indexed_db.decision) << " ("
            << sample_indexed_db.reason_code << ") — " << sample_indexed_db.user_safe_message
            << '\n';
  std::cout << "Cache Storage API placeholder: "
            << cef_cache_storage_permission_decision_label(sample_cache_storage_api.decision)
            << " (" << sample_cache_storage_api.reason_code << ") — "
            << sample_cache_storage_api.user_safe_message << '\n';
  std::cout << "Persistent storage placeholder: "
            << cef_cache_storage_permission_decision_label(sample_persistent_storage.decision)
            << " (" << sample_persistent_storage.reason_code << ") — "
            << sample_persistent_storage.user_safe_message << '\n';
  std::cout << "Storage enumeration placeholder: "
            << cef_cache_storage_permission_decision_label(sample_storage_enumeration.decision)
            << " (" << sample_storage_enumeration.reason_code << ") — "
            << sample_storage_enumeration.user_safe_message << '\n';
  const auto service_worker_policy_summary = build_cef_service_worker_policy_summary();
  print_cef_service_worker_policy_report(std::cout, service_worker_policy_summary);
  const auto sample_sw_registration =
      CefServiceWorkerPolicyScaffold::evaluate_service_worker_registration_placeholder(
          "packaged_start_page");
  const auto sample_sw_script_load =
      CefServiceWorkerPolicyScaffold::evaluate_service_worker_script_load_placeholder(
          "packaged_start_page");
  const auto sample_sw_fetch_interception =
      CefServiceWorkerPolicyScaffold::evaluate_service_worker_fetch_interception_placeholder(
          "packaged_start_page");
  const auto sample_background_sync =
      CefServiceWorkerPolicyScaffold::evaluate_background_sync_placeholder("packaged_start_page");
  const auto sample_push_notification =
      CefServiceWorkerPolicyScaffold::evaluate_push_notification_placeholder("external_probe");
  const auto sample_sw_storage =
      CefServiceWorkerPolicyScaffold::evaluate_service_worker_storage_placeholder(
          "packaged_start_page");
  std::cout << "Service-worker registration placeholder: "
            << cef_service_worker_permission_decision_label(sample_sw_registration.decision) << " ("
            << sample_sw_registration.reason_code << ") — "
            << sample_sw_registration.user_safe_message << '\n';
  std::cout << "Service-worker script load placeholder: "
            << cef_service_worker_permission_decision_label(sample_sw_script_load.decision) << " ("
            << sample_sw_script_load.reason_code << ") — " << sample_sw_script_load.user_safe_message
            << '\n';
  std::cout << "Service-worker fetch interception placeholder: "
            << cef_service_worker_permission_decision_label(sample_sw_fetch_interception.decision)
            << " (" << sample_sw_fetch_interception.reason_code << ") — "
            << sample_sw_fetch_interception.user_safe_message << '\n';
  std::cout << "Background sync placeholder: "
            << cef_service_worker_permission_decision_label(sample_background_sync.decision) << " ("
            << sample_background_sync.reason_code << ") — "
            << sample_background_sync.user_safe_message << '\n';
  std::cout << "Push notification placeholder: "
            << cef_service_worker_permission_decision_label(sample_push_notification.decision)
            << " (" << sample_push_notification.reason_code << ") — "
            << sample_push_notification.user_safe_message << '\n';
  std::cout << "Service-worker storage placeholder: "
            << cef_service_worker_permission_decision_label(sample_sw_storage.decision) << " ("
            << sample_sw_storage.reason_code << ") — " << sample_sw_storage.user_safe_message
            << '\n';
  const auto extension_policy_summary = build_cef_extension_policy_summary();
  print_cef_extension_policy_report(std::cout, extension_policy_summary);
  const auto sample_extension_load =
      CefExtensionPolicyScaffold::evaluate_extension_load_placeholder("packaged_start_page");
  const auto sample_extension_install =
      CefExtensionPolicyScaffold::evaluate_extension_install_placeholder("external_probe");
  const auto sample_extension_permission =
      CefExtensionPolicyScaffold::evaluate_extension_permission_placeholder("packaged_start_page");
  const auto sample_extension_content_script =
      CefExtensionPolicyScaffold::evaluate_extension_content_script_placeholder(
          "packaged_start_page");
  const auto sample_extension_native_messaging =
      CefExtensionPolicyScaffold::evaluate_extension_native_messaging_placeholder(
          "packaged_start_page");
  const auto sample_extension_storage =
      CefExtensionPolicyScaffold::evaluate_extension_storage_placeholder("packaged_start_page");
  std::cout << "Extension load placeholder: "
            << cef_extension_permission_decision_label(sample_extension_load.decision) << " ("
            << sample_extension_load.reason_code << ") — " << sample_extension_load.user_safe_message
            << '\n';
  std::cout << "Extension install placeholder: "
            << cef_extension_permission_decision_label(sample_extension_install.decision) << " ("
            << sample_extension_install.reason_code << ") — "
            << sample_extension_install.user_safe_message << '\n';
  std::cout << "Extension permission placeholder: "
            << cef_extension_permission_decision_label(sample_extension_permission.decision) << " ("
            << sample_extension_permission.reason_code << ") — "
            << sample_extension_permission.user_safe_message << '\n';
  std::cout << "Extension content script placeholder: "
            << cef_extension_permission_decision_label(sample_extension_content_script.decision)
            << " (" << sample_extension_content_script.reason_code << ") — "
            << sample_extension_content_script.user_safe_message << '\n';
  std::cout << "Extension native messaging placeholder: "
            << cef_extension_permission_decision_label(sample_extension_native_messaging.decision)
            << " (" << sample_extension_native_messaging.reason_code << ") — "
            << sample_extension_native_messaging.user_safe_message << '\n';
  std::cout << "Extension storage placeholder: "
            << cef_extension_permission_decision_label(sample_extension_storage.decision) << " ("
            << sample_extension_storage.reason_code << ") — "
            << sample_extension_storage.user_safe_message << '\n';
  const auto tor_proxy_settings_policy_summary = build_cef_tor_proxy_settings_policy_summary();
  print_cef_tor_proxy_settings_policy_report(std::cout, tor_proxy_settings_policy_summary);
  const auto sample_tor_proxy_settings =
      CefTorProxySettingsScaffold::evaluate_tor_proxy_settings_placeholder("packaged_start_page");
  const auto sample_tor_readiness_gate =
      CefTorProxySettingsScaffold::evaluate_tor_readiness_gate_placeholder("packaged_start_page");
  const auto sample_no_clearnet_fallback =
      CefTorProxySettingsScaffold::evaluate_no_clearnet_fallback_placeholder("external_probe");
  const auto sample_proxy_bypass =
      CefTorProxySettingsScaffold::evaluate_proxy_bypass_placeholder("external_probe");
  std::cout << "Tor proxy settings placeholder: "
            << cef_tor_proxy_settings_state_label(sample_tor_proxy_settings.state) << " ("
            << sample_tor_proxy_settings.reason_code << ") — "
            << sample_tor_proxy_settings.user_safe_message << '\n';
  std::cout << "Tor readiness gate placeholder: "
            << cef_tor_proxy_settings_state_label(sample_tor_readiness_gate.state) << " ("
            << sample_tor_readiness_gate.reason_code << ") — "
            << sample_tor_readiness_gate.user_safe_message << '\n';
  std::cout << "No-clearnet-fallback placeholder: "
            << cef_tor_proxy_settings_state_label(sample_no_clearnet_fallback.state) << " ("
            << sample_no_clearnet_fallback.reason_code << ") — "
            << sample_no_clearnet_fallback.user_safe_message << '\n';
  std::cout << "Proxy bypass placeholder: "
            << cef_tor_proxy_settings_state_label(sample_proxy_bypass.state) << " ("
            << sample_proxy_bypass.reason_code << ") — " << sample_proxy_bypass.user_safe_message
            << '\n';
  const auto tor_readiness_gate_summary = build_cef_tor_readiness_gate_summary();
  print_cef_tor_readiness_gate_report(std::cout, tor_readiness_gate_summary);
  const auto cef_proxy_apply_guard_summary = build_cef_proxy_apply_readiness_guard_summary();
  print_cef_proxy_apply_readiness_guard_report(std::cout, cef_proxy_apply_guard_summary);
  const auto cef_proxy_apply_dry_run_report_summary = build_cef_proxy_apply_dry_run_report_summary();
  print_cef_proxy_apply_dry_run_report(std::cout, cef_proxy_apply_dry_run_report_summary);
  const auto cef_proxy_apply_opt_in_manual_path_summary =
      build_cef_proxy_apply_opt_in_manual_path_summary();
  print_cef_proxy_apply_opt_in_manual_path(std::cout, cef_proxy_apply_opt_in_manual_path_summary);
  const auto sample_cef_proxy_apply_opt_in_manual_path =
      CefProxyApplyOptInManualPathScaffold::evaluate_cef_proxy_apply_opt_in_manual_path_placeholder(
          "packaged_start_page");
  std::cout << "CEF proxy-apply opt-in/manual path placeholder: "
            << cef_proxy_apply_opt_in_manual_path_state_label(
                   sample_cef_proxy_apply_opt_in_manual_path.state)
            << " (" << sample_cef_proxy_apply_opt_in_manual_path.reason_code << ") — "
            << sample_cef_proxy_apply_opt_in_manual_path.user_safe_message << '\n';
  const auto sample_cef_proxy_apply_dry_run_report =
      CefProxyApplyDryRunReportScaffold::evaluate_cef_proxy_apply_dry_run_report_placeholder(
          "packaged_start_page");
  std::cout << "CEF proxy-apply dry-run report placeholder: "
            << cef_proxy_apply_dry_run_report_state_label(sample_cef_proxy_apply_dry_run_report.state)
            << " (" << sample_cef_proxy_apply_dry_run_report.reason_code << ") — "
            << sample_cef_proxy_apply_dry_run_report.user_safe_message << '\n';
  const auto sample_cef_proxy_apply_guard =
      CefProxyApplyReadinessGuardScaffold::evaluate_cef_proxy_apply_guard_placeholder(
          "packaged_start_page");
  const auto sample_cef_proxy_apply_readiness =
      CefProxyApplyReadinessGuardScaffold::evaluate_cef_proxy_apply_tor_readiness_placeholder(
          "packaged_start_page");
  std::cout << "CEF proxy-apply readiness guard placeholder: "
            << cef_proxy_apply_readiness_guard_state_label(sample_cef_proxy_apply_guard.state)
            << " (" << sample_cef_proxy_apply_guard.reason_code << ") — "
            << sample_cef_proxy_apply_guard.user_safe_message << '\n';
  std::cout << "CEF proxy-apply Tor readiness placeholder: "
            << cef_proxy_apply_readiness_guard_state_label(sample_cef_proxy_apply_readiness.state)
            << " (" << sample_cef_proxy_apply_readiness.reason_code << ") — "
            << sample_cef_proxy_apply_readiness.user_safe_message << '\n';
  const auto sample_runtime_readiness_gate =
      CefTorReadinessGateScaffold::evaluate_tor_readiness_gate_placeholder("packaged_start_page");
  const auto sample_cef_proxy_apply_gate =
      CefTorReadinessGateScaffold::evaluate_cef_proxy_apply_gate_placeholder("packaged_start_page");
  const auto sample_external_browsing_unlock_gate =
      CefTorReadinessGateScaffold::evaluate_external_browsing_unlock_gate_placeholder(
          "external_probe");
  const auto sample_direct_clearnet_fallback =
      CefTorReadinessGateScaffold::evaluate_direct_clearnet_fallback_placeholder("external_probe");
  std::cout << "Tor-readiness runtime gate placeholder: "
            << cef_tor_readiness_gate_state_label(sample_runtime_readiness_gate.state) << " ("
            << sample_runtime_readiness_gate.reason_code << ") — "
            << sample_runtime_readiness_gate.user_safe_message << '\n';
  std::cout << "CEF proxy apply gate placeholder: "
            << cef_tor_readiness_gate_decision_label(sample_cef_proxy_apply_gate.decision) << " ("
            << sample_cef_proxy_apply_gate.reason_code << ") — "
            << sample_cef_proxy_apply_gate.user_safe_message << '\n';
  std::cout << "External browsing unlock gate placeholder: "
            << cef_tor_readiness_gate_decision_label(sample_external_browsing_unlock_gate.decision)
            << " (" << sample_external_browsing_unlock_gate.reason_code << ") — "
            << sample_external_browsing_unlock_gate.user_safe_message << '\n';
  std::cout << "Direct clearnet fallback gate placeholder: "
            << cef_tor_readiness_gate_decision_label(sample_direct_clearnet_fallback.decision)
            << " (" << sample_direct_clearnet_fallback.reason_code << ") — "
            << sample_direct_clearnet_fallback.user_safe_message << '\n';
  const auto tor_opt_in_launch_summary = build_cef_tor_opt_in_launch_summary();
  print_cef_tor_opt_in_launch_report(std::cout, tor_opt_in_launch_summary);
  const auto sample_tor_local_launch =
      CefTorOptInLaunchScaffold::evaluate_tor_local_launch_placeholder("packaged_start_page");
  const auto sample_tor_binary_path =
      CefTorOptInLaunchScaffold::evaluate_tor_binary_path_placeholder("packaged_start_page");
  const auto sample_tor_process_supervision =
      CefTorOptInLaunchScaffold::evaluate_tor_process_supervision_placeholder("packaged_start_page");
  const auto sample_tor_launch_network_validation =
      CefTorOptInLaunchScaffold::evaluate_tor_launch_network_validation_placeholder(
          "packaged_start_page");
  const auto sample_external_browsing_after_launch =
      CefTorOptInLaunchScaffold::evaluate_external_browsing_unlock_after_launch_placeholder(
          "external_probe");
  std::cout << "Opt-in local Tor launch placeholder: "
            << cef_tor_opt_in_launch_state_label(sample_tor_local_launch.state) << " ("
            << sample_tor_local_launch.reason_code << ") — "
            << sample_tor_local_launch.user_safe_message << '\n';
  std::cout << "Tor binary path placeholder: "
            << cef_tor_opt_in_launch_state_label(sample_tor_binary_path.state) << " ("
            << sample_tor_binary_path.reason_code << ") — "
            << sample_tor_binary_path.user_safe_message << '\n';
  std::cout << "Tor process supervision placeholder: "
            << cef_tor_opt_in_launch_state_label(sample_tor_process_supervision.state) << " ("
            << sample_tor_process_supervision.reason_code << ") — "
            << sample_tor_process_supervision.user_safe_message << '\n';
  std::cout << "Tor launch network validation placeholder: "
            << cef_tor_opt_in_launch_state_label(sample_tor_launch_network_validation.state) << " ("
            << sample_tor_launch_network_validation.reason_code << ") — "
            << sample_tor_launch_network_validation.user_safe_message << '\n';
  std::cout << "External browsing after launch placeholder: "
            << cef_tor_opt_in_launch_decision_label(sample_external_browsing_after_launch.decision)
            << " (" << sample_external_browsing_after_launch.reason_code << ") — "
            << sample_external_browsing_after_launch.user_safe_message << '\n';
  const auto tor_opt_in_launch_command_summary = build_cef_tor_opt_in_launch_command_summary();
  print_cef_tor_opt_in_launch_command_report(std::cout, tor_opt_in_launch_command_summary);
  const auto sample_tor_opt_in_launch_command =
      CefTorOptInLaunchCommandScaffold::evaluate_tor_opt_in_launch_command_placeholder(
          "packaged_start_page");
  const auto sample_tor_opt_in_launch_env_gate =
      CefTorOptInLaunchCommandScaffold::evaluate_tor_opt_in_launch_env_gate_placeholder(
          "packaged_start_page");
  const auto sample_tor_opt_in_launch_spawn =
      CefTorOptInLaunchCommandScaffold::evaluate_tor_opt_in_launch_spawn_placeholder(
          "packaged_start_page");
  std::cout << "Opt-in Tor launch command placeholder: "
            << cef_tor_opt_in_launch_command_state_label(sample_tor_opt_in_launch_command.state)
            << " (" << sample_tor_opt_in_launch_command.reason_code << ") — "
            << sample_tor_opt_in_launch_command.user_safe_message << '\n';
  std::cout << "Opt-in Tor launch env gate placeholder: "
            << cef_tor_opt_in_launch_command_state_label(sample_tor_opt_in_launch_env_gate.state)
            << " (" << sample_tor_opt_in_launch_env_gate.reason_code << ") — "
            << sample_tor_opt_in_launch_env_gate.user_safe_message << '\n';
  std::cout << "Opt-in Tor launch spawn placeholder: "
            << cef_tor_opt_in_launch_command_state_label(sample_tor_opt_in_launch_spawn.state)
            << " (" << sample_tor_opt_in_launch_spawn.reason_code << ") — "
            << sample_tor_opt_in_launch_spawn.user_safe_message << '\n';
#endif
#ifdef LTOR_CEF_PROTOCOL_GATE_WIRED
  const auto protocol_gate_summary = action_gate_summary_from_config(config_);
  ltor_desktop::print_sample_protocol_gate_decisions(std::cout, protocol_gate_summary);
#endif
#ifdef LTOR_CEF_PROXY_SETTINGS_WIRED
  const CefTorProxyBuildInput proxy_input{
      config_.socks_host,
      config_.socks_port,
      "default",
      config_.tor_readiness_state,
      config_.tor_can_browse,
  };
  const auto proxy_summary = build_tor_proxy_settings_summary(proxy_input);
  print_tor_proxy_settings_report(std::cout, proxy_summary);
#endif
#ifdef LTOR_CEF_STORAGE_SETTINGS_WIRED
  const CefStorageBuildInput storage_input{
      "ltor-session-placeholder",
      config_.session_wipe_in_progress,
  };
  const auto storage_summary = build_storage_settings_summary(storage_input);
  print_storage_settings_report(std::cout, storage_summary);
#endif
#ifdef LTOR_CEF_FINGERPRINT_PREFERENCES_WIRED
  const CefFingerprintBuildInput fingerprint_input{"standard", "standard"};
  const auto fingerprint_summary = build_fingerprint_preferences_summary(fingerprint_input);
  print_fingerprint_preferences_report(std::cout, fingerprint_summary);
#endif

  if (!load_start_page_placeholder()) {
    phase_ = CefBrowserRuntimePhase::Failed;
    shutdown_placeholder();
    return 7;
  }

  if (config_.start_page_load_mode == "local_static_ready") {
    start_page_load_mode_status_ = "local_static_ready";
    std::cout << "Start page load mode: local_static_ready (Tor-gated status page target resolved).\n";
  }

  const CefSdkLayoutSummary sdk_layout = inspect_cef_sdk_layout(config_.cef_root);
#ifdef LTOR_CEF_LIBCEF_LINKED
  const bool libcef_linked = true;
#else
  const bool libcef_linked = false;
#endif
  const bool attempt_requested = first_window_attempt_requested_from_environment();

  browser_window_launch_status_ = default_browser_window_launch_status(
      sdk_layout, libcef_linked, attempt_requested);

  if (attempt_requested) {
    first_window_attempt_requested_ = true;
    std::cout << "first_window_attempt_requested: true\n";
    std::cout << "First window attempt requested (LTOR_CEF_ATTEMPT_FIRST_WINDOW=1).\n";
    std::cout.flush();
    const auto attempt = maybe_attempt_first_browser_window(config_, argc, argv);
    cef_initialize_called_ = attempt.cef_initialize_called;
    browser_window_created_ = attempt.browser_window_created;
    cef_message_loop_entered_ = attempt.cef_message_loop_entered;
    close_requested_ = attempt.close_requested;
    cef_shutdown_called_ = attempt.cef_shutdown_called;
    shutdown_clean_ = attempt.shutdown_clean;
    std::cout << "cef_initialize_called: "
              << (cef_initialize_called_ ? "true" : "false") << '\n';
    std::cout << "browser_window_created: "
              << (browser_window_created_ ? "true" : "false") << '\n';
    std::cout << "cef_message_loop_entered: "
              << (cef_message_loop_entered_ ? "true" : "false") << '\n';
    std::cout << "close_requested: " << (close_requested_ ? "true" : "false") << '\n';
    std::cout << "cef_shutdown_called: " << (cef_shutdown_called_ ? "true" : "false") << '\n';
    std::cout << "shutdown_clean: " << (shutdown_clean_ ? "true" : "false") << '\n';
    if (attempt.requested) {
      if (attempt.launch_status != nullptr) {
        browser_window_launch_status_ = attempt.launch_status;
      }
      if (attempt.succeeded) {
        start_page_load_mode_status_ = "local_load_attempted";
      }
      if (!attempt.detail.empty()) {
        std::cout << "First window attempt: " << attempt.detail << '\n';
      }
      if (!attempt.succeeded) {
        std::cout << "First window attempt did not complete; runtime privacy enforcement "
                     "remains incomplete.\n";
      }
    }
  } else if (cef_first_window_attempt_available(sdk_layout, libcef_linked)) {
    std::cout << "First window attempt available: set LTOR_CEF_ATTEMPT_FIRST_WINDOW=1 to try "
                 "(safe local start page only; action gate already evaluated).\n";
  }

  phase_ = CefBrowserRuntimePhase::ReadyForFutureNavigation;
  std::cout << "CEF browser runtime scaffold reached ready-for-future-navigation.\n";
  if (!libcef_linked) {
    std::cout << "libcef is not linked; CefInitialize runs only with -DLTOR_CEF_LINK_LIBCEF=ON.\n";
  }
  std::cout << "Real CEF callbacks and runtime privacy enforcement are not wired yet.\n";

  print_config_summary(std::cout);

  shutdown_placeholder();
  return 0;
}

bool CefBrowserRuntime::initialize_cef_placeholder() {
  phase_ = CefBrowserRuntimePhase::CefInitPlaceholder;
#ifdef LTOR_CEF_LIBCEF_LINKED
  if (first_window_attempt_requested_from_environment()) {
    std::cout << "CEF init placeholder: scaffold phase only; opt-in CefInitialize may run "
                 "later in this process.\n";
  } else {
    std::cout << "CEF init placeholder: CefInitialize is not called in this scaffold.\n";
  }
#else
  std::cout << "CEF init placeholder: CefInitialize is not called in this scaffold.\n";
#endif
  if (local_cef_scaffold_enabled()) {
    std::cout << "Local CEF SDK path: " << config_.cef_root << '\n';
  } else {
    std::cout << "Local CEF runtime scaffold is disabled in this build.\n";
  }
  cef_initialized_placeholder_ = true;
  return true;
}

bool CefBrowserRuntime::create_browser_window_placeholder() {
  if (!cef_initialized_placeholder_) {
    return false;
  }

  phase_ = CefBrowserRuntimePhase::WindowCreatePlaceholder;
  std::cout << "Browser window placeholder: no real Chromium view is created.\n";
  std::cout << "Planned UI entry: " << config_.ui_entry_point << '\n';
  window_created_placeholder_ = true;
  return true;
}

bool CefBrowserRuntime::tor_gate_allows_loading() const {
  if (!window_created_placeholder_) {
    return false;
  }

  if (config_.tor_required && !config_.tor_can_browse) {
    return false;
  }

  return true;
}

NavigationGatePlaceholderResult CefBrowserRuntime::evaluate_action_gate_before_navigation(
    const std::string& url) const {
#ifdef LTOR_CEF_NAVIGATION_GATE_WIRED
  const ltor_desktop::NavigationGate navigation_gate(action_gate_summary_from_config(config_));
  return from_navigation_gate_decision(
      navigation_gate.handle_address_bar_navigation_placeholder(url));
#endif

  NavigationGatePlaceholderResult result{
      false,
      false,
      false,
      "action_gate_placeholder",
      "Action gate placeholder evaluated navigation request.",
      true,
      false,
  };

  if (config_.session_wipe_in_progress) {
    result.blocked = true;
    result.reason_code = "session_wipe_in_progress";
    result.user_safe_message = "Navigation blocked while New Identity wipe is in progress.";
    return result;
  }

  if (config_.tor_required && !config_.tor_can_browse) {
    result.deferred = true;
    result.reason_code = "tor_not_ready";
    result.tor_readiness_required = true;
    result.user_safe_message = "Navigation deferred until Tor is ready.";
    return result;
  }

  if (url.rfind("file://", 0) == 0) {
    result.blocked = true;
    result.reason_code = "unsafe_file_url";
    result.user_safe_message = "Local file URLs are blocked by default policy placeholder.";
    return result;
  }

  result.allowed = true;
  result.reason_code = "cef_enforcement_placeholder";
  result.user_safe_message =
      "Navigation permitted by placeholder gate; real CEF callbacks are not wired yet.";
  return result;
}

bool CefBrowserRuntime::connect_hook_interface_placeholder() {
  if (!window_created_placeholder_) {
    return false;
  }

  phase_ = CefBrowserRuntimePhase::ActionGatePlaceholder;
  std::cout << "CEF hook interface connection placeholder:\n";
  std::cout << "  - before_navigation -> NavigationGate::on_before_browse_navigation_placeholder "
               "(future CefRequestHandler::OnBeforeBrowse)\n";
  std::cout << "  - before_resource_request -> future OnBeforeResourceLoad\n";
  std::cout << "  - before_download -> DownloadGate::on_before_download_placeholder "
               "(future CefDownloadHandler::OnBeforeDownload)\n";
  std::cout << "  - before_popup -> PermissionGate::on_before_popup_placeholder "
               "(future CefLifeSpanHandler::OnBeforePopup)\n";
  std::cout << "  - before_permission_request -> PermissionGate::on_before_permission_placeholder "
               "(future CefPermissionHandler)\n";
  std::cout << "  - before_external_protocol -> ProtocolGate::on_before_external_protocol_placeholder "
               "(future CefRequestHandler::OnProtocolExecution)\n";
  std::cout << "  - proxy_settings -> CefTorProxySettings (future CefInitialize proxy flags)\n";
  std::cout << "  - storage_settings -> CefStorageSettings (future CefInitialize user-data/cache flags)\n";
  std::cout << "  - fingerprint_preferences -> CefFingerprintPreferences (future Chromium privacy flags)\n";
  std::cout << "  - navigation_policy_hooks -> CefNavigationPolicyHookScaffold "
               "(future CefRequestHandler / CefDownloadHandler / CefPermissionHandler)\n";
  std::cout << "  - download_permission_policy -> CefDownloadPermissionPolicyScaffold "
               "(future CefDownloadHandler::OnBeforeDownload permission gate)\n";
  std::cout << "  - popup_window_policy -> CefPopupWindowPolicyScaffold "
               "(future CefLifeSpanHandler::OnBeforePopup permission gate)\n";
  std::cout << "  - javascript_dialog_policy -> CefJavascriptDialogPolicyScaffold "
               "(future CefJSDialogHandler::OnJSDialog / OnBeforeUnloadDialog)\n";
  std::cout << "  - context_menu_policy -> CefContextMenuPolicyScaffold "
               "(future CefContextMenuHandler::OnBeforeContextMenu / OnContextMenuCommand)\n";
  std::cout << "  - devtools_policy -> CefDevtoolsPolicyScaffold "
               "(future CefDevTools / inspect element / remote debugging gates)\n";
  std::cout << "  - clipboard_policy -> CefClipboardPolicyScaffold "
               "(future clipboard read/write and copy/cut/paste command gates)\n";
  std::cout << "  - file_dialog_policy -> CefFileDialogPolicyScaffold "
               "(future CefDialogHandler / file upload / save dialog gates)\n";
  std::cout << "  - permission_request_policy -> CefPermissionRequestPolicyScaffold "
               "(future CefPermissionHandler::OnRequestPermission / media/device gates)\n";
  std::cout << "  - media_device_policy -> CefMediaDevicePolicyScaffold "
               "(future getUserMedia / enumerateDevices / screen capture gates)\n";
  std::cout << "  - printing_policy -> CefPrintingPolicyScaffold "
               "(future print dialog / print-to-PDF / system printer gates)\n";
  std::cout << "  - ssl_certificate_policy -> CefSslCertificatePolicyScaffold "
               "(future certificate error / mixed content / HSTS / client cert gates)\n";
  std::cout << "  - keychain_safe_storage_avoidance -> CefKeychainSafeStorageAvoidanceScaffold "
               "(private-alpha Chromium switches to avoid macOS Keychain / Safe Storage prompts)\n";
  std::cout << "  - request_resource_policy -> CefRequestResourcePolicyScaffold "
               "(future main-frame / subresource / XHR / WebSocket request gates)\n";
  std::cout << "  - cookie_policy -> CefCookiePolicyScaffold "
               "(future CefCookieManager / cookie read-write / persistence gates)\n";
  std::cout << "  - cache_storage_policy -> CefCacheStoragePolicyScaffold "
               "(future cache / localStorage / IndexedDB / Cache Storage API gates)\n";
  std::cout << "  - service_worker_policy -> CefServiceWorkerPolicyScaffold "
               "(future service-worker registration / fetch / background sync gates)\n";
  std::cout << "  - extension_policy -> CefExtensionPolicyScaffold "
               "(future extension load / install / content-script / native-messaging gates)\n";
  std::cout << "  - tor_proxy_settings_policy -> CefTorProxySettingsScaffold "
               "(future CefInitialize Tor SOCKS proxy flags when Tor ready)\n";
  std::cout << "  - tor_readiness_gate -> CefTorReadinessGateScaffold "
               "(future CEF proxy apply / external browsing unlock when Tor ready)\n";
  std::cout << "  - tor_opt_in_launch -> CefTorOptInLaunchScaffold "
               "(future explicit private-alpha local Tor launch; blocked by default)\n";
  std::cout << "Real CEF callbacks are not registered in this scaffold.\n";
  const auto policy_hooks_summary = build_cef_navigation_policy_hooks_summary();
  print_cef_navigation_policy_hooks_report(std::cout, policy_hooks_summary);
  const auto download_permission_summary = build_cef_download_permission_policy_summary();
  print_cef_download_permission_policy_report(std::cout, download_permission_summary);
  const auto popup_window_policy_summary = build_cef_popup_window_policy_summary();
  print_cef_popup_window_policy_report(std::cout, popup_window_policy_summary);
  const auto javascript_dialog_policy_summary = build_cef_javascript_dialog_policy_summary();
  print_cef_javascript_dialog_policy_report(std::cout, javascript_dialog_policy_summary);
  const auto context_menu_policy_summary = build_cef_context_menu_policy_summary();
  print_cef_context_menu_policy_report(std::cout, context_menu_policy_summary);
  const auto devtools_policy_summary = build_cef_devtools_policy_summary();
  print_cef_devtools_policy_report(std::cout, devtools_policy_summary);
  const auto clipboard_policy_summary = build_cef_clipboard_policy_summary();
  print_cef_clipboard_policy_report(std::cout, clipboard_policy_summary);
  const auto file_dialog_policy_summary = build_cef_file_dialog_policy_summary();
  print_cef_file_dialog_policy_report(std::cout, file_dialog_policy_summary);
  const auto permission_request_policy_summary = build_cef_permission_request_policy_summary();
  print_cef_permission_request_policy_report(std::cout, permission_request_policy_summary);
  const auto media_device_policy_summary = build_cef_media_device_policy_summary();
  print_cef_media_device_policy_report(std::cout, media_device_policy_summary);
  const auto printing_policy_summary = build_cef_printing_policy_summary();
  print_cef_printing_policy_report(std::cout, printing_policy_summary);
  const auto ssl_certificate_policy_summary = build_cef_ssl_certificate_policy_summary();
  print_cef_ssl_certificate_policy_report(std::cout, ssl_certificate_policy_summary);
  const auto keychain_safe_storage_avoidance_summary =
      build_cef_keychain_safe_storage_avoidance_summary();
  print_cef_keychain_safe_storage_avoidance_report(std::cout,
                                                   keychain_safe_storage_avoidance_summary);
  const auto request_resource_policy_summary = build_cef_request_resource_policy_summary();
  print_cef_request_resource_policy_report(std::cout, request_resource_policy_summary);
  const auto cookie_policy_summary = build_cef_cookie_policy_summary();
  print_cef_cookie_policy_report(std::cout, cookie_policy_summary);
  const auto cache_storage_policy_summary = build_cef_cache_storage_policy_summary();
  print_cef_cache_storage_policy_report(std::cout, cache_storage_policy_summary);
  const auto service_worker_policy_summary = build_cef_service_worker_policy_summary();
  print_cef_service_worker_policy_report(std::cout, service_worker_policy_summary);
  const auto extension_policy_summary = build_cef_extension_policy_summary();
  print_cef_extension_policy_report(std::cout, extension_policy_summary);
  const auto tor_proxy_settings_policy_summary = build_cef_tor_proxy_settings_policy_summary();
  print_cef_tor_proxy_settings_policy_report(std::cout, tor_proxy_settings_policy_summary);
  const auto tor_readiness_gate_summary = build_cef_tor_readiness_gate_summary();
  print_cef_tor_readiness_gate_report(std::cout, tor_readiness_gate_summary);
  const auto cef_proxy_apply_guard_summary = build_cef_proxy_apply_readiness_guard_summary();
  print_cef_proxy_apply_readiness_guard_report(std::cout, cef_proxy_apply_guard_summary);
  const auto cef_proxy_apply_dry_run_report_summary = build_cef_proxy_apply_dry_run_report_summary();
  print_cef_proxy_apply_dry_run_report(std::cout, cef_proxy_apply_dry_run_report_summary);
  const auto cef_proxy_apply_opt_in_manual_path_summary =
      build_cef_proxy_apply_opt_in_manual_path_summary();
  print_cef_proxy_apply_opt_in_manual_path(std::cout, cef_proxy_apply_opt_in_manual_path_summary);
  const auto tor_opt_in_launch_summary = build_cef_tor_opt_in_launch_summary();
  print_cef_tor_opt_in_launch_report(std::cout, tor_opt_in_launch_summary);
  hook_interface_connected_placeholder_ = true;
  return true;
}

bool CefBrowserRuntime::load_start_page_placeholder() {
  phase_ = CefBrowserRuntimePhase::StartPagePlaceholder;
  std::cout << "Configured start page: " << config_.configured_start_page << '\n';
  std::cout << "Resolved start page target: " << config_.resolved_start_page_target << '\n';
  std::cout << "Start page source: " << config_.start_page_source << '\n';
  std::cout << "Start page load mode: " << config_.start_page_load_mode << '\n';
  std::cout << "Start page gate decision: " << config_.start_page_gate_decision << " ("
            << config_.start_page_gate_reason << ")\n";
  if (config_.start_page_load_mode == "placeholder_only") {
    std::cout << "No real page load occurs in this scaffold.\n";
  } else {
    std::cout << "Local start page target is ready; real CEF load requires libcef link + opt-in.\n";
  }
  return true;
}

void CefBrowserRuntime::shutdown_placeholder() {
  phase_ = CefBrowserRuntimePhase::ShutdownPlaceholder;
  std::cout << "Shutdown placeholder: future work must call CefShutdown and wipe session state.\n";
  window_created_placeholder_ = false;
  cef_initialized_placeholder_ = false;
  shutdown_complete_ = true;
}

CefBrowserRuntimePhase CefBrowserRuntime::phase() const {
  return phase_;
}

bool CefBrowserRuntime::local_cef_scaffold_enabled() const {
  return local_cef_runtime_scaffold_compiled();
}

const CefBrowserRuntimeConfig& CefBrowserRuntime::config() const {
  return config_;
}

CefRuntimeConfigSummary CefBrowserRuntime::build_config_summary() const {
  const CefSdkLayoutSummary sdk_layout = inspect_cef_sdk_layout(config_.cef_root);
#ifdef LTOR_CEF_LIBCEF_LINKED
  const bool libcef_linked = true;
#else
  const bool libcef_linked = false;
#endif
  const bool attempt_requested = first_window_attempt_requested_from_environment();

  CefRuntimeConfigSummary summary{};
  summary.local_cef_root_detected = !config_.cef_root.empty();
  summary.runtime_target_enabled = local_cef_scaffold_enabled();
  summary.cef_headers_compiled = cef_headers_compiled();
  summary.sdk_layout_valid = sdk_layout.layout_valid;
  summary.sdk_layout_kind = sdk_layout.layout_kind != nullptr ? sdk_layout.layout_kind
                                                              : "unknown";
  summary.first_window_attempt_available =
      cef_first_window_attempt_available(sdk_layout, libcef_linked);
  summary.first_window_attempt_requested = first_window_attempt_requested_;
  summary.cef_initialize_called = cef_initialize_called_;
  summary.browser_window_created = browser_window_created_;
  summary.cef_message_loop_entered = cef_message_loop_entered_;
  summary.close_requested = close_requested_;
  summary.cef_shutdown_called = cef_shutdown_called_;
  summary.shutdown_clean = shutdown_clean_;
  summary.action_gate_before_start_page = true;
  summary.libcef_linked = libcef_linked;
  summary.browser_window_launch = browser_window_launch_status_.empty()
                                      ? default_browser_window_launch_status(
                                            sdk_layout, libcef_linked, attempt_requested)
                                      : browser_window_launch_status_.c_str();
  summary.configured_start_page = config_.configured_start_page.empty()
                                      ? config_.start_page_url.c_str()
                                      : config_.configured_start_page.c_str();
  summary.resolved_start_page_target =
      config_.resolved_start_page_target.empty() ? config_.start_page_url.c_str()
                                                 : config_.resolved_start_page_target.c_str();
  summary.start_page_source = config_.start_page_source.empty() ? "about_blank"
                                                                : config_.start_page_source.c_str();
  summary.start_page_load_mode =
      start_page_load_mode_status_.empty() ? config_.start_page_load_mode.c_str()
                                           : start_page_load_mode_status_.c_str();
  summary.start_page_gate_decision = config_.start_page_gate_decision.empty()
                                         ? "pending"
                                         : config_.start_page_gate_decision.c_str();
  summary.runtime_privacy_enforcement = "not_complete";
#ifdef LTOR_CEF_PROXY_SETTINGS_WIRED
  const CefTorProxyBuildInput proxy_input{
      config_.socks_host,
      config_.socks_port,
      "default",
      config_.tor_readiness_state,
      config_.tor_can_browse,
  };
  const auto proxy_summary = build_tor_proxy_settings_summary(proxy_input);
  summary.proxy_mode = cef_tor_proxy_mode_label(proxy_summary.proxy_mode);
  summary.proxy_reason_code = proxy_summary.reason_code;
  summary.proxy_socks_endpoint = proxy_summary.socks_endpoint;
  summary.proxy_clearnet_fallback_allowed = proxy_summary.clearnet_fallback_allowed;
  summary.tor_supervision_state = proxy_summary.tor_supervision_state;
  summary.tor_supervision_enabled = proxy_summary.tor_supervision_enabled;
  summary.tor_launch_in_normal_validation = proxy_summary.tor_launch_in_normal_validation;
  summary.tor_binary_bundled = proxy_summary.tor_binary_bundled;
  summary.tor_bootstrap_verified = proxy_summary.tor_bootstrap_verified;
  summary.browsing_locked_until_tor_ready = proxy_summary.browsing_locked_until_tor_ready;
  summary.external_browsing_allowed = proxy_summary.external_browsing_allowed;
  summary.tor_binary_configured = proxy_summary.tor_binary_configured;
  summary.tor_binary_path_label = proxy_summary.tor_binary_path_label;
  summary.tor_binary_detected = proxy_summary.tor_binary_detected;
  summary.tor_config_source = proxy_summary.tor_config_source;
  summary.tor_socks_endpoint_configured = proxy_summary.tor_socks_endpoint_configured;
  summary.tor_control_port_configured = proxy_summary.tor_control_port_configured;
  summary.tor_detection_mode = proxy_summary.tor_detection_mode;
  summary.tor_detection_launches_process = proxy_summary.tor_detection_launches_process;
  summary.tor_detection_makes_network_calls = proxy_summary.tor_detection_makes_network_calls;
  summary.tor_browsing_enabled = proxy_summary.tor_browsing_enabled;
  summary.tor_bootstrap_check_mode = proxy_summary.tor_bootstrap_check_mode;
  summary.tor_control_connection_attempted = proxy_summary.tor_control_connection_attempted;
  summary.tor_control_auth_attempted = proxy_summary.tor_control_auth_attempted;
  summary.tor_bootstrap_percent_label = proxy_summary.tor_bootstrap_percent_label;
  summary.tor_bootstrap_status_label = proxy_summary.tor_bootstrap_status_label;
  summary.tor_browsing_unlocked_by_bootstrap = proxy_summary.tor_browsing_unlocked_by_bootstrap;
  summary.cef_proxy_mode = proxy_summary.cef_proxy_mode;
  summary.cef_proxy_scheme = proxy_summary.cef_proxy_scheme;
  summary.cef_proxy_host_label = proxy_summary.cef_proxy_host_label;
  summary.cef_proxy_port_label = proxy_summary.cef_proxy_port_label;
  summary.cef_proxy_dns_mode = proxy_summary.cef_proxy_dns_mode;
  summary.cef_proxy_bypass_list_policy = proxy_summary.cef_proxy_bypass_list_policy;
  summary.cef_proxy_applied_to_command_line = proxy_summary.cef_proxy_applied_to_command_line;
  summary.cef_proxy_enforcement_enabled = proxy_summary.cef_proxy_enforcement_enabled;
  summary.cef_proxy_requires_tor_bootstrap = proxy_summary.cef_proxy_requires_tor_bootstrap;
  summary.cef_proxy_waits_for_tor_ready = proxy_summary.cef_proxy_waits_for_tor_ready;
  summary.cef_external_browsing_unlocked = proxy_summary.cef_external_browsing_unlocked;
#else
  const CefTorProxyBuildInput proxy_input{
      config_.socks_host,
      config_.socks_port,
      "default",
      config_.tor_readiness_state,
      config_.tor_can_browse,
  };
  const auto proxy_summary = build_tor_proxy_settings_summary(proxy_input);
  summary.proxy_mode = cef_tor_proxy_mode_label(proxy_summary.proxy_mode);
  summary.proxy_reason_code = proxy_summary.reason_code;
  summary.proxy_socks_endpoint = proxy_summary.socks_endpoint;
  summary.proxy_clearnet_fallback_allowed = proxy_summary.clearnet_fallback_allowed;
  summary.tor_supervision_state = proxy_summary.tor_supervision_state;
  summary.tor_supervision_enabled = proxy_summary.tor_supervision_enabled;
  summary.tor_launch_in_normal_validation = proxy_summary.tor_launch_in_normal_validation;
  summary.tor_binary_bundled = proxy_summary.tor_binary_bundled;
  summary.tor_bootstrap_verified = proxy_summary.tor_bootstrap_verified;
  summary.browsing_locked_until_tor_ready = proxy_summary.browsing_locked_until_tor_ready;
  summary.external_browsing_allowed = proxy_summary.external_browsing_allowed;
  summary.tor_binary_configured = proxy_summary.tor_binary_configured;
  summary.tor_binary_path_label = proxy_summary.tor_binary_path_label;
  summary.tor_binary_detected = proxy_summary.tor_binary_detected;
  summary.tor_config_source = proxy_summary.tor_config_source;
  summary.tor_socks_endpoint_configured = proxy_summary.tor_socks_endpoint_configured;
  summary.tor_control_port_configured = proxy_summary.tor_control_port_configured;
  summary.tor_detection_mode = proxy_summary.tor_detection_mode;
  summary.tor_detection_launches_process = proxy_summary.tor_detection_launches_process;
  summary.tor_detection_makes_network_calls = proxy_summary.tor_detection_makes_network_calls;
  summary.tor_browsing_enabled = proxy_summary.tor_browsing_enabled;
  summary.tor_bootstrap_check_mode = proxy_summary.tor_bootstrap_check_mode;
  summary.tor_control_connection_attempted = proxy_summary.tor_control_connection_attempted;
  summary.tor_control_auth_attempted = proxy_summary.tor_control_auth_attempted;
  summary.tor_bootstrap_percent_label = proxy_summary.tor_bootstrap_percent_label;
  summary.tor_bootstrap_status_label = proxy_summary.tor_bootstrap_status_label;
  summary.tor_browsing_unlocked_by_bootstrap = proxy_summary.tor_browsing_unlocked_by_bootstrap;
  summary.cef_proxy_mode = proxy_summary.cef_proxy_mode;
  summary.cef_proxy_scheme = proxy_summary.cef_proxy_scheme;
  summary.cef_proxy_host_label = proxy_summary.cef_proxy_host_label;
  summary.cef_proxy_port_label = proxy_summary.cef_proxy_port_label;
  summary.cef_proxy_dns_mode = proxy_summary.cef_proxy_dns_mode;
  summary.cef_proxy_bypass_list_policy = proxy_summary.cef_proxy_bypass_list_policy;
  summary.cef_proxy_applied_to_command_line = proxy_summary.cef_proxy_applied_to_command_line;
  summary.cef_proxy_enforcement_enabled = proxy_summary.cef_proxy_enforcement_enabled;
  summary.cef_proxy_requires_tor_bootstrap = proxy_summary.cef_proxy_requires_tor_bootstrap;
  summary.cef_proxy_waits_for_tor_ready = proxy_summary.cef_proxy_waits_for_tor_ready;
  summary.cef_external_browsing_unlocked = proxy_summary.cef_external_browsing_unlocked;
#endif
  const auto policy_hooks_summary = build_cef_navigation_policy_hooks_summary();
  apply_policy_hooks_to_runtime_summary(summary, policy_hooks_summary);
  const auto download_permission_summary = build_cef_download_permission_policy_summary();
  apply_download_permission_policy_to_runtime_summary(summary, download_permission_summary);
  const auto popup_window_policy_summary = build_cef_popup_window_policy_summary();
  apply_popup_window_policy_to_runtime_summary(summary, popup_window_policy_summary);
  const auto javascript_dialog_policy_summary = build_cef_javascript_dialog_policy_summary();
  apply_javascript_dialog_policy_to_runtime_summary(summary, javascript_dialog_policy_summary);
  const auto context_menu_policy_summary = build_cef_context_menu_policy_summary();
  apply_context_menu_policy_to_runtime_summary(summary, context_menu_policy_summary);
  const auto devtools_policy_summary = build_cef_devtools_policy_summary();
  apply_devtools_policy_to_runtime_summary(summary, devtools_policy_summary);
  const auto clipboard_policy_summary = build_cef_clipboard_policy_summary();
  apply_clipboard_policy_to_runtime_summary(summary, clipboard_policy_summary);
  const auto file_dialog_policy_summary = build_cef_file_dialog_policy_summary();
  apply_file_dialog_policy_to_runtime_summary(summary, file_dialog_policy_summary);
  const auto permission_request_policy_summary = build_cef_permission_request_policy_summary();
  apply_permission_request_policy_to_runtime_summary(summary, permission_request_policy_summary);
  const auto media_device_policy_summary = build_cef_media_device_policy_summary();
  apply_media_device_policy_to_runtime_summary(summary, media_device_policy_summary);
  const auto printing_policy_summary = build_cef_printing_policy_summary();
  apply_printing_policy_to_runtime_summary(summary, printing_policy_summary);
  const auto ssl_certificate_policy_summary = build_cef_ssl_certificate_policy_summary();
  apply_ssl_certificate_policy_to_runtime_summary(summary, ssl_certificate_policy_summary);
  const auto request_resource_policy_summary = build_cef_request_resource_policy_summary();
  apply_request_resource_policy_to_runtime_summary(summary, request_resource_policy_summary);
  const auto cookie_policy_summary = build_cef_cookie_policy_summary();
  apply_cookie_policy_to_runtime_summary(summary, cookie_policy_summary);
  const auto cache_storage_policy_summary = build_cef_cache_storage_policy_summary();
  apply_cache_storage_policy_to_runtime_summary(summary, cache_storage_policy_summary);
  const auto service_worker_policy_summary = build_cef_service_worker_policy_summary();
  apply_service_worker_policy_to_runtime_summary(summary, service_worker_policy_summary);
  const auto extension_policy_summary = build_cef_extension_policy_summary();
  apply_extension_policy_to_runtime_summary(summary, extension_policy_summary);
  const auto tor_proxy_settings_policy_summary = build_cef_tor_proxy_settings_policy_summary();
  apply_tor_proxy_settings_policy_to_runtime_summary(summary, tor_proxy_settings_policy_summary);
  const auto tor_readiness_gate_summary = build_cef_tor_readiness_gate_summary();
  apply_tor_readiness_gate_to_runtime_summary(summary, tor_readiness_gate_summary);
  const auto cef_proxy_apply_guard_summary = build_cef_proxy_apply_readiness_guard_summary();
  apply_cef_proxy_apply_readiness_guard_to_runtime_summary(summary, cef_proxy_apply_guard_summary);
  const auto cef_proxy_apply_dry_run_report_summary = build_cef_proxy_apply_dry_run_report_summary();
  apply_cef_proxy_apply_dry_run_report_to_runtime_summary(summary,
                                                            cef_proxy_apply_dry_run_report_summary);
  const auto cef_proxy_apply_opt_in_manual_path_summary =
      build_cef_proxy_apply_opt_in_manual_path_summary();
  apply_cef_proxy_apply_opt_in_manual_path_to_runtime_summary(
      summary, cef_proxy_apply_opt_in_manual_path_summary);
  const auto tor_opt_in_launch_summary = build_cef_tor_opt_in_launch_summary();
  apply_tor_opt_in_launch_to_runtime_summary(summary, tor_opt_in_launch_summary);
  const auto tor_opt_in_launch_command_summary = build_cef_tor_opt_in_launch_command_summary();
  apply_tor_opt_in_launch_command_to_runtime_summary(summary, tor_opt_in_launch_command_summary);
#ifdef LTOR_CEF_STORAGE_SETTINGS_WIRED
  const CefStorageBuildInput storage_input{
      "ltor-session-placeholder",
      config_.session_wipe_in_progress,
  };
  const auto storage_summary = build_storage_settings_summary(storage_input);
  summary.storage_mode = cef_storage_isolation_mode_label(storage_summary.storage_mode);
  summary.storage_profile_path_label = storage_summary.profile_root_path_label;
  summary.storage_cache_path_label = storage_summary.cache_path_label;
  summary.persist_session_cookies = storage_summary.persist_session_cookies;
  summary.download_metadata_persistence = storage_summary.download_metadata_persistence;
  summary.storage_secure_deletion_claimed = storage_summary.secure_deletion_claimed;
#else
  summary.storage_mode = "ephemeral_session";
  summary.storage_profile_path_label = "build/local-cef-demo/profile";
  summary.storage_cache_path_label = "build/local-cef-demo/cache";
  summary.persist_session_cookies = false;
  summary.download_metadata_persistence = false;
  summary.storage_secure_deletion_claimed = false;
#endif
  const CefEphemeralStoragePaths ephemeral_paths = resolve_ephemeral_cef_storage_paths();
  summary.ephemeral_profile_enabled = ephemeral_paths.ephemeral_profile_enabled;
  summary.persistent_browser_storage_disabled =
      ephemeral_paths.persistent_browser_storage_disabled;
  summary.keychain_integration_used_by_ltor = ephemeral_paths.keychain_integration_used_by_ltor;
  if (!ephemeral_paths.profile_path_label.empty()) {
    summary.storage_profile_path_label = ephemeral_paths.profile_path_label;
  }
  if (!ephemeral_paths.cache_path_label.empty()) {
    summary.storage_cache_path_label = ephemeral_paths.cache_path_label;
  }
#ifdef LTOR_CEF_FINGERPRINT_PREFERENCES_WIRED
  const CefFingerprintBuildInput fingerprint_input{"standard", "standard"};
  const auto fingerprint_summary = build_fingerprint_preferences_summary(fingerprint_input);
  summary.fingerprint_mode = fingerprint_summary.fingerprint_mode;
  summary.fingerprint_webrtc_policy = fingerprint_summary.webrtc_policy;
  summary.fingerprint_complete_protection_claimed = fingerprint_summary.complete_protection_claimed;
  summary.fingerprint_runtime_enforcement_active = fingerprint_summary.runtime_enforcement_active;
#else
  summary.fingerprint_mode = "standard";
  summary.fingerprint_webrtc_policy = "disabled";
  summary.fingerprint_complete_protection_claimed = false;
  summary.fingerprint_runtime_enforcement_active = false;
#endif
  summary.start_page_gate = evaluate_action_gate_before_navigation(
      config_.resolved_start_page_target.empty() ? config_.start_page_url
                                                 : config_.resolved_start_page_target);
#ifdef LTOR_CEF_NAVIGATION_GATE_WIRED
  const ltor_desktop::NavigationGate navigation_gate(action_gate_summary_from_config(config_));
  const auto gate_decision = navigation_gate.handle_start_page_navigation_placeholder(
      config_.resolved_start_page_target.empty() ? config_.start_page_url
                                                 : config_.resolved_start_page_target);
  summary.start_page_gate = from_navigation_gate_decision(gate_decision);
#endif
  return summary;
}

void CefBrowserRuntime::print_config_summary(std::ostream& output) const {
  const auto summary = build_config_summary();

  output << "\n== CEF runtime config summary ==\n";
  output << "  app_name: " << config_.app_name << '\n';
  output << "  app_version: " << config_.app_version << '\n';
  output << "  local_cef_root_detected: "
         << (summary.local_cef_root_detected ? "true" : "false") << '\n';
  if (summary.local_cef_root_detected) {
    output << "  cef_root: " << config_.cef_root << '\n';
    output << "  resources_path: " << config_.resources_path << '\n';
    output << "  subprocess_path_placeholder: " << config_.subprocess_path << '\n';
  } else {
    output << "  cef_root: (not configured)\n";
    output << "  resources_path: (pending LTOR_CEF_ROOT)\n";
    output << "  subprocess_path_placeholder: (pending LTOR_CEF_ROOT)\n";
  }
  output << "  runtime_target_enabled: "
         << (summary.runtime_target_enabled ? "true" : "false") << '\n';
  output << "  cef_headers_compiled: "
         << (summary.cef_headers_compiled ? "true" : "false") << '\n';
  output << "  sdk_layout_valid: " << (summary.sdk_layout_valid ? "true" : "false") << '\n';
  output << "  sdk_layout_kind: " << summary.sdk_layout_kind << '\n';
  output << "  first_window_attempt_available: "
         << (summary.first_window_attempt_available ? "true" : "false") << '\n';
  output << "  first_window_attempt_requested: "
         << (summary.first_window_attempt_requested ? "true" : "false") << '\n';
  output << "  cef_initialize_called: "
         << (summary.cef_initialize_called ? "true" : "false") << '\n';
  output << "  browser_window_created: "
         << (summary.browser_window_created ? "true" : "false") << '\n';
  output << "  cef_message_loop_entered: "
         << (summary.cef_message_loop_entered ? "true" : "false") << '\n';
  output << "  close_requested: " << (summary.close_requested ? "true" : "false") << '\n';
  output << "  cef_shutdown_called: "
         << (summary.cef_shutdown_called ? "true" : "false") << '\n';
  output << "  shutdown_clean: " << (summary.shutdown_clean ? "true" : "false") << '\n';
  output << "  libcef_linked: " << (summary.libcef_linked ? "true" : "false") << '\n';
  output << "  browser_window_launch: " << summary.browser_window_launch << '\n';
  output << "  configured_start_page: " << summary.configured_start_page << '\n';
  output << "  resolved_start_page_target: " << summary.resolved_start_page_target << '\n';
  output << "  start_page_source: " << summary.start_page_source << '\n';
  output << "  start_page_load_mode: " << summary.start_page_load_mode << '\n';
  output << "  start_page_gate_decision: " << summary.start_page_gate_decision << '\n';
  output << "  start_page_url: " << config_.start_page_url << '\n';
  output << "  ui_entry_point: " << config_.ui_entry_point << '\n';
  output << "  action_gate_before_start_page: "
         << (summary.action_gate_before_start_page ? "true" : "false");
  if (summary.start_page_gate.blocked) {
    output << " — block (" << summary.start_page_gate.reason_code << ")\n";
  } else if (summary.start_page_gate.deferred) {
    output << " — defer (" << summary.start_page_gate.reason_code << ")\n";
  } else if (summary.start_page_gate.allowed) {
    output << " — allow (" << summary.start_page_gate.reason_code << ")\n";
  } else {
    output << " — pending\n";
  }
  output << "  runtime_privacy_enforcement: " << summary.runtime_privacy_enforcement
         << '\n';
  output << "  tor_required: " << (config_.tor_required ? "true" : "false") << '\n';
  output << "  tor_can_browse (placeholder): "
         << (config_.tor_can_browse ? "true" : "false") << '\n';
  output << "  proxy_mode: " << summary.proxy_mode << " (" << summary.proxy_reason_code
         << ")\n";
  output << "  proxy_socks_endpoint: " << summary.proxy_socks_endpoint << '\n';
  output << "  clearnet_fallback_allowed: "
         << (summary.proxy_clearnet_fallback_allowed ? "true" : "false") << '\n';
  output << "  tor_supervision_state: " << summary.tor_supervision_state << '\n';
  output << "  tor_supervision_enabled: " << summary.tor_supervision_enabled << '\n';
  output << "  tor_launch_in_normal_validation: "
         << (summary.tor_launch_in_normal_validation ? "true" : "false") << '\n';
  output << "  tor_binary_bundled: " << (summary.tor_binary_bundled ? "true" : "false") << '\n';
  output << "  tor_bootstrap_verified: "
         << (summary.tor_bootstrap_verified ? "true" : "false") << '\n';
  output << "  browsing_locked_until_tor_ready: "
         << (summary.browsing_locked_until_tor_ready ? "true" : "false") << '\n';
  output << "  external_browsing_allowed: "
         << (summary.external_browsing_allowed ? "true" : "false") << '\n';
  output << "  tor_binary_configured: "
         << (summary.tor_binary_configured ? "true" : "false") << '\n';
  output << "  tor_binary_path_label: " << summary.tor_binary_path_label << '\n';
  output << "  tor_binary_detected: " << (summary.tor_binary_detected ? "true" : "false") << '\n';
  output << "  tor_config_source: " << summary.tor_config_source << '\n';
  output << "  tor_socks_endpoint_configured: "
         << (summary.tor_socks_endpoint_configured ? "true" : "false") << '\n';
  output << "  tor_control_port_configured: "
         << (summary.tor_control_port_configured ? "true" : "false") << '\n';
  output << "  tor_detection_mode: " << summary.tor_detection_mode << '\n';
  output << "  tor_detection_launches_process: "
         << (summary.tor_detection_launches_process ? "true" : "false") << '\n';
  output << "  tor_detection_makes_network_calls: "
         << (summary.tor_detection_makes_network_calls ? "true" : "false") << '\n';
  output << "  tor_browsing_enabled: " << (summary.tor_browsing_enabled ? "true" : "false") << '\n';
  output << "  tor_bootstrap_check_mode: " << summary.tor_bootstrap_check_mode << '\n';
  output << "  tor_control_connection_attempted: "
         << (summary.tor_control_connection_attempted ? "true" : "false") << '\n';
  output << "  tor_control_auth_attempted: "
         << (summary.tor_control_auth_attempted ? "true" : "false") << '\n';
  output << "  tor_bootstrap_percent_label: " << summary.tor_bootstrap_percent_label << '\n';
  output << "  tor_bootstrap_status_label: " << summary.tor_bootstrap_status_label << '\n';
  output << "  tor_browsing_unlocked_by_bootstrap: "
         << (summary.tor_browsing_unlocked_by_bootstrap ? "true" : "false") << '\n';
  output << "  cef_proxy_mode: " << summary.cef_proxy_mode << '\n';
  output << "  cef_proxy_scheme: " << summary.cef_proxy_scheme << '\n';
  output << "  cef_proxy_host_label: " << summary.cef_proxy_host_label << '\n';
  output << "  cef_proxy_port_label: " << summary.cef_proxy_port_label << '\n';
  output << "  cef_proxy_dns_mode: " << summary.cef_proxy_dns_mode << '\n';
  output << "  cef_proxy_bypass_list_policy: " << summary.cef_proxy_bypass_list_policy
         << '\n';
  output << "  cef_proxy_applied_to_command_line: "
         << (summary.cef_proxy_applied_to_command_line ? "true" : "false") << '\n';
  output << "  cef_proxy_enforcement_enabled: "
         << (summary.cef_proxy_enforcement_enabled ? "true" : "false") << '\n';
  output << "  cef_proxy_requires_tor_bootstrap: "
         << (summary.cef_proxy_requires_tor_bootstrap ? "true" : "false") << '\n';
  output << "  cef_proxy_waits_for_tor_ready: "
         << (summary.cef_proxy_waits_for_tor_ready ? "true" : "false") << '\n';
  output << "  cef_external_browsing_unlocked: "
         << (summary.cef_external_browsing_unlocked ? "true" : "false") << '\n';
  output << "  cef_navigation_policy_hooks_present: "
         << (summary.cef_navigation_policy_hooks_present ? "true" : "false") << '\n';
  output << "  cef_navigation_default_action: " << summary.cef_navigation_default_action
         << '\n';
  output << "  cef_resource_load_policy: " << summary.cef_resource_load_policy << '\n';
  output << "  cef_popup_policy: " << summary.cef_popup_policy << '\n';
  output << "  cef_download_policy: " << summary.cef_download_policy << '\n';
  output << "  cef_external_protocol_policy: " << summary.cef_external_protocol_policy
         << '\n';
  output << "  cef_permission_prompt_policy: " << summary.cef_permission_prompt_policy
         << '\n';
  output << "  cef_local_file_policy: " << summary.cef_local_file_policy << '\n';
  output << "  cef_policy_enforcement_mode: " << summary.cef_policy_enforcement_mode
         << '\n';
  output << "  cef_policy_allows_external_browsing: "
         << (summary.cef_policy_allows_external_browsing ? "true" : "false") << '\n';
  output << "  cef_download_permission_policy_present: "
         << (summary.cef_download_permission_policy_present ? "true" : "false") << '\n';
  output << "  cef_download_permission_default: " << summary.cef_download_permission_default
         << '\n';
  output << "  cef_download_permission_enforcement_mode: "
         << summary.cef_download_permission_enforcement_mode << '\n';
  output << "  cef_download_handler_hook_wired: "
         << (summary.cef_download_handler_hook_wired ? "true" : "false") << '\n';
  output << "  cef_download_save_dialog_allowed: "
         << (summary.cef_download_save_dialog_allowed ? "true" : "false") << '\n';
  output << "  cef_download_auto_open_allowed: "
         << (summary.cef_download_auto_open_allowed ? "true" : "false") << '\n';
  output << "  cef_download_metadata_persistence_allowed: "
         << (summary.cef_download_metadata_persistence_allowed ? "true" : "false") << '\n';
  output << "  cef_download_allows_external_urls: "
         << (summary.cef_download_allows_external_urls ? "true" : "false") << '\n';
  output << "  cef_download_permission_allows_downloads: "
         << (summary.cef_download_permission_allows_downloads ? "true" : "false") << '\n';
  output << "  cef_popup_window_policy_present: "
         << (summary.cef_popup_window_policy_present ? "true" : "false") << '\n';
  output << "  cef_popup_window_permission_default: "
         << summary.cef_popup_window_permission_default << '\n';
  output << "  cef_popup_window_permission_enforcement_mode: "
         << summary.cef_popup_window_permission_enforcement_mode << '\n';
  output << "  cef_popup_handler_hook_wired: "
         << (summary.cef_popup_handler_hook_wired ? "true" : "false") << '\n';
  output << "  cef_popup_new_tab_allowed: "
         << (summary.cef_popup_new_tab_allowed ? "true" : "false") << '\n';
  output << "  cef_popup_target_blank_allowed: "
         << (summary.cef_popup_target_blank_allowed ? "true" : "false") << '\n';
  output << "  cef_popup_secondary_window_allowed: "
         << (summary.cef_popup_secondary_window_allowed ? "true" : "false") << '\n';
  output << "  cef_popup_system_browser_allowed: "
         << (summary.cef_popup_system_browser_allowed ? "true" : "false") << '\n';
  output << "  cef_popup_allows_external_urls: "
         << (summary.cef_popup_allows_external_urls ? "true" : "false") << '\n';
  output << "  cef_popup_permission_allows_popups: "
         << (summary.cef_popup_permission_allows_popups ? "true" : "false") << '\n';
  output << "  cef_javascript_dialog_policy_present: "
         << (summary.cef_javascript_dialog_policy_present ? "true" : "false") << '\n';
  output << "  cef_javascript_dialog_permission_default: "
         << summary.cef_javascript_dialog_permission_default << '\n';
  output << "  cef_javascript_dialog_permission_enforcement_mode: "
         << summary.cef_javascript_dialog_permission_enforcement_mode << '\n';
  output << "  cef_javascript_dialog_handler_hook_wired: "
         << (summary.cef_javascript_dialog_handler_hook_wired ? "true" : "false") << '\n';
  output << "  cef_javascript_dialog_alert_allowed: "
         << (summary.cef_javascript_dialog_alert_allowed ? "true" : "false") << '\n';
  output << "  cef_javascript_dialog_confirm_allowed: "
         << (summary.cef_javascript_dialog_confirm_allowed ? "true" : "false") << '\n';
  output << "  cef_javascript_dialog_prompt_allowed: "
         << (summary.cef_javascript_dialog_prompt_allowed ? "true" : "false") << '\n';
  output << "  cef_javascript_dialog_beforeunload_allowed: "
         << (summary.cef_javascript_dialog_beforeunload_allowed ? "true" : "false") << '\n';
  output << "  cef_javascript_dialog_native_ui_allowed: "
         << (summary.cef_javascript_dialog_native_ui_allowed ? "true" : "false") << '\n';
  output << "  cef_javascript_dialog_permission_allows_dialogs: "
         << (summary.cef_javascript_dialog_permission_allows_dialogs ? "true" : "false")
         << '\n';
  output << "  cef_context_menu_policy_present: "
         << (summary.cef_context_menu_policy_present ? "true" : "false") << '\n';
  output << "  cef_context_menu_permission_default: "
         << summary.cef_context_menu_permission_default << '\n';
  output << "  cef_context_menu_permission_enforcement_mode: "
         << summary.cef_context_menu_permission_enforcement_mode << '\n';
  output << "  cef_context_menu_handler_hook_wired: "
         << (summary.cef_context_menu_handler_hook_wired ? "true" : "false") << '\n';
  output << "  cef_context_menu_display_allowed: "
         << (summary.cef_context_menu_display_allowed ? "true" : "false") << '\n';
  output << "  cef_context_menu_navigation_commands_allowed: "
         << (summary.cef_context_menu_navigation_commands_allowed ? "true" : "false") << '\n';
  output << "  cef_context_menu_save_download_commands_allowed: "
         << (summary.cef_context_menu_save_download_commands_allowed ? "true" : "false")
         << '\n';
  output << "  cef_context_menu_copy_link_commands_allowed: "
         << (summary.cef_context_menu_copy_link_commands_allowed ? "true" : "false") << '\n';
  output << "  cef_context_menu_inspect_devtools_allowed: "
         << (summary.cef_context_menu_inspect_devtools_allowed ? "true" : "false") << '\n';
  output << "  cef_context_menu_print_view_source_allowed: "
         << (summary.cef_context_menu_print_view_source_allowed ? "true" : "false") << '\n';
  output << "  cef_context_menu_open_new_tab_window_allowed: "
         << (summary.cef_context_menu_open_new_tab_window_allowed ? "true" : "false") << '\n';
  output << "  cef_context_menu_system_browser_allowed: "
         << (summary.cef_context_menu_system_browser_allowed ? "true" : "false") << '\n';
  output << "  cef_context_menu_permission_allows_menus: "
         << (summary.cef_context_menu_permission_allows_menus ? "true" : "false") << '\n';
  output << "  cef_devtools_policy_present: "
         << (summary.cef_devtools_policy_present ? "true" : "false") << '\n';
  output << "  cef_devtools_permission_default: " << summary.cef_devtools_permission_default
         << '\n';
  output << "  cef_devtools_permission_enforcement_mode: "
         << summary.cef_devtools_permission_enforcement_mode << '\n';
  output << "  cef_devtools_handler_hook_wired: "
         << (summary.cef_devtools_handler_hook_wired ? "true" : "false") << '\n';
  output << "  cef_devtools_show_allowed: "
         << (summary.cef_devtools_show_allowed ? "true" : "false") << '\n';
  output << "  cef_devtools_inspect_element_allowed: "
         << (summary.cef_devtools_inspect_element_allowed ? "true" : "false") << '\n';
  output << "  cef_devtools_remote_debugging_allowed: "
         << (summary.cef_devtools_remote_debugging_allowed ? "true" : "false") << '\n';
  output << "  cef_devtools_debug_ui_allowed: "
         << (summary.cef_devtools_debug_ui_allowed ? "true" : "false") << '\n';
  output << "  cef_devtools_remote_debugging_port_exposed: "
         << (summary.cef_devtools_remote_debugging_port_exposed ? "true" : "false") << '\n';
  output << "  cef_devtools_permission_allows_devtools: "
         << (summary.cef_devtools_permission_allows_devtools ? "true" : "false") << '\n';
  output << "  cef_clipboard_policy_present: "
         << (summary.cef_clipboard_policy_present ? "true" : "false") << '\n';
  output << "  cef_clipboard_permission_default: " << summary.cef_clipboard_permission_default
         << '\n';
  output << "  cef_clipboard_permission_enforcement_mode: "
         << summary.cef_clipboard_permission_enforcement_mode << '\n';
  output << "  cef_clipboard_handler_hook_wired: "
         << (summary.cef_clipboard_handler_hook_wired ? "true" : "false") << '\n';
  output << "  cef_clipboard_read_allowed: "
         << (summary.cef_clipboard_read_allowed ? "true" : "false") << '\n';
  output << "  cef_clipboard_write_allowed: "
         << (summary.cef_clipboard_write_allowed ? "true" : "false") << '\n';
  output << "  cef_clipboard_copy_command_allowed: "
         << (summary.cef_clipboard_copy_command_allowed ? "true" : "false") << '\n';
  output << "  cef_clipboard_cut_command_allowed: "
         << (summary.cef_clipboard_cut_command_allowed ? "true" : "false") << '\n';
  output << "  cef_clipboard_paste_command_allowed: "
         << (summary.cef_clipboard_paste_command_allowed ? "true" : "false") << '\n';
  output << "  cef_clipboard_paste_and_match_style_command_allowed: "
         << (summary.cef_clipboard_paste_and_match_style_command_allowed ? "true" : "false")
         << '\n';
  output << "  cef_clipboard_native_permission_prompt_allowed: "
         << (summary.cef_clipboard_native_permission_prompt_allowed ? "true" : "false") << '\n';
  output << "  cef_clipboard_permission_allows_clipboard: "
         << (summary.cef_clipboard_permission_allows_clipboard ? "true" : "false") << '\n';
  output << "  cef_file_dialog_policy_present: "
         << (summary.cef_file_dialog_policy_present ? "true" : "false") << '\n';
  output << "  cef_file_dialog_permission_default: " << summary.cef_file_dialog_permission_default
         << '\n';
  output << "  cef_file_dialog_permission_enforcement_mode: "
         << summary.cef_file_dialog_permission_enforcement_mode << '\n';
  output << "  cef_file_dialog_handler_hook_wired: "
         << (summary.cef_file_dialog_handler_hook_wired ? "true" : "false") << '\n';
  output << "  cef_file_dialog_open_file_allowed: "
         << (summary.cef_file_dialog_open_file_allowed ? "true" : "false") << '\n';
  output << "  cef_file_dialog_open_multiple_files_allowed: "
         << (summary.cef_file_dialog_open_multiple_files_allowed ? "true" : "false") << '\n';
  output << "  cef_file_dialog_open_directory_allowed: "
         << (summary.cef_file_dialog_open_directory_allowed ? "true" : "false") << '\n';
  output << "  cef_file_dialog_save_file_allowed: "
         << (summary.cef_file_dialog_save_file_allowed ? "true" : "false") << '\n';
  output << "  cef_file_dialog_upload_file_allowed: "
         << (summary.cef_file_dialog_upload_file_allowed ? "true" : "false") << '\n';
  output << "  cef_file_dialog_native_chooser_allowed: "
         << (summary.cef_file_dialog_native_chooser_allowed ? "true" : "false") << '\n';
  output << "  cef_file_dialog_permission_allows_file_dialogs: "
         << (summary.cef_file_dialog_permission_allows_file_dialogs ? "true" : "false") << '\n';
  output << "  cef_permission_request_policy_present: "
         << (summary.cef_permission_request_policy_present ? "true" : "false") << '\n';
  output << "  cef_permission_request_default: " << summary.cef_permission_request_default
         << '\n';
  output << "  cef_permission_request_enforcement_mode: "
         << summary.cef_permission_request_enforcement_mode << '\n';
  output << "  cef_permission_request_handler_hook_wired: "
         << (summary.cef_permission_request_handler_hook_wired ? "true" : "false") << '\n';
  output << "  cef_permission_request_geolocation_allowed: "
         << (summary.cef_permission_request_geolocation_allowed ? "true" : "false") << '\n';
  output << "  cef_permission_request_notifications_allowed: "
         << (summary.cef_permission_request_notifications_allowed ? "true" : "false") << '\n';
  output << "  cef_permission_request_camera_allowed: "
         << (summary.cef_permission_request_camera_allowed ? "true" : "false") << '\n';
  output << "  cef_permission_request_microphone_allowed: "
         << (summary.cef_permission_request_microphone_allowed ? "true" : "false") << '\n';
  output << "  cef_permission_request_media_capture_allowed: "
         << (summary.cef_permission_request_media_capture_allowed ? "true" : "false") << '\n';
  output << "  cef_permission_request_midi_allowed: "
         << (summary.cef_permission_request_midi_allowed ? "true" : "false") << '\n';
  output << "  cef_permission_request_sensors_allowed: "
         << (summary.cef_permission_request_sensors_allowed ? "true" : "false") << '\n';
  output << "  cef_permission_request_pointer_lock_allowed: "
         << (summary.cef_permission_request_pointer_lock_allowed ? "true" : "false") << '\n';
  output << "  cef_permission_request_fullscreen_allowed: "
         << (summary.cef_permission_request_fullscreen_allowed ? "true" : "false") << '\n';
  output << "  cef_permission_request_background_sync_allowed: "
         << (summary.cef_permission_request_background_sync_allowed ? "true" : "false") << '\n';
  output << "  cef_permission_request_persistent_storage_allowed: "
         << (summary.cef_permission_request_persistent_storage_allowed ? "true" : "false") << '\n';
  output << "  cef_permission_request_idle_detection_allowed: "
         << (summary.cef_permission_request_idle_detection_allowed ? "true" : "false") << '\n';
  output << "  cef_permission_request_serial_allowed: "
         << (summary.cef_permission_request_serial_allowed ? "true" : "false") << '\n';
  output << "  cef_permission_request_hid_allowed: "
         << (summary.cef_permission_request_hid_allowed ? "true" : "false") << '\n';
  output << "  cef_permission_request_bluetooth_allowed: "
         << (summary.cef_permission_request_bluetooth_allowed ? "true" : "false") << '\n';
  output << "  cef_permission_request_native_prompt_allowed: "
         << (summary.cef_permission_request_native_prompt_allowed ? "true" : "false") << '\n';
  output << "  cef_permission_request_allows_permissions: "
         << (summary.cef_permission_request_allows_permissions ? "true" : "false") << '\n';
  output << "  cef_media_device_policy_present: "
         << (summary.cef_media_device_policy_present ? "true" : "false") << '\n';
  output << "  cef_media_device_permission_default: " << summary.cef_media_device_permission_default
         << '\n';
  output << "  cef_media_device_permission_enforcement_mode: "
         << summary.cef_media_device_permission_enforcement_mode << '\n';
  output << "  cef_media_device_handler_hook_wired: "
         << (summary.cef_media_device_handler_hook_wired ? "true" : "false") << '\n';
  output << "  cef_media_device_camera_allowed: "
         << (summary.cef_media_device_camera_allowed ? "true" : "false") << '\n';
  output << "  cef_media_device_microphone_allowed: "
         << (summary.cef_media_device_microphone_allowed ? "true" : "false") << '\n';
  output << "  cef_media_device_audio_capture_allowed: "
         << (summary.cef_media_device_audio_capture_allowed ? "true" : "false") << '\n';
  output << "  cef_media_device_video_capture_allowed: "
         << (summary.cef_media_device_video_capture_allowed ? "true" : "false") << '\n';
  output << "  cef_media_device_screen_capture_allowed: "
         << (summary.cef_media_device_screen_capture_allowed ? "true" : "false") << '\n';
  output << "  cef_media_device_display_capture_allowed: "
         << (summary.cef_media_device_display_capture_allowed ? "true" : "false") << '\n';
  output << "  cef_media_device_enumeration_allowed: "
         << (summary.cef_media_device_enumeration_allowed ? "true" : "false") << '\n';
  output << "  cef_media_device_get_user_media_allowed: "
         << (summary.cef_media_device_get_user_media_allowed ? "true" : "false") << '\n';
  output << "  cef_media_device_native_prompt_allowed: "
         << (summary.cef_media_device_native_prompt_allowed ? "true" : "false") << '\n';
  output << "  cef_media_device_macos_privacy_permissions_requested: "
         << (summary.cef_media_device_macos_privacy_permissions_requested ? "true" : "false")
         << '\n';
  output << "  cef_media_device_permission_allows_media_devices: "
         << (summary.cef_media_device_permission_allows_media_devices ? "true" : "false") << '\n';
  output << "  cef_printing_policy_present: "
         << (summary.cef_printing_policy_present ? "true" : "false") << '\n';
  output << "  cef_printing_permission_default: " << summary.cef_printing_permission_default
         << '\n';
  output << "  cef_printing_permission_enforcement_mode: "
         << summary.cef_printing_permission_enforcement_mode << '\n';
  output << "  cef_printing_handler_hook_wired: "
         << (summary.cef_printing_handler_hook_wired ? "true" : "false") << '\n';
  output << "  cef_printing_dialog_allowed: "
         << (summary.cef_printing_dialog_allowed ? "true" : "false") << '\n';
  output << "  cef_printing_silent_print_allowed: "
         << (summary.cef_printing_silent_print_allowed ? "true" : "false") << '\n';
  output << "  cef_printing_print_to_pdf_allowed: "
         << (summary.cef_printing_print_to_pdf_allowed ? "true" : "false") << '\n';
  output << "  cef_printing_system_printer_allowed: "
         << (summary.cef_printing_system_printer_allowed ? "true" : "false") << '\n';
  output << "  cef_printing_page_setup_allowed: "
         << (summary.cef_printing_page_setup_allowed ? "true" : "false") << '\n';
  output << "  cef_printing_print_preview_allowed: "
         << (summary.cef_printing_print_preview_allowed ? "true" : "false") << '\n';
  output << "  cef_printing_file_output_path_allowed: "
         << (summary.cef_printing_file_output_path_allowed ? "true" : "false") << '\n';
  output << "  cef_printing_pdf_output_path_allowed: "
         << (summary.cef_printing_pdf_output_path_allowed ? "true" : "false") << '\n';
  output << "  cef_printing_native_prompt_allowed: "
         << (summary.cef_printing_native_prompt_allowed ? "true" : "false") << '\n';
  output << "  cef_printing_local_file_output_allowed: "
         << (summary.cef_printing_local_file_output_allowed ? "true" : "false") << '\n';
  output << "  cef_printing_permission_allows_printing: "
         << (summary.cef_printing_permission_allows_printing ? "true" : "false") << '\n';
  output << "  cef_ssl_certificate_policy_present: "
         << (summary.cef_ssl_certificate_policy_present ? "true" : "false") << '\n';
  output << "  cef_ssl_certificate_permission_default: "
         << summary.cef_ssl_certificate_permission_default << '\n';
  output << "  cef_ssl_certificate_permission_enforcement_mode: "
         << summary.cef_ssl_certificate_permission_enforcement_mode << '\n';
  output << "  cef_ssl_certificate_handler_hook_wired: "
         << (summary.cef_ssl_certificate_handler_hook_wired ? "true" : "false") << '\n';
  output << "  cef_ssl_certificate_error_bypass_allowed: "
         << (summary.cef_ssl_certificate_error_bypass_allowed ? "true" : "false") << '\n';
  output << "  cef_ssl_certificate_exception_allowed: "
         << (summary.cef_ssl_certificate_exception_allowed ? "true" : "false") << '\n';
  output << "  cef_ssl_insecure_tls_fallback_allowed: "
         << (summary.cef_ssl_insecure_tls_fallback_allowed ? "true" : "false") << '\n';
  output << "  cef_ssl_mixed_content_bypass_allowed: "
         << (summary.cef_ssl_mixed_content_bypass_allowed ? "true" : "false") << '\n';
  output << "  cef_ssl_hsts_bypass_allowed: "
         << (summary.cef_ssl_hsts_bypass_allowed ? "true" : "false") << '\n';
  output << "  cef_ssl_client_certificate_prompt_allowed: "
         << (summary.cef_ssl_client_certificate_prompt_allowed ? "true" : "false") << '\n';
  output << "  cef_ssl_certificate_viewer_allowed: "
         << (summary.cef_ssl_certificate_viewer_allowed ? "true" : "false") << '\n';
  output << "  cef_ssl_certificate_export_allowed: "
         << (summary.cef_ssl_certificate_export_allowed ? "true" : "false") << '\n';
  output << "  cef_ssl_keychain_access_allowed: "
         << (summary.cef_ssl_keychain_access_allowed ? "true" : "false") << '\n';
  output << "  cef_ssl_trust_store_automation_allowed: "
         << (summary.cef_ssl_trust_store_automation_allowed ? "true" : "false") << '\n';
  output << "  cef_ssl_certificate_fetch_allowed: "
         << (summary.cef_ssl_certificate_fetch_allowed ? "true" : "false") << '\n';
  output << "  cef_ssl_native_prompt_allowed: "
         << (summary.cef_ssl_native_prompt_allowed ? "true" : "false") << '\n';
  output << "  cef_ssl_certificate_permission_allows_bypass: "
         << (summary.cef_ssl_certificate_permission_allows_bypass ? "true" : "false") << '\n';
  output << "  cef_request_resource_policy_present: "
         << (summary.cef_request_resource_policy_present ? "true" : "false") << '\n';
  output << "  cef_request_resource_permission_default: "
         << summary.cef_request_resource_permission_default << '\n';
  output << "  cef_request_resource_permission_enforcement_mode: "
         << summary.cef_request_resource_permission_enforcement_mode << '\n';
  output << "  cef_request_resource_handler_hook_wired: "
         << (summary.cef_request_resource_handler_hook_wired ? "true" : "false") << '\n';
  output << "  cef_request_resource_external_requests_allowed: "
         << (summary.cef_request_resource_external_requests_allowed ? "true" : "false") << '\n';
  output << "  cef_request_resource_direct_clearnet_allowed: "
         << (summary.cef_request_resource_direct_clearnet_allowed ? "true" : "false") << '\n';
  output << "  cef_request_resource_websocket_allowed: "
         << (summary.cef_request_resource_websocket_allowed ? "true" : "false") << '\n';
  output << "  cef_request_resource_webrtc_allowed: "
         << (summary.cef_request_resource_webrtc_allowed ? "true" : "false") << '\n';
  output << "  cef_request_resource_redirect_external_allowed: "
         << (summary.cef_request_resource_redirect_external_allowed ? "true" : "false") << '\n';
  output << "  cef_request_resource_third_party_allowed: "
         << (summary.cef_request_resource_third_party_allowed ? "true" : "false") << '\n';
  output << "  cef_request_resource_mixed_content_allowed: "
         << (summary.cef_request_resource_mixed_content_allowed ? "true" : "false") << '\n';
  output << "  cef_request_resource_non_local_scheme_allowed: "
         << (summary.cef_request_resource_non_local_scheme_allowed ? "true" : "false") << '\n';
  output << "  cef_request_resource_file_scheme_allowed: "
         << (summary.cef_request_resource_file_scheme_allowed ? "true" : "false") << '\n';
  output << "  cef_request_resource_data_scheme_allowed: "
         << (summary.cef_request_resource_data_scheme_allowed ? "true" : "false") << '\n';
  output << "  cef_request_resource_blob_scheme_allowed: "
         << (summary.cef_request_resource_blob_scheme_allowed ? "true" : "false") << '\n';
  output << "  cef_request_resource_about_scheme_allowed: "
         << (summary.cef_request_resource_about_scheme_allowed ? "true" : "false") << '\n';
  output << "  cef_request_resource_custom_scheme_allowed: "
         << (summary.cef_request_resource_custom_scheme_allowed ? "true" : "false") << '\n';
  output << "  cef_request_resource_subresource_allowed: "
         << (summary.cef_request_resource_subresource_allowed ? "true" : "false") << '\n';
  output << "  cef_request_resource_script_allowed: "
         << (summary.cef_request_resource_script_allowed ? "true" : "false") << '\n';
  output << "  cef_request_resource_xhr_fetch_allowed: "
         << (summary.cef_request_resource_xhr_fetch_allowed ? "true" : "false") << '\n';
  output << "  cef_request_resource_packaged_local_start_page_only: "
         << (summary.cef_request_resource_packaged_local_start_page_only ? "true" : "false")
         << '\n';
  output << "  cef_request_resource_local_file_read_allowed: "
         << (summary.cef_request_resource_local_file_read_allowed ? "true" : "false") << '\n';
  output << "  cef_request_resource_local_file_write_allowed: "
         << (summary.cef_request_resource_local_file_write_allowed ? "true" : "false") << '\n';
  output << "  cef_request_resource_fetch_performed: "
         << (summary.cef_request_resource_fetch_performed ? "true" : "false") << '\n';
  output << "  cef_request_resource_permission_allows_external_resources: "
         << (summary.cef_request_resource_permission_allows_external_resources ? "true" : "false")
         << '\n';
  output << "  cef_cookie_policy_present: "
         << (summary.cef_cookie_policy_present ? "true" : "false") << '\n';
  output << "  cef_cookie_permission_default: " << summary.cef_cookie_permission_default << '\n';
  output << "  cef_cookie_permission_enforcement_mode: "
         << summary.cef_cookie_permission_enforcement_mode << '\n';
  output << "  cef_cookie_handler_hook_wired: "
         << (summary.cef_cookie_handler_hook_wired ? "true" : "false") << '\n';
  output << "  cef_cookie_read_allowed: "
         << (summary.cef_cookie_read_allowed ? "true" : "false") << '\n';
  output << "  cef_cookie_write_allowed: "
         << (summary.cef_cookie_write_allowed ? "true" : "false") << '\n';
  output << "  cef_cookie_session_allowed: "
         << (summary.cef_cookie_session_allowed ? "true" : "false") << '\n';
  output << "  cef_cookie_persistent_allowed: "
         << (summary.cef_cookie_persistent_allowed ? "true" : "false") << '\n';
  output << "  cef_cookie_third_party_allowed: "
         << (summary.cef_cookie_third_party_allowed ? "true" : "false") << '\n';
  output << "  cef_cookie_cross_site_allowed: "
         << (summary.cef_cookie_cross_site_allowed ? "true" : "false") << '\n';
  output << "  cef_cookie_same_site_bypass_allowed: "
         << (summary.cef_cookie_same_site_bypass_allowed ? "true" : "false") << '\n';
  output << "  cef_cookie_secure_downgrade_allowed: "
         << (summary.cef_cookie_secure_downgrade_allowed ? "true" : "false") << '\n';
  output << "  cef_cookie_delete_allowed: "
         << (summary.cef_cookie_delete_allowed ? "true" : "false") << '\n';
  output << "  cef_cookie_clear_allowed: "
         << (summary.cef_cookie_clear_allowed ? "true" : "false") << '\n';
  output << "  cef_cookie_persistence_allowed: "
         << (summary.cef_cookie_persistence_allowed ? "true" : "false") << '\n';
  output << "  cef_cookie_manager_access_allowed: "
         << (summary.cef_cookie_manager_access_allowed ? "true" : "false") << '\n';
  output << "  cef_cookie_enumeration_allowed: "
         << (summary.cef_cookie_enumeration_allowed ? "true" : "false") << '\n';
  output << "  cef_cookie_import_allowed: "
         << (summary.cef_cookie_import_allowed ? "true" : "false") << '\n';
  output << "  cef_cookie_export_allowed: "
         << (summary.cef_cookie_export_allowed ? "true" : "false") << '\n';
  output << "  cef_cookie_local_file_read_allowed: "
         << (summary.cef_cookie_local_file_read_allowed ? "true" : "false") << '\n';
  output << "  cef_cookie_local_file_write_allowed: "
         << (summary.cef_cookie_local_file_write_allowed ? "true" : "false") << '\n';
  output << "  cef_cookie_permission_allows_cookies: "
         << (summary.cef_cookie_permission_allows_cookies ? "true" : "false") << '\n';
  output << "  cef_cache_storage_policy_present: "
         << (summary.cef_cache_storage_policy_present ? "true" : "false") << '\n';
  output << "  cef_cache_storage_permission_default: "
         << summary.cef_cache_storage_permission_default << '\n';
  output << "  cef_cache_storage_permission_enforcement_mode: "
         << summary.cef_cache_storage_permission_enforcement_mode << '\n';
  output << "  cef_cache_storage_handler_hook_wired: "
         << (summary.cef_cache_storage_handler_hook_wired ? "true" : "false") << '\n';
  output << "  cef_http_cache_allowed: "
         << (summary.cef_http_cache_allowed ? "true" : "false") << '\n';
  output << "  cef_disk_cache_allowed: "
         << (summary.cef_disk_cache_allowed ? "true" : "false") << '\n';
  output << "  cef_memory_cache_persistence_allowed: "
         << (summary.cef_memory_cache_persistence_allowed ? "true" : "false") << '\n';
  output << "  cef_local_storage_allowed: "
         << (summary.cef_local_storage_allowed ? "true" : "false") << '\n';
  output << "  cef_session_storage_allowed: "
         << (summary.cef_session_storage_allowed ? "true" : "false") << '\n';
  output << "  cef_indexed_db_allowed: "
         << (summary.cef_indexed_db_allowed ? "true" : "false") << '\n';
  output << "  cef_cache_storage_api_allowed: "
         << (summary.cef_cache_storage_api_allowed ? "true" : "false") << '\n';
  output << "  cef_web_sql_allowed: "
         << (summary.cef_web_sql_allowed ? "true" : "false") << '\n';
  output << "  cef_dom_storage_allowed: "
         << (summary.cef_dom_storage_allowed ? "true" : "false") << '\n';
  output << "  cef_quota_persistent_storage_allowed: "
         << (summary.cef_quota_persistent_storage_allowed ? "true" : "false") << '\n';
  output << "  cef_storage_bucket_allowed: "
         << (summary.cef_storage_bucket_allowed ? "true" : "false") << '\n';
  output << "  cef_filesystem_api_allowed: "
         << (summary.cef_filesystem_api_allowed ? "true" : "false") << '\n';
  output << "  cef_origin_storage_allowed: "
         << (summary.cef_origin_storage_allowed ? "true" : "false") << '\n';
  output << "  cef_third_party_storage_allowed: "
         << (summary.cef_third_party_storage_allowed ? "true" : "false") << '\n';
  output << "  cef_storage_enumeration_allowed: "
         << (summary.cef_storage_enumeration_allowed ? "true" : "false") << '\n';
  output << "  cef_storage_clear_allowed: "
         << (summary.cef_storage_clear_allowed ? "true" : "false") << '\n';
  output << "  cef_storage_persistence_allowed: "
         << (summary.cef_storage_persistence_allowed ? "true" : "false") << '\n';
  output << "  cef_storage_local_file_read_allowed: "
         << (summary.cef_storage_local_file_read_allowed ? "true" : "false") << '\n';
  output << "  cef_storage_local_file_write_allowed: "
         << (summary.cef_storage_local_file_write_allowed ? "true" : "false") << '\n';
  output << "  cef_cache_storage_permission_allows_storage: "
         << (summary.cef_cache_storage_permission_allows_storage ? "true" : "false") << '\n';
  output << "  cef_service_worker_policy_present: "
         << (summary.cef_service_worker_policy_present ? "true" : "false") << '\n';
  output << "  cef_service_worker_permission_default: "
         << summary.cef_service_worker_permission_default << '\n';
  output << "  cef_service_worker_permission_enforcement_mode: "
         << summary.cef_service_worker_permission_enforcement_mode << '\n';
  output << "  cef_service_worker_handler_hook_wired: "
         << (summary.cef_service_worker_handler_hook_wired ? "true" : "false") << '\n';
  output << "  cef_service_worker_registration_allowed: "
         << (summary.cef_service_worker_registration_allowed ? "true" : "false") << '\n';
  output << "  cef_service_worker_activation_allowed: "
         << (summary.cef_service_worker_activation_allowed ? "true" : "false") << '\n';
  output << "  cef_service_worker_update_allowed: "
         << (summary.cef_service_worker_update_allowed ? "true" : "false") << '\n';
  output << "  cef_service_worker_fetch_interception_allowed: "
         << (summary.cef_service_worker_fetch_interception_allowed ? "true" : "false") << '\n';
  output << "  cef_service_worker_script_load_allowed: "
         << (summary.cef_service_worker_script_load_allowed ? "true" : "false") << '\n';
  output << "  cef_service_worker_storage_allowed: "
         << (summary.cef_service_worker_storage_allowed ? "true" : "false") << '\n';
  output << "  cef_offline_cache_allowed: "
         << (summary.cef_offline_cache_allowed ? "true" : "false") << '\n';
  output << "  cef_background_sync_allowed: "
         << (summary.cef_background_sync_allowed ? "true" : "false") << '\n';
  output << "  cef_periodic_background_sync_allowed: "
         << (summary.cef_periodic_background_sync_allowed ? "true" : "false") << '\n';
  output << "  cef_push_notification_allowed: "
         << (summary.cef_push_notification_allowed ? "true" : "false") << '\n';
  output << "  cef_notification_display_allowed: "
         << (summary.cef_notification_display_allowed ? "true" : "false") << '\n';
  output << "  cef_third_party_service_worker_allowed: "
         << (summary.cef_third_party_service_worker_allowed ? "true" : "false") << '\n';
  output << "  cef_service_worker_enumeration_allowed: "
         << (summary.cef_service_worker_enumeration_allowed ? "true" : "false") << '\n';
  output << "  cef_service_worker_unregister_allowed: "
         << (summary.cef_service_worker_unregister_allowed ? "true" : "false") << '\n';
  output << "  cef_service_worker_clear_allowed: "
         << (summary.cef_service_worker_clear_allowed ? "true" : "false") << '\n';
  output << "  cef_service_worker_persistence_allowed: "
         << (summary.cef_service_worker_persistence_allowed ? "true" : "false") << '\n';
  output << "  cef_service_worker_local_file_read_allowed: "
         << (summary.cef_service_worker_local_file_read_allowed ? "true" : "false") << '\n';
  output << "  cef_service_worker_local_file_write_allowed: "
         << (summary.cef_service_worker_local_file_write_allowed ? "true" : "false") << '\n';
  output << "  cef_service_worker_permission_allows_service_workers: "
         << (summary.cef_service_worker_permission_allows_service_workers ? "true" : "false")
         << '\n';
  output << "  cef_extension_policy_present: "
         << (summary.cef_extension_policy_present ? "true" : "false") << '\n';
  output << "  cef_extension_permission_default: " << summary.cef_extension_permission_default
         << '\n';
  output << "  cef_extension_permission_enforcement_mode: "
         << summary.cef_extension_permission_enforcement_mode << '\n';
  output << "  cef_extension_handler_hook_wired: "
         << (summary.cef_extension_handler_hook_wired ? "true" : "false") << '\n';
  output << "  cef_extension_load_allowed: "
         << (summary.cef_extension_load_allowed ? "true" : "false") << '\n';
  output << "  cef_unpacked_extension_load_allowed: "
         << (summary.cef_unpacked_extension_load_allowed ? "true" : "false") << '\n';
  output << "  cef_packed_extension_load_allowed: "
         << (summary.cef_packed_extension_load_allowed ? "true" : "false") << '\n';
  output << "  cef_extension_install_allowed: "
         << (summary.cef_extension_install_allowed ? "true" : "false") << '\n';
  output << "  cef_extension_update_allowed: "
         << (summary.cef_extension_update_allowed ? "true" : "false") << '\n';
  output << "  cef_extension_permission_request_allowed: "
         << (summary.cef_extension_permission_request_allowed ? "true" : "false") << '\n';
  output << "  cef_extension_background_page_allowed: "
         << (summary.cef_extension_background_page_allowed ? "true" : "false") << '\n';
  output << "  cef_extension_background_worker_allowed: "
         << (summary.cef_extension_background_worker_allowed ? "true" : "false") << '\n';
  output << "  cef_extension_content_script_allowed: "
         << (summary.cef_extension_content_script_allowed ? "true" : "false") << '\n';
  output << "  cef_extension_storage_allowed: "
         << (summary.cef_extension_storage_allowed ? "true" : "false") << '\n';
  output << "  cef_extension_network_request_allowed: "
         << (summary.cef_extension_network_request_allowed ? "true" : "false") << '\n';
  output << "  cef_extension_native_messaging_allowed: "
         << (summary.cef_extension_native_messaging_allowed ? "true" : "false") << '\n';
  output << "  cef_extension_file_access_allowed: "
         << (summary.cef_extension_file_access_allowed ? "true" : "false") << '\n';
  output << "  cef_extension_devtools_panel_allowed: "
         << (summary.cef_extension_devtools_panel_allowed ? "true" : "false") << '\n';
  output << "  cef_extension_management_ui_allowed: "
         << (summary.cef_extension_management_ui_allowed ? "true" : "false") << '\n';
  output << "  cef_extension_enumeration_allowed: "
         << (summary.cef_extension_enumeration_allowed ? "true" : "false") << '\n';
  output << "  cef_extension_import_allowed: "
         << (summary.cef_extension_import_allowed ? "true" : "false") << '\n';
  output << "  cef_extension_export_allowed: "
         << (summary.cef_extension_export_allowed ? "true" : "false") << '\n';
  output << "  cef_extension_persistence_allowed: "
         << (summary.cef_extension_persistence_allowed ? "true" : "false") << '\n';
  output << "  cef_extension_local_file_read_allowed: "
         << (summary.cef_extension_local_file_read_allowed ? "true" : "false") << '\n';
  output << "  cef_extension_local_file_write_allowed: "
         << (summary.cef_extension_local_file_write_allowed ? "true" : "false") << '\n';
  output << "  cef_extension_permission_allows_extensions: "
         << (summary.cef_extension_permission_allows_extensions ? "true" : "false") << '\n';
  output << "  cef_tor_proxy_settings_present: "
         << (summary.cef_tor_proxy_settings_present ? "true" : "false") << '\n';
  output << "  cef_tor_proxy_settings_state: " << summary.cef_tor_proxy_settings_state << '\n';
  output << "  cef_tor_proxy_settings_mode: " << summary.cef_tor_proxy_settings_mode << '\n';
  output << "  cef_tor_proxy_settings_enforcement_mode: "
         << summary.cef_tor_proxy_settings_enforcement_mode << '\n';
  output << "  cef_tor_proxy_settings_planned: "
         << (summary.cef_tor_proxy_settings_planned ? "true" : "false") << '\n';
  output << "  cef_tor_proxy_live_apply_enabled: "
         << (summary.cef_tor_proxy_live_apply_enabled ? "true" : "false") << '\n';
  output << "  cef_tor_proxy_requires_tor_readiness: "
         << (summary.cef_tor_proxy_requires_tor_readiness ? "true" : "false") << '\n';
  output << "  cef_tor_proxy_no_clearnet_fallback: "
         << (summary.cef_tor_proxy_no_clearnet_fallback ? "true" : "false") << '\n';
  output << "  cef_tor_proxy_external_browsing_blocked_until_ready: "
         << (summary.cef_tor_proxy_external_browsing_blocked_until_ready ? "true" : "false")
         << '\n';
  output << "  cef_tor_proxy_bypass_list_empty: "
         << (summary.cef_tor_proxy_bypass_list_empty ? "true" : "false") << '\n';
  output << "  cef_tor_proxy_dns_leak_warning_present: "
         << (summary.cef_tor_proxy_dns_leak_warning_present ? "true" : "false") << '\n';
  output << "  cef_tor_proxy_socks_host: " << summary.cef_tor_proxy_socks_host << '\n';
  output << "  cef_tor_proxy_socks_port: " << summary.cef_tor_proxy_socks_port << '\n';
  output << "  cef_tor_proxy_scheme: " << summary.cef_tor_proxy_scheme << '\n';
  output << "  cef_tor_proxy_handler_hook_wired: "
         << (summary.cef_tor_proxy_handler_hook_wired ? "true" : "false") << '\n';
  output << "  cef_tor_readiness_gate_present: "
         << (summary.cef_tor_readiness_gate_present ? "true" : "false") << '\n';
  output << "  cef_tor_readiness_gate_enforcement_mode: "
         << summary.cef_tor_readiness_gate_enforcement_mode << '\n';
  output << "  tor_readiness_gate_enabled: "
         << (summary.tor_readiness_gate_enabled ? "true" : "false") << '\n';
  output << "  tor_readiness_required_for_cef_proxy: "
         << (summary.tor_readiness_required_for_cef_proxy ? "true" : "false") << '\n';
  output << "  tor_readiness_required_for_external_browsing: "
         << (summary.tor_readiness_required_for_external_browsing ? "true" : "false") << '\n';
  output << "  tor_readiness_current_state: " << summary.tor_readiness_current_state << '\n';
  output << "  cef_proxy_apply_blocked_until_tor_ready: "
         << (summary.cef_proxy_apply_blocked_until_tor_ready ? "true" : "false") << '\n';
  output << "  external_navigation_blocked_until_tor_ready: "
         << (summary.external_navigation_blocked_until_tor_ready ? "true" : "false") << '\n';
  output << "  direct_clearnet_fallback_allowed: "
         << (summary.direct_clearnet_fallback_allowed ? "true" : "false") << '\n';
  output << "  proxy_bypass_allowed: " << (summary.proxy_bypass_allowed ? "true" : "false") << '\n';
  output << "  network_validation_performed: "
         << (summary.network_validation_performed ? "true" : "false") << '\n';
  output << "  manual_validation_required: "
         << (summary.manual_validation_required ? "true" : "false") << '\n';
  output << "  cef_tor_readiness_gate_handler_hook_wired: "
         << (summary.cef_tor_readiness_gate_handler_hook_wired ? "true" : "false") << '\n';
  output << "  cef_proxy_apply_guard_present: "
         << (summary.cef_proxy_apply_guard_present ? "true" : "false") << '\n';
  output << "  cef_proxy_apply_guard_enabled: "
         << (summary.cef_proxy_apply_guard_enabled ? "true" : "false") << '\n';
  output << "  cef_proxy_apply_live_enabled_by_default: "
         << (summary.cef_proxy_apply_live_enabled_by_default ? "true" : "false") << '\n';
  output << "  cef_proxy_apply_current_state: " << summary.cef_proxy_apply_current_state << '\n';
  output << "  cef_proxy_apply_guard_blocked_until_tor_ready: "
         << (summary.cef_proxy_apply_guard_blocked_until_tor_ready ? "true" : "false") << '\n';
  output << "  cef_proxy_apply_performed: "
         << (summary.cef_proxy_apply_performed ? "true" : "false") << '\n';
  output << "  cef_proxy_apply_unlocks_external_browsing: "
         << (summary.cef_proxy_apply_unlocks_external_browsing ? "true" : "false") << '\n';
  output << "  cef_proxy_apply_guard_handler_hook_wired: "
         << (summary.cef_proxy_apply_guard_handler_hook_wired ? "true" : "false") << '\n';
  output << "  cef_proxy_apply_dry_run_report_present: "
         << (summary.cef_proxy_apply_dry_run_report_present ? "true" : "false") << '\n';
  output << "  cef_proxy_apply_dry_run_report_enabled: "
         << (summary.cef_proxy_apply_dry_run_report_enabled ? "true" : "false") << '\n';
  output << "  cef_proxy_apply_dry_run_only: "
         << (summary.cef_proxy_apply_dry_run_only ? "true" : "false") << '\n';
  output << "  cef_proxy_apply_planned: "
         << (summary.cef_proxy_apply_planned ? "true" : "false") << '\n';
  output << "  cef_proxy_apply_future_mode: " << summary.cef_proxy_apply_future_mode << '\n';
  output << "  cef_proxy_apply_future_socks_host: " << summary.cef_proxy_apply_future_socks_host
         << '\n';
  output << "  cef_proxy_apply_future_socks_port: " << summary.cef_proxy_apply_future_socks_port
         << '\n';
  output << "  cef_proxy_apply_future_scheme: " << summary.cef_proxy_apply_future_scheme << '\n';
  output << "  cef_proxy_apply_future_bypass_list_empty: "
         << (summary.cef_proxy_apply_future_bypass_list_empty ? "true" : "false") << '\n';
  output << "  cef_proxy_apply_dns_leak_warning_present: "
         << (summary.cef_proxy_apply_dns_leak_warning_present ? "true" : "false") << '\n';
  output << "  cef_proxy_apply_dry_run_intended_proxy_server_flag: "
         << summary.cef_proxy_apply_dry_run_intended_proxy_server_flag << '\n';
  output << "  cef_proxy_apply_dry_run_intended_host_resolver_rules: "
         << summary.cef_proxy_apply_dry_run_intended_host_resolver_rules << '\n';
  output << "  cef_proxy_apply_dry_run_report_handler_hook_wired: "
         << (summary.cef_proxy_apply_dry_run_report_handler_hook_wired ? "true" : "false") << '\n';
  output << "  cef_proxy_apply_opt_in_manual_path_present: "
         << (summary.cef_proxy_apply_opt_in_manual_path_present ? "true" : "false") << '\n';
  output << "  cef_proxy_apply_opt_in_manual_path_enabled: "
         << (summary.cef_proxy_apply_opt_in_manual_path_enabled ? "true" : "false") << '\n';
  output << "  cef_proxy_apply_opt_in_manual_path_enabled_by_default: "
         << (summary.cef_proxy_apply_opt_in_manual_path_enabled_by_default ? "true" : "false")
         << '\n';
  output << "  cef_proxy_apply_opt_in_required: "
         << (summary.cef_proxy_apply_opt_in_required ? "true" : "false") << '\n';
  output << "  cef_proxy_apply_requires_dry_run_report: "
         << (summary.cef_proxy_apply_requires_dry_run_report ? "true" : "false") << '\n';
  output << "  cef_proxy_apply_live_mutation_api_called: "
         << (summary.cef_proxy_apply_live_mutation_api_called ? "true" : "false") << '\n';
  output << "  cef_proxy_apply_opt_in_manual_path_handler_hook_wired: "
         << (summary.cef_proxy_apply_opt_in_manual_path_handler_hook_wired ? "true" : "false")
         << '\n';
  output << "  cef_tor_opt_in_launch_present: "
         << (summary.cef_tor_opt_in_launch_present ? "true" : "false") << '\n';
  output << "  cef_tor_opt_in_launch_enforcement_mode: "
         << summary.cef_tor_opt_in_launch_enforcement_mode << '\n';
  output << "  tor_local_launch_scaffold_enabled: "
         << (summary.tor_local_launch_scaffold_enabled ? "true" : "false") << '\n';
  output << "  tor_local_launch_enabled_by_default: "
         << (summary.tor_local_launch_enabled_by_default ? "true" : "false") << '\n';
  output << "  tor_local_launch_requires_explicit_opt_in: "
         << (summary.tor_local_launch_requires_explicit_opt_in ? "true" : "false") << '\n';
  output << "  tor_local_launch_manual_validation_only: "
         << (summary.tor_local_launch_manual_validation_only ? "true" : "false") << '\n';
  output << "  tor_local_launch_state: " << summary.tor_local_launch_state << '\n';
  output << "  tor_binary_bundled: " << (summary.tor_binary_bundled ? "true" : "false") << '\n';
  output << "  tor_binary_path_configured: "
         << (summary.tor_binary_path_configured ? "true" : "false") << '\n';
  output << "  tor_spawn_attempted: " << (summary.tor_spawn_attempted ? "true" : "false") << '\n';
  output << "  tor_process_supervision_live: "
         << (summary.tor_process_supervision_live ? "true" : "false") << '\n';
  output << "  tor_control_port_used: " << (summary.tor_control_port_used ? "true" : "false")
         << '\n';
  output << "  tor_socks_port_label: " << summary.tor_socks_port_label << '\n';
  output << "  tor_control_port_label: " << summary.tor_control_port_label << '\n';
  output << "  tor_launch_network_validation_performed: "
         << (summary.tor_launch_network_validation_performed ? "true" : "false") << '\n';
  output << "  tor_launch_unlocks_external_browsing: "
         << (summary.tor_launch_unlocks_external_browsing ? "true" : "false") << '\n';
  output << "  cef_proxy_apply_after_launch: "
         << (summary.cef_proxy_apply_after_launch ? "true" : "false") << '\n';
  output << "  cef_tor_opt_in_launch_handler_hook_wired: "
         << (summary.cef_tor_opt_in_launch_handler_hook_wired ? "true" : "false") << '\n';
  output << "  cef_tor_opt_in_launch_command_present: "
         << (summary.cef_tor_opt_in_launch_command_present ? "true" : "false") << '\n';
  output << "  cef_tor_opt_in_launch_command_enforcement_mode: "
         << summary.cef_tor_opt_in_launch_command_enforcement_mode << '\n';
  output << "  tor_opt_in_launch_command_scaffold_enabled: "
         << (summary.tor_opt_in_launch_command_scaffold_enabled ? "true" : "false") << '\n';
  output << "  tor_opt_in_launch_command_enabled_by_default: "
         << (summary.tor_opt_in_launch_command_enabled_by_default ? "true" : "false") << '\n';
  output << "  tor_opt_in_launch_command_state: " << summary.tor_opt_in_launch_command_state
         << '\n';
  output << "  tor_opt_in_launch_spawn_attempted: "
         << (summary.tor_opt_in_launch_spawn_attempted ? "true" : "false") << '\n';
  output << "  tor_opt_in_launch_unlocks_external_browsing: "
         << (summary.tor_opt_in_launch_unlocks_external_browsing ? "true" : "false") << '\n';
  output << "  tor_opt_in_launch_applies_cef_proxy: "
         << (summary.tor_opt_in_launch_applies_cef_proxy ? "true" : "false") << '\n';
  output << "  cef_tor_opt_in_launch_command_handler_hook_wired: "
         << (summary.cef_tor_opt_in_launch_command_handler_hook_wired ? "true" : "false") << '\n';
  output << "  storage_mode: " << summary.storage_mode << '\n';
  output << "  storage_profile_path_label: " << summary.storage_profile_path_label << '\n';
  output << "  storage_cache_path_label: " << summary.storage_cache_path_label << '\n';
  output << "  persist_session_cookies: "
         << (summary.persist_session_cookies ? "true" : "false") << '\n';
  output << "  download_metadata_persistence: "
         << (summary.download_metadata_persistence ? "true" : "false") << '\n';
  output << "  storage_secure_deletion_claimed: "
         << (summary.storage_secure_deletion_claimed ? "true" : "false") << '\n';
  output << "  ephemeral_profile_enabled: "
         << (summary.ephemeral_profile_enabled ? "true" : "false") << '\n';
  output << "  persistent_browser_storage: "
         << (summary.persistent_browser_storage_disabled ? "disabled_deferred"
                                                         : "not_disabled")
         << '\n';
  output << "  keychain_integration_used_by_ltor: "
         << (summary.keychain_integration_used_by_ltor ? "true" : "false") << '\n';
  output << "  chromium_safe_storage_note: deny_if_prompted_private_alpha_testing\n";
  output << "  fingerprint_mode: " << summary.fingerprint_mode << " (webrtc: "
         << summary.fingerprint_webrtc_policy << ")\n";
  output << "  fingerprint_complete_protection_claimed: "
         << (summary.fingerprint_complete_protection_claimed ? "true" : "false") << '\n';
  output << "  fingerprint_runtime_enforcement_active: "
         << (summary.fingerprint_runtime_enforcement_active ? "true" : "false") << '\n';
  output << "  Privacy note: experimental prototype — does not guarantee anonymity.\n";
  output << "  Future runtime enforcement: see docs/cef-enforcement-plan.md\n";
}

void CefBrowserRuntime::print_scaffold_report(std::ostream& output) const {
  output << "L.T.O.R local-only CEF runtime demo\n";
  output << "Experimental prototype — does not guarantee anonymity.\n";
  output << "This is not a fully functional browser. Runtime privacy enforcement is not complete.\n";
  output << "Phase: " << cef_browser_runtime_phase_label(phase_) << '\n';
  print_config_summary(output);
}

}  // namespace ltor_cef
