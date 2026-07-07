#!/bin/sh
# CI-safe validator for opt-in Tor launch execution gate docs and diagnostics.
# No Tor execution, spawn, connect, live process observation, network, DNS/leak tests,
# CEF proxy apply, or browsing unlock.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
DOC="$ROOT/docs/tor-runtime-opt-in-launch-execution-gate.md"
GATE_RS="$ROOT/crates/ltor-tor/src/opt_in_launch_execution_gate.rs"
SESSION_RS="$ROOT/crates/ltor-session/src/lib.rs"
CEF_ENFORCEMENT_DOC="$ROOT/docs/cef-enforcement-plan.md"
PROTOTYPE="$ROOT/scripts/ltor-prototype.sh"

usage() {
  cat <<EOF
Usage: $0 [--help]

Validates opt-in Tor launch execution gate documentation and scaffold boundaries.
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

require_file "$DOC" "launch execution gate doc"
require_file "$GATE_RS" "launch execution gate rust module"
require_file "$SESSION_RS" "ltor-session"
require_file "$PROTOTYPE" "ltor-prototype script"

doc_content="$(cat "$DOC")"
gate_rs_content="$(cat "$GATE_RS")"
session_content="$(cat "$SESSION_RS")"
prototype_content="$(cat "$PROTOTYPE")"
cef_enforcement_content="$(cat "$CEF_ENFORCEMENT_DOC")"

echo "==> L.T.O.R Tor runtime opt-in launch execution gate check"
echo "Repository: $ROOT"
echo

for field in \
  "tor_opt_in_launch_execution_gate_enabled" \
  "tor_opt_in_launch_execution_gate_enabled_by_default" \
  "tor_opt_in_launch_execution_gate_diagnostics_only" \
  "tor_opt_in_launch_execution_gate_state" \
  "tor_opt_in_launch_execution_gate_decision" \
  "tor_launch_execution_requires_explicit_opt_in" \
  "tor_launch_execution_requires_binary_detection" \
  "tor_launch_execution_requires_launch_command" \
  "tor_launch_execution_requires_process_supervision" \
  "tor_launch_execution_requires_manual_validation" \
  "tor_launch_execution_allowed_by_default" \
  "tor_binary_executed" \
  "tor_process_spawned" \
  "tor_process_id_assigned" \
  "tor_process_stdout_streamed" \
  "tor_process_stderr_streamed" \
  "tor_process_output_parsed" \
  "tor_bootstrap_progress_parsed" \
  "tor_readiness_derived_from_live_process" \
  "tor_control_port_used" \
  "tor_control_port_queried" \
  "tor_socks_port_probed" \
  "network_validation_performed" \
  "dns_leak_test_performed" \
  "cef_proxy_apply_performed" \
  "external_browsing_unlocked" \
  "manual_validation_required"
do
  require_pattern_in "$gate_rs_content" "$field" "rust diagnostic $field"
  require_pattern_in "$doc_content" "$field" "doc diagnostic $field"
done

for state in \
  "explicit_opt_in_required" \
  "binary_detection_required" \
  "launch_command_required" \
  "process_supervision_required" \
  "manual_validation_required" \
  "execution_blocked_by_default"
do
  require_pattern_in "$gate_rs_content" "$state" "rust state $state"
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
  "does not spawn a Tor process" \
  "does not connect to Tor" \
  "does not apply live CEF proxy settings" \
  "does not unlock external browsing"
do
  require_pattern_in "$doc_content" "$forbidden" "doc boundary $forbidden"
done

require_pattern_in "$gate_rs_content" "plan_tor_runtime_opt_in_launch_execution_gate" "rust plan function"
require_pattern_in "$gate_rs_content" "TorRuntimeOptInLaunchExecutionGateScaffold" "rust scaffold class"
require_pattern_in "$gate_rs_content" 'assert!(!gate.tor_opt_in_launch_execution_gate_enabled_by_default)' "rust disabled default"
require_pattern_in "$session_content" "tor_runtime_opt_in_launch_execution_gate_diagnostics" "session diagnostics"
require_pattern_in "$prototype_content" "tor-runtime-opt-in-launch-execution-gate-check" "prototype command"
require_pattern_in "$cef_enforcement_content" "feature/tor-runtime-opt-in-launch-execution-gate" "cef enforcement branch ref"

echo "OK: Tor runtime opt-in launch execution gate validated."
echo "  document: present"
echo "  rust diagnostics: present"
echo "  session integration: present"
echo "  prototype check command: present"
echo
echo "Note: this check is CI-safe — no Tor execution, spawn, connect, live process observation, or network."
