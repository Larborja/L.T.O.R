#!/bin/sh
# CI-safe validator for Tor manual launch dry-run report docs and diagnostics.
# No Tor execution, spawn, connect, live process observation, network, DNS/leak tests,
# CEF proxy apply, or browsing unlock.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
DOC="$ROOT/docs/tor-runtime-manual-launch-dry-run-report.md"
REPORT_RS="$ROOT/crates/ltor-tor/src/manual_launch_dry_run_report.rs"
SESSION_RS="$ROOT/crates/ltor-session/src/lib.rs"
CEF_ENFORCEMENT_DOC="$ROOT/docs/cef-enforcement-plan.md"
PROTOTYPE="$ROOT/scripts/ltor-prototype.sh"

usage() {
  cat <<EOF
Usage: $0 [--help]

Validates Tor manual launch dry-run report documentation and scaffold boundaries.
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

require_file "$DOC" "manual launch dry-run report doc"
require_file "$REPORT_RS" "manual launch dry-run report rust module"
require_file "$SESSION_RS" "ltor-session"
require_file "$PROTOTYPE" "ltor-prototype script"

doc_content="$(cat "$DOC")"
report_rs_content="$(cat "$REPORT_RS")"
session_content="$(cat "$SESSION_RS")"
prototype_content="$(cat "$PROTOTYPE")"
cef_enforcement_content="$(cat "$CEF_ENFORCEMENT_DOC")"

echo "==> L.T.O.R Tor runtime manual launch dry-run report check"
echo "Repository: $ROOT"
echo

for field in \
  "tor_manual_launch_dry_run_report_enabled" \
  "tor_manual_launch_dry_run_report_enabled_by_default" \
  "tor_manual_launch_dry_run_report_diagnostics_only" \
  "tor_manual_launch_dry_run_report_state" \
  "tor_manual_launch_dry_run_report_decision" \
  "tor_manual_launch_requires_explicit_opt_in" \
  "tor_manual_launch_requires_binary_detection" \
  "tor_manual_launch_requires_launch_command" \
  "tor_manual_launch_requires_process_supervision" \
  "tor_manual_launch_requires_execution_gate" \
  "tor_manual_launch_requires_manual_validation" \
  "tor_manual_launch_allowed_by_default" \
  "tor_manual_launch_dry_run_completed" \
  "tor_manual_launch_execution_performed" \
  "tor_binary_path_label" \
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
  "dns_leak_warning_present" \
  "cef_proxy_apply_performed" \
  "cef_proxy_apply_locked_until_tor_ready" \
  "external_browsing_unlocked" \
  "external_browsing_locked_until_tor_ready" \
  "direct_clearnet_fallback_allowed" \
  "proxy_bypass_allowed" \
  "manual_validation_required"
do
  require_pattern_in "$report_rs_content" "$field" "rust diagnostic $field"
  require_pattern_in "$doc_content" "$field" "doc diagnostic $field"
done

for state in \
  "dry_run_only" \
  "explicit_opt_in_required" \
  "prerequisites_incomplete" \
  "manual_validation_required" \
  "execution_blocked_by_default"
do
  require_pattern_in "$report_rs_content" "$state" "rust state $state"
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

require_pattern_in "$report_rs_content" "plan_tor_runtime_manual_launch_dry_run_report" "rust plan function"
require_pattern_in "$report_rs_content" "TorRuntimeManualLaunchDryRunReportScaffold" "rust scaffold class"
require_pattern_in "$report_rs_content" 'assert!(!report.tor_manual_launch_dry_run_report_enabled_by_default)' "rust disabled default"
require_pattern_in "$session_content" "tor_runtime_manual_launch_dry_run_report_diagnostics" "session diagnostics"
require_pattern_in "$prototype_content" "tor-runtime-manual-launch-dry-run-report-check" "prototype command"
require_pattern_in "$cef_enforcement_content" "feature/tor-runtime-manual-launch-dry-run-report" "cef enforcement branch ref"

echo "OK: Tor runtime manual launch dry-run report validated."
echo "  document: present"
echo "  rust diagnostics: present"
echo "  session integration: present"
echo "  prototype check command: present"
echo
echo "Note: this check is CI-safe — no Tor execution, spawn, connect, live process observation, or network."
