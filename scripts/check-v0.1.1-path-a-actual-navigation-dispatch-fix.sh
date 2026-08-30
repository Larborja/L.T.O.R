#!/bin/sh
# CI-safe validator for Lethe Browser v0.1.1 Path A actual navigation dispatch fix.
# No app launch, Tor launch, CEF launch, network, upload, or release creation.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
FIX_DOC="$ROOT/docs/v0.1.1-path-a-actual-navigation-dispatch-fix.md"
RUNTIME_CPP="$ROOT/apps/desktop/cef/src/cef_packaged_path_a_runtime.cpp"
BRIDGE_CPP="$ROOT/apps/desktop/cef/src/cef_packaged_path_a_home_search_bridge.cpp"
WINDOW_CPP="$ROOT/apps/desktop/cef/src/cef_browser_runtime_window.cpp"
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
  if printf '%s' "$content" | grep -qiF -e "$pattern"; then echo "error: must not contain $label: $pattern" >&2; exit 1; fi
}

echo "==> Lethe Browser v0.1.1 Path A actual navigation dispatch fix check"
echo "Repository: $ROOT"
echo

require_file "$FIX_DOC" "actual navigation dispatch fix doc"
require_file "$RUNTIME_CPP" "packaged path a runtime"
require_file "$BRIDGE_CPP" "home search bridge"
require_file "$WINDOW_CPP" "browser runtime window"
require_file "$START_PAGE_RS" "cef start page generator"
require_file "$PROTOTYPE" "prototype script"

fix_content="$(cat "$FIX_DOC")"
runtime_content="$(cat "$RUNTIME_CPP")"
bridge_content="$(cat "$BRIDGE_CPP")"
window_content="$(cat "$WINDOW_CPP")"
start_page_content="$(cat "$START_PAGE_RS")"
prototype_content="$(cat "$PROTOTYPE")"

require_pattern_in "$fix_content" "Root cause" "fix doc: root cause"
require_pattern_in "$fix_content" "socks5://" "fix doc: socks5 proxy"
require_pattern_in "$fix_content" "socks5h" "fix doc: socks5h history noted"
require_pattern_in "$fix_content" "dispatch_private_alpha_navigation" "fix doc: central dispatch"
require_pattern_in "$fix_content" "home_search_submit_received" "fix doc: home search logging"
require_pattern_in "$fix_content" "top_bar_navigation_seen" "fix doc: top bar logging"
require_pattern_in "$fix_content" "native omnibox" "fix doc: omnibox limitation"
require_pattern_in "$fix_content" "no direct clearnet fallback" "fix doc: no clearnet"
require_pattern_in "$fix_content" "no proxy bypass" "fix doc: no bypass"
require_pattern_in "$fix_content" "Tor control port" "fix doc: control port unused"
require_pattern_in "$fix_content" "NOT RUN" "fix doc: leak tests not run"
require_pattern_in "$fix_content" "not uploaded" "fix doc: no upload"

require_pattern_in "$runtime_content" 'dispatch_private_alpha_navigation' "runtime: central dispatch"
require_pattern_in "$runtime_content" 'evaluate_private_alpha_external_navigation' "runtime: before browse eval"
require_pattern_in "$runtime_content" 'socks5://' "runtime: socks5 proxy"
require_pattern_absent "$runtime_content" 'socks5h://' "runtime: no socks5h scheme"
require_pattern_in "$runtime_content" 'home_search_navigation_dispatched' "runtime: dispatch log"
require_pattern_in "$runtime_content" 'navigation_loadurl_dispatched' "runtime: loadurl log"
require_pattern_in "$runtime_content" 'navigation_blocked_reason' "runtime: blocked reason log"

require_pattern_in "$bridge_content" 'dispatch_private_alpha_navigation' "bridge: uses central dispatch"
require_pattern_in "$bridge_content" 'home_search_v8_binding_registered' "bridge: binding registered log"

require_pattern_in "$window_content" 'evaluate_private_alpha_external_navigation' "window: before browse eval"
require_pattern_in "$window_content" 'top_bar' "window: top bar source tag"

require_pattern_in "$start_page_content" 'letheSubmitSearchTarget' "start page: search IPC"
require_pattern_in "$start_page_content" 'letheDispatchSearchTarget' "start page: dispatch helper"
require_pattern_in "$start_page_content" 'duckduckgo.com' "start page: duckduckgo provider"

if printf '%s' "$start_page_content" | grep -qi 'CyberHealthScore'; then
  echo "error: CyberHealthScore must not appear in start page UI" >&2
  exit 1
fi
if printf '%s' "$start_page_content" | grep -qi 'LetheSec'; then
  echo "error: LetheSec must not appear in start page UI" >&2
  exit 1
fi

require_pattern_in "$prototype_content" 'v0.1.1-path-a-actual-navigation-dispatch-fix-check' "prototype: dispatch fix check"

echo "PASS: v0.1.1 Path A actual navigation dispatch fix wiring present"
echo "NOTE: maintainer manual validation required before upload or GitHub Release."
