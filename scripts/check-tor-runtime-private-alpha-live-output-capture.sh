#!/bin/sh
# CI-safe validator for private-alpha Tor live output capture.
# The capture function is compiled out of test builds and blocked without captured handle.
# This check performs no Tor execution, spawn, capture, parse, connect, network,
# DNS/leak tests, CEF proxy apply, or browsing unlock.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
DOC="$ROOT/docs/tor-runtime-private-alpha-live-output-capture.md"
CAPTURE_RS="$ROOT/crates/ltor-tor/src/private_alpha_live_output_capture.rs"
SESSION_RS="$ROOT/crates/ltor-session/src/lib.rs"
CEF_ENFORCEMENT_DOC="$ROOT/docs/cef-enforcement-plan.md"
PROTOTYPE="$ROOT/scripts/ltor-prototype.sh"

usage() {
  cat <<EOF
Usage: $0 [--help]

Validates private-alpha Tor live output capture documentation and gating.
CI-safe: no Tor execution, spawn, capture, parse, connect, network,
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

require_file "$DOC" "private-alpha live output capture doc"
require_file "$CAPTURE_RS" "private-alpha live output capture rust module"
require_file "$SESSION_RS" "ltor-session"
require_file "$PROTOTYPE" "ltor-prototype script"

doc_content="$(cat "$DOC")"
capture_content="$(cat "$CAPTURE_RS")"
session_content="$(cat "$SESSION_RS")"
prototype_content="$(cat "$PROTOTYPE")"
cef_enforcement_content="$(cat "$CEF_ENFORCEMENT_DOC")"

echo "==> L.T.O.R Tor runtime private-alpha live output capture check"
echo "Repository: $ROOT"
echo

for field in \
  "tor_private_alpha_live_output_capture_enabled" \
  "tor_private_alpha_live_output_capture_enabled_by_default" \
  "tor_private_alpha_live_output_capture_planner_diagnostics_only" \
  "tor_private_alpha_live_output_capture_state" \
  "tor_private_alpha_live_output_capture_decision" \
  "tor_private_alpha_live_output_capture_requires_explicit_opt_in" \
  "tor_private_alpha_live_output_capture_requires_live_process_handle_capture" \
  "tor_private_alpha_live_output_capture_requires_live_spawn_execution_implementation" \
  "tor_private_alpha_live_output_capture_requires_stdout_stderr_capture_scaffold" \
  "tor_private_alpha_live_output_capture_local_tor_binary_must_be_developer_supplied" \
  "tor_private_alpha_live_output_capture_bundled_tor_binary_allowed" \
  "tor_private_alpha_live_output_capture_function_added" \
  "tor_private_alpha_live_output_capture_function_called_by_default" \
  "tor_private_alpha_live_output_capture_function_called_in_ci" \
  "tor_private_alpha_live_output_capture_blocked_without_captured_handle" \
  "tor_private_alpha_live_output_capture_blocked_without_manual_env" \
  "tor_private_alpha_live_output_capture_live_capture_performed_in_ci_or_default" \
  "tor_private_alpha_live_output_capture_stdout_summary_available_in_ci_or_default" \
  "tor_private_alpha_live_output_capture_stderr_summary_available_in_ci_or_default" \
  "tor_private_alpha_live_output_capture_raw_output_exposed" \
  "tor_private_alpha_live_output_capture_private_paths_exposed" \
  "tor_private_alpha_live_output_capture_secrets_exposed" \
  "tor_private_alpha_live_output_capture_sanitized_summary_only" \
  "tor_private_alpha_live_output_capture_bounded_lines" \
  "tor_private_alpha_live_output_capture_bounded_line_length" \
  "tor_private_alpha_live_output_capture_authorizes_readiness" \
  "tor_private_alpha_live_output_capture_authorizes_cef_proxy_apply" \
  "tor_private_alpha_live_output_capture_authorizes_browsing" \
  "tor_private_alpha_live_output_capture_public_release_ready" \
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
  require_pattern_in "$capture_content" "$field" "rust diagnostic $field"
  require_pattern_in "$doc_content" "$field" "doc diagnostic $field"
done

for state in \
  "live_output_capture_scaffold_only" \
  "explicit_opt_in_required" \
  "captured_handle_required" \
  "manual_private_alpha_only" \
  "output_capture_blocked_without_handle" \
  "not_ready_for_readiness" \
  "not_ready_for_browsing" \
  "inert_in_ci"
do
  require_pattern_in "$capture_content" "$state" "rust state $state"
  require_pattern_in "$doc_content" "$state" "doc state $state"
done

for decision in \
  "deny" \
  "block" \
  "live_output_capture_scaffold_only" \
  "explicit_opt_in_required" \
  "captured_handle_required" \
  "manual_private_alpha_only" \
  "not_ready_for_readiness" \
  "not_ready_for_browsing"
do
  require_pattern_in "$capture_content" "$decision" "rust decision $decision"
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
  "does not parse bootstrap progress" \
  "does not apply live CEF proxy settings" \
  "does not unlock external browsing"
do
  require_pattern_in "$doc_content" "$boundary" "doc boundary $boundary"
done

require_pattern_in "$doc_content" "does not expose raw output" "doc no raw output"
require_pattern_in "$capture_content" "plan_tor_runtime_private_alpha_live_output_capture" "rust plan function"
require_pattern_in "$capture_content" "TorRuntimePrivateAlphaLiveOutputCaptureScaffold" "rust scaffold struct"
require_pattern_in "$capture_content" "attempt_private_alpha_live_output_capture" "rust capture function"
require_pattern_in "$capture_content" "evaluate_tor_private_alpha_live_output_capture_placeholder" "rust placeholder evaluator"
require_pattern_in "$capture_content" "sanitize_bounded_line" "rust sanitize helper"
require_pattern_in "$capture_content" "build_sanitized_summary" "rust summary builder"
require_pattern_in "$capture_content" "#[cfg(not(test))]" "rust capture gated out of test builds"
require_pattern_in "$capture_content" "#[cfg(test)]" "rust test-build capture stub"
require_pattern_in "$capture_content" "capture_disabled_in_test_build" "rust test-build capture disabled"
require_pattern_in "$capture_content" "captured_handle_required" "rust captured handle required"
require_pattern_in "$capture_content" "manual_output_capture_env_var_required" "rust manual env var gate"
require_pattern_in "$capture_content" "bootstrap_progress_parsed: false" "rust no bootstrap parse"
require_pattern_in "$capture_content" "readiness_derived_from_live_output: false" "rust no readiness from output"
require_pattern_in "$capture_content" "ClearedTorRuntimeTestEnv" "rust env isolation"

require_pattern_absent_in "$capture_content" "std::process::Command" "no Command spawn"
require_pattern_absent_in "$capture_content" ".kill(" "no kill"
require_pattern_absent_in "$capture_content" ".wait(" "no wait"
require_pattern_absent_in "$capture_content" "127.0.0.1" "no socket connect literal"
require_pattern_absent_in "$capture_content" "TcpStream" "no tcp connect"
require_pattern_absent_in "$capture_content" "plan_tor_runtime_private_alpha_bootstrap_progress_parser" "no bootstrap parser call"

require_pattern_in "$session_content" "tor_runtime_private_alpha_live_output_capture_diagnostics" "session diagnostics"
require_pattern_in "$prototype_content" "tor-runtime-private-alpha-live-output-capture-check" "prototype command"
require_pattern_in "$cef_enforcement_content" "feature/tor-runtime-private-alpha-live-output-capture" "cef enforcement branch ref"

echo "OK: Tor runtime private-alpha live output capture validated."
echo "  document: present"
echo "  rust diagnostics: present"
echo "  gated capture: present and blocked by default/CI"
echo "  session integration: present"
echo "  prototype check command: present"
echo
echo "Note: this check is CI-safe — no Tor execution, spawn, capture, parse, connect, or network."
