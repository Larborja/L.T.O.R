#!/bin/sh
# CI-safe validator for private-alpha Tor launch plan review docs and diagnostics.
# No Tor execution, spawn, connect, live process observation, network, DNS/leak tests,
# CEF proxy apply, or browsing unlock.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
DOC="$ROOT/docs/tor-runtime-private-alpha-launch-plan-review.md"
REVIEW_RS="$ROOT/crates/ltor-tor/src/private_alpha_launch_plan_review.rs"
SESSION_RS="$ROOT/crates/ltor-session/src/lib.rs"
CEF_ENFORCEMENT_DOC="$ROOT/docs/cef-enforcement-plan.md"
PROTOTYPE="$ROOT/scripts/ltor-prototype.sh"

usage() {
  cat <<EOF
Usage: $0 [--help]

Validates private-alpha Tor launch plan review documentation and scaffold boundaries.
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

require_file "$DOC" "private-alpha launch plan review doc"
require_file "$REVIEW_RS" "private-alpha launch plan review rust module"
require_file "$SESSION_RS" "ltor-session"
require_file "$PROTOTYPE" "ltor-prototype script"

doc_content="$(cat "$DOC")"
review_rs_content="$(cat "$REVIEW_RS")"
session_content="$(cat "$SESSION_RS")"
prototype_content="$(cat "$PROTOTYPE")"
cef_enforcement_content="$(cat "$CEF_ENFORCEMENT_DOC")"

echo "==> L.T.O.R Tor runtime private-alpha launch plan review check"
echo "Repository: $ROOT"
echo

for field in \
  "tor_private_alpha_launch_plan_review_enabled" \
  "tor_private_alpha_launch_plan_review_enabled_by_default" \
  "tor_private_alpha_launch_plan_review_diagnostics_only" \
  "tor_private_alpha_launch_plan_review_state" \
  "tor_private_alpha_launch_plan_review_decision" \
  "tor_private_alpha_all_launch_gates_present" \
  "tor_private_alpha_binary_detection_present" \
  "tor_private_alpha_binary_detection_label_only" \
  "tor_private_alpha_launch_command_planning_present" \
  "tor_private_alpha_process_supervision_present" \
  "tor_private_alpha_readiness_from_local_process_present" \
  "tor_private_alpha_readiness_from_local_process_live" \
  "tor_private_alpha_execution_gate_present" \
  "tor_private_alpha_execution_gate_blocked" \
  "tor_private_alpha_manual_launch_dry_run_present" \
  "tor_private_alpha_manual_launch_opt_in_wire_up_present" \
  "tor_private_alpha_manual_validation_plan_present" \
  "tor_private_alpha_ready_for_live_execution_by_default" \
  "tor_private_alpha_live_execution_performed" \
  "tor_binary_executed" \
  "tor_process_spawned" \
  "tor_process_id_assigned" \
  "tor_process_output_parsed" \
  "tor_readiness_derived_from_live_process" \
  "tor_control_port_used" \
  "tor_control_port_queried" \
  "tor_socks_port_probed" \
  "network_validation_performed" \
  "dns_leak_test_performed" \
  "dns_leak_warning_present" \
  "cef_proxy_apply_locked_until_tor_ready" \
  "cef_proxy_apply_performed" \
  "external_browsing_locked_until_tor_ready" \
  "external_browsing_unlocked" \
  "direct_clearnet_fallback_allowed" \
  "proxy_bypass_allowed" \
  "tor_private_alpha_next_step_recommendation"
do
  require_pattern_in "$review_rs_content" "$field" "rust diagnostic $field"
  require_pattern_in "$doc_content" "$field" "doc diagnostic $field"
done

for next_step in \
  "continue_dry_run_review" \
  "manual_validation_review_required" \
  "ready_for_private_alpha_local_execution_branch" \
  "blocked_missing_gates"
do
  require_pattern_in "$review_rs_content" "$next_step" "rust next-step $next_step"
  require_pattern_in "$doc_content" "$next_step" "doc next-step $next_step"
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
  "does not unlock external browsing" \
  "No live Tor launch"
do
  require_pattern_in "$doc_content" "$forbidden" "doc boundary $forbidden"
done

require_pattern_in "$review_rs_content" "plan_tor_runtime_private_alpha_launch_plan_review" "rust plan function"
require_pattern_in "$review_rs_content" "TorRuntimePrivateAlphaLaunchPlanReviewScaffold" "rust scaffold class"
require_pattern_in "$review_rs_content" 'assert!(!review.tor_private_alpha_launch_plan_review_enabled_by_default)' "rust disabled default"
require_pattern_in "$session_content" "tor_runtime_private_alpha_launch_plan_review_diagnostics" "session diagnostics"
require_pattern_in "$prototype_content" "tor-runtime-private-alpha-launch-plan-review-check" "prototype command"
require_pattern_in "$cef_enforcement_content" "feature/tor-runtime-private-alpha-launch-plan-review" "cef enforcement branch ref"

echo "OK: Tor runtime private-alpha launch plan review validated."
echo "  document: present"
echo "  rust diagnostics: present"
echo "  session integration: present"
echo "  prototype check command: present"
echo
echo "Note: this check is CI-safe — no Tor execution, spawn, connect, live process observation, or network."
