# Tor Runtime Supervision Plan

L.T.O.R is a **Tor-first experimental privacy browser prototype**. This document defines the **conservative Tor runtime supervision plan** for future Tor-first browsing enforcement.

**Tor browsing is not active yet.** v0.1.1 private alpha ships standalone bundled CEF, a locked local start page, clean shutdown diagnostics, and ephemeral CEF storage — **Tor is not launched**. This plan prepares lifecycle states, browsing gates, diagnostics, and CI-safe checks before real supervision is implemented (`feature/tor-runtime-supervision-plan`).

**Does not guarantee anonymity.** **Manual validation required.** **Not production ready.** **Not intended for high-risk browsing.**

Validated by `./scripts/check-tor-runtime-supervision-plan.sh` (CI-safe; no Tor spawn, network, or signing).

## Purpose

After v0.1.1 private alpha packaging, maintainers need a documented path from **CEF-local private alpha** to **Tor-verified browsing unlock** without overclaiming readiness today.

This plan provides:

- Tor supervision lifecycle states and browsing gate rules
- Scaffold diagnostics (`tor_supervision_enabled: scaffold_only`, etc.)
- Rust API in `crates/ltor-tor/src/supervision.rs`
- CEF proxy/runtime reporting hooks (planning only)
- CI-safe documentation and wording checks

It does **not**:

- spawn or supervise Tor processes in normal CI
- bundle Tor binaries
- enable external browsing
- make live external network calls
- claim Tor browsing works today

## Current Status (v0.1.1 private alpha baseline)

| Area | Today |
|------|-------|
| Standalone bundled CEF `L.T.O.R.app` | Local private-alpha artifact when explicitly built |
| Local CEF window / locked start page | Manual local validation only |
| Tor process supervision | **Not implemented** — scaffold/plan only |
| Tor launch in normal validation | **false** |
| Tor binary bundled | **false** |
| Tor bootstrap verified | **false** |
| Browsing locked until Tor ready | **true** |
| Clearnet fallback | **false** — no clearnet fallback |
| External browsing | **disabled/deferred** |
| CEF SOCKS proxy enforcement | **planned/scaffolded** — not applied at runtime |

## Tor Supervision Lifecycle States

Primary enum: `ltor_tor::TorSupervisionState` (`crates/ltor-tor/src/supervision.rs`).

| State | Meaning | Browsing gate (default policy) |
|-------|---------|--------------------------------|
| `not_configured` | No Tor binary/config ready for supervision | Locked; no external browsing |
| `tor_binary_missing` | Config references a Tor binary that is missing | Locked; no external browsing |
| `tor_config_detected` | Developer Tor binary path detected; launch not opted in | Locked; no external browsing |
| `launch_deferred` | Launch explicitly deferred (opt-in/env gating) | Locked; no external browsing |
| `launching` | Launch requested/planned; process supervision not wired | Locked; no external browsing |
| `bootstrap_in_progress` | Bootstrap monitoring planned/in progress | Locked; no external browsing |
| `bootstrap_complete` | Bootstrap complete in planning only; CEF proxy still pending | Locked for external browsing; CEF proxy enforcement still placeholder |
| `failed` | Supervision or bootstrap failed | Locked; no clearnet fallback |
| `stopped` | Tor stopped or not running | Locked; no external browsing |

**Browsing must remain locked until Tor is verified ready** under default L.T.O.R policy (`ltor_core::DEFAULT_BROWSING_LOCKED_UNTIL_TOR_READY`).

**No clearnet fallback.** **No external browsing** while Tor is missing or not ready.

## Scaffold Diagnostics

Default diagnostics (`TorSupervisionDiagnostics::scaffold_defaults()`):

| Field | Default | Notes |
|-------|---------|-------|
| `tor_supervision_enabled` | `scaffold_only` | Real supervision not enabled |
| `tor_launch_in_normal_validation` | `false` | Normal CI/docs checks do not launch Tor |
| `tor_binary_bundled` | `false` | Tor is never bundled in artifacts |
| `tor_bootstrap_verified` | `false` | Bootstrap is not verified in scaffold |
| `browsing_locked_until_tor_ready` | `true` | Tor-first gate default |
| `clearnet_fallback_allowed` | `false` | Fail closed |
| `external_browsing_allowed` | `false` | External browsing disabled/deferred |
| `supervision_state` | `not_configured` | Until live supervision exists |

CEF runtime reports the same fields in `CefRuntimeConfigSummary` and `CefTorProxySettingsSummary` (see `apps/desktop/cef/src/cef_proxy_settings.cpp`).

Session placeholder: `BrowserSession::tor_supervision_diagnostics()` and `BrowserSession::tor_detection_diagnostics()` (`crates/ltor-session`).

### Passive Tor binary/config detection (`feature/tor-binary-detection-scaffold`)

Rust API: `ltor_tor::detect_passive_tor_configuration()` (`crates/ltor-tor/src/detection.rs`).

| Field | Default | Notes |
|-------|---------|-------|
| `tor_binary_configured` | `false` | `LTOR_TOR_BINARY` unset in CI |
| `tor_binary_path_label` | `not_configured` | Safe label — never raw filesystem paths |
| `tor_binary_detected` | `false` | Passive file check when env path set |
| `tor_config_source` | `default_policy` / `env` | Config origin |
| `tor_socks_endpoint_configured` | `true` | Default loopback endpoint planned |
| `tor_control_port_configured` | `false` | Only when `LTOR_TOR_CONTROL_PORT` set |
| `tor_detection_mode` | `passive_only` | No spawn, no network |
| `tor_detection_launches_process` | `false` | Never launches Tor |
| `tor_detection_makes_network_calls` | `false` | No Tor/control-port connections |
| `tor_browsing_enabled` | `false` | Tor browsing not active yet |

**Passive detection does not prove Tor bootstrap, SOCKS reachability, or anonymity.** Browsing remains locked until a future branch verifies bootstrap and wires CEF proxy enforcement. **No clearnet fallback.**

### Tor bootstrap readiness scaffold (`feature/tor-bootstrap-readiness-scaffold`)

Rust API: `ltor_tor::resolve_passive_bootstrap_readiness()` (`crates/ltor-tor/src/bootstrap_readiness.rs`).

| Field | Default | Notes |
|-------|---------|-------|
| `tor_bootstrap_check_mode` | `scaffold_only` | No live control-port checks in normal validation |
| `tor_control_connection_attempted` | `false` | Control port never connected in CI |
| `tor_control_auth_attempted` | `false` | No control authentication |
| `tor_bootstrap_percent_label` | `not_checked` / `unknown` | Safe label — not a live bootstrap percent |
| `tor_bootstrap_status_label` | see states below | Planning label only |
| `tor_bootstrap_verified` | `false` | Bootstrap is not verified yet |
| `tor_browsing_unlocked_by_bootstrap` | `false` | Browsing stays locked |
| `browsing_locked_until_tor_ready` | `true` | Tor-first gate default |
| `external_browsing_allowed` | `false` | External browsing disabled/deferred |
| `clearnet_fallback_allowed` | `false` | Fail closed |

**Bootstrap readiness states** (planning vocabulary — not verified in normal validation):

| Label | Meaning |
|-------|---------|
| `bootstrap_not_checked` | Default scaffold; no bootstrap check performed |
| `control_port_not_configured` | Binary/env present but `LTOR_TOR_CONTROL_PORT` unset |
| `control_connection_deferred` | Control port configured; connection deferred (no socket) |
| `bootstrap_status_unknown` | Future live check could not determine status |
| `bootstrap_in_progress` | Future mapping when Tor is bootstrapping |
| `bootstrap_complete` | Future mapping when bootstrap completes (still unverified in scaffold) |
| `bootstrap_failed` | Future mapping when bootstrap fails |

**Bootstrap readiness does not prove Tor bootstrap, anonymity, or public release readiness.** Control-port connection is **deferred**. CEF proxy enforcement is still required before real browsing. **Tor browsing is not active yet.**

### CEF Tor proxy settings scaffold (`feature/cef-tor-proxy-settings-scaffold`)

Rust API: `ltor_tor::plan_cef_tor_proxy_settings()` (`crates/ltor-tor/src/proxy.rs`).

C++ planning API: `apply_cef_tor_proxy_settings_scaffold_defaults()` (`apps/desktop/cef/src/cef_proxy_settings.cpp`).

C++ policy API: `ltor_cef::build_cef_tor_proxy_settings_policy_summary()` (`apps/desktop/cef/src/cef_tor_proxy_settings.cpp`).

Session API: `BrowserSession::cef_tor_proxy_settings_policy_diagnostics()`.

| Field | Default | Notes |
|-------|---------|-------|
| `cef_proxy_mode` | `tor_socks_planned` | SOCKS routing planned only |
| `cef_proxy_scheme` | `socks5` | Intended Chromium proxy scheme |
| `cef_proxy_host_label` | `127.0.0.1` | Loopback SOCKS host label |
| `cef_proxy_port_label` | `9050` | Default Tor SOCKS port label |
| `cef_proxy_dns_mode` | `socks5_remote_dns_required` | Remote DNS through SOCKS required before browsing |
| `cef_proxy_bypass_list_policy` | `no_bypass_planned` | No proxy bypass in Tor mode |
| `cef_proxy_applied_to_command_line` | `false` | Flags not passed to `CefInitialize` yet |
| `cef_proxy_enforcement_enabled` | `false` | Runtime proxy enforcement disabled |
| `cef_proxy_requires_tor_bootstrap` | `true` | Bootstrap verification required before unlock |
| `cef_proxy_waits_for_tor_ready` | `true` | Browsing waits for Tor readiness |
| `cef_external_browsing_unlocked` | `false` | External browsing disabled/deferred |
| `cef_tor_proxy_settings_state` | `blocked_until_tor_ready` | Policy scaffold blocks live apply until Tor ready |
| `cef_tor_proxy_live_apply_enabled` | `false` | CefInitialize proxy hook not live |
| `cef_tor_proxy_no_clearnet_fallback` | `true` | No direct clearnet fallback |
| `cef_tor_proxy_bypass_list_empty` | `true` | No proxy bypass rules |
| `cef_tor_proxy_handler_hook_wired` | `false` | Proxy handler not registered |

**Intended future CEF flag shape (not applied yet):** `--proxy-server=socks5://127.0.0.1:9050` with `--host-resolver-rules=MAP * ~NOTFOUND , EXCLUDE localhost` for remote DNS through SOCKS5.

**CEF traffic is not routed through Tor yet.** This does not prove anonymity or public release readiness. **No clearnet fallback.** **No proxy bypass** in Tor mode.

### Tor-readiness gated runtime scaffold (`feature/tor-readiness-gated-runtime-scaffold`)

Rust API: `ltor_tor::plan_tor_readiness_gated_runtime()` (`crates/ltor-tor/src/readiness_gate.rs`).

C++ API: `ltor_cef::build_cef_tor_readiness_gate_summary()` (`apps/desktop/cef/src/cef_tor_readiness_gate.cpp`).

Session API: `BrowserSession::cef_tor_readiness_gate_diagnostics()`.

| Field | Default | Notes |
|-------|---------|-------|
| `tor_readiness_gate_enabled` | `true` | Gate active as diagnostics |
| `tor_readiness_current_state` | `not_ready` | Passive scaffold state |
| `cef_proxy_apply_blocked_until_tor_ready` | `true` | Live CEF proxy apply blocked |
| `external_navigation_blocked_until_tor_ready` | `true` | External browsing blocked |
| `direct_clearnet_fallback_allowed` | `false` | No clearnet fallback |
| `proxy_bypass_allowed` | `false` | No proxy bypass rules |
| `network_validation_performed` | `false` | No DNS/network validation in CI |
| `manual_validation_required` | `true` | Manual validation required later |

**Tor is not launched and external browsing remains blocked until Tor readiness is verified.** CEF proxy settings remain planned but not live-applied.

### Opt-in local Tor launch scaffold (`feature/tor-runtime-opt-in-local-launch-scaffold`)

Rust API: `ltor_tor::plan_tor_opt_in_local_launch()` (`crates/ltor-tor/src/opt_in_launch.rs`).

| Field | Default | Notes |
|-------|---------|-------|
| `tor_local_launch_enabled_by_default` | `false` | No auto-launch |
| `tor_spawn_attempted` | `false` | No Tor spawn in CI/default runtime |
| `tor_control_port_used` | `false` | Control port not used |
| `tor_launch_unlocks_external_browsing` | `false` | Launch does not unlock browsing |
| `cef_proxy_apply_after_launch` | `false` | CEF proxy not applied after launch |

**No bundled Tor binary. Explicit private-alpha opt-in required for future local launch validation.**

### CEF navigation/policy hooks scaffold (`feature/cef-navigation-policy-hooks`)

C++ API: `ltor_cef::build_cef_navigation_policy_hooks_summary()` (`apps/desktop/cef/src/cef_navigation_policy_hooks.cpp`).

Session API: `BrowserSession::cef_navigation_policy_diagnostics()`.

| Field | Default | Notes |
|-------|---------|-------|
| `cef_navigation_policy_hooks_present` | `true` | Handler coverage documented |
| `cef_navigation_default_action` | `block_external_until_tor_ready` | Main-frame navigation |
| `cef_resource_load_policy` | `block_external_until_tor_ready` | Subresource loads |
| `cef_popup_policy` | `block` | Popups/new windows |
| `cef_download_policy` | `block` | Downloads |
| `cef_external_protocol_policy` | `block` | mailto/magnet/etc. |
| `cef_permission_prompt_policy` | `deny` | Permission prompts |
| `cef_local_file_policy` | `allow_packaged_start_page_only` | Packaged local start page only |
| `cef_policy_enforcement_mode` | `locked_scaffold` | Not live enforcement |
| `cef_policy_allows_external_browsing` | `false` | External browsing disabled/deferred |

**Policy hooks are scaffolded only** — CEF callbacks are not registered. External browsing remains disabled/deferred. Tor routing is not active. Policy hooks are required before any future browsing unlock. **Manual validation required.** This does not prove anonymity or public release readiness.

### CEF download permission policy scaffold (`feature/cef-download-permission-policy`)

C++ API: `ltor_cef::build_cef_download_permission_policy_summary()` (`apps/desktop/cef/src/cef_download_permission_policy.cpp`).

Session API: `BrowserSession::cef_download_permission_diagnostics()`.

| Field | Default | Notes |
|-------|---------|-------|
| `cef_download_permission_policy_present` | `true` | Scaffold present |
| `cef_download_permission_default` | `deny` | Default-deny for private alpha |
| `cef_download_permission_enforcement_mode` | `locked_scaffold` | Not live enforcement |
| `cef_download_handler_hook_wired` | `false` | CefDownloadHandler not registered |
| `cef_download_save_dialog_allowed` | `false` | No save dialog |
| `cef_download_permission_allows_downloads` | `false` | Downloads denied by default |

**Downloads are blocked by default** in the private alpha scaffold. No save dialog, file chooser, or active download flow. Manual validation required. This does not prove anonymity or public release readiness.

### CEF popup/new-window policy scaffold (`feature/cef-popup-window-policy`)

C++ API: `ltor_cef::build_cef_popup_window_policy_summary()` (`apps/desktop/cef/src/cef_popup_window_policy.cpp`).

Session API: `BrowserSession::cef_popup_window_policy_diagnostics()`.

| Field | Default | Notes |
|-------|---------|-------|
| `cef_popup_window_policy_present` | `true` | Scaffold present |
| `cef_popup_window_permission_default` | `deny` | Default-deny for private alpha |
| `cef_popup_window_permission_enforcement_mode` | `locked_scaffold` | Not live enforcement |
| `cef_popup_handler_hook_wired` | `false` | CefLifeSpanHandler not registered |
| `cef_popup_permission_allows_popups` | `false` | Popups/new windows denied by default |

**Popups, target=_blank windows, new tabs, and secondary browser windows are blocked by default** in the private alpha scaffold. No system browser fallback. Manual validation required. This does not prove anonymity or public release readiness.

### CEF JavaScript dialog policy scaffold (`feature/cef-javascript-dialog-policy`)

C++ API: `ltor_cef::build_cef_javascript_dialog_policy_summary()` (`apps/desktop/cef/src/cef_javascript_dialog_policy.cpp`).

Session API: `BrowserSession::cef_javascript_dialog_policy_diagnostics()`.

| Field | Default | Notes |
|-------|---------|-------|
| `cef_javascript_dialog_policy_present` | `true` | Scaffold present |
| `cef_javascript_dialog_permission_default` | `auto_dismiss` | Default auto-dismiss for private alpha |
| `cef_javascript_dialog_permission_enforcement_mode` | `locked_scaffold` | Not live enforcement |
| `cef_javascript_dialog_permission_allows_dialogs` | `false` | Dialogs denied/auto-dismissed by default |

**Alert, confirm, prompt, and beforeunload JavaScript dialogs are auto-dismissed by default** in the private alpha scaffold. No native modal UI. Manual validation required. This does not prove anonymity or public release readiness.

### CEF context menu policy scaffold (`feature/cef-context-menu-policy`)

C++ API: `ltor_cef::build_cef_context_menu_policy_summary()` (`apps/desktop/cef/src/cef_context_menu_policy.cpp`).

Session API: `BrowserSession::cef_context_menu_policy_diagnostics()`.

| Field | Default | Notes |
|-------|---------|-------|
| `cef_context_menu_policy_present` | `true` | Scaffold present |
| `cef_context_menu_permission_default` | `suppress` | Default suppress for private alpha |
| `cef_context_menu_permission_enforcement_mode` | `locked_scaffold` | Not live enforcement |
| `cef_context_menu_permission_allows_menus` | `false` | Menus suppressed by default |

**Right-click context menus and menu commands are suppressed by default** in the private alpha scaffold. No open/save/download/copy-link/inspect/print/view-source actions. Manual validation required. This does not prove anonymity or public release readiness.

### CEF DevTools/inspection policy scaffold (`feature/cef-devtools-policy`)

C++ API: `ltor_cef::build_cef_devtools_policy_summary()` (`apps/desktop/cef/src/cef_devtools_policy.cpp`).

Session API: `BrowserSession::cef_devtools_policy_diagnostics()`.

| Field | Default | Notes |
|-------|---------|-------|
| `cef_devtools_policy_present` | `true` | Scaffold present |
| `cef_devtools_permission_default` | `deny` | Default deny for private alpha |
| `cef_devtools_permission_enforcement_mode` | `locked_scaffold` | Not live enforcement |
| `cef_devtools_permission_allows_devtools` | `false` | DevTools denied by default |
| `cef_devtools_remote_debugging_port_exposed` | `false` | No remote debugging ports |

**DevTools, inspect element, and remote debugging are denied by default** in the private alpha scaffold. No developer/debug UI or remote debugging ports. Manual validation required. This does not prove anonymity or public release readiness.

### CEF clipboard policy scaffold (`feature/cef-clipboard-policy`)

C++ API: `ltor_cef::build_cef_clipboard_policy_summary()` (`apps/desktop/cef/src/cef_clipboard_policy.cpp`).

Session API: `BrowserSession::cef_clipboard_policy_diagnostics()`.

| Field | Default | Notes |
|-------|---------|-------|
| `cef_clipboard_policy_present` | `true` | Scaffold present |
| `cef_clipboard_permission_default` | `deny` | Default deny for private alpha |
| `cef_clipboard_permission_enforcement_mode` | `locked_scaffold` | Not live enforcement |
| `cef_clipboard_permission_allows_clipboard` | `false` | Clipboard denied by default |
| `cef_clipboard_native_permission_prompt_allowed` | `false` | No native clipboard prompts |

**Clipboard read/write and copy/cut/paste commands are denied by default** in the private alpha scaffold. No JavaScript clipboard access, browser command paths, or native permission prompts. Manual validation required. This does not prove anonymity or public release readiness.

### CEF file dialog policy scaffold (`feature/cef-file-dialog-policy`)

C++ API: `ltor_cef::build_cef_file_dialog_policy_summary()` (`apps/desktop/cef/src/cef_file_dialog_policy.cpp`).

Session API: `BrowserSession::cef_file_dialog_policy_diagnostics()`.

| Field | Default | Notes |
|-------|---------|-------|
| `cef_file_dialog_policy_present` | `true` | Scaffold present |
| `cef_file_dialog_permission_default` | `deny` | Default deny for private alpha |
| `cef_file_dialog_permission_enforcement_mode` | `locked_scaffold` | Not live enforcement |
| `cef_file_dialog_permission_allows_file_dialogs` | `false` | File dialogs denied by default |
| `cef_file_dialog_native_chooser_allowed` | `false` | No native file chooser |

**Open/save/upload/directory file dialogs are denied by default** in the private alpha scaffold. No native file chooser, save dialog, or upload prompt. Manual validation required. This does not prove anonymity or public release readiness.

### CEF permission request policy scaffold (`feature/cef-permission-request-policy`)

C++ API: `ltor_cef::build_cef_permission_request_policy_summary()` (`apps/desktop/cef/src/cef_permission_request_policy.cpp`).

Session API: `BrowserSession::cef_permission_request_policy_diagnostics()`.

| Field | Default | Notes |
|-------|---------|-------|
| `cef_permission_request_policy_present` | `true` | Scaffold present |
| `cef_permission_request_default` | `deny` | Default deny for private alpha |
| `cef_permission_request_enforcement_mode` | `locked_scaffold` | Not live enforcement |
| `cef_permission_request_allows_permissions` | `false` | All requests denied by default |
| `cef_permission_request_native_prompt_allowed` | `false` | No native permission prompts |

**Geolocation, notifications, media capture, sensors, device, and unknown permission requests are denied by default** in the private alpha scaffold. No native permission prompts. Manual validation required. This does not prove anonymity or public release readiness.

### CEF media device policy scaffold (`feature/cef-media-device-policy`)

C++ API: `ltor_cef::build_cef_media_device_policy_summary()` (`apps/desktop/cef/src/cef_media_device_policy.cpp`).

Session API: `BrowserSession::cef_media_device_policy_diagnostics()`.

| Field | Default | Notes |
|-------|---------|-------|
| `cef_media_device_policy_present` | `true` | Scaffold present |
| `cef_media_device_permission_default` | `deny` | Default deny for private alpha |
| `cef_media_device_permission_enforcement_mode` | `locked_scaffold` | Not live enforcement |
| `cef_media_device_permission_allows_media_devices` | `false` | All media-device access denied by default |
| `cef_media_device_native_prompt_allowed` | `false` | No native camera/mic/screen prompts |
| `cef_media_device_macos_privacy_permissions_requested` | `false` | No macOS privacy permissions requested |

**Camera, microphone, audio/video/screen/display capture, device enumeration, and getUserMedia are denied by default** in the private alpha scaffold. Complements general permission-request policy. No native prompts or macOS privacy permissions. Manual validation required. This does not prove anonymity or public release readiness.

### CEF printing policy scaffold (`feature/cef-printing-policy`)

C++ API: `ltor_cef::build_cef_printing_policy_summary()` (`apps/desktop/cef/src/cef_printing_policy.cpp`).

Session API: `BrowserSession::cef_printing_policy_diagnostics()`.

| Field | Default | Notes |
|-------|---------|-------|
| `cef_printing_policy_present` | `true` | Scaffold present |
| `cef_printing_permission_default` | `deny` | Default deny/suppress for private alpha |
| `cef_printing_permission_enforcement_mode` | `locked_scaffold` | Not live enforcement |
| `cef_printing_permission_allows_printing` | `false` | All print operations denied by default |
| `cef_printing_native_prompt_allowed` | `false` | No native print dialogs |
| `cef_printing_local_file_output_allowed` | `false` | No local file/PDF output from print paths |

**Print dialog, preview, silent print, print-to-PDF, and system printer access are denied/suppressed by default** in the private alpha scaffold. No print file/PDF output paths are created. Manual validation required. This does not prove anonymity or public release readiness.

### CEF SSL/certificate policy scaffold (`feature/cef-ssl-certificate-policy-scaffold`)

C++ API: `ltor_cef::build_cef_ssl_certificate_policy_summary()` (`apps/desktop/cef/src/cef_ssl_certificate_policy.cpp`).

Session API: `BrowserSession::cef_ssl_certificate_policy_diagnostics()`.

| Field | Default | Notes |
|-------|---------|-------|
| `cef_ssl_certificate_policy_present` | `true` | Scaffold present |
| `cef_ssl_certificate_permission_default` | `fail_closed` | Default fail-closed for private alpha |
| `cef_ssl_certificate_permission_enforcement_mode` | `locked_scaffold` | Not live enforcement |
| `cef_ssl_certificate_permission_allows_bypass` | `false` | All certificate/TLS bypass denied by default |
| `cef_ssl_keychain_access_allowed` | `false` | No Keychain access |
| `cef_ssl_trust_store_automation_allowed` | `false` | No trust-store automation |
| `cef_ssl_certificate_fetch_allowed` | `false` | No certificate fetching |

**Certificate error bypass, exceptions, insecure TLS fallback, mixed-content bypass, and HSTS bypass are fail-closed by default** in the private alpha scaffold. No client certificate prompts or certificate viewer/export UI. No Keychain or trust-store automation. Manual validation required. This does not prove anonymity or public release readiness.

### CEF request/resource policy scaffold (`feature/cef-request-resource-policy-scaffold`)

C++ API: `ltor_cef::build_cef_request_resource_policy_summary()` (`apps/desktop/cef/src/cef_request_resource_policy.cpp`).

Session API: `BrowserSession::cef_request_resource_policy_diagnostics()`.

| Field | Default | Notes |
|-------|---------|-------|
| `cef_request_resource_policy_present` | `true` | Scaffold present |
| `cef_request_resource_permission_default` | `deny` | Default deny/block for private alpha |
| `cef_request_resource_permission_enforcement_mode` | `locked_scaffold` | Not live enforcement |
| `cef_request_resource_permission_allows_external_resources` | `false` | All external/unknown resources blocked by default |
| `cef_request_resource_packaged_local_start_page_only` | `true` | Only packaged local start-page main-frame path may be allowed |
| `cef_request_resource_fetch_performed` | `false` | No resource fetching in scaffold |

**External, clearnet, WebSocket, WebRTC, XHR/fetch, redirect, and subresource paths are denied/blocked by default** in the private alpha scaffold. No resource fetching or local file reads/writes from request paths. Manual validation required. This does not prove anonymity or public release readiness.

### CEF cookie policy scaffold (`feature/cef-cookie-policy-scaffold`)

C++ API: `ltor_cef::build_cef_cookie_policy_summary()` (`apps/desktop/cef/src/cef_cookie_policy.cpp`).

Session API: `BrowserSession::cef_cookie_policy_diagnostics()`.

| Field | Default | Notes |
|-------|---------|-------|
| `cef_cookie_policy_present` | `true` | Scaffold present |
| `cef_cookie_permission_default` | `deny` | Default deny/block for private alpha |
| `cef_cookie_permission_enforcement_mode` | `locked_scaffold` | Not live enforcement |
| `cef_cookie_permission_allows_cookies` | `false` | All cookie access blocked by default |
| `cef_cookie_read_allowed` | `false` | No cookie reads |
| `cef_cookie_write_allowed` | `false` | No cookie writes |
| `cef_cookie_persistent_allowed` | `false` | No persistent cookies |
| `cef_cookie_third_party_allowed` | `false` | No third-party cookies |
| `cef_cookie_manager_access_allowed` | `false` | No cookie manager access |
| `cef_cookie_enumeration_allowed` | `false` | No cookie enumeration |
| `cef_cookie_import_allowed` | `false` | No cookie import |
| `cef_cookie_export_allowed` | `false` | No cookie export |

**Cookie reads, writes, persistence, third-party/cross-site cookies, manager access, enumeration, and import/export are denied/blocked by default** in the private alpha scaffold. No cookie allowlists or cookie persistence paths. No local file reads/writes from cookie paths. Manual validation required. This does not prove anonymity or public release readiness.

### CEF cache/storage policy scaffold (`feature/cef-cache-storage-policy-scaffold`)

C++ API: `ltor_cef::build_cef_cache_storage_policy_summary()` (`apps/desktop/cef/src/cef_cache_storage_policy.cpp`).

Session API: `BrowserSession::cef_cache_storage_policy_diagnostics()`.

| Field | Default | Notes |
|-------|---------|-------|
| `cef_cache_storage_policy_present` | `true` | Scaffold present |
| `cef_cache_storage_permission_default` | `deny` | Default deny/block for private alpha |
| `cef_cache_storage_permission_enforcement_mode` | `locked_scaffold` | Not live enforcement |
| `cef_cache_storage_permission_allows_storage` | `false` | All cache/storage access blocked by default |
| `cef_disk_cache_allowed` | `false` | No persistent disk cache |
| `cef_local_storage_allowed` | `false` | No localStorage persistence |
| `cef_indexed_db_allowed` | `false` | No IndexedDB persistence |
| `cef_cache_storage_api_allowed` | `false` | No Cache Storage API persistence |
| `cef_filesystem_api_allowed` | `false` | No filesystem API persistence |
| `cef_third_party_storage_allowed` | `false` | No third-party storage |
| `cef_storage_enumeration_allowed` | `false` | No storage enumeration |

**Persistent disk cache, localStorage, IndexedDB, Cache Storage API, filesystem API, origin storage, third-party storage, and storage enumeration are denied/blocked by default** in the private alpha scaffold. No storage allowlists or storage persistence paths. Ephemeral profile/cache diagnostics may exist; persistence is not broadened. Manual validation required. This does not prove anonymity or public release readiness.

### CEF service-worker policy scaffold (`feature/cef-service-worker-policy-scaffold`)

C++ API: `ltor_cef::build_cef_service_worker_policy_summary()` (`apps/desktop/cef/src/cef_service_worker_policy.cpp`).

Session API: `BrowserSession::cef_service_worker_policy_diagnostics()`.

| Field | Default | Notes |
|-------|---------|-------|
| `cef_service_worker_policy_present` | `true` | Scaffold present |
| `cef_service_worker_permission_default` | `deny` | Default deny/block for private alpha |
| `cef_service_worker_permission_enforcement_mode` | `locked_scaffold` | Not live enforcement |
| `cef_service_worker_permission_allows_service_workers` | `false` | All service-worker access blocked by default |
| `cef_service_worker_registration_allowed` | `false` | No service-worker registration |
| `cef_service_worker_fetch_interception_allowed` | `false` | No fetch interception |
| `cef_service_worker_script_load_allowed` | `false` | No worker script loading |
| `cef_background_sync_allowed` | `false` | No background sync |
| `cef_push_notification_allowed` | `false` | No push notifications |
| `cef_third_party_service_worker_allowed` | `false` | No third-party service workers |

**Service-worker registration, fetch interception, script loading, offline cache, background sync, push notifications, and third-party service workers are denied/blocked by default** in the private alpha scaffold. No service-worker allowlists or persistence paths. Manual validation required. This does not prove anonymity or public release readiness.

### CEF extension policy scaffold (`feature/cef-extension-policy-scaffold`)

C++ API: `ltor_cef::build_cef_extension_policy_summary()` (`apps/desktop/cef/src/cef_extension_policy.cpp`).

Session API: `BrowserSession::cef_extension_policy_diagnostics()`.

| Field | Default | Notes |
|-------|---------|-------|
| `cef_extension_policy_present` | `true` | Scaffold present |
| `cef_extension_permission_default` | `deny` | Default deny/block for private alpha |
| `cef_extension_permission_enforcement_mode` | `locked_scaffold` | Not live enforcement |
| `cef_extension_permission_allows_extensions` | `false` | All extension access blocked by default |
| `cef_extension_load_allowed` | `false` | No extension loading |
| `cef_unpacked_extension_load_allowed` | `false` | No unpacked extensions |
| `cef_packed_extension_load_allowed` | `false` | No packed extensions |
| `cef_extension_install_allowed` | `false` | No extension install |
| `cef_extension_content_script_allowed` | `false` | No content scripts |
| `cef_extension_native_messaging_allowed` | `false` | No native messaging |
| `cef_extension_storage_allowed` | `false` | No extension storage |

**Extension loading, install/update, permission requests, content scripts, background pages/workers, native messaging, and extension storage are denied/blocked by default** in the private alpha scaffold. No extension allowlists or persistence paths. Manual validation required. This does not prove anonymity or public release readiness.

| Variable | Default | Purpose |
|----------|---------|---------|
| `LTOR_TOR_BINARY` | unset | Tor binary path (passive file check only) |
| `LTOR_TOR_SOCKS_HOST` | `127.0.0.1` | Planned SOCKS host |
| `LTOR_TOR_SOCKS_PORT` | `9050` | Planned SOCKS port |
| `LTOR_TOR_CONTROL_PORT` | unset | Optional control port label (no connection) |

## Browsing Gate Rules

Under default policy (`tor_required: true`, `clearnet_fallback_allowed: false`):

1. **General navigation** stays locked until `TorSupervisionState::BootstrapComplete` **and** CEF proxy enforcement is wired and verified manually.
2. **Internal/generated start pages** may pass placeholder navigation gates for local alpha demos — this is **not** external browsing.
3. **Failed or missing Tor** never unlocks clearnet fallback.
4. **Placeholder `bootstrap_complete`** does **not** mean Tor browsing is production-ready — CEF proxy flags remain `placeholder_only`.

See also: `docs/cef-enforcement-plan.md` (Tor / Network), `docs/tor-runtime.md` (optional local launch scaffold).

## Relationship to Existing Tor Modules

| Module | Role |
|--------|------|
| `ltor_tor::supervision` | Supervision states, browsing gates, scaffold diagnostics |
| `ltor_tor::detection` | Passive Tor binary/config detection (no spawn/network) |
| `ltor_tor::bootstrap_readiness` | Bootstrap readiness labels (no control port/network) |
| `ltor_tor::proxy` | CEF Tor SOCKS proxy planning diagnostics (no CEF runtime/network) |
| `ltor_tor::process::TorProcessManager` | Future spawn/supervise entry point (start not implemented) |
| `ltor_tor::runtime` | Optional env-based launch **planning** only |
| `ltor_tor::status` | User-facing Tor status mapping |
| `ltor-session` | Session-level supervision diagnostic surface |
| CEF `cef_proxy_settings` | Planned SOCKS proxy + supervision reporting |
| CEF `cef_navigation_policy_hooks` | Locked navigation/policy hook diagnostics |

Optional local Tor validation remains separate: `./scripts/check-tor-runtime.sh` (opt-in only; not normal CI).

## CI-Safe Checks

Normal validation (no Tor, network, or spawn):

```sh
./scripts/check-tor-runtime-supervision-plan.sh
./scripts/ltor-prototype.sh tor-supervision-plan-check
./scripts/ltor-prototype.sh check
```

## Manual Validation (Future — Not Required for CI)

When implementing real supervision on a maintainer machine:

1. Configure local Tor binary via `LTOR_TOR_BINARY` (never bundled).
2. Opt in with `LTOR_RUN_TOR_RUNTIME_TESTS=1` for launch **planning** tests only.
3. Record pass/fail/not-run in local validation notes — **do not commit** completed reports.
4. Do **not** claim Tor browsing works until bootstrap and CEF proxy enforcement are manually verified.

## Claim Boundaries

- experimental prototype / private alpha
- manual validation required
- does not guarantee anonymity
- not production ready
- not intended for high-risk browsing
- Tor browsing **not active yet**
- not signed / not notarized (for packaged artifacts)

Do **not** describe this scaffold as: guaranteed anonymous, leak-free, fingerprint-proof, production ready, or Tor-browsing-enabled.

## Related Documents

- `docs/tor-runtime.md` — optional Tor launch planning scaffold
- `docs/cef-enforcement-plan.md` — CEF proxy and hook mapping
- `docs/local-alpha-runtime-validation.md` — local alpha validation workflow
- `docs/private-alpha-release-prep.md` — v0.1.1 private alpha context
- `docs/security-threat-model-alpha.md` — threat model boundaries
- `docs/prototype-roadmap.md` — milestone tracking

## Checker

CI-safe validation: `./scripts/check-tor-runtime-supervision-plan.sh`
