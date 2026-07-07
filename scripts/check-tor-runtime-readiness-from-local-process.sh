#!/bin/sh
# CI-safe validator for Tor readiness-from-local-process docs and diagnostics.
# No Tor execution, spawn, connect, live process observation, network, DNS/leak tests,
# CEF proxy apply, or browsing unlock.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
DOC="$ROOT/docs/tor-runtime-readiness-from-local-process.md"
READINESS_RS="$ROOT/crates/ltor-tor/src/readiness_from_local_process.rs"
SESSION_RS="$ROOT/crates/ltor-session/src/lib.rs"
CEF_ENFORCEMENT_DOC="$ROOT/docs/cef-enforcement-plan.md"
PROTOTYPE="$ROOT/scripts/ltor-prototype.sh"

usage() {
  cat <<EOF
Usage: $0 [--help]

Validates Tor readiness-from-local-process documentation and scaffold boundaries.
CI-safe: no Tor execution, spawn, connect, live process observation, network,
CEF proxy apply, or browsing unlock.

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

require_file "$DOC" "readiness-from-local-process doc"
require_file "$READINESS_RS" "readiness-from-local-process rust module"
require_file "$SESSION_RS" "ltor-session"
require_file "$PROTOTYPE" "ltor-prototype script"

doc_content="$(cat "$DOC")"
readiness_rs_content="$(cat "$READINESS_RS")"
session_content="$(cat "$SESSION_RS")"
prototype_content="$(cat "$PROTOTYPE")"
cef_enforcement_content="$(cat "$CEF_ENFORCEMENT_DOC")"

echo "==> L.T.O.R Tor runtime readiness-from-local-process check"
echo "Repository: $ROOT"
echo

for field in \
  "tor_readiness_from_local_process_enabled" \
  "tor_readiness_from_local_process_enabled_by_default" \
  "tor_readiness_from_local_process_diagnostics_only" \
  "tor_readiness_from_local_process_state" \
  "tor_readiness_from_local_process_decision" \
  "tor_readiness_from_local_process_requires_explicit_opt_in" \
  "tor_readiness_from_local_process_requires_process_supervision" \
  "tor_readiness_from_local_process_requires_binary_detection" \
  "tor_readiness_from_local_process_requires_launch_command" \
  "tor_live_process_observed" \
  "tor_process_output_parsed" \
  "tor_bootstrap_progress_parsed" \
  "tor_control_port_queried" \
  "tor_socks_port_probed" \
  "tor_readiness_label" \
  "tor_readiness_derived_from_live_process" \
  "network_validation_performed" \
  "dns_leak_test_performed" \
  "cef_proxy_apply_unlocked_by_readiness" \
  "external_browsing_unlocked_by_readiness" \
  "manual_validation_required"
do
  require_pattern_in "$readiness_rs_content" "$field" "rust diagnostic $field"
  require_pattern_in "$doc_content" "$field" "doc diagnostic $field"
done

for state in \
  "not_ready" \
  "supervision_required" \
  "live_process_required" \
  "manual_validation_required" \
  "ready_label_only"
do
  require_pattern_in "$readiness_rs_content" "$state" "rust state $state"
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
  "does not launch Tor" \
  "does not execute Tor" \
  "does not observe a live Tor process" \
  "does not connect to Tor" \
  "does not apply live CEF proxy settings" \
  "does not unlock external browsing"
do
  require_pattern_in "$doc_content" "$forbidden" "doc boundary $forbidden"
done

require_pattern_in "$readiness_rs_content" "plan_tor_runtime_readiness_from_local_process" "rust plan function"
require_pattern_in "$readiness_rs_content" "TorRuntimeReadinessFromLocalProcessScaffold" "rust scaffold class"
require_pattern_in "$readiness_rs_content" 'assert!(!readiness.tor_readiness_from_local_process_enabled_by_default)' "rust disabled default"
require_pattern_in "$session_content" "tor_runtime_readiness_from_local_process_diagnostics" "session diagnostics"
require_pattern_in "$prototype_content" "tor-runtime-readiness-from-local-process-check" "prototype command"
require_pattern_in "$cef_enforcement_content" "feature/tor-runtime-readiness-from-local-process" "cef enforcement branch ref"

echo "OK: Tor runtime readiness-from-local-process validated."
echo "  document: present"
echo "  rust diagnostics: present"
echo "  session integration: present"
echo "  prototype check command: present"
echo
echo "Note: this check is CI-safe — no Tor execution, spawn, connect, live process observation, or network."
