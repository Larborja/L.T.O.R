#!/bin/sh
# CI-safe validator for Lethe Browser v0.1.1 Path A search refresh/submit fix.
# No app launch, Tor launch, CEF launch, network, upload, or release creation.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
FIX_DOC="$ROOT/docs/v0.1.1-path-a-search-refresh-submit-fix.md"
ARTIFACT_RECORD="$ROOT/docs/v0.1.1-path-a-local-artifact-record.md"
LAUNCHER="$ROOT/scripts/templates/macos/lethe-browser-path-a-launcher.sh"
CEF_WINDOW_CPP="$ROOT/apps/desktop/cef/src/cef_browser_runtime_window.cpp"
CEF_PROXY_CPP="$ROOT/apps/desktop/cef/src/cef_packaged_path_a_runtime.cpp"
BRIDGE_CPP="$ROOT/apps/desktop/cef/src/cef_packaged_path_a_home_search_bridge.cpp"
START_PAGE_RS="$ROOT/crates/ltor-native-bridge/src/cef_start_page.rs"
PROTOTYPE="$ROOT/scripts/ltor-prototype.sh"

require_file() {
  path="$1"; label="$2"
  if [ ! -f "$path" ]; then echo "error: missing $label: $path" >&2; exit 1; fi
}
require_pattern_in() {
  content="$1"; pattern="$2"; label="$3"
  if ! printf '%s' "$content" | grep -qiF -e "$pattern"; then echo "error: missing $label: $pattern" >&2; exit 1; fi
}

echo "==> Lethe Browser v0.1.1 Path A search refresh/submit fix check"
echo "Repository: $ROOT"
echo

require_file "$FIX_DOC" "search refresh submit fix doc"
require_file "$ARTIFACT_RECORD" "artifact record"
require_file "$LAUNCHER" "path a launcher"
require_file "$CEF_WINDOW_CPP" "cef browser window"
require_file "$CEF_PROXY_CPP" "cef proxy runtime"
require_file "$BRIDGE_CPP" "home search bridge"
require_file "$START_PAGE_RS" "cef start page generator"
require_file "$PROTOTYPE" "prototype script"

fix_content="$(cat "$FIX_DOC")"
launcher_content="$(cat "$LAUNCHER")"
cef_window_content="$(cat "$CEF_WINDOW_CPP")"
cef_proxy_content="$(cat "$CEF_PROXY_CPP")"
bridge_content="$(cat "$BRIDGE_CPP")"
start_page_content="$(cat "$START_PAGE_RS")"
prototype_content="$(cat "$PROTOTYPE")"
artifact_content="$(cat "$ARTIFACT_RECORD")"

require_pattern_in "$fix_content" "CEF was already running" "fix doc: cef running clarification"
require_pattern_in "$fix_content" "Input clearing" "fix doc: input clearing root cause"
require_pattern_in "$fix_content" "No navigation" "fix doc: no navigation root cause"
require_pattern_in "$fix_content" "start_page_unlocked.flag" "fix doc: stop regen after unlock"
require_pattern_in "$fix_content" "lethe-nav=" "fix doc: query handoff"
require_pattern_in "$fix_content" "sessionStorage" "fix doc: typed input preserved"
require_pattern_in "$fix_content" "DuckDuckGo" "fix doc: search provider"
require_pattern_in "$fix_content" "no raw data URL" "fix doc: no raw data URL"
require_pattern_in "$fix_content" "no clearnet fallback" "fix doc: no clearnet"
require_pattern_in "$fix_content" "no proxy bypass" "fix doc: no proxy bypass"
require_pattern_in "$fix_content" "control port unused" "fix doc: control port unused"
require_pattern_in "$fix_content" "NOT RUN" "fix doc: leak tests not run"
require_pattern_in "$fix_content" "No upload" "fix doc: no upload"
require_pattern_in "$fix_content" "Manual validation required" "fix doc: manual validation"

require_pattern_in "$launcher_content" 'start_page_unlocked.flag' "launcher: unlock flag"
require_pattern_in "$launcher_content" 'ltor_regenerate_ephemeral_start_page_if_needed' "launcher: conditional regen"
require_pattern_in "$launcher_content" 'start_page_finalized_after_unlock' "launcher: finalize log"

require_pattern_in "$cef_window_content" 'handle_start_page_file_nav_query' "cef window: query intercept"
require_pattern_in "$cef_proxy_content" 'extract_start_page_nav_query_target' "cef proxy: query extract"
require_pattern_in "$cef_proxy_content" 'start_page_query_handoff' "cef proxy: query handoff log"
require_pattern_in "$cef_proxy_content" 'home_search_navigation_allowed' "runtime: allowed log"
require_pattern_in "$bridge_content" 'dispatch_private_alpha_navigation' "bridge: central dispatch"

require_pattern_in "$start_page_content" 'letheBrowsingEnabled' "start page: browsing enabled flag"
require_pattern_in "$start_page_content" 'letheDispatchSearchTarget' "start page: dispatch helper"
require_pattern_in "$start_page_content" 'sessionStorage' "start page: input preservation"
require_pattern_in "$start_page_content" 'letheDisableAutoRefreshWhenEnabled' "start page: disable stale refresh"
require_pattern_in "$start_page_content" 'letheSubmitHomeSearch' "start page: submit handler"
require_pattern_in "$start_page_content" 'duckduckgo.com' "start page: duckduckgo provider"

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
require_pattern_in "$prototype_content" 'v0.1.1-path-a-search-refresh-submit-fix-check' "prototype: refresh submit check"

echo "PASS: v0.1.1 Path A search refresh/submit fix wiring present"
