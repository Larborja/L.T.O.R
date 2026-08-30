#!/bin/sh
# CI-safe validator for Lethe Browser v0.1.1 Path A home search and new tab fix.
# No app launch, Tor launch, CEF launch, network, upload, or release creation.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
FIX_DOC="$ROOT/docs/v0.1.1-path-a-home-search-and-new-tab-fix.md"
START_PAGE_RS="$ROOT/crates/ltor-native-bridge/src/cef_start_page.rs"
BRIDGE_CPP="$ROOT/apps/desktop/cef/src/cef_packaged_path_a_home_search_bridge.cpp"
BRIDGE_HPP="$ROOT/apps/desktop/cef/include/ltor_cef/cef_packaged_path_a_home_search_bridge.hpp"
WINDOW_CPP="$ROOT/apps/desktop/cef/src/cef_browser_runtime_window.cpp"
WINDOW_MM="$ROOT/apps/desktop/cef/src/cef_browser_runtime_window_mac.mm"
RUNTIME_CPP="$ROOT/apps/desktop/cef/src/cef_packaged_path_a_runtime.cpp"
LAUNCHER="$ROOT/scripts/templates/macos/lethe-browser-path-a-launcher.sh"
BUILD_SH="$ROOT/scripts/build-v0.1.1-path-a-release-app.sh"
PROTOTYPE="$ROOT/scripts/ltor-prototype.sh"
CEF_SOCKS_DOC="$ROOT/docs/v0.1.1-path-a-cef-socks-connectivity-fix.md"
APPKIT_DOC="$ROOT/docs/v0.1.1-path-a-appkit-unexpected-quit-fix.md"

require_file() {
  path="$1"; label="$2"
  if [ ! -f "$path" ]; then echo "error: missing $label: $path" >&2; exit 1; fi
}
require_pattern_in() {
  content="$1"; pattern="$2"; label="$3"
  if ! printf '%s' "$content" | grep -qiF -e "$pattern"; then echo "error: missing $label: $pattern" >&2; exit 1; fi
}
require_pattern_absent() {
  content="$1"; pattern="$2"; label="$3"
  if printf '%s' "$content" | grep -qiF -e "$pattern"; then echo "error: forbidden $label: $pattern" >&2; exit 1; fi
}

echo "==> Lethe Browser v0.1.1 Path A home search and new tab fix check"
echo "Repository: $ROOT"
echo

require_file "$FIX_DOC" "home search fix doc"
require_file "$START_PAGE_RS" "cef start page rs"
require_file "$BRIDGE_CPP" "home search bridge cpp"
require_file "$BRIDGE_HPP" "home search bridge hpp"
require_file "$WINDOW_CPP" "browser runtime window cpp"
require_file "$WINDOW_MM" "browser runtime window mac mm"
require_file "$RUNTIME_CPP" "packaged runtime cpp"
require_file "$LAUNCHER" "launcher"
require_file "$BUILD_SH" "build script"
require_file "$PROTOTYPE" "prototype"
require_file "$CEF_SOCKS_DOC" "cef socks doc"
require_file "$APPKIT_DOC" "appkit fix doc"

fix_content="$(cat "$FIX_DOC")"
start_page_content="$(cat "$START_PAGE_RS")"
bridge_content="$(cat "$BRIDGE_CPP")"
window_content="$(cat "$WINDOW_CPP")"
mac_content="$(cat "$WINDOW_MM")"
runtime_content="$(cat "$RUNTIME_CPP")"
launcher_content="$(cat "$LAUNCHER")"
build_content="$(cat "$BUILD_SH")"
prototype_content="$(cat "$PROTOTYPE")"

require_pattern_in "$fix_content" "central Lethe home search box does not submit" "fix doc: search bug"
require_pattern_in "$fix_content" "blank/dark" "fix doc: blank tab"
require_pattern_in "$fix_content" "isHandlingSendEvent" "fix doc: appkit preserved"
require_pattern_in "$fix_content" "LtorCefApplication" "fix doc: appkit class"
require_pattern_in "$fix_content" "home_search_dom_ready" "fix doc: dom ready log"
require_pattern_in "$fix_content" "new_tab_created" "fix doc: new tab log"
require_pattern_in "$fix_content" "socks5://127.0.0.1:9050" "fix doc: preserve proxy"
require_pattern_in "$fix_content" "MAP * ~NOTFOUND , EXCLUDE localhost,EXCLUDE 127.0.0.1" "fix doc: preserve resolver"
require_pattern_in "$fix_content" "No upload" "fix doc: no upload"
require_pattern_in "$fix_content" "NOT RUN" "fix doc: no leak"

require_pattern_in "$start_page_content" 'lethe-search-form' "start page: form id"
require_pattern_in "$start_page_content" 'lethe-search-input' "start page: input id"
require_pattern_in "$start_page_content" 'type="submit"' "start page: submit button"
require_pattern_in "$start_page_content" 'Search the web or enter an address' "start page: placeholder"
require_pattern_in "$start_page_content" 'letheSubmitHomeSearch' "start page: submit function"
require_pattern_in "$start_page_content" 'event.preventDefault()' "start page: preventDefault"
require_pattern_in "$start_page_content" 'letheResolveNavigationTarget' "start page: resolver"
require_pattern_in "$start_page_content" 'duckduckgo.com' "start page: duckduckgo"
require_pattern_in "$start_page_content" 'home_search_dom_ready' "start page: dom ready log"
require_pattern_in "$start_page_content" 'home_search_form_found' "start page: form found"
require_pattern_in "$start_page_content" 'home_search_input_found' "start page: input found"
require_pattern_in "$start_page_content" 'home_search_button_found' "start page: button found"
require_pattern_in "$start_page_content" 'home_search_submit_listener_attached' "start page: submit listener"
require_pattern_in "$start_page_content" 'home_search_button_click_listener_attached' "start page: button click"
require_pattern_in "$start_page_content" 'home_search_enter_listener_attached' "start page: enter"
require_pattern_in "$start_page_content" 'home_search_input_enabled' "start page: input enabled"
require_pattern_in "$start_page_content" 'home_search_js_submit_started' "start page: js submit started"
require_pattern_in "$start_page_content" 'home_search_js_target_raw' "start page: raw"
require_pattern_in "$start_page_content" 'home_search_js_target_normalized' "start page: normalized"
require_pattern_in "$start_page_content" 'home_search_ipc_available' "start page: ipc available"
require_pattern_in "$start_page_content" 'home_search_ipc_send_attempted' "start page: ipc send"
require_pattern_in "$start_page_content" 'home_search_direct_fallback_used' "start page: fallback"
require_pattern_in "$start_page_content" 'window.location.href' "start page: fallback href"
require_pattern_in "$start_page_content" 'input.focus()' "start page: focus UX"

# Ensure not using data:text/html fallback
require_pattern_absent "$start_page_content" 'data:text/html' "start page: no data html fallback"
if printf '%s' "$start_page_content" | grep -q 'lethe://nav'; then
  echo "error: lethe://nav should not be primary path" >&2
  exit 1
fi

require_pattern_in "$bridge_content" 'home_search_v8_handler_called' "bridge: v8 handler"
require_pattern_in "$bridge_content" 'home_search_process_message_received' "bridge: process message"
require_pattern_in "$bridge_content" 'home_search_navigation_dispatched' "bridge: navigation dispatched"
require_pattern_in "$bridge_content" 'letheSubmitSearchTarget' "bridge: v8 binding"
require_pattern_in "$bridge_content" 'home_search_ipc_send_attempted' "bridge: ipc send"

require_pattern_in "$window_content" 'OnConsoleMessage' "window: console handler"
require_pattern_in "$window_content" 'GetDisplayHandler' "window: display handler"
# home_search console forwarding is via generic handler that checks prefix home_search_ / new_tab_
# Verified via start_page and bridge logs above; window handler covers all markers
require_pattern_in "$window_content" 'new_tab_created' "window: new tab created"
require_pattern_in "$window_content" 'new_tab_browser_id' "window: new tab id"
require_pattern_in "$window_content" 'new_tab_initial_url' "window: new tab initial url"
require_pattern_in "$window_content" 'new_tab_lethe_home_enforced' "window: home enforced"
require_pattern_in "$window_content" 'new_tab_lethe_home_loaded' "window: home loaded"
require_pattern_in "$window_content" 'new_tab_blank_prevented' "window: blank prevented"
require_pattern_in "$window_content" 'new_tab_chrome_page_replaced' "window: chrome replaced"
require_pattern_in "$window_content" 'chrome://new-tab-page' "window: chrome new tab handling"
require_pattern_in "$window_content" 'cef_before_close_browser_id' "window: before close id"
require_pattern_in "$window_content" 'cef_before_close_is_main_browser' "window: before close main"
require_pattern_in "$window_content" 'cef_secondary_browser_closed' "window: secondary closed"
require_pattern_in "$window_content" 'cef_main_browser_close_requested' "window: main close requested"
require_pattern_in "$window_content" 'cef_shutdown_started' "window: shutdown started"
require_pattern_in "$window_content" 'cef_shutdown_completed' "window: shutdown completed"

require_pattern_in "$mac_content" 'LtorCefApplication' "mac mm: LtorCefApplication preserved"
require_pattern_in "$mac_content" 'isHandlingSendEvent' "mac mm: isHandlingSendEvent preserved"
require_pattern_in "$mac_content" 'NSPrincipalClass' "mac mm: principal class log"

require_pattern_in "$runtime_content" 'socks5://' "runtime: socks preserved"
require_pattern_in "$runtime_content" 'EXCLUDE localhost,EXCLUDE 127.0.0.1' "runtime: resolver preserved"
require_pattern_absent "$runtime_content" 'socks5h://' "runtime: no socks5h"
require_pattern_absent "$runtime_content" 'proxy-bypass-list' "runtime: no bypass"
require_pattern_absent "$runtime_content" 'direct://' "runtime: no direct"

require_pattern_in "$build_content" 'NSPrincipalClass' "build: NSPrincipalClass preserved"
require_pattern_in "$build_content" 'LtorCefApplication' "build: LtorCefApplication"

require_pattern_in "$prototype_content" 'v0.1.1-path-a-home-search-and-new-tab-fix-check' "prototype: home search check"

echo "PASS: v0.1.1 Path A home search and new tab fix wiring present"
echo "NOTE: maintainer manual validation required before upload or GitHub Release."
