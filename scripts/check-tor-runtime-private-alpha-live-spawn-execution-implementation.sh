#!/bin/sh
# CI-safe validator for the private-alpha Tor live spawn execution implementation.
# This branch introduces a gated std::process::Command spawn path, but it must remain
# unreachable by default/CI: compiled out of test builds and blocked without explicit opt-in.
# The check itself performs no Tor execution, spawn, connect, live output parsing, network,
# DNS/leak tests, CEF proxy apply, or browsing unlock.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
DOC="$ROOT/docs/tor-runtime-private-alpha-live-spawn-execution-implementation.md"
IMPL_RS="$ROOT/crates/ltor-tor/src/private_alpha_live_spawn_execution_implementation.rs"
SESSION_RS="$ROOT/crates/ltor-session/src/lib.rs"
CEF_ENFORCEMENT_DOC="$ROOT/docs/cef-enforcement-plan.md"
PROTOTYPE="$ROOT/scripts/ltor-prototype.sh"

usage() {
  cat <<EOF
Usage: $0 [--help]

Validates the private-alpha Tor live spawn execution implementation documentation
and gating. CI-safe: no Tor execution, spawn, connect, live output parsing, network,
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

require_file "$DOC" "private-alpha live spawn execution implementation doc"
require_file "$IMPL_RS" "private-alpha live spawn execution implementation rust module"
require_file "$SESSION_RS" "ltor-session"
require_file "$PROTOTYPE" "ltor-prototype script"

doc_content="$(cat "$DOC")"
impl_content="$(cat "$IMPL_RS")"
session_content="$(cat "$SESSION_RS")"
prototype_content="$(cat "$PROTOTYPE")"
cef_enforcement_content="$(cat "$CEF_ENFORCEMENT_DOC")"

echo "==> L.T.O.R Tor runtime private-alpha live spawn execution implementation check"
echo "Repository: $ROOT"
echo

for field in \
  "tor_private_alpha_live_spawn_execution_implementation_enabled" \
  "tor_private_alpha_live_spawn_execution_implementation_enabled_by_default" \
  "tor_private_alpha_live_spawn_execution_implementation_planner_diagnostics_only" \
  "tor_private_alpha_live_spawn_execution_implementation_state" \
  "tor_private_alpha_live_spawn_execution_implementation_decision" \
  "tor_private_alpha_live_spawn_execution_implementation_requires_explicit_opt_in" \
  "tor_private_alpha_live_spawn_execution_implementation_requires_manual_validation" \
  "tor_private_alpha_live_spawn_execution_implementation_requires_execution_opt_in_gate" \
  "tor_private_alpha_live_spawn_execution_implementation_requires_local_binary_detection" \
  "tor_private_alpha_live_spawn_execution_implementation_requires_launch_command" \
  "tor_private_alpha_live_spawn_execution_implementation_requires_launch_execution_gate" \
  "tor_private_alpha_live_spawn_execution_implementation_requires_process_supervision" \
  "tor_private_alpha_live_spawn_execution_implementation_requires_shutdown_cleanup" \
  "tor_private_alpha_live_spawn_execution_implementation_local_tor_binary_must_be_developer_supplied" \
  "tor_private_alpha_live_spawn_execution_implementation_bundled_tor_binary_allowed" \
  "tor_private_alpha_live_spawn_execution_implementation_spawn_function_added" \
  "tor_private_alpha_live_spawn_execution_implementation_spawn_function_called_by_default" \
  "tor_private_alpha_live_spawn_execution_implementation_spawn_function_called_in_ci" \
  "tor_private_alpha_live_spawn_execution_implementation_spawn_blocked_without_opt_in" \
  "tor_private_alpha_live_spawn_execution_implementation_authorizes_cef_proxy_apply" \
  "tor_private_alpha_live_spawn_execution_implementation_authorizes_browsing" \
  "tor_private_alpha_live_spawn_execution_implementation_public_release_ready" \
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
  require_pattern_in "$impl_content" "$field" "rust diagnostic $field"
  require_pattern_in "$doc_content" "$field" "doc diagnostic $field"
done

for state in \
  "live_spawn_execution_implementation_scaffold_only" \
  "explicit_opt_in_required" \
  "manual_private_alpha_only" \
  "spawn_blocked_without_opt_in" \
  "developer_supplied_tor_binary_required" \
  "not_ready_for_browsing" \
  "inert_in_ci"
do
  require_pattern_in "$impl_content" "$state" "rust state $state"
  require_pattern_in "$doc_content" "$state" "doc state $state"
done

for decision in \
  "deny" \
  "block" \
  "live_spawn_execution_implementation_scaffold_only" \
  "explicit_opt_in_required" \
  "manual_private_alpha_only" \
  "spawn_blocked_without_opt_in" \
  "not_ready_for_browsing"
do
  require_pattern_in "$impl_content" "$decision" "rust decision $decision"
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
  "does not parse live output" \
  "does not apply live CEF proxy settings" \
  "does not unlock external browsing"
do
  require_pattern_in "$doc_content" "$boundary" "doc boundary $boundary"
done

require_pattern_in "$doc_content" "does not expose raw private paths" "doc no raw paths"

# Planner and explicit execution surfaces.
require_pattern_in "$impl_content" "plan_tor_runtime_private_alpha_live_spawn_execution_implementation" "rust plan function"
require_pattern_in "$impl_content" "TorRuntimePrivateAlphaLiveSpawnExecutionImplementationScaffold" "rust scaffold struct"
require_pattern_in "$impl_content" "attempt_private_alpha_live_spawn_execution_implementation" "rust execution function"
require_pattern_in "$impl_content" "evaluate_tor_private_alpha_live_spawn_execution_implementation_placeholder" "rust placeholder evaluator"

# This branch introduces a gated spawn: it must be present but strictly gated.
require_pattern_in "$impl_content" "std::process::Command" "rust gated spawn present"
require_pattern_in "$impl_content" "#[cfg(not(test))]" "rust spawn gated out of test builds"
require_pattern_in "$impl_content" "#[cfg(test)]" "rust test-build spawn stub"
require_pattern_in "$impl_content" "spawn_disabled_in_test_build" "rust test-build spawn disabled"
require_pattern_in "$impl_content" "tor_runtime_tests_enabled" "rust explicit opt-in gate"
require_pattern_in "$impl_content" "manual_execute_env_var_required" "rust manual execute env var gate"
require_pattern_in "$impl_content" "binary_path_is_bundled_in_repo" "rust bundled binary rejection"
require_pattern_in "$impl_content" "bundled_tor_binary_not_allowed" "rust bundled binary blocked reason"
require_pattern_in "$impl_content" "explicit_opt_in_required" "rust explicit opt-in blocked reason"
require_pattern_in "$impl_content" "manual_validation_required" "rust manual validation blocked reason"

# The gated spawn must never be invoked from default/CI paths: the only spawn call site is
# inside the cfg(not(test)) helper, and the diagnostics must report CI/default inertness.
require_pattern_absent_in "$impl_content" ".stdout(Stdio::inherit" "no inherited stdout streaming"
require_pattern_absent_in "$impl_content" ".stderr(Stdio::inherit" "no inherited stderr streaming"
require_pattern_absent_in "$impl_content" "read_to_string" "no live output parsing"
require_pattern_absent_in "$impl_content" "127.0.0.1" "no socket connect literal"
require_pattern_absent_in "$impl_content" "TcpStream" "no tcp connect"

require_pattern_in "$impl_content" "ClearedTorRuntimeTestEnv" "rust env isolation"
require_pattern_in "$session_content" "tor_runtime_private_alpha_live_spawn_execution_implementation_diagnostics" "session diagnostics"
require_pattern_in "$prototype_content" "tor-runtime-private-alpha-live-spawn-execution-implementation-check" "prototype command"
require_pattern_in "$cef_enforcement_content" "feature/tor-runtime-private-alpha-live-spawn-execution-implementation" "cef enforcement branch ref"

echo "OK: Tor runtime private-alpha live spawn execution implementation validated."
echo "  document: present"
echo "  rust diagnostics: present"
echo "  gated spawn: present and blocked by default/CI"
echo "  session integration: present"
echo "  prototype check command: present"
echo
echo "Note: this check is CI-safe — no Tor execution, spawn, connect, live output parsing, or network."
