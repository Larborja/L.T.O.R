# CEF Tor proxy settings (scaffold)

This document describes the **CI-safe Tor SOCKS proxy settings scaffold** for future local CEF/Chromium builds. It does not apply live proxy flags, spawn Tor, or require the CEF SDK in normal CI.

## Goals

- Make intended Chromium/CEF proxy settings explicit and testable
- Default to loopback Tor SOCKS (`127.0.0.1:9050`)
- Keep `clearnet_fallback_allowed: false` at all times in this scaffold
- Keep external navigation and downloads gated by action-gate placeholders
- Do **not** claim full Tor routing until runtime leak validation exists

## Proxy mode lifecycle

| Mode | Meaning |
|------|---------|
| `disabled` | Proxy wiring explicitly off (reserved) |
| `tor_socks_planned` | Default — SOCKS endpoint planned, Tor readiness not configured |
| `tor_socks_configured` | Binary or runtime env present, Tor not ready for browsing |
| `tor_socks_ready` | Tor readiness reports ready; proxy flags still placeholder-only |
| `unavailable` | Readiness resolver reports unavailable |

Reason codes include `proxy_not_configured`, `tor_proxy_not_ready`, and `tor_socks_endpoint_ready`.

## Rust model

`CefTorProxyAdapter` in `crates/ltor-native-bridge/src/cef_tor_proxy.rs` builds:

- SOCKS host/port/endpoint (from Tor runtime env or project defaults)
- `dns_over_socks: true` (remote DNS intent)
- empty `proxy_bypass_list` by default
- intended Chromium flags (not applied yet):
  - `--proxy-server=socks5://127.0.0.1:9050`
  - `--host-resolver-rules=MAP * ~NOTFOUND , EXCLUDE localhost`

### CEF proxy scaffold diagnostics (`feature/cef-tor-proxy-settings-scaffold`)

| Field | Default |
|-------|---------|
| `cef_proxy_mode` | `tor_socks_planned` |
| `cef_proxy_scheme` | `socks5` |
| `cef_proxy_dns_mode` | `socks5_remote_dns_required` |
| `cef_proxy_bypass_list_policy` | `no_bypass_planned` |
| `cef_proxy_applied_to_command_line` | `false` |
| `cef_proxy_enforcement_enabled` | `false` |
| `cef_external_browsing_unlocked` | `false` |

DNS must be remote/proxied through SOCKS5 before browsing can be enabled. **CEF traffic is not routed through Tor yet.** Bootstrap verification and policy hooks are still required.

### CEF navigation/policy hooks (`feature/cef-navigation-policy-hooks`)

Locked scaffold defaults: `cef_policy_enforcement_mode: locked_scaffold`, `cef_policy_allows_external_browsing: false`, packaged local start page only.

### CEF download permission policy (`feature/cef-download-permission-policy`)

Default-deny scaffold: `cef_download_permission_default: deny`, `cef_download_permission_allows_downloads: false`, no save dialog.

### CEF popup/new-window policy (`feature/cef-popup-window-policy`)

Default-deny scaffold: `cef_popup_window_permission_default: deny`, `cef_popup_permission_allows_popups: false`, no new tabs or target=_blank windows.

### CEF JavaScript dialog policy (`feature/cef-javascript-dialog-policy`)

Default auto-dismiss scaffold: `cef_javascript_dialog_permission_default: auto_dismiss`, `cef_javascript_dialog_permission_allows_dialogs: false`, no native modal UI.

### CEF context menu policy (`feature/cef-context-menu-policy`)

Default suppress scaffold: `cef_context_menu_permission_default: suppress`, `cef_context_menu_permission_allows_menus: false`, no native context menus.

### CEF DevTools/inspection policy (`feature/cef-devtools-policy`)

Default-deny scaffold: `cef_devtools_permission_default: deny`, `cef_devtools_permission_allows_devtools: false`, no DevTools/inspect element/remote debugging ports.

### CEF clipboard policy (`feature/cef-clipboard-policy`)

Default-deny scaffold: `cef_clipboard_permission_default: deny`, `cef_clipboard_permission_allows_clipboard: false`, no JavaScript clipboard access or copy/cut/paste commands; no native clipboard permission prompts.

### CEF file dialog policy (`feature/cef-file-dialog-policy`)

Default-deny scaffold: `cef_file_dialog_permission_default: deny`, `cef_file_dialog_permission_allows_file_dialogs: false`, no open/save/upload/directory native file dialogs.

### CEF permission request policy (`feature/cef-permission-request-policy`)

Default-deny scaffold: `cef_permission_request_default: deny`, `cef_permission_request_allows_permissions: false`, no geolocation/camera/microphone/notification/device permissions; no native permission prompts.

### CEF media device policy (`feature/cef-media-device-policy`)

Default-deny scaffold: `cef_media_device_permission_default: deny`, `cef_media_device_permission_allows_media_devices: false`, no camera/microphone/capture/enumeration/getUserMedia; no native prompts; no macOS privacy permissions requested.

### CEF printing policy (`feature/cef-printing-policy`)

Default-deny scaffold: `cef_printing_permission_default: deny`, `cef_printing_permission_allows_printing: false`, no print dialog/preview/silent print/print-to-PDF/system printer; no local file/PDF output paths.

### CEF SSL/certificate policy (`feature/cef-ssl-certificate-policy-scaffold`)

Default fail-closed scaffold: `cef_ssl_certificate_permission_default: fail_closed`, `cef_ssl_certificate_permission_allows_bypass: false`, no certificate error bypass/exceptions/insecure TLS fallback/mixed-content/HSTS bypass; no Keychain, trust-store automation, or certificate fetching.

### CEF request/resource policy (`feature/cef-request-resource-policy-scaffold`)

Default-deny scaffold: `cef_request_resource_permission_default: deny`, `cef_request_resource_permission_allows_external_resources: false`, no external/clearnet/WebSocket/WebRTC/XHR/subresource loading; packaged local start-page main-frame only; no resource fetching.

### CEF cookie policy (`feature/cef-cookie-policy-scaffold`)

Default-deny scaffold: `cef_cookie_permission_default: deny`, `cef_cookie_permission_allows_cookies: false`, no cookie reads/writes/persistence/third-party/cross-site cookies; no cookie manager access, enumeration, import, or export; no cookie allowlists or cookie persistence paths.

### CEF cache/storage policy (`feature/cef-cache-storage-policy-scaffold`)

Default-deny scaffold: `cef_cache_storage_permission_default: deny`, `cef_cache_storage_permission_allows_storage: false`, no persistent disk cache/localStorage/IndexedDB/Cache Storage API/filesystem API persistence; no third-party storage or storage enumeration; no storage allowlists or storage persistence paths.

### CEF service-worker policy (`feature/cef-service-worker-policy-scaffold`)

Default-deny scaffold: `cef_service_worker_permission_default: deny`, `cef_service_worker_permission_allows_service_workers: false`, no service-worker registration/activation/update/fetch interception/script loading; no offline cache, background sync, or push notifications; no service-worker allowlists or persistence paths.

### CEF Tor proxy settings policy (`feature/cef-tor-proxy-settings-scaffold`)

Default locked scaffold: `cef_tor_proxy_settings_state: blocked_until_tor_ready`, `cef_tor_proxy_live_apply_enabled: false`, `cef_tor_proxy_handler_hook_wired: false`. Intended loopback SOCKS endpoint labels only (`127.0.0.1:9050`); no connection attempted. Complements `cef_proxy_settings.hpp` planning layer.

| Field | Default |
|-------|---------|
| `cef_tor_proxy_settings_mode` | `localhost_socks5_planned` |
| `cef_tor_proxy_no_clearnet_fallback` | `true` |
| `cef_tor_proxy_bypass_list_empty` | `true` |
| `cef_tor_proxy_external_browsing_blocked_until_ready` | `true` |
| `cef_tor_proxy_dns_leak_warning_present` | `true` |

Tor is not launched. CEF proxy flags are not passed to `CefInitialize` yet. DNS leak risk must be manually validated later.

### CEF Tor-readiness gated runtime (`feature/tor-readiness-gated-runtime-scaffold`)

Default locked scaffold: `tor_readiness_current_state: not_ready`, `cef_proxy_apply_blocked_until_tor_ready: true`, `external_navigation_blocked_until_tor_ready: true`. Connects CEF Tor proxy settings to Tor readiness gating without live apply or external browsing unlock.

| Field | Default |
|-------|---------|
| `tor_readiness_gate_enabled` | `true` |
| `direct_clearnet_fallback_allowed` | `false` |
| `proxy_bypass_allowed` | `false` |
| `network_validation_performed` | `false` |
| `manual_validation_required` | `true` |

Tor is not launched. No connection to Tor is attempted. No DNS/network validation in normal CI.

### CEF extension policy (`feature/cef-extension-policy-scaffold`)

Default-deny scaffold: `cef_extension_permission_default: deny`, `cef_extension_permission_allows_extensions: false`, no extension loading/install/update/permission requests; no content scripts, background pages/workers, native messaging, storage, or network/file access; no extension allowlists or persistence paths.

Dry-run report:

```bash
./scripts/run-local-cef-demo.sh --proxy-check
cargo run -p ltor-native-bridge --bin ltor-cef-proxy-demo
```

## C++ local CEF scaffold

`apps/desktop/cef/include/ltor_cef/cef_proxy_settings.hpp` mirrors the Rust summary for local `ltor-cef-runtime` builds when `LTOR_CEF_PROXY_SETTINGS_WIRED=1`.

`apps/desktop/cef/include/ltor_cef/cef_tor_proxy_settings.hpp` provides the locked Tor proxy settings policy scaffold (`CefTorProxySettingsScaffold`) with placeholder evaluators. Live CefInitialize proxy hook registration remains deferred.

`CefBrowserRuntime` prints proxy fields in its config summary. Proxy command-line flags are **not** passed to `CefInitialize` yet.

## No clearnet fallback

- `clearnet_fallback_allowed` is always `false` in the scaffold
- `external_browsing_allowed` is always `false` in the proxy summary
- `browsing_locked` remains `true` in the proxy summary even when Tor readiness is ready
- Navigation/download gates still defer or block external actions until runtime enforcement exists

## Integration reporting

`RuntimeIntegrationSummary` includes:

- `cef_proxy_settings_available`
- `cef_proxy_mode`
- `cef_proxy_reason_code`
- `cef_proxy_socks_endpoint`
- `cef_proxy_clearnet_fallback_allowed`

See `docs/runtime-integration.md` and `./scripts/run-local-runtime-integration.sh --check-only`.

## Related docs

- `docs/tor-runtime.md` — Tor process planning and SOCKS defaults
- `docs/cef-local-build.md` — local CEF SDK setup
- `docs/cef-enforcement-plan.md` — future runtime enforcement hooks
- `docs/runtime-leak-validation.md` — manual/runtime leak validation plan

## Privacy note

This scaffold plans proxy settings only. It does **not** guarantee anonymity against all adversaries and is not a substitute for runtime leak validation.
