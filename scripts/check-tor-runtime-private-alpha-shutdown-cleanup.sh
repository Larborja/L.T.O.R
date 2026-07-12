#!/bin/sh
# CI-safe validator for private-alpha Tor shutdown cleanup scaffold.
# No Tor execution, spawn, connect, live process shutdown/kill, network, DNS/leak tests,
# CEF proxy apply, or browsing unlock.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
DOC="$ROOT/docs/tor-runtime-private-alpha-shutdown-cleanup.md"
LIVE_CODE_RS="$ROOT/crates/ltor-tor/src/private_alpha_shutdown_cleanup.rs"
SESSION_RS="$ROOT/crates/ltor-session/src/lib.rs"
CEF_ENFORCEMENT_DOC="$ROOT/docs/cef-enforcement-plan.md"
PROTOTYPE="$ROOT/scripts/ltor-prototype.sh"

usage() {
  cat <<EOF
Usage: $0 [--help]

Validates private-alpha Tor shutdown cleanup scaffold documentation.
CI-safe: no Tor execution, spawn, connect, live process shutdown/kill, network,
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

require_pattern_absent_in() {
  content="$1"
  pattern="$2"
  label="$3"
  if printf '%s' "$content" | grep -F -e "$pattern" >/dev/null; then
    echo "error: forbidden content ($label): $pattern" >&2
    exit 1
  fi
}

require_file "$DOC" "private-alpha shutdown cleanup doc"
require_file "$LIVE_CODE_RS" "private-alpha shutdown cleanup rust module"
require_file "$SESSION_RS" "ltor-session"
require_file "$PROTOTYPE" "ltor-prototype script"

doc_content="$(cat "$DOC")"
live_code_rs_content="$(cat "$LIVE_CODE_RS")"
session_content="$(cat "$SESSION_RS")"
prototype_content="$(cat "$PROTOTYPE")"
cef_enforcement_content="$(cat "$CEF_ENFORCEMENT_DOC")"

echo "==> L.T.O.R Tor runtime private-alpha shutdown cleanup check"
echo "Repository: $ROOT"
echo

for field in \
  "tor_private_alpha_shutdown_cleanup_enabled" \
  "tor_private_alpha_shutdown_cleanup_enabled_by_default" \
  "tor_private_alpha_shutdown_cleanup_diagnostics_only" \
  "tor_private_alpha_shutdown_cleanup_state" \
  "tor_private_alpha_shutdown_cleanup_decision" \
  "tor_private_alpha_shutdown_cleanup_requires_explicit_opt_in" \
  "tor_private_alpha_shutdown_cleanup_requires_readiness_from_bootstrap" \
  "tor_private_alpha_shutdown_cleanup_requires_process_handle_lifecycle" \
  "tor_private_alpha_shutdown_cleanup_requires_local_process_spawn_opt_in" \
  "tor_private_alpha_shutdown_cleanup_requires_implementation_gate" \
  "tor_private_alpha_shutdown_cleanup_requires_future_live_spawn_branch" \
  "tor_private_alpha_shutdown_cleanup_real_handle_created" \
  "tor_private_alpha_shutdown_cleanup_real_handle_exposed" \
  "tor_private_alpha_shutdown_cleanup_shutdown_path_active_by_default" \
  "tor_private_alpha_shutdown_cleanup_kill_path_active_by_default" \
  "tor_private_alpha_shutdown_cleanup_restart_path_active_by_default" \
  "tor_private_alpha_shutdown_cleanup_signal_sent" \
  "tor_private_alpha_shutdown_cleanup_kill_attempted" \
  "tor_private_alpha_shutdown_cleanup_wait_attempted" \
  "tor_private_alpha_shutdown_cleanup_control_port_shutdown_attempted" \
  "tor_private_alpha_shutdown_cleanup_runtime_directory_deleted" \
  "tor_private_alpha_shutdown_cleanup_cache_cleanup_performed" \
  "tor_private_alpha_shutdown_cleanup_profile_cleanup_performed" \
  "tor_private_alpha_shutdown_cleanup_planned_only" \
  "tor_private_alpha_shutdown_cleanup_authorizes_readiness" \
  "tor_private_alpha_shutdown_cleanup_authorizes_browsing" \
  "tor_private_alpha_shutdown_cleanup_authorizes_cef_proxy_apply" \
  "tor_private_alpha_shutdown_cleanup_future_branch_recommendation" \
  "tor_binary_executed" \
  "tor_process_spawned" \
  "tor_process_id_assigned" \
  "tor_process_stdout_streamed" \
  "tor_process_stderr_streamed" \
  "tor_process_output_parsed" \
  "tor_bootstrap_progress_parsed_from_live_output" \
  "tor_readiness_derived_from_live_process" \
  "tor_readiness_derived_from_live_output" \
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
  "shutdown_cleanup_scaffold_only" \
  "cleanup_planned_only" \
  "explicit_opt_in_required" \
  "future_live_spawn_branch_required" \
  "shutdown_paths_inactive" \
  "not_ready_for_browsing" \
  "inert_in_ci"
do
  require_pattern_in "$live_code_rs_content" "$state" "rust state $state"
  require_pattern_in "$doc_content" "$state" "doc state $state"
done

for decision in \
  "deny" \
  "block" \
  "shutdown_cleanup_scaffold_only" \
  "cleanup_planned_only" \
  "explicit_opt_in_required" \
  "future_live_spawn_branch_required" \
  "not_ready_for_browsing"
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
  "not intended for high-risk browsing" \
  "planned only"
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

require_pattern_in "$doc_content" "does not expose raw private paths" "doc no raw paths"
require_pattern_in "$live_code_rs_content" "plan_tor_runtime_private_alpha_shutdown_cleanup" "rust plan function"
require_pattern_in "$live_code_rs_content" "TorRuntimePrivateAlphaShutdownCleanupScaffold" "rust scaffold class"
require_pattern_in "$live_code_rs_content" "evaluate_planned_shutdown_cleanup" "rust planned cleanup helper"
require_pattern_in "$live_code_rs_content" "!cleanup.tor_private_alpha_shutdown_cleanup_enabled_by_default" "rust disabled default"
require_pattern_in "$live_code_rs_content" "cleanup.tor_private_alpha_shutdown_cleanup_planned_only" "rust planned only"
require_pattern_in "$live_code_rs_content" "!cleanup.tor_private_alpha_shutdown_cleanup_real_handle_created" "rust no real handle"
require_pattern_in "$live_code_rs_content" "!cleanup.tor_private_alpha_shutdown_cleanup_signal_sent" "rust no signal"
require_pattern_in "$live_code_rs_content" "!cleanup.tor_private_alpha_shutdown_cleanup_kill_attempted" "rust no kill"
require_pattern_in "$live_code_rs_content" "!cleanup.tor_private_alpha_shutdown_cleanup_wait_attempted" "rust no wait"
require_pattern_in "$live_code_rs_content" "!cleanup.tor_private_alpha_shutdown_cleanup_control_port_shutdown_attempted" "rust no control port shutdown"
require_pattern_in "$live_code_rs_content" "!cleanup.tor_private_alpha_shutdown_cleanup_runtime_directory_deleted" "rust no directory delete"
require_pattern_in "$live_code_rs_content" "!cleanup.tor_private_alpha_shutdown_cleanup_authorizes_browsing" "rust no browsing"
require_pattern_in "$live_code_rs_content" "!cleanup.tor_private_alpha_shutdown_cleanup_authorizes_cef_proxy_apply" "rust no cef proxy"
require_pattern_in "$live_code_rs_content" "ClearedTorRuntimeTestEnv" "rust env isolation"
require_pattern_absent_in "$live_code_rs_content" "std::process::Command" "no Command spawn"
require_pattern_absent_in "$live_code_rs_content" "std::process::Child" "no Child handle"
require_pattern_in "$session_content" "tor_runtime_private_alpha_shutdown_cleanup_diagnostics" "session diagnostics"
require_pattern_in "$prototype_content" "tor-runtime-private-alpha-shutdown-cleanup-check" "prototype command"
require_pattern_in "$cef_enforcement_content" "feature/tor-runtime-private-alpha-shutdown-cleanup" "cef enforcement branch ref"

echo "OK: Tor runtime private-alpha shutdown cleanup validated."
echo "  document: present"
echo "  rust diagnostics: present"
echo "  session integration: present"
echo "  prototype check command: present"
echo
echo "Note: this check is CI-safe — no Tor execution, spawn, connect, live process shutdown/kill, or network."
