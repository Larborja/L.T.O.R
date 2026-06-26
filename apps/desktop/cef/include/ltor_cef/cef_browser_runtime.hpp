#pragma once

#include <iosfwd>
#include <string>

namespace ltor_cef {

/// Lifecycle phase for the local-only CEF browser runtime scaffold.
enum class CefBrowserRuntimePhase {
  Uninitialized,
  CefInitPlaceholder,
  WindowCreatePlaceholder,
  TorGatePlaceholder,
  ActionGatePlaceholder,
  StartPagePlaceholder,
  ReadyForFutureNavigation,
  ShutdownPlaceholder,
  Failed,
};

const char* cef_browser_runtime_phase_label(CefBrowserRuntimePhase phase);

/// Result of the action-gate placeholder before navigation (not wired to CEF callbacks yet).
struct NavigationGatePlaceholderResult {
  bool allowed;
  bool deferred;
  bool blocked;
  std::string reason_code;
  std::string user_safe_message;
  bool placeholder_only;
  bool tor_readiness_required;
};

/// Configuration for the local-only CEF runtime scaffold.
struct CefBrowserRuntimeConfig {
  std::string cef_root;
  std::string resources_path;
  std::string subprocess_path;
  std::string app_name;
  std::string app_version;
  std::string start_page_url;
  std::string configured_start_page;
  std::string resolved_start_page_target;
  std::string start_page_source;
  std::string start_page_load_mode;
  std::string start_page_gate_decision;
  std::string start_page_gate_reason;
  std::string ui_entry_point;
  bool tor_can_browse;
  bool tor_required;
  bool session_wipe_in_progress;
  std::string socks_host;
  int socks_port;
  std::string tor_readiness_state;
};

/// Snapshot for startup reporting (local demo / developer diagnostics).
struct CefRuntimeConfigSummary {
  bool local_cef_root_detected;
  bool runtime_target_enabled;
  bool cef_headers_compiled;
  bool sdk_layout_valid;
  const char* sdk_layout_kind;
  bool first_window_attempt_available;
  bool first_window_attempt_requested;
  bool cef_initialize_called;
  bool browser_window_created;
  bool cef_message_loop_entered;
  bool close_requested;
  bool cef_shutdown_called;
  bool shutdown_clean;
  bool action_gate_before_start_page;
  bool libcef_linked;
  const char* browser_window_launch;
  const char* configured_start_page;
  const char* resolved_start_page_target;
  const char* start_page_source;
  const char* start_page_load_mode;
  const char* start_page_gate_decision;
  const char* runtime_privacy_enforcement;
  std::string proxy_mode;
  std::string proxy_reason_code;
  std::string proxy_socks_endpoint;
  bool proxy_clearnet_fallback_allowed;
  std::string tor_supervision_state;
  std::string tor_supervision_enabled;
  bool tor_launch_in_normal_validation;
  bool tor_binary_bundled;
  bool tor_bootstrap_verified;
  bool browsing_locked_until_tor_ready;
  bool external_browsing_allowed;
  bool tor_binary_configured;
  std::string tor_binary_path_label;
  bool tor_binary_detected;
  std::string tor_config_source;
  bool tor_socks_endpoint_configured;
  bool tor_control_port_configured;
  std::string tor_detection_mode;
  bool tor_detection_launches_process;
  bool tor_detection_makes_network_calls;
  bool tor_browsing_enabled;
  std::string tor_bootstrap_check_mode;
  bool tor_control_connection_attempted;
  bool tor_control_auth_attempted;
  std::string tor_bootstrap_percent_label;
  std::string tor_bootstrap_status_label;
  bool tor_browsing_unlocked_by_bootstrap;
  std::string cef_proxy_mode;
  std::string cef_proxy_scheme;
  std::string cef_proxy_host_label;
  std::string cef_proxy_port_label;
  std::string cef_proxy_dns_mode;
  std::string cef_proxy_bypass_list_policy;
  bool cef_proxy_applied_to_command_line;
  bool cef_proxy_enforcement_enabled;
  bool cef_proxy_requires_tor_bootstrap;
  bool cef_proxy_waits_for_tor_ready;
  bool cef_external_browsing_unlocked;
  bool cef_navigation_policy_hooks_present;
  std::string cef_navigation_default_action;
  std::string cef_resource_load_policy;
  std::string cef_popup_policy;
  std::string cef_download_policy;
  std::string cef_external_protocol_policy;
  std::string cef_permission_prompt_policy;
  std::string cef_local_file_policy;
  std::string cef_policy_enforcement_mode;
  bool cef_policy_allows_external_browsing;
  bool cef_download_permission_policy_present;
  std::string cef_download_permission_default;
  std::string cef_download_permission_enforcement_mode;
  bool cef_download_handler_hook_wired;
  bool cef_download_save_dialog_allowed;
  bool cef_download_auto_open_allowed;
  bool cef_download_metadata_persistence_allowed;
  bool cef_download_allows_external_urls;
  bool cef_download_permission_allows_downloads;
  bool cef_popup_window_policy_present;
  std::string cef_popup_window_permission_default;
  std::string cef_popup_window_permission_enforcement_mode;
  bool cef_popup_handler_hook_wired;
  bool cef_popup_new_tab_allowed;
  bool cef_popup_target_blank_allowed;
  bool cef_popup_secondary_window_allowed;
  bool cef_popup_system_browser_allowed;
  bool cef_popup_allows_external_urls;
  bool cef_popup_permission_allows_popups;
  bool cef_javascript_dialog_policy_present;
  std::string cef_javascript_dialog_permission_default;
  std::string cef_javascript_dialog_permission_enforcement_mode;
  bool cef_javascript_dialog_handler_hook_wired;
  bool cef_javascript_dialog_alert_allowed;
  bool cef_javascript_dialog_confirm_allowed;
  bool cef_javascript_dialog_prompt_allowed;
  bool cef_javascript_dialog_beforeunload_allowed;
  bool cef_javascript_dialog_native_ui_allowed;
  bool cef_javascript_dialog_permission_allows_dialogs;
  bool cef_context_menu_policy_present;
  std::string cef_context_menu_permission_default;
  std::string cef_context_menu_permission_enforcement_mode;
  bool cef_context_menu_handler_hook_wired;
  bool cef_context_menu_display_allowed;
  bool cef_context_menu_navigation_commands_allowed;
  bool cef_context_menu_save_download_commands_allowed;
  bool cef_context_menu_copy_link_commands_allowed;
  bool cef_context_menu_inspect_devtools_allowed;
  bool cef_context_menu_print_view_source_allowed;
  bool cef_context_menu_open_new_tab_window_allowed;
  bool cef_context_menu_system_browser_allowed;
  bool cef_context_menu_permission_allows_menus;
  bool cef_devtools_policy_present;
  std::string cef_devtools_permission_default;
  std::string cef_devtools_permission_enforcement_mode;
  bool cef_devtools_handler_hook_wired;
  bool cef_devtools_show_allowed;
  bool cef_devtools_inspect_element_allowed;
  bool cef_devtools_remote_debugging_allowed;
  bool cef_devtools_debug_ui_allowed;
  bool cef_devtools_remote_debugging_port_exposed;
  bool cef_devtools_permission_allows_devtools;
  bool cef_clipboard_policy_present;
  std::string cef_clipboard_permission_default;
  std::string cef_clipboard_permission_enforcement_mode;
  bool cef_clipboard_handler_hook_wired;
  bool cef_clipboard_read_allowed;
  bool cef_clipboard_write_allowed;
  bool cef_clipboard_copy_command_allowed;
  bool cef_clipboard_cut_command_allowed;
  bool cef_clipboard_paste_command_allowed;
  bool cef_clipboard_paste_and_match_style_command_allowed;
  bool cef_clipboard_native_permission_prompt_allowed;
  bool cef_clipboard_permission_allows_clipboard;
  bool cef_file_dialog_policy_present;
  std::string cef_file_dialog_permission_default;
  std::string cef_file_dialog_permission_enforcement_mode;
  bool cef_file_dialog_handler_hook_wired;
  bool cef_file_dialog_open_file_allowed;
  bool cef_file_dialog_open_multiple_files_allowed;
  bool cef_file_dialog_open_directory_allowed;
  bool cef_file_dialog_save_file_allowed;
  bool cef_file_dialog_upload_file_allowed;
  bool cef_file_dialog_native_chooser_allowed;
  bool cef_file_dialog_permission_allows_file_dialogs;
  bool cef_permission_request_policy_present;
  std::string cef_permission_request_default;
  std::string cef_permission_request_enforcement_mode;
  bool cef_permission_request_handler_hook_wired;
  bool cef_permission_request_geolocation_allowed;
  bool cef_permission_request_notifications_allowed;
  bool cef_permission_request_camera_allowed;
  bool cef_permission_request_microphone_allowed;
  bool cef_permission_request_media_capture_allowed;
  bool cef_permission_request_midi_allowed;
  bool cef_permission_request_sensors_allowed;
  bool cef_permission_request_pointer_lock_allowed;
  bool cef_permission_request_fullscreen_allowed;
  bool cef_permission_request_background_sync_allowed;
  bool cef_permission_request_persistent_storage_allowed;
  bool cef_permission_request_idle_detection_allowed;
  bool cef_permission_request_serial_allowed;
  bool cef_permission_request_hid_allowed;
  bool cef_permission_request_bluetooth_allowed;
  bool cef_permission_request_native_prompt_allowed;
  bool cef_permission_request_allows_permissions;
  bool cef_media_device_policy_present;
  std::string cef_media_device_permission_default;
  std::string cef_media_device_permission_enforcement_mode;
  bool cef_media_device_handler_hook_wired;
  bool cef_media_device_camera_allowed;
  bool cef_media_device_microphone_allowed;
  bool cef_media_device_audio_capture_allowed;
  bool cef_media_device_video_capture_allowed;
  bool cef_media_device_screen_capture_allowed;
  bool cef_media_device_display_capture_allowed;
  bool cef_media_device_enumeration_allowed;
  bool cef_media_device_get_user_media_allowed;
  bool cef_media_device_native_prompt_allowed;
  bool cef_media_device_macos_privacy_permissions_requested;
  bool cef_media_device_permission_allows_media_devices;
  bool cef_printing_policy_present;
  std::string cef_printing_permission_default;
  std::string cef_printing_permission_enforcement_mode;
  bool cef_printing_handler_hook_wired;
  bool cef_printing_dialog_allowed;
  bool cef_printing_silent_print_allowed;
  bool cef_printing_print_to_pdf_allowed;
  bool cef_printing_system_printer_allowed;
  bool cef_printing_page_setup_allowed;
  bool cef_printing_print_preview_allowed;
  bool cef_printing_file_output_path_allowed;
  bool cef_printing_pdf_output_path_allowed;
  bool cef_printing_native_prompt_allowed;
  bool cef_printing_local_file_output_allowed;
  bool cef_printing_permission_allows_printing;
  bool cef_ssl_certificate_policy_present;
  std::string cef_ssl_certificate_permission_default;
  std::string cef_ssl_certificate_permission_enforcement_mode;
  bool cef_ssl_certificate_handler_hook_wired;
  bool cef_ssl_certificate_error_bypass_allowed;
  bool cef_ssl_certificate_exception_allowed;
  bool cef_ssl_insecure_tls_fallback_allowed;
  bool cef_ssl_mixed_content_bypass_allowed;
  bool cef_ssl_hsts_bypass_allowed;
  bool cef_ssl_client_certificate_prompt_allowed;
  bool cef_ssl_certificate_viewer_allowed;
  bool cef_ssl_certificate_export_allowed;
  bool cef_ssl_keychain_access_allowed;
  bool cef_ssl_trust_store_automation_allowed;
  bool cef_ssl_certificate_fetch_allowed;
  bool cef_ssl_native_prompt_allowed;
  bool cef_ssl_certificate_permission_allows_bypass;
  bool cef_request_resource_policy_present;
  std::string cef_request_resource_permission_default;
  std::string cef_request_resource_permission_enforcement_mode;
  bool cef_request_resource_handler_hook_wired;
  bool cef_request_resource_external_requests_allowed;
  bool cef_request_resource_direct_clearnet_allowed;
  bool cef_request_resource_websocket_allowed;
  bool cef_request_resource_webrtc_allowed;
  bool cef_request_resource_redirect_external_allowed;
  bool cef_request_resource_third_party_allowed;
  bool cef_request_resource_mixed_content_allowed;
  bool cef_request_resource_non_local_scheme_allowed;
  bool cef_request_resource_file_scheme_allowed;
  bool cef_request_resource_data_scheme_allowed;
  bool cef_request_resource_blob_scheme_allowed;
  bool cef_request_resource_about_scheme_allowed;
  bool cef_request_resource_custom_scheme_allowed;
  bool cef_request_resource_subresource_allowed;
  bool cef_request_resource_script_allowed;
  bool cef_request_resource_xhr_fetch_allowed;
  bool cef_request_resource_packaged_local_start_page_only;
  bool cef_request_resource_local_file_read_allowed;
  bool cef_request_resource_local_file_write_allowed;
  bool cef_request_resource_fetch_performed;
  bool cef_request_resource_permission_allows_external_resources;
  bool cef_cookie_policy_present;
  std::string cef_cookie_permission_default;
  std::string cef_cookie_permission_enforcement_mode;
  bool cef_cookie_handler_hook_wired;
  bool cef_cookie_read_allowed;
  bool cef_cookie_write_allowed;
  bool cef_cookie_session_allowed;
  bool cef_cookie_persistent_allowed;
  bool cef_cookie_third_party_allowed;
  bool cef_cookie_cross_site_allowed;
  bool cef_cookie_same_site_bypass_allowed;
  bool cef_cookie_secure_downgrade_allowed;
  bool cef_cookie_delete_allowed;
  bool cef_cookie_clear_allowed;
  bool cef_cookie_persistence_allowed;
  bool cef_cookie_manager_access_allowed;
  bool cef_cookie_enumeration_allowed;
  bool cef_cookie_import_allowed;
  bool cef_cookie_export_allowed;
  bool cef_cookie_local_file_read_allowed;
  bool cef_cookie_local_file_write_allowed;
  bool cef_cookie_permission_allows_cookies;
  bool cef_cache_storage_policy_present;
  std::string cef_cache_storage_permission_default;
  std::string cef_cache_storage_permission_enforcement_mode;
  bool cef_cache_storage_handler_hook_wired;
  bool cef_http_cache_allowed;
  bool cef_disk_cache_allowed;
  bool cef_memory_cache_persistence_allowed;
  bool cef_local_storage_allowed;
  bool cef_session_storage_allowed;
  bool cef_indexed_db_allowed;
  bool cef_cache_storage_api_allowed;
  bool cef_web_sql_allowed;
  bool cef_dom_storage_allowed;
  bool cef_quota_persistent_storage_allowed;
  bool cef_storage_bucket_allowed;
  bool cef_filesystem_api_allowed;
  bool cef_origin_storage_allowed;
  bool cef_third_party_storage_allowed;
  bool cef_storage_enumeration_allowed;
  bool cef_storage_clear_allowed;
  bool cef_storage_persistence_allowed;
  bool cef_storage_local_file_read_allowed;
  bool cef_storage_local_file_write_allowed;
  bool cef_cache_storage_permission_allows_storage;
  bool cef_service_worker_policy_present;
  std::string cef_service_worker_permission_default;
  std::string cef_service_worker_permission_enforcement_mode;
  bool cef_service_worker_handler_hook_wired;
  bool cef_service_worker_registration_allowed;
  bool cef_service_worker_activation_allowed;
  bool cef_service_worker_update_allowed;
  bool cef_service_worker_fetch_interception_allowed;
  bool cef_service_worker_script_load_allowed;
  bool cef_service_worker_storage_allowed;
  bool cef_offline_cache_allowed;
  bool cef_background_sync_allowed;
  bool cef_periodic_background_sync_allowed;
  bool cef_push_notification_allowed;
  bool cef_notification_display_allowed;
  bool cef_third_party_service_worker_allowed;
  bool cef_service_worker_enumeration_allowed;
  bool cef_service_worker_unregister_allowed;
  bool cef_service_worker_clear_allowed;
  bool cef_service_worker_persistence_allowed;
  bool cef_service_worker_local_file_read_allowed;
  bool cef_service_worker_local_file_write_allowed;
  bool cef_service_worker_permission_allows_service_workers;
  bool cef_extension_policy_present;
  std::string cef_extension_permission_default;
  std::string cef_extension_permission_enforcement_mode;
  bool cef_extension_handler_hook_wired;
  bool cef_extension_load_allowed;
  bool cef_unpacked_extension_load_allowed;
  bool cef_packed_extension_load_allowed;
  bool cef_extension_install_allowed;
  bool cef_extension_update_allowed;
  bool cef_extension_permission_request_allowed;
  bool cef_extension_background_page_allowed;
  bool cef_extension_background_worker_allowed;
  bool cef_extension_content_script_allowed;
  bool cef_extension_storage_allowed;
  bool cef_extension_network_request_allowed;
  bool cef_extension_native_messaging_allowed;
  bool cef_extension_file_access_allowed;
  bool cef_extension_devtools_panel_allowed;
  bool cef_extension_management_ui_allowed;
  bool cef_extension_enumeration_allowed;
  bool cef_extension_import_allowed;
  bool cef_extension_export_allowed;
  bool cef_extension_persistence_allowed;
  bool cef_extension_local_file_read_allowed;
  bool cef_extension_local_file_write_allowed;
  bool cef_extension_permission_allows_extensions;
  std::string storage_mode;
  std::string storage_profile_path_label;
  std::string storage_cache_path_label;
  bool persist_session_cookies;
  bool download_metadata_persistence;
  bool storage_secure_deletion_claimed;
  bool ephemeral_profile_enabled;
  bool persistent_browser_storage_disabled;
  bool keychain_integration_used_by_ltor;
  std::string fingerprint_mode;
  std::string fingerprint_webrtc_policy;
  bool fingerprint_complete_protection_claimed;
  bool fingerprint_runtime_enforcement_active;
  NavigationGatePlaceholderResult start_page_gate;
};

/// Local-only CEF browser runtime scaffold (future browser window — not fully functional).
class CefBrowserRuntime {
 public:
  explicit CefBrowserRuntime(CefBrowserRuntimeConfig config);

  /// Run scaffold lifecycle placeholders. Does not start a fully functional browser.
  int run(int argc = 0, char** argv = nullptr);

  bool initialize_cef_placeholder();
  bool create_browser_window_placeholder();
  bool tor_gate_allows_loading() const;
  NavigationGatePlaceholderResult evaluate_action_gate_before_navigation(
      const std::string& url) const;
  bool connect_hook_interface_placeholder();
  bool load_start_page_placeholder();
  void shutdown_placeholder();

  CefBrowserRuntimePhase phase() const;
  bool local_cef_scaffold_enabled() const;
  bool cef_headers_compiled() const;
  const CefBrowserRuntimeConfig& config() const;

  CefRuntimeConfigSummary build_config_summary() const;
  void print_config_summary(std::ostream& output) const;
  void print_scaffold_report(std::ostream& output) const;

 private:
  CefBrowserRuntimeConfig config_;
  CefBrowserRuntimePhase phase_;
  bool cef_initialized_placeholder_;
  bool window_created_placeholder_;
  bool hook_interface_connected_placeholder_;
  bool shutdown_complete_;
  std::string browser_window_launch_status_;
  std::string start_page_load_mode_status_;
  bool first_window_attempt_requested_;
  bool cef_initialize_called_;
  bool browser_window_created_;
  bool cef_message_loop_entered_;
  bool close_requested_;
  bool cef_shutdown_called_;
  bool shutdown_clean_;
};

CefBrowserRuntimeConfig default_runtime_config();

void resolve_runtime_paths(CefBrowserRuntimeConfig& config);

/// Returns true when the local CEF runtime scaffold was compiled in (CMake option).
bool local_cef_runtime_scaffold_compiled();

}  // namespace ltor_cef
