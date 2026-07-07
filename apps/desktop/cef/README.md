# CEF Integration

Placeholder for Chromium Embedded Framework integration.

Current status:

- no CEF SDK is vendored in Git
- suggested local unpack path: `third_party_local/cef/` (gitignored)
- `LTOR_CEF_ROOT` can point CMake at a developer-provided CEF SDK (local only)
- `LTOR_ENABLE_LOCAL_CEF=ON` builds the **local-only** `ltor-cef-runtime` demo scaffold (not used in CI)
- CI does not require CEF; placeholder builds work without it
- no fully functional Chromium browser yet — opt-in first window attempt is local-only
- no proxy command-line flags are applied yet (scaffold reports intended settings; see `docs/tor-proxy-settings.md`)
- downloads are denied by default in the private alpha (`cef_download_permission_default: deny`; no save dialog or active download flow)
- popups and new windows are denied by default in the private alpha (`cef_popup_window_permission_default: deny`; no new tabs or target=_blank windows)
- JavaScript dialogs are auto-dismissed by default in the private alpha (`cef_javascript_dialog_permission_default: auto_dismiss`; no alert/confirm/prompt/beforeunload UI)
- context menus are suppressed by default in the private alpha (`cef_context_menu_permission_default: suppress`; no right-click menu actions)
- DevTools and inspection are denied by default in the private alpha (`cef_devtools_permission_default: deny`; no ShowDevTools, inspect element, or remote debugging ports)
- clipboard access is denied by default in the private alpha (`cef_clipboard_permission_default: deny`; no JavaScript clipboard read/write or copy/cut/paste commands; no native clipboard permission prompts)
- file dialogs are denied by default in the private alpha (`cef_file_dialog_permission_default: deny`; no open/save/upload/directory native file chooser prompts)
- general permission requests are denied by default in the private alpha (`cef_permission_request_default: deny`; no geolocation/camera/microphone/notification/device permissions; no native permission prompts)
- media device access is denied by default in the private alpha (`cef_media_device_permission_default: deny`; no camera/microphone/capture/enumeration/getUserMedia; no native prompts; no macOS privacy permissions requested)
- printing is denied/suppressed by default in the private alpha (`cef_printing_permission_default: deny`; no print dialog/preview/silent print/print-to-PDF; no system printer access; no local file/PDF output paths)
- SSL/certificate decisions fail closed by default in the private alpha (`cef_ssl_certificate_permission_default: fail_closed`; no certificate error bypass/exceptions/insecure TLS fallback; no Keychain or trust-store automation)
- request/resource loading is denied/blocked by default in the private alpha (`cef_request_resource_permission_default: deny`; no external/clearnet/WebSocket/WebRTC/subresource loading; packaged local start-page main-frame only; no resource fetching)
- cookie access is denied/blocked by default in the private alpha (`cef_cookie_permission_default: deny`; no cookie reads/writes/persistence/third-party/cross-site cookies; no cookie manager access/enumeration/import/export; no cookie allowlists)
- cache/storage access is denied/blocked by default in the private alpha (`cef_cache_storage_permission_default: deny`; no persistent disk cache/localStorage/IndexedDB/Cache Storage API/filesystem API; no third-party storage or storage enumeration; no storage allowlists)
- service-worker access is denied/blocked by default in the private alpha (`cef_service_worker_permission_default: deny`; no service-worker registration/fetch interception/background sync/push notifications; no service-worker allowlists)
- extension access is denied/blocked by default in the private alpha (`cef_extension_permission_default: deny`; no extension loading/install/permissions/content scripts/native messaging; no extension allowlists)
- Tor proxy settings are planned but not live-applied in the private alpha (`cef_tor_proxy_settings_state: blocked_until_tor_ready`; `cef_tor_proxy_live_apply_enabled: false`; no clearnet fallback; no proxy bypass; Tor not launched)
- Tor-readiness gated runtime is scaffolded in the private alpha (`tor_readiness_current_state: not_ready`; `cef_proxy_apply_blocked_until_tor_ready: true`; external navigation blocked until Tor readiness; no network validation)
- Opt-in local Tor launch is scaffolded in the private alpha (`tor_local_launch_state: launch_blocked_by_default`; `tor_local_launch_enabled_by_default: false`; no Tor spawn; no bundled Tor binary; explicit opt-in required)
- ephemeral session storage paths are planned under ignored `build/local-cef-demo/profile` and `build/local-cef-demo/cache` (applied on opt-in `CefInitialize` window attempts)
- `keychain_integration_used_by_ltor: false` — deny Chromium Safe Storage prompts if they appear during private-alpha testing
- fingerprint runtime preferences are planned but not enforced at runtime (see `docs/fingerprint-runtime-preferences.md`)
- runtime leak validation is documented but not automated in CI (see `docs/runtime-leak-validation.md`)
- prototype release prep checklist defines alpha readiness boundaries (see `docs/prototype-release-prep.md`)
- macOS local unsigned alpha package targets local CEF launcher path (see `docs/local-macos-alpha-package.md#local-cef-launcher-path`; not Safari/default browser)
- no browser storage policy is enforced at runtime yet
- CEF policy enforcement plan scaffolding exists in the native host but **runtime enforcement is not complete**

**Local setup:** see `docs/cef-local-build.md`

**Optional checks and demo runner:**

- `./scripts/check-cef-local.sh` — SDK path layout (does not download; not part of CI)
- `./scripts/check-cef-runtime-scaffold.sh` — CI-safe dry-run by default; `--build` requires local SDK
- `./scripts/run-local-cef-demo.sh` — local CEF runtime demo (`--check-only`, `--navigation-check`, `--download-check`, `--permission-check`, `--protocol-check`, `--proxy-check`, `--prepare-start-page`, `--start-page`, `--build`, `--run`, `--attempt-window`)

## Local-only CEF runtime demo

Source:

```text
apps/desktop/cef/include/ltor_cef/cef_browser_runtime.hpp
apps/desktop/cef/include/ltor_cef/cef_sdk_validation.hpp
apps/desktop/cef/include/ltor_cef/cef_browser_runtime_window.hpp
apps/desktop/cef/src/cef_browser_runtime.cpp
apps/desktop/cef/src/cef_browser_runtime_local.cpp   # cef_headers_compiled() definition + header smoke
apps/desktop/cef/src/cef_browser_runtime_window.cpp
apps/desktop/cef/src/cef_sdk_validation.cpp
apps/desktop/cef/src/main.cpp
apps/desktop/cef/include/ltor_cef/cef_start_page.hpp
apps/desktop/cef/src/cef_start_page.cpp
crates/ltor-native-bridge/src/cef_start_page.rs
crates/ltor-native-bridge/src/cef_navigation_gate.rs
crates/ltor-native-bridge/src/cef_download_gate.rs
crates/ltor-native-bridge/src/cef_permission_gate.rs
crates/ltor-native-bridge/src/cef_protocol_gate.rs
crates/ltor-native-bridge/src/cef_tor_proxy.rs
crates/ltor-native-bridge/src/storage_isolation.rs
crates/ltor-native-bridge/src/fingerprint_runtime_preferences.rs
crates/ltor-native-bridge/src/runtime_leak_validation.rs
apps/desktop/cef/include/ltor_cef/cef_proxy_settings.hpp
apps/desktop/cef/src/cef_proxy_settings.cpp
apps/desktop/cef/include/ltor_cef/cef_navigation_policy_hooks.hpp
apps/desktop/cef/src/cef_navigation_policy_hooks.cpp
apps/desktop/cef/include/ltor_cef/cef_download_permission_policy.hpp
apps/desktop/cef/src/cef_download_permission_policy.cpp
apps/desktop/cef/include/ltor_cef/cef_popup_window_policy.hpp
apps/desktop/cef/src/cef_popup_window_policy.cpp
apps/desktop/cef/include/ltor_cef/cef_javascript_dialog_policy.hpp
apps/desktop/cef/src/cef_javascript_dialog_policy.cpp
apps/desktop/cef/include/ltor_cef/cef_context_menu_policy.hpp
apps/desktop/cef/src/cef_context_menu_policy.cpp
apps/desktop/cef/include/ltor_cef/cef_devtools_policy.hpp
apps/desktop/cef/src/cef_devtools_policy.cpp
apps/desktop/cef/include/ltor_cef/cef_clipboard_policy.hpp
apps/desktop/cef/src/cef_clipboard_policy.cpp
apps/desktop/cef/include/ltor_cef/cef_file_dialog_policy.hpp
apps/desktop/cef/src/cef_file_dialog_policy.cpp
apps/desktop/cef/include/ltor_cef/cef_permission_request_policy.hpp
apps/desktop/cef/src/cef_permission_request_policy.cpp
apps/desktop/cef/include/ltor_cef/cef_media_device_policy.hpp
apps/desktop/cef/src/cef_media_device_policy.cpp
apps/desktop/cef/include/ltor_cef/cef_printing_policy.hpp
apps/desktop/cef/src/cef_printing_policy.cpp
apps/desktop/cef/include/ltor_cef/cef_ssl_certificate_policy.hpp
apps/desktop/cef/src/cef_ssl_certificate_policy.cpp
apps/desktop/cef/include/ltor_cef/cef_request_resource_policy.hpp
apps/desktop/cef/src/cef_request_resource_policy.cpp
apps/desktop/cef/include/ltor_cef/cef_cookie_policy.hpp
apps/desktop/cef/src/cef_cookie_policy.cpp
apps/desktop/cef/include/ltor_cef/cef_cache_storage_policy.hpp
apps/desktop/cef/src/cef_cache_storage_policy.cpp
apps/desktop/cef/include/ltor_cef/cef_service_worker_policy.hpp
apps/desktop/cef/src/cef_service_worker_policy.cpp
apps/desktop/cef/include/ltor_cef/cef_extension_policy.hpp
apps/desktop/cef/src/cef_extension_policy.cpp
apps/desktop/cef/include/ltor_cef/cef_tor_proxy_settings.hpp
apps/desktop/cef/src/cef_tor_proxy_settings.cpp
apps/desktop/cef/include/ltor_cef/cef_tor_readiness_gate.hpp
apps/desktop/cef/src/cef_tor_readiness_gate.cpp
apps/desktop/cef/include/ltor_cef/cef_proxy_apply_readiness_guard.hpp
apps/desktop/cef/src/cef_proxy_apply_readiness_guard.cpp
apps/desktop/cef/include/ltor_cef/cef_proxy_apply_dry_run_report.hpp
apps/desktop/cef/src/cef_proxy_apply_dry_run_report.cpp
apps/desktop/cef/include/ltor_cef/cef_proxy_apply_opt_in_manual_path.hpp
apps/desktop/cef/src/cef_proxy_apply_opt_in_manual_path.cpp
apps/desktop/cef/include/ltor_cef/cef_tor_opt_in_launch.hpp
apps/desktop/cef/src/cef_tor_opt_in_launch.cpp
apps/desktop/cef/include/ltor_cef/cef_tor_opt_in_launch_command.hpp
apps/desktop/cef/src/cef_tor_opt_in_launch_command.cpp
apps/desktop/cef/include/ltor_cef/cef_storage_settings.hpp
apps/desktop/cef/src/cef_storage_settings.cpp
apps/desktop/cef/include/ltor_cef/cef_fingerprint_preferences.hpp
apps/desktop/cef/src/cef_fingerprint_preferences.cpp
apps/desktop/native/include/ltor_desktop/navigation_gate.hpp
apps/desktop/native/src/navigation_gate.cpp
apps/desktop/native/include/ltor_desktop/download_gate.hpp
apps/desktop/native/src/download_gate.cpp
apps/desktop/native/include/ltor_desktop/permission_gate.hpp
apps/desktop/native/src/permission_gate.cpp
apps/desktop/native/include/ltor_desktop/protocol_gate.hpp
apps/desktop/native/src/protocol_gate.cpp
```

`ltor-cef-runtime` is the **first browser-window path** scaffold. It is an experimental local-only demo — not a fully functional browser.

Lifecycle placeholders:

- CEF init placeholder (or opt-in `CefInitialize` when libcef is linked)
- browser window create placeholder (or opt-in minimal popup)
- Tor-gated loading placeholder
- action gate check before start page load (`about:blank` default or `generated_static` local HTML)
- CEF hook interface connection placeholder
- start page load placeholder (no real navigation unless opt-in window attempt)
- shutdown cleanup placeholder

At startup the demo prints a **CEF runtime config summary**:

| Field | Purpose |
|-------|---------|
| `cef_root` | Local SDK path from `LTOR_CEF_ROOT` |
| `resources_path` | `{cef_root}/Resources` or macOS framework resources path |
| `subprocess_path_placeholder` | Future helper binary under `{cef_root}/Release/` |
| `app_name` / `app_version` | `L.T.O.R` / project version |
| `start_page_url` | Resolved local target (`about:blank` or `file://.../ltor-start-page.html`) |
| `configured_start_page` | Requested mode/path |
| `resolved_start_page_target` | Safe URL used after resolution |
| `start_page_source` | `about_blank`, `generated_static`, `local_file`, `local_ui_dev_server` |
| `start_page_load_mode` | `placeholder_only`, `local_static_ready`, `local_load_attempted`, `local_load_unavailable` |
| `start_page_gate_decision` | Action gate result before load |
| `sdk_layout_valid` | generic or macOS framework CEF SDK layout present |
| `sdk_layout_kind` | `generic`, `macos_framework`, or `unknown` |
| `first_window_attempt_available` | SDK link prerequisites met or libcef linked |
| `action_gate_before_start_page` | Always `true` |
| `first_window_attempt_requested` | `LTOR_CEF_ATTEMPT_FIRST_WINDOW=1` at run time |
| `cef_initialize_called` | true when opt-in attempt reached `CefInitialize` |
| `browser_window_created` | true when `CefBrowserHost::CreateBrowser` succeeded |
| `cef_message_loop_entered` | true when `CefRunMessageLoop` was entered |
| `close_requested` | true when window close, Cmd+Q, or graceful signal requested exit |
| `cef_shutdown_called` | true when `CefShutdown` ran (local validation only) |
| `shutdown_clean` | true only for user-initiated window close/Cmd+Q — not script timeout |
| `cef_profile_path_label` | ignored `build/` ephemeral profile path label |
| `cef_cache_path_label` | ignored `build/` ephemeral cache path label |
| `ephemeral_profile_enabled` | `true` on opt-in window attempts |
| `keychain_integration_used_by_ltor` | always `false` |
| `browser_window_launch` | `placeholder_only`, `local_build_ready`, `local_launch_attempted`, or `local_launch_unavailable` |
| `runtime_privacy_enforcement` | `not_complete` |

Real CEF callbacks are **not wired**. Policy/action gates exist as placeholders only. Tor is not launched.

Build and run (local machine with SDK):

```sh
./scripts/run-local-cef-demo.sh --check-only
./scripts/run-local-cef-demo.sh --prepare-start-page
./scripts/run-local-cef-demo.sh --start-page
./scripts/run-local-cef-demo.sh --build
./scripts/run-local-cef-demo.sh --link-check   # local libcef link validation
./scripts/run-local-cef-demo.sh --run
./scripts/run-local-cef-demo.sh --attempt-window   # libcef link + opt-in window
./scripts/run-local-cef-demo.sh --attempt-window --timeout 25   # short timeout; close window manually for clean shutdown
```

Manual CMake:

```sh
cmake -S . -B build-local-cef \
  -DLTOR_ENABLE_LOCAL_CEF=ON \
  -DLTOR_CEF_ROOT=/path/to/cef_binary
# Optional:
#   -DLTOR_CEF_LINK_LIBCEF=ON
cmake --build build-local-cef --target ltor-cef-runtime
LTOR_CEF_ATTEMPT_FIRST_WINDOW=1 ./build-local-cef/apps/desktop/cef/ltor-cef-runtime
```

Compile-time guardrails:

- `LTOR_ENABLE_LOCAL_CEF=OFF` (default) — `ltor-cef-runtime` target is not built
- `LTOR_CEF_LINK_LIBCEF=OFF` (default) — `libcef` is not linked
- `./scripts/run-local-cef-demo.sh --link-check` — local-only libcef link validation (requires SDK; not CI)
- `./scripts/run-local-cef-demo.sh --attempt-window` — opt-in first window with generated local start page (not CI)
- CEF headers included only when local CEF build is explicitly enabled

### First window attempt (local only)

`--attempt-window` builds linked `ltor-cef-runtime` and `ltor-cef-helper` in `build/local-cef-attempt-window/`, prepares the generated Tor-gated HTML start page, and on macOS stages an unsigned local dev `.app` (`L.T.O.R CEF Dev.app`) with CEF Helper app bundles under `Contents/Frameworks/`. It sets `LTOR_CEF_ATTEMPT_FIRST_WINDOW=1` and `LTOR_CEF_MACOS_APP_BUNDLE=1`, then attempts `CefInitialize` plus a minimal local window loading only the staged start page. External browsing is not enabled. Runtime privacy enforcement remains incomplete.

Close the window or use Cmd+Q to validate clean shutdown (`cef_shutdown_called: true`, `shutdown_clean: true`). Script timeout sends SIGTERM first but is not clean shutdown.

**Manual validation only:** no AppleScript, System Events, Accessibility, or Keychain automation. On macOS, run only from a staged `.app` or standalone `L.T.O.R.app` — never bare `ltor-cef-runtime`. If macOS prompts for Chromium Safe Storage or Keychain access, deny it for private-alpha testing.

### Standalone macOS bundle (local unsigned)

```sh
./scripts/build-local-macos-alpha-package.sh --build-standalone-cef
```

Copies linked CEF runtime, framework, helpers, and the generated start page into `build/local-macos-alpha-package/L.T.O.R.app/`. Output is gitignored. Not signed. Not notarized. Does not guarantee anonymity. Tor is not bundled.

### Pending work (even with libcef linked)

- macOS native window/view wiring (CEF Views or NSWindow parent) if `CreateBrowser` fails after `CefInitialize`
- wire `CefActionGateHookAdapter` into real CEF callbacks
- Tor SOCKS proxy, storage policy, and fingerprint preference enforcement
- load React UI from `apps/desktop/ui/dist` instead of `about:blank` only

CEF policy enforcement scaffolding (native host):

- `apps/desktop/native/src/cef_policy_enforcement.cpp` builds a `CefPolicyEnforcementPlan` at startup
- hooks are documented in `docs/cef-enforcement-plan.md`
- when `LTOR_CEF_ROOT` is set, hooks report `sdk_present_not_wired`; otherwise `not_implemented`

Expected local SDK placement (generic Linux/Windows layout):

```text
third_party_local/cef/cef_binary_VERSION_linux64/
  include/
  libcef_dll/
  Resources/
  Release/
  cmake/
```

macOS standard distributions may use a **framework layout** without top-level
`Resources/`. Framework resources live under
`Release/Chromium Embedded Framework.framework/Resources` (or
`Versions/A/Resources` inside the bundle). Layout detection reports
`sdk_layout_kind: macos_framework` when that path is valid.

See `docs/cef-enforcement-plan.md` for the policy-to-hook mapping.
