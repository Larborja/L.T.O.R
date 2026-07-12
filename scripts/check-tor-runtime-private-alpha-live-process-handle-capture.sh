#!/bin/sh
# CI-safe validator for private-alpha Tor live process handle capture.
# The capture function is compiled out of test builds and blocked without live spawn.
# This check performs no Tor execution, spawn, capture, connect, live output parsing, network,
# DNS/leak tests, CEF proxy apply, or browsing unlock.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
DOC="$ROOT/docs/tor-runtime-private-alpha-live-process-handle-capture.md"
CAPTURE_RS="$ROOT/crates/ltor-tor/src/private_alpha_live_process_handle_capture.rs"
SESSION_RS="$ROOT/crates/ltor-session/src/lib.rs"
CEF_ENFORCEMENT_DOC="$ROOT/docs/cef-enforcement-plan.md"
PROTOTYPE="$ROOT/scripts/ltor-prototype.sh"

usage() {
  cat <<EOF
Usage: $0 [--help]

Validates private-alpha Tor live process handle capture documentation and gating.
CI-safe: no Tor execution, spawn, capture, connect, live output parsing, network,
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

require_file "$DOC" "private-alpha live process handle capture doc"
require_file "$CAPTURE_RS" "private-alpha live process handle capture rust module"
require_file "$SESSION_RS" "ltor-session"
require_file "$PROTOTYPE" "ltor-prototype script"

doc_content="$(cat "$DOC")"
capture_content="$(cat "$CAPTURE_RS")"
session_content="$(cat "$SESSION_RS")"
prototype_content="$(cat "$PROTOTYPE")"
cef_enforcement_content="$(cat "$CEF_ENFORCEMENT_DOC")"

echo "==> L.T.O.R Tor runtime private-alpha live process handle capture check"
echo "Repository: $ROOT"
echo

for field in \
  "tor_private_alpha_live_process_handle_capture_enabled" \
  "tor_private_alpha_live_process_handle_capture_enabled_by_default" \
  "tor_private_alpha_live_process_handle_capture_planner_diagnostics_only" \
  "tor_private_alpha_live_process_handle_capture_state" \
  "tor_private_alpha_live_process_handle_capture_decision" \
  "tor_private_alpha_live_process_handle_capture_requires_explicit_opt_in" \
  "tor_private_alpha_live_process_handle_capture_requires_live_spawn_execution_implementation" \
  "tor_private_alpha_live_process_handle_capture_requires_process_handle_lifecycle" \
  "tor_private_alpha_live_process_handle_capture_requires_shutdown_cleanup" \
  "tor_private_alpha_live_process_handle_capture_local_tor_binary_must_be_developer_supplied" \
  "tor_private_alpha_live_process_handle_capture_bundled_tor_binary_allowed" \
  "tor_private_alpha_live_process_handle_capture_function_added" \
  "tor_private_alpha_live_process_handle_capture_function_called_by_default" \
  "tor_private_alpha_live_process_handle_capture_function_called_in_ci" \
  "tor_private_alpha_live_process_handle_capture_blocked_without_live_spawn" \
  "tor_private_alpha_live_process_handle_capture_real_handle_captured_in_ci_or_default" \
  "tor_private_alpha_live_process_handle_capture_pid_assigned_in_ci_or_default" \
  "tor_private_alpha_live_process_handle_capture_raw_pid_exposed" \
  "tor_private_alpha_live_process_handle_capture_raw_binary_path_exposed" \
  "tor_private_alpha_live_process_handle_capture_stdout_handle_attached_in_ci_or_default" \
  "tor_private_alpha_live_process_handle_capture_stderr_handle_attached_in_ci_or_default" \
  "tor_private_alpha_live_process_handle_capture_eligible_for_future_cleanup" \
  "tor_private_alpha_live_process_handle_capture_authorizes_cef_proxy_apply" \
  "tor_private_alpha_live_process_handle_capture_authorizes_browsing" \
  "tor_private_alpha_live_process_handle_capture_public_release_ready" \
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
  "live_process_handle_capture_scaffold_only" \
  "explicit_opt_in_required" \
  "live_spawn_required_before_capture" \
  "manual_private_alpha_only" \
  "handle_capture_blocked_without_spawn" \
  "not_ready_for_browsing" \
  "inert_in_ci"
do
  require_pattern_in "$capture_content" "$state" "rust state $state"
  require_pattern_in "$doc_content" "$state" "doc state $state"
done

for decision in \
  "deny" \
  "block" \
  "live_process_handle_capture_scaffold_only" \
  "explicit_opt_in_required" \
  "live_spawn_required_before_capture" \
  "manual_private_alpha_only" \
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
  "does not stream stdout or stderr" \
  "does not apply live CEF proxy settings" \
  "does not unlock external browsing"
do
  require_pattern_in "$doc_content" "$boundary" "doc boundary $boundary"
done

require_pattern_in "$doc_content" "does not expose raw PID or raw binary paths" "doc no raw pid/path"
require_pattern_in "$capture_content" "plan_tor_runtime_private_alpha_live_process_handle_capture" "rust plan function"
require_pattern_in "$capture_content" "TorRuntimePrivateAlphaLiveProcessHandleCaptureScaffold" "rust scaffold struct"
require_pattern_in "$capture_content" "attempt_private_alpha_live_process_handle_capture" "rust capture function"
require_pattern_in "$capture_content" "evaluate_tor_private_alpha_live_process_handle_capture_placeholder" "rust placeholder evaluator"
require_pattern_in "$capture_content" "PrivateAlphaLiveCapturedProcessHandle" "rust captured handle struct"
require_pattern_in "$capture_content" "TorRuntimePrivateAlphaLiveProcessHandleCaptureMetadata" "rust sanitized metadata"
require_pattern_in "$capture_content" "#[cfg(not(test))]" "rust capture gated out of test builds"
require_pattern_in "$capture_content" "#[cfg(test)]" "rust test-build capture stub"
require_pattern_in "$capture_content" "capture_disabled_in_test_build" "rust test-build capture disabled"
require_pattern_in "$capture_content" "live_spawn_required_before_capture" "rust live spawn required"
require_pattern_in "$capture_content" "manual_capture_env_var_required" "rust manual capture env var gate"
require_pattern_in "$capture_content" "ClearedTorRuntimeTestEnv" "rust env isolation"

require_pattern_absent_in "$capture_content" "std::process::Command" "no Command spawn in capture module"
require_pattern_absent_in "$capture_content" ".stdout(Stdio::inherit" "no inherited stdout streaming"
require_pattern_absent_in "$capture_content" ".stderr(Stdio::inherit" "no inherited stderr streaming"
require_pattern_absent_in "$capture_content" "read_to_string" "no live output parsing"
require_pattern_absent_in "$capture_content" ".kill(" "no kill"
require_pattern_absent_in "$capture_content" ".wait(" "no wait"
require_pattern_absent_in "$capture_content" "127.0.0.1" "no socket connect literal"
require_pattern_absent_in "$capture_content" "TcpStream" "no tcp connect"

require_pattern_in "$session_content" "tor_runtime_private_alpha_live_process_handle_capture_diagnostics" "session diagnostics"
require_pattern_in "$prototype_content" "tor-runtime-private-alpha-live-process-handle-capture-check" "prototype command"
require_pattern_in "$cef_enforcement_content" "feature/tor-runtime-private-alpha-live-process-handle-capture" "cef enforcement branch ref"

echo "OK: Tor runtime private-alpha live process handle capture validated."
echo "  document: present"
echo "  rust diagnostics: present"
echo "  gated capture: present and blocked by default/CI"
echo "  session integration: present"
echo "  prototype check command: present"
echo
echo "Note: this check is CI-safe — no Tor execution, spawn, capture, connect, live output parsing, or network."
