#!/bin/sh
# CI-safe validator for CEF Tor proxy-apply gated live readiness.
# The gate function is compiled out of test builds and blocked without live Tor readiness.
# This check performs no CEF proxy apply, mutation API calls, Tor spawn, connect, network,
# DNS/leak tests, or browsing unlock.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
DOC="$ROOT/docs/cef-tor-proxy-apply-gated-live-readiness.md"
GATE_RS="$ROOT/crates/ltor-tor/src/cef_tor_proxy_apply_gated_live_readiness.rs"
SESSION_RS="$ROOT/crates/ltor-session/src/lib.rs"
CEF_ENFORCEMENT_DOC="$ROOT/docs/cef-enforcement-plan.md"
PROTOTYPE="$ROOT/scripts/ltor-prototype.sh"

usage() {
  cat <<EOF
Usage: $0 [--help]

Validates CEF Tor proxy-apply gated live readiness documentation and gating.
CI-safe: no CEF proxy apply, mutation APIs, Tor spawn, connect, network, or browsing unlock.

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

require_file "$DOC" "CEF proxy-apply gated live readiness doc"
require_file "$GATE_RS" "CEF proxy-apply gated live readiness rust module"
require_file "$SESSION_RS" "ltor-session"
require_file "$PROTOTYPE" "ltor-prototype script"

doc_content="$(cat "$DOC")"
gate_content="$(cat "$GATE_RS")"
session_content="$(cat "$SESSION_RS")"
prototype_content="$(cat "$PROTOTYPE")"
cef_enforcement_content="$(cat "$CEF_ENFORCEMENT_DOC")"

echo "==> L.T.O.R CEF Tor proxy-apply gated live readiness check"
echo "Repository: $ROOT"
echo

for field in \
  "cef_tor_proxy_apply_gated_live_readiness_enabled" \
  "cef_tor_proxy_apply_gated_live_readiness_diagnostics_only" \
  "cef_tor_proxy_apply_gated_live_readiness_enabled_by_default" \
  "cef_tor_proxy_apply_gated_live_readiness_state" \
  "cef_tor_proxy_apply_gated_live_readiness_decision" \
  "private_alpha_live_tor_readiness_required" \
  "private_alpha_live_tor_readiness_present" \
  "cef_proxy_apply_opt_in_required" \
  "cef_proxy_apply_performed" \
  "cef_proxy_mutation_api_called" \
  "cef_proxy_apply_called_in_ci_or_default" \
  "external_browsing_unlocked" \
  "external_browsing_locked_until_proxy_ready" \
  "direct_clearnet_fallback_allowed" \
  "proxy_bypass_allowed" \
  "tor_process_spawned" \
  "tor_binary_executed" \
  "tor_control_port_used" \
  "tor_control_port_queried" \
  "tor_socks_port_probed" \
  "network_validation_performed" \
  "dns_leak_test_performed" \
  "dns_leak_warning_present" \
  "public_release_ready" \
  "next_step_recommendation"
do
  require_pattern_in "$gate_content" "$field" "rust diagnostic $field"
  require_pattern_in "$doc_content" "$field" "doc diagnostic $field"
done

for state in \
  "cef_tor_proxy_apply_gated_live_readiness_scaffold_only" \
  "explicit_opt_in_required" \
  "live_tor_readiness_required" \
  "manual_private_alpha_only" \
  "proxy_apply_blocked_without_live_readiness" \
  "proxy_apply_gate_label_only" \
  "not_ready_for_browsing" \
  "inert_in_ci"
do
  require_pattern_in "$gate_content" "$state" "rust state $state"
  require_pattern_in "$doc_content" "$state" "doc state $state"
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
  "does not unlock external browsing" \
  "does not apply live CEF proxy settings"
do
  require_pattern_in "$doc_content" "$boundary" "doc boundary $boundary"
done

require_pattern_in "$doc_content" "does not call CEF proxy mutation APIs" "doc no mutation APIs"
require_pattern_in "$gate_content" "plan_cef_tor_proxy_apply_gated_live_readiness" "rust plan function"
require_pattern_in "$gate_content" "CefTorProxyApplyGatedLiveReadinessScaffold" "rust scaffold struct"
require_pattern_in "$gate_content" "attempt_cef_tor_proxy_apply_gated_live_readiness" "rust gate function"
require_pattern_in "$gate_content" "evaluate_cef_tor_proxy_apply_gated_live_readiness_placeholder" "rust placeholder evaluator"
require_pattern_in "$gate_content" "#[cfg(not(test))]" "rust gate gated out of test builds"
require_pattern_in "$gate_content" "#[cfg(test)]" "rust test-build gate stub"
require_pattern_in "$gate_content" "gate_disabled_in_test_build" "rust test-build gate disabled"
require_pattern_in "$gate_content" "live_tor_readiness_required" "rust live readiness required"
require_pattern_in "$gate_content" "manual_proxy_apply_gate_env_var_required" "rust manual env var gate"
require_pattern_in "$gate_content" "DEFAULT_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS_DOES_NOT_PROVE_ANONYMITY" "rust does not prove anonymity"
require_pattern_in "$gate_content" "ClearedTorRuntimeTestEnv" "rust env isolation"

require_pattern_absent_in "$gate_content" "std::process::Command" "no Command spawn"
require_pattern_absent_in "$gate_content" ".kill(" "no kill"
require_pattern_absent_in "$gate_content" ".wait(" "no wait"
require_pattern_absent_in "$gate_content" "127.0.0.1" "no socket connect literal"
require_pattern_absent_in "$gate_content" "TcpStream" "no tcp connect"

require_pattern_in "$session_content" "cef_tor_proxy_apply_gated_live_readiness_diagnostics" "session diagnostics"
require_pattern_in "$prototype_content" "cef-tor-proxy-apply-gated-live-readiness-check" "prototype command"
require_pattern_in "$cef_enforcement_content" "feature/cef-tor-proxy-apply-gated-live-readiness" "cef enforcement branch ref"

echo "OK: CEF Tor proxy-apply gated live readiness validated."
echo "  document: present"
echo "  rust diagnostics: present"
echo "  gated proxy-apply readiness: present and blocked by default/CI"
echo "  session integration: present"
echo "  prototype check command: present"
echo
echo "Note: this check is CI-safe — no CEF proxy apply, mutation APIs, Tor spawn, connect, or browsing unlock."
