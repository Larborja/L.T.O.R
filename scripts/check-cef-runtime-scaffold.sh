#!/bin/sh
# Optional local CEF browser runtime scaffold check.
# Default dry-run mode is CI-safe (no CEF SDK required).
# Does not download anything. Not part of check-all.sh or CI.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
# shellcheck source=scripts/lib/cef-common.sh
. "$ROOT/scripts/lib/cef-common.sh"

DOC="docs/cef-local-build.md"
DRY_RUN=1

if [ "${1:-}" = "--build" ]; then
  DRY_RUN=0
fi

echo "==> L.T.O.R CEF browser runtime scaffold check"
echo "Repository: $ROOT"
echo ""

required_files="
apps/desktop/cef/include/ltor_cef/cef_browser_runtime.hpp
apps/desktop/cef/include/ltor_cef/cef_sdk_validation.hpp
apps/desktop/cef/include/ltor_cef/cef_browser_runtime_window.hpp
apps/desktop/cef/src/cef_browser_runtime.cpp
apps/desktop/cef/src/cef_browser_runtime_local.cpp
apps/desktop/cef/include/ltor_cef/cef_start_page.hpp
apps/desktop/cef/src/cef_start_page.cpp
apps/desktop/cef/src/cef_browser_runtime_window.cpp
apps/desktop/cef/src/cef_sdk_validation.cpp
apps/desktop/cef/src/main.cpp
apps/desktop/cef/CMakeLists.txt
apps/desktop/cef/cmake/LtorCefSdk.cmake
crates/ltor-native-bridge/src/cef_start_page.rs
crates/ltor-native-bridge/src/cef_navigation_gate.rs
crates/ltor-native-bridge/src/cef_download_gate.rs
crates/ltor-native-bridge/src/cef_permission_gate.rs
crates/ltor-native-bridge/src/cef_protocol_gate.rs
crates/ltor-native-bridge/src/cef_tor_proxy.rs
crates/ltor-native-bridge/src/storage_isolation.rs
crates/ltor-native-bridge/src/fingerprint_runtime_preferences.rs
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
apps/desktop/native/include/ltor_desktop/download_gate.hpp
apps/desktop/native/include/ltor_desktop/permission_gate.hpp
apps/desktop/native/include/ltor_desktop/protocol_gate.hpp
apps/desktop/native/src/navigation_gate.cpp
apps/desktop/native/src/download_gate.cpp
apps/desktop/native/src/permission_gate.cpp
apps/desktop/native/src/protocol_gate.cpp
scripts/run-local-cef-demo.sh
scripts/lib/cef-common.sh
"

missing=0
for file in $required_files; do
  if [ ! -f "$ROOT/$file" ]; then
    echo "error: missing scaffold file: $file" >&2
    missing=1
  fi
done

if [ "$missing" -ne 0 ]; then
  exit 1
fi

echo "OK: CEF browser runtime scaffold source files present."

if ! grep -q "LTOR_ENABLE_LOCAL_CEF" "$ROOT/CMakeLists.txt"; then
  echo "error: root CMakeLists.txt missing LTOR_ENABLE_LOCAL_CEF option." >&2
  exit 1
fi

if ! grep -q "ltor-cef-runtime" "$ROOT/apps/desktop/cef/CMakeLists.txt"; then
  echo "error: apps/desktop/cef/CMakeLists.txt missing ltor-cef-runtime target." >&2
  exit 1
fi

if ! grep -q "LTOR_CEF_NAVIGATION_GATE_WIRED" "$ROOT/apps/desktop/cef/CMakeLists.txt"; then
  echo "error: CEF runtime scaffold missing navigation gate wiring define." >&2
  exit 1
fi

if ! grep -q "LTOR_CEF_DOWNLOAD_GATE_WIRED" "$ROOT/apps/desktop/cef/CMakeLists.txt"; then
  echo "error: CEF runtime scaffold missing download gate wiring define." >&2
  exit 1
fi

if ! grep -q "LTOR_CEF_PERMISSION_GATE_WIRED" "$ROOT/apps/desktop/cef/CMakeLists.txt"; then
  echo "error: CEF runtime scaffold missing permission gate wiring define." >&2
  exit 1
fi

if ! grep -q "LTOR_CEF_PROTOCOL_GATE_WIRED" "$ROOT/apps/desktop/cef/CMakeLists.txt"; then
  echo "error: CEF runtime scaffold missing protocol gate wiring define." >&2
  exit 1
fi

if ! grep -q "LTOR_CEF_PROXY_SETTINGS_WIRED" "$ROOT/apps/desktop/cef/CMakeLists.txt"; then
  echo "error: CEF runtime scaffold missing proxy settings wiring define." >&2
  exit 1
fi

if ! grep -q "LTOR_CEF_LINK_LIBCEF" "$ROOT/CMakeLists.txt"; then
  echo "error: root CMakeLists.txt missing LTOR_CEF_LINK_LIBCEF option." >&2
  exit 1
fi

if ! grep -q "cef_sdk_validation" "$ROOT/apps/desktop/cef/CMakeLists.txt"; then
  echo "error: CEF runtime scaffold missing SDK validation sources." >&2
  exit 1
fi

if ! grep -q "CefRuntimeConfigSummary" "$ROOT/apps/desktop/cef/include/ltor_cef/cef_browser_runtime.hpp"; then
  echo "error: CEF runtime header missing CefRuntimeConfigSummary." >&2
  exit 1
fi

if ! grep -q "first_window_attempt_available" "$ROOT/apps/desktop/cef/include/ltor_cef/cef_browser_runtime.hpp"; then
  echo "error: CEF runtime header missing first_window_attempt_available field." >&2
  exit 1
fi

if ! grep -q "start_page_source" "$ROOT/apps/desktop/cef/include/ltor_cef/cef_browser_runtime.hpp"; then
  echo "error: CEF runtime header missing start_page_source reporting." >&2
  exit 1
fi

if ! grep -q "ltor-cef-navigation-demo" "$ROOT/crates/ltor-native-bridge/Cargo.toml"; then
  echo "error: missing ltor-cef-navigation-demo binary." >&2
  exit 1
fi

if ! grep -q "ltor-cef-download-demo" "$ROOT/crates/ltor-native-bridge/Cargo.toml"; then
  echo "error: missing ltor-cef-download-demo binary." >&2
  exit 1
fi

if ! grep -q "ltor-cef-permission-demo" "$ROOT/crates/ltor-native-bridge/Cargo.toml"; then
  echo "error: missing ltor-cef-permission-demo binary." >&2
  exit 1
fi

if ! grep -q "ltor-cef-protocol-demo" "$ROOT/crates/ltor-native-bridge/Cargo.toml"; then
  echo "error: missing ltor-cef-protocol-demo binary." >&2
  exit 1
fi

if ! grep -q "ltor-cef-proxy-demo" "$ROOT/crates/ltor-native-bridge/Cargo.toml"; then
  echo "error: missing ltor-cef-proxy-demo binary." >&2
  exit 1
fi

if ! grep -q "LTOR_CEF_STORAGE_SETTINGS_WIRED" "$ROOT/apps/desktop/cef/CMakeLists.txt"; then
  echo "error: CEF runtime scaffold missing storage settings wiring define." >&2
  exit 1
fi

if ! grep -q "ltor-storage-isolation-demo" "$ROOT/crates/ltor-native-bridge/Cargo.toml"; then
  echo "error: missing ltor-storage-isolation-demo binary." >&2
  exit 1
fi

if ! grep -q "LTOR_CEF_FINGERPRINT_PREFERENCES_WIRED" "$ROOT/apps/desktop/cef/CMakeLists.txt"; then
  echo "error: CEF runtime scaffold missing fingerprint preferences wiring define." >&2
  exit 1
fi

if ! grep -q "ltor-fingerprint-runtime-demo" "$ROOT/crates/ltor-native-bridge/Cargo.toml"; then
  echo "error: missing ltor-fingerprint-runtime-demo binary." >&2
  exit 1
fi

if ! grep -q "complete_protection_claimed" "$ROOT/crates/ltor-native-bridge/src/fingerprint_runtime_preferences.rs"; then
  echo "error: fingerprint runtime scaffold missing complete_protection_claimed field." >&2
  exit 1
fi

if ! grep -q "clearnet_fallback_allowed" "$ROOT/crates/ltor-native-bridge/src/cef_tor_proxy.rs"; then
  echo "error: CEF Tor proxy scaffold missing clearnet_fallback_allowed field." >&2
  exit 1
fi

if ! grep -q "secure_deletion_claimed" "$ROOT/crates/ltor-native-bridge/src/storage_isolation.rs"; then
  echo "error: storage isolation scaffold missing secure_deletion_claimed field." >&2
  exit 1
fi

if ! grep -q "proxy_mode" "$ROOT/apps/desktop/cef/include/ltor_cef/cef_proxy_settings.hpp"; then
  echo "error: CEF proxy settings header missing proxy_mode." >&2
  exit 1
fi

if ! grep -q "on_before_browse_navigation_placeholder" "$ROOT/apps/desktop/native/include/ltor_desktop/navigation_gate.hpp"; then
  echo "error: navigation gate missing OnBeforeBrowse placeholder entry point." >&2
  exit 1
fi

if ! grep -q "on_before_download_placeholder" "$ROOT/apps/desktop/native/include/ltor_desktop/download_gate.hpp"; then
  echo "error: download gate missing OnBeforeDownload placeholder entry point." >&2
  exit 1
fi

if ! grep -q "on_before_permission_placeholder" "$ROOT/apps/desktop/native/include/ltor_desktop/permission_gate.hpp"; then
  echo "error: permission gate missing OnBeforePermission placeholder entry point." >&2
  exit 1
fi

if ! grep -q "on_before_external_protocol_placeholder" "$ROOT/apps/desktop/native/include/ltor_desktop/protocol_gate.hpp"; then
  echo "error: protocol gate missing OnBeforeExternalProtocol placeholder entry point." >&2
  exit 1
fi

if ! grep -q "ltor-prepare-cef-start-page" "$ROOT/crates/ltor-native-bridge/Cargo.toml"; then
  echo "error: missing ltor-prepare-cef-start-page binary." >&2
  exit 1
fi

if ! grep -q "resources_path" "$ROOT/apps/desktop/cef/include/ltor_cef/cef_browser_runtime.hpp"; then
  echo "error: CEF runtime config missing resources_path field." >&2
  exit 1
fi

CEF_RUNTIME_CPP="$ROOT/apps/desktop/cef/src/cef_browser_runtime.cpp"
CEF_RUNTIME_LOCAL="$ROOT/apps/desktop/cef/src/cef_browser_runtime_local.cpp"

if grep -E 'bool CefBrowserRuntime::cef_headers_compiled\(\) const;' "$CEF_RUNTIME_CPP" >/dev/null 2>&1; then
  echo "error: cef_browser_runtime.cpp has declaration-only cef_headers_compiled (define in cef_browser_runtime_local.cpp)." >&2
  exit 1
fi

if ! grep -q 'bool CefBrowserRuntime::cef_headers_compiled() const {' "$CEF_RUNTIME_LOCAL"; then
  echo "error: cef_browser_runtime_local.cpp missing cef_headers_compiled definition." >&2
  exit 1
fi

CEF_FINGERPRINT_CPP="$ROOT/apps/desktop/cef/src/cef_fingerprint_preferences.cpp"
if grep -q 'print_fingerprint_preferences_report' "$CEF_FINGERPRINT_CPP"; then
  if ! grep -qE '#include <(ostream|iostream|sstream)>' "$CEF_FINGERPRINT_CPP"; then
    echo "error: cef_fingerprint_preferences.cpp uses std::ostream but missing stream header include." >&2
    exit 1
  fi
fi

if ! grep -q "Chromium Embedded Framework.framework" "$ROOT/apps/desktop/cef/src/cef_sdk_validation.cpp"; then
  echo "error: cef_sdk_validation.cpp must handle macOS Chromium Embedded Framework.framework layout." >&2
  exit 1
fi

if ! grep -q "layout_kind" "$ROOT/apps/desktop/cef/src/cef_sdk_validation.cpp"; then
  echo "error: cef_sdk_validation.cpp must report sdk layout_kind." >&2
  exit 1
fi

if ! grep -q "ltor_cef_find_macos_framework_resources_path" "$ROOT/scripts/lib/cef-common.sh"; then
  echo "error: cef-common.sh must detect macOS framework resources path." >&2
  exit 1
fi

if ! grep -q "\-\-link-check" "$ROOT/scripts/run-local-cef-demo.sh"; then
  echo "error: run-local-cef-demo.sh must expose --link-check for local libcef link validation." >&2
  exit 1
fi

if ! grep -q "run_attempt_window" "$ROOT/scripts/run-local-cef-demo.sh"; then
  echo "error: run-local-cef-demo.sh must implement run_attempt_window for first-window validation." >&2
  exit 1
fi

if ! grep -q "first_window_attempt_requested" "$ROOT/apps/desktop/cef/include/ltor_cef/cef_browser_runtime.hpp"; then
  echo "error: CEF runtime header missing first_window_attempt_requested reporting." >&2
  exit 1
fi

if ! grep -q "cef_initialize_called" "$ROOT/apps/desktop/cef/include/ltor_cef/cef_browser_runtime_window.hpp"; then
  echo "error: CEF window attempt header missing cef_initialize_called reporting." >&2
  exit 1
fi

if ! grep -q "cef_shutdown_called" "$ROOT/apps/desktop/cef/include/ltor_cef/cef_browser_runtime_window.hpp"; then
  echo "error: CEF window attempt header missing cef_shutdown_called reporting." >&2
  exit 1
fi

if ! grep -q "shutdown_clean" "$ROOT/apps/desktop/cef/include/ltor_cef/cef_browser_runtime.hpp"; then
  echo "error: CEF runtime header missing shutdown_clean reporting." >&2
  exit 1
fi

if ! grep -q "SIGTERM" "$ROOT/scripts/run-local-cef-demo.sh"; then
  echo "error: run-local-cef-demo.sh must send SIGTERM before kill on attempt-window timeout." >&2
  exit 1
fi

if ! grep -q "cef_ephemeral_storage" "$ROOT/apps/desktop/cef/CMakeLists.txt"; then
  echo "error: apps/desktop/cef/CMakeLists.txt must build cef_ephemeral_storage.cpp." >&2
  exit 1
fi

if ! grep -q "keychain_integration_used_by_ltor" "$ROOT/apps/desktop/cef/include/ltor_cef/cef_browser_runtime.hpp"; then
  echo "error: CEF runtime header missing keychain_integration_used_by_ltor reporting." >&2
  exit 1
fi

if ! grep -q "tor_supervision_enabled" "$ROOT/apps/desktop/cef/include/ltor_cef/cef_browser_runtime.hpp"; then
  echo "error: CEF runtime header missing tor_supervision_enabled reporting." >&2
  exit 1
fi

if ! grep -q "browsing_locked_until_tor_ready" "$ROOT/apps/desktop/cef/src/cef_proxy_settings.cpp"; then
  echo "error: CEF proxy settings missing browsing_locked_until_tor_ready diagnostics." >&2
  exit 1
fi

if ! grep -q "tor_detection_mode" "$ROOT/apps/desktop/cef/src/cef_proxy_settings.cpp"; then
  echo "error: CEF proxy settings missing tor_detection_mode diagnostics." >&2
  exit 1
fi

if ! grep -q "apply_tor_detection_scaffold_defaults" "$ROOT/apps/desktop/cef/include/ltor_cef/cef_proxy_settings.hpp"; then
  echo "error: CEF proxy settings missing passive Tor detection scaffold." >&2
  exit 1
fi

if ! grep -q "pub mod detection" "$ROOT/crates/ltor-tor/src/lib.rs"; then
  echo "error: ltor-tor must export detection module." >&2
  exit 1
fi

if ! grep -q "pub mod bootstrap_readiness" "$ROOT/crates/ltor-tor/src/lib.rs"; then
  echo "error: ltor-tor must export bootstrap_readiness module." >&2
  exit 1
fi

if ! grep -q "apply_tor_bootstrap_readiness_scaffold_defaults" "$ROOT/apps/desktop/cef/include/ltor_cef/cef_proxy_settings.hpp"; then
  echo "error: CEF proxy settings missing bootstrap readiness scaffold." >&2
  exit 1
fi

if ! grep -q "tor_bootstrap_check_mode" "$ROOT/apps/desktop/cef/src/cef_proxy_settings.cpp"; then
  echo "error: CEF proxy settings missing tor_bootstrap_check_mode diagnostics." >&2
  exit 1
fi

if ! grep -q "apply_cef_tor_proxy_settings_scaffold_defaults" "$ROOT/apps/desktop/cef/include/ltor_cef/cef_proxy_settings.hpp"; then
  echo "error: CEF proxy settings missing CEF Tor proxy settings scaffold." >&2
  exit 1
fi

if ! grep -q "cef_proxy_applied_to_command_line" "$ROOT/apps/desktop/cef/src/cef_proxy_settings.cpp"; then
  echo "error: CEF proxy settings missing cef_proxy_applied_to_command_line diagnostics." >&2
  exit 1
fi

if ! grep -q "plan_cef_tor_proxy_settings" "$ROOT/crates/ltor-tor/src/proxy.rs"; then
  echo "error: ltor-tor must provide CEF proxy planning API." >&2
  exit 1
fi

if ! grep -q "cef_navigation_policy_hooks_present" "$ROOT/apps/desktop/cef/src/cef_navigation_policy_hooks.cpp"; then
  echo "error: CEF navigation policy hooks missing cef_navigation_policy_hooks_present." >&2
  exit 1
fi

if ! grep -q "CefNavigationPolicyHookScaffold" "$ROOT/apps/desktop/cef/include/ltor_cef/cef_navigation_policy_hooks.hpp"; then
  echo "error: CEF navigation policy hooks missing scaffold class." >&2
  exit 1
fi

if ! grep -q "cef_policy_enforcement_mode" "$ROOT/apps/desktop/cef/include/ltor_cef/cef_browser_runtime.hpp"; then
  echo "error: CEF runtime header missing policy enforcement diagnostics." >&2
  exit 1
fi

if ! grep -q "block_external_until_tor_ready" "$ROOT/apps/desktop/cef/src/cef_navigation_policy_hooks.cpp"; then
  echo "error: CEF navigation policy must block external browsing until Tor ready." >&2
  exit 1
fi

if ! grep -q "allow_packaged_start_page_only" "$ROOT/apps/desktop/cef/src/cef_navigation_policy_hooks.cpp"; then
  echo "error: CEF local file policy must allow packaged start page only." >&2
  exit 1
fi

if ! grep -q "cef_navigation_policy_diagnostics" "$ROOT/crates/ltor-session/src/lib.rs"; then
  echo "error: ltor-session must expose CEF navigation policy diagnostics." >&2
  exit 1
fi

if ! grep -q "cef_download_permission_policy_present" "$ROOT/apps/desktop/cef/src/cef_download_permission_policy.cpp"; then
  echo "error: CEF download permission policy missing cef_download_permission_policy_present." >&2
  exit 1
fi

if ! grep -q "CefDownloadPermissionPolicyScaffold" "$ROOT/apps/desktop/cef/include/ltor_cef/cef_download_permission_policy.hpp"; then
  echo "error: CEF download permission policy missing scaffold class." >&2
  exit 1
fi

if ! grep -q "cef_download_permission_default" "$ROOT/apps/desktop/cef/include/ltor_cef/cef_browser_runtime.hpp"; then
  echo "error: CEF runtime header missing download permission diagnostics." >&2
  exit 1
fi

if ! grep -q 'cef_download_permission_default = "deny"' "$ROOT/apps/desktop/cef/src/cef_download_permission_policy.cpp"; then
  echo "error: CEF download permission policy must deny downloads by default." >&2
  exit 1
fi

if ! grep -q "cef_download_permission_diagnostics" "$ROOT/crates/ltor-session/src/lib.rs"; then
  echo "error: ltor-session must expose CEF download permission diagnostics." >&2
  exit 1
fi

if ! grep -q "feature/cef-navigation-policy-hooks" "$ROOT/docs/cef-enforcement-plan.md"; then
  echo "error: cef-enforcement-plan.md must reference cef-navigation-policy-hooks branch." >&2
  exit 1
fi

if ! grep -q "feature/cef-download-permission-policy" "$ROOT/docs/cef-enforcement-plan.md"; then
  echo "error: cef-enforcement-plan.md must reference cef-download-permission-policy branch." >&2
  exit 1
fi

if ! grep -q "cef_popup_window_policy_present" "$ROOT/apps/desktop/cef/src/cef_popup_window_policy.cpp"; then
  echo "error: CEF popup window policy missing cef_popup_window_policy_present." >&2
  exit 1
fi

if ! grep -q "CefPopupWindowPolicyScaffold" "$ROOT/apps/desktop/cef/include/ltor_cef/cef_popup_window_policy.hpp"; then
  echo "error: CEF popup window policy missing scaffold class." >&2
  exit 1
fi

if ! grep -q "cef_popup_window_permission_default" "$ROOT/apps/desktop/cef/include/ltor_cef/cef_browser_runtime.hpp"; then
  echo "error: CEF runtime header missing popup window policy diagnostics." >&2
  exit 1
fi

if ! grep -q 'cef_popup_window_permission_default = "deny"' "$ROOT/apps/desktop/cef/src/cef_popup_window_policy.cpp"; then
  echo "error: CEF popup window policy must deny popups by default." >&2
  exit 1
fi

if ! grep -q "cef_popup_window_policy_diagnostics" "$ROOT/crates/ltor-session/src/lib.rs"; then
  echo "error: ltor-session must expose CEF popup window policy diagnostics." >&2
  exit 1
fi

if ! grep -q "feature/cef-popup-window-policy" "$ROOT/docs/cef-enforcement-plan.md"; then
  echo "error: cef-enforcement-plan.md must reference cef-popup-window-policy branch." >&2
  exit 1
fi

if ! grep -q "cef_javascript_dialog_policy_present" "$ROOT/apps/desktop/cef/src/cef_javascript_dialog_policy.cpp"; then
  echo "error: CEF JavaScript dialog policy missing cef_javascript_dialog_policy_present." >&2
  exit 1
fi

if ! grep -q "CefJavascriptDialogPolicyScaffold" "$ROOT/apps/desktop/cef/include/ltor_cef/cef_javascript_dialog_policy.hpp"; then
  echo "error: CEF JavaScript dialog policy missing scaffold class." >&2
  exit 1
fi

if ! grep -q "cef_javascript_dialog_permission_default" "$ROOT/apps/desktop/cef/include/ltor_cef/cef_browser_runtime.hpp"; then
  echo "error: CEF runtime header missing JavaScript dialog policy diagnostics." >&2
  exit 1
fi

if ! grep -q 'cef_javascript_dialog_permission_default = "auto_dismiss"' "$ROOT/apps/desktop/cef/src/cef_javascript_dialog_policy.cpp"; then
  echo "error: CEF JavaScript dialog policy must auto-dismiss dialogs by default." >&2
  exit 1
fi

if ! grep -q "cef_javascript_dialog_policy_diagnostics" "$ROOT/crates/ltor-session/src/lib.rs"; then
  echo "error: ltor-session must expose CEF JavaScript dialog policy diagnostics." >&2
  exit 1
fi

if ! grep -q "feature/cef-javascript-dialog-policy" "$ROOT/docs/cef-enforcement-plan.md"; then
  echo "error: cef-enforcement-plan.md must reference cef-javascript-dialog-policy branch." >&2
  exit 1
fi

if ! grep -q "cef_context_menu_policy_present" "$ROOT/apps/desktop/cef/src/cef_context_menu_policy.cpp"; then
  echo "error: CEF context menu policy missing cef_context_menu_policy_present." >&2
  exit 1
fi

if ! grep -q "CefContextMenuPolicyScaffold" "$ROOT/apps/desktop/cef/include/ltor_cef/cef_context_menu_policy.hpp"; then
  echo "error: CEF context menu policy missing scaffold class." >&2
  exit 1
fi

if ! grep -q "cef_context_menu_permission_default" "$ROOT/apps/desktop/cef/include/ltor_cef/cef_browser_runtime.hpp"; then
  echo "error: CEF runtime header missing context menu policy diagnostics." >&2
  exit 1
fi

if ! grep -q 'cef_context_menu_permission_default = "suppress"' "$ROOT/apps/desktop/cef/src/cef_context_menu_policy.cpp"; then
  echo "error: CEF context menu policy must suppress menus by default." >&2
  exit 1
fi

if ! grep -q "cef_context_menu_policy_diagnostics" "$ROOT/crates/ltor-session/src/lib.rs"; then
  echo "error: ltor-session must expose CEF context menu policy diagnostics." >&2
  exit 1
fi

if ! grep -q "feature/cef-context-menu-policy" "$ROOT/docs/cef-enforcement-plan.md"; then
  echo "error: cef-enforcement-plan.md must reference cef-context-menu-policy branch." >&2
  exit 1
fi

if ! grep -q "cef_devtools_policy_present" "$ROOT/apps/desktop/cef/src/cef_devtools_policy.cpp"; then
  echo "error: CEF DevTools policy missing cef_devtools_policy_present." >&2
  exit 1
fi

if ! grep -q "CefDevtoolsPolicyScaffold" "$ROOT/apps/desktop/cef/include/ltor_cef/cef_devtools_policy.hpp"; then
  echo "error: CEF DevTools policy missing scaffold class." >&2
  exit 1
fi

if ! grep -q "cef_devtools_permission_default" "$ROOT/apps/desktop/cef/include/ltor_cef/cef_browser_runtime.hpp"; then
  echo "error: CEF runtime header missing DevTools policy diagnostics." >&2
  exit 1
fi

if ! grep -q 'cef_devtools_permission_default = "deny"' "$ROOT/apps/desktop/cef/src/cef_devtools_policy.cpp"; then
  echo "error: CEF DevTools policy must deny DevTools by default." >&2
  exit 1
fi

if ! grep -q "cef_devtools_policy_diagnostics" "$ROOT/crates/ltor-session/src/lib.rs"; then
  echo "error: ltor-session must expose CEF DevTools policy diagnostics." >&2
  exit 1
fi

if ! grep -q "feature/cef-devtools-policy" "$ROOT/docs/cef-enforcement-plan.md"; then
  echo "error: cef-enforcement-plan.md must reference cef-devtools-policy branch." >&2
  exit 1
fi

if ! grep -q "cef_clipboard_policy_present" "$ROOT/apps/desktop/cef/src/cef_clipboard_policy.cpp"; then
  echo "error: CEF clipboard policy missing cef_clipboard_policy_present." >&2
  exit 1
fi

if ! grep -q "CefClipboardPolicyScaffold" "$ROOT/apps/desktop/cef/include/ltor_cef/cef_clipboard_policy.hpp"; then
  echo "error: CEF clipboard policy missing scaffold class." >&2
  exit 1
fi

if ! grep -q "cef_clipboard_permission_default" "$ROOT/apps/desktop/cef/include/ltor_cef/cef_browser_runtime.hpp"; then
  echo "error: CEF runtime header missing clipboard policy diagnostics." >&2
  exit 1
fi

if ! grep -q 'cef_clipboard_permission_default = "deny"' "$ROOT/apps/desktop/cef/src/cef_clipboard_policy.cpp"; then
  echo "error: CEF clipboard policy must deny clipboard access by default." >&2
  exit 1
fi

if ! grep -q "cef_clipboard_policy_diagnostics" "$ROOT/crates/ltor-session/src/lib.rs"; then
  echo "error: ltor-session must expose CEF clipboard policy diagnostics." >&2
  exit 1
fi

if ! grep -q "feature/cef-clipboard-policy" "$ROOT/docs/cef-enforcement-plan.md"; then
  echo "error: cef-enforcement-plan.md must reference cef-clipboard-policy branch." >&2
  exit 1
fi

if ! grep -q "cef_file_dialog_policy_present" "$ROOT/apps/desktop/cef/src/cef_file_dialog_policy.cpp"; then
  echo "error: CEF file dialog policy missing cef_file_dialog_policy_present." >&2
  exit 1
fi

if ! grep -q "CefFileDialogPolicyScaffold" "$ROOT/apps/desktop/cef/include/ltor_cef/cef_file_dialog_policy.hpp"; then
  echo "error: CEF file dialog policy missing scaffold class." >&2
  exit 1
fi

if ! grep -q "cef_file_dialog_permission_default" "$ROOT/apps/desktop/cef/include/ltor_cef/cef_browser_runtime.hpp"; then
  echo "error: CEF runtime header missing file dialog policy diagnostics." >&2
  exit 1
fi

if ! grep -q 'cef_file_dialog_permission_default = "deny"' "$ROOT/apps/desktop/cef/src/cef_file_dialog_policy.cpp"; then
  echo "error: CEF file dialog policy must deny file dialogs by default." >&2
  exit 1
fi

if ! grep -q "cef_file_dialog_policy_diagnostics" "$ROOT/crates/ltor-session/src/lib.rs"; then
  echo "error: ltor-session must expose CEF file dialog policy diagnostics." >&2
  exit 1
fi

if ! grep -q "feature/cef-file-dialog-policy" "$ROOT/docs/cef-enforcement-plan.md"; then
  echo "error: cef-enforcement-plan.md must reference cef-file-dialog-policy branch." >&2
  exit 1
fi

if ! grep -q "cef_permission_request_policy_present" "$ROOT/apps/desktop/cef/src/cef_permission_request_policy.cpp"; then
  echo "error: CEF permission request policy missing cef_permission_request_policy_present." >&2
  exit 1
fi

if ! grep -q "CefPermissionRequestPolicyScaffold" "$ROOT/apps/desktop/cef/include/ltor_cef/cef_permission_request_policy.hpp"; then
  echo "error: CEF permission request policy missing scaffold class." >&2
  exit 1
fi

if ! grep -q "cef_permission_request_default" "$ROOT/apps/desktop/cef/include/ltor_cef/cef_browser_runtime.hpp"; then
  echo "error: CEF runtime header missing permission request policy diagnostics." >&2
  exit 1
fi

if ! grep -q 'cef_permission_request_default = "deny"' "$ROOT/apps/desktop/cef/src/cef_permission_request_policy.cpp"; then
  echo "error: CEF permission request policy must deny permission requests by default." >&2
  exit 1
fi

if ! grep -q "cef_permission_request_policy_diagnostics" "$ROOT/crates/ltor-session/src/lib.rs"; then
  echo "error: ltor-session must expose CEF permission request policy diagnostics." >&2
  exit 1
fi

if ! grep -q "feature/cef-permission-request-policy" "$ROOT/docs/cef-enforcement-plan.md"; then
  echo "error: cef-enforcement-plan.md must reference cef-permission-request-policy branch." >&2
  exit 1
fi

if ! grep -q "cef_media_device_policy_present" "$ROOT/apps/desktop/cef/src/cef_media_device_policy.cpp"; then
  echo "error: CEF media device policy missing cef_media_device_policy_present." >&2
  exit 1
fi

if ! grep -q "CefMediaDevicePolicyScaffold" "$ROOT/apps/desktop/cef/include/ltor_cef/cef_media_device_policy.hpp"; then
  echo "error: CEF media device policy missing scaffold class." >&2
  exit 1
fi

if ! grep -q "cef_media_device_permission_default" "$ROOT/apps/desktop/cef/include/ltor_cef/cef_browser_runtime.hpp"; then
  echo "error: CEF runtime header missing media device policy diagnostics." >&2
  exit 1
fi

if ! grep -q 'cef_media_device_permission_default = "deny"' "$ROOT/apps/desktop/cef/src/cef_media_device_policy.cpp"; then
  echo "error: CEF media device policy must deny media device access by default." >&2
  exit 1
fi

if ! grep -q "cef_media_device_policy_diagnostics" "$ROOT/crates/ltor-session/src/lib.rs"; then
  echo "error: ltor-session must expose CEF media device policy diagnostics." >&2
  exit 1
fi

if ! grep -q "feature/cef-media-device-policy" "$ROOT/docs/cef-enforcement-plan.md"; then
  echo "error: cef-enforcement-plan.md must reference cef-media-device-policy branch." >&2
  exit 1
fi

if ! grep -q "cef_printing_policy_present" "$ROOT/apps/desktop/cef/src/cef_printing_policy.cpp"; then
  echo "error: CEF printing policy missing cef_printing_policy_present." >&2
  exit 1
fi

if ! grep -q "CefPrintingPolicyScaffold" "$ROOT/apps/desktop/cef/include/ltor_cef/cef_printing_policy.hpp"; then
  echo "error: CEF printing policy missing scaffold class." >&2
  exit 1
fi

if ! grep -q "cef_printing_permission_default" "$ROOT/apps/desktop/cef/include/ltor_cef/cef_browser_runtime.hpp"; then
  echo "error: CEF runtime header missing printing policy diagnostics." >&2
  exit 1
fi

if ! grep -q 'cef_printing_permission_default = "deny"' "$ROOT/apps/desktop/cef/src/cef_printing_policy.cpp"; then
  echo "error: CEF printing policy must deny printing by default." >&2
  exit 1
fi

if ! grep -q "cef_printing_policy_diagnostics" "$ROOT/crates/ltor-session/src/lib.rs"; then
  echo "error: ltor-session must expose CEF printing policy diagnostics." >&2
  exit 1
fi

if ! grep -q "feature/cef-printing-policy" "$ROOT/docs/cef-enforcement-plan.md"; then
  echo "error: cef-enforcement-plan.md must reference cef-printing-policy branch." >&2
  exit 1
fi

if ! grep -q "cef_ssl_certificate_policy_present" "$ROOT/apps/desktop/cef/src/cef_ssl_certificate_policy.cpp"; then
  echo "error: CEF SSL/certificate policy missing cef_ssl_certificate_policy_present." >&2
  exit 1
fi

if ! grep -q "CefSslCertificatePolicyScaffold" "$ROOT/apps/desktop/cef/include/ltor_cef/cef_ssl_certificate_policy.hpp"; then
  echo "error: CEF SSL/certificate policy missing scaffold class." >&2
  exit 1
fi

if ! grep -q "cef_ssl_certificate_permission_default" "$ROOT/apps/desktop/cef/include/ltor_cef/cef_browser_runtime.hpp"; then
  echo "error: CEF runtime header missing SSL/certificate policy diagnostics." >&2
  exit 1
fi

if ! grep -q 'cef_ssl_certificate_permission_default = "fail_closed"' "$ROOT/apps/desktop/cef/src/cef_ssl_certificate_policy.cpp"; then
  echo "error: CEF SSL/certificate policy must fail closed by default." >&2
  exit 1
fi

if ! grep -q "cef_ssl_certificate_policy_diagnostics" "$ROOT/crates/ltor-session/src/lib.rs"; then
  echo "error: ltor-session must expose CEF SSL/certificate policy diagnostics." >&2
  exit 1
fi

if ! grep -q "feature/cef-ssl-certificate-policy-scaffold" "$ROOT/docs/cef-enforcement-plan.md"; then
  echo "error: cef-enforcement-plan.md must reference cef-ssl-certificate-policy-scaffold branch." >&2
  exit 1
fi

if ! grep -q "cef_request_resource_policy_present" "$ROOT/apps/desktop/cef/src/cef_request_resource_policy.cpp"; then
  echo "error: CEF request/resource policy missing cef_request_resource_policy_present." >&2
  exit 1
fi

if ! grep -q "CefRequestResourcePolicyScaffold" "$ROOT/apps/desktop/cef/include/ltor_cef/cef_request_resource_policy.hpp"; then
  echo "error: CEF request/resource policy missing scaffold class." >&2
  exit 1
fi

if ! grep -q "cef_request_resource_permission_default" "$ROOT/apps/desktop/cef/include/ltor_cef/cef_browser_runtime.hpp"; then
  echo "error: CEF runtime header missing request/resource policy diagnostics." >&2
  exit 1
fi

if ! grep -q 'cef_request_resource_permission_default = "deny"' "$ROOT/apps/desktop/cef/src/cef_request_resource_policy.cpp"; then
  echo "error: CEF request/resource policy must deny external resources by default." >&2
  exit 1
fi

if ! grep -q "cef_request_resource_policy_diagnostics" "$ROOT/crates/ltor-session/src/lib.rs"; then
  echo "error: ltor-session must expose CEF request/resource policy diagnostics." >&2
  exit 1
fi

if ! grep -q "feature/cef-request-resource-policy-scaffold" "$ROOT/docs/cef-enforcement-plan.md"; then
  echo "error: cef-enforcement-plan.md must reference cef-request-resource-policy-scaffold branch." >&2
  exit 1
fi

if ! grep -q "cef_cookie_policy_present" "$ROOT/apps/desktop/cef/src/cef_cookie_policy.cpp"; then
  echo "error: CEF cookie policy missing cef_cookie_policy_present." >&2
  exit 1
fi

if ! grep -q "CefCookiePolicyScaffold" "$ROOT/apps/desktop/cef/include/ltor_cef/cef_cookie_policy.hpp"; then
  echo "error: CEF cookie policy missing scaffold class." >&2
  exit 1
fi

if ! grep -q "cef_cookie_permission_default" "$ROOT/apps/desktop/cef/include/ltor_cef/cef_browser_runtime.hpp"; then
  echo "error: CEF runtime header missing cookie policy diagnostics." >&2
  exit 1
fi

if ! grep -q 'cef_cookie_permission_default = "deny"' "$ROOT/apps/desktop/cef/src/cef_cookie_policy.cpp"; then
  echo "error: CEF cookie policy must deny cookie access by default." >&2
  exit 1
fi

if ! grep -q "cef_cookie_policy_diagnostics" "$ROOT/crates/ltor-session/src/lib.rs"; then
  echo "error: ltor-session must expose CEF cookie policy diagnostics." >&2
  exit 1
fi

if ! grep -q "feature/cef-cookie-policy-scaffold" "$ROOT/docs/cef-enforcement-plan.md"; then
  echo "error: cef-enforcement-plan.md must reference cef-cookie-policy-scaffold branch." >&2
  exit 1
fi

if ! grep -q "cef_cache_storage_policy_present" "$ROOT/apps/desktop/cef/src/cef_cache_storage_policy.cpp"; then
  echo "error: CEF cache/storage policy missing cef_cache_storage_policy_present." >&2
  exit 1
fi

if ! grep -q "CefCacheStoragePolicyScaffold" "$ROOT/apps/desktop/cef/include/ltor_cef/cef_cache_storage_policy.hpp"; then
  echo "error: CEF cache/storage policy missing scaffold class." >&2
  exit 1
fi

if ! grep -q "cef_cache_storage_permission_default" "$ROOT/apps/desktop/cef/include/ltor_cef/cef_browser_runtime.hpp"; then
  echo "error: CEF runtime header missing cache/storage policy diagnostics." >&2
  exit 1
fi

if ! grep -q 'cef_cache_storage_permission_default = "deny"' "$ROOT/apps/desktop/cef/src/cef_cache_storage_policy.cpp"; then
  echo "error: CEF cache/storage policy must deny storage persistence by default." >&2
  exit 1
fi

if ! grep -q "cef_cache_storage_policy_diagnostics" "$ROOT/crates/ltor-session/src/lib.rs"; then
  echo "error: ltor-session must expose CEF cache/storage policy diagnostics." >&2
  exit 1
fi

if ! grep -q "feature/cef-cache-storage-policy-scaffold" "$ROOT/docs/cef-enforcement-plan.md"; then
  echo "error: cef-enforcement-plan.md must reference cef-cache-storage-policy-scaffold branch." >&2
  exit 1
fi

if ! grep -q "cef_service_worker_policy_present" "$ROOT/apps/desktop/cef/src/cef_service_worker_policy.cpp"; then
  echo "error: CEF service-worker policy missing cef_service_worker_policy_present." >&2
  exit 1
fi

if ! grep -q "CefServiceWorkerPolicyScaffold" "$ROOT/apps/desktop/cef/include/ltor_cef/cef_service_worker_policy.hpp"; then
  echo "error: CEF service-worker policy missing scaffold class." >&2
  exit 1
fi

if ! grep -q "cef_service_worker_permission_default" "$ROOT/apps/desktop/cef/include/ltor_cef/cef_browser_runtime.hpp"; then
  echo "error: CEF runtime header missing service-worker policy diagnostics." >&2
  exit 1
fi

if ! grep -q 'cef_service_worker_permission_default = "deny"' "$ROOT/apps/desktop/cef/src/cef_service_worker_policy.cpp"; then
  echo "error: CEF service-worker policy must deny service-worker access by default." >&2
  exit 1
fi

if ! grep -q "cef_service_worker_policy_diagnostics" "$ROOT/crates/ltor-session/src/lib.rs"; then
  echo "error: ltor-session must expose CEF service-worker policy diagnostics." >&2
  exit 1
fi

if ! grep -q "feature/cef-service-worker-policy-scaffold" "$ROOT/docs/cef-enforcement-plan.md"; then
  echo "error: cef-enforcement-plan.md must reference cef-service-worker-policy-scaffold branch." >&2
  exit 1
fi

if ! grep -q "cef_extension_policy_present" "$ROOT/apps/desktop/cef/src/cef_extension_policy.cpp"; then
  echo "error: CEF extension policy missing cef_extension_policy_present." >&2
  exit 1
fi

if ! grep -q "CefExtensionPolicyScaffold" "$ROOT/apps/desktop/cef/include/ltor_cef/cef_extension_policy.hpp"; then
  echo "error: CEF extension policy missing scaffold class." >&2
  exit 1
fi

if ! grep -q "cef_extension_permission_default" "$ROOT/apps/desktop/cef/include/ltor_cef/cef_browser_runtime.hpp"; then
  echo "error: CEF runtime header missing extension policy diagnostics." >&2
  exit 1
fi

if ! grep -q 'cef_extension_permission_default = "deny"' "$ROOT/apps/desktop/cef/src/cef_extension_policy.cpp"; then
  echo "error: CEF extension policy must deny extension access by default." >&2
  exit 1
fi

if ! grep -q "cef_extension_policy_diagnostics" "$ROOT/crates/ltor-session/src/lib.rs"; then
  echo "error: ltor-session must expose CEF extension policy diagnostics." >&2
  exit 1
fi

if ! grep -q "feature/cef-extension-policy-scaffold" "$ROOT/docs/cef-enforcement-plan.md"; then
  echo "error: cef-enforcement-plan.md must reference cef-extension-policy-scaffold branch." >&2
  exit 1
fi

if ! grep -q "cef_tor_proxy_settings_present" "$ROOT/apps/desktop/cef/src/cef_tor_proxy_settings.cpp"; then
  echo "error: CEF Tor proxy settings policy missing cef_tor_proxy_settings_present." >&2
  exit 1
fi

if ! grep -q "CefTorProxySettingsScaffold" "$ROOT/apps/desktop/cef/include/ltor_cef/cef_tor_proxy_settings.hpp"; then
  echo "error: CEF Tor proxy settings policy missing scaffold class." >&2
  exit 1
fi

if ! grep -q "cef_tor_proxy_settings_state" "$ROOT/apps/desktop/cef/include/ltor_cef/cef_browser_runtime.hpp"; then
  echo "error: CEF runtime header missing Tor proxy settings policy diagnostics." >&2
  exit 1
fi

if ! grep -q 'cef_tor_proxy_settings_state = "blocked_until_tor_ready"' "$ROOT/apps/desktop/cef/src/cef_tor_proxy_settings.cpp"; then
  echo "error: CEF Tor proxy settings must remain blocked until Tor ready by default." >&2
  exit 1
fi

if ! grep -q "cef_tor_proxy_settings_policy_diagnostics" "$ROOT/crates/ltor-session/src/lib.rs"; then
  echo "error: ltor-session must expose CEF Tor proxy settings policy diagnostics." >&2
  exit 1
fi

if ! grep -q "feature/cef-tor-proxy-settings-scaffold" "$ROOT/docs/cef-enforcement-plan.md"; then
  echo "error: cef-enforcement-plan.md must reference cef-tor-proxy-settings-scaffold branch." >&2
  exit 1
fi

if ! grep -q "cef_tor_readiness_gate_present" "$ROOT/apps/desktop/cef/src/cef_tor_readiness_gate.cpp"; then
  echo "error: CEF Tor-readiness gate missing cef_tor_readiness_gate_present." >&2
  exit 1
fi

if ! grep -q "CefTorReadinessGateScaffold" "$ROOT/apps/desktop/cef/include/ltor_cef/cef_tor_readiness_gate.hpp"; then
  echo "error: CEF Tor-readiness gate missing scaffold class." >&2
  exit 1
fi

if ! grep -q "tor_readiness_current_state" "$ROOT/apps/desktop/cef/include/ltor_cef/cef_browser_runtime.hpp"; then
  echo "error: CEF runtime header missing Tor-readiness gate diagnostics." >&2
  exit 1
fi

if ! grep -q 'tor_readiness_current_state = "not_ready"' "$ROOT/apps/desktop/cef/src/cef_tor_readiness_gate.cpp"; then
  echo "error: CEF Tor-readiness gate must remain not_ready by default." >&2
  exit 1
fi

if ! grep -q "cef_tor_readiness_gate_diagnostics" "$ROOT/crates/ltor-session/src/lib.rs"; then
  echo "error: ltor-session must expose CEF Tor-readiness gate diagnostics." >&2
  exit 1
fi

if ! grep -q "plan_tor_readiness_gated_runtime" "$ROOT/crates/ltor-tor/src/readiness_gate.rs"; then
  echo "error: ltor-tor must expose plan_tor_readiness_gated_runtime." >&2
  exit 1
fi

if ! grep -q "feature/tor-readiness-gated-runtime-scaffold" "$ROOT/docs/cef-enforcement-plan.md"; then
  echo "error: cef-enforcement-plan.md must reference tor-readiness-gated-runtime-scaffold branch." >&2
  exit 1
fi

if ! grep -q "cef_proxy_apply_guard_present" "$ROOT/apps/desktop/cef/src/cef_proxy_apply_readiness_guard.cpp"; then
  echo "error: CEF proxy-apply readiness guard missing cef_proxy_apply_guard_present." >&2
  exit 1
fi

if ! grep -q "CefProxyApplyReadinessGuardScaffold" "$ROOT/apps/desktop/cef/include/ltor_cef/cef_proxy_apply_readiness_guard.hpp"; then
  echo "error: CEF proxy-apply readiness guard missing scaffold class." >&2
  exit 1
fi

if ! grep -q 'cef_proxy_apply_current_state = "blocked_until_tor_ready"' "$ROOT/apps/desktop/cef/src/cef_proxy_apply_readiness_guard.cpp"; then
  echo "error: CEF proxy-apply readiness guard must remain blocked by default." >&2
  exit 1
fi

if ! grep -q "cef_proxy_apply_readiness_guard_diagnostics" "$ROOT/crates/ltor-session/src/lib.rs"; then
  echo "error: ltor-session must expose CEF proxy-apply readiness guard diagnostics." >&2
  exit 1
fi

if ! grep -q "plan_cef_proxy_apply_readiness_guard" "$ROOT/crates/ltor-tor/src/proxy_apply_readiness_guard.rs"; then
  echo "error: ltor-tor must expose plan_cef_proxy_apply_readiness_guard." >&2
  exit 1
fi

if ! grep -q "feature/cef-proxy-apply-readiness-guard-scaffold" "$ROOT/docs/cef-enforcement-plan.md"; then
  echo "error: cef-enforcement-plan.md must reference cef-proxy-apply-readiness-guard-scaffold branch." >&2
  exit 1
fi

if ! grep -q "cef_proxy_apply_dry_run_report_present" "$ROOT/apps/desktop/cef/src/cef_proxy_apply_dry_run_report.cpp"; then
  echo "error: CEF proxy-apply dry-run report missing cef_proxy_apply_dry_run_report_present." >&2
  exit 1
fi

if ! grep -q "CefProxyApplyDryRunReportScaffold" "$ROOT/apps/desktop/cef/include/ltor_cef/cef_proxy_apply_dry_run_report.hpp"; then
  echo "error: CEF proxy-apply dry-run report missing scaffold class." >&2
  exit 1
fi

if ! grep -q 'cef_proxy_apply_current_state = "dry_run_only"' "$ROOT/apps/desktop/cef/src/cef_proxy_apply_dry_run_report.cpp"; then
  echo "error: CEF proxy-apply dry-run report must remain dry-run only by default." >&2
  exit 1
fi

if ! grep -q "cef_proxy_apply_dry_run_report_diagnostics" "$ROOT/crates/ltor-session/src/lib.rs"; then
  echo "error: ltor-session must expose CEF proxy-apply dry-run report diagnostics." >&2
  exit 1
fi

if ! grep -q "plan_cef_proxy_apply_dry_run_report" "$ROOT/crates/ltor-tor/src/proxy_apply_dry_run_report.rs"; then
  echo "error: ltor-tor must expose plan_cef_proxy_apply_dry_run_report." >&2
  exit 1
fi

if ! grep -q "feature/cef-proxy-apply-dry-run-report" "$ROOT/docs/cef-enforcement-plan.md"; then
  echo "error: cef-enforcement-plan.md must reference cef-proxy-apply-dry-run-report branch." >&2
  exit 1
fi

if ! grep -q "cef_proxy_apply_opt_in_manual_path_present" "$ROOT/apps/desktop/cef/src/cef_proxy_apply_opt_in_manual_path.cpp"; then
  echo "error: CEF proxy-apply opt-in/manual path missing cef_proxy_apply_opt_in_manual_path_present." >&2
  exit 1
fi

if ! grep -q "CefProxyApplyOptInManualPathScaffold" "$ROOT/apps/desktop/cef/include/ltor_cef/cef_proxy_apply_opt_in_manual_path.hpp"; then
  echo "error: CEF proxy-apply opt-in/manual path missing scaffold class." >&2
  exit 1
fi

if ! grep -q 'cef_proxy_apply_opt_in_manual_path_enabled_by_default = false' "$ROOT/apps/desktop/cef/src/cef_proxy_apply_opt_in_manual_path.cpp"; then
  echo "error: CEF proxy-apply opt-in/manual path must remain disabled by default." >&2
  exit 1
fi

if ! grep -q "cef_proxy_apply_opt_in_manual_path_diagnostics" "$ROOT/crates/ltor-session/src/lib.rs"; then
  echo "error: ltor-session must expose CEF proxy-apply opt-in/manual path diagnostics." >&2
  exit 1
fi

if ! grep -q "plan_cef_proxy_apply_opt_in_manual_path" "$ROOT/crates/ltor-tor/src/proxy_apply_opt_in_manual_path.rs"; then
  echo "error: ltor-tor must expose plan_cef_proxy_apply_opt_in_manual_path." >&2
  exit 1
fi

if ! grep -q "feature/cef-proxy-apply-opt-in-manual-path" "$ROOT/docs/cef-enforcement-plan.md"; then
  echo "error: cef-enforcement-plan.md must reference cef-proxy-apply-opt-in-manual-path branch." >&2
  exit 1
fi

if ! grep -q "cef_tor_opt_in_launch_present" "$ROOT/apps/desktop/cef/src/cef_tor_opt_in_launch.cpp"; then
  echo "error: CEF opt-in local Tor launch missing cef_tor_opt_in_launch_present." >&2
  exit 1
fi

if ! grep -q "CefTorOptInLaunchScaffold" "$ROOT/apps/desktop/cef/include/ltor_cef/cef_tor_opt_in_launch.hpp"; then
  echo "error: CEF opt-in local Tor launch missing scaffold class." >&2
  exit 1
fi

if ! grep -q "tor_local_launch_state" "$ROOT/apps/desktop/cef/include/ltor_cef/cef_browser_runtime.hpp"; then
  echo "error: CEF runtime header missing opt-in local Tor launch diagnostics." >&2
  exit 1
fi

if ! grep -q 'tor_local_launch_state = "launch_blocked_by_default"' "$ROOT/apps/desktop/cef/src/cef_tor_opt_in_launch.cpp"; then
  echo "error: CEF opt-in local Tor launch must remain blocked by default." >&2
  exit 1
fi

if ! grep -q "cef_tor_opt_in_launch_diagnostics" "$ROOT/crates/ltor-session/src/lib.rs"; then
  echo "error: ltor-session must expose CEF opt-in local Tor launch diagnostics." >&2
  exit 1
fi

if ! grep -q "plan_tor_opt_in_local_launch" "$ROOT/crates/ltor-tor/src/opt_in_launch.rs"; then
  echo "error: ltor-tor must expose plan_tor_opt_in_local_launch." >&2
  exit 1
fi

if ! grep -q "feature/tor-runtime-opt-in-local-launch-scaffold" "$ROOT/docs/cef-enforcement-plan.md"; then
  echo "error: cef-enforcement-plan.md must reference tor-runtime-opt-in-local-launch-scaffold branch." >&2
  exit 1
fi

if ! grep -q "cef_tor_opt_in_launch_command_present" "$ROOT/apps/desktop/cef/src/cef_tor_opt_in_launch_command.cpp"; then
  echo "error: CEF opt-in Tor launch command missing cef_tor_opt_in_launch_command_present." >&2
  exit 1
fi

if ! grep -q "CefTorOptInLaunchCommandScaffold" "$ROOT/apps/desktop/cef/include/ltor_cef/cef_tor_opt_in_launch_command.hpp"; then
  echo "error: CEF opt-in Tor launch command missing scaffold class." >&2
  exit 1
fi

if ! grep -q 'tor_opt_in_launch_command_state = "launch_blocked_by_default"' "$ROOT/apps/desktop/cef/src/cef_tor_opt_in_launch_command.cpp"; then
  echo "error: CEF opt-in Tor launch command must remain blocked by default." >&2
  exit 1
fi

if ! grep -q "cef_tor_opt_in_launch_command_diagnostics" "$ROOT/crates/ltor-session/src/lib.rs"; then
  echo "error: ltor-session must expose CEF opt-in Tor launch command diagnostics." >&2
  exit 1
fi

if ! grep -q "plan_tor_opt_in_launch_command" "$ROOT/crates/ltor-tor/src/opt_in_launch_command.rs"; then
  echo "error: ltor-tor must expose plan_tor_opt_in_launch_command." >&2
  exit 1
fi

if ! grep -q "feature/tor-runtime-opt-in-launch-command" "$ROOT/docs/cef-enforcement-plan.md"; then
  echo "error: cef-enforcement-plan.md must reference tor-runtime-opt-in-launch-command branch." >&2
  exit 1
fi

if ! grep -q "tor-runtime-supervision-plan.md" "$ROOT/docs/cef-enforcement-plan.md"; then
  echo "error: cef-enforcement-plan.md must reference tor-runtime-supervision-plan.md." >&2
  exit 1
fi

if ! grep -q "ltor_cef_export_ephemeral_storage_env" "$ROOT/scripts/lib/cef-common.sh"; then
  echo "error: cef-common.sh must export ephemeral CEF storage environment paths." >&2
  exit 1
fi

if ! grep -q "ltor_stage_macos_cef_dev_app" "$ROOT/scripts/lib/cef-common.sh"; then
  echo "error: cef-common.sh must implement ltor_stage_macos_cef_dev_app for macOS Helper staging." >&2
  exit 1
fi

if ! grep -q "ltor-cef-helper" "$ROOT/apps/desktop/cef/CMakeLists.txt"; then
  echo "error: apps/desktop/cef/CMakeLists.txt must define ltor-cef-helper for macOS." >&2
  exit 1
fi

if ! grep -q "LTOR_CEF_MACOS_APP_BUNDLE" "$ROOT/apps/desktop/cef/src/cef_browser_runtime_window.cpp"; then
  echo "error: CEF window runtime must support LTOR_CEF_MACOS_APP_BUNDLE mode." >&2
  exit 1
fi

if ! grep -q "ltor_stage_macos_cef_bundle_contents" "$ROOT/scripts/lib/cef-common.sh"; then
  echo "error: cef-common.sh must implement ltor_stage_macos_cef_bundle_contents for app bundle staging." >&2
  exit 1
fi

if ! grep -q "ltor_build_linked_cef_runtime" "$ROOT/scripts/lib/cef-common.sh"; then
  echo "error: cef-common.sh must implement ltor_build_linked_cef_runtime." >&2
  exit 1
fi

if ! grep -q "attempt-window" "$ROOT/docs/cef-local-build.md"; then
  echo "error: docs/cef-local-build.md must document --attempt-window." >&2
  exit 1
fi

if ! grep -q "CEF_ROOT" "$ROOT/apps/desktop/cef/cmake/LtorCefSdk.cmake"; then
  echo "error: LtorCefSdk.cmake must map LTOR_CEF_ROOT to CEF_ROOT for find_package(CEF)." >&2
  exit 1
fi

if ! grep -q "CEF_LIBCEF_DLL_WRAPPER_PATH" "$ROOT/apps/desktop/cef/cmake/LtorCefSdk.cmake"; then
  echo "error: LtorCefSdk.cmake must use CEF_LIBCEF_DLL_WRAPPER_PATH for libcef_dll wrapper." >&2
  exit 1
fi

if ! grep -q "sdk_layout_kind" "$ROOT/apps/desktop/cef/include/ltor_cef/cef_browser_runtime.hpp"; then
  echo "error: CEF runtime header missing sdk_layout_kind reporting." >&2
  exit 1
fi

if [ -f "$ROOT/.github/workflows/ci.yml" ]; then
  if grep -q "LTOR_ENABLE_LOCAL_CEF" "$ROOT/.github/workflows/ci.yml"; then
    echo "error: CI workflow must not enable LTOR_ENABLE_LOCAL_CEF." >&2
    exit 1
  fi
  echo "OK: CI workflow does not require CEF runtime scaffold."
fi

if [ "$DRY_RUN" -eq 1 ]; then
  if command -v cmake >/dev/null 2>&1; then
    CMAKE_TEST_DIR="$ROOT/build/check-cef-runtime-scaffold-dry"
    rm -rf "$CMAKE_TEST_DIR"
    cmake -S "$ROOT" -B "$CMAKE_TEST_DIR" -DLTOR_ENABLE_LOCAL_CEF=OFF >/dev/null
    echo "OK: CMake configures with LTOR_ENABLE_LOCAL_CEF=OFF."
    if cmake --build "$CMAKE_TEST_DIR" --target ltor-cef-runtime >/dev/null 2>&1; then
      echo "error: ltor-cef-runtime must not build when LTOR_ENABLE_LOCAL_CEF=OFF." >&2
      exit 1
    fi
    echo "OK: ltor-cef-runtime target is disabled when LTOR_ENABLE_LOCAL_CEF=OFF."
  else
    echo "Note: cmake not found; skipped default CMake configure check."
  fi

  echo ""
  echo "Dry-run mode (CI-safe): scaffold structure validated."
  echo "CEF SDK is not required for this check."
  echo ""
  echo "Local demo runner:"
  echo "  ./scripts/run-local-cef-demo.sh --check-only"
  echo "  ./scripts/run-local-cef-demo.sh --build   # requires local SDK"
  echo "  ./scripts/run-local-cef-demo.sh --link-check  # local libcef link validation"
  echo "  ./scripts/run-local-cef-demo.sh --navigation-check  # CI-safe navigation gate dry-run"
  echo "  ./scripts/run-local-cef-demo.sh --download-check    # CI-safe download gate dry-run"
  echo "  ./scripts/run-local-cef-demo.sh --permission-check  # CI-safe permission gate dry-run"
  echo "  ./scripts/run-local-cef-demo.sh --protocol-check      # CI-safe protocol gate dry-run"
  echo "  ./scripts/run-local-cef-demo.sh --proxy-check         # CI-safe Tor proxy settings dry-run"
  echo "  ./scripts/run-local-cef-demo.sh --prepare-start-page  # CI-safe HTML generation"
  echo "  ./scripts/run-local-cef-demo.sh --start-page         # generated static start page"
  echo "  ./scripts/run-local-cef-demo.sh --run     # requires local SDK"
  echo "  ./scripts/run-local-cef-demo.sh --attempt-window  # opt-in window attempt"
  echo ""
  echo "Lower-level build check: $0 --build"
  echo "See $DOC for SDK setup."
  exit 0
fi

echo ""
echo "Build mode: configuring local CEF runtime scaffold..."

if ! command -v cmake >/dev/null 2>&1; then
  echo "error: cmake is required for --build mode." >&2
  exit 1
fi

if ! CEF_ROOT="$(ltor_find_cef_root "$ROOT")"; then
  ltor_print_cef_sdk_missing "$DOC" >&2
  exit 1
fi

BUILD_DIR="$ROOT/build/check-cef-runtime-scaffold"
rm -rf "$BUILD_DIR"

cmake -S "$ROOT" -B "$BUILD_DIR" \
  -DLTOR_ENABLE_LOCAL_CEF=ON \
  -DLTOR_CEF_ROOT="$CEF_ROOT"

cmake --build "$BUILD_DIR" --target ltor-cef-runtime

BINARY="$(ltor_cef_runtime_binary_path "$BUILD_DIR")"
if [ ! -x "$BINARY" ]; then
  echo "error: expected executable at $BINARY" >&2
  exit 1
fi

echo "==> Smoke-running ltor-cef-runtime"
set +e
"$BINARY" >"$ROOT/build/check-cef-runtime-scaffold-smoke.log" 2>&1
exit_code=$?
set -e

case "$exit_code" in
  0|4)
    ;;
  *)
    echo "error: ltor-cef-runtime exited with status $exit_code" >&2
    cat "$ROOT/build/check-cef-runtime-scaffold-smoke.log" >&2
    exit 1
    ;;
esac

smoke_log="$ROOT/build/check-cef-runtime-scaffold-smoke.log"
for pattern in \
  "local-only CEF runtime demo" \
  "CEF runtime config summary" \
  "runtime_privacy_enforcement: not_complete" \
  "does not guarantee anonymity" \
  "action_gate_before_start_page: true" \
  "start_page_source:" \
  "start_page_load_mode:" \
  "proxy_mode: tor_socks_planned" \
  "clearnet_fallback_allowed: false" \
  "storage_mode: ephemeral_session" \
  "storage_secure_deletion_claimed: false" \
  "fingerprint_mode: standard" \
  "fingerprint_complete_protection_claimed: false" \
  "fingerprint_runtime_enforcement_active: false"
do
  if ! grep -q "$pattern" "$smoke_log"; then
    echo "error: smoke output missing expected line: $pattern" >&2
    cat "$smoke_log" >&2
    exit 1
  fi
done

if ! grep -Eq "browser_window_launch: (local_build_ready|local_launch_unavailable|local_launch_attempted|placeholder_only)" "$smoke_log"; then
  echo "error: smoke output missing browser_window_launch status." >&2
  cat "$smoke_log" >&2
  exit 1
fi

echo "OK: local CEF browser runtime scaffold built and smoke-run succeeded."
echo "Note: this is not a fully functional browser; CefInitialize is not called yet."
