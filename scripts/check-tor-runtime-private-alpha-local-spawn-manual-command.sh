#!/bin/sh
# CI-safe validator for private-alpha Tor local spawn manual command scaffold.
# No Tor execution, spawn, connect, live process observation, network, DNS/leak tests,
# CEF proxy apply, or browsing unlock.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
DOC="$ROOT/docs/tor-runtime-private-alpha-local-spawn-manual-command.md"
CMD_RS="$ROOT/crates/ltor-tor/src/private_alpha_local_spawn_manual_command.rs"
SESSION_RS="$ROOT/crates/ltor-session/src/lib.rs"
CEF_ENFORCEMENT_DOC="$ROOT/docs/cef-enforcement-plan.md"
PROTOTYPE="$ROOT/scripts/ltor-prototype.sh"

usage() {
  cat <<EOF
Usage: $0 [--help]

Validates private-alpha Tor local spawn manual command scaffold documentation.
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

require_file "$DOC" "private-alpha local spawn manual command doc"
require_file "$CMD_RS" "private-alpha local spawn manual command rust module"
require_file "$SESSION_RS" "ltor-session"
require_file "$PROTOTYPE" "ltor-prototype script"

doc_content="$(cat "$DOC")"
cmd_rs_content="$(cat "$CMD_RS")"
session_content="$(cat "$SESSION_RS")"
prototype_content="$(cat "$PROTOTYPE")"
cef_enforcement_content="$(cat "$CEF_ENFORCEMENT_DOC")"

echo "==> L.T.O.R Tor runtime private-alpha local spawn manual command check"
echo "Repository: $ROOT"
echo

for field in \
  "tor_private_alpha_local_spawn_manual_command_enabled" \
  "tor_private_alpha_local_spawn_manual_command_enabled_by_default" \
  "tor_private_alpha_local_spawn_manual_command_diagnostics_only" \
  "tor_private_alpha_local_spawn_manual_command_state" \
  "tor_private_alpha_local_spawn_manual_command_decision" \
  "tor_private_alpha_local_spawn_manual_command_requires_explicit_opt_in" \
  "tor_private_alpha_local_spawn_manual_command_requires_opt_in_implementation" \
  "tor_private_alpha_local_spawn_manual_command_requires_dry_run" \
  "tor_private_alpha_local_spawn_manual_command_requires_execution_gate" \
  "tor_private_alpha_local_spawn_manual_command_requires_binary_detection" \
  "tor_private_alpha_local_spawn_manual_command_requires_launch_command" \
  "tor_private_alpha_local_spawn_manual_command_requires_process_supervision" \
  "tor_private_alpha_local_spawn_manual_command_inert_in_ci" \
  "tor_private_alpha_local_spawn_manual_command_inert_by_default" \
  "tor_private_alpha_local_spawn_manual_command_blocked_by_default" \
  "tor_private_alpha_local_spawn_manual_command_label" \
  "tor_private_alpha_local_spawn_planned_executable_label" \
  "tor_private_alpha_local_spawn_planned_args_label" \
  "tor_private_alpha_local_spawn_raw_path_exposed" \
  "tor_private_alpha_local_spawn_live_capability_reachable_by_default" \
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
  require_pattern_in "$cmd_rs_content" "$field" "rust diagnostic $field"
  require_pattern_in "$doc_content" "$field" "doc diagnostic $field"
done

for state in \
  "manual_command_scaffold_only" \
  "explicit_opt_in_required" \
  "manual_command_blocked_by_default" \
  "manual_validation_required" \
  "inert_in_ci"
do
  require_pattern_in "$cmd_rs_content" "$state" "rust state $state"
  require_pattern_in "$doc_content" "$state" "doc state $state"
done

for decision in \
  "deny" \
  "block" \
  "manual_command_scaffold_only" \
  "require_explicit_private_alpha_opt_in" \
  "allow_future_manual_command_only_after_manual_validation"
do
  require_pattern_in "$cmd_rs_content" "$decision" "rust decision $decision"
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

require_pattern_in "$cmd_rs_content" "plan_tor_runtime_private_alpha_local_spawn_manual_command" "rust plan function"
require_pattern_in "$cmd_rs_content" "TorRuntimePrivateAlphaLocalSpawnManualCommandScaffold" "rust scaffold class"
require_pattern_in "$cmd_rs_content" "!command.tor_private_alpha_local_spawn_manual_command_enabled_by_default" "rust disabled default"
require_pattern_in "$cmd_rs_content" "!command.tor_private_alpha_local_spawn_live_capability_reachable_by_default" "rust capability unreachable"
require_pattern_in "$cmd_rs_content" "ClearedTorRuntimeTestEnv" "rust env isolation"
require_pattern_in "$session_content" "tor_runtime_private_alpha_local_spawn_manual_command_diagnostics" "session diagnostics"
require_pattern_in "$prototype_content" "tor-runtime-private-alpha-local-spawn-manual-command-check" "prototype command"
require_pattern_in "$cef_enforcement_content" "feature/tor-runtime-private-alpha-local-spawn-manual-command" "cef enforcement branch ref"

echo "OK: Tor runtime private-alpha local spawn manual command validated."
echo "  document: present"
echo "  rust diagnostics: present"
echo "  session integration: present"
echo "  prototype check command: present"
echo
echo "Note: this check is CI-safe — no Tor execution, spawn, connect, live process observation, or network."
