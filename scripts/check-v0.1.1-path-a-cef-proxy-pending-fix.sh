#!/bin/sh
# CI-safe validator for Lethe Browser v0.1.1 Path A CEF proxy pending fix.
# No app launch, Tor launch, CEF launch, network, upload, or release creation.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
FIX_DOC="$ROOT/docs/v0.1.1-path-a-cef-proxy-pending-fix.md"
UNLOCK_DOC="$ROOT/docs/v0.1.1-path-a-tor-routed-browsing-unlock.md"
ARTIFACT_RECORD="$ROOT/docs/v0.1.1-path-a-local-artifact-record.md"
LAUNCHER="$ROOT/scripts/templates/macos/lethe-browser-path-a-launcher.sh"
CEF_PROXY_CPP="$ROOT/apps/desktop/cef/src/cef_packaged_path_a_runtime.cpp"
CEF_WINDOW_CPP="$ROOT/apps/desktop/cef/src/cef_browser_runtime_window.cpp"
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

echo "==> Lethe Browser v0.1.1 Path A CEF proxy pending fix check"
echo "Repository: $ROOT"
echo

require_file "$FIX_DOC" "cef proxy pending fix doc"
require_file "$UNLOCK_DOC" "tor routed browsing unlock doc"
require_file "$ARTIFACT_RECORD" "artifact record"
require_file "$LAUNCHER" "launcher template"
require_file "$CEF_PROXY_CPP" "cef proxy runtime"
require_file "$CEF_WINDOW_CPP" "cef browser window"
require_file "$START_PAGE_RS" "cef start page generator"
require_file "$PROTOTYPE" "prototype script"

fix_content="$(cat "$FIX_DOC")"
launcher_content="$(cat "$LAUNCHER")"
cef_proxy_content="$(cat "$CEF_PROXY_CPP")"
cef_window_content="$(cat "$CEF_WINDOW_CPP")"
start_page_content="$(cat "$START_PAGE_RS")"
prototype_content="$(cat "$PROTOTYPE")"

require_pattern_in "$fix_content" "OnBeforeBrowse" "fix doc: navigation hook deadlock"
require_pattern_in "$fix_content" "pending" "fix doc: pending diagnosis"
require_pattern_in "$fix_content" "NOT RUN" "fix doc: leak tests not run"
require_pattern_in "$fix_content" "no clearnet fallback" "fix doc: no clearnet"

require_pattern_in "$launcher_content" 'cef_proxy_applied.flag' "launcher: cef proxy flag"
require_pattern_in "$launcher_content" 'ltor_cef_proxy_applied_flag_present' "launcher: flag check"
require_pattern_in "$launcher_content" '"applying"' "launcher: applying state"

require_pattern_in "$cef_proxy_content" 'poll_packaged_path_a_proxy_unlock_cycle' "cef: unlock poll"
require_pattern_in "$cef_proxy_content" 'write_packaged_path_a_cef_proxy_applied_flag' "cef: proxy flag write"
require_pattern_in "$cef_proxy_content" 'kPackagedPathAProxyPendingTimeoutSeconds' "cef: pending timeout"

require_pattern_in "$cef_window_content" 'PackagedPathAProxyUnlockPollTask' "cef window: poll task"
require_pattern_in "$cef_window_content" 'schedule_packaged_path_a_proxy_unlock_poll' "cef window: schedule poll"

require_pattern_in "$start_page_content" 'render_packaged_path_a_home_page_html' "start page: home page renderer"
require_pattern_in "$start_page_content" 'lethe-search-form' "start page: search form"
require_pattern_in "$start_page_content" 'Lethe Browser' "start page: brand name"
require_pattern_in "$start_page_content" 'duckduckgo.com' "start page: search routing"

if printf '%s' "$start_page_content" | grep -qi 'CyberHealthScore'; then
  echo "error: CyberHealthScore must not appear in start page UI" >&2
  exit 1
fi
if printf '%s' "$start_page_content" | grep -qi 'LetheSec'; then
  echo "error: LetheSec must not appear in start page UI" >&2
  exit 1
fi

require_pattern_in "$prototype_content" 'v0.1.1-path-a-cef-proxy-pending-fix-check' "prototype: pending fix check"

echo "PASS: v0.1.1 Path A CEF proxy pending fix wiring present"
