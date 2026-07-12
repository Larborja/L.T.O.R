#!/bin/sh
# CI-safe validator for private-alpha Tor live bootstrap readiness.
# The readiness function is compiled out of test builds and blocked without sanitized output capture.
# This check performs no Tor execution, spawn, capture, live readiness, connect, network,
# DNS/leak tests, CEF proxy apply, or browsing unlock.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
DOC="$ROOT/docs/tor-runtime-private-alpha-live-bootstrap-readiness.md"
READINESS_RS="$ROOT/crates/ltor-tor/src/private_alpha_live_bootstrap_readiness.rs"
SESSION_RS="$ROOT/crates/ltor-session/src/lib.rs"
CEF_ENFORCEMENT_DOC="$ROOT/docs/cef-enforcement-plan.md"
PROTOTYPE="$ROOT/scripts/ltor-prototype.sh"

usage() {
  cat <<EOF
Usage: $0 [--help]

Validates private-alpha Tor live bootstrap readiness documentation and gating.
CI-safe: no Tor execution, spawn, capture, live readiness, connect, network,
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

require_file "$DOC" "private-alpha live bootstrap readiness doc"
require_file "$READINESS_RS" "private-alpha live bootstrap readiness rust module"
require_file "$SESSION_RS" "ltor-session"
require_file "$PROTOTYPE" "ltor-prototype script"

doc_content="$(cat "$DOC")"
readiness_content="$(cat "$READINESS_RS")"
session_content="$(cat "$SESSION_RS")"
prototype_content="$(cat "$PROTOTYPE")"
cef_enforcement_content="$(cat "$CEF_ENFORCEMENT_DOC")"

echo "==> L.T.O.R Tor runtime private-alpha live bootstrap readiness check"
echo "Repository: $ROOT"
echo

for field in \
  "tor_private_alpha_live_bootstrap_readiness_enabled" \
  "tor_private_alpha_live_bootstrap_readiness_enabled_by_default" \
  "tor_private_alpha_live_bootstrap_readiness_planner_diagnostics_only" \
  "tor_private_alpha_live_bootstrap_readiness_state" \
  "tor_private_alpha_live_bootstrap_readiness_decision" \
  "tor_private_alpha_live_bootstrap_readiness_requires_explicit_opt_in" \
  "tor_private_alpha_live_bootstrap_readiness_requires_live_output_capture" \
  "tor_private_alpha_live_bootstrap_readiness_requires_live_process_handle_capture" \
  "tor_private_alpha_live_bootstrap_readiness_requires_live_spawn_execution_implementation" \
  "tor_private_alpha_live_bootstrap_readiness_local_tor_binary_must_be_developer_supplied" \
  "tor_private_alpha_live_bootstrap_readiness_bundled_tor_binary_allowed" \
  "tor_private_alpha_live_bootstrap_readiness_function_added" \
  "tor_private_alpha_live_bootstrap_readiness_function_called_by_default" \
  "tor_private_alpha_live_bootstrap_readiness_function_called_in_ci" \
  "tor_private_alpha_live_bootstrap_readiness_blocked_without_live_output_capture" \
  "tor_private_alpha_live_bootstrap_readiness_blocked_without_manual_env" \
  "tor_private_alpha_live_bootstrap_readiness_performed_in_ci_or_default" \
  "tor_private_alpha_live_bootstrap_readiness_from_sanitized_output_only" \
  "tor_private_alpha_live_bootstrap_readiness_raw_output_exposed" \
  "tor_private_alpha_live_bootstrap_readiness_private_paths_exposed" \
  "tor_private_alpha_live_bootstrap_readiness_secrets_exposed" \
  "tor_private_alpha_live_bootstrap_readiness_authorizes_cef_proxy_apply" \
  "tor_private_alpha_live_bootstrap_readiness_authorizes_browsing" \
  "tor_private_alpha_live_bootstrap_readiness_public_release_ready" \
  "tor_binary_executed_in_ci_or_default" \
  "tor_process_spawned_in_ci_or_default" \
  "tor_process_id_assigned_in_ci_or_default" \
  "tor_process_stdout_streamed_in_ci_or_default" \
  "tor_process_stderr_streamed_in_ci_or_default" \
  "tor_process_output_parsed_in_ci_or_default" \
  "tor_bootstrap_progress_parsed_from_live_output_in_ci_or_default" \
  "tor_readiness_derived_from_live_process_in_ci_or_default" \
  "tor_readiness_derived_from_live_output_in_ci_or_default" \
  "tor_shutdown_signal_sent_in_ci_or_default" \
  "tor_kill_attempted_in_ci_or_default" \
  "tor_wait_attempted_in_ci_or_default" \
  "tor_runtime_directory_deleted_in_ci_or_default" \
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
  require_pattern_in "$readiness_content" "$field" "rust diagnostic $field"
  require_pattern_in "$doc_content" "$field" "doc diagnostic $field"
done

for state in \
  "live_bootstrap_readiness_scaffold_only" \
  "explicit_opt_in_required" \
  "live_output_capture_required" \
  "manual_private_alpha_only" \
  "readiness_blocked_without_sanitized_output" \
  "diagnostic_readiness_only" \
  "not_ready_for_cef_proxy_apply" \
  "not_ready_for_browsing" \
  "inert_in_ci"
do
  require_pattern_in "$readiness_content" "$state" "rust state $state"
  require_pattern_in "$doc_content" "$state" "doc state $state"
done

for decision in \
  "deny" \
  "block" \
  "live_bootstrap_readiness_scaffold_only" \
  "explicit_opt_in_required" \
  "live_output_capture_required" \
  "manual_private_alpha_only" \
  "diagnostic_readiness_only" \
  "not_ready_for_browsing"
do
  require_pattern_in "$readiness_content" "$decision" "rust decision $decision"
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

require_pattern_in "$doc_content" "does not expose raw output" "doc no raw output"
require_pattern_in "$readiness_content" "plan_tor_runtime_private_alpha_live_bootstrap_readiness" "rust plan function"
require_pattern_in "$readiness_content" "TorRuntimePrivateAlphaLiveBootstrapReadinessScaffold" "rust scaffold struct"
require_pattern_in "$readiness_content" "attempt_private_alpha_live_bootstrap_readiness" "rust readiness function"
require_pattern_in "$readiness_content" "parse_sanitized_live_bootstrap_progress_line" "rust sanitized parser"
require_pattern_in "$readiness_content" "evaluate_tor_private_alpha_live_bootstrap_readiness_placeholder" "rust placeholder evaluator"
require_pattern_in "$readiness_content" "#[cfg(not(test))]" "rust readiness gated out of test builds"
require_pattern_in "$readiness_content" "#[cfg(test)]" "rust test-build readiness stub"
require_pattern_in "$readiness_content" "readiness_disabled_in_test_build" "rust test-build readiness disabled"
require_pattern_in "$readiness_content" "live_output_capture_required" "rust output capture required"
require_pattern_in "$readiness_content" "manual_bootstrap_readiness_env_var_required" "rust manual env var gate"
require_pattern_in "$readiness_content" "DEFAULT_TOR_PRIVATE_ALPHA_LIVE_BOOTSTRAP_READINESS_DOES_NOT_PROVE_ANONYMITY" "rust does not prove anonymity"
require_pattern_in "$readiness_content" "ClearedTorRuntimeTestEnv" "rust env isolation"

require_pattern_absent_in "$readiness_content" "std::process::Command" "no Command spawn"
require_pattern_absent_in "$readiness_content" "parse_fake_non_live_tor_bootstrap_progress_line" "no fake parser in live readiness"
require_pattern_absent_in "$readiness_content" ".kill(" "no kill"
require_pattern_absent_in "$readiness_content" ".wait(" "no wait"
require_pattern_absent_in "$readiness_content" "127.0.0.1" "no socket connect literal"
require_pattern_absent_in "$readiness_content" "TcpStream" "no tcp connect"

require_pattern_in "$session_content" "tor_runtime_private_alpha_live_bootstrap_readiness_diagnostics" "session diagnostics"
require_pattern_in "$prototype_content" "tor-runtime-private-alpha-live-bootstrap-readiness-check" "prototype command"
require_pattern_in "$cef_enforcement_content" "feature/tor-runtime-private-alpha-live-bootstrap-readiness" "cef enforcement branch ref"

echo "OK: Tor runtime private-alpha live bootstrap readiness validated."
echo "  document: present"
echo "  rust diagnostics: present"
echo "  gated readiness: present and blocked by default/CI"
echo "  session integration: present"
echo "  prototype check command: present"
echo
echo "Note: this check is CI-safe — no Tor execution, spawn, capture, live readiness, connect, or network."
