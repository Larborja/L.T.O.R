#!/bin/sh
# CI-safe validator for private-alpha Tor stdout/stderr capture scaffold.
# No Tor execution, spawn, connect, live process observation, network, DNS/leak tests,
# CEF proxy apply, or browsing unlock.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
DOC="$ROOT/docs/tor-runtime-private-alpha-stdout-stderr-capture.md"
LIVE_CODE_RS="$ROOT/crates/ltor-tor/src/private_alpha_stdout_stderr_capture.rs"
SESSION_RS="$ROOT/crates/ltor-session/src/lib.rs"
CEF_ENFORCEMENT_DOC="$ROOT/docs/cef-enforcement-plan.md"
PROTOTYPE="$ROOT/scripts/ltor-prototype.sh"

usage() {
  cat <<EOF
Usage: $0 [--help]

Validates private-alpha Tor stdout/stderr capture scaffold documentation.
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

require_pattern_absent_in() {
  content="$1"
  pattern="$2"
  label="$3"
  if printf '%s' "$content" | grep -F -e "$pattern" >/dev/null; then
    echo "error: forbidden content ($label): $pattern" >&2
    exit 1
  fi
}

require_file "$DOC" "private-alpha stdout/stderr capture doc"
require_file "$LIVE_CODE_RS" "private-alpha stdout/stderr capture rust module"
require_file "$SESSION_RS" "ltor-session"
require_file "$PROTOTYPE" "ltor-prototype script"

doc_content="$(cat "$DOC")"
live_code_rs_content="$(cat "$LIVE_CODE_RS")"
session_content="$(cat "$SESSION_RS")"
prototype_content="$(cat "$PROTOTYPE")"
cef_enforcement_content="$(cat "$CEF_ENFORCEMENT_DOC")"

echo "==> L.T.O.R Tor runtime private-alpha stdout/stderr capture check"
echo "Repository: $ROOT"
echo

for field in \
  "tor_private_alpha_stdout_stderr_capture_enabled" \
  "tor_private_alpha_stdout_stderr_capture_enabled_by_default" \
  "tor_private_alpha_stdout_stderr_capture_diagnostics_only" \
  "tor_private_alpha_stdout_stderr_capture_state" \
  "tor_private_alpha_stdout_stderr_capture_decision" \
  "tor_private_alpha_stdout_stderr_capture_requires_explicit_opt_in" \
  "tor_private_alpha_stdout_stderr_capture_requires_process_handle_lifecycle" \
  "tor_private_alpha_stdout_stderr_capture_requires_local_process_spawn_opt_in" \
  "tor_private_alpha_stdout_stderr_capture_requires_implementation_gate" \
  "tor_private_alpha_stdout_stderr_capture_requires_future_live_spawn_branch" \
  "tor_private_alpha_stdout_capture_active_by_default" \
  "tor_private_alpha_stderr_capture_active_by_default" \
  "tor_private_alpha_output_capture_live_stream_attached" \
  "tor_private_alpha_output_capture_raw_output_exposed" \
  "tor_private_alpha_output_capture_sanitized_summary_only" \
  "tor_private_alpha_output_capture_redacts_private_paths" \
  "tor_private_alpha_output_capture_redacts_secrets" \
  "tor_private_alpha_output_capture_authorizes_readiness" \
  "tor_private_alpha_output_capture_authorizes_browsing" \
  "tor_private_alpha_stdout_stderr_capture_future_branch_recommendation" \
  "tor_binary_executed" \
  "tor_process_spawned" \
  "tor_process_id_assigned" \
  "tor_process_stdout_streamed" \
  "tor_process_stderr_streamed" \
  "tor_process_output_parsed" \
  "tor_bootstrap_progress_parsed" \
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
  "stdout_stderr_capture_scaffold_only" \
  "output_capture_inactive_by_default" \
  "explicit_opt_in_required" \
  "future_live_spawn_branch_required" \
  "inert_in_ci" \
  "not_ready_for_bootstrap_parsing" \
  "not_ready_for_browsing"
do
  require_pattern_in "$live_code_rs_content" "$state" "rust state $state"
  require_pattern_in "$doc_content" "$state" "doc state $state"
done

for decision in \
  "deny" \
  "block" \
  "stdout_stderr_capture_scaffold_only" \
  "explicit_opt_in_required" \
  "future_live_spawn_branch_required" \
  "not_ready_for_bootstrap_parsing" \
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
  "FAKE_NON_LIVE_SAMPLE"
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
require_pattern_in "$doc_content" "sanitized summaries" "doc sanitized summaries"
require_pattern_in "$live_code_rs_content" "plan_tor_runtime_private_alpha_stdout_stderr_capture" "rust plan function"
require_pattern_in "$live_code_rs_content" "TorRuntimePrivateAlphaStdoutStderrCaptureScaffold" "rust scaffold class"
require_pattern_in "$live_code_rs_content" "FAKE_NON_LIVE_TOR_STDOUT_SAMPLE" "rust fake stdout sample"
require_pattern_in "$live_code_rs_content" "!capture.tor_private_alpha_stdout_stderr_capture_enabled_by_default" "rust disabled default"
require_pattern_in "$live_code_rs_content" "!capture.tor_private_alpha_stdout_capture_active_by_default" "rust stdout inactive"
require_pattern_in "$live_code_rs_content" "!capture.tor_private_alpha_stderr_capture_active_by_default" "rust stderr inactive"
require_pattern_in "$live_code_rs_content" "!capture.tor_private_alpha_output_capture_live_stream_attached" "rust no live stream"
require_pattern_in "$live_code_rs_content" "!capture.tor_private_alpha_output_capture_raw_output_exposed" "rust no raw output"
require_pattern_in "$live_code_rs_content" "capture.tor_private_alpha_output_capture_sanitized_summary_only" "rust sanitized summary"
require_pattern_in "$live_code_rs_content" "capture.tor_private_alpha_output_capture_redacts_private_paths" "rust redacts paths"
require_pattern_in "$live_code_rs_content" "!capture.tor_readiness_derived_from_live_output" "rust no readiness from output"
require_pattern_in "$live_code_rs_content" "ClearedTorRuntimeTestEnv" "rust env isolation"
require_pattern_absent_in "$live_code_rs_content" "std::process::Command" "no Command spawn"
require_pattern_absent_in "$live_code_rs_content" "std::process::Child" "no Child handle"
require_pattern_in "$session_content" "tor_runtime_private_alpha_stdout_stderr_capture_diagnostics" "session diagnostics"
require_pattern_in "$prototype_content" "tor-runtime-private-alpha-stdout-stderr-capture-check" "prototype command"
require_pattern_in "$cef_enforcement_content" "feature/tor-runtime-private-alpha-stdout-stderr-capture" "cef enforcement branch ref"

echo "OK: Tor runtime private-alpha stdout/stderr capture validated."
echo "  document: present"
echo "  rust diagnostics: present"
echo "  session integration: present"
echo "  prototype check command: present"
echo
echo "Note: this check is CI-safe — no Tor execution, spawn, connect, live process observation, or network."
