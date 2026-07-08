#!/bin/sh
# CI-safe validator for private-alpha Tor local spawn live code review.
# No Tor execution, spawn, connect, live process observation, network, DNS/leak tests,
# CEF proxy apply, or browsing unlock.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
DOC="$ROOT/docs/tor-runtime-private-alpha-local-spawn-live-code-review.md"
LIVE_CODE_RS="$ROOT/crates/ltor-tor/src/private_alpha_local_spawn_live_code_review.rs"
SESSION_RS="$ROOT/crates/ltor-session/src/lib.rs"
CEF_ENFORCEMENT_DOC="$ROOT/docs/cef-enforcement-plan.md"
PROTOTYPE="$ROOT/scripts/ltor-prototype.sh"

usage() {
  cat <<EOF
Usage: $0 [--help]

Validates private-alpha Tor local spawn live code review documentation.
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

require_file "$DOC" "private-alpha local spawn live code review doc"
require_file "$LIVE_CODE_RS" "private-alpha local spawn live code review rust module"
require_file "$SESSION_RS" "ltor-session"
require_file "$PROTOTYPE" "ltor-prototype script"

doc_content="$(cat "$DOC")"
live_code_rs_content="$(cat "$LIVE_CODE_RS")"
session_content="$(cat "$SESSION_RS")"
prototype_content="$(cat "$PROTOTYPE")"
cef_enforcement_content="$(cat "$CEF_ENFORCEMENT_DOC")"

echo "==> L.T.O.R Tor runtime private-alpha local spawn live code review check"
echo "Repository: $ROOT"
echo

for field in \
  "tor_private_alpha_local_spawn_live_code_review_enabled" \
  "tor_private_alpha_local_spawn_live_code_review_enabled_by_default" \
  "tor_private_alpha_local_spawn_live_code_review_diagnostics_only" \
  "tor_private_alpha_local_spawn_live_code_review_state" \
  "tor_private_alpha_local_spawn_live_code_review_decision" \
  "tor_private_alpha_local_spawn_live_code_review_requires_manual_validation" \
  "tor_private_alpha_local_spawn_live_code_review_requires_explicit_opt_in" \
  "tor_private_alpha_local_spawn_live_code_review_requires_explicit_future_branch" \
  "tor_private_alpha_local_spawn_live_code_review_actual_opt_in_scaffold_checked" \
  "tor_private_alpha_local_spawn_live_code_review_final_manual_review_checked" \
  "tor_private_alpha_local_spawn_live_code_review_live_guard_checked" \
  "tor_private_alpha_local_spawn_live_code_review_preflight_checked" \
  "tor_private_alpha_local_spawn_live_code_review_manual_command_review_checked" \
  "tor_private_alpha_local_spawn_live_code_review_manual_command_checked" \
  "tor_private_alpha_local_spawn_live_code_review_opt_in_implementation_checked" \
  "tor_private_alpha_local_spawn_live_code_review_dry_run_checked" \
  "tor_private_alpha_local_spawn_live_code_review_execution_gate_checked" \
  "tor_private_alpha_local_spawn_live_code_review_design_checked" \
  "tor_private_alpha_local_spawn_live_code_review_binary_detection_checked" \
  "tor_private_alpha_local_spawn_live_code_review_launch_command_checked" \
  "tor_private_alpha_local_spawn_live_code_review_process_supervision_checked" \
  "tor_private_alpha_local_spawn_live_code_review_readiness_remains_not_live" \
  "tor_private_alpha_local_spawn_live_code_review_inert_in_ci" \
  "tor_private_alpha_local_spawn_live_code_review_inert_by_default" \
  "tor_private_alpha_local_spawn_live_code_review_authorizes_live_spawn" \
  "tor_private_alpha_local_spawn_live_code_review_live_code_added" \
  "tor_private_alpha_local_spawn_live_guard_blocks_spawn_by_default" \
  "tor_private_alpha_local_spawn_manual_command_blocked_by_default" \
  "tor_private_alpha_local_spawn_raw_path_exposed" \
  "tor_private_alpha_local_spawn_live_capability_reachable_by_default" \
  "tor_private_alpha_local_spawn_future_branch_recommendation" \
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
  "external_browsing_unlocked" \
  "direct_clearnet_fallback_allowed" \
  "proxy_bypass_allowed"
do
  require_pattern_in "$live_code_rs_content" "$field" "rust diagnostic $field"
  require_pattern_in "$doc_content" "$field" "doc diagnostic $field"
done

for state in \
  "live_code_review_only" \
  "manual_validation_required" \
  "future_live_code_requires_explicit_branch" \
  "spawn_blocked_by_live_guard" \
  "inert_in_ci" \
  "not_ready_for_live_spawn"
do
  require_pattern_in "$live_code_rs_content" "$state" "rust state $state"
  require_pattern_in "$doc_content" "$state" "doc state $state"
done

for decision in \
  "deny" \
  "block" \
  "live_code_review_only" \
  "manual_validation_required" \
  "future_live_code_requires_explicit_branch" \
  "not_ready_for_live_spawn"
do
  require_pattern_in "$live_code_rs_content" "$decision" "rust decision $decision"
  require_pattern_in "$doc_content" "$decision" "doc decision $decision"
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
  "does not expose raw private paths"
do
  require_pattern_in "$doc_content" "$forbidden" "doc boundary $forbidden"
done

require_pattern_in "$doc_content" "does not authorize live spawn" "doc no spawn authorization"
require_pattern_in "$doc_content" "does not add live spawn code" "doc no live code added"
require_pattern_in "$live_code_rs_content" "plan_tor_runtime_private_alpha_local_spawn_live_code_review" "rust plan function"
require_pattern_in "$live_code_rs_content" "TorRuntimePrivateAlphaLocalSpawnLiveCodeReviewScaffold" "rust scaffold class"
require_pattern_in "$live_code_rs_content" "!live_code_review.tor_private_alpha_local_spawn_live_code_review_enabled_by_default" "rust disabled default"
require_pattern_in "$live_code_rs_content" "!live_code_review.tor_private_alpha_local_spawn_live_code_review_authorizes_live_spawn" "rust does not authorize spawn"
require_pattern_in "$live_code_rs_content" "!live_code_review.tor_private_alpha_local_spawn_live_code_review_live_code_added" "rust no live code added"
require_pattern_in "$live_code_rs_content" "!live_code_review.tor_private_alpha_local_spawn_live_capability_reachable_by_default" "rust capability unreachable"
require_pattern_in "$live_code_rs_content" "ClearedTorRuntimeTestEnv" "rust env isolation"
require_pattern_in "$session_content" "tor_runtime_private_alpha_local_spawn_live_code_review_diagnostics" "session diagnostics"
require_pattern_in "$prototype_content" "tor-runtime-private-alpha-local-spawn-live-code-review-check" "prototype command"
require_pattern_in "$cef_enforcement_content" "feature/tor-runtime-private-alpha-local-spawn-live-code-review" "cef enforcement branch ref"

echo "OK: Tor runtime private-alpha local spawn live code review validated."
echo "  document: present"
echo "  rust diagnostics: present"
echo "  session integration: present"
echo "  prototype check command: present"
echo
echo "Note: this check is CI-safe — no Tor execution, spawn, connect, live process observation, or network."
