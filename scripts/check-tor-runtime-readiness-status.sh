#!/bin/sh
# CI-safe validator for Tor runtime readiness status docs and diagnostics.
# No Tor spawn, connect, network, DNS/leak tests, CEF proxy apply, or browsing unlock.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
DOC="$ROOT/docs/tor-runtime-readiness-status.md"
READINESS_STATUS_RS="$ROOT/crates/ltor-tor/src/readiness_status.rs"
TOR_RUNTIME_DOC="$ROOT/docs/tor-runtime.md"
LOCAL_ALPHA_DOC="$ROOT/docs/local-alpha-runtime-validation.md"
CEF_ENFORCEMENT_DOC="$ROOT/docs/cef-enforcement-plan.md"
SESSION_RS="$ROOT/crates/ltor-session/src/lib.rs"
README="$ROOT/README.md"
PROTOTYPE="$ROOT/scripts/ltor-prototype.sh"

usage() {
  cat <<EOF
Usage: $0 [--help]

Validates Tor runtime readiness status documentation and scaffold boundaries.
CI-safe: no Tor spawn, connect, network, DNS/leak tests, CEF proxy apply, or browsing unlock.

See $DOC
EOF
}

if [ "${1:-}" = "--help" ] || [ "${1:-}" = "-h" ]; then
  usage
  exit 0
fi

require_file() {
  path="$1"
  label="$2"
  if [ ! -f "$path" ]; then
    echo "error: missing $label: $path" >&2
    exit 1
  fi
}

require_pattern_in() {
  content="$1"
  pattern="$2"
  label="$3"
  if ! printf '%s' "$content" | grep -F -e "$pattern" >/dev/null; then
    echo "error: missing required content ($label): $pattern" >&2
    exit 1
  fi
}

require_file "$DOC" "readiness status doc"
require_file "$READINESS_STATUS_RS" "readiness status rust module"
require_file "$TOR_RUNTIME_DOC" "tor-runtime doc"
require_file "$SESSION_RS" "ltor-session"
require_file "$PROTOTYPE" "ltor-prototype script"

doc_content="$(cat "$DOC")"
status_rs_content="$(cat "$READINESS_STATUS_RS")"
tor_runtime_content="$(cat "$TOR_RUNTIME_DOC")"
local_alpha_content="$(cat "$LOCAL_ALPHA_DOC")"
cef_enforcement_content="$(cat "$CEF_ENFORCEMENT_DOC")"
session_content="$(cat "$SESSION_RS")"
readme_content="$(cat "$README")"
prototype_content="$(cat "$PROTOTYPE")"

echo "==> L.T.O.R Tor runtime readiness status check"
echo "Repository: $ROOT"
echo

for field in \
  "tor_readiness_status_command_enabled" \
  "tor_readiness_status_command_diagnostics_only" \
  "tor_readiness_status_current_state" \
  "tor_readiness_gate_enabled" \
  "cef_proxy_apply_blocked_until_tor_ready" \
  "external_browsing_blocked_until_tor_ready" \
  "tor_opt_in_launch_disabled_by_default" \
  "tor_opt_in_launch_command_disabled_by_default" \
  "tor_manual_validation_plan_available" \
  "tor_spawn_attempted" \
  "tor_connect_attempted" \
  "tor_control_port_used" \
  "network_validation_performed" \
  "dns_leak_test_performed" \
  "direct_clearnet_fallback_allowed" \
  "proxy_bypass_allowed" \
  "manual_validation_required"
do
  require_pattern_in "$status_rs_content" "$field" "rust diagnostic $field"
  require_pattern_in "$doc_content" "$field" "doc diagnostic $field"
done

for state in \
  "not_ready" \
  "blocked_until_ready" \
  "diagnostics_only" \
  "manual_validation_required"
do
  require_pattern_in "$status_rs_content" "$state" "rust state $state"
  require_pattern_in "$doc_content" "$state" "doc state $state"
done

for safe_phrase in \
  "experimental prototype" \
  "private alpha" \
  "Manual validation required" \
  "does not guarantee anonymity" \
  "not production ready" \
  "not intended for high-risk browsing"
do
  require_pattern_in "$doc_content" "$safe_phrase" "doc safe wording $safe_phrase"
done

for forbidden in \
  "does not spawn Tor" \
  "does not connect to Tor" \
  "does not use Tor control port" \
  "does not apply CEF proxy settings" \
  "does not unlock external browsing"
do
  require_pattern_in "$doc_content" "$forbidden" "doc boundary $forbidden"
done

require_pattern_in "$status_rs_content" "plan_tor_runtime_readiness_status" "rust plan function"
require_pattern_in "$status_rs_content" "TorRuntimeReadinessStatusDiagnostics" "rust diagnostics struct"
require_pattern_in "$session_content" "tor_runtime_readiness_status_diagnostics" "session diagnostics"
require_pattern_in "$tor_runtime_content" "tor-runtime-readiness-status.md" "tor-runtime cross-link"
require_pattern_in "$local_alpha_content" "tor-runtime-readiness-status.md" "local alpha cross-link"
require_pattern_in "$prototype_content" "tor-runtime-readiness-status-check" "prototype command"
require_pattern_in "$cef_enforcement_content" "feature/tor-runtime-readiness-status-command" "cef enforcement branch ref"

echo "OK: Tor runtime readiness status validated."
echo "  document: present"
echo "  rust diagnostics: present"
echo "  session integration: present"
echo "  prototype check command: present"
echo
echo "Note: this check is CI-safe — no Tor spawn, connect, network, or CEF proxy apply."
