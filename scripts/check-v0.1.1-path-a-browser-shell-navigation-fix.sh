#!/bin/sh
# CI-safe validator for Lethe Browser v0.1.1 Path A browser shell navigation fix.
# No app launch, Tor launch, CEF launch, network, upload, or release creation.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
FIX_DOC="$ROOT/docs/v0.1.1-path-a-browser-shell-navigation-fix.md"
ARTIFACT_RECORD="$ROOT/docs/v0.1.1-path-a-local-artifact-record.md"
BRIDGE_CPP="$ROOT/apps/desktop/cef/src/cef_packaged_path_a_home_search_bridge.cpp"
RUNTIME_CPP="$ROOT/apps/desktop/cef/src/cef_packaged_path_a_runtime.cpp"
BRIDGE_HPP="$ROOT/apps/desktop/cef/include/ltor_cef/cef_packaged_path_a_home_search_bridge.hpp"
CEF_WINDOW_CPP="$ROOT/apps/desktop/cef/src/cef_browser_runtime_window.cpp"
CEF_SHARED_CPP="$ROOT/apps/desktop/cef/src/cef_shared_command_line_app.cpp"
START_PAGE_RS="$ROOT/crates/ltor-native-bridge/src/cef_start_page.rs"
CMAKE="$ROOT/apps/desktop/cef/CMakeLists.txt"
PROTOTYPE="$ROOT/scripts/ltor-prototype.sh"

require_file() {
  path="$1"; label="$2"
  if [ ! -f "$path" ]; then echo "error: missing $label: $path" >&2; exit 1; fi
}
require_pattern_in() {
  content="$1"; pattern="$2"; label="$3"
  if ! printf '%s' "$content" | grep -qiF -e "$pattern"; then echo "error: missing $label: $pattern" >&2; exit 1; fi
}

echo "==> Lethe Browser v0.1.1 Path A browser shell navigation fix check"
echo "Repository: $ROOT"
echo

require_file "$FIX_DOC" "browser shell navigation fix doc"
require_file "$ARTIFACT_RECORD" "artifact record"
require_file "$RUNTIME_CPP" "packaged path a runtime"
require_file "$BRIDGE_HPP" "home search bridge hpp"
require_file "$CEF_WINDOW_CPP" "cef browser window"
require_file "$CEF_SHARED_CPP" "cef shared app"
require_file "$START_PAGE_RS" "cef start page generator"
require_file "$CMAKE" "cef cmake"
require_file "$PROTOTYPE" "prototype script"

fix_content="$(cat "$FIX_DOC")"
bridge_content="$(cat "$BRIDGE_CPP")"
runtime_content="$(cat "$RUNTIME_CPP")"
window_content="$(cat "$CEF_WINDOW_CPP")"
shared_content="$(cat "$CEF_SHARED_CPP")"
start_page_content="$(cat "$START_PAGE_RS")"
cmake_content="$(cat "$CMAKE")"
prototype_content="$(cat "$PROTOTYPE")"
artifact_content="$(cat "$ARTIFACT_RECORD")"

require_pattern_in "$fix_content" "CEF was already running" "fix doc: cef running clarification"
require_pattern_in "$fix_content" "Root cause" "fix doc: root cause"
require_pattern_in "$fix_content" "process-message IPC" "fix doc: chosen handoff"
require_pattern_in "$fix_content" "home_search_submit_received" "fix doc: submit log marker"
require_pattern_in "$fix_content" "sessionStorage" "fix doc: typed input preserved"
require_pattern_in "$fix_content" "DuckDuckGo" "fix doc: search provider"
require_pattern_in "$fix_content" "no raw data URL" "fix doc: no raw data URL"
require_pattern_in "$fix_content" "no clearnet fallback" "fix doc: no clearnet"
require_pattern_in "$fix_content" "no proxy bypass" "fix doc: no proxy bypass"
require_pattern_in "$fix_content" "control port unused" "fix doc: control port unused"
require_pattern_in "$fix_content" "NOT RUN" "fix doc: leak tests not run"
require_pattern_in "$fix_content" "No upload" "fix doc: no upload"
require_pattern_in "$fix_content" "Manual validation required" "fix doc: manual validation"

require_pattern_in "$bridge_content" 'letheSubmitSearchTarget' "bridge: v8 binding"
require_pattern_in "$runtime_content" 'home_search_submit_received' "runtime: submit received log"
require_pattern_in "$bridge_content" 'dispatch_private_alpha_navigation' "bridge: central dispatch"
require_pattern_in "$runtime_content" 'home_search_navigation_dispatched' "runtime: dispatch log"

bridge_hpp_content="$(cat "$BRIDGE_HPP")"
require_pattern_in "$bridge_hpp_content" 'ltor_home_search_submit' "bridge hpp: process message name"

require_pattern_in "$window_content" 'OnProcessMessageReceived' "cef window: process message handler"
require_pattern_in "$window_content" 'handle_packaged_path_a_home_search_process_message' "cef window: bridge handler"

require_pattern_in "$shared_content" 'GetRenderProcessHandler' "cef shared app: render handler"
require_pattern_in "$shared_content" 'create_packaged_path_a_home_search_render_handler' "cef shared app: bridge render handler"

require_pattern_in "$start_page_content" 'letheDispatchSearchTarget' "start page: dispatch helper"
require_pattern_in "$start_page_content" 'letheSubmitSearchTarget' "start page: bridge function name"
require_pattern_in "$start_page_content" 'letheSubmitHomeSearch' "start page: submit handler"
require_pattern_in "$start_page_content" 'sessionStorage' "start page: input preservation"
require_pattern_in "$start_page_content" 'duckduckgo.com' "start page: duckduckgo provider"

require_pattern_in "$cmake_content" 'cef_packaged_path_a_home_search_bridge.cpp' "cmake: bridge source"

if printf '%s' "$start_page_content" | grep -q '—'; then
  echo "error: em dash must not appear in visible start page text" >&2
  exit 1
fi
if printf '%s' "$start_page_content" | grep -qi 'CyberHealthScore'; then
  echo "error: CyberHealthScore must not appear in start page UI" >&2
  exit 1
fi
if printf '%s' "$start_page_content" | grep -qi 'LetheSec'; then
  echo "error: LetheSec must not appear in start page UI" >&2
  exit 1
fi

require_pattern_in "$artifact_content" "Manual validation required" "artifact record: manual validation"
require_pattern_in "$prototype_content" 'v0.1.1-path-a-browser-shell-navigation-fix-check' "prototype: browser shell check"

echo "PASS: v0.1.1 Path A browser shell navigation fix wiring present"
