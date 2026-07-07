use crate::{LtorError, LtorResult};

pub const DEFAULT_TOR_SOCKS_HOST: &str = "127.0.0.1";
pub const DEFAULT_TOR_SOCKS_PORT: u16 = 9050;
pub const DEFAULT_TOR_REQUIRED: bool = true;
pub const DEFAULT_CLEARNET_FALLBACK_ALLOWED: bool = false;
pub const DEFAULT_BROWSING_LOCKED_UNTIL_TOR_READY: bool = true;
pub const DEFAULT_TOR_SUPERVISION_MODE: &str = "scaffold_only";
pub const DEFAULT_TOR_LAUNCH_IN_NORMAL_VALIDATION: bool = false;
pub const DEFAULT_TOR_BINARY_BUNDLED: bool = false;
pub const DEFAULT_TOR_BOOTSTRAP_VERIFIED: bool = false;
pub const DEFAULT_TOR_BOOTSTRAP_CHECK_MODE: &str = "scaffold_only";
pub const DEFAULT_TOR_CONTROL_CONNECTION_ATTEMPTED: bool = false;
pub const DEFAULT_TOR_CONTROL_AUTH_ATTEMPTED: bool = false;
pub const DEFAULT_TOR_BROWSING_UNLOCKED_BY_BOOTSTRAP: bool = false;
pub const DEFAULT_CEF_PROXY_MODE: &str = "tor_socks_planned";
pub const DEFAULT_CEF_PROXY_SCHEME: &str = "socks5";
pub const DEFAULT_CEF_PROXY_DNS_MODE: &str = "socks5_remote_dns_required";
pub const DEFAULT_CEF_PROXY_BYPASS_LIST_POLICY: &str = "no_bypass_planned";
pub const DEFAULT_CEF_PROXY_APPLIED_TO_COMMAND_LINE: bool = false;
pub const DEFAULT_CEF_PROXY_ENFORCEMENT_ENABLED: bool = false;
pub const DEFAULT_CEF_PROXY_REQUIRES_TOR_BOOTSTRAP: bool = true;
pub const DEFAULT_CEF_PROXY_WAITS_FOR_TOR_READY: bool = true;
pub const DEFAULT_CEF_EXTERNAL_BROWSING_UNLOCKED: bool = false;
pub const DEFAULT_CEF_NAVIGATION_POLICY_HOOKS_PRESENT: bool = true;
pub const DEFAULT_CEF_NAVIGATION_DEFAULT_ACTION: &str = "block_external_until_tor_ready";
pub const DEFAULT_CEF_RESOURCE_LOAD_POLICY: &str = "block_external_until_tor_ready";
pub const DEFAULT_CEF_POPUP_POLICY: &str = "block";
pub const DEFAULT_CEF_DOWNLOAD_POLICY: &str = "block";
pub const DEFAULT_CEF_EXTERNAL_PROTOCOL_POLICY: &str = "block";
pub const DEFAULT_CEF_PERMISSION_PROMPT_POLICY: &str = "deny";
pub const DEFAULT_CEF_LOCAL_FILE_POLICY: &str = "allow_packaged_start_page_only";
pub const DEFAULT_CEF_POLICY_ENFORCEMENT_MODE: &str = "locked_scaffold";
pub const DEFAULT_CEF_POLICY_ALLOWS_EXTERNAL_BROWSING: bool = false;
pub const DEFAULT_CEF_DOWNLOAD_PERMISSION_POLICY_PRESENT: bool = true;
pub const DEFAULT_CEF_DOWNLOAD_PERMISSION_DEFAULT: &str = "deny";
pub const DEFAULT_CEF_DOWNLOAD_PERMISSION_ENFORCEMENT_MODE: &str = "locked_scaffold";
pub const DEFAULT_CEF_DOWNLOAD_HANDLER_HOOK_WIRED: bool = false;
pub const DEFAULT_CEF_DOWNLOAD_SAVE_DIALOG_ALLOWED: bool = false;
pub const DEFAULT_CEF_DOWNLOAD_AUTO_OPEN_ALLOWED: bool = false;
pub const DEFAULT_CEF_DOWNLOAD_METADATA_PERSISTENCE_ALLOWED: bool = false;
pub const DEFAULT_CEF_DOWNLOAD_ALLOWS_EXTERNAL_URLS: bool = false;
pub const DEFAULT_CEF_DOWNLOAD_PERMISSION_ALLOWS_DOWNLOADS: bool = false;
pub const DEFAULT_CEF_POPUP_WINDOW_POLICY_PRESENT: bool = true;
pub const DEFAULT_CEF_POPUP_WINDOW_PERMISSION_DEFAULT: &str = "deny";
pub const DEFAULT_CEF_POPUP_WINDOW_PERMISSION_ENFORCEMENT_MODE: &str = "locked_scaffold";
pub const DEFAULT_CEF_POPUP_HANDLER_HOOK_WIRED: bool = false;
pub const DEFAULT_CEF_POPUP_NEW_TAB_ALLOWED: bool = false;
pub const DEFAULT_CEF_POPUP_TARGET_BLANK_ALLOWED: bool = false;
pub const DEFAULT_CEF_POPUP_SECONDARY_WINDOW_ALLOWED: bool = false;
pub const DEFAULT_CEF_POPUP_SYSTEM_BROWSER_ALLOWED: bool = false;
pub const DEFAULT_CEF_POPUP_ALLOWS_EXTERNAL_URLS: bool = false;
pub const DEFAULT_CEF_POPUP_PERMISSION_ALLOWS_POPUPS: bool = false;
pub const DEFAULT_CEF_JAVASCRIPT_DIALOG_POLICY_PRESENT: bool = true;
pub const DEFAULT_CEF_JAVASCRIPT_DIALOG_PERMISSION_DEFAULT: &str = "auto_dismiss";
pub const DEFAULT_CEF_JAVASCRIPT_DIALOG_PERMISSION_ENFORCEMENT_MODE: &str = "locked_scaffold";
pub const DEFAULT_CEF_JAVASCRIPT_DIALOG_HANDLER_HOOK_WIRED: bool = false;
pub const DEFAULT_CEF_JAVASCRIPT_DIALOG_ALERT_ALLOWED: bool = false;
pub const DEFAULT_CEF_JAVASCRIPT_DIALOG_CONFIRM_ALLOWED: bool = false;
pub const DEFAULT_CEF_JAVASCRIPT_DIALOG_PROMPT_ALLOWED: bool = false;
pub const DEFAULT_CEF_JAVASCRIPT_DIALOG_BEFOREUNLOAD_ALLOWED: bool = false;
pub const DEFAULT_CEF_JAVASCRIPT_DIALOG_NATIVE_UI_ALLOWED: bool = false;
pub const DEFAULT_CEF_JAVASCRIPT_DIALOG_PERMISSION_ALLOWS_DIALOGS: bool = false;
pub const DEFAULT_CEF_CONTEXT_MENU_POLICY_PRESENT: bool = true;
pub const DEFAULT_CEF_CONTEXT_MENU_PERMISSION_DEFAULT: &str = "suppress";
pub const DEFAULT_CEF_CONTEXT_MENU_PERMISSION_ENFORCEMENT_MODE: &str = "locked_scaffold";
pub const DEFAULT_CEF_CONTEXT_MENU_HANDLER_HOOK_WIRED: bool = false;
pub const DEFAULT_CEF_CONTEXT_MENU_DISPLAY_ALLOWED: bool = false;
pub const DEFAULT_CEF_CONTEXT_MENU_NAVIGATION_COMMANDS_ALLOWED: bool = false;
pub const DEFAULT_CEF_CONTEXT_MENU_SAVE_DOWNLOAD_COMMANDS_ALLOWED: bool = false;
pub const DEFAULT_CEF_CONTEXT_MENU_COPY_LINK_COMMANDS_ALLOWED: bool = false;
pub const DEFAULT_CEF_CONTEXT_MENU_INSPECT_DEVTOOLS_ALLOWED: bool = false;
pub const DEFAULT_CEF_CONTEXT_MENU_PRINT_VIEW_SOURCE_ALLOWED: bool = false;
pub const DEFAULT_CEF_CONTEXT_MENU_OPEN_NEW_TAB_WINDOW_ALLOWED: bool = false;
pub const DEFAULT_CEF_CONTEXT_MENU_SYSTEM_BROWSER_ALLOWED: bool = false;
pub const DEFAULT_CEF_CONTEXT_MENU_PERMISSION_ALLOWS_MENUS: bool = false;
pub const DEFAULT_CEF_DEVTOOLS_POLICY_PRESENT: bool = true;
pub const DEFAULT_CEF_DEVTOOLS_PERMISSION_DEFAULT: &str = "deny";
pub const DEFAULT_CEF_DEVTOOLS_PERMISSION_ENFORCEMENT_MODE: &str = "locked_scaffold";
pub const DEFAULT_CEF_DEVTOOLS_HANDLER_HOOK_WIRED: bool = false;
pub const DEFAULT_CEF_DEVTOOLS_SHOW_ALLOWED: bool = false;
pub const DEFAULT_CEF_DEVTOOLS_INSPECT_ELEMENT_ALLOWED: bool = false;
pub const DEFAULT_CEF_DEVTOOLS_REMOTE_DEBUGGING_ALLOWED: bool = false;
pub const DEFAULT_CEF_DEVTOOLS_DEBUG_UI_ALLOWED: bool = false;
pub const DEFAULT_CEF_DEVTOOLS_REMOTE_DEBUGGING_PORT_EXPOSED: bool = false;
pub const DEFAULT_CEF_DEVTOOLS_PERMISSION_ALLOWS_DEVTOOLS: bool = false;
pub const DEFAULT_CEF_CLIPBOARD_POLICY_PRESENT: bool = true;
pub const DEFAULT_CEF_CLIPBOARD_PERMISSION_DEFAULT: &str = "deny";
pub const DEFAULT_CEF_CLIPBOARD_PERMISSION_ENFORCEMENT_MODE: &str = "locked_scaffold";
pub const DEFAULT_CEF_CLIPBOARD_HANDLER_HOOK_WIRED: bool = false;
pub const DEFAULT_CEF_CLIPBOARD_READ_ALLOWED: bool = false;
pub const DEFAULT_CEF_CLIPBOARD_WRITE_ALLOWED: bool = false;
pub const DEFAULT_CEF_CLIPBOARD_COPY_COMMAND_ALLOWED: bool = false;
pub const DEFAULT_CEF_CLIPBOARD_CUT_COMMAND_ALLOWED: bool = false;
pub const DEFAULT_CEF_CLIPBOARD_PASTE_COMMAND_ALLOWED: bool = false;
pub const DEFAULT_CEF_CLIPBOARD_PASTE_AND_MATCH_STYLE_COMMAND_ALLOWED: bool = false;
pub const DEFAULT_CEF_CLIPBOARD_NATIVE_PERMISSION_PROMPT_ALLOWED: bool = false;
pub const DEFAULT_CEF_CLIPBOARD_PERMISSION_ALLOWS_CLIPBOARD: bool = false;
pub const DEFAULT_CEF_FILE_DIALOG_POLICY_PRESENT: bool = true;
pub const DEFAULT_CEF_FILE_DIALOG_PERMISSION_DEFAULT: &str = "deny";
pub const DEFAULT_CEF_FILE_DIALOG_PERMISSION_ENFORCEMENT_MODE: &str = "locked_scaffold";
pub const DEFAULT_CEF_FILE_DIALOG_HANDLER_HOOK_WIRED: bool = false;
pub const DEFAULT_CEF_FILE_DIALOG_OPEN_FILE_ALLOWED: bool = false;
pub const DEFAULT_CEF_FILE_DIALOG_OPEN_MULTIPLE_FILES_ALLOWED: bool = false;
pub const DEFAULT_CEF_FILE_DIALOG_OPEN_DIRECTORY_ALLOWED: bool = false;
pub const DEFAULT_CEF_FILE_DIALOG_SAVE_FILE_ALLOWED: bool = false;
pub const DEFAULT_CEF_FILE_DIALOG_UPLOAD_FILE_ALLOWED: bool = false;
pub const DEFAULT_CEF_FILE_DIALOG_NATIVE_CHOOSER_ALLOWED: bool = false;
pub const DEFAULT_CEF_FILE_DIALOG_PERMISSION_ALLOWS_FILE_DIALOGS: bool = false;
pub const DEFAULT_CEF_PERMISSION_REQUEST_POLICY_PRESENT: bool = true;
pub const DEFAULT_CEF_PERMISSION_REQUEST_DEFAULT: &str = "deny";
pub const DEFAULT_CEF_PERMISSION_REQUEST_ENFORCEMENT_MODE: &str = "locked_scaffold";
pub const DEFAULT_CEF_PERMISSION_REQUEST_HANDLER_HOOK_WIRED: bool = false;
pub const DEFAULT_CEF_PERMISSION_REQUEST_GEOLOCATION_ALLOWED: bool = false;
pub const DEFAULT_CEF_PERMISSION_REQUEST_NOTIFICATIONS_ALLOWED: bool = false;
pub const DEFAULT_CEF_PERMISSION_REQUEST_CAMERA_ALLOWED: bool = false;
pub const DEFAULT_CEF_PERMISSION_REQUEST_MICROPHONE_ALLOWED: bool = false;
pub const DEFAULT_CEF_PERMISSION_REQUEST_MEDIA_CAPTURE_ALLOWED: bool = false;
pub const DEFAULT_CEF_PERMISSION_REQUEST_MIDI_ALLOWED: bool = false;
pub const DEFAULT_CEF_PERMISSION_REQUEST_SENSORS_ALLOWED: bool = false;
pub const DEFAULT_CEF_PERMISSION_REQUEST_POINTER_LOCK_ALLOWED: bool = false;
pub const DEFAULT_CEF_PERMISSION_REQUEST_FULLSCREEN_ALLOWED: bool = false;
pub const DEFAULT_CEF_PERMISSION_REQUEST_BACKGROUND_SYNC_ALLOWED: bool = false;
pub const DEFAULT_CEF_PERMISSION_REQUEST_PERSISTENT_STORAGE_ALLOWED: bool = false;
pub const DEFAULT_CEF_PERMISSION_REQUEST_IDLE_DETECTION_ALLOWED: bool = false;
pub const DEFAULT_CEF_PERMISSION_REQUEST_SERIAL_ALLOWED: bool = false;
pub const DEFAULT_CEF_PERMISSION_REQUEST_HID_ALLOWED: bool = false;
pub const DEFAULT_CEF_PERMISSION_REQUEST_BLUETOOTH_ALLOWED: bool = false;
pub const DEFAULT_CEF_PERMISSION_REQUEST_NATIVE_PROMPT_ALLOWED: bool = false;
pub const DEFAULT_CEF_PERMISSION_REQUEST_ALLOWS_PERMISSIONS: bool = false;
pub const DEFAULT_CEF_MEDIA_DEVICE_POLICY_PRESENT: bool = true;
pub const DEFAULT_CEF_MEDIA_DEVICE_PERMISSION_DEFAULT: &str = "deny";
pub const DEFAULT_CEF_MEDIA_DEVICE_PERMISSION_ENFORCEMENT_MODE: &str = "locked_scaffold";
pub const DEFAULT_CEF_MEDIA_DEVICE_HANDLER_HOOK_WIRED: bool = false;
pub const DEFAULT_CEF_MEDIA_DEVICE_CAMERA_ALLOWED: bool = false;
pub const DEFAULT_CEF_MEDIA_DEVICE_MICROPHONE_ALLOWED: bool = false;
pub const DEFAULT_CEF_MEDIA_DEVICE_AUDIO_CAPTURE_ALLOWED: bool = false;
pub const DEFAULT_CEF_MEDIA_DEVICE_VIDEO_CAPTURE_ALLOWED: bool = false;
pub const DEFAULT_CEF_MEDIA_DEVICE_SCREEN_CAPTURE_ALLOWED: bool = false;
pub const DEFAULT_CEF_MEDIA_DEVICE_DISPLAY_CAPTURE_ALLOWED: bool = false;
pub const DEFAULT_CEF_MEDIA_DEVICE_ENUMERATION_ALLOWED: bool = false;
pub const DEFAULT_CEF_MEDIA_DEVICE_GET_USER_MEDIA_ALLOWED: bool = false;
pub const DEFAULT_CEF_MEDIA_DEVICE_NATIVE_PROMPT_ALLOWED: bool = false;
pub const DEFAULT_CEF_MEDIA_DEVICE_MACOS_PRIVACY_PERMISSIONS_REQUESTED: bool = false;
pub const DEFAULT_CEF_MEDIA_DEVICE_PERMISSION_ALLOWS_MEDIA_DEVICES: bool = false;
pub const DEFAULT_CEF_PRINTING_POLICY_PRESENT: bool = true;
pub const DEFAULT_CEF_PRINTING_PERMISSION_DEFAULT: &str = "deny";
pub const DEFAULT_CEF_PRINTING_PERMISSION_ENFORCEMENT_MODE: &str = "locked_scaffold";
pub const DEFAULT_CEF_PRINTING_HANDLER_HOOK_WIRED: bool = false;
pub const DEFAULT_CEF_PRINTING_DIALOG_ALLOWED: bool = false;
pub const DEFAULT_CEF_PRINTING_SILENT_PRINT_ALLOWED: bool = false;
pub const DEFAULT_CEF_PRINTING_PRINT_TO_PDF_ALLOWED: bool = false;
pub const DEFAULT_CEF_PRINTING_SYSTEM_PRINTER_ALLOWED: bool = false;
pub const DEFAULT_CEF_PRINTING_PAGE_SETUP_ALLOWED: bool = false;
pub const DEFAULT_CEF_PRINTING_PRINT_PREVIEW_ALLOWED: bool = false;
pub const DEFAULT_CEF_PRINTING_FILE_OUTPUT_PATH_ALLOWED: bool = false;
pub const DEFAULT_CEF_PRINTING_PDF_OUTPUT_PATH_ALLOWED: bool = false;
pub const DEFAULT_CEF_PRINTING_NATIVE_PROMPT_ALLOWED: bool = false;
pub const DEFAULT_CEF_PRINTING_LOCAL_FILE_OUTPUT_ALLOWED: bool = false;
pub const DEFAULT_CEF_PRINTING_PERMISSION_ALLOWS_PRINTING: bool = false;
pub const DEFAULT_CEF_SSL_CERTIFICATE_POLICY_PRESENT: bool = true;
pub const DEFAULT_CEF_SSL_CERTIFICATE_PERMISSION_DEFAULT: &str = "fail_closed";
pub const DEFAULT_CEF_SSL_CERTIFICATE_PERMISSION_ENFORCEMENT_MODE: &str = "locked_scaffold";
pub const DEFAULT_CEF_SSL_CERTIFICATE_HANDLER_HOOK_WIRED: bool = false;
pub const DEFAULT_CEF_SSL_CERTIFICATE_ERROR_BYPASS_ALLOWED: bool = false;
pub const DEFAULT_CEF_SSL_CERTIFICATE_EXCEPTION_ALLOWED: bool = false;
pub const DEFAULT_CEF_SSL_INSECURE_TLS_FALLBACK_ALLOWED: bool = false;
pub const DEFAULT_CEF_SSL_MIXED_CONTENT_BYPASS_ALLOWED: bool = false;
pub const DEFAULT_CEF_SSL_HSTS_BYPASS_ALLOWED: bool = false;
pub const DEFAULT_CEF_SSL_CLIENT_CERTIFICATE_PROMPT_ALLOWED: bool = false;
pub const DEFAULT_CEF_SSL_CERTIFICATE_VIEWER_ALLOWED: bool = false;
pub const DEFAULT_CEF_SSL_CERTIFICATE_EXPORT_ALLOWED: bool = false;
pub const DEFAULT_CEF_SSL_KEYCHAIN_ACCESS_ALLOWED: bool = false;
pub const DEFAULT_CEF_SSL_TRUST_STORE_AUTOMATION_ALLOWED: bool = false;
pub const DEFAULT_CEF_SSL_CERTIFICATE_FETCH_ALLOWED: bool = false;
pub const DEFAULT_CEF_SSL_NATIVE_PROMPT_ALLOWED: bool = false;
pub const DEFAULT_CEF_SSL_CERTIFICATE_PERMISSION_ALLOWS_BYPASS: bool = false;
pub const DEFAULT_CEF_REQUEST_RESOURCE_POLICY_PRESENT: bool = true;
pub const DEFAULT_CEF_REQUEST_RESOURCE_PERMISSION_DEFAULT: &str = "deny";
pub const DEFAULT_CEF_REQUEST_RESOURCE_PERMISSION_ENFORCEMENT_MODE: &str = "locked_scaffold";
pub const DEFAULT_CEF_REQUEST_RESOURCE_HANDLER_HOOK_WIRED: bool = false;
pub const DEFAULT_CEF_REQUEST_RESOURCE_EXTERNAL_REQUESTS_ALLOWED: bool = false;
pub const DEFAULT_CEF_REQUEST_RESOURCE_DIRECT_CLEARNET_ALLOWED: bool = false;
pub const DEFAULT_CEF_REQUEST_RESOURCE_WEBSOCKET_ALLOWED: bool = false;
pub const DEFAULT_CEF_REQUEST_RESOURCE_WEBRTC_ALLOWED: bool = false;
pub const DEFAULT_CEF_REQUEST_RESOURCE_REDIRECT_EXTERNAL_ALLOWED: bool = false;
pub const DEFAULT_CEF_REQUEST_RESOURCE_THIRD_PARTY_ALLOWED: bool = false;
pub const DEFAULT_CEF_REQUEST_RESOURCE_MIXED_CONTENT_ALLOWED: bool = false;
pub const DEFAULT_CEF_REQUEST_RESOURCE_NON_LOCAL_SCHEME_ALLOWED: bool = false;
pub const DEFAULT_CEF_REQUEST_RESOURCE_FILE_SCHEME_ALLOWED: bool = false;
pub const DEFAULT_CEF_REQUEST_RESOURCE_DATA_SCHEME_ALLOWED: bool = false;
pub const DEFAULT_CEF_REQUEST_RESOURCE_BLOB_SCHEME_ALLOWED: bool = false;
pub const DEFAULT_CEF_REQUEST_RESOURCE_ABOUT_SCHEME_ALLOWED: bool = false;
pub const DEFAULT_CEF_REQUEST_RESOURCE_CUSTOM_SCHEME_ALLOWED: bool = false;
pub const DEFAULT_CEF_REQUEST_RESOURCE_SUBRESOURCE_ALLOWED: bool = false;
pub const DEFAULT_CEF_REQUEST_RESOURCE_SCRIPT_ALLOWED: bool = false;
pub const DEFAULT_CEF_REQUEST_RESOURCE_XHR_FETCH_ALLOWED: bool = false;
pub const DEFAULT_CEF_REQUEST_RESOURCE_PACKAGED_LOCAL_START_PAGE_ONLY: bool = true;
pub const DEFAULT_CEF_REQUEST_RESOURCE_LOCAL_FILE_READ_ALLOWED: bool = false;
pub const DEFAULT_CEF_REQUEST_RESOURCE_LOCAL_FILE_WRITE_ALLOWED: bool = false;
pub const DEFAULT_CEF_REQUEST_RESOURCE_FETCH_PERFORMED: bool = false;
pub const DEFAULT_CEF_REQUEST_RESOURCE_PERMISSION_ALLOWS_EXTERNAL_RESOURCES: bool = false;
pub const DEFAULT_CEF_COOKIE_POLICY_PRESENT: bool = true;
pub const DEFAULT_CEF_COOKIE_PERMISSION_DEFAULT: &str = "deny";
pub const DEFAULT_CEF_COOKIE_PERMISSION_ENFORCEMENT_MODE: &str = "locked_scaffold";
pub const DEFAULT_CEF_COOKIE_HANDLER_HOOK_WIRED: bool = false;
pub const DEFAULT_CEF_COOKIE_READ_ALLOWED: bool = false;
pub const DEFAULT_CEF_COOKIE_WRITE_ALLOWED: bool = false;
pub const DEFAULT_CEF_COOKIE_SESSION_ALLOWED: bool = false;
pub const DEFAULT_CEF_COOKIE_PERSISTENT_ALLOWED: bool = false;
pub const DEFAULT_CEF_COOKIE_THIRD_PARTY_ALLOWED: bool = false;
pub const DEFAULT_CEF_COOKIE_CROSS_SITE_ALLOWED: bool = false;
pub const DEFAULT_CEF_COOKIE_SAME_SITE_BYPASS_ALLOWED: bool = false;
pub const DEFAULT_CEF_COOKIE_SECURE_DOWNGRADE_ALLOWED: bool = false;
pub const DEFAULT_CEF_COOKIE_DELETE_ALLOWED: bool = false;
pub const DEFAULT_CEF_COOKIE_CLEAR_ALLOWED: bool = false;
pub const DEFAULT_CEF_COOKIE_PERSISTENCE_ALLOWED: bool = false;
pub const DEFAULT_CEF_COOKIE_MANAGER_ACCESS_ALLOWED: bool = false;
pub const DEFAULT_CEF_COOKIE_ENUMERATION_ALLOWED: bool = false;
pub const DEFAULT_CEF_COOKIE_IMPORT_ALLOWED: bool = false;
pub const DEFAULT_CEF_COOKIE_EXPORT_ALLOWED: bool = false;
pub const DEFAULT_CEF_COOKIE_LOCAL_FILE_READ_ALLOWED: bool = false;
pub const DEFAULT_CEF_COOKIE_LOCAL_FILE_WRITE_ALLOWED: bool = false;
pub const DEFAULT_CEF_COOKIE_PERMISSION_ALLOWS_COOKIES: bool = false;
pub const DEFAULT_CEF_CACHE_STORAGE_POLICY_PRESENT: bool = true;
pub const DEFAULT_CEF_CACHE_STORAGE_PERMISSION_DEFAULT: &str = "deny";
pub const DEFAULT_CEF_CACHE_STORAGE_PERMISSION_ENFORCEMENT_MODE: &str = "locked_scaffold";
pub const DEFAULT_CEF_CACHE_STORAGE_HANDLER_HOOK_WIRED: bool = false;
pub const DEFAULT_CEF_HTTP_CACHE_ALLOWED: bool = false;
pub const DEFAULT_CEF_DISK_CACHE_ALLOWED: bool = false;
pub const DEFAULT_CEF_MEMORY_CACHE_PERSISTENCE_ALLOWED: bool = false;
pub const DEFAULT_CEF_LOCAL_STORAGE_ALLOWED: bool = false;
pub const DEFAULT_CEF_SESSION_STORAGE_ALLOWED: bool = false;
pub const DEFAULT_CEF_INDEXED_DB_ALLOWED: bool = false;
pub const DEFAULT_CEF_CACHE_STORAGE_API_ALLOWED: bool = false;
pub const DEFAULT_CEF_WEB_SQL_ALLOWED: bool = false;
pub const DEFAULT_CEF_DOM_STORAGE_ALLOWED: bool = false;
pub const DEFAULT_CEF_QUOTA_PERSISTENT_STORAGE_ALLOWED: bool = false;
pub const DEFAULT_CEF_STORAGE_BUCKET_ALLOWED: bool = false;
pub const DEFAULT_CEF_FILESYSTEM_API_ALLOWED: bool = false;
pub const DEFAULT_CEF_ORIGIN_STORAGE_ALLOWED: bool = false;
pub const DEFAULT_CEF_THIRD_PARTY_STORAGE_ALLOWED: bool = false;
pub const DEFAULT_CEF_STORAGE_ENUMERATION_ALLOWED: bool = false;
pub const DEFAULT_CEF_STORAGE_CLEAR_ALLOWED: bool = false;
pub const DEFAULT_CEF_STORAGE_PERSISTENCE_ALLOWED: bool = false;
pub const DEFAULT_CEF_STORAGE_LOCAL_FILE_READ_ALLOWED: bool = false;
pub const DEFAULT_CEF_STORAGE_LOCAL_FILE_WRITE_ALLOWED: bool = false;
pub const DEFAULT_CEF_CACHE_STORAGE_PERMISSION_ALLOWS_STORAGE: bool = false;
pub const DEFAULT_CEF_SERVICE_WORKER_POLICY_PRESENT: bool = true;
pub const DEFAULT_CEF_SERVICE_WORKER_PERMISSION_DEFAULT: &str = "deny";
pub const DEFAULT_CEF_SERVICE_WORKER_PERMISSION_ENFORCEMENT_MODE: &str = "locked_scaffold";
pub const DEFAULT_CEF_SERVICE_WORKER_HANDLER_HOOK_WIRED: bool = false;
pub const DEFAULT_CEF_SERVICE_WORKER_REGISTRATION_ALLOWED: bool = false;
pub const DEFAULT_CEF_SERVICE_WORKER_ACTIVATION_ALLOWED: bool = false;
pub const DEFAULT_CEF_SERVICE_WORKER_UPDATE_ALLOWED: bool = false;
pub const DEFAULT_CEF_SERVICE_WORKER_FETCH_INTERCEPTION_ALLOWED: bool = false;
pub const DEFAULT_CEF_SERVICE_WORKER_SCRIPT_LOAD_ALLOWED: bool = false;
pub const DEFAULT_CEF_SERVICE_WORKER_STORAGE_ALLOWED: bool = false;
pub const DEFAULT_CEF_OFFLINE_CACHE_ALLOWED: bool = false;
pub const DEFAULT_CEF_BACKGROUND_SYNC_ALLOWED: bool = false;
pub const DEFAULT_CEF_PERIODIC_BACKGROUND_SYNC_ALLOWED: bool = false;
pub const DEFAULT_CEF_PUSH_NOTIFICATION_ALLOWED: bool = false;
pub const DEFAULT_CEF_NOTIFICATION_DISPLAY_ALLOWED: bool = false;
pub const DEFAULT_CEF_THIRD_PARTY_SERVICE_WORKER_ALLOWED: bool = false;
pub const DEFAULT_CEF_SERVICE_WORKER_ENUMERATION_ALLOWED: bool = false;
pub const DEFAULT_CEF_SERVICE_WORKER_UNREGISTER_ALLOWED: bool = false;
pub const DEFAULT_CEF_SERVICE_WORKER_CLEAR_ALLOWED: bool = false;
pub const DEFAULT_CEF_SERVICE_WORKER_PERSISTENCE_ALLOWED: bool = false;
pub const DEFAULT_CEF_SERVICE_WORKER_LOCAL_FILE_READ_ALLOWED: bool = false;
pub const DEFAULT_CEF_SERVICE_WORKER_LOCAL_FILE_WRITE_ALLOWED: bool = false;
pub const DEFAULT_CEF_SERVICE_WORKER_PERMISSION_ALLOWS_SERVICE_WORKERS: bool = false;
pub const DEFAULT_CEF_EXTENSION_POLICY_PRESENT: bool = true;
pub const DEFAULT_CEF_EXTENSION_PERMISSION_DEFAULT: &str = "deny";
pub const DEFAULT_CEF_EXTENSION_PERMISSION_ENFORCEMENT_MODE: &str = "locked_scaffold";
pub const DEFAULT_CEF_EXTENSION_HANDLER_HOOK_WIRED: bool = false;
pub const DEFAULT_CEF_EXTENSION_LOAD_ALLOWED: bool = false;
pub const DEFAULT_CEF_UNPACKED_EXTENSION_LOAD_ALLOWED: bool = false;
pub const DEFAULT_CEF_PACKED_EXTENSION_LOAD_ALLOWED: bool = false;
pub const DEFAULT_CEF_EXTENSION_INSTALL_ALLOWED: bool = false;
pub const DEFAULT_CEF_EXTENSION_UPDATE_ALLOWED: bool = false;
pub const DEFAULT_CEF_EXTENSION_PERMISSION_REQUEST_ALLOWED: bool = false;
pub const DEFAULT_CEF_EXTENSION_BACKGROUND_PAGE_ALLOWED: bool = false;
pub const DEFAULT_CEF_EXTENSION_BACKGROUND_WORKER_ALLOWED: bool = false;
pub const DEFAULT_CEF_EXTENSION_CONTENT_SCRIPT_ALLOWED: bool = false;
pub const DEFAULT_CEF_EXTENSION_STORAGE_ALLOWED: bool = false;
pub const DEFAULT_CEF_EXTENSION_NETWORK_REQUEST_ALLOWED: bool = false;
pub const DEFAULT_CEF_EXTENSION_NATIVE_MESSAGING_ALLOWED: bool = false;
pub const DEFAULT_CEF_EXTENSION_FILE_ACCESS_ALLOWED: bool = false;
pub const DEFAULT_CEF_EXTENSION_DEVTOOLS_PANEL_ALLOWED: bool = false;
pub const DEFAULT_CEF_EXTENSION_MANAGEMENT_UI_ALLOWED: bool = false;
pub const DEFAULT_CEF_EXTENSION_ENUMERATION_ALLOWED: bool = false;
pub const DEFAULT_CEF_EXTENSION_IMPORT_ALLOWED: bool = false;
pub const DEFAULT_CEF_EXTENSION_EXPORT_ALLOWED: bool = false;
pub const DEFAULT_CEF_EXTENSION_PERSISTENCE_ALLOWED: bool = false;
pub const DEFAULT_CEF_EXTENSION_LOCAL_FILE_READ_ALLOWED: bool = false;
pub const DEFAULT_CEF_EXTENSION_LOCAL_FILE_WRITE_ALLOWED: bool = false;
pub const DEFAULT_CEF_EXTENSION_PERMISSION_ALLOWS_EXTENSIONS: bool = false;
pub const DEFAULT_CEF_TOR_PROXY_SETTINGS_PRESENT: bool = true;
pub const DEFAULT_CEF_TOR_PROXY_SETTINGS_STATE: &str = "blocked_until_tor_ready";
pub const DEFAULT_CEF_TOR_PROXY_SETTINGS_MODE: &str = "localhost_socks5_planned";
pub const DEFAULT_CEF_TOR_PROXY_SETTINGS_ENFORCEMENT_MODE: &str = "locked_scaffold";
pub const DEFAULT_CEF_TOR_PROXY_SETTINGS_PLANNED: bool = true;
pub const DEFAULT_CEF_TOR_PROXY_LIVE_APPLY_ENABLED: bool = false;
pub const DEFAULT_CEF_TOR_PROXY_REQUIRES_TOR_READINESS: bool = true;
pub const DEFAULT_CEF_TOR_PROXY_NO_CLEARNET_FALLBACK: bool = true;
pub const DEFAULT_CEF_TOR_PROXY_EXTERNAL_BROWSING_BLOCKED_UNTIL_READY: bool = true;
pub const DEFAULT_CEF_TOR_PROXY_BYPASS_LIST_EMPTY: bool = true;
pub const DEFAULT_CEF_TOR_PROXY_DNS_LEAK_WARNING_PRESENT: bool = true;
pub const DEFAULT_CEF_TOR_PROXY_SOCKS_HOST: &str = "127.0.0.1";
pub const DEFAULT_CEF_TOR_PROXY_SOCKS_PORT: u16 = 9050;
pub const DEFAULT_CEF_TOR_PROXY_SCHEME: &str = "socks5";
pub const DEFAULT_CEF_TOR_PROXY_HANDLER_HOOK_WIRED: bool = false;
pub const DEFAULT_TOR_READINESS_GATE_ENABLED: bool = true;
pub const DEFAULT_TOR_READINESS_REQUIRED_FOR_CEF_PROXY: bool = true;
pub const DEFAULT_TOR_READINESS_REQUIRED_FOR_EXTERNAL_BROWSING: bool = true;
pub const DEFAULT_TOR_READINESS_CURRENT_STATE: &str = "not_ready";
pub const DEFAULT_CEF_PROXY_APPLY_BLOCKED_UNTIL_TOR_READY: bool = true;
pub const DEFAULT_EXTERNAL_NAVIGATION_BLOCKED_UNTIL_TOR_READY: bool = true;
pub const DEFAULT_PROXY_BYPASS_ALLOWED: bool = false;
pub const DEFAULT_NETWORK_VALIDATION_PERFORMED: bool = false;
pub const DEFAULT_TOR_READINESS_MANUAL_VALIDATION_REQUIRED: bool = true;
pub const DEFAULT_CEF_TOR_READINESS_GATE_PRESENT: bool = true;
pub const DEFAULT_CEF_TOR_READINESS_GATE_ENFORCEMENT_MODE: &str = "locked_scaffold";
pub const DEFAULT_CEF_TOR_READINESS_GATE_HANDLER_HOOK_WIRED: bool = false;
pub const DEFAULT_TOR_LOCAL_LAUNCH_SCAFFOLD_ENABLED: bool = true;
pub const DEFAULT_TOR_LOCAL_LAUNCH_ENABLED_BY_DEFAULT: bool = false;
pub const DEFAULT_TOR_LOCAL_LAUNCH_REQUIRES_EXPLICIT_OPT_IN: bool = true;
pub const DEFAULT_TOR_LOCAL_LAUNCH_MANUAL_VALIDATION_ONLY: bool = true;
pub const DEFAULT_TOR_LOCAL_LAUNCH_STATE: &str = "launch_blocked_by_default";
pub const DEFAULT_TOR_BINARY_PATH_CONFIGURED: bool = false;
pub const DEFAULT_TOR_SPAWN_ATTEMPTED: bool = false;
pub const DEFAULT_TOR_PROCESS_SUPERVISION_LIVE: bool = false;
pub const DEFAULT_TOR_CONTROL_PORT_USED: bool = false;
pub const DEFAULT_TOR_CONTROL_PORT_LABEL: &str = "not_configured";
pub const DEFAULT_TOR_SOCKS_PORT_LABEL: &str = "9050";
pub const DEFAULT_TOR_LAUNCH_NETWORK_VALIDATION_PERFORMED: bool = false;
pub const DEFAULT_TOR_LAUNCH_UNLOCKS_EXTERNAL_BROWSING: bool = false;
pub const DEFAULT_CEF_PROXY_APPLY_AFTER_LAUNCH: bool = false;
pub const DEFAULT_CEF_TOR_OPT_IN_LAUNCH_PRESENT: bool = true;
pub const DEFAULT_CEF_TOR_OPT_IN_LAUNCH_ENFORCEMENT_MODE: &str = "locked_scaffold";
pub const DEFAULT_CEF_TOR_OPT_IN_LAUNCH_HANDLER_HOOK_WIRED: bool = false;
pub const DEFAULT_TOR_OPT_IN_LAUNCH_COMMAND_SCAFFOLD_ENABLED: bool = true;
pub const DEFAULT_TOR_OPT_IN_LAUNCH_COMMAND_AVAILABLE_FOR_MANUAL_VALIDATION: bool = true;
pub const DEFAULT_TOR_OPT_IN_LAUNCH_COMMAND_ENABLED_BY_DEFAULT: bool = false;
pub const DEFAULT_TOR_OPT_IN_LAUNCH_REQUIRES_EXPLICIT_ENV: bool = true;
pub const DEFAULT_TOR_OPT_IN_LAUNCH_REQUIRES_BINARY_PATH: bool = true;
pub const DEFAULT_TOR_OPT_IN_LAUNCH_COMMAND_STATE: &str = "launch_blocked_by_default";
pub const DEFAULT_TOR_OPT_IN_LAUNCH_ENV_GATE_LABEL: &str = "LTOR_RUN_TOR_RUNTIME_TESTS";
pub const DEFAULT_TOR_OPT_IN_LAUNCH_BINARY_ENV_LABEL: &str = "LTOR_TOR_BINARY";
pub const DEFAULT_TOR_OPT_IN_LAUNCH_BINARY_BUNDLED: bool = false;
pub const DEFAULT_TOR_OPT_IN_LAUNCH_SPAWN_ATTEMPTED: bool = false;
pub const DEFAULT_TOR_OPT_IN_LAUNCH_CONNECT_ATTEMPTED: bool = false;
pub const DEFAULT_TOR_OPT_IN_LAUNCH_CONTROL_PORT_USED: bool = false;
pub const DEFAULT_TOR_OPT_IN_LAUNCH_NETWORK_VALIDATION_PERFORMED: bool = false;
pub const DEFAULT_TOR_OPT_IN_LAUNCH_UNLOCKS_EXTERNAL_BROWSING: bool = false;
pub const DEFAULT_TOR_OPT_IN_LAUNCH_APPLIES_CEF_PROXY: bool = false;
pub const DEFAULT_TOR_OPT_IN_LAUNCH_MANUAL_VALIDATION_ONLY: bool = true;
pub const DEFAULT_CEF_TOR_OPT_IN_LAUNCH_COMMAND_PRESENT: bool = true;
pub const DEFAULT_CEF_TOR_OPT_IN_LAUNCH_COMMAND_ENFORCEMENT_MODE: &str = "locked_scaffold";
pub const DEFAULT_CEF_TOR_OPT_IN_LAUNCH_COMMAND_HANDLER_HOOK_WIRED: bool = false;
pub const DEFAULT_TOR_MANUAL_VALIDATION_PLAN_ENABLED: bool = true;
pub const DEFAULT_TOR_MANUAL_VALIDATION_PLAN_PHASE: &str = "documented_only";
pub const DEFAULT_TOR_MANUAL_VALIDATION_PLAN_DOC: &str =
    "docs/tor-runtime-manual-validation-plan.md";
pub const DEFAULT_TOR_MANUAL_VALIDATION_PLAN_CHECK_COMMAND: &str =
    "tor-runtime-manual-validation-plan-check";
pub const DEFAULT_TOR_MANUAL_VALIDATION_REQUIRED: bool = true;
pub const DEFAULT_TOR_READINESS_STATUS_COMMAND_ENABLED: bool = true;
pub const DEFAULT_TOR_READINESS_STATUS_COMMAND_DIAGNOSTICS_ONLY: bool = true;
pub const DEFAULT_TOR_READINESS_STATUS_CURRENT_STATE: &str = "blocked_until_ready";
pub const DEFAULT_TOR_READINESS_STATUS_CHECK_COMMAND: &str = "tor-runtime-readiness-status-check";
pub const DEFAULT_TOR_READINESS_STATUS_DOC: &str = "docs/tor-runtime-readiness-status.md";
pub const DEFAULT_TOR_DNS_LEAK_TEST_PERFORMED: bool = false;
pub const DEFAULT_CEF_PROXY_APPLY_GUARD_ENABLED: bool = true;
pub const DEFAULT_CEF_PROXY_APPLY_REQUESTED: bool = true;
pub const DEFAULT_CEF_PROXY_APPLY_LIVE_ENABLED_BY_DEFAULT: bool = false;
pub const DEFAULT_CEF_PROXY_APPLY_REQUIRES_TOR_READINESS: bool = true;
pub const DEFAULT_CEF_PROXY_APPLY_CURRENT_STATE: &str = "blocked_until_tor_ready";
pub const DEFAULT_CEF_PROXY_APPLY_READY_LABEL_ONLY: bool = false;
pub const DEFAULT_CEF_PROXY_APPLY_PERFORMED: bool = false;
pub const DEFAULT_CEF_PROXY_APPLY_NETWORK_VALIDATION_PERFORMED: bool = false;
pub const DEFAULT_CEF_PROXY_APPLY_UNLOCKS_EXTERNAL_BROWSING: bool = false;
pub const DEFAULT_CEF_PROXY_APPLY_DIRECT_CLEARNET_FALLBACK_ALLOWED: bool = false;
pub const DEFAULT_CEF_PROXY_APPLY_PROXY_BYPASS_ALLOWED: bool = false;
pub const DEFAULT_CEF_PROXY_APPLY_MANUAL_VALIDATION_REQUIRED: bool = true;
pub const DEFAULT_CEF_PROXY_APPLY_GUARD_PRESENT: bool = true;
pub const DEFAULT_CEF_PROXY_APPLY_GUARD_ENFORCEMENT_MODE: &str = "locked_scaffold";
pub const DEFAULT_CEF_PROXY_APPLY_GUARD_HANDLER_HOOK_WIRED: bool = false;
pub const DEFAULT_CEF_PROXY_APPLY_GUARD_CHECK_COMMAND: &str =
    "cef-proxy-apply-readiness-guard-check";
pub const DEFAULT_CEF_PROXY_APPLY_GUARD_DOC: &str = "docs/cef-proxy-apply-readiness-guard.md";
pub const DEFAULT_CEF_PROXY_APPLY_DRY_RUN_REPORT_ENABLED: bool = true;
pub const DEFAULT_CEF_PROXY_APPLY_DRY_RUN_ONLY: bool = true;
pub const DEFAULT_CEF_PROXY_APPLY_PLANNED: bool = true;
pub const DEFAULT_CEF_PROXY_APPLY_DRY_RUN_CURRENT_STATE: &str = "dry_run_only";
pub const DEFAULT_CEF_PROXY_APPLY_FUTURE_MODE: &str = "localhost_socks5_planned";
pub const DEFAULT_CEF_PROXY_APPLY_FUTURE_SOCKS_HOST: &str = "127.0.0.1";
pub const DEFAULT_CEF_PROXY_APPLY_FUTURE_SOCKS_PORT: u16 = 9050;
pub const DEFAULT_CEF_PROXY_APPLY_FUTURE_SCHEME: &str = "socks5";
pub const DEFAULT_CEF_PROXY_APPLY_FUTURE_BYPASS_LIST_EMPTY: bool = true;
pub const DEFAULT_CEF_PROXY_APPLY_DNS_LEAK_WARNING_PRESENT: bool = true;
pub const DEFAULT_CEF_PROXY_APPLY_DRY_RUN_REPORT_PRESENT: bool = true;
pub const DEFAULT_CEF_PROXY_APPLY_DRY_RUN_REPORT_ENFORCEMENT_MODE: &str = "locked_scaffold";
pub const DEFAULT_CEF_PROXY_APPLY_DRY_RUN_REPORT_HANDLER_HOOK_WIRED: bool = false;
pub const DEFAULT_CEF_PROXY_APPLY_DRY_RUN_REPORT_CHECK_COMMAND: &str =
    "cef-proxy-apply-dry-run-report-check";
pub const DEFAULT_CEF_PROXY_APPLY_DRY_RUN_REPORT_DOC: &str =
    "docs/cef-proxy-apply-dry-run-report.md";
pub const DEFAULT_CEF_PROXY_APPLY_OPT_IN_MANUAL_PATH_ENABLED: bool = true;
pub const DEFAULT_CEF_PROXY_APPLY_OPT_IN_MANUAL_PATH_ENABLED_BY_DEFAULT: bool = false;
pub const DEFAULT_CEF_PROXY_APPLY_OPT_IN_REQUIRED: bool = true;
pub const DEFAULT_CEF_PROXY_APPLY_REQUIRES_DRY_RUN_REPORT: bool = true;
pub const DEFAULT_CEF_PROXY_APPLY_OPT_IN_MANUAL_PATH_CURRENT_STATE: &str =
    "explicit_opt_in_required";
pub const DEFAULT_CEF_PROXY_APPLY_LIVE_MUTATION_API_CALLED: bool = false;
pub const DEFAULT_CEF_PROXY_APPLY_OPT_IN_MANUAL_PATH_PRESENT: bool = true;
pub const DEFAULT_CEF_PROXY_APPLY_OPT_IN_MANUAL_PATH_ENFORCEMENT_MODE: &str = "locked_scaffold";
pub const DEFAULT_CEF_PROXY_APPLY_OPT_IN_MANUAL_PATH_HANDLER_HOOK_WIRED: bool = false;
pub const DEFAULT_CEF_PROXY_APPLY_OPT_IN_MANUAL_PATH_CHECK_COMMAND: &str =
    "cef-proxy-apply-opt-in-manual-path-check";
pub const DEFAULT_CEF_PROXY_APPLY_OPT_IN_MANUAL_PATH_DOC: &str =
    "docs/cef-proxy-apply-opt-in-manual-path.md";
pub const DEFAULT_TOR_DETECTION_MODE: &str = "passive_only";
pub const DEFAULT_TOR_DETECTION_LAUNCHES_PROCESS: bool = false;
pub const DEFAULT_TOR_DETECTION_MAKES_NETWORK_CALLS: bool = false;
pub const DEFAULT_TOR_LOCAL_BINARY_DETECTION_ENABLED: bool = true;
pub const DEFAULT_TOR_LOCAL_BINARY_DETECTION_DIAGNOSTICS_ONLY: bool = true;
pub const DEFAULT_TOR_BINARY_PATH_REQUIRED_BY_DEFAULT: bool = false;
pub const DEFAULT_TOR_BINARY_EXECUTED: bool = false;
pub const DEFAULT_TOR_BINARY_VERSION_PROBED_BY_EXECUTION: bool = false;
pub const DEFAULT_TOR_CONNECT_ATTEMPTED: bool = false;
pub const DEFAULT_TOR_LOCAL_BINARY_DETECTION_CHECK_COMMAND: &str =
    "tor-runtime-local-binary-detection-check";
pub const DEFAULT_TOR_LOCAL_BINARY_DETECTION_DOC: &str =
    "docs/tor-runtime-local-binary-detection.md";
pub const DEFAULT_TOR_OPT_IN_PROCESS_SUPERVISION_ENABLED: bool = true;
pub const DEFAULT_TOR_OPT_IN_PROCESS_SUPERVISION_ENABLED_BY_DEFAULT: bool = false;
pub const DEFAULT_TOR_OPT_IN_PROCESS_SUPERVISION_DIAGNOSTICS_ONLY: bool = true;
pub const DEFAULT_TOR_OPT_IN_PROCESS_SUPERVISION_STATE: &str = "explicit_opt_in_required";
pub const DEFAULT_TOR_OPT_IN_PROCESS_SUPERVISION_DECISION: &str =
    "require_explicit_private_alpha_opt_in";
pub const DEFAULT_TOR_OPT_IN_PROCESS_SUPERVISION_REQUIRES_EXPLICIT_OPT_IN: bool = true;
pub const DEFAULT_TOR_OPT_IN_PROCESS_SUPERVISION_REQUIRES_BINARY_DETECTION: bool = true;
pub const DEFAULT_TOR_OPT_IN_PROCESS_SUPERVISION_REQUIRES_LAUNCH_COMMAND: bool = true;
pub const DEFAULT_TOR_PROCESS_SPAWNED: bool = false;
pub const DEFAULT_TOR_PROCESS_ID_ASSIGNED: bool = false;
pub const DEFAULT_TOR_PROCESS_STDOUT_STREAMED: bool = false;
pub const DEFAULT_TOR_PROCESS_STDERR_STREAMED: bool = false;
pub const DEFAULT_TOR_PROCESS_RESTART_POLICY_ACTIVE: bool = false;
pub const DEFAULT_TOR_PROCESS_SHUTDOWN_SIGNAL_SENT: bool = false;
pub const DEFAULT_TOR_READINESS_DERIVED_FROM_LIVE_PROCESS: bool = false;
pub const DEFAULT_TOR_OPT_IN_PROCESS_SUPERVISION_CHECK_COMMAND: &str =
    "tor-runtime-opt-in-process-supervision-check";
pub const DEFAULT_TOR_OPT_IN_PROCESS_SUPERVISION_DOC: &str =
    "docs/tor-runtime-opt-in-process-supervision.md";
pub const DEFAULT_TOR_READINESS_FROM_LOCAL_PROCESS_ENABLED: bool = true;
pub const DEFAULT_TOR_READINESS_FROM_LOCAL_PROCESS_DIAGNOSTICS_ONLY: bool = true;
pub const DEFAULT_TOR_READINESS_FROM_LOCAL_PROCESS_ENABLED_BY_DEFAULT: bool = false;
pub const DEFAULT_TOR_READINESS_FROM_LOCAL_PROCESS_STATE: &str = "not_ready";
pub const DEFAULT_TOR_READINESS_FROM_LOCAL_PROCESS_DECISION: &str =
    "require_explicit_private_alpha_opt_in";
pub const DEFAULT_TOR_READINESS_FROM_LOCAL_PROCESS_REQUIRES_EXPLICIT_OPT_IN: bool = true;
pub const DEFAULT_TOR_READINESS_FROM_LOCAL_PROCESS_REQUIRES_PROCESS_SUPERVISION: bool = true;
pub const DEFAULT_TOR_READINESS_FROM_LOCAL_PROCESS_REQUIRES_BINARY_DETECTION: bool = true;
pub const DEFAULT_TOR_READINESS_FROM_LOCAL_PROCESS_REQUIRES_LAUNCH_COMMAND: bool = true;
pub const DEFAULT_TOR_LIVE_PROCESS_OBSERVED: bool = false;
pub const DEFAULT_TOR_PROCESS_OUTPUT_PARSED: bool = false;
pub const DEFAULT_TOR_BOOTSTRAP_PROGRESS_PARSED: bool = false;
pub const DEFAULT_TOR_CONTROL_PORT_QUERIED: bool = false;
pub const DEFAULT_TOR_SOCKS_PORT_PROBED: bool = false;
pub const DEFAULT_TOR_READINESS_LABEL: &str = "not_ready";
pub const DEFAULT_CEF_PROXY_APPLY_UNLOCKED_BY_READINESS: bool = false;
pub const DEFAULT_EXTERNAL_BROWSING_UNLOCKED_BY_READINESS: bool = false;
pub const DEFAULT_TOR_READINESS_FROM_LOCAL_PROCESS_CHECK_COMMAND: &str =
    "tor-runtime-readiness-from-local-process-check";
pub const DEFAULT_TOR_READINESS_FROM_LOCAL_PROCESS_DOC: &str =
    "docs/tor-runtime-readiness-from-local-process.md";
pub const DEFAULT_TOR_OPT_IN_LAUNCH_EXECUTION_GATE_ENABLED: bool = true;
pub const DEFAULT_TOR_OPT_IN_LAUNCH_EXECUTION_GATE_DIAGNOSTICS_ONLY: bool = true;
pub const DEFAULT_TOR_OPT_IN_LAUNCH_EXECUTION_GATE_ENABLED_BY_DEFAULT: bool = false;
pub const DEFAULT_TOR_OPT_IN_LAUNCH_EXECUTION_GATE_STATE: &str = "explicit_opt_in_required";
pub const DEFAULT_TOR_OPT_IN_LAUNCH_EXECUTION_GATE_DECISION: &str =
    "require_explicit_private_alpha_opt_in";
pub const DEFAULT_TOR_LAUNCH_EXECUTION_REQUIRES_EXPLICIT_OPT_IN: bool = true;
pub const DEFAULT_TOR_LAUNCH_EXECUTION_REQUIRES_BINARY_DETECTION: bool = true;
pub const DEFAULT_TOR_LAUNCH_EXECUTION_REQUIRES_LAUNCH_COMMAND: bool = true;
pub const DEFAULT_TOR_LAUNCH_EXECUTION_REQUIRES_PROCESS_SUPERVISION: bool = true;
pub const DEFAULT_TOR_LAUNCH_EXECUTION_REQUIRES_MANUAL_VALIDATION: bool = true;
pub const DEFAULT_TOR_LAUNCH_EXECUTION_ALLOWED_BY_DEFAULT: bool = false;
pub const DEFAULT_TOR_OPT_IN_LAUNCH_EXECUTION_GATE_CHECK_COMMAND: &str =
    "tor-runtime-opt-in-launch-execution-gate-check";
pub const DEFAULT_TOR_OPT_IN_LAUNCH_EXECUTION_GATE_DOC: &str =
    "docs/tor-runtime-opt-in-launch-execution-gate.md";
pub const DEFAULT_TOR_MANUAL_LAUNCH_DRY_RUN_REPORT_ENABLED: bool = true;
pub const DEFAULT_TOR_MANUAL_LAUNCH_DRY_RUN_REPORT_DIAGNOSTICS_ONLY: bool = true;
pub const DEFAULT_TOR_MANUAL_LAUNCH_DRY_RUN_REPORT_ENABLED_BY_DEFAULT: bool = false;
pub const DEFAULT_TOR_MANUAL_LAUNCH_DRY_RUN_REPORT_STATE: &str = "dry_run_only";
pub const DEFAULT_TOR_MANUAL_LAUNCH_DRY_RUN_REPORT_DECISION: &str = "dry_run_report_only";
pub const DEFAULT_TOR_MANUAL_LAUNCH_REQUIRES_EXPLICIT_OPT_IN: bool = true;
pub const DEFAULT_TOR_MANUAL_LAUNCH_REQUIRES_BINARY_DETECTION: bool = true;
pub const DEFAULT_TOR_MANUAL_LAUNCH_REQUIRES_LAUNCH_COMMAND: bool = true;
pub const DEFAULT_TOR_MANUAL_LAUNCH_REQUIRES_PROCESS_SUPERVISION: bool = true;
pub const DEFAULT_TOR_MANUAL_LAUNCH_REQUIRES_EXECUTION_GATE: bool = true;
pub const DEFAULT_TOR_MANUAL_LAUNCH_REQUIRES_MANUAL_VALIDATION: bool = true;
pub const DEFAULT_TOR_MANUAL_LAUNCH_ALLOWED_BY_DEFAULT: bool = false;
pub const DEFAULT_TOR_MANUAL_LAUNCH_DRY_RUN_COMPLETED: bool = true;
pub const DEFAULT_TOR_MANUAL_LAUNCH_EXECUTION_PERFORMED: bool = false;
pub const DEFAULT_TOR_MANUAL_LAUNCH_DNS_LEAK_WARNING_PRESENT: bool = true;
pub const DEFAULT_TOR_MANUAL_LAUNCH_DRY_RUN_REPORT_CHECK_COMMAND: &str =
    "tor-runtime-manual-launch-dry-run-report-check";
pub const DEFAULT_TOR_MANUAL_LAUNCH_DRY_RUN_REPORT_DOC: &str =
    "docs/tor-runtime-manual-launch-dry-run-report.md";
pub const DEFAULT_PERSIST_HISTORY: bool = false;
pub const DEFAULT_PERSIST_COOKIES: bool = false;
pub const DEFAULT_PERSIST_CACHE: bool = false;
pub const DEFAULT_PERSIST_LOCAL_STORAGE: bool = false;
pub const DEFAULT_PERSIST_INDEXED_DB: bool = false;
pub const DEFAULT_PERSIST_SERVICE_WORKERS: bool = false;
pub const DEFAULT_PERSIST_SITE_PERMISSIONS: bool = false;
pub const DEFAULT_PERSIST_DOWNLOADS_METADATA: bool = false;
pub const DEFAULT_PERSIST_PARTIAL_DOWNLOAD_TRACKING: bool = false;
pub const DEFAULT_PERSIST_DOWNLOAD_SOURCE_METADATA: bool = false;
pub const DEFAULT_PERSIST_DOWNLOAD_RESUME_TOKENS: bool = false;
pub const DEFAULT_RESUMABLE_DOWNLOADS_ACROSS_SESSIONS: bool = false;
pub const DEFAULT_PERSIST_CRASH_REPORTS: bool = false;
pub const DEFAULT_SAVE_PASSWORDS: bool = false;
pub const DEFAULT_AUTOFILL_ENABLED: bool = false;
pub const DEFAULT_WEBRTC_ENABLED: bool = false;
pub const DEFAULT_FINGERPRINT_PROTECTION_LEVEL: &str = "standard";
pub const DEFAULT_NORMALIZED_TIMEZONE: &str = "UTC";
pub const DEFAULT_NORMALIZED_LANGUAGE: &str = "en-US";
pub const DEFAULT_TRACKER_BLOCKING_ENABLED: bool = true;
pub const DEFAULT_TRACKER_PROTECTION_LEVEL: &str = "standard";
pub const DEFAULT_BLOCK_THIRD_PARTY_COOKIES: bool = true;
pub const DEFAULT_BLOCK_TRACKING_PIXELS: bool = true;
pub const DEFAULT_BLOCK_CRYPTOMINERS: bool = true;
pub const DEFAULT_EXTERNAL_FILTER_LISTS_ENABLED: bool = false;
pub const DEFAULT_USER_RULES_ENABLED: bool = false;
pub const DEFAULT_SITE_ISOLATION_ENABLED: bool = true;
pub const DEFAULT_ISOLATION_LEVEL: &str = "standard";
pub const DEFAULT_FIRST_PARTY_ISOLATION_ENABLED: bool = true;
pub const DEFAULT_THIRD_PARTY_STORAGE_POLICY: &str = "isolate";
pub const DEFAULT_CROSS_SITE_COOKIES_ALLOWED: bool = false;
pub const DEFAULT_SITE_PERMISSIONS_PERSIST: bool = false;
pub const DEFAULT_STORAGE_PARTITIONS_PERSIST: bool = false;
pub const DEFAULT_TOR_CIRCUIT_ISOLATION_ENABLED: bool = false;
pub const DEFAULT_NEW_IDENTITY_CLEARS_SITE_CONTEXTS: bool = true;
pub const DEFAULT_SECURITY_LEVEL: &str = "standard";
pub const DEFAULT_JAVASCRIPT_RESTRICTION_LEVEL: &str = "standard";
pub const DEFAULT_MEDIA_DEVICES_DEFAULT: &str = "blocked";
pub const DEFAULT_TELEMETRY_ENABLED: bool = false;
pub const DEFAULT_EXTENSIONS_ENABLED: bool = false;
pub const DEFAULT_WIPE_ON_CLOSE: bool = true;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppConfig {
    pub tor_required: bool,
    pub clearnet_fallback_allowed: bool,
    pub persist_history: bool,
    pub persist_cookies: bool,
    pub persist_cache: bool,
    pub persist_local_storage: bool,
    pub persist_indexed_db: bool,
    pub persist_service_workers: bool,
    pub persist_site_permissions: bool,
    pub persist_downloads_metadata: bool,
    pub persist_partial_download_tracking: bool,
    pub persist_download_source_metadata: bool,
    pub persist_download_resume_tokens: bool,
    pub resumable_downloads_across_sessions: bool,
    pub persist_crash_reports: bool,
    pub save_passwords: bool,
    pub autofill_enabled: bool,
    pub webrtc_enabled: bool,
    pub fingerprint_protection_level: String,
    pub tracker_blocking_enabled: bool,
    pub tracker_protection_level: String,
    pub block_third_party_cookies: bool,
    pub block_tracking_pixels: bool,
    pub block_cryptominers: bool,
    pub external_filter_lists_enabled: bool,
    pub user_rules_enabled: bool,
    pub site_isolation_enabled: bool,
    pub isolation_level: String,
    pub first_party_isolation_enabled: bool,
    pub third_party_storage_policy: String,
    pub cross_site_cookies_allowed: bool,
    pub site_permissions_persist: bool,
    pub storage_partitions_persist: bool,
    pub tor_circuit_isolation_enabled: bool,
    pub new_identity_clears_site_contexts: bool,
    pub security_level: String,
    pub javascript_restriction_level: String,
    pub media_devices_default: String,
    pub telemetry_enabled: bool,
    pub extensions_enabled: bool,
    pub wipe_on_close: bool,
}

impl AppConfig {
    pub fn privacy_defaults() -> Self {
        Self {
            tor_required: DEFAULT_TOR_REQUIRED,
            clearnet_fallback_allowed: DEFAULT_CLEARNET_FALLBACK_ALLOWED,
            persist_history: DEFAULT_PERSIST_HISTORY,
            persist_cookies: DEFAULT_PERSIST_COOKIES,
            persist_cache: DEFAULT_PERSIST_CACHE,
            persist_local_storage: DEFAULT_PERSIST_LOCAL_STORAGE,
            persist_indexed_db: DEFAULT_PERSIST_INDEXED_DB,
            persist_service_workers: DEFAULT_PERSIST_SERVICE_WORKERS,
            persist_site_permissions: DEFAULT_PERSIST_SITE_PERMISSIONS,
            persist_downloads_metadata: DEFAULT_PERSIST_DOWNLOADS_METADATA,
            persist_partial_download_tracking: DEFAULT_PERSIST_PARTIAL_DOWNLOAD_TRACKING,
            persist_download_source_metadata: DEFAULT_PERSIST_DOWNLOAD_SOURCE_METADATA,
            persist_download_resume_tokens: DEFAULT_PERSIST_DOWNLOAD_RESUME_TOKENS,
            resumable_downloads_across_sessions: DEFAULT_RESUMABLE_DOWNLOADS_ACROSS_SESSIONS,
            persist_crash_reports: DEFAULT_PERSIST_CRASH_REPORTS,
            save_passwords: DEFAULT_SAVE_PASSWORDS,
            autofill_enabled: DEFAULT_AUTOFILL_ENABLED,
            webrtc_enabled: DEFAULT_WEBRTC_ENABLED,
            fingerprint_protection_level: DEFAULT_FINGERPRINT_PROTECTION_LEVEL.to_string(),
            tracker_blocking_enabled: DEFAULT_TRACKER_BLOCKING_ENABLED,
            tracker_protection_level: DEFAULT_TRACKER_PROTECTION_LEVEL.to_string(),
            block_third_party_cookies: DEFAULT_BLOCK_THIRD_PARTY_COOKIES,
            block_tracking_pixels: DEFAULT_BLOCK_TRACKING_PIXELS,
            block_cryptominers: DEFAULT_BLOCK_CRYPTOMINERS,
            external_filter_lists_enabled: DEFAULT_EXTERNAL_FILTER_LISTS_ENABLED,
            user_rules_enabled: DEFAULT_USER_RULES_ENABLED,
            site_isolation_enabled: DEFAULT_SITE_ISOLATION_ENABLED,
            isolation_level: DEFAULT_ISOLATION_LEVEL.to_string(),
            first_party_isolation_enabled: DEFAULT_FIRST_PARTY_ISOLATION_ENABLED,
            third_party_storage_policy: DEFAULT_THIRD_PARTY_STORAGE_POLICY.to_string(),
            cross_site_cookies_allowed: DEFAULT_CROSS_SITE_COOKIES_ALLOWED,
            site_permissions_persist: DEFAULT_SITE_PERMISSIONS_PERSIST,
            storage_partitions_persist: DEFAULT_STORAGE_PARTITIONS_PERSIST,
            tor_circuit_isolation_enabled: DEFAULT_TOR_CIRCUIT_ISOLATION_ENABLED,
            new_identity_clears_site_contexts: DEFAULT_NEW_IDENTITY_CLEARS_SITE_CONTEXTS,
            security_level: DEFAULT_SECURITY_LEVEL.to_string(),
            javascript_restriction_level: DEFAULT_JAVASCRIPT_RESTRICTION_LEVEL.to_string(),
            media_devices_default: DEFAULT_MEDIA_DEVICES_DEFAULT.to_string(),
            telemetry_enabled: DEFAULT_TELEMETRY_ENABLED,
            extensions_enabled: DEFAULT_EXTENSIONS_ENABLED,
            wipe_on_close: DEFAULT_WIPE_ON_CLOSE,
        }
    }

    pub fn validate_privacy_baseline(&self) -> LtorResult<()> {
        if !self.tor_required {
            return Err(LtorError::Policy(
                "tor_required must be true for the default L.T.O.R policy".to_string(),
            ));
        }

        if self.clearnet_fallback_allowed {
            return Err(LtorError::Policy(
                "clear-net fallback is not allowed by the default L.T.O.R policy".to_string(),
            ));
        }

        if self.webrtc_enabled {
            return Err(LtorError::Policy(
                "WebRTC must stay disabled until leak tests prove the policy safe".to_string(),
            ));
        }

        if self.persist_history
            || self.persist_cookies
            || self.persist_cache
            || self.persist_local_storage
            || self.persist_indexed_db
            || self.persist_service_workers
            || self.persist_site_permissions
            || self.persist_downloads_metadata
            || self.persist_partial_download_tracking
            || self.persist_download_source_metadata
            || self.persist_download_resume_tokens
            || self.resumable_downloads_across_sessions
            || self.persist_crash_reports
            || self.save_passwords
            || self.autofill_enabled
            || self.telemetry_enabled
        {
            return Err(LtorError::Policy(
                "personal browser data persistence is disabled by the default L.T.O.R policy"
                    .to_string(),
            ));
        }

        if !self.wipe_on_close {
            return Err(LtorError::Policy(
                "wipe_on_close must be enabled for the default ephemeral policy".to_string(),
            ));
        }

        if self.extensions_enabled {
            return Err(LtorError::Policy(
                "extensions must stay disabled by default".to_string(),
            ));
        }

        if !self.tracker_blocking_enabled {
            return Err(LtorError::Policy(
                "tracker blocking must stay enabled by default".to_string(),
            ));
        }

        if !self.site_isolation_enabled {
            return Err(LtorError::Policy(
                "site isolation must stay enabled by default".to_string(),
            ));
        }

        if self.security_level.trim().is_empty() {
            return Err(LtorError::Policy(
                "security_level must be set for the default L.T.O.R policy".to_string(),
            ));
        }

        if self.fingerprint_protection_level.trim().is_empty() {
            return Err(LtorError::Policy(
                "fingerprint protection must be configured for the default L.T.O.R policy"
                    .to_string(),
            ));
        }

        Ok(())
    }
}

impl Default for AppConfig {
    fn default() -> Self {
        Self::privacy_defaults()
    }
}

pub struct PrivacyDefaults;

impl PrivacyDefaults {
    pub fn browser_policy() -> AppConfig {
        AppConfig::privacy_defaults()
    }

    pub fn tor_socks_host() -> &'static str {
        DEFAULT_TOR_SOCKS_HOST
    }

    pub fn tor_socks_port() -> u16 {
        DEFAULT_TOR_SOCKS_PORT
    }

    pub fn wipe_on_close() -> bool {
        DEFAULT_WIPE_ON_CLOSE
    }
}
