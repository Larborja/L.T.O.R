#!/bin/sh
# CI-safe validator for Lethe Browser v0.1.1 Path A readiness state machine fix.
# No app launch, Tor launch, CEF launch, network, upload, or release creation.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
FIX_DOC="$ROOT/docs/v0.1.1-path-a-readiness-state-machine-fix.md"
LAUNCHER="$ROOT/scripts/templates/macos/lethe-browser-path-a-launcher.sh"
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

echo "==> Lethe Browser v0.1.1 Path A readiness state machine fix check"
echo "Repository: $ROOT"
echo

require_file "$FIX_DOC" "readiness state machine fix doc"
require_file "$LAUNCHER" "launcher template"
require_file "$CEF_PROXY_CPP" "cef proxy runtime"
require_file "$START_PAGE_RS" "cef start page generator"
require_file "$PROTOTYPE" "prototype script"

fix_content="$(cat "$FIX_DOC")"
launcher_content="$(cat "$LAUNCHER")"
cef_proxy_content="$(cat "$CEF_PROXY_CPP")"
start_page_content="$(cat "$START_PAGE_RS")"
prototype_content="$(cat "$PROTOTYPE")"

require_pattern_in "$fix_content" "Root cause" "fix doc: root cause"
require_pattern_in "$fix_content" "Stale ephemeral" "fix doc: stale state"
require_pattern_in "$fix_content" "port 9050" "fix doc: port reuse"
require_pattern_in "$fix_content" "cef_proxy_status: not_ready" "fix doc: not_ready hang"
require_pattern_in "$fix_content" "no direct clearnet fallback" "fix doc: no clearnet"
require_pattern_in "$fix_content" "no proxy bypass" "fix doc: no bypass"
require_pattern_in "$fix_content" "Tor control port" "fix doc: control port unused"
require_pattern_in "$fix_content" "NOT RUN" "fix doc: leak tests not run"
require_pattern_in "$fix_content" "not uploaded" "fix doc: no upload"
require_pattern_in "$fix_content" "search stays disabled" "fix doc: search disabled while locked"

require_pattern_in "$launcher_content" 'ltor_prepare_fresh_ephemeral_run_state' "launcher: ephemeral reset"
require_pattern_in "$launcher_content" 'run_session_id' "launcher: run session id"
require_pattern_in "$launcher_content" 'ltor_port_9050_in_use' "launcher: port conflict check"
require_pattern_in "$launcher_content" 'LTOR_PACKAGED_BOOTSTRAP_TIMEOUT_SECONDS' "launcher: bootstrap timeout"
require_pattern_in "$launcher_content" 'LTOR_PACKAGED_CEF_PROXY_TIMEOUT_SECONDS' "launcher: cef proxy timeout"
require_pattern_in "$launcher_content" 'tor_bootstrap_timeout' "launcher: bootstrap timeout state"
require_pattern_in "$launcher_content" 'cef_proxy_apply_timeout' "launcher: proxy timeout state"

require_pattern_in "$cef_proxy_content" 'cef_proxy_apply_attempted' "cef: apply attempted log"
require_pattern_in "$cef_proxy_content" 'cef_proxy_flag_written' "cef: flag written log"
require_pattern_in "$cef_proxy_content" 'cef_proxy_apply_timeout' "cef: proxy apply timeout"
require_pattern_in "$cef_proxy_content" 'cef_proxy_status_applied' "cef: status applied log"
require_pattern_in "$cef_proxy_content" 'cef_proxy_status_failed' "cef: status failed log"
require_pattern_in "$cef_proxy_content" 'proxy_status_is_pending_like' "cef: pending-like status handling"

require_pattern_in "$start_page_content" 'letheSubmitSearchTarget' "start page: search IPC preserved"
require_pattern_in "$start_page_content" 'failed (timed out)' "start page: proxy timeout label"
require_pattern_in "$start_page_content" 'search_disabled' "start page: search disabled while locked"

if printf '%s' "$start_page_content" | grep -qi 'CyberHealthScore'; then
  echo "error: CyberHealthScore must not appear in start page UI" >&2
  exit 1
fi
if printf '%s' "$start_page_content" | grep -qi 'LetheSec'; then
  echo "error: LetheSec must not appear in start page UI" >&2
  exit 1
fi
if printf '%s' "$start_page_content" | grep -q '—'; then
  echo "error: em dash must not appear in visible home page text" >&2
  exit 1
fi

require_pattern_in "$prototype_content" 'v0.1.1-path-a-readiness-state-machine-fix-check' "prototype: readiness fix check"

echo "PASS: v0.1.1 Path A readiness state machine fix wiring present"
echo "NOTE: maintainer manual validation required before upload or GitHub Release."
