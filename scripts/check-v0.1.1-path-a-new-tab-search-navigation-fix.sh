#!/bin/sh
# CI-safe validator for Lethe Browser v0.1.1 Path A new tab and search navigation fix.
# No app launch, Tor launch, CEF launch, network, upload, or release creation.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
FIX_DOC="$ROOT/docs/v0.1.1-path-a-new-tab-search-navigation-fix.md"
ARTIFACT_RECORD="$ROOT/docs/v0.1.1-path-a-local-artifact-record.md"
CEF_WINDOW_CPP="$ROOT/apps/desktop/cef/src/cef_browser_runtime_window.cpp"
CEF_PROXY_CPP="$ROOT/apps/desktop/cef/src/cef_packaged_path_a_runtime.cpp"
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
require_pattern_absent() {
  content="$1"; pattern="$2"; label="$3"
  if printf '%s' "$content" | grep -qiF -e "$pattern"; then echo "error: forbidden $label: $pattern" >&2; exit 1; fi
}

echo "==> Lethe Browser v0.1.1 Path A new tab and search navigation fix check"
echo "Repository: $ROOT"
echo

require_file "$FIX_DOC" "new tab search navigation fix doc"
require_file "$ARTIFACT_RECORD" "artifact record"
require_file "$CEF_WINDOW_CPP" "cef browser window"
require_file "$CEF_PROXY_CPP" "cef proxy runtime"
require_file "$START_PAGE_RS" "cef start page generator"
require_file "$PROTOTYPE" "prototype script"

fix_content="$(cat "$FIX_DOC")"
cef_window_content="$(cat "$CEF_WINDOW_CPP")"
cef_proxy_content="$(cat "$CEF_PROXY_CPP")"
start_page_content="$(cat "$START_PAGE_RS")"
prototype_content="$(cat "$PROTOTYPE")"
artifact_content="$(cat "$ARTIFACT_RECORD")"

require_pattern_in "$fix_content" "data:text/html" "fix doc: data URL diagnosis"
require_pattern_in "$fix_content" "new tab" "fix doc: new tab fix"
require_pattern_in "$fix_content" "DuckDuckGo" "fix doc: search provider"
require_pattern_in "$fix_content" "no clearnet fallback" "fix doc: no clearnet"
require_pattern_in "$fix_content" "no proxy bypass" "fix doc: no proxy bypass"
require_pattern_in "$fix_content" "control port unused" "fix doc: control port unused"
require_pattern_in "$fix_content" "NOT RUN" "fix doc: leak tests not run"
require_pattern_in "$fix_content" "No upload" "fix doc: no upload"
require_pattern_in "$fix_content" "Manual validation required" "fix doc: manual validation"
require_pattern_in "$fix_content" "no raw data URL" "fix doc: no raw data URL policy"

require_pattern_in "$cef_window_content" 'load_packaged_path_a_home_page' "cef window: new tab home load"
require_pattern_in "$cef_window_content" 'new_tab_popup_allowed' "cef window: new tab popup allowed"
require_pattern_in "$cef_window_content" 'packaged_path_a_load_local_status_page' "cef window: local status page"
require_pattern_absent "$cef_window_content" 'data:text/html' "cef window: data URL removed"

require_pattern_in "$cef_proxy_content" 'packaged_path_a_normalize_user_navigation_target' "cef: navigation normalize"
require_pattern_in "$cef_proxy_content" 'duckduckgo.com' "cef: duckduckgo search fallback"

require_pattern_in "$start_page_content" 'letheResolveNavigationTarget' "start page: resolve helper"
require_pattern_in "$start_page_content" 'event.preventDefault' "start page: prevent default submit"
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
require_pattern_in "$prototype_content" 'v0.1.1-path-a-new-tab-search-navigation-fix-check' "prototype: new tab search check"

echo "PASS: v0.1.1 Path A new tab and search navigation fix wiring present"
