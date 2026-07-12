#!/bin/sh
# CI-safe validator for private-alpha Tor live shutdown cleanup.
# The cleanup function is compiled out of test builds and blocked without captured handle.
# This check performs no Tor execution, spawn, capture, shutdown, connect, network,
# DNS/leak tests, CEF proxy apply, or browsing unlock.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
DOC="$ROOT/docs/tor-runtime-private-alpha-live-shutdown-cleanup.md"
CLEANUP_RS="$ROOT/crates/ltor-tor/src/private_alpha_live_shutdown_cleanup.rs"
SESSION_RS="$ROOT/crates/ltor-session/src/lib.rs"
CEF_ENFORCEMENT_DOC="$ROOT/docs/cef-enforcement-plan.md"
PROTOTYPE="$ROOT/scripts/ltor-prototype.sh"

usage() {
  cat <<EOF
Usage: $0 [--help]

Validates private-alpha Tor live shutdown cleanup documentation and gating.
CI-safe: no Tor execution, spawn, capture, shutdown, connect, network,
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

require_file "$DOC" "private-alpha live shutdown cleanup doc"
require_file "$CLEANUP_RS" "private-alpha live shutdown cleanup rust module"
require_file "$SESSION_RS" "ltor-session"
require_file "$PROTOTYPE" "ltor-prototype script"

doc_content="$(cat "$DOC")"
cleanup_content="$(cat "$CLEANUP_RS")"
session_content="$(cat "$SESSION_RS")"
prototype_content="$(cat "$PROTOTYPE")"
cef_enforcement_content="$(cat "$CEF_ENFORCEMENT_DOC")"

echo "==> L.T.O.R Tor runtime private-alpha live shutdown cleanup check"
echo "Repository: $ROOT"
echo

for field in \
  "tor_private_alpha_live_shutdown_cleanup_scaffold_enabled" \
  "tor_private_alpha_live_shutdown_cleanup_diagnostics_only" \
  "tor_private_alpha_live_shutdown_cleanup_enabled_by_default" \
  "tor_private_alpha_live_shutdown_cleanup_state" \
  "tor_private_alpha_live_shutdown_cleanup_decision" \
  "tor_private_alpha_live_shutdown_cleanup_opt_in_required" \
  "tor_private_alpha_live_shutdown_cleanup_performed" \
  "tor_private_alpha_live_shutdown_cleanup_called_in_ci_or_default" \
  "tor_private_alpha_captured_process_handle_required" \
  "tor_private_alpha_arbitrary_pid_shutdown_allowed" \
  "tor_private_alpha_shutdown_signal_sent" \
  "tor_private_alpha_process_kill_attempted" \
  "tor_private_alpha_process_wait_attempted" \
  "tor_private_alpha_runtime_directory_delete_attempted" \
  "tor_private_alpha_raw_process_internals_exposed" \
  "tor_private_alpha_raw_process_id_exposed" \
  "tor_private_alpha_raw_binary_path_exposed" \
  "tor_private_alpha_raw_output_exposed" \
  "tor_private_alpha_env_exposed" \
  "tor_private_alpha_private_paths_exposed" \
  "tor_private_alpha_secret_like_values_exposed" \
  "tor_process_spawned" \
  "tor_binary_executed" \
  "tor_process_id_assigned" \
  "tor_control_port_used" \
  "tor_control_port_queried" \
  "tor_socks_port_probed" \
  "network_validation_performed" \
  "dns_leak_test_performed" \
  "dns_leak_warning_present" \
  "cef_proxy_apply_performed" \
  "external_browsing_unlocked" \
  "direct_clearnet_fallback_allowed" \
  "proxy_bypass_allowed" \
  "tor_private_alpha_next_step_recommendation"
do
  require_pattern_in "$cleanup_content" "$field" "rust diagnostic $field"
  require_pattern_in "$doc_content" "$field" "doc diagnostic $field"
done

for state in \
  "live_shutdown_cleanup_scaffold_only" \
  "explicit_opt_in_required" \
  "captured_process_handle_required" \
  "manual_private_alpha_only" \
  "cleanup_blocked_without_captured_handle" \
  "cleanup_placeholder_only" \
  "not_ready_for_cef_proxy_apply" \
  "not_ready_for_browsing" \
  "inert_in_ci"
do
  require_pattern_in "$cleanup_content" "$state" "rust state $state"
  require_pattern_in "$doc_content" "$state" "doc state $state"
done

for decision in \
  "deny" \
  "block" \
  "live_shutdown_cleanup_scaffold_only" \
  "explicit_opt_in_required" \
  "captured_process_handle_required" \
  "manual_private_alpha_only" \
  "cleanup_placeholder_only" \
  "not_ready_for_browsing"
do
  require_pattern_in "$cleanup_content" "$decision" "rust decision $decision"
  require_pattern_in "$doc_content" "$decision" "doc decision $decision"
done

for safe_phrase in \
  "experimental prototype" \
  "private alpha" \
  "Manual validation required" \
  "does not guarantee anonymity" \
  "not production ready" \
  "not intended for high-risk browsing" \
  "diagnostics/check-only"
do
  require_pattern_in "$doc_content" "$safe_phrase" "doc safe wording $safe_phrase"
done

for boundary in \
  "does not connect to Tor" \
  "does not query the control port" \
  "does not probe SOCKS" \
  "does not prove anonymity" \
  "does not apply live CEF proxy settings" \
  "does not unlock external browsing"
do
  require_pattern_in "$doc_content" "$boundary" "doc boundary $boundary"
done

require_pattern_in "$doc_content" "does not send shutdown signals" "doc no shutdown signals"
require_pattern_in "$doc_content" "does not accept arbitrary PID" "doc no arbitrary pid"
require_pattern_in "$cleanup_content" "plan_tor_runtime_private_alpha_live_shutdown_cleanup" "rust plan function"
require_pattern_in "$cleanup_content" "TorRuntimePrivateAlphaLiveShutdownCleanupScaffold" "rust scaffold struct"
require_pattern_in "$cleanup_content" "attempt_private_alpha_live_shutdown_cleanup" "rust cleanup function"
require_pattern_in "$cleanup_content" "evaluate_tor_private_alpha_live_shutdown_cleanup_placeholder" "rust placeholder evaluator"
require_pattern_in "$cleanup_content" "#[cfg(not(test))]" "rust cleanup gated out of test builds"
require_pattern_in "$cleanup_content" "#[cfg(test)]" "rust test-build cleanup stub"
require_pattern_in "$cleanup_content" "cleanup_disabled_in_test_build" "rust test-build cleanup disabled"
require_pattern_in "$cleanup_content" "captured_process_handle_required" "rust captured handle required"
require_pattern_in "$cleanup_content" "manual_shutdown_cleanup_env_var_required" "rust manual env var gate"
require_pattern_in "$cleanup_content" "DEFAULT_TOR_PRIVATE_ALPHA_LIVE_SHUTDOWN_CLEANUP_DOES_NOT_PROVE_ANONYMITY" "rust does not prove anonymity"
require_pattern_in "$cleanup_content" "ClearedTorRuntimeTestEnv" "rust env isolation"
require_pattern_in "$cleanup_content" "PrivateAlphaLiveCapturedProcessHandle" "rust captured handle type"

require_pattern_absent_in "$cleanup_content" "std::process::Command" "no Command spawn"
require_pattern_absent_in "$cleanup_content" ".kill(" "no kill"
require_pattern_absent_in "$cleanup_content" ".wait(" "no wait"
require_pattern_absent_in "$cleanup_content" "127.0.0.1" "no socket connect literal"
require_pattern_absent_in "$cleanup_content" "TcpStream" "no tcp connect"

require_pattern_in "$session_content" "tor_runtime_private_alpha_live_shutdown_cleanup_diagnostics" "session diagnostics"
require_pattern_in "$prototype_content" "tor-runtime-private-alpha-live-shutdown-cleanup-check" "prototype command"
require_pattern_in "$cef_enforcement_content" "feature/tor-runtime-private-alpha-live-shutdown-cleanup" "cef enforcement branch ref"

echo "OK: Tor runtime private-alpha live shutdown cleanup validated."
echo "  document: present"
echo "  rust diagnostics: present"
echo "  gated cleanup: present and blocked by default/CI"
echo "  session integration: present"
echo "  prototype check command: present"
echo
echo "Note: this check is CI-safe — no Tor execution, spawn, capture, shutdown, connect, or network."
