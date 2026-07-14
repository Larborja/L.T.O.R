# CEF Policy Enforcement Plan

L.T.O.R policy modules currently produce typed models, JSON bridge summaries, and native placeholder handlers. **No CEF/Chromium runtime enforcement is active in this repository branch.** This document maps each policy area to future CEF integration points so implementation work can proceed without guessing where hooks belong.

## Status Legend

| Status | Meaning |
|--------|---------|
| `planned` | Hook is documented and scaffolded; Rust policy source identified |
| `not_implemented` | No CEF SDK path configured; hook is not wired |
| `sdk_present_not_wired` | `LTOR_CEF_ROOT` is set but handlers are not implemented |
| `active` | **Not used in v0.1 placeholders** — would mean real enforcement |

Native scaffolding lives in:

- `apps/desktop/native/include/ltor_desktop/cef_policy_enforcement.hpp`
- `apps/desktop/native/src/cef_policy_enforcement.cpp`

The desktop shell prints a summary at startup. The summary reports planned hooks only and explicitly states enforcement is **not active**.

## Architecture Overview

```text
Rust policy crates
  -> ltor-native-bridge JSON summaries (dev/placeholder)
  -> NativeEnforcementStateMachine coordinates policy/Tor/wipe gating (placeholder)
  -> NativeActionGateAdapter exposes stable per-action gate API (placeholder)
  -> CefActionGateHookAdapter C++ stubs map hook requests to action gate (placeholder)
  -> future Rust/C++ FFI policy bundle
  -> CefPolicyEnforcementPlan (C++ scaffolding)
  -> CefInitialize / CefBrowserProcessHandler / handlers
       -> CefRequestHandler (navigation, requests, downloads)
       -> CefCookieManager / storage partitions
       -> CefSettings + command-line switches
       -> browser context + request context configuration
```

CEF binaries must **not** be vendored into this repository. Developers unpack the SDK locally under `third_party_local/cef/` or another path outside Git and set `LTOR_CEF_ROOT` when building. See `docs/cef-local-build.md`. CI does not require the CEF SDK.

## Tor / Network

| Hook | CEF / Chromium integration point | Rust policy source | Notes |
|------|----------------------------------|--------------------|-------|
| `tor_socks_proxy` | `CefSettings` + `CefRequestContext` proxy configuration | `ltor-network-policy` | All browsing traffic through Tor SOCKS |
| `socks_host_port` | Request context proxy preferences | `ltor-tor`, native bridge | Default loopback `127.0.0.1:9050` |
| `no_clearnet_fallback` | Network service guards + proxy-only routing | `ltor-network-policy` | Fail closed when Tor required |
| `dns_leak_prevention` | Chromium DNS prefetch/disable flags | `ltor-network-policy` | Prevent direct DNS outside Tor |
| `webrtc_ip_leak_prevention` | `--disable-webrtc`, feature policy | `ltor-fingerprint-policy`, `ltor-network-policy` | WebRTC disabled by default |
| `background_service_blocking` | Request filters for background fetches | `ltor-tracker-policy` | Block non-policy background requests |

**Startup order:** Tor must reach supervision state `bootstrap_complete` and be **verified ready** before CEF navigation is unlocked. Bootstrap readiness is scaffold-only today (`tor_bootstrap_check_mode: scaffold_only`); control-port connection is **deferred** in normal validation. CEF proxy settings are planned only (`cef_proxy_mode: tor_socks_planned`, `cef_proxy_applied_to_command_line: false`); DNS must be remote/proxied through SOCKS5 before browsing can be enabled. **No proxy bypass** in Tor mode. CEF navigation/policy hooks are locked (`cef_policy_enforcement_mode: locked_scaffold`, `cef_policy_allows_external_browsing: false`) — see `feature/cef-navigation-policy-hooks` and `apps/desktop/cef/src/cef_navigation_policy_hooks.cpp`. Proxy settings must be applied before the first `CefBrowserHost::CreateBrowser` call. See `docs/tor-runtime-supervision-plan.md` for lifecycle states, bootstrap readiness labels, proxy scaffold fields, policy hook diagnostics, and browsing gates. **Tor browsing is not active yet** in the current scaffold. Future manual Tor launch planning (does not launch Tor): [private-alpha-tor-launch-manual-opt-in-plan.md](private-alpha-tor-launch-manual-opt-in-plan.md).

## Navigation / Action Gates (`feature/cef-navigation-policy-hooks`)

| Hook | CEF / Chromium integration point | Native scaffold | Default policy |
|------|----------------------------------|-----------------|----------------|
| `before_navigation` | `CefRequestHandler::OnBeforeBrowse` | `NavigationGate` | `block_external_until_tor_ready` |
| `before_resource_load` | `CefRequestHandler::OnBeforeResourceLoad` | planned | `block_external_until_tor_ready` |
| `before_popup` | `CefLifeSpanHandler::OnBeforePopup` | `PermissionGate` | `block` |
| `before_download` | `CefDownloadHandler::OnBeforeDownload` | `DownloadGate` | `block` |
| `before_external_protocol` | `CefRequestHandler::OnProtocolExecution` | `ProtocolGate` | `block` |
| `before_permission_request` | `CefPermissionHandler` | `PermissionGate` | `deny` |
| `local_file_access` | file URL + packaged start page policy | `CefNavigationPolicyHookScaffold` | `allow_packaged_start_page_only` |

**CEF callbacks are not registered in normal validation.** Packaged local start pages may pass placeholder gates only. External browsing remains disabled/deferred.

## Download Permission Policy (`feature/cef-download-permission-policy`)

C++ API: `ltor_cef::build_cef_download_permission_policy_summary()` (`apps/desktop/cef/src/cef_download_permission_policy.cpp`).

Session API: `BrowserSession::cef_download_permission_diagnostics()`.

| Field | Default | Notes |
|-------|---------|-------|
| `cef_download_permission_policy_present` | `true` | Scaffold present |
| `cef_download_permission_default` | `deny` | Default-deny for private alpha |
| `cef_download_permission_enforcement_mode` | `locked_scaffold` | Not live enforcement |
| `cef_download_handler_hook_wired` | `false` | CefDownloadHandler not registered |
| `cef_download_save_dialog_allowed` | `false` | No save dialog / file chooser |
| `cef_download_auto_open_allowed` | `false` | No auto-open |
| `cef_download_metadata_persistence_allowed` | `false` | No download metadata persistence |
| `cef_download_allows_external_urls` | `false` | External URLs blocked at permission layer |
| `cef_download_permission_allows_downloads` | `false` | Downloads denied by default |

Reserved decision enum value `allow_private_alpha_manual_override` exists but is **inactive** under locked scaffold. No active download flow, allowlist, or network validation in normal CI.

**Downloads remain blocked by default.** This does not prove anonymity or public release readiness. Manual validation required.

## Popup / New-Window Policy (`feature/cef-popup-window-policy`)

C++ API: `ltor_cef::build_cef_popup_window_policy_summary()` (`apps/desktop/cef/src/cef_popup_window_policy.cpp`).

Session API: `BrowserSession::cef_popup_window_policy_diagnostics()`.

| Field | Default | Notes |
|-------|---------|-------|
| `cef_popup_window_policy_present` | `true` | Scaffold present |
| `cef_popup_window_permission_default` | `deny` | Default-deny for private alpha |
| `cef_popup_window_permission_enforcement_mode` | `locked_scaffold` | Not live enforcement |
| `cef_popup_handler_hook_wired` | `false` | CefLifeSpanHandler not registered |
| `cef_popup_new_tab_allowed` | `false` | No new tabs |
| `cef_popup_target_blank_allowed` | `false` | No target=_blank windows |
| `cef_popup_secondary_window_allowed` | `false` | No secondary browser windows |
| `cef_popup_system_browser_allowed` | `false` | No system browser fallback |
| `cef_popup_allows_external_urls` | `false` | External URLs blocked at permission layer |
| `cef_popup_permission_allows_popups` | `false` | Popups denied by default |

Reserved decision enum value `allow_private_alpha_manual_override` exists but is **inactive** under locked scaffold. No popup allowlist, new window creation, or network validation in normal CI.

**Popup and new-window creation remain blocked by default.** This does not prove anonymity or public release readiness. Manual validation required.

## JavaScript Dialog Policy (`feature/cef-javascript-dialog-policy`)

C++ API: `ltor_cef::build_cef_javascript_dialog_policy_summary()` (`apps/desktop/cef/src/cef_javascript_dialog_policy.cpp`).

Session API: `BrowserSession::cef_javascript_dialog_policy_diagnostics()`.

| Field | Default | Notes |
|-------|---------|-------|
| `cef_javascript_dialog_policy_present` | `true` | Scaffold present |
| `cef_javascript_dialog_permission_default` | `auto_dismiss` | Default auto-dismiss for private alpha |
| `cef_javascript_dialog_permission_enforcement_mode` | `locked_scaffold` | Not live enforcement |
| `cef_javascript_dialog_handler_hook_wired` | `false` | CefJSDialogHandler not registered |
| `cef_javascript_dialog_alert_allowed` | `false` | No alert dialogs |
| `cef_javascript_dialog_confirm_allowed` | `false` | No confirm dialogs |
| `cef_javascript_dialog_prompt_allowed` | `false` | No prompt dialogs |
| `cef_javascript_dialog_beforeunload_allowed` | `false` | No beforeunload dialogs |
| `cef_javascript_dialog_native_ui_allowed` | `false` | No native modal UI |
| `cef_javascript_dialog_permission_allows_dialogs` | `false` | Dialogs denied/auto-dismissed by default |

Reserved decision enum value `allow_private_alpha_manual_override` exists but is **inactive** under locked scaffold. No dialog allowlist, native modal UI, or network validation in normal CI.

**JavaScript dialogs remain auto-dismissed by default.** This does not prove anonymity or public release readiness. Manual validation required.

## Context Menu Policy (`feature/cef-context-menu-policy`)

C++ API: `ltor_cef::build_cef_context_menu_policy_summary()` (`apps/desktop/cef/src/cef_context_menu_policy.cpp`).

Session API: `BrowserSession::cef_context_menu_policy_diagnostics()`.

| Field | Default | Notes |
|-------|---------|-------|
| `cef_context_menu_policy_present` | `true` | Scaffold present |
| `cef_context_menu_permission_default` | `suppress` | Default suppress for private alpha |
| `cef_context_menu_permission_enforcement_mode` | `locked_scaffold` | Not live enforcement |
| `cef_context_menu_handler_hook_wired` | `false` | CefContextMenuHandler not registered |
| `cef_context_menu_display_allowed` | `false` | No right-click menus |
| `cef_context_menu_navigation_commands_allowed` | `false` | No open-link navigation |
| `cef_context_menu_save_download_commands_allowed` | `false` | No save/download commands |
| `cef_context_menu_copy_link_commands_allowed` | `false` | No copy-link commands |
| `cef_context_menu_inspect_devtools_allowed` | `false` | No inspect/devtools |
| `cef_context_menu_print_view_source_allowed` | `false` | No print/view-source |
| `cef_context_menu_open_new_tab_window_allowed` | `false` | No open-in-new-tab/window |
| `cef_context_menu_system_browser_allowed` | `false` | No system browser fallback |
| `cef_context_menu_permission_allows_menus` | `false` | Menus suppressed by default |

Reserved decision enum value `allow_private_alpha_manual_override` exists but is **inactive** under locked scaffold. No context-menu allowlist, native menus, or network validation in normal CI.

**Context menus remain suppressed by default.** This does not prove anonymity or public release readiness. Manual validation required.

## DevTools/Inspection Policy (`feature/cef-devtools-policy`)

C++ API: `ltor_cef::build_cef_devtools_policy_summary()` (`apps/desktop/cef/src/cef_devtools_policy.cpp`).

Session API: `BrowserSession::cef_devtools_policy_diagnostics()`.

| Field | Default | Meaning |
|-------|---------|---------|
| `cef_devtools_policy_present` | `true` | Scaffold present |
| `cef_devtools_permission_default` | `deny` | Default deny for private alpha |
| `cef_devtools_permission_enforcement_mode` | `locked_scaffold` | Not live enforcement |
| `cef_devtools_handler_hook_wired` | `false` | CefDevTools callbacks not registered |
| `cef_devtools_show_allowed` | `false` | No ShowDevTools |
| `cef_devtools_inspect_element_allowed` | `false` | No inspect element |
| `cef_devtools_remote_debugging_allowed` | `false` | No remote debugging |
| `cef_devtools_debug_ui_allowed` | `false` | No developer/debug UI |
| `cef_devtools_remote_debugging_port_exposed` | `false` | No remote debugging ports |
| `cef_devtools_permission_allows_devtools` | `false` | DevTools denied by default |

Reserved decision enum value `allow_private_alpha_manual_override` exists but is **inactive** under locked scaffold. No DevTools allowlist, remote debugging ports, or network validation in normal CI.

**DevTools, inspect element, and remote debugging remain denied by default.** This does not prove anonymity or public release readiness. Manual validation required.

## Clipboard Policy (`feature/cef-clipboard-policy`)

C++ API: `ltor_cef::build_cef_clipboard_policy_summary()` (`apps/desktop/cef/src/cef_clipboard_policy.cpp`).

Session API: `BrowserSession::cef_clipboard_policy_diagnostics()`.

| Field | Default | Meaning |
|-------|---------|---------|
| `cef_clipboard_policy_present` | `true` | Scaffold present |
| `cef_clipboard_permission_default` | `deny` | Default deny for private alpha |
| `cef_clipboard_permission_enforcement_mode` | `locked_scaffold` | Not live enforcement |
| `cef_clipboard_handler_hook_wired` | `false` | Clipboard callbacks not registered |
| `cef_clipboard_read_allowed` | `false` | No JavaScript clipboard read |
| `cef_clipboard_write_allowed` | `false` | No JavaScript clipboard write |
| `cef_clipboard_copy_command_allowed` | `false` | No copy command |
| `cef_clipboard_cut_command_allowed` | `false` | No cut command |
| `cef_clipboard_paste_command_allowed` | `false` | No paste command |
| `cef_clipboard_paste_and_match_style_command_allowed` | `false` | No paste-and-match-style |
| `cef_clipboard_native_permission_prompt_allowed` | `false` | No native clipboard prompts |
| `cef_clipboard_permission_allows_clipboard` | `false` | Clipboard denied by default |

Reserved decision enum value `allow_private_alpha_manual_override` exists but is **inactive** under locked scaffold. No clipboard allowlist, native permission prompts, or network validation in normal CI.

**Clipboard read/write and copy/cut/paste commands remain denied by default.** This does not prove anonymity or public release readiness. Manual validation required.

## File Dialog Policy (`feature/cef-file-dialog-policy`)

C++ API: `ltor_cef::build_cef_file_dialog_policy_summary()` (`apps/desktop/cef/src/cef_file_dialog_policy.cpp`).

Session API: `BrowserSession::cef_file_dialog_policy_diagnostics()`.

| Field | Default | Meaning |
|-------|---------|---------|
| `cef_file_dialog_policy_present` | `true` | Scaffold present |
| `cef_file_dialog_permission_default` | `deny` | Default deny for private alpha |
| `cef_file_dialog_permission_enforcement_mode` | `locked_scaffold` | Not live enforcement |
| `cef_file_dialog_handler_hook_wired` | `false` | CefDialogHandler callbacks not registered |
| `cef_file_dialog_open_file_allowed` | `false` | No open file chooser |
| `cef_file_dialog_open_multiple_files_allowed` | `false` | No multi-file chooser |
| `cef_file_dialog_open_directory_allowed` | `false` | No directory picker |
| `cef_file_dialog_save_file_allowed` | `false` | No save dialog |
| `cef_file_dialog_upload_file_allowed` | `false` | No file upload prompt |
| `cef_file_dialog_native_chooser_allowed` | `false` | No native file chooser |
| `cef_file_dialog_permission_allows_file_dialogs` | `false` | File dialogs denied by default |

Reserved decision enum value `allow_private_alpha_manual_override` exists but is **inactive** under locked scaffold. No file-dialog allowlist, native choosers, or network validation in normal CI.

**Open/save/upload/directory file dialogs remain denied by default.** This does not prove anonymity or public release readiness. Manual validation required.

## Permission Request Policy (`feature/cef-permission-request-policy`)

C++ API: `ltor_cef::build_cef_permission_request_policy_summary()` (`apps/desktop/cef/src/cef_permission_request_policy.cpp`).

Session API: `BrowserSession::cef_permission_request_policy_diagnostics()`.

| Field | Default | Meaning |
|-------|---------|---------|
| `cef_permission_request_policy_present` | `true` | Scaffold present |
| `cef_permission_request_default` | `deny` | Default deny for private alpha |
| `cef_permission_request_enforcement_mode` | `locked_scaffold` | Not live enforcement |
| `cef_permission_request_handler_hook_wired` | `false` | CefPermissionHandler not registered |
| `cef_permission_request_geolocation_allowed` | `false` | No geolocation |
| `cef_permission_request_notifications_allowed` | `false` | No notifications |
| `cef_permission_request_camera_allowed` | `false` | No camera |
| `cef_permission_request_microphone_allowed` | `false` | No microphone |
| `cef_permission_request_media_capture_allowed` | `false` | No media capture |
| `cef_permission_request_midi_allowed` | `false` | No MIDI |
| `cef_permission_request_sensors_allowed` | `false` | No sensors |
| `cef_permission_request_pointer_lock_allowed` | `false` | No pointer lock |
| `cef_permission_request_fullscreen_allowed` | `false` | No fullscreen |
| `cef_permission_request_background_sync_allowed` | `false` | No background sync |
| `cef_permission_request_persistent_storage_allowed` | `false` | No persistent storage prompt |
| `cef_permission_request_idle_detection_allowed` | `false` | No idle detection |
| `cef_permission_request_serial_allowed` | `false` | No serial devices |
| `cef_permission_request_hid_allowed` | `false` | No HID devices |
| `cef_permission_request_bluetooth_allowed` | `false` | No Bluetooth |
| `cef_permission_request_native_prompt_allowed` | `false` | No native permission prompts |
| `cef_permission_request_allows_permissions` | `false` | All requests denied by default |

Reserved decision enum value `allow_private_alpha_manual_override` exists but is **inactive** under locked scaffold. No permission allowlist, native prompts, or network validation in normal CI.

**General browser permission requests remain denied by default.** This does not prove anonymity or public release readiness. Manual validation required.

## Media Device Policy (`feature/cef-media-device-policy`)

C++ API: `ltor_cef::build_cef_media_device_policy_summary()` (`apps/desktop/cef/src/cef_media_device_policy.cpp`).

Session API: `BrowserSession::cef_media_device_policy_diagnostics()`.

| Field | Default | Meaning |
|-------|---------|---------|
| `cef_media_device_policy_present` | `true` | Scaffold present |
| `cef_media_device_permission_default` | `deny` | Default deny for private alpha |
| `cef_media_device_permission_enforcement_mode` | `locked_scaffold` | Not live enforcement |
| `cef_media_device_handler_hook_wired` | `false` | Media-device callbacks not registered |
| `cef_media_device_camera_allowed` | `false` | No camera |
| `cef_media_device_microphone_allowed` | `false` | No microphone |
| `cef_media_device_audio_capture_allowed` | `false` | No audio capture |
| `cef_media_device_video_capture_allowed` | `false` | No video capture |
| `cef_media_device_screen_capture_allowed` | `false` | No screen capture |
| `cef_media_device_display_capture_allowed` | `false` | No display capture |
| `cef_media_device_enumeration_allowed` | `false` | No enumerateDevices |
| `cef_media_device_get_user_media_allowed` | `false` | No getUserMedia |
| `cef_media_device_native_prompt_allowed` | `false` | No native camera/mic/screen prompts |
| `cef_media_device_macos_privacy_permissions_requested` | `false` | No macOS privacy permissions requested |
| `cef_media_device_permission_allows_media_devices` | `false` | All media-device access denied by default |

Reserved decision enum value `allow_private_alpha_manual_override` exists but is **inactive** under locked scaffold. Complements general permission-request policy; no media-device allowlist, native prompts, macOS privacy requests, or network validation in normal CI.

**Camera, microphone, capture, enumeration, and getUserMedia remain denied by default.** This does not prove anonymity or public release readiness. Manual validation required.

## Printing Policy (`feature/cef-printing-policy`)

C++ API: `ltor_cef::build_cef_printing_policy_summary()` (`apps/desktop/cef/src/cef_printing_policy.cpp`).

Session API: `BrowserSession::cef_printing_policy_diagnostics()`.

| Field | Default | Meaning |
|-------|---------|---------|
| `cef_printing_policy_present` | `true` | Scaffold present |
| `cef_printing_permission_default` | `deny` | Default deny/suppress for private alpha |
| `cef_printing_permission_enforcement_mode` | `locked_scaffold` | Not live enforcement |
| `cef_printing_handler_hook_wired` | `false` | Print callbacks not registered |
| `cef_printing_dialog_allowed` | `false` | No print dialog |
| `cef_printing_silent_print_allowed` | `false` | No silent printing |
| `cef_printing_print_to_pdf_allowed` | `false` | No print-to-PDF |
| `cef_printing_system_printer_allowed` | `false` | No system printer access |
| `cef_printing_page_setup_allowed` | `false` | No page setup |
| `cef_printing_print_preview_allowed` | `false` | No print preview |
| `cef_printing_file_output_path_allowed` | `false` | No print file output paths |
| `cef_printing_pdf_output_path_allowed` | `false` | No PDF output paths |
| `cef_printing_native_prompt_allowed` | `false` | No native print dialogs |
| `cef_printing_local_file_output_allowed` | `false` | No local file output from print paths |
| `cef_printing_permission_allows_printing` | `false` | All print operations denied by default |

Reserved decision enum value `allow_private_alpha_manual_override` exists but is **inactive** under locked scaffold. No printing allowlist, native print dialogs, system printer access, or local file/PDF output in normal CI.

**Print dialog, preview, silent print, print-to-PDF, and system printer access remain denied/suppressed by default.** This does not prove anonymity or public release readiness. Manual validation required.

## SSL/Certificate Policy (`feature/cef-ssl-certificate-policy-scaffold`)

C++ API: `ltor_cef::build_cef_ssl_certificate_policy_summary()` (`apps/desktop/cef/src/cef_ssl_certificate_policy.cpp`).

Session API: `BrowserSession::cef_ssl_certificate_policy_diagnostics()`.

| Field | Default | Meaning |
|-------|---------|---------|
| `cef_ssl_certificate_policy_present` | `true` | Scaffold present |
| `cef_ssl_certificate_permission_default` | `fail_closed` | Default fail-closed for private alpha |
| `cef_ssl_certificate_permission_enforcement_mode` | `locked_scaffold` | Not live enforcement |
| `cef_ssl_certificate_handler_hook_wired` | `false` | Certificate callbacks not registered |
| `cef_ssl_certificate_error_bypass_allowed` | `false` | No certificate error bypass |
| `cef_ssl_certificate_exception_allowed` | `false` | No user certificate exceptions |
| `cef_ssl_insecure_tls_fallback_allowed` | `false` | No insecure TLS fallback |
| `cef_ssl_mixed_content_bypass_allowed` | `false` | No mixed-content bypass |
| `cef_ssl_hsts_bypass_allowed` | `false` | No HSTS bypass |
| `cef_ssl_client_certificate_prompt_allowed` | `false` | No client certificate prompts |
| `cef_ssl_certificate_viewer_allowed` | `false` | No certificate viewer UI |
| `cef_ssl_certificate_export_allowed` | `false` | No certificate export |
| `cef_ssl_keychain_access_allowed` | `false` | No Keychain access |
| `cef_ssl_trust_store_automation_allowed` | `false` | No trust-store automation |
| `cef_ssl_certificate_fetch_allowed` | `false` | No certificate fetching |
| `cef_ssl_native_prompt_allowed` | `false` | No native certificate prompts |
| `cef_ssl_certificate_permission_allows_bypass` | `false` | All certificate/TLS bypass denied by default |

Reserved decision enum values `deny` and `allow_private_alpha_manual_override` exist; default evaluation returns `fail_closed`. No certificate allowlist, Keychain access, trust-store queries, or network certificate fetching in normal CI.

**Certificate error bypass, exceptions, insecure TLS fallback, mixed-content bypass, and HSTS bypass remain fail-closed by default.** This does not prove anonymity or public release readiness. Manual validation required.

## Request/Resource Policy (`feature/cef-request-resource-policy-scaffold`)

C++ API: `ltor_cef::build_cef_request_resource_policy_summary()` (`apps/desktop/cef/src/cef_request_resource_policy.cpp`).

Session API: `BrowserSession::cef_request_resource_policy_diagnostics()`.

| Field | Default | Meaning |
|-------|---------|---------|
| `cef_request_resource_policy_present` | `true` | Scaffold present |
| `cef_request_resource_permission_default` | `deny` | Default deny/block for private alpha |
| `cef_request_resource_permission_enforcement_mode` | `locked_scaffold` | Not live enforcement |
| `cef_request_resource_handler_hook_wired` | `false` | Request/resource callbacks not registered |
| `cef_request_resource_external_requests_allowed` | `false` | No external resource loading |
| `cef_request_resource_direct_clearnet_allowed` | `false` | No direct clearnet requests |
| `cef_request_resource_websocket_allowed` | `false` | No WebSocket requests |
| `cef_request_resource_webrtc_allowed` | `false` | No WebRTC/network-like requests |
| `cef_request_resource_redirect_external_allowed` | `false` | No external redirects |
| `cef_request_resource_subresource_allowed` | `false` | No subresource loading |
| `cef_request_resource_xhr_fetch_allowed` | `false` | No XHR/fetch |
| `cef_request_resource_packaged_local_start_page_only` | `true` | Only packaged local start-page main-frame path may be allowed |
| `cef_request_resource_local_file_read_allowed` | `false` | No local file reads from request paths |
| `cef_request_resource_local_file_write_allowed` | `false` | No local file writes from request paths |
| `cef_request_resource_fetch_performed` | `false` | No resource fetching in scaffold |
| `cef_request_resource_permission_allows_external_resources` | `false` | All external/unknown resources blocked by default |

Reserved decision enum values `deny`, `block`, `allow_packaged_local_start_page_only`, and inactive `allow_private_alpha_manual_override` exist. Complements navigation policy hooks; no request allowlists beyond packaged local start page, no resource fetching, and no network validation in normal CI.

**External, unknown, clearnet, WebSocket, WebRTC, and redirect resource paths remain denied/blocked by default.** This does not prove anonymity or public release readiness. Manual validation required.

## Cookie Policy (`feature/cef-cookie-policy-scaffold`)

C++ API: `ltor_cef::build_cef_cookie_policy_summary()` (`apps/desktop/cef/src/cef_cookie_policy.cpp`).

Session API: `BrowserSession::cef_cookie_policy_diagnostics()`.

| Field | Default | Meaning |
|-------|---------|---------|
| `cef_cookie_policy_present` | `true` | Scaffold present |
| `cef_cookie_permission_default` | `deny` | Default deny/block for private alpha |
| `cef_cookie_permission_enforcement_mode` | `locked_scaffold` | Not live enforcement |
| `cef_cookie_handler_hook_wired` | `false` | Cookie manager callbacks not registered |
| `cef_cookie_read_allowed` | `false` | No cookie reads |
| `cef_cookie_write_allowed` | `false` | No cookie writes |
| `cef_cookie_session_allowed` | `false` | No session cookies |
| `cef_cookie_persistent_allowed` | `false` | No persistent cookies |
| `cef_cookie_third_party_allowed` | `false` | No third-party cookies |
| `cef_cookie_cross_site_allowed` | `false` | No cross-site cookies |
| `cef_cookie_same_site_bypass_allowed` | `false` | No SameSite bypass |
| `cef_cookie_secure_downgrade_allowed` | `false` | No secure-cookie downgrade |
| `cef_cookie_delete_allowed` | `false` | No live cookie manager delete |
| `cef_cookie_clear_allowed` | `false` | No live cookie manager clear |
| `cef_cookie_persistence_allowed` | `false` | No cookie persistence |
| `cef_cookie_manager_access_allowed` | `false` | No cookie manager access |
| `cef_cookie_enumeration_allowed` | `false` | No cookie enumeration |
| `cef_cookie_import_allowed` | `false` | No cookie import |
| `cef_cookie_export_allowed` | `false` | No cookie export |
| `cef_cookie_local_file_read_allowed` | `false` | No local file reads from cookie paths |
| `cef_cookie_local_file_write_allowed` | `false` | No local file writes from cookie paths |
| `cef_cookie_permission_allows_cookies` | `false` | All cookie access blocked by default |

Reserved decision enum values `deny`, `block`, and inactive `allow_private_alpha_manual_override` exist. Complements storage policy; no cookie allowlists, no cookie persistence paths, and no network validation in normal CI.

**Cookie reads, writes, persistence, third-party/cross-site cookies, manager access, enumeration, and import/export remain denied/blocked by default.** This does not prove anonymity or public release readiness. Manual validation required.

## Cache/Storage Policy (`feature/cef-cache-storage-policy-scaffold`)

C++ API: `ltor_cef::build_cef_cache_storage_policy_summary()` (`apps/desktop/cef/src/cef_cache_storage_policy.cpp`).

Session API: `BrowserSession::cef_cache_storage_policy_diagnostics()`.

| Field | Default | Meaning |
|-------|---------|---------|
| `cef_cache_storage_policy_present` | `true` | Scaffold present |
| `cef_cache_storage_permission_default` | `deny` | Default deny/block for private alpha |
| `cef_cache_storage_permission_enforcement_mode` | `locked_scaffold` | Not live enforcement |
| `cef_cache_storage_handler_hook_wired` | `false` | Cache/storage callbacks not registered |
| `cef_http_cache_allowed` | `false` | No HTTP cache persistence |
| `cef_disk_cache_allowed` | `false` | No persistent disk cache |
| `cef_memory_cache_persistence_allowed` | `false` | No memory cache persistence |
| `cef_local_storage_allowed` | `false` | No localStorage persistence |
| `cef_session_storage_allowed` | `false` | No sessionStorage persistence |
| `cef_indexed_db_allowed` | `false` | No IndexedDB persistence |
| `cef_cache_storage_api_allowed` | `false` | No Cache Storage API persistence |
| `cef_web_sql_allowed` | `false` | No WebSQL storage |
| `cef_dom_storage_allowed` | `false` | No DOM storage persistence |
| `cef_quota_persistent_storage_allowed` | `false` | No quota/persistent storage |
| `cef_storage_bucket_allowed` | `false` | No storage bucket persistence |
| `cef_filesystem_api_allowed` | `false` | No filesystem API persistence |
| `cef_origin_storage_allowed` | `false` | No origin storage persistence |
| `cef_third_party_storage_allowed` | `false` | No third-party storage |
| `cef_storage_enumeration_allowed` | `false` | No storage enumeration |
| `cef_storage_clear_allowed` | `false` | No live storage manager clear |
| `cef_storage_persistence_allowed` | `false` | No storage persistence |
| `cef_storage_local_file_read_allowed` | `false` | No local file reads from storage paths |
| `cef_storage_local_file_write_allowed` | `false` | No local file writes from storage paths |
| `cef_cache_storage_permission_allows_storage` | `false` | All cache/storage access blocked by default |

Reserved decision enum values `deny`, `block`, and inactive `allow_private_alpha_manual_override` exist. Complements ephemeral profile/cache diagnostics; no storage allowlists, no storage persistence paths, and no network validation in normal CI.

**Persistent disk cache, localStorage, IndexedDB, Cache Storage API, filesystem API, origin storage, third-party storage, and storage enumeration remain denied/blocked by default.** This does not prove anonymity or public release readiness. Manual validation required.

## Service-Worker Policy (`feature/cef-service-worker-policy-scaffold`)

C++ API: `ltor_cef::build_cef_service_worker_policy_summary()` (`apps/desktop/cef/src/cef_service_worker_policy.cpp`).

Session API: `BrowserSession::cef_service_worker_policy_diagnostics()`.

| Field | Default | Meaning |
|-------|---------|---------|
| `cef_service_worker_policy_present` | `true` | Scaffold present |
| `cef_service_worker_permission_default` | `deny` | Default deny/block for private alpha |
| `cef_service_worker_permission_enforcement_mode` | `locked_scaffold` | Not live enforcement |
| `cef_service_worker_handler_hook_wired` | `false` | Service-worker callbacks not registered |
| `cef_service_worker_registration_allowed` | `false` | No service-worker registration |
| `cef_service_worker_activation_allowed` | `false` | No service-worker activation |
| `cef_service_worker_update_allowed` | `false` | No service-worker updates |
| `cef_service_worker_fetch_interception_allowed` | `false` | No fetch interception |
| `cef_service_worker_script_load_allowed` | `false` | No worker script loading |
| `cef_service_worker_storage_allowed` | `false` | No service-worker storage |
| `cef_offline_cache_allowed` | `false` | No offline cache via service workers |
| `cef_background_sync_allowed` | `false` | No background sync |
| `cef_periodic_background_sync_allowed` | `false` | No periodic background sync |
| `cef_push_notification_allowed` | `false` | No push notifications |
| `cef_notification_display_allowed` | `false` | No notification display |
| `cef_third_party_service_worker_allowed` | `false` | No third-party service workers |
| `cef_service_worker_enumeration_allowed` | `false` | No service-worker enumeration |
| `cef_service_worker_unregister_allowed` | `false` | No live service-worker unregister |
| `cef_service_worker_clear_allowed` | `false` | No live service-worker clear |
| `cef_service_worker_persistence_allowed` | `false` | No service-worker persistence |
| `cef_service_worker_local_file_read_allowed` | `false` | No local file reads from service-worker paths |
| `cef_service_worker_local_file_write_allowed` | `false` | No local file writes from service-worker paths |
| `cef_service_worker_permission_allows_service_workers` | `false` | All service-worker access blocked by default |

Reserved decision enum values `deny`, `block`, and inactive `allow_private_alpha_manual_override` exist. Complements cache/storage policy; no service-worker allowlists, no service-worker persistence paths, and no network validation in normal CI.

**Service-worker registration, fetch interception, script loading, offline cache, background sync, push notifications, and third-party service workers remain denied/blocked by default.** This does not prove anonymity or public release readiness. Manual validation required.

## Extension Policy (`feature/cef-extension-policy-scaffold`)

C++ API: `ltor_cef::build_cef_extension_policy_summary()` (`apps/desktop/cef/src/cef_extension_policy.cpp`).

Session API: `BrowserSession::cef_extension_policy_diagnostics()`.

| Field | Default | Meaning |
|-------|---------|---------|
| `cef_extension_policy_present` | `true` | Scaffold present |
| `cef_extension_permission_default` | `deny` | Default deny/block for private alpha |
| `cef_extension_permission_enforcement_mode` | `locked_scaffold` | Not live enforcement |
| `cef_extension_handler_hook_wired` | `false` | Extension callbacks not registered |
| `cef_extension_load_allowed` | `false` | No extension loading |
| `cef_unpacked_extension_load_allowed` | `false` | No unpacked extension loading |
| `cef_packed_extension_load_allowed` | `false` | No packed extension loading |
| `cef_extension_install_allowed` | `false` | No extension install |
| `cef_extension_update_allowed` | `false` | No extension update |
| `cef_extension_permission_request_allowed` | `false` | No extension permission requests |
| `cef_extension_background_page_allowed` | `false` | No extension background pages |
| `cef_extension_background_worker_allowed` | `false` | No extension background workers |
| `cef_extension_content_script_allowed` | `false` | No extension content scripts |
| `cef_extension_storage_allowed` | `false` | No extension storage |
| `cef_extension_network_request_allowed` | `false` | No extension network requests |
| `cef_extension_native_messaging_allowed` | `false` | No native messaging |
| `cef_extension_file_access_allowed` | `false` | No extension file access |
| `cef_extension_devtools_panel_allowed` | `false` | No extension DevTools panels |
| `cef_extension_management_ui_allowed` | `false` | No extension management UI |
| `cef_extension_enumeration_allowed` | `false` | No extension enumeration |
| `cef_extension_import_allowed` | `false` | No extension import |
| `cef_extension_export_allowed` | `false` | No extension export |
| `cef_extension_persistence_allowed` | `false` | No extension persistence |
| `cef_extension_local_file_read_allowed` | `false` | No local file reads from extension paths |
| `cef_extension_local_file_write_allowed` | `false` | No local file writes from extension paths |
| `cef_extension_permission_allows_extensions` | `false` | All extension access blocked by default |

Reserved decision enum values `deny`, `block`, and inactive `allow_private_alpha_manual_override` exist. Complements service-worker and permission policies; no extension allowlists, no extension persistence paths, and no network validation in normal CI.

**Extension loading, install/update, permission requests, content scripts, background pages/workers, native messaging, storage, and network/file access remain denied/blocked by default.** This does not prove anonymity or public release readiness. Manual validation required.

## Tor Proxy Settings Policy (`feature/cef-tor-proxy-settings-scaffold`)

C++ API: `ltor_cef::build_cef_tor_proxy_settings_policy_summary()` (`apps/desktop/cef/src/cef_tor_proxy_settings.cpp`).

Complements existing planning layer in `cef_proxy_settings.hpp` / `ltor_tor::plan_cef_tor_proxy_settings()`.

Session API: `BrowserSession::cef_tor_proxy_settings_policy_diagnostics()`.

| Field | Default | Meaning |
|-------|---------|---------|
| `cef_tor_proxy_settings_present` | `true` | Scaffold present |
| `cef_tor_proxy_settings_state` | `blocked_until_tor_ready` | Live apply blocked until Tor readiness |
| `cef_tor_proxy_settings_mode` | `localhost_socks5_planned` | Intended loopback SOCKS5 endpoint only |
| `cef_tor_proxy_settings_enforcement_mode` | `locked_scaffold` | Not live enforcement |
| `cef_tor_proxy_settings_planned` | `true` | Proxy settings planned but not applied |
| `cef_tor_proxy_live_apply_enabled` | `false` | No live CefInitialize proxy flags |
| `cef_tor_proxy_requires_tor_readiness` | `true` | Tor readiness required before apply |
| `cef_tor_proxy_no_clearnet_fallback` | `true` | No direct clearnet fallback |
| `cef_tor_proxy_external_browsing_blocked_until_ready` | `true` | External browsing remains blocked |
| `cef_tor_proxy_bypass_list_empty` | `true` | No proxy bypass rules |
| `cef_tor_proxy_dns_leak_warning_present` | `true` | DNS leak risk documented for manual validation |
| `cef_tor_proxy_socks_host` | `127.0.0.1` | Inert loopback host label (not connected) |
| `cef_tor_proxy_socks_port` | `9050` | Inert default Tor SOCKS port label |
| `cef_tor_proxy_scheme` | `socks5` | Intended proxy scheme |
| `cef_tor_proxy_handler_hook_wired` | `false` | CefInitialize proxy hook not registered |

Reserved state enum values `not_configured`, `planned`, `blocked_until_tor_ready`, `apply_when_ready`, and inactive `allow_private_alpha_manual_override` exist. Reserved mode enum values `disabled`, `localhost_socks5_planned`, `localhost_socks5_apply_when_ready`, and `unknown` exist.

**Tor is not launched, no connection to Tor is attempted, and CEF Tor proxy settings are not live-applied by default.** No clearnet fallback, no proxy bypass rules, and external browsing remains disabled/deferred. DNS leak risk must be manually validated later. This does not prove anonymity or public release readiness. Manual validation required.

## Tor-Readiness Gated Runtime (`feature/tor-readiness-gated-runtime-scaffold`)

Rust API: `ltor_tor::plan_tor_readiness_gated_runtime()` (`crates/ltor-tor/src/readiness_gate.rs`).

C++ API: `ltor_cef::build_cef_tor_readiness_gate_summary()` (`apps/desktop/cef/src/cef_tor_readiness_gate.cpp`).

Session API: `BrowserSession::cef_tor_readiness_gate_diagnostics()`, `BrowserSession::tor_readiness_gated_runtime_diagnostics()`.

| Field | Default | Meaning |
|-------|---------|---------|
| `cef_tor_readiness_gate_present` | `true` | Scaffold present |
| `cef_tor_readiness_gate_enforcement_mode` | `locked_scaffold` | Not live enforcement |
| `tor_readiness_gate_enabled` | `true` | Gate active as diagnostics |
| `tor_readiness_required_for_cef_proxy` | `true` | CEF proxy apply requires Tor readiness |
| `tor_readiness_required_for_external_browsing` | `true` | External browsing requires Tor readiness |
| `tor_readiness_current_state` | `not_ready` | Passive scaffold state (not verified) |
| `cef_proxy_apply_blocked_until_tor_ready` | `true` | Live CEF proxy apply blocked |
| `external_navigation_blocked_until_tor_ready` | `true` | External navigation blocked |
| `direct_clearnet_fallback_allowed` | `false` | No direct clearnet fallback |
| `proxy_bypass_allowed` | `false` | No proxy bypass rules |
| `network_validation_performed` | `false` | No DNS/network validation in CI |
| `manual_validation_required` | `true` | Manual validation required later |
| `cef_tor_readiness_gate_handler_hook_wired` | `false` | Runtime gate hook not registered |

Reserved state enum values `unknown`, `not_ready`, `ready`, `blocked_until_ready`, and `manual_validation_required` exist. Reserved decision enum values `deny`, `block`, `allow_when_tor_ready`, and inactive `allow_private_alpha_manual_override` exist.

Connects CEF Tor proxy settings diagnostics to Tor readiness gating without live apply or external browsing unlock.

**Tor is not launched, no connection to Tor is attempted, CEF proxy settings are not live-applied, and external browsing remains blocked by default.** This does not prove anonymity or public release readiness. Manual validation required.

## Opt-In Local Tor Launch (`feature/tor-runtime-opt-in-local-launch-scaffold`)

Rust API: `ltor_tor::plan_tor_opt_in_local_launch()` (`crates/ltor-tor/src/opt_in_launch.rs`).

Complements existing launch planning in `ltor_tor::runtime` (`build_launch_plan`, `LTOR_RUN_TOR_RUNTIME_TESTS=1`).

C++ API: `ltor_cef::build_cef_tor_opt_in_launch_summary()` (`apps/desktop/cef/src/cef_tor_opt_in_launch.cpp`).

Session API: `BrowserSession::cef_tor_opt_in_launch_diagnostics()`, `BrowserSession::tor_opt_in_local_launch_diagnostics()`.

| Field | Default | Meaning |
|-------|---------|---------|
| `tor_local_launch_scaffold_enabled` | `true` | Scaffold present |
| `tor_local_launch_enabled_by_default` | `false` | No auto-launch |
| `tor_local_launch_requires_explicit_opt_in` | `true` | Requires `LTOR_RUN_TOR_RUNTIME_TESTS=1` later |
| `tor_local_launch_manual_validation_only` | `true` | Private-alpha manual validation only |
| `tor_local_launch_state` | `launch_blocked_by_default` | Launch blocked in default runtime |
| `tor_binary_bundled` | `false` | No bundled Tor binary |
| `tor_binary_path_configured` | `false` | No binary path required by default |
| `tor_spawn_attempted` | `false` | No Tor spawn in CI/default runtime |
| `tor_process_supervision_live` | `false` | No live process supervision |
| `tor_control_port_used` | `false` | Control port not used |
| `tor_launch_network_validation_performed` | `false` | No DNS/network validation in CI |
| `tor_launch_unlocks_external_browsing` | `false` | Launch does not unlock browsing |
| `cef_proxy_apply_after_launch` | `false` | CEF proxy not applied after launch |

Reserved state enum values `disabled`, `not_configured`, `opt_in_required`, `planned`, `manual_validation_only`, `launch_blocked_by_default`, and `unknown` exist. Reserved decision enum values `deny`, `block`, `allow_only_with_explicit_private_alpha_opt_in`, and inactive `allow_private_alpha_manual_override` exist.

**Tor is not launched by default, no Tor binary is bundled, and no connection to Tor is attempted in normal validation.** CEF proxy settings remain blocked and external browsing remains locked. Manual validation required later.

## Opt-In Tor Launch Command (`feature/tor-runtime-opt-in-launch-command`)

Rust API: `ltor_tor::plan_tor_opt_in_launch_command()` (`crates/ltor-tor/src/opt_in_launch_command.rs`).

Complements opt-in local launch planning and existing runtime env gates (`LTOR_RUN_TOR_RUNTIME_TESTS=1`, `LTOR_TOR_BINARY=/path/to/tor`).

C++ API: `ltor_cef::build_cef_tor_opt_in_launch_command_summary()` (`apps/desktop/cef/src/cef_tor_opt_in_launch_command.cpp`).

Session API: `BrowserSession::cef_tor_opt_in_launch_command_diagnostics()`, `BrowserSession::tor_opt_in_launch_command_diagnostics()`.

Prototype check: `./scripts/ltor-prototype.sh tor-runtime-opt-in-launch-command-check` (diagnostics only; does not spawn Tor or make network calls).

| Field | Default | Meaning |
|-------|---------|---------|
| `tor_opt_in_launch_command_scaffold_enabled` | `true` | Command planning scaffold present |
| `tor_opt_in_launch_command_enabled_by_default` | `false` | No auto-launch command |
| `tor_opt_in_launch_requires_explicit_env` | `true` | Requires `LTOR_RUN_TOR_RUNTIME_TESTS=1` for future manual validation |
| `tor_opt_in_launch_requires_binary_path` | `true` | Future manual validation expects `LTOR_TOR_BINARY` when enabled |
| `tor_opt_in_launch_command_state` | `launch_blocked_by_default` | Command blocked in default runtime |
| `tor_opt_in_launch_binary_bundled` | `false` | No bundled Tor binary |
| `tor_opt_in_launch_spawn_attempted` | `false` | No Tor spawn in CI/default runtime |
| `tor_opt_in_launch_connect_attempted` | `false` | No connection to Tor in normal validation |
| `tor_opt_in_launch_control_port_used` | `false` | Control port not used |
| `tor_opt_in_launch_network_validation_performed` | `false` | No DNS/network validation in CI |
| `tor_opt_in_launch_unlocks_external_browsing` | `false` | Command does not unlock browsing |
| `tor_opt_in_launch_applies_cef_proxy` | `false` | CEF proxy not applied by command scaffold |

Reserved state enum values `disabled`, `not_configured`, `explicit_opt_in_required`, `manual_validation_only`, `command_planned`, `launch_blocked_by_default`, and `unknown` exist. Reserved decision enum values `deny`, `block`, `allow_only_with_explicit_private_alpha_opt_in`, and inactive `allow_private_alpha_manual_override` exist.

**Tor launch command is scaffold/planning/check only, disabled by default, and requires explicit private-alpha manual opt-in later.** No Tor binary is bundled, Tor is not spawned in CI/default runtime, CEF proxy settings remain blocked, and external browsing remains locked. Does not guarantee anonymity. Not production or high-risk browsing ready.

## Tor Runtime Manual Validation Plan (`feature/tor-runtime-manual-validation-plan`)

Document: [tor-runtime-manual-validation-plan.md](tor-runtime-manual-validation-plan.md)

Rust API: `ltor_tor::plan_tor_runtime_manual_validation()` (`crates/ltor-tor/src/manual_validation_plan.rs`).

Session API: `BrowserSession::tor_runtime_manual_validation_plan_diagnostics()`.

Prototype check: `./scripts/ltor-prototype.sh tor-runtime-manual-validation-plan-check` (docs/diagnostics only; does not spawn Tor, connect, apply CEF proxy, or unlock browsing).

| Field | Default | Meaning |
|-------|---------|---------|
| `tor_manual_validation_plan_enabled` | `true` | Plan scaffold present |
| `tor_manual_validation_plan_phase` | `documented_only` | Labels/docs only in default runtime |
| `tor_manual_validation_required` | `true` | Manual private-alpha pass required later |
| `tor_binary_bundled` | `false` | No bundled Tor |
| `tor_spawn_in_default_runtime` | `false` | No Tor spawn in CI/default runtime |
| `tor_connect_attempted` | `false` | No connection in normal validation |
| `tor_control_port_used` | `false` | Control port not used |
| `network_validation_performed` | `false` | No network tests in CI |
| `dns_leak_validation_deferred` | `true` | DNS/leak checklist deferred |
| `cef_proxy_live_apply_enabled` | `false` | CEF proxy not live-applied |
| `external_browsing_unlocked` | `false` | External browsing remains locked |
| `direct_clearnet_fallback_allowed` | `false` | No clearnet fallback |
| `proxy_bypass_allowed` | `false` | No proxy bypass rules |

**This branch is docs/diagnostics/check-only.** Does not guarantee anonymity. Manual validation required. Not production ready.

## Tor Runtime Readiness Status (`feature/tor-runtime-readiness-status-command`)

Document: [tor-runtime-readiness-status.md](tor-runtime-readiness-status.md)

Rust API: `ltor_tor::plan_tor_runtime_readiness_status()` (`crates/ltor-tor/src/readiness_status.rs`).

Session API: `BrowserSession::tor_runtime_readiness_status_diagnostics()`.

Prototype check: `./scripts/ltor-prototype.sh tor-runtime-readiness-status-check` (diagnostics only; does not spawn Tor, connect, apply CEF proxy, unlock browsing, or run DNS/leak tests).

| Field | Default | Meaning |
|-------|---------|---------|
| `tor_readiness_status_command_enabled` | `true` | Status command scaffold present |
| `tor_readiness_status_command_diagnostics_only` | `true` | Labels only; no live readiness claim |
| `tor_readiness_status_current_state` | `manual_validation_required` / `blocked_until_ready` | Planned status label |
| `tor_readiness_gate_enabled` | `true` | Readiness gate active as diagnostics |
| `cef_proxy_apply_blocked_until_tor_ready` | `true` | CEF proxy apply blocked |
| `external_browsing_blocked_until_tor_ready` | `true` | External browsing blocked |
| `tor_opt_in_launch_disabled_by_default` | `true` | Opt-in local launch disabled |
| `tor_opt_in_launch_command_disabled_by_default` | `true` | Launch command disabled |
| `tor_spawn_attempted` | `false` | No Tor spawn in CI/default runtime |
| `tor_connect_attempted` | `false` | No connection in normal validation |
| `tor_control_port_used` | `false` | Control port not used |
| `network_validation_performed` | `false` | No network validation in CI |
| `dns_leak_test_performed` | `false` | No DNS/leak tests |

**Diagnostics/check-only.** Does not guarantee anonymity. Manual validation required. Not production ready.

## CEF Proxy-Apply Readiness Guard (`feature/cef-proxy-apply-readiness-guard-scaffold`)

Document: [cef-proxy-apply-readiness-guard.md](cef-proxy-apply-readiness-guard.md)

Rust API: `ltor_tor::plan_cef_proxy_apply_readiness_guard()` (`crates/ltor-tor/src/proxy_apply_readiness_guard.rs`).

C++ API: `ltor_cef::build_cef_proxy_apply_readiness_guard_summary()` (`apps/desktop/cef/src/cef_proxy_apply_readiness_guard.cpp`).

Session API: `BrowserSession::cef_proxy_apply_readiness_guard_diagnostics()`.

Prototype check: `./scripts/ltor-prototype.sh cef-proxy-apply-readiness-guard-check` (scaffold/check only; does not apply live CEF proxy, spawn Tor, connect, unlock browsing, or run DNS/leak tests).

| Field | Default | Meaning |
|-------|---------|---------|
| `cef_proxy_apply_guard_enabled` | `true` | Guard scaffold present |
| `cef_proxy_apply_requested` | `true` | Proxy apply planned (not live) |
| `cef_proxy_apply_live_enabled_by_default` | `false` | No live apply in default runtime |
| `cef_proxy_apply_requires_tor_readiness` | `true` | Tor readiness required before apply |
| `cef_proxy_apply_current_state` | `blocked_until_tor_ready` | Apply blocked until Tor ready |
| `cef_proxy_apply_performed` | `false` | No proxy apply performed |
| `cef_proxy_apply_unlocks_external_browsing` | `false` | Proxy apply does not unlock browsing |
| `cef_proxy_apply_direct_clearnet_fallback_allowed` | `false` | No clearnet fallback |
| `cef_proxy_apply_proxy_bypass_allowed` | `false` | No proxy bypass rules |

**Scaffold/check-only.** Live CEF proxy settings are not applied. Does not guarantee anonymity. Manual validation required. Not production ready.

## CEF Proxy-Apply Dry-Run Report (`feature/cef-proxy-apply-dry-run-report`)

Document: [cef-proxy-apply-dry-run-report.md](cef-proxy-apply-dry-run-report.md)

Rust API: `ltor_tor::plan_cef_proxy_apply_dry_run_report()` (`crates/ltor-tor/src/proxy_apply_dry_run_report.rs`).

C++ API: `ltor_cef::build_cef_proxy_apply_dry_run_report_summary()` (`apps/desktop/cef/src/cef_proxy_apply_dry_run_report.cpp`).

Session API: `BrowserSession::cef_proxy_apply_dry_run_report_diagnostics()`.

Prototype check: `./scripts/ltor-prototype.sh cef-proxy-apply-dry-run-report-check` (scaffold/check only; reports planned future CEF proxy settings; does not apply live CEF proxy, spawn Tor, connect, unlock browsing, or run DNS/leak tests).

| Field | Default | Meaning |
|-------|---------|---------|
| `cef_proxy_apply_dry_run_report_enabled` | `true` | Dry-run report scaffold present |
| `cef_proxy_apply_dry_run_only` | `true` | Report only; no live apply |
| `cef_proxy_apply_planned` | `true` | Proxy apply planned (not performed) |
| `cef_proxy_apply_performed` | `false` | No proxy apply performed |
| `cef_proxy_apply_requires_tor_readiness` | `true` | Tor readiness required before apply |
| `cef_proxy_apply_current_state` | `dry_run_only` | Dry-run report state |
| `cef_proxy_apply_future_mode` | `localhost_socks5_planned` | Future proxy mode label |
| `cef_proxy_apply_future_bypass_list_empty` | `true` | Bypass list empty |
| `cef_proxy_apply_direct_clearnet_fallback_allowed` | `false` | No clearnet fallback |
| `cef_proxy_apply_unlocks_external_browsing` | `false` | Dry-run does not unlock browsing |
| `cef_proxy_apply_dns_leak_warning_present` | `true` | DNS leak warning documented |
| `cef_proxy_apply_network_validation_performed` | `false` | No network validation in CI |

**Scaffold/check-only.** Planned future CEF proxy settings are reported but not applied. Does not guarantee anonymity. Manual validation required. Not production ready.

## CEF Proxy-Apply Opt-In/Manual Path (`feature/cef-proxy-apply-opt-in-manual-path`)

Document: [cef-proxy-apply-opt-in-manual-path.md](cef-proxy-apply-opt-in-manual-path.md)

Rust API: `ltor_tor::plan_cef_proxy_apply_opt_in_manual_path()` (`crates/ltor-tor/src/proxy_apply_opt_in_manual_path.rs`).

C++ API: `ltor_cef::build_cef_proxy_apply_opt_in_manual_path_summary()` (`apps/desktop/cef/src/cef_proxy_apply_opt_in_manual_path.cpp`).

Session API: `BrowserSession::cef_proxy_apply_opt_in_manual_path_diagnostics()`.

Prototype check: `./scripts/ltor-prototype.sh cef-proxy-apply-opt-in-manual-path-check` (scaffold/check only; models future opt-in/manual apply path; does not apply live CEF proxy, call mutation APIs, spawn Tor, connect, unlock browsing, or run DNS/leak tests).

| Field | Default | Meaning |
|-------|---------|---------|
| `cef_proxy_apply_opt_in_manual_path_enabled` | `true` | Opt-in/manual path scaffold present |
| `cef_proxy_apply_opt_in_manual_path_enabled_by_default` | `false` | Disabled in default runtime |
| `cef_proxy_apply_opt_in_required` | `true` | Explicit private-alpha opt-in required |
| `cef_proxy_apply_requires_tor_readiness` | `true` | Tor readiness required before apply |
| `cef_proxy_apply_requires_dry_run_report` | `true` | Dry-run report must be reviewed first |
| `cef_proxy_apply_current_state` | `explicit_opt_in_required` | Opt-in/manual path state |
| `cef_proxy_apply_performed` | `false` | No proxy apply performed |
| `cef_proxy_apply_live_mutation_api_called` | `false` | No live CEF proxy mutation APIs called |
| `cef_proxy_apply_unlocks_external_browsing` | `false` | Path does not unlock browsing |
| `cef_proxy_apply_direct_clearnet_fallback_allowed` | `false` | No clearnet fallback |
| `cef_proxy_apply_proxy_bypass_allowed` | `false` | No proxy bypass rules |

**Scaffold/check-only.** Opt-in/manual path is disabled by default. Does not guarantee anonymity. Manual validation required. Not production ready.

## Tor Runtime Local Binary Detection (`feature/tor-runtime-local-binary-detection`)

Document: [tor-runtime-local-binary-detection.md](tor-runtime-local-binary-detection.md)

Rust API: `ltor_tor::plan_tor_runtime_local_binary_detection()` (`crates/ltor-tor/src/local_binary_detection.rs`).

Session API: `BrowserSession::tor_runtime_local_binary_detection_diagnostics()`.

Prototype check: `./scripts/ltor-prototype.sh tor-runtime-local-binary-detection-check` (diagnostics only; labels optional `LTOR_TOR_BINARY` path; does not execute Tor, spawn, connect, apply CEF proxy, unlock browsing, or run DNS/leak tests).

| Field | Default | Meaning |
|-------|---------|---------|
| `tor_local_binary_detection_enabled` | `true` | Detection scaffold present |
| `tor_local_binary_detection_diagnostics_only` | `true` | Labels only; no execution |
| `tor_binary_bundled` | `false` | No bundled Tor binary |
| `tor_binary_path_required_by_default` | `false` | No path required in default runtime |
| `tor_binary_executed` | `false` | Tor binary not executed |
| `tor_spawn_attempted` | `false` | No Tor spawn |
| `tor_connect_attempted` | `false` | No connection attempt |
| `cef_proxy_apply_performed` | `false` | No CEF proxy apply |
| `external_browsing_unlocked` | `false` | External browsing not unlocked |

**Diagnostics/check-only.** Does not guarantee anonymity. Manual validation required. Not production ready.

## Tor Runtime Opt-In Process Supervision (`feature/tor-runtime-opt-in-process-supervision`)

Document: [tor-runtime-opt-in-process-supervision.md](tor-runtime-opt-in-process-supervision.md)

Rust API: `ltor_tor::plan_tor_runtime_opt_in_process_supervision()` (`crates/ltor-tor/src/opt_in_process_supervision.rs`).

Session API: `BrowserSession::tor_runtime_opt_in_process_supervision_diagnostics()`.

Prototype check: `./scripts/ltor-prototype.sh tor-runtime-opt-in-process-supervision-check` (diagnostics only; models future supervised lifecycle; does not spawn Tor, execute Tor, connect, apply CEF proxy, unlock browsing, or run DNS/leak tests).

| Field | Default | Meaning |
|-------|---------|---------|
| `tor_opt_in_process_supervision_enabled` | `true` | Supervision scaffold present |
| `tor_opt_in_process_supervision_enabled_by_default` | `false` | Disabled in default runtime |
| `tor_opt_in_process_supervision_diagnostics_only` | `true` | Labels only; no live supervision |
| `tor_process_spawned` | `false` | No Tor process spawned |
| `tor_process_id_assigned` | `false` | No PID assigned |
| `tor_readiness_derived_from_live_process` | `false` | Readiness not from live process |
| `cef_proxy_apply_performed` | `false` | No CEF proxy apply |
| `external_browsing_unlocked` | `false` | External browsing not unlocked |

**Diagnostics/check-only.** Does not guarantee anonymity. Manual validation required. Not production ready.

## Tor Runtime Readiness From Local Process (`feature/tor-runtime-readiness-from-local-process`)

Document: [tor-runtime-readiness-from-local-process.md](tor-runtime-readiness-from-local-process.md)

Rust API: `ltor_tor::plan_tor_runtime_readiness_from_local_process()` (`crates/ltor-tor/src/readiness_from_local_process.rs`).

Session API: `BrowserSession::tor_runtime_readiness_from_local_process_diagnostics()`.

Prototype check: `./scripts/ltor-prototype.sh tor-runtime-readiness-from-local-process-check` (diagnostics only; models future readiness-from-supervised-process; does not launch Tor, observe live process, parse output, connect, apply CEF proxy, unlock browsing, or run DNS/leak tests).

| Field | Default | Meaning |
|-------|---------|---------|
| `tor_readiness_from_local_process_enabled` | `true` | Readiness scaffold present |
| `tor_readiness_from_local_process_enabled_by_default` | `false` | Disabled/not-live in default runtime |
| `tor_readiness_from_local_process_diagnostics_only` | `true` | Labels only; no live readiness |
| `tor_live_process_observed` | `false` | No live Tor process observed |
| `tor_readiness_label` | `not_ready` | Readiness label (not live) |
| `tor_readiness_derived_from_live_process` | `false` | Readiness not from live process |
| `cef_proxy_apply_unlocked_by_readiness` | `false` | CEF proxy apply not unlocked |
| `external_browsing_unlocked_by_readiness` | `false` | External browsing not unlocked |

**Diagnostics/check-only.** Does not guarantee anonymity. Manual validation required. Not production ready.

## Tor Runtime Opt-In Launch Execution Gate (`feature/tor-runtime-opt-in-launch-execution-gate`)

Document: [tor-runtime-opt-in-launch-execution-gate.md](tor-runtime-opt-in-launch-execution-gate.md)

Rust API: `ltor_tor::plan_tor_runtime_opt_in_launch_execution_gate()` (`crates/ltor-tor/src/opt_in_launch_execution_gate.rs`).

Session API: `BrowserSession::tor_runtime_opt_in_launch_execution_gate_diagnostics()`.

Prototype check: `./scripts/ltor-prototype.sh tor-runtime-opt-in-launch-execution-gate-check` (diagnostics only; models future execution gate; does not launch Tor, execute Tor, spawn, connect, apply CEF proxy, unlock browsing, or run DNS/leak tests).

| Field | Default | Meaning |
|-------|---------|---------|
| `tor_opt_in_launch_execution_gate_enabled` | `true` | Execution gate scaffold present |
| `tor_opt_in_launch_execution_gate_enabled_by_default` | `false` | Disabled in default runtime |
| `tor_opt_in_launch_execution_gate_diagnostics_only` | `true` | Labels only; no live execution |
| `tor_launch_execution_allowed_by_default` | `false` | Execution blocked by default |
| `tor_binary_executed` | `false` | Tor binary not executed |
| `tor_process_spawned` | `false` | No Tor process spawned |
| `cef_proxy_apply_performed` | `false` | No CEF proxy apply |
| `external_browsing_unlocked` | `false` | External browsing not unlocked |

**Diagnostics/check-only.** Does not guarantee anonymity. Manual validation required. Not production ready.

## Tor Runtime Manual Launch Dry-Run Report (`feature/tor-runtime-manual-launch-dry-run-report`)

Document: [tor-runtime-manual-launch-dry-run-report.md](tor-runtime-manual-launch-dry-run-report.md)

Rust API: `ltor_tor::plan_tor_runtime_manual_launch_dry_run_report()` (`crates/ltor-tor/src/manual_launch_dry_run_report.rs`).

Session API: `BrowserSession::tor_runtime_manual_launch_dry_run_report_diagnostics()`.

Prototype check: `./scripts/ltor-prototype.sh tor-runtime-manual-launch-dry-run-report-check` (diagnostics only; consolidates launch planning labels; does not launch Tor, execute Tor, spawn, connect, apply CEF proxy, unlock browsing, or run DNS/leak tests).

| Field | Default | Meaning |
|-------|---------|---------|
| `tor_manual_launch_dry_run_report_enabled` | `true` | Dry-run report scaffold present |
| `tor_manual_launch_dry_run_report_enabled_by_default` | `false` | Disabled in default runtime |
| `tor_manual_launch_dry_run_report_diagnostics_only` | `true` | Labels only; no live execution |
| `tor_manual_launch_dry_run_completed` | `true` | Dry-run labels generated |
| `tor_manual_launch_execution_performed` | `false` | No live execution |
| `cef_proxy_apply_locked_until_tor_ready` | `true` | CEF proxy apply remains locked |
| `external_browsing_locked_until_tor_ready` | `true` | External browsing remains locked |
| `dns_leak_warning_present` | `true` | DNS leak/manual validation warning |

**Diagnostics/check-only.** Does not guarantee anonymity. Manual validation required. Not production ready.

## Tor Runtime Manual Launch Opt-In Wire-Up (`feature/tor-runtime-manual-launch-opt-in-wire-up`)

Document: [tor-runtime-manual-launch-opt-in-wire-up.md](tor-runtime-manual-launch-opt-in-wire-up.md)

Rust API: `ltor_tor::plan_tor_runtime_manual_launch_opt_in_wire_up()` (`crates/ltor-tor/src/manual_launch_opt_in_wire_up.rs`).

Session API: `BrowserSession::tor_runtime_manual_launch_opt_in_wire_up_diagnostics()`.

Prototype check: `./scripts/ltor-prototype.sh tor-runtime-manual-launch-opt-in-wire-up-check` (diagnostics only; wires launch planning gates; does not launch Tor, execute Tor, spawn, connect, apply CEF proxy, unlock browsing, or run DNS/leak tests).

| Field | Default | Meaning |
|-------|---------|---------|
| `tor_manual_launch_opt_in_wire_up_enabled` | `true` | Wire-up scaffold present |
| `tor_manual_launch_opt_in_wire_up_enabled_by_default` | `false` | Disabled in default runtime |
| `tor_manual_launch_opt_in_wire_up_diagnostics_only` | `true` | Labels only; no live execution |
| `tor_manual_launch_binary_detection_connected` | `true` | Binary detection wired |
| `tor_manual_launch_dry_run_report_connected` | `true` | Dry-run report wired |
| `tor_manual_launch_execution_performed` | `false` | No live execution |
| `cef_proxy_apply_locked_until_tor_ready` | `true` | CEF proxy apply remains locked |
| `external_browsing_locked_until_tor_ready` | `true` | External browsing remains locked |

**Diagnostics/check-only.** Does not guarantee anonymity. Manual validation required. Not production ready.

## Tor Runtime Private-Alpha Launch Plan Review (`feature/tor-runtime-private-alpha-launch-plan-review`)

Document: [tor-runtime-private-alpha-launch-plan-review.md](tor-runtime-private-alpha-launch-plan-review.md)

Rust API: `ltor_tor::plan_tor_runtime_private_alpha_launch_plan_review()` (`crates/ltor-tor/src/private_alpha_launch_plan_review.rs`).

Session API: `BrowserSession::tor_runtime_private_alpha_launch_plan_review_diagnostics()`.

Prototype check: `./scripts/ltor-prototype.sh tor-runtime-private-alpha-launch-plan-review-check` (diagnostics only; reviews all launch gates; does not launch Tor, execute Tor, spawn, connect, apply CEF proxy, unlock browsing, or run DNS/leak tests).

| Field | Default | Meaning |
|-------|---------|---------|
| `tor_private_alpha_launch_plan_review_enabled` | `true` | Review checkpoint present |
| `tor_private_alpha_launch_plan_review_enabled_by_default` | `false` | Disabled in default runtime |
| `tor_private_alpha_all_launch_gates_present` | `true` | All manual launch gates reviewed |
| `tor_private_alpha_next_step_recommendation` | `manual_validation_review_required` | Conservative next-step label |
| `tor_private_alpha_live_execution_performed` | `false` | No live execution |
| `cef_proxy_apply_locked_until_tor_ready` | `true` | CEF proxy apply remains locked |
| `external_browsing_locked_until_tor_ready` | `true` | External browsing remains locked |

**Diagnostics/check-only.** Does not guarantee anonymity. Manual validation required. Not production ready. No live Tor launch on this branch.

## Tor Runtime Private-Alpha Local Execution Design (`feature/tor-runtime-private-alpha-local-execution-design`)

Document: [tor-runtime-private-alpha-local-execution-design.md](tor-runtime-private-alpha-local-execution-design.md)

Rust API: `ltor_tor::plan_tor_runtime_private_alpha_local_execution_design()` (`crates/ltor-tor/src/private_alpha_local_execution_design.rs`).

Session API: `BrowserSession::tor_runtime_private_alpha_local_execution_design_diagnostics()`.

Prototype check: `./scripts/ltor-prototype.sh tor-runtime-private-alpha-local-execution-design-check` (diagnostics only; documents local execution design; does not launch Tor, execute Tor, spawn, connect, apply CEF proxy, unlock browsing, or run DNS/leak tests).

| Field | Default | Meaning |
|-------|---------|---------|
| `tor_private_alpha_local_execution_design_enabled` | `true` | Design checkpoint present |
| `tor_private_alpha_local_execution_design_enabled_by_default` | `false` | Disabled in default runtime |
| `tor_private_alpha_local_execution_design_diagnostics_only` | `true` | Docs/check-only |
| `tor_private_alpha_local_execution_design_prerequisites_documented` | `true` | Prerequisites documented |
| `next_step_recommendation` | `manual_validation_review_required` | Conservative next-step label |
| `tor_private_alpha_live_execution_performed` | `false` | No live execution |
| `cef_proxy_apply_performed` | `false` | CEF proxy apply not performed |
| `external_browsing_unlocked` | `false` | External browsing remains locked |

**Diagnostics/check-only.** Does not guarantee anonymity. Manual validation required. Not production ready. No live Tor execution on this branch.

## Tor Runtime Private-Alpha Local Execution Gate (`feature/tor-runtime-private-alpha-local-execution-gate`)

Document: [tor-runtime-private-alpha-local-execution-gate.md](tor-runtime-private-alpha-local-execution-gate.md)

Rust API: `ltor_tor::plan_tor_runtime_private_alpha_local_execution_gate()` (`crates/ltor-tor/src/private_alpha_local_execution_gate.rs`).

Session API: `BrowserSession::tor_runtime_private_alpha_local_execution_gate_diagnostics()`.

Prototype check: `./scripts/ltor-prototype.sh tor-runtime-private-alpha-local-execution-gate-check` (diagnostics only; final gate before live local execution; does not launch Tor, execute Tor, spawn, connect, apply CEF proxy, unlock browsing, or run DNS/leak tests).

| Field | Default | Meaning |
|-------|---------|---------|
| `tor_private_alpha_local_execution_gate_enabled` | `true` | Gate checkpoint present |
| `tor_private_alpha_local_execution_gate_enabled_by_default` | `false` | Disabled in default runtime |
| `tor_private_alpha_local_execution_gate_requires_design_review` | `true` | Design must be reviewed first |
| `tor_private_alpha_local_execution_allowed_by_default` | `false` | Execution blocked by default |
| `tor_private_alpha_local_execution_performed` | `false` | No live execution |
| `cef_proxy_apply_performed` | `false` | CEF proxy apply not performed |
| `external_browsing_unlocked` | `false` | External browsing remains locked |

**Diagnostics/check-only.** Does not guarantee anonymity. Manual validation required. Not production ready. No live Tor execution on this branch.

## Tor Runtime Private-Alpha Local Spawn Dry-Run (`feature/tor-runtime-private-alpha-local-spawn-dry-run`)

Document: [tor-runtime-private-alpha-local-spawn-dry-run.md](tor-runtime-private-alpha-local-spawn-dry-run.md)

Rust API: `ltor_tor::plan_tor_runtime_private_alpha_local_spawn_dry_run()` (`crates/ltor-tor/src/private_alpha_local_spawn_dry_run.rs`).

Session API: `BrowserSession::tor_runtime_private_alpha_local_spawn_dry_run_diagnostics()`.

Prototype check: `./scripts/ltor-prototype.sh tor-runtime-private-alpha-local-spawn-dry-run-check` (diagnostics only; spawn dry-run labels; does not launch Tor, execute Tor, spawn, connect, apply CEF proxy, unlock browsing, or run DNS/leak tests).

| Field | Default | Meaning |
|-------|---------|---------|
| `tor_private_alpha_local_spawn_dry_run_enabled` | `true` | Dry-run checkpoint present |
| `tor_private_alpha_local_spawn_dry_run_enabled_by_default` | `false` | Disabled in default runtime |
| `tor_private_alpha_local_spawn_planned_executable_label` | `not_planned` | Label-only; no raw path |
| `tor_private_alpha_local_spawn_raw_path_exposed` | `false` | No private paths in diagnostics |
| `tor_process_spawned` | `false` | No spawn |
| `cef_proxy_apply_performed` | `false` | CEF proxy apply not performed |
| `external_browsing_unlocked` | `false` | External browsing remains locked |

**Diagnostics/check-only.** Does not guarantee anonymity. Manual validation required. Not production ready. No Tor spawn on this branch.

## Tor Runtime Private-Alpha Local Spawn Opt-In Implementation (`feature/tor-runtime-private-alpha-local-spawn-opt-in-implementation`)

Document: [tor-runtime-private-alpha-local-spawn-opt-in-implementation.md](tor-runtime-private-alpha-local-spawn-opt-in-implementation.md)

Rust API: `ltor_tor::plan_tor_runtime_private_alpha_local_spawn_opt_in_implementation()` (`crates/ltor-tor/src/private_alpha_local_spawn_opt_in_implementation.rs`).

Session API: `BrowserSession::tor_runtime_private_alpha_local_spawn_opt_in_implementation_diagnostics()`.

Prototype check: `./scripts/ltor-prototype.sh tor-runtime-private-alpha-local-spawn-opt-in-implementation-check` (diagnostics only; implementation boundary; does not launch Tor, execute Tor, spawn, connect, apply CEF proxy, unlock browsing, or run DNS/leak tests).

| Field | Default | Meaning |
|-------|---------|---------|
| `tor_private_alpha_local_spawn_opt_in_implementation_enabled` | `true` | Implementation boundary present |
| `tor_private_alpha_local_spawn_opt_in_implementation_enabled_by_default` | `false` | Disabled in default runtime |
| `tor_private_alpha_local_spawn_opt_in_inert_in_ci` | `true` | Inert in CI |
| `tor_private_alpha_local_spawn_live_capability_reachable_by_default` | `false` | Live spawn unreachable by default |
| `tor_process_spawned` | `false` | No spawn |
| `cef_proxy_apply_performed` | `false` | CEF proxy apply not performed |
| `external_browsing_unlocked` | `false` | External browsing remains locked |

**Diagnostics/check-only.** Does not guarantee anonymity. Manual validation required. Not production ready. No Tor spawn in default runtime or CI.

## Tor Runtime Private-Alpha Local Spawn Manual Command (`feature/tor-runtime-private-alpha-local-spawn-manual-command`)

Document: [tor-runtime-private-alpha-local-spawn-manual-command.md](tor-runtime-private-alpha-local-spawn-manual-command.md)

Rust API: `ltor_tor::plan_tor_runtime_private_alpha_local_spawn_manual_command()` (`crates/ltor-tor/src/private_alpha_local_spawn_manual_command.rs`).

Session API: `BrowserSession::tor_runtime_private_alpha_local_spawn_manual_command_diagnostics()`.

Prototype check: `./scripts/ltor-prototype.sh tor-runtime-private-alpha-local-spawn-manual-command-check` (diagnostics only; manual command/planning labels; does not launch Tor, execute Tor, spawn, connect, apply CEF proxy, unlock browsing, or run DNS/leak tests).

| Field | Default | Meaning |
|-------|---------|---------|
| `tor_private_alpha_local_spawn_manual_command_enabled` | `true` | Manual command scaffold present |
| `tor_private_alpha_local_spawn_manual_command_enabled_by_default` | `false` | Disabled in default runtime |
| `tor_private_alpha_local_spawn_manual_command_blocked_by_default` | `true` | Command blocked by default |
| `tor_private_alpha_local_spawn_live_capability_reachable_by_default` | `false` | Live spawn unreachable by default |
| `tor_process_spawned` | `false` | No spawn |
| `cef_proxy_apply_performed` | `false` | CEF proxy apply not performed |
| `external_browsing_unlocked` | `false` | External browsing remains locked |

**Diagnostics/check-only.** Does not guarantee anonymity. Manual validation required. Not production ready. No Tor spawn in default runtime or CI.

## Tor Runtime Private-Alpha Local Spawn Manual Command Review (`feature/tor-runtime-private-alpha-local-spawn-manual-command-review`)

Document: [tor-runtime-private-alpha-local-spawn-manual-command-review.md](tor-runtime-private-alpha-local-spawn-manual-command-review.md)

Rust API: `ltor_tor::plan_tor_runtime_private_alpha_local_spawn_manual_command_review()` (`crates/ltor-tor/src/private_alpha_local_spawn_manual_command_review.rs`).

Session API: `BrowserSession::tor_runtime_private_alpha_local_spawn_manual_command_review_diagnostics()`.

Prototype check: `./scripts/ltor-prototype.sh tor-runtime-private-alpha-local-spawn-manual-command-review-check` (diagnostics only; reviews manual command + upstream prerequisites; does not launch Tor, execute Tor, spawn, connect, apply CEF proxy, unlock browsing, or run DNS/leak tests).

| Field | Default | Meaning |
|-------|---------|---------|
| `tor_private_alpha_local_spawn_manual_command_review_enabled` | `true` | Manual command review present |
| `tor_private_alpha_local_spawn_manual_command_review_enabled_by_default` | `false` | Disabled in default runtime |
| `tor_private_alpha_local_spawn_manual_command_review_decision` | `not_ready_for_live_spawn` | Conservative next-step decision |
| `tor_private_alpha_local_spawn_manual_command_blocked_by_default` | `true` | Command remains blocked |
| `tor_private_alpha_local_spawn_live_capability_reachable_by_default` | `false` | Live spawn unreachable by default |
| `tor_process_spawned` | `false` | No spawn |
| `cef_proxy_apply_performed` | `false` | CEF proxy apply not performed |
| `external_browsing_unlocked` | `false` | External browsing remains locked |

**Diagnostics/check-only.** Does not guarantee anonymity. Manual validation required. Not production ready. No Tor spawn in default runtime or CI.

## Tor Runtime Private-Alpha Local Spawn Preflight Checks (`feature/tor-runtime-private-alpha-local-spawn-preflight-checks`)

Document: [tor-runtime-private-alpha-local-spawn-preflight-checks.md](tor-runtime-private-alpha-local-spawn-preflight-checks.md)

Rust API: `ltor_tor::plan_tor_runtime_private_alpha_local_spawn_preflight_checks()` (`crates/ltor-tor/src/private_alpha_local_spawn_preflight_checks.rs`).

Session API: `BrowserSession::tor_runtime_private_alpha_local_spawn_preflight_checks_diagnostics()`.

Prototype check: `./scripts/ltor-prototype.sh tor-runtime-private-alpha-local-spawn-preflight-checks-check` (diagnostics only; preflight review of manual command + upstream prerequisites; does not launch Tor, execute Tor, spawn, connect, apply CEF proxy, unlock browsing, or run DNS/leak tests).

| Field | Default | Meaning |
|-------|---------|---------|
| `tor_private_alpha_local_spawn_preflight_checks_enabled` | `true` | Preflight checks present |
| `tor_private_alpha_local_spawn_preflight_checks_enabled_by_default` | `false` | Disabled in default runtime |
| `tor_private_alpha_local_spawn_preflight_checks_decision` | `not_ready_for_live_spawn` | Conservative decision |
| `tor_private_alpha_local_spawn_future_branch_recommendation` | `manual_validation_required` | Future branch still requires review |
| `tor_private_alpha_local_spawn_manual_command_blocked_by_default` | `true` | Command remains blocked |
| `tor_private_alpha_local_spawn_live_capability_reachable_by_default` | `false` | Live spawn unreachable by default |
| `tor_process_spawned` | `false` | No spawn |
| `cef_proxy_apply_performed` | `false` | CEF proxy apply not performed |
| `external_browsing_unlocked` | `false` | External browsing remains locked |

**Diagnostics/check-only.** Does not guarantee anonymity. Manual validation required. Not production ready. No Tor spawn in default runtime or CI.

## Tor Runtime Private-Alpha Local Spawn Live-Guard Review (`feature/tor-runtime-private-alpha-local-spawn-live-guard-review`)

Document: [tor-runtime-private-alpha-local-spawn-live-guard-review.md](tor-runtime-private-alpha-local-spawn-live-guard-review.md)

Rust API: `ltor_tor::plan_tor_runtime_private_alpha_local_spawn_live_guard_review()` (`crates/ltor-tor/src/private_alpha_local_spawn_live_guard_review.rs`).

Session API: `BrowserSession::tor_runtime_private_alpha_local_spawn_live_guard_review_diagnostics()`.

Prototype check: `./scripts/ltor-prototype.sh tor-runtime-private-alpha-local-spawn-live-guard-review-check` (diagnostics only; live-guard review of preflight + upstream prerequisites; does not launch Tor, execute Tor, spawn, connect, apply CEF proxy, unlock browsing, or run DNS/leak tests).

| Field | Default | Meaning |
|-------|---------|---------|
| `tor_private_alpha_local_spawn_live_guard_review_enabled` | `true` | Live-guard review present |
| `tor_private_alpha_local_spawn_live_guard_review_enabled_by_default` | `false` | Disabled in default runtime |
| `tor_private_alpha_local_spawn_live_guard_review_decision` | `not_ready_for_live_spawn` | Conservative decision |
| `tor_private_alpha_local_spawn_live_guard_blocks_spawn_by_default` | `true` | Live guard blocks spawn |
| `tor_private_alpha_local_spawn_future_branch_recommendation` | `manual_validation_required` | Future branch still requires review |
| `tor_private_alpha_local_spawn_manual_command_blocked_by_default` | `true` | Command remains blocked |
| `tor_private_alpha_local_spawn_live_capability_reachable_by_default` | `false` | Live spawn unreachable by default |
| `tor_process_spawned` | `false` | No spawn |
| `cef_proxy_apply_performed` | `false` | CEF proxy apply not performed |
| `external_browsing_unlocked` | `false` | External browsing remains locked |

**Diagnostics/check-only.** Does not guarantee anonymity. Manual validation required. Not production ready. No Tor spawn in default runtime or CI.

## Tor Runtime Private-Alpha Local Spawn Final Manual Review (`feature/tor-runtime-private-alpha-local-spawn-final-manual-review`)

Document: [tor-runtime-private-alpha-local-spawn-final-manual-review.md](tor-runtime-private-alpha-local-spawn-final-manual-review.md)

Rust API: `ltor_tor::plan_tor_runtime_private_alpha_local_spawn_final_manual_review()` (`crates/ltor-tor/src/private_alpha_local_spawn_final_manual_review.rs`).

Session API: `BrowserSession::tor_runtime_private_alpha_local_spawn_final_manual_review_diagnostics()`.

Prototype check: `./scripts/ltor-prototype.sh tor-runtime-private-alpha-local-spawn-final-manual-review-check` (diagnostics only; final manual review consolidating live-guard + upstream prerequisites; does not authorize live spawn; does not launch Tor, execute Tor, spawn, connect, apply CEF proxy, unlock browsing, or run DNS/leak tests).

| Field | Default | Meaning |
|-------|---------|---------|
| `tor_private_alpha_local_spawn_final_manual_review_enabled` | `true` | Final manual review present |
| `tor_private_alpha_local_spawn_final_manual_review_enabled_by_default` | `false` | Disabled in default runtime |
| `tor_private_alpha_local_spawn_final_manual_review_decision` | `not_ready_for_live_spawn` | Conservative decision |
| `tor_private_alpha_local_spawn_live_guard_blocks_spawn_by_default` | `true` | Live guard blocks spawn |
| `tor_private_alpha_local_spawn_future_branch_recommendation` | `manual_validation_required` | Future branch still requires review |
| `tor_private_alpha_local_spawn_manual_command_blocked_by_default` | `true` | Command remains blocked |
| `tor_private_alpha_local_spawn_live_capability_reachable_by_default` | `false` | Live spawn unreachable by default |
| `tor_process_spawned` | `false` | No spawn |
| `cef_proxy_apply_performed` | `false` | CEF proxy apply not performed |
| `external_browsing_unlocked` | `false` | External browsing remains locked |

**Diagnostics/check-only.** Does not authorize live spawn. Does not guarantee anonymity. Manual validation required. Not production ready. No Tor spawn in default runtime or CI.

## Tor Runtime Private-Alpha Local Spawn Actual Opt-In Scaffold (`feature/tor-runtime-private-alpha-local-spawn-actual-opt-in-scaffold`)

Document: [tor-runtime-private-alpha-local-spawn-actual-opt-in-scaffold.md](tor-runtime-private-alpha-local-spawn-actual-opt-in-scaffold.md)

Rust API: `ltor_tor::plan_tor_runtime_private_alpha_local_spawn_actual_opt_in_scaffold()` (`crates/ltor-tor/src/private_alpha_local_spawn_actual_opt_in_scaffold.rs`).

Session API: `BrowserSession::tor_runtime_private_alpha_local_spawn_actual_opt_in_scaffold_diagnostics()`.

Prototype check: `./scripts/ltor-prototype.sh tor-runtime-private-alpha-local-spawn-actual-opt-in-scaffold-check` (diagnostics only; actual opt-in scaffold boundary; does not authorize live spawn; does not launch Tor, execute Tor, spawn, connect, apply CEF proxy, unlock browsing, or run DNS/leak tests).

| Field | Default | Meaning |
|-------|---------|---------|
| `tor_private_alpha_local_spawn_actual_opt_in_scaffold_enabled` | `true` | Actual opt-in scaffold present |
| `tor_private_alpha_local_spawn_actual_opt_in_scaffold_enabled_by_default` | `false` | Disabled in default runtime |
| `tor_private_alpha_local_spawn_actual_opt_in_scaffold_decision` | `not_ready_for_live_spawn` | Conservative decision |
| `tor_private_alpha_local_spawn_actual_opt_in_live_path_reachable_by_default` | `false` | Live path unreachable by default |
| `tor_private_alpha_local_spawn_actual_opt_in_live_path_exercised_in_ci` | `false` | Live path not exercised in CI |
| `tor_private_alpha_local_spawn_live_guard_blocks_spawn_by_default` | `true` | Live guard blocks spawn |
| `tor_private_alpha_local_spawn_manual_command_blocked_by_default` | `true` | Command remains blocked |
| `tor_process_spawned` | `false` | No spawn |
| `cef_proxy_apply_performed` | `false` | CEF proxy apply not performed |
| `external_browsing_unlocked` | `false` | External browsing remains locked |

**Diagnostics/check-only.** Does not authorize live spawn. Does not guarantee anonymity. Manual validation required. Not production ready. No Tor spawn in default runtime or CI.

## Tor Runtime Private-Alpha Local Spawn Live Code Review (`feature/tor-runtime-private-alpha-local-spawn-live-code-review`)

Document: [tor-runtime-private-alpha-local-spawn-live-code-review.md](tor-runtime-private-alpha-local-spawn-live-code-review.md)

Rust API: `ltor_tor::plan_tor_runtime_private_alpha_local_spawn_live_code_review()` (`crates/ltor-tor/src/private_alpha_local_spawn_live_code_review.rs`).

Session API: `BrowserSession::tor_runtime_private_alpha_local_spawn_live_code_review_diagnostics()`.

Prototype check: `./scripts/ltor-prototype.sh tor-runtime-private-alpha-local-spawn-live-code-review-check` (diagnostics only; live code review of actual opt-in scaffold + upstream guards; does not authorize live spawn; does not add live code; does not launch Tor, execute Tor, spawn, connect, apply CEF proxy, unlock browsing, or run DNS/leak tests).

| Field | Default | Meaning |
|-------|---------|---------|
| `tor_private_alpha_local_spawn_live_code_review_enabled` | `true` | Live code review present |
| `tor_private_alpha_local_spawn_live_code_review_enabled_by_default` | `false` | Disabled in default runtime |
| `tor_private_alpha_local_spawn_live_code_review_decision` | `not_ready_for_live_spawn` | Conservative decision |
| `tor_private_alpha_local_spawn_live_code_review_authorizes_live_spawn` | `false` | Does not authorize live spawn |
| `tor_private_alpha_local_spawn_live_code_review_live_code_added` | `false` | No live spawn code added |
| `tor_private_alpha_local_spawn_live_guard_blocks_spawn_by_default` | `true` | Live guard blocks spawn |
| `tor_private_alpha_local_spawn_manual_command_blocked_by_default` | `true` | Command remains blocked |
| `tor_process_spawned` | `false` | No spawn |
| `cef_proxy_apply_performed` | `false` | CEF proxy apply not performed |
| `external_browsing_unlocked` | `false` | External browsing remains locked |

**Diagnostics/check-only.** Does not authorize live spawn. Does not add live spawn code. Does not guarantee anonymity. Manual validation required. Not production ready. No Tor spawn in default runtime or CI.

## Tor Runtime Private-Alpha Live Spawn Planning (`feature/tor-runtime-private-alpha-live-spawn-planning`)

Document: [tor-runtime-private-alpha-live-spawn-planning.md](tor-runtime-private-alpha-live-spawn-planning.md)

Rust: `ltor_tor::plan_tor_runtime_private_alpha_live_spawn_planning()`

Session: `BrowserSession::tor_runtime_private_alpha_live_spawn_planning_diagnostics()`

Prototype check: `./scripts/ltor-prototype.sh tor-runtime-private-alpha-live-spawn-planning-check` (diagnostics only; live spawn planning of requirements/failure/rollback; does not authorize live spawn; does not add live code; does not launch Tor, execute Tor, spawn, connect, apply CEF proxy, unlock browsing, or run DNS/leak tests).

| Diagnostic | Default | Meaning |
|------------|---------|---------|
| `tor_private_alpha_live_spawn_planning_enabled` | `true` | Planning checkpoint present |
| `tor_private_alpha_live_spawn_planning_enabled_by_default` | `false` | Disabled in default runtime |
| `tor_private_alpha_live_spawn_planning_decision` | `live_spawn_planning_only` | Planning-only decision |
| `tor_private_alpha_live_spawn_planning_authorizes_live_spawn` | `false` | Does not authorize live spawn |
| `tor_private_alpha_live_spawn_planning_live_code_added` | `false` | No live spawn code added |
| `tor_private_alpha_local_spawn_live_guard_blocks_spawn_by_default` | `true` | Live guard blocks spawn |
| `tor_private_alpha_local_spawn_manual_command_blocked_by_default` | `true` | Command remains blocked |
| `tor_process_spawned` | `false` | No spawn |
| `cef_proxy_apply_performed` | `false` | CEF proxy apply not performed |
| `external_browsing_unlocked` | `false` | External browsing remains locked |

**Diagnostics/check-only.** Plans live spawn only. Does not authorize live spawn. Does not add live spawn code. Manual validation required. No Tor spawn in default runtime or CI.

## Tor Runtime Private-Alpha Live Spawn Implementation Gate (`feature/tor-runtime-private-alpha-live-spawn-implementation-gate`)

Document: [tor-runtime-private-alpha-live-spawn-implementation-gate.md](tor-runtime-private-alpha-live-spawn-implementation-gate.md)

Rust: `ltor_tor::plan_tor_runtime_private_alpha_live_spawn_implementation_gate()`

Session: `BrowserSession::tor_runtime_private_alpha_live_spawn_implementation_gate_diagnostics()`

Prototype check: `./scripts/ltor-prototype.sh tor-runtime-private-alpha-live-spawn-implementation-gate-check` (diagnostics only; final gate before live spawn implementation; does not authorize live spawn; does not add live code; does not launch Tor, execute Tor, spawn, connect, apply CEF proxy, unlock browsing, or run DNS/leak tests).

| Diagnostic | Default | Meaning |
|------------|---------|---------|
| `tor_private_alpha_live_spawn_implementation_gate_enabled` | `true` | Implementation gate checkpoint present |
| `tor_private_alpha_live_spawn_implementation_gate_enabled_by_default` | `false` | Disabled in default runtime |
| `tor_private_alpha_live_spawn_implementation_gate_decision` | `implementation_gate_only` | Gate-only decision |
| `tor_private_alpha_live_spawn_implementation_gate_blocks_spawn_by_default` | `true` | Blocks spawn by default |
| `tor_private_alpha_live_spawn_implementation_gate_authorizes_live_spawn` | `false` | Does not authorize live spawn |
| `tor_private_alpha_live_spawn_implementation_gate_live_code_added` | `false` | No live spawn code added |
| `tor_private_alpha_local_spawn_live_guard_blocks_spawn_by_default` | `true` | Live guard blocks spawn |
| `tor_private_alpha_local_spawn_manual_command_blocked_by_default` | `true` | Command remains blocked |
| `tor_process_spawned` | `false` | No spawn |
| `cef_proxy_apply_performed` | `false` | CEF proxy apply not performed |
| `external_browsing_unlocked` | `false` | External browsing remains locked |

**Diagnostics/check-only.** Gates future live spawn implementation only. Does not authorize live spawn. Does not add live spawn code. Manual validation required. No Tor spawn in default runtime or CI.

## Tor Runtime Private-Alpha Local Process Spawn Opt-In (`feature/tor-runtime-private-alpha-local-process-spawn-opt-in`)

Document: [tor-runtime-private-alpha-local-process-spawn-opt-in.md](tor-runtime-private-alpha-local-process-spawn-opt-in.md)

Rust: `ltor_tor::plan_tor_runtime_private_alpha_local_process_spawn_opt_in()`

Session: `BrowserSession::tor_runtime_private_alpha_local_process_spawn_opt_in_diagnostics()`

Prototype check: `./scripts/ltor-prototype.sh tor-runtime-private-alpha-local-process-spawn-opt-in-check` (diagnostics only; first guarded local process spawn opt-in scaffold; does not authorize browsing; does not launch Tor, execute Tor, spawn, connect, apply CEF proxy, unlock browsing, or run DNS/leak tests).

| Diagnostic | Default | Meaning |
|------------|---------|---------|
| `tor_private_alpha_local_process_spawn_opt_in_enabled` | `true` | Opt-in scaffold present |
| `tor_private_alpha_local_process_spawn_opt_in_enabled_by_default` | `false` | Disabled in default runtime |
| `tor_private_alpha_local_process_spawn_opt_in_decision` | `local_process_spawn_opt_in_scaffold_only` | Scaffold-only decision |
| `tor_private_alpha_local_process_spawn_opt_in_blocked_by_default` | `true` | Spawn blocked by default |
| `tor_private_alpha_local_process_spawn_opt_in_spawn_function_added` | `true` | Structural boundary exists |
| `tor_private_alpha_local_process_spawn_opt_in_spawn_function_called_in_default` | `false` | Not called in default runtime |
| `tor_private_alpha_local_process_spawn_opt_in_spawn_function_called_in_ci` | `false` | Not called in CI |
| `tor_private_alpha_local_process_spawn_opt_in_authorizes_browsing` | `false` | Does not authorize browsing |
| `tor_process_spawned` | `false` | No spawn |
| `cef_proxy_apply_performed` | `false` | CEF proxy apply not performed |
| `external_browsing_unlocked` | `false` | External browsing remains locked |

**Diagnostics-first.** Structural spawn boundary only. Does not perform spawn in default runtime or CI. Manual validation required.

## Tor Runtime Private-Alpha Process Handle Lifecycle (`feature/tor-runtime-private-alpha-process-handle-lifecycle`)

Document: [tor-runtime-private-alpha-process-handle-lifecycle.md](tor-runtime-private-alpha-process-handle-lifecycle.md)

Rust: `ltor_tor::plan_tor_runtime_private_alpha_process_handle_lifecycle()`

Session: `BrowserSession::tor_runtime_private_alpha_process_handle_lifecycle_diagnostics()`

Prototype check: `./scripts/ltor-prototype.sh tor-runtime-private-alpha-process-handle-lifecycle-check` (diagnostics only; models future process handle lifecycle; does not create real handle; does not launch Tor, execute Tor, spawn, connect, apply CEF proxy, unlock browsing, or run DNS/leak tests).

| Diagnostic | Default | Meaning |
|------------|---------|---------|
| `tor_private_alpha_process_handle_lifecycle_enabled` | `true` | Lifecycle scaffold present |
| `tor_private_alpha_process_handle_lifecycle_enabled_by_default` | `false` | Disabled in default runtime |
| `tor_private_alpha_process_handle_lifecycle_decision` | `process_handle_lifecycle_scaffold_only` | Scaffold-only decision |
| `tor_private_alpha_process_handle_lifecycle_blocks_process_ownership_by_default` | `true` | Ownership blocked |
| `tor_private_alpha_process_handle_lifecycle_real_handle_created` | `false` | No real handle |
| `tor_private_alpha_process_handle_lifecycle_restart_path_active` | `false` | No restart path |
| `tor_private_alpha_process_handle_lifecycle_shutdown_path_active` | `false` | No shutdown path |
| `tor_private_alpha_process_handle_lifecycle_kill_path_active` | `false` | No kill path |
| `tor_private_alpha_process_handle_lifecycle_authorizes_browsing` | `false` | Does not authorize browsing |
| `tor_process_spawned` | `false` | No spawn |
| `cef_proxy_apply_performed` | `false` | CEF proxy apply not performed |
| `external_browsing_unlocked` | `false` | External browsing remains locked |

**Diagnostics/check-only.** Models lifecycle only. No real handle. Manual validation required. No Tor spawn in default runtime or CI.

## Tor Runtime Private-Alpha Stdout/Stderr Capture (`feature/tor-runtime-private-alpha-stdout-stderr-capture`)

Document: [tor-runtime-private-alpha-stdout-stderr-capture.md](tor-runtime-private-alpha-stdout-stderr-capture.md)

Rust: `ltor_tor::plan_tor_runtime_private_alpha_stdout_stderr_capture()`

Session: `BrowserSession::tor_runtime_private_alpha_stdout_stderr_capture_diagnostics()`

Prototype check: `./scripts/ltor-prototype.sh tor-runtime-private-alpha-stdout-stderr-capture-check` (diagnostics only; models output capture/redaction; does not stream live output; does not launch Tor, execute Tor, spawn, connect, apply CEF proxy, unlock browsing, or run DNS/leak tests).

| Diagnostic | Default | Meaning |
|------------|---------|---------|
| `tor_private_alpha_stdout_stderr_capture_enabled` | `true` | Capture scaffold present |
| `tor_private_alpha_stdout_stderr_capture_enabled_by_default` | `false` | Disabled in default runtime |
| `tor_private_alpha_stdout_capture_active_by_default` | `false` | Stdout capture inactive |
| `tor_private_alpha_stderr_capture_active_by_default` | `false` | Stderr capture inactive |
| `tor_private_alpha_output_capture_live_stream_attached` | `false` | No live stream |
| `tor_private_alpha_output_capture_raw_output_exposed` | `false` | No raw output exposed |
| `tor_private_alpha_output_capture_sanitized_summary_only` | `true` | Sanitized summaries only |
| `tor_private_alpha_output_capture_authorizes_readiness` | `false` | Does not authorize readiness |
| `tor_private_alpha_output_capture_authorizes_browsing` | `false` | Does not authorize browsing |
| `tor_readiness_derived_from_live_output` | `false` | No readiness from output |
| `tor_process_spawned` | `false` | No spawn |
| `cef_proxy_apply_performed` | `false` | CEF proxy apply not performed |
| `external_browsing_unlocked` | `false` | External browsing remains locked |

**Diagnostics/check-only.** Models output capture and redaction only. No live streaming. Manual validation required. No Tor spawn in default runtime or CI.

## Tor Runtime Private-Alpha Bootstrap Progress Parser (`feature/tor-runtime-private-alpha-bootstrap-progress-parser`)

Document: [tor-runtime-private-alpha-bootstrap-progress-parser.md](tor-runtime-private-alpha-bootstrap-progress-parser.md)

Rust: `ltor_tor::plan_tor_runtime_private_alpha_bootstrap_progress_parser()`

Session: `BrowserSession::tor_runtime_private_alpha_bootstrap_progress_parser_diagnostics()`

Prototype check: `./scripts/ltor-prototype.sh tor-runtime-private-alpha-bootstrap-progress-parser-check` (diagnostics only; parses fake non-live samples only; does not launch Tor, execute Tor, spawn, connect, apply CEF proxy, unlock browsing, or run DNS/leak tests).

| Diagnostic | Default | Meaning |
|------------|---------|---------|
| `tor_private_alpha_bootstrap_progress_parser_enabled` | `true` | Parser scaffold present |
| `tor_private_alpha_bootstrap_progress_parser_enabled_by_default` | `false` | Disabled in default runtime |
| `tor_private_alpha_bootstrap_progress_parser_uses_fake_non_live_samples_only` | `true` | Fake samples only |
| `tor_private_alpha_bootstrap_progress_parser_live_output_stream_attached` | `false` | No live stream |
| `tor_private_alpha_bootstrap_progress_parser_raw_output_exposed` | `false` | No raw output exposed |
| `tor_private_alpha_bootstrap_progress_parser_progress_informational_only` | `true` | Progress informational only |
| `tor_private_alpha_bootstrap_progress_parser_authorizes_readiness` | `false` | Does not authorize readiness |
| `tor_private_alpha_bootstrap_progress_parser_authorizes_browsing` | `false` | Does not authorize browsing |
| `tor_bootstrap_progress_parsed_from_live_output` | `false` | No live parsing |
| `tor_process_spawned` | `false` | No spawn |
| `cef_proxy_apply_performed` | `false` | CEF proxy apply not performed |
| `external_browsing_unlocked` | `false` | External browsing remains locked |

**Diagnostics/check-only.** Models bootstrap progress parsing from fake samples only. No live parsing. Manual validation required. No Tor spawn in default runtime or CI.

## Tor Runtime Private-Alpha Readiness From Bootstrap (`feature/tor-runtime-private-alpha-readiness-from-bootstrap`)

Document: [tor-runtime-private-alpha-readiness-from-bootstrap.md](tor-runtime-private-alpha-readiness-from-bootstrap.md)

Rust: `ltor_tor::plan_tor_runtime_private_alpha_readiness_from_bootstrap()`

Session: `BrowserSession::tor_runtime_private_alpha_readiness_from_bootstrap_diagnostics()`

Prototype check: `./scripts/ltor-prototype.sh tor-runtime-private-alpha-readiness-from-bootstrap-check` (diagnostics only; fake bootstrap readiness only; does not launch Tor, execute Tor, spawn, connect, apply CEF proxy, unlock browsing, or run DNS/leak tests).

| Diagnostic | Default | Meaning |
|------------|---------|---------|
| `tor_private_alpha_readiness_from_bootstrap_enabled` | `true` | Readiness scaffold present |
| `tor_private_alpha_readiness_from_bootstrap_enabled_by_default` | `false` | Disabled in default runtime |
| `tor_private_alpha_readiness_from_bootstrap_uses_fake_non_live_samples_only` | `true` | Fake samples only |
| `tor_private_alpha_readiness_from_bootstrap_live_readiness_available` | `false` | No live readiness |
| `tor_private_alpha_readiness_from_bootstrap_fake_readiness_informational_only` | `true` | Fake readiness informational |
| `tor_private_alpha_readiness_from_bootstrap_authorizes_browsing` | `false` | Does not authorize browsing |
| `tor_private_alpha_readiness_from_bootstrap_authorizes_cef_proxy_apply` | `false` | Does not authorize CEF proxy |
| `tor_readiness_derived_from_live_output` | `false` | No readiness from live output |
| `tor_process_spawned` | `false` | No spawn |
| `cef_proxy_apply_performed` | `false` | CEF proxy apply not performed |
| `external_browsing_unlocked` | `false` | External browsing remains locked |

**Diagnostics/check-only.** Models fake bootstrap readiness only. No live readiness. Manual validation required. No Tor spawn in default runtime or CI.

## Tor Runtime Private-Alpha Shutdown Cleanup (`feature/tor-runtime-private-alpha-shutdown-cleanup`)

Document: [tor-runtime-private-alpha-shutdown-cleanup.md](tor-runtime-private-alpha-shutdown-cleanup.md)

Rust: `ltor_tor::plan_tor_runtime_private_alpha_shutdown_cleanup()`

Session: `BrowserSession::tor_runtime_private_alpha_shutdown_cleanup_diagnostics()`

Prototype check: `./scripts/ltor-prototype.sh tor-runtime-private-alpha-shutdown-cleanup-check` (diagnostics only; cleanup planned only; does not launch Tor, execute Tor, spawn, kill, connect, apply CEF proxy, unlock browsing, or run DNS/leak tests).

| Diagnostic | Default | Meaning |
|------------|---------|---------|
| `tor_private_alpha_shutdown_cleanup_enabled` | `true` | Shutdown cleanup scaffold present |
| `tor_private_alpha_shutdown_cleanup_enabled_by_default` | `false` | Disabled in default runtime |
| `tor_private_alpha_shutdown_cleanup_planned_only` | `true` | Cleanup planned only |
| `tor_private_alpha_shutdown_cleanup_shutdown_path_active_by_default` | `false` | Shutdown path inactive |
| `tor_private_alpha_shutdown_cleanup_kill_path_active_by_default` | `false` | Kill path inactive |
| `tor_private_alpha_shutdown_cleanup_signal_sent` | `false` | No signal sent |
| `tor_private_alpha_shutdown_cleanup_kill_attempted` | `false` | No kill attempted |
| `tor_private_alpha_shutdown_cleanup_authorizes_browsing` | `false` | Does not authorize browsing |
| `tor_private_alpha_shutdown_cleanup_authorizes_cef_proxy_apply` | `false` | Does not authorize CEF proxy |
| `tor_process_spawned` | `false` | No spawn |
| `cef_proxy_apply_performed` | `false` | CEF proxy apply not performed |
| `external_browsing_unlocked` | `false` | External browsing remains locked |

**Diagnostics/check-only.** Models shutdown cleanup planning only. No live shutdown. Manual validation required. No Tor spawn in default runtime or CI.

## Tor Runtime Private-Alpha Live Launch Manual Validation (`feature/tor-runtime-private-alpha-live-launch-manual-validation`)

Document: [tor-runtime-private-alpha-live-launch-manual-validation.md](tor-runtime-private-alpha-live-launch-manual-validation.md)

Rust: `ltor_tor::plan_tor_runtime_private_alpha_live_launch_manual_validation()`

Session: `BrowserSession::tor_runtime_private_alpha_live_launch_manual_validation_diagnostics()`

Prototype check: `./scripts/ltor-prototype.sh tor-runtime-private-alpha-live-launch-manual-validation-check` (diagnostics only; checkpoint only; does not launch Tor, execute Tor, spawn, connect, apply CEF proxy, unlock browsing, or run DNS/leak tests).

| Diagnostic | Default | Meaning |
|------------|---------|---------|
| `tor_private_alpha_live_launch_manual_validation_enabled` | `true` | Manual validation checkpoint present |
| `tor_private_alpha_live_launch_manual_validation_enabled_by_default` | `false` | Disabled in default runtime |
| `tor_private_alpha_live_launch_manual_validation_diagnostics_only` | `true` | Diagnostics/check-only |
| `tor_private_alpha_live_launch_manual_validation_manual_validation_required_before_live_spawn` | `true` | Manual validation required before live spawn |
| `tor_private_alpha_live_launch_manual_validation_authorizes_live_spawn` | `false` | Does not authorize live spawn |
| `tor_private_alpha_live_launch_manual_validation_authorizes_browsing` | `false` | Does not authorize browsing |
| `tor_private_alpha_live_launch_manual_validation_authorizes_cef_proxy_apply` | `false` | Does not authorize CEF proxy |
| `tor_private_alpha_live_launch_manual_validation_bundled_tor_binary_allowed` | `false` | Bundled Tor binary not allowed |
| `tor_process_spawned` | `false` | No spawn |
| `cef_proxy_apply_performed` | `false` | CEF proxy apply not performed |
| `external_browsing_unlocked` | `false` | External browsing remains locked |

**Diagnostics/check-only.** Consolidates live-spawn scaffold chain. No live launch. Manual validation required. No Tor spawn in default runtime or CI.

## Tor Runtime Private-Alpha Live Spawn Execution Opt-In (`feature/tor-runtime-private-alpha-live-spawn-execution-opt-in`)

Document: [tor-runtime-private-alpha-live-spawn-execution-opt-in.md](tor-runtime-private-alpha-live-spawn-execution-opt-in.md)

Rust: `ltor_tor::plan_tor_runtime_private_alpha_live_spawn_execution_opt_in()`

Session: `BrowserSession::tor_runtime_private_alpha_live_spawn_execution_opt_in_diagnostics()`

Prototype check: `./scripts/ltor-prototype.sh tor-runtime-private-alpha-live-spawn-execution-opt-in-check` (diagnostics only; execution boundary blocked by default; does not launch Tor, execute Tor, spawn, connect, apply CEF proxy, unlock browsing, or run DNS/leak tests).

| Diagnostic | Default | Meaning |
|------------|---------|---------|
| `tor_private_alpha_live_spawn_execution_opt_in_enabled` | `true` | Execution opt-in gate present |
| `tor_private_alpha_live_spawn_execution_opt_in_enabled_by_default` | `false` | Disabled in default runtime |
| `tor_private_alpha_live_spawn_execution_opt_in_blocked_by_default` | `true` | Execution boundary blocked |
| `tor_private_alpha_live_spawn_execution_opt_in_boundary_added` | `true` | Boundary structure exists |
| `tor_private_alpha_live_spawn_execution_opt_in_boundary_called_by_default` | `false` | Not called from default runtime |
| `tor_private_alpha_live_spawn_execution_opt_in_boundary_called_in_ci` | `false` | Not called in CI |
| `tor_private_alpha_live_spawn_execution_opt_in_authorizes_browsing` | `false` | Does not authorize browsing |
| `tor_private_alpha_live_spawn_execution_opt_in_authorizes_cef_proxy_apply` | `false` | Does not authorize CEF proxy |
| `tor_process_spawned` | `false` | No spawn |
| `cef_proxy_apply_performed` | `false` | CEF proxy apply not performed |
| `external_browsing_unlocked` | `false` | External browsing remains locked |

**Diagnostics/check-only.** Models execution opt-in boundary only. No live spawn. Manual validation required. No Tor spawn in default runtime or CI.

## Tor Runtime Private-Alpha Live Spawn Execution Implementation (`feature/tor-runtime-private-alpha-live-spawn-execution-implementation`)

Document: [tor-runtime-private-alpha-live-spawn-execution-implementation.md](tor-runtime-private-alpha-live-spawn-execution-implementation.md)

Rust: `ltor_tor::plan_tor_runtime_private_alpha_live_spawn_execution_implementation()` (planner, diagnostics/check-only) and `ltor_tor::attempt_private_alpha_live_spawn_execution_implementation(...)` (explicit, gated; spawn compiled out of test builds).

Session: `BrowserSession::tor_runtime_private_alpha_live_spawn_execution_implementation_diagnostics()`

Prototype check: `./scripts/ltor-prototype.sh tor-runtime-private-alpha-live-spawn-execution-implementation-check` (diagnostics only; planner never spawns; gated spawn is blocked without explicit opt-in and does not connect, query control port, probe SOCKS, apply CEF proxy, unlock browsing, or run DNS/leak tests).

| Diagnostic | Default | Meaning |
|------------|---------|---------|
| `tor_private_alpha_live_spawn_execution_implementation_enabled` | `true` | Implementation present |
| `tor_private_alpha_live_spawn_execution_implementation_enabled_by_default` | `false` | Disabled in default runtime |
| `tor_private_alpha_live_spawn_execution_implementation_planner_diagnostics_only` | `true` | Planner never spawns |
| `tor_private_alpha_live_spawn_execution_implementation_spawn_function_added` | `true` | Gated spawn function exists |
| `tor_private_alpha_live_spawn_execution_implementation_spawn_function_called_by_default` | `false` | Not called from default runtime |
| `tor_private_alpha_live_spawn_execution_implementation_spawn_function_called_in_ci` | `false` | Not called in CI |
| `tor_private_alpha_live_spawn_execution_implementation_spawn_blocked_without_opt_in` | `true` | Blocked without explicit opt-in |
| `tor_private_alpha_live_spawn_execution_implementation_authorizes_browsing` | `false` | Does not authorize browsing |
| `tor_private_alpha_live_spawn_execution_implementation_authorizes_cef_proxy_apply` | `false` | Does not authorize CEF proxy |
| `tor_process_spawned_in_ci_or_default` | `false` | No spawn in CI/default |
| `cef_proxy_apply_performed` | `false` | CEF proxy apply not performed |
| `external_browsing_unlocked` | `false` | External browsing remains locked |

**Planner is diagnostics/check-only.** A gated `std::process::Command` spawn path exists but is compiled out of test builds and blocked in CI/default runtime. Manual validation required. Not production ready.

## Tor Runtime Private-Alpha Live Process Handle Capture (`feature/tor-runtime-private-alpha-live-process-handle-capture`)

Document: [tor-runtime-private-alpha-live-process-handle-capture.md](tor-runtime-private-alpha-live-process-handle-capture.md)

Rust: `ltor_tor::plan_tor_runtime_private_alpha_live_process_handle_capture()` (planner, diagnostics/check-only) and `ltor_tor::attempt_private_alpha_live_process_handle_capture(...)` (explicit, gated; capture compiled out of test builds).

Session: `BrowserSession::tor_runtime_private_alpha_live_process_handle_capture_diagnostics()`

Prototype check: `./scripts/ltor-prototype.sh tor-runtime-private-alpha-live-process-handle-capture-check` (diagnostics only; planner never captures; gated capture blocked without live spawn and does not stream/parse output, wait/kill, connect, query control port, probe SOCKS, apply CEF proxy, unlock browsing, or run DNS/leak tests).

| Diagnostic | Default | Meaning |
|------------|---------|---------|
| `tor_private_alpha_live_process_handle_capture_enabled` | `true` | Capture layer present |
| `tor_private_alpha_live_process_handle_capture_enabled_by_default` | `false` | Disabled in default runtime |
| `tor_private_alpha_live_process_handle_capture_planner_diagnostics_only` | `true` | Planner never captures |
| `tor_private_alpha_live_process_handle_capture_function_added` | `true` | Gated capture function exists |
| `tor_private_alpha_live_process_handle_capture_function_called_by_default` | `false` | Not called from default runtime |
| `tor_private_alpha_live_process_handle_capture_function_called_in_ci` | `false` | Not called in CI |
| `tor_private_alpha_live_process_handle_capture_blocked_without_live_spawn` | `true` | Blocked without live spawn |
| `tor_private_alpha_live_process_handle_capture_raw_pid_exposed` | `false` | No raw PID in diagnostics |
| `tor_private_alpha_live_process_handle_capture_raw_binary_path_exposed` | `false` | No raw binary path in diagnostics |
| `tor_private_alpha_live_process_handle_capture_real_handle_captured_in_ci_or_default` | `false` | No capture in CI/default |
| `tor_private_alpha_live_process_handle_capture_authorizes_browsing` | `false` | Does not authorize browsing |
| `tor_private_alpha_live_process_handle_capture_authorizes_cef_proxy_apply` | `false` | Does not authorize CEF proxy |
| `cef_proxy_apply_performed` | `false` | CEF proxy apply not performed |
| `external_browsing_unlocked` | `false` | External browsing remains locked |

**Planner is diagnostics/check-only.** Gated handle capture exists but is compiled out of test builds and blocked without successful live spawn. Manual validation required. Not production ready.

## Tor Runtime Private-Alpha Live Output Capture (`feature/tor-runtime-private-alpha-live-output-capture`)

Document: [tor-runtime-private-alpha-live-output-capture.md](tor-runtime-private-alpha-live-output-capture.md)

Rust: `ltor_tor::plan_tor_runtime_private_alpha_live_output_capture()` (planner, diagnostics/check-only) and `ltor_tor::attempt_private_alpha_live_output_capture(...)` (explicit, gated; capture compiled out of test builds).

Session: `BrowserSession::tor_runtime_private_alpha_live_output_capture_diagnostics()`

Prototype check: `./scripts/ltor-prototype.sh tor-runtime-private-alpha-live-output-capture-check` (diagnostics only; planner never captures; gated capture blocked without captured handle and does not parse bootstrap readiness, wait/kill, connect, query control port, probe SOCKS, apply CEF proxy, unlock browsing, or run DNS/leak tests).

| Diagnostic | Default | Meaning |
|------------|---------|---------|
| `tor_private_alpha_live_output_capture_enabled` | `true` | Output capture layer present |
| `tor_private_alpha_live_output_capture_enabled_by_default` | `false` | Disabled in default runtime |
| `tor_private_alpha_live_output_capture_planner_diagnostics_only` | `true` | Planner never captures |
| `tor_private_alpha_live_output_capture_function_added` | `true` | Gated capture function exists |
| `tor_private_alpha_live_output_capture_blocked_without_captured_handle` | `true` | Blocked without captured handle |
| `tor_private_alpha_live_output_capture_raw_output_exposed` | `false` | No raw output in diagnostics |
| `tor_private_alpha_live_output_capture_authorizes_readiness` | `false` | Does not authorize readiness |
| `tor_private_alpha_live_output_capture_authorizes_browsing` | `false` | Does not authorize browsing |
| `tor_process_output_parsed_in_ci_or_default` | `false` | No parse in CI/default |
| `cef_proxy_apply_performed` | `false` | CEF proxy apply not performed |
| `external_browsing_unlocked` | `false` | External browsing remains locked |

**Planner is diagnostics/check-only.** Gated output capture exists but is compiled out of test builds and blocked without captured handle. Manual validation required. Not production ready.

## Tor Runtime Private-Alpha Live Bootstrap Readiness (`feature/tor-runtime-private-alpha-live-bootstrap-readiness`)

Document: [tor-runtime-private-alpha-live-bootstrap-readiness.md](tor-runtime-private-alpha-live-bootstrap-readiness.md)

Rust: `ltor_tor::plan_tor_runtime_private_alpha_live_bootstrap_readiness()` (planner, diagnostics/check-only) and `ltor_tor::attempt_private_alpha_live_bootstrap_readiness(...)` (explicit, gated; readiness compiled out of test builds).

Session: `BrowserSession::tor_runtime_private_alpha_live_bootstrap_readiness_diagnostics()`

Prototype check: `./scripts/ltor-prototype.sh tor-runtime-private-alpha-live-bootstrap-readiness-check` (diagnostics only; planner never parses live output; gated readiness blocked without sanitized output capture and does not authorize CEF proxy, browsing, or anonymity).

| Diagnostic | Default | Meaning |
|------------|---------|---------|
| `tor_private_alpha_live_bootstrap_readiness_enabled` | `true` | Readiness layer present |
| `tor_private_alpha_live_bootstrap_readiness_enabled_by_default` | `false` | Disabled in default runtime |
| `tor_private_alpha_live_bootstrap_readiness_planner_diagnostics_only` | `true` | Planner never parses live output |
| `tor_private_alpha_live_bootstrap_readiness_function_added` | `true` | Gated readiness function exists |
| `tor_private_alpha_live_bootstrap_readiness_blocked_without_live_output_capture` | `true` | Blocked without output capture |
| `tor_private_alpha_live_bootstrap_readiness_from_sanitized_output_only` | `true` | Sanitized capture input only |
| `tor_private_alpha_live_bootstrap_readiness_authorizes_cef_proxy_apply` | `false` | Does not authorize CEF proxy |
| `tor_private_alpha_live_bootstrap_readiness_authorizes_browsing` | `false` | Does not authorize browsing |
| `tor_bootstrap_progress_parsed_from_live_output_in_ci_or_default` | `false` | No live parse in CI/default |
| `tor_readiness_derived_from_live_output_in_ci_or_default` | `false` | No live readiness in CI/default |
| `cef_proxy_apply_performed` | `false` | CEF proxy apply not performed |
| `external_browsing_unlocked` | `false` | External browsing remains locked |

**Planner is diagnostics/check-only.** Gated bootstrap readiness exists but is compiled out of test builds and blocked without sanitized output capture. Diagnostic readiness only. Does not prove anonymity. Not production ready.

## Tor Runtime Private-Alpha Live Shutdown Cleanup (`feature/tor-runtime-private-alpha-live-shutdown-cleanup`)

Document: [tor-runtime-private-alpha-live-shutdown-cleanup.md](tor-runtime-private-alpha-live-shutdown-cleanup.md)

Rust: `ltor_tor::plan_tor_runtime_private_alpha_live_shutdown_cleanup()` (planner, diagnostics/check-only) and `ltor_tor::attempt_private_alpha_live_shutdown_cleanup(...)` (explicit, gated; cleanup compiled out of test builds).

Session: `BrowserSession::tor_runtime_private_alpha_live_shutdown_cleanup_diagnostics()`

Prototype check: `./scripts/ltor-prototype.sh tor-runtime-private-alpha-live-shutdown-cleanup-check` (diagnostics only; planner never sends signals/kills/waits/deletes; gated cleanup blocked without captured handle and does not authorize CEF proxy, browsing, or anonymity).

| Diagnostic | Default | Meaning |
|------------|---------|---------|
| `tor_private_alpha_live_shutdown_cleanup_scaffold_enabled` | `true` | Cleanup layer present |
| `tor_private_alpha_live_shutdown_cleanup_enabled_by_default` | `false` | Disabled in default runtime |
| `tor_private_alpha_live_shutdown_cleanup_diagnostics_only` | `true` | Planner never performs live shutdown |
| `tor_private_alpha_captured_process_handle_required` | `true` | Captured handle required |
| `tor_private_alpha_arbitrary_pid_shutdown_allowed` | `false` | Arbitrary PID shutdown denied |
| `tor_private_alpha_shutdown_signal_sent` | `false` | No shutdown signal in CI/default |
| `tor_private_alpha_process_kill_attempted` | `false` | No kill in CI/default |
| `tor_private_alpha_process_wait_attempted` | `false` | No wait in CI/default |
| `tor_private_alpha_runtime_directory_delete_attempted` | `false` | No directory delete in CI/default |
| `tor_private_alpha_live_shutdown_cleanup_performed` | `false` | No live cleanup in CI/default |
| `tor_private_alpha_next_step_recommendation` | `manual_validation_review_required` | Conservative next step |
| `cef_proxy_apply_performed` | `false` | CEF proxy apply not performed |
| `external_browsing_unlocked` | `false` | External browsing remains locked |

**Planner is diagnostics/check-only.** Gated shutdown cleanup exists but is compiled out of test builds and blocked without captured process handle. Placeholder cleanup only on this branch. Does not prove anonymity. Not production ready.

## CEF Tor Proxy-Apply Gated Live Readiness (`feature/cef-tor-proxy-apply-gated-live-readiness`)

Document: [cef-tor-proxy-apply-gated-live-readiness.md](cef-tor-proxy-apply-gated-live-readiness.md)

Rust: `ltor_tor::plan_cef_tor_proxy_apply_gated_live_readiness()` (planner, diagnostics/check-only) and `ltor_tor::attempt_cef_tor_proxy_apply_gated_live_readiness(...)` (explicit, gated; compiled out of test builds).

Session: `BrowserSession::cef_tor_proxy_apply_gated_live_readiness_diagnostics()`

Prototype check: `./scripts/ltor-prototype.sh cef-tor-proxy-apply-gated-live-readiness-check` (diagnostics only; planner never applies CEF proxy or unlocks browsing; gated function blocked without live Tor readiness).

| Diagnostic | Default | Meaning |
|------------|---------|---------|
| `cef_tor_proxy_apply_gated_live_readiness_enabled` | `true` | Gate layer present |
| `cef_tor_proxy_apply_gated_live_readiness_enabled_by_default` | `false` | Disabled in default runtime |
| `cef_tor_proxy_apply_gated_live_readiness_diagnostics_only` | `true` | Planner never applies proxy |
| `private_alpha_live_tor_readiness_required` | `true` | Live Tor readiness required |
| `private_alpha_live_tor_readiness_present` | `false` | Not present in CI/default |
| `cef_proxy_apply_performed` | `false` | No live CEF proxy apply |
| `cef_proxy_mutation_api_called` | `false` | No mutation APIs called |
| `external_browsing_unlocked` | `false` | Browsing remains locked |
| `external_browsing_locked_until_proxy_ready` | `true` | Browsing locked until later branch |
| `next_step_recommendation` | `manual_validation_review_required` | Conservative next step |

**Planner is diagnostics/check-only.** Gated proxy-apply readiness exists but is compiled out of test builds and blocked without live Tor readiness. Does not unlock browsing. Not production ready.

## CEF External Browsing Tor-Gated Unlock (`feature/cef-external-browsing-tor-gated-unlock`)

Document: [cef-external-browsing-tor-gated-unlock.md](cef-external-browsing-tor-gated-unlock.md)

Rust: `ltor_tor::plan_cef_external_browsing_tor_gated_unlock()` (planner, diagnostics/check-only) and `ltor_tor::attempt_cef_external_browsing_tor_gated_unlock(...)` (explicit, gated; compiled out of test builds).

Session: `BrowserSession::cef_external_browsing_tor_gated_unlock_diagnostics()`

Prototype check: `./scripts/ltor-prototype.sh cef-external-browsing-tor-gated-unlock-check` (diagnostics only; CI network-free; no browsing unlock, CEF proxy apply, or mutation APIs; fails closed without both the private-alpha live Tor readiness and CEF proxy-apply gate prerequisites).

| Diagnostic | Default | Meaning |
|------------|---------|---------|
| `cef_external_browsing_tor_gated_unlock_enabled` | `true` | Unlock scaffold present |
| `cef_external_browsing_tor_gated_unlock_diagnostics_only` | `true` | Planner never unlocks browsing |
| `external_browsing_unlocked_by_default` | `false` | Browsing remains blocked by default |
| `external_browsing_unlock_performed_in_ci_or_default` | `false` | No unlock in CI/default |
| `cef_proxy_apply_performed` | `false` | No live CEF proxy apply |
| `cef_proxy_mutation_api_called` | `false` | No mutation APIs called |
| `direct_clearnet_fallback_allowed` | `false` | No clearnet fallback |
| `proxy_bypass_allowed` | `false` | No proxy bypass |
| `does_not_prove_anonymity` | `true` | No anonymity guarantee |
| `public_release_ready` | `false` | Not ready for public release |

**Planner is diagnostics/check-only.** External browsing unlock is manual/private-alpha only, requires both the private-alpha live Tor readiness and CEF proxy-apply gate, and fails closed without them. CI remains network-free. Not production ready.

Likely next branch: `feature/private-alpha-tor-browsing-smoke-test`

## Private-Alpha Tor Browsing Smoke Test (`feature/private-alpha-tor-browsing-smoke-test`)

Document: [private-alpha-tor-browsing-smoke-test.md](private-alpha-tor-browsing-smoke-test.md)

Rust: `ltor_tor::plan_private_alpha_tor_browsing_smoke_test()` (planner, diagnostics/check-only) and `ltor_tor::attempt_private_alpha_tor_browsing_smoke_test(...)` (explicit, manual/private-alpha; compiled out of test builds).

Session: `BrowserSession::private_alpha_tor_browsing_smoke_test_diagnostics()`

Prototype check: `./scripts/ltor-prototype.sh private-alpha-tor-browsing-smoke-test-check` (diagnostics only; CI network-free; no smoke test, network, resource fetch, DNS/leak, SOCKS, or control-port tests; fails closed without live Tor readiness, the CEF proxy-apply gate, and external browsing Tor-gated unlock eligibility).

| Diagnostic | Default | Meaning |
|------------|---------|---------|
| `private_alpha_tor_browsing_smoke_test_enabled` | `true` | Smoke-test scaffold present |
| `private_alpha_tor_browsing_smoke_test_diagnostics_only` | `true` | Planner never performs a smoke test |
| `manual_private_alpha_only` | `true` | Manual/private-alpha only |
| `smoke_test_performed` | `false` | No live smoke test in CI/default |
| `smoke_test_called_in_ci_or_default` | `false` | Manual function not called in CI/default |
| `network_request_performed` | `false` | No network requests |
| `resource_fetch_performed` | `false` | No resource fetching |
| `dns_leak_test_performed` | `false` | No DNS/leak tests |
| `automated_network_validation_performed` | `false` | No automated network validation |
| `tor_socks_port_probed` | `false` | No SOCKS probing |
| `tor_control_port_queried` | `false` | No control-port query |
| `direct_clearnet_fallback_allowed` | `false` | No clearnet fallback |
| `proxy_bypass_allowed` | `false` | No proxy bypass |
| `dns_leak_warning_present` | `true` | DNS leak warning documented |
| `does_not_prove_anonymity` | `true` | No anonymity guarantee |
| `public_release_ready` | `false` | Not ready for public release |

**Planner is diagnostics/check-only.** Smoke testing is manual/private-alpha only, requires live Tor readiness, the CEF proxy-apply gate, and external browsing Tor-gated unlock eligibility, and fails closed without them. CI remains network-free. Not production ready.

Likely next branch: `feature/private-alpha-network-leak-manual-validation`

## Private-Alpha Network Leak Manual Validation (`feature/private-alpha-network-leak-manual-validation`)

Document: [private-alpha-network-leak-manual-validation.md](private-alpha-network-leak-manual-validation.md)

Rust: `ltor_tor::plan_private_alpha_network_leak_manual_validation()` (planner, diagnostics/check-only) and `ltor_tor::attempt_private_alpha_network_leak_manual_validation(...)` (explicit, manual/private-alpha; compiled out of test builds).

Session: `BrowserSession::private_alpha_network_leak_manual_validation_diagnostics()`

Prototype check: `./scripts/ltor-prototype.sh private-alpha-network-leak-manual-validation-check` (diagnostics only; CI network-free; no leak validation, network, resource fetch, DNS/IP/WebRTC/leak, SOCKS, or control-port tests; fails closed without smoke-test readiness).

| Diagnostic | Default | Meaning |
|------------|---------|---------|
| `private_alpha_network_leak_manual_validation_enabled` | `true` | Leak-validation scaffold present |
| `private_alpha_network_leak_manual_validation_diagnostics_only` | `true` | Planner never performs leak validation |
| `manual_private_alpha_only` | `true` | Manual/private-alpha only |
| `private_alpha_tor_browsing_smoke_test_required` | `true` | Smoke-test readiness required |
| `manual_validation_performed` | `false` | No live leak validation in CI/default |
| `manual_validation_called_in_ci_or_default` | `false` | Manual function not called in CI/default |
| `network_request_performed` | `false` | No network requests |
| `resource_fetch_performed` | `false` | No resource fetching |
| `dns_leak_test_performed` | `false` | No DNS/leak tests |
| `ip_leak_test_performed` | `false` | No IP leak tests |
| `webrtc_leak_test_performed` | `false` | No WebRTC leak tests |
| `automated_network_validation_performed` | `false` | No automated network validation |
| `tor_socks_port_probed` | `false` | No SOCKS probing |
| `tor_control_port_queried` | `false` | No control-port query |
| `direct_clearnet_fallback_allowed` | `false` | No clearnet fallback |
| `proxy_bypass_allowed` | `false` | No proxy bypass |
| `dns_leak_warning_present` | `true` | DNS leak warning documented |
| `proxy_failure_warning_present` | `true` | Proxy failure warning documented |
| `webrtc_warning_present` | `true` | WebRTC warning documented |
| `does_not_prove_anonymity` | `true` | No anonymity guarantee |
| `public_release_ready` | `false` | Not ready for public release |

**Planner is diagnostics/check-only.** Leak validation is manual/private-alpha only, requires private-alpha Tor browsing smoke-test readiness, and fails closed without it. CI remains network-free. Not production ready.

Likely next branch: `feature/private-alpha-tor-runtime-safety-review`

## Private-Alpha Tor Runtime Safety Review (`feature/private-alpha-tor-runtime-safety-review`)

Document: [private-alpha-tor-runtime-safety-review.md](private-alpha-tor-runtime-safety-review.md)

Rust: `ltor_tor::plan_private_alpha_tor_runtime_safety_review()` (planner, diagnostics/check-only).

Session: `BrowserSession::private_alpha_tor_runtime_safety_review_diagnostics()`

Prototype check: `./scripts/ltor-prototype.sh private-alpha-tor-runtime-safety-review-check` (diagnostics only; CI network-free; reviews full upstream chain; no live Tor launch, proxy apply, browsing unlock, network/leak automation, signing, or release automation).

| Diagnostic | Default | Meaning |
|------------|---------|---------|
| `private_alpha_tor_runtime_safety_review_enabled` | `true` | Safety-review scaffold present |
| `private_alpha_tor_runtime_safety_review_diagnostics_only` | `true` | Planner never performs live actions |
| `ci_default_runtime_inert` | `true` | Upstream chain inert in CI/default |
| `ci_network_free` | `true` | No network activity in CI/default |
| `external_browsing_blocked_by_default` | `true` | Browsing remains blocked |
| `cef_proxy_apply_gate_label_only` | `true` | Proxy apply not live by default |
| `tor_spawn_manual_only` | `true` | Tor spawn manual/private-alpha only |
| `signing_or_notarization_added` | `false` | No signing/notarization added |
| `release_automation_added` | `false` | No release automation added |
| `tor_binary_bundled` | `false` | Tor not bundled |
| `cef_sdk_bundled` | `false` | CEF SDK not bundled |
| `dns_leak_warning_present` | `true` | DNS leak warning documented |
| `proxy_failure_warning_present` | `true` | Proxy failure warning documented |
| `webrtc_warning_present` | `true` | WebRTC warning documented |
| `not_production_ready` | `true` | Not production ready |
| `not_for_high_risk_browsing` | `true` | Not for high-risk browsing |
| `does_not_prove_anonymity` | `true` | No anonymity guarantee |
| `public_release_ready` | `false` | Not ready for public release |

**Planner is diagnostics/check-only.** Reviews the full private-alpha Tor runtime chain and confirms it remains manual, fail-closed, and conservative. Manual validation still required before packaging. Not production ready.

Likely next branch: `feature/macos-private-alpha-tor-enabled-package`

## macOS Private-Alpha Tor-Enabled Package Planning (`feature/macos-private-alpha-tor-enabled-package`)

Document: [macos-private-alpha-tor-enabled-package.md](macos-private-alpha-tor-enabled-package.md)

Rust: `ltor_tor::plan_macos_private_alpha_tor_enabled_package()` (planner, diagnostics/check-only).

Session: `BrowserSession::macos_private_alpha_tor_enabled_package_diagnostics()`

Prototype check: `./scripts/ltor-prototype.sh macos-private-alpha-tor-enabled-package-check` (diagnostics only; CI network-free and signing-free; no signing, notarization, release automation, Tor/CEF bundling, or live execution).

| Diagnostic | Default | Meaning |
|------------|---------|---------|
| `macos_private_alpha_tor_enabled_package_enabled` | `true` | Package planning scaffold present |
| `macos_private_alpha_tor_enabled_package_diagnostics_only` | `true` | Planner never performs live actions |
| `private_alpha_package_only` | `true` | Private-alpha packaging only |
| `safety_review_green` | `true` | Upstream safety review conservative |
| `signing_added` | `false` | No signing added |
| `notarization_added` | `false` | No notarization added |
| `github_release_automation_added` | `false` | No release automation added |
| `tor_binary_bundled` | `false` | Tor not bundled |
| `cef_sdk_bundled` | `false` | CEF SDK not bundled |
| `ci_network_free` | `true` | No network activity in CI/default |
| `ci_signing_free` | `true` | No signing/notarization in CI/default |
| `external_browsing_blocked_by_default` | `true` | Browsing remains blocked |
| `not_production_ready` | `true` | Not production ready |
| `not_for_high_risk_browsing` | `true` | Not for high-risk browsing |
| `does_not_prove_anonymity` | `true` | No anonymity guarantee |
| `public_release_ready` | `false` | Not ready for public release |

**Planner is diagnostics/check-only.** Private-alpha packaging planning only. Manual validation still required before local package use. Not production ready.

Likely next branch: `feature/private-alpha-local-package-manual-validation`

## Private-Alpha Local Package Manual Validation (`feature/private-alpha-local-package-manual-validation`)

Document: [private-alpha-local-package-manual-validation.md](private-alpha-local-package-manual-validation.md)

Rust: `ltor_tor::plan_private_alpha_local_package_manual_validation()` (planner, diagnostics/check-only).

Session: `BrowserSession::private_alpha_local_package_manual_validation_diagnostics()`

Prototype check: `./scripts/ltor-prototype.sh private-alpha-local-package-manual-validation-check` (diagnostics only; CI network-free and signing-free; no signing, notarization, release automation, Tor/CEF bundling, or live execution).

| Diagnostic | Default | Meaning |
|------------|---------|---------|
| `private_alpha_local_package_manual_validation_enabled` | `true` | Manual-validation scaffold present |
| `private_alpha_local_package_manual_validation_diagnostics_only` | `true` | Planner never performs live actions |
| `manual_private_alpha_only` | `true` | Private-alpha manual validation only |
| `macos_package_planning_present` | `true` | Upstream package planning conservative |
| `safety_review_green` | `true` | Upstream safety review conservative |
| `signing_added` | `false` | No signing added |
| `notarization_added` | `false` | No notarization added |
| `github_release_automation_added` | `false` | No release automation added |
| `tor_binary_bundled` | `false` | Tor not bundled |
| `cef_sdk_bundled` | `false` | CEF SDK not bundled |
| `ci_network_free` | `true` | No network activity in CI/default |
| `ci_signing_free` | `true` | No signing/notarization in CI/default |
| `external_browsing_blocked_by_default` | `true` | Browsing remains blocked |
| `not_production_ready` | `true` | Not production ready |
| `not_for_high_risk_browsing` | `true` | Not for high-risk browsing |
| `does_not_prove_anonymity` | `true` | No anonymity guarantee |
| `public_release_ready` | `false` | Not ready for public release |

**Planner is diagnostics/check-only.** Private-alpha local package manual validation only. Manual validation still required before local package use. Not production ready.

Likely next branch: `feature/private-alpha-usage-docs`

## Private-Alpha Usage Documentation (`feature/private-alpha-usage-docs`)

Document: [private-alpha-usage.md](private-alpha-usage.md)

Prototype check: `./scripts/ltor-prototype.sh private-alpha-usage-docs-check` (doc-check only; CI network-free and signing-free; no signing, notarization, release automation, Tor/CEF bundling, live execution, or public release claims).

| Topic | Guidance |
|-------|----------|
| Status | Private alpha only — not public release |
| Tor | Developer-supplied — not bundled |
| CEF SDK | External — not bundled |
| Signing/notarization | Not added |
| Release automation | Not added |
| Manual validation | Required |
| Leak validation | Manual/out-of-band |
| External browsing | Gated/fail-closed |
| Anonymity | Not guaranteed |
| Production readiness | Not production ready |
| Public release | Not ready |

**Documentation/checking only.** No Rust runtime behavior added on this branch. Not production ready.

Likely next branch: `feature/private-alpha-release-readiness-review`

## Private-Alpha Release-Readiness Review (`feature/private-alpha-release-readiness-review`)

Document: [private-alpha-release-readiness-review.md](private-alpha-release-readiness-review.md)

Prototype check: `./scripts/ltor-prototype.sh private-alpha-release-readiness-review-check` (doc-check only; CI network-free and signing-free; no signing, notarization, release automation, Tor/CEF bundling, live execution, packaging execution, or public release claims).

| Topic | Review finding |
|-------|----------------|
| Status | Private-alpha review only — not public release |
| Public release decision | Not ready (default) |
| Tor | Developer-supplied — not bundled |
| CEF SDK | External — not bundled |
| Signing/notarization | Not added |
| Release automation | Not added |
| Third-party binary downloads | Not added |
| Manual validation | Required |
| Leak validation | Manual/out-of-band |
| External browsing | Gated/fail-closed |
| Anonymity | Not guaranteed |
| Production readiness | Not production ready |
| Public release | Not ready |

**Review/checkpoint only.** No Rust runtime behavior added. Public release remains not ready by default.

Likely next branch: `feature/private-alpha-distribution-blockers`

## Private-Alpha Distribution Blockers (`feature/private-alpha-distribution-blockers`)

Document: [private-alpha-distribution-blockers.md](private-alpha-distribution-blockers.md)

Prototype check: `./scripts/ltor-prototype.sh private-alpha-distribution-blockers-check` (doc-check only; CI network-free and signing-free; no signing, notarization, release automation, Tor/CEF bundling, live execution, packaging execution, or public release claims).

| Topic | Blocker status |
|-------|----------------|
| Status | Private alpha only — not public release |
| Public release decision | Blocked / not ready |
| Tor | Developer-supplied — not bundled |
| CEF SDK | External — not bundled |
| Signing/notarization | Not added |
| Release automation | Not added |
| Third-party binary downloads | Not added |
| Manual validation | Required |
| Leak validation | Manual/out-of-band |
| External browsing | Gated/fail-closed |
| Anonymity | Not guaranteed |
| Production readiness | Not production ready |
| Public release | Blocked / not ready |

**Checklist/doc-check only.** No Rust runtime behavior added. Public release remains blocked.

Likely next branch: `feature/private-alpha-final-review-notes`

## Private-Alpha Final Review Notes (`feature/private-alpha-final-review-notes`)

Document: [private-alpha-final-review-notes.md](private-alpha-final-review-notes.md)

Prototype check: `./scripts/ltor-prototype.sh private-alpha-final-review-notes-check` (doc-check only; CI network-free and signing-free; no signing, notarization, release automation, Tor/CEF bundling, live execution, packaging execution, or public release claims).

| Topic | Final review finding |
|-------|----------------------|
| Status | Final private-alpha review notes — not public release |
| Public release decision | Not ready |
| Local runbook planning | Ready for local package/runbook planning only |
| Tor | Developer-supplied — not bundled |
| CEF SDK | External — not bundled |
| Signing/notarization | Not added |
| Release automation | Not added |
| Third-party binary downloads | Not added |
| Manual validation | Required |
| Leak validation | Manual/out-of-band |
| External browsing | Gated/fail-closed |
| Distribution blockers | Still apply |
| Anonymity | Not guaranteed |
| Production readiness | Not production ready |
| Public release | Not ready |

**Review notes/doc-check only.** No Rust runtime behavior added. Ready for local runbook planning only. Public release not ready.

Likely next branch: `feature/private-alpha-local-package-runbook`

## Private-Alpha Local Package Runbook (`feature/private-alpha-local-package-runbook`)

Document: [private-alpha-local-package-runbook.md](private-alpha-local-package-runbook.md)

Prototype check: `./scripts/ltor-prototype.sh private-alpha-local-package-runbook-check` (doc-check only; CI network-free and signing-free; no signing, notarization, release automation, Tor/CEF bundling, live execution, packaging distribution, or public release claims).

| Topic | Runbook finding |
|-------|-----------------|
| Status | Local private-alpha package runbook — not public release |
| Public release decision | Not ready |
| Purpose | Practical local package validation checklist after review/checkpoint chain |
| Tor | Developer-supplied — not bundled |
| CEF SDK | External — not bundled |
| Signing/notarization | Not added |
| Release automation | Not added |
| Third-party binary downloads | Not added |
| Manual validation | Required |
| Leak validation | Manual/out-of-band |
| External browsing | Gated/fail-closed |
| Clearnet fallback | Denied |
| Proxy bypass | Denied |
| Anonymity | Not guaranteed |
| Production readiness | Not production ready |
| Public release | Not ready |

**Runbook/doc-check only.** No Rust runtime behavior added. Manual local validation required. Public release not ready.

Likely next branch: `feature/private-alpha-local-package-validation-results`

## Private-Alpha Local Package Validation Results (`feature/private-alpha-local-package-validation-results`)

Document: [private-alpha-local-package-validation-results.md](private-alpha-local-package-validation-results.md)

Prototype check: `./scripts/ltor-prototype.sh private-alpha-local-package-validation-results-check` (doc-check only; CI network-free and signing-free; no signing, notarization, release automation, Tor/CEF bundling, live execution, packaging distribution, fabricated results, or public release claims).

| Topic | Validation-results finding |
|-------|---------------------------|
| Status | Local package validation-results scaffold — not public release |
| Public release decision | Not ready |
| Purpose | Record honest first local package validation results |
| Default results | NOT RUN / PENDING until manual work performed |
| Tor | Developer-supplied — not bundled |
| CEF SDK | External — not bundled |
| Signing/notarization | Not added |
| Release automation | Not added |
| Third-party binary downloads | Not added |
| Manual validation | Required |
| Leak validation | Manual/out-of-band |
| External browsing | Gated/fail-closed |
| Clearnet fallback | Denied |
| Proxy bypass | Denied |
| Anonymity | Not guaranteed |
| Production readiness | Not production ready |
| Public release | Not ready |

**Validation-results/doc-check only.** No Rust runtime behavior added. No fabricated PASS results. Public release not ready.

Likely next branch: `feature/private-alpha-local-package-first-run-notes`

## Private-Alpha Local Package First-Run Notes (`feature/private-alpha-local-package-first-run-notes`)

Document: [private-alpha-local-package-first-run-notes.md](private-alpha-local-package-first-run-notes.md)

Prototype check: `./scripts/ltor-prototype.sh private-alpha-local-package-first-run-notes-check` (doc-check only; CI network-free and signing-free; no signing, notarization, release automation, Tor/CEF bundling, live execution, packaging distribution, fabricated first-run results, or public release claims).

| Topic | First-run finding |
|-------|-------------------|
| Status | Local package first-run notes scaffold — not public release |
| Public release decision | Not ready |
| Purpose | Record honest first real local package run notes |
| Default results | NOT RUN / PENDING until manual first-run work performed |
| Tor | Developer-supplied — not bundled |
| CEF SDK | External — not bundled |
| Signing/notarization | Not added |
| Release automation | Not added |
| Third-party binary downloads | Not added |
| Manual validation | Required |
| Leak validation | Manual/out-of-band |
| External browsing | Gated/fail-closed |
| Clearnet fallback | Denied |
| Proxy bypass | Denied |
| Anonymity | Not guaranteed |
| Production readiness | Not production ready |
| Public release | Not ready |

**First-run notes/doc-check only.** No Rust runtime behavior added. No fabricated PASS results. Public release not ready.

Likely next branch: `feature/private-alpha-local-app-confirmation`

## Private-Alpha Local App Confirmation (`feature/private-alpha-local-app-confirmation`)

Document: [private-alpha-local-app-confirmation.md](private-alpha-local-app-confirmation.md)

Prototype check: `./scripts/ltor-prototype.sh private-alpha-local-app-confirmation-check` (doc-check only; CI network-free and signing-free; no signing, notarization, release automation, Tor/CEF bundling, live execution, packaging distribution, fabricated confirmation, or public release claims).

| Topic | Confirmation finding |
|-------|----------------------|
| Status | Local app confirmation checkpoint — not public release |
| Public release decision | Not ready |
| Purpose | State whether usable local private-alpha app exists for developer testing |
| Default confirmation | NOT CONFIRMED / PENDING |
| Tor | Developer-supplied — not bundled |
| CEF SDK | External — not bundled |
| Signing/notarization | Not added |
| Release automation | Not added |
| Third-party binary downloads | Not added |
| Manual validation | Required |
| Leak validation | Manual/out-of-band |
| External browsing | Gated/fail-closed |
| Clearnet fallback | Denied |
| Proxy bypass | Denied |
| Anonymity | Not guaranteed |
| Production readiness | Not production ready |
| Public release | Not ready |

**Confirmation/doc-check only.** No Rust runtime behavior added. No fabricated CONFIRMED results. Public release not ready.

Likely next branch: `feature/private-alpha-manual-run-attempt`

## Private-Alpha Manual Run Attempt (`feature/private-alpha-manual-run-attempt`)

Document: [private-alpha-manual-run-attempt.md](private-alpha-manual-run-attempt.md)

Prototype check: `./scripts/ltor-prototype.sh private-alpha-manual-run-attempt-check` (doc-check only; CI network-free and signing-free; no signing, notarization, release automation, Tor/CEF bundling, live execution, packaging distribution, fabricated run results, or public release claims).

| Topic | Manual run finding |
|-------|-------------------|
| Status | Manual run attempt checkpoint — not public release |
| Public release decision | Not ready |
| Purpose | Prepare first conservative real local app run attempt |
| Default run status | NOT RUN / PENDING |
| Tor | Developer-supplied — not bundled |
| CEF SDK | External — not bundled |
| Signing/notarization | Not added |
| Release automation | Not added |
| Third-party binary downloads | Not added |
| Manual validation | Required |
| Leak validation | Manual/out-of-band |
| External browsing | Gated/fail-closed |
| Clearnet fallback | Denied |
| Proxy bypass | Denied |
| Anonymity | Not guaranteed |
| Production readiness | Not production ready |
| Public release | Not ready |

**Manual run attempt/doc-check only.** No Rust runtime behavior added. No fabricated PASS/CONFIRMED results. Public release not ready.

See [private-alpha-manual-run-results.md](private-alpha-manual-run-results.md) for honest manual run results (app NOT CONFIRMED; public release not ready).

See [private-alpha-local-env-setup-guide.md](private-alpha-local-env-setup-guide.md) for the local environment setup guide (doc-check only; setup default NOT RUN/PENDING; public release not ready). CI-safe check: `./scripts/ltor-prototype.sh private-alpha-local-env-setup-guide-check`.

See [private-alpha-local-env-validation-results.md](private-alpha-local-env-validation-results.md) for honest local environment validation results (Tor/CEF BLOCKED; app NOT CONFIRMED; public release not ready). CI-safe check: `./scripts/ltor-prototype.sh private-alpha-local-env-validation-results-check`.

See [private-alpha-local-cef-env-wire-up.md](private-alpha-local-cef-env-wire-up.md) for local CEF environment wire-up (doc-check only; `LTOR_CEF_ROOT` default BLOCKED; public release not ready). CI-safe check: `./scripts/ltor-prototype.sh private-alpha-local-cef-env-wire-up-check`.

See [private-alpha-local-tor-env-wire-up.md](private-alpha-local-tor-env-wire-up.md) for local Tor environment wire-up (doc-check only; `tor`/`LTOR_TOR_BINARY` default BLOCKED; public release not ready). CI-safe check: `./scripts/ltor-prototype.sh private-alpha-local-tor-env-wire-up-check`.

See [private-alpha-local-env-recheck.md](private-alpha-local-env-recheck.md) for combined local environment recheck (honest recording; Tor/CEF BLOCKED; env NOT READY; app NOT CONFIRMED; public release not ready). CI-safe check: `./scripts/ltor-prototype.sh private-alpha-local-env-recheck-check`.

See [private-alpha-local-env-blocker-resolution-plan.md](private-alpha-local-env-blocker-resolution-plan.md) for local environment blocker-resolution plan (ordered CEF/Tor prerequisite resolution; public release not ready). CI-safe check: `./scripts/ltor-prototype.sh private-alpha-local-env-blocker-resolution-plan-check`.

See [private-alpha-local-env-blocker-follow-up.md](private-alpha-local-env-blocker-follow-up.md) for local environment blocker follow-up (honest recording; no blockers resolved; app-run retry blocked; public release not ready). CI-safe check: `./scripts/ltor-prototype.sh private-alpha-local-env-blocker-follow-up-check`.

See [private-alpha-local-prereq-install-notes.md](private-alpha-local-prereq-install-notes.md) for local prerequisite install notes (developer-supplied Tor/CEF setup outside repo; public release not ready). See [private-alpha-local-prereq-blocked-record.md](private-alpha-local-prereq-blocked-record.md) for prerequisite blocked record (prerequisites still BLOCKED; app-run retry blocked). See [private-alpha-local-prereq-local-setup-guide.md](private-alpha-local-prereq-local-setup-guide.md) for local prerequisite setup guide (manual Tor/CEF configuration outside repo). See [private-alpha-local-prereq-setup-status-record.md](private-alpha-local-prereq-setup-status-record.md) for prerequisite setup status record (prerequisites still BLOCKED; app-run retry blocked). See [private-alpha-local-prereq-manual-action-checklist.md](private-alpha-local-prereq-manual-action-checklist.md) for prerequisite manual action checklist (doc-check only; manual Tor/CEF actions outside repo; public release not ready). See [private-alpha-local-prereq-action-status-record.md](private-alpha-local-prereq-action-status-record.md) for prerequisite action status record (prerequisites still BLOCKED; app-run retry blocked). See [private-alpha-local-prereq-final-blocked-summary.md](private-alpha-local-prereq-final-blocked-summary.md) for prerequisite final blocked summary (pause app-run work; prerequisites still BLOCKED). See [private-alpha-local-prereq-recheck.md](private-alpha-local-prereq-recheck.md) for prerequisite recheck (Tor/CEF PASS; app NOT CONFIRMED; public release not ready). See [private-alpha-local-app-run-retry.md](private-alpha-local-app-run-retry.md) for the app-run retry record (app run ATTEMPTED; Keychain prompt DENIED; app closed on its own; CEF proxy apply NOT PERFORMED; app NOT CONFIRMED; public release not ready). CI-safe checks: `./scripts/ltor-prototype.sh private-alpha-local-prereq-install-notes-check`, `./scripts/ltor-prototype.sh private-alpha-local-prereq-blocked-record-check`, `./scripts/ltor-prototype.sh private-alpha-local-prereq-local-setup-guide-check`, `./scripts/ltor-prototype.sh private-alpha-local-prereq-setup-status-record-check`, `./scripts/ltor-prototype.sh private-alpha-local-prereq-manual-action-checklist-check`, `./scripts/ltor-prototype.sh private-alpha-local-prereq-action-status-record-check`, `./scripts/ltor-prototype.sh private-alpha-local-prereq-final-blocked-summary-check`, `./scripts/ltor-prototype.sh private-alpha-local-prereq-recheck-check`, `./scripts/ltor-prototype.sh private-alpha-local-app-run-retry-check`.

Likely next branch: `feature/private-alpha-app-run-retry` (if prerequisites configured) or pause app-run work and continue non-runtime scaffolding (if still blocked)

## Storage

| Hook | CEF / Chromium integration point | Rust policy source | Notes |
|------|----------------------------------|--------------------|-------|
| `ephemeral_profile_directory` | `CefSettings.user_data_path` | `ltor-storage-policy` | Session profile under validated app root |
| `session_only_cache` | Cache path + persistence flags | `ltor-storage-policy` | No persistent HTTP/media cache by default |
| `cookie_clearing` | `CefCookieManager::DeleteCookies` | `ltor-storage-policy`, `ltor-session` | New Identity + close |
| `local_storage_clearing` | Storage partition wipe | `ltor-storage-policy` | Session-only by default |
| `indexeddb_clearing` | IndexedDB deletion | `ltor-storage-policy` | Session-only by default |
| `service_worker_clearing` | SW unregister + cache storage | `ltor-storage-policy` | Session-only by default |
| `permissions_clearing` | Content settings / permission store | `ltor-storage-policy` | Session-only by default |
| `downloads_metadata_clearing` | Download metadata store wipe | `ltor-download-policy` | No persistent download history |

**Wipe triggers:** New Identity, browser close, and validated `WipePlan` execution under `app_storage_root`.

## Fingerprinting

| Hook | CEF / Chromium integration point | Rust policy source | Notes |
|------|----------------------------------|--------------------|-------|
| `webrtc_disabled` | Chromium feature disable | `ltor-fingerprint-policy` | Standard default |
| `webgl_restricted` | GPU / WebGL policy | `ltor-fingerprint-policy` | Restrict or disable |
| `canvas_permission_gate` | Permission handler + canvas policy | `ltor-fingerprint-policy` | Gate readback surfaces |
| `audio_restrictions` | AudioContext policy | `ltor-fingerprint-policy` | Restrict audio fingerprinting |
| `timezone_language_normalization` | `Accept-Language`, timezone overrides | `ltor-fingerprint-policy` | Cohort normalization |
| `user_agent_normalization` | `CefSettings.user_agent` | `ltor-fingerprint-policy` | Stable cohort UA |
| `font_exposure_restrictions` | Font enumeration limits | `ltor-fingerprint-policy` | Reduce font probing |
| `window_size_letterboxing` | Views metrics bucketing | `ltor-fingerprint-policy` | Letterbox / bucket sizes |
| `media_devices_blocking` | `navigator.mediaDevices` policy | `ltor-fingerprint-policy` | Block enumeration |

Fingerprint policy reduces common fingerprinting risk but does not guarantee anonymity.

## Tracker Blocking

| Hook | CEF / Chromium integration point | Rust policy source | Notes |
|------|----------------------------------|--------------------|-------|
| `request_interception` | `CefRequestHandler::OnBeforeResourceLoad` | `ltor-tracker-policy` | Subresource + navigation filtering |
| `third_party_classification` | Origin / site classification | `ltor-tracker-policy` | First-party vs third-party |
| `cookie_policy` | Third-party cookie blocking | `ltor-tracker-policy` | Block third-party cookies |
| `filter_list_placeholder` | Built-in rules + future lists | `ltor-tracker-policy` | External lists disabled by default |
| `redirect_tracker_placeholder` | Redirect chain inspection | `ltor-tracker-policy` | Block redirect trackers |
| `social_widget_blocking` | Subresource blocking | `ltor-tracker-policy` | Social widget categories |

Future work may add filter-list loading. Default policy uses built-in cohort rules only.

## Site Isolation

| Hook | CEF / Chromium integration point | Rust policy source | Notes |
|------|----------------------------------|--------------------|-------|
| `storage_partition_strategy` | Chromium storage partitions | `ltor-isolation-policy` | Per-site session partitions |
| `first_party_context_model` | `SiteInstance` / site key mapping | `ltor-isolation-policy` | First-party identity |
| `per_site_cookie_jar` | Cookie store partitioning | `ltor-isolation-policy` | Isolate third-party cookies |
| `new_identity_context_clearing` | Partition reset on New Identity | `ltor-isolation-policy`, `ltor-session` | Clear site contexts |
| `tor_circuit_isolation_placeholder` | Future Tor circuit mapping | `ltor-isolation-policy`, `ltor-tor` | Disabled by default |

## Navigation

| Hook | CEF / Chromium integration point | Rust policy source | Notes |
|------|----------------------------------|--------------------|-------|
| `before_browse_handler` | `CefRequestHandler::OnBeforeBrowse` | `ltor-navigation-policy` | Primary navigation gate |
| `scheme_validation` | `OnBeforeBrowse` scheme checks | `ltor-navigation-policy` | Block `file://`, extensions, external |
| `tor_readiness_lock` | Navigation gate + Tor status bridge | `ltor-navigation-policy`, `ltor-tor` | Block until Tor Ready |
| `new_identity_wipe_lock` | Navigation gate during wipe | `ltor-navigation-policy`, `ltor-session` | Block during New Identity |
| `external_scheme_blocking` | External protocol handlers | `ltor-navigation-policy` | `mailto`, `tel`, `magnet`, etc. |

Navigation policy defers permitted HTTPS/onion loads until CEF enforcement exists. The shell must not claim pages are protected until handlers are wired.

Placeholder navigation wiring (`navigation_gate.hpp` / `navigation_gate.cpp`) routes shell and CEF runtime scaffold requests through `CefPlaceholderHookHandler::before_navigation` and the action gate adapter. This is not active CEF enforcement — real `OnBeforeBrowse` callbacks remain future work.

## Downloads

| Hook | CEF / Chromium integration point | Rust policy source | Notes |
|------|----------------------------------|--------------------|-------|
| `cef_download_handler` | `CefDownloadHandler` | `ltor-download-policy` | Download lifecycle |
| `metadata_persistence_rules` | Download metadata store | `ltor-download-policy` | No persistent metadata by default |
| `same_session_resume_only` | Resume token lifetime | `ltor-download-policy` | `SameSessionOnly` default |
| `dangerous_file_warning` | Confirmation UI placeholder | `ltor-download-policy` | Executables / risky types |
| `partial_download_wipe` | Partial file + tracking cleanup | `ltor-download-policy`, `ltor-session` | New Identity + close |

Completed files may remain at a user-chosen destination. The browser should not keep long-term download history by default.

## Planned Handler Wiring Order

1. Load and validate Rust policy bundle (Tor required, no persistence, security level).
2. Start or connect to Tor; wait for `Ready`.
3. Build `CefPolicyEnforcementPlan` from policy bundle.
4. Apply `CefSettings`, command-line switches, and request context defaults.
5. Register `CefRequestHandler`, `CefDownloadHandler`, permission handlers.
6. Create ephemeral profile and browser contexts.
7. Unlock navigation only when Tor Ready and handlers are registered.
8. On New Identity / close, run storage + download wipe hooks before new session.

## What Remains Placeholder

- Real `CefInitialize` / `CefShutdown`
- Linking `libcef` and `libcef_dll_wrapper`
- Runtime handler registration
- Storage partition creation and deletion
- Request interception with live tracker rules
- Download manager file writes
- Malware/phishing scan integration
- Tor control port circuit rotation inside CEF session

## Verification Before CEF Integration

Run the Rust policy enforcement harness before wiring real CEF handlers:

```sh
cargo test -p ltor-policy-tests
```

The harness (`crates/ltor-policy-tests`) verifies coordinated privacy defaults across navigation, downloads, tracker blocking, fingerprinting, storage, site isolation, Tor readiness gating, and New Identity planning. It does not require CEF binaries, Tor runtime, or live network access.

Storage wipe verification (`storage_wipe_verification`) exercises session wipe planning and best-effort cleanup of scoped temporary test profiles. It does not perform OS-level secure deletion and does not replace future CEF storage handler enforcement.

`NativeEnforcementStateMachine` in `ltor-native-bridge` coordinates startup, policy load, Tor readiness, session wipe, and action eligibility (navigation, downloads, New Identity, shutdown, policy reload placeholder). It gates browsing before CEF hooks are wired and exports `enforcement_state.json` for the native placeholder shell.

`NativeActionGateAdapter` wraps the state machine with stable request/response structs and exports `action_gate_summary.json` for C++ placeholder inspection. Future CEF hooks should call the adapter rather than duplicating gating logic.

C++ hook interface stubs (`cef_hook_interfaces.hpp` / `cef_hook_interfaces.cpp`) define planned callback boundaries without CEF headers. `CefActionGateHookAdapter` maps hook requests to action gate summary decisions for placeholder startup inspection.

`NativeRuntimeShell` (`runtime_shell.hpp` / `runtime_shell.cpp`) centralizes native startup sequencing: config and bridge summaries, enforcement/action-gate state, CEF hook stub availability, Tor runtime pending status, and browser window placeholder state. It prints a concise **prototype status dashboard** at startup (Tor & browsing, policy & enforcement, CEF runtime inactive, readiness) and documents launch modes (`placeholder_only`, `cef_runtime_required`, `tor_runtime_required`, `future_full_runtime`) without launching CEF or Tor.

`ltor-cef-runtime` (`apps/desktop/cef/`) is a separate **local-only CEF browser runtime scaffold** built only when `LTOR_ENABLE_LOCAL_CEF=ON` and `LTOR_CEF_ROOT` is valid. It models future browser window lifecycle placeholders and hook connection points. It is not built in CI and is not a fully functional browser.

Privacy leak test fixtures (`ltor_policy_tests::leak_tests`) model planned runtime leak validation categories (DNS, clearnet, WebRTC, storage, fingerprint, telemetry, downloads, file URLs, external protocols). Normal CI runs policy/static tests only; runtime validation rows map to future CEF/Tor hook wiring documented here.

Optional Tor runtime launch scaffold (`ltor_tor::runtime`) models local binary detection and launch planning behind `LTOR_RUN_TOR_RUNTIME_TESTS=1`. It does not spawn Tor in CI. See `docs/tor-runtime.md`. Private-alpha bootstrap readiness after the minimal gated `tor --version` success is planning-only in [private-alpha-tor-bootstrap-readiness-plan.md](private-alpha-tor-bootstrap-readiness-plan.md) — Tor bootstrap remains **NOT CONFIRMED**; CEF proxy apply and external browsing remain out of scope; public release remains **BLOCKED**.

`NativeTorRuntimeSummary` (`ltor-tor-runtime-summary` → `tor_runtime_summary.json`) exposes planning state to the native shell separately from live `tor_status.json` lifecycle status.

`NativeStartPageSummary` (`ltor-start-page-summary` → `start_page_summary.json`) composes Tor-gated start page status for the native shell and UI placeholder when browsing is locked.

See `docs/security-tests.md` for the expectation matrix and `docs/leak-testing.md` for fixture details.

## Related Documents

- `docs/architecture.md` — system architecture and policy crate overview
- `docs/security-tests.md` — planned enforcement verification tests
- `docs/visible-prototype.md` — native/UI status dashboard and roadmap milestones
- `apps/desktop/cef/README.md` — CEF SDK setup and scaffolding notes
- `apps/desktop/native/README.md` — native host and enforcement summary output
