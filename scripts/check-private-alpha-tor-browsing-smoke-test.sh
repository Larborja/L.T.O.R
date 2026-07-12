#!/bin/sh
# CI-safe validator for the private-alpha Tor browsing smoke test.
# Smoke testing is manual/private-alpha only. The manual function is compiled out of test builds
# and blocked without live Tor readiness, the CEF proxy-apply gate, and external browsing unlock
# eligibility. This check performs no smoke test, network request, resource fetch, Tor spawn,
# connect, SOCKS probe, control-port query, or DNS/leak test.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
DOC="$ROOT/docs/private-alpha-tor-browsing-smoke-test.md"
SMOKE_RS="$ROOT/crates/ltor-tor/src/private_alpha_tor_browsing_smoke_test.rs"
SESSION_RS="$ROOT/crates/ltor-session/src/lib.rs"
CEF_ENFORCEMENT_DOC="$ROOT/docs/cef-enforcement-plan.md"
PROTOTYPE="$ROOT/scripts/ltor-prototype.sh"

usage() {
  cat <<EOF
Usage: $0 [--help]

Validates the private-alpha Tor browsing smoke-test documentation and gating.
CI-safe: no smoke test, network request, resource fetch, Tor spawn, connect, SOCKS probe,
control-port query, or DNS/leak test.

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

require_file "$DOC" "private-alpha Tor browsing smoke-test doc"
require_file "$SMOKE_RS" "private-alpha Tor browsing smoke-test rust module"
require_file "$SESSION_RS" "ltor-session"
require_file "$PROTOTYPE" "ltor-prototype script"

doc_content="$(cat "$DOC")"
smoke_content="$(cat "$SMOKE_RS")"
session_content="$(cat "$SESSION_RS")"
prototype_content="$(cat "$PROTOTYPE")"
cef_enforcement_content="$(cat "$CEF_ENFORCEMENT_DOC")"

echo "==> L.T.O.R private-alpha Tor browsing smoke-test check"
echo "Repository: $ROOT"
echo

for field in \
  "private_alpha_tor_browsing_smoke_test_enabled" \
  "private_alpha_tor_browsing_smoke_test_diagnostics_only" \
  "private_alpha_tor_browsing_smoke_test_enabled_by_default" \
  "private_alpha_tor_browsing_smoke_test_state" \
  "private_alpha_tor_browsing_smoke_test_decision" \
  "manual_private_alpha_only" \
  "private_alpha_live_tor_readiness_required" \
  "private_alpha_live_tor_readiness_present" \
  "cef_proxy_apply_gate_required" \
  "cef_proxy_apply_gate_present" \
  "external_browsing_tor_gate_required" \
  "external_browsing_tor_gate_present" \
  "smoke_test_opt_in_required" \
  "smoke_test_performed" \
  "smoke_test_called_in_ci_or_default" \
  "network_request_performed" \
  "resource_fetch_performed" \
  "dns_leak_test_performed" \
  "automated_network_validation_performed" \
  "tor_process_spawned" \
  "tor_binary_executed" \
  "tor_control_port_used" \
  "tor_control_port_queried" \
  "tor_socks_port_probed" \
  "cef_proxy_apply_performed" \
  "cef_proxy_mutation_api_called" \
  "external_browsing_unlocked_by_default" \
  "direct_clearnet_fallback_allowed" \
  "proxy_bypass_allowed" \
  "dns_leak_warning_present" \
  "public_release_ready" \
  "does_not_prove_anonymity" \
  "next_step_recommendation"
do
  require_pattern_in "$smoke_content" "$field" "rust diagnostic $field"
  require_pattern_in "$doc_content" "$field" "doc diagnostic $field"
done

for blocked_reason in \
  "explicit_opt_in_required" \
  "manual_validation_required" \
  "blocked_missing_live_tor_readiness" \
  "blocked_missing_proxy_gate" \
  "blocked_missing_external_browsing_gate" \
  "manual_smoke_test_env_var_required" \
  "manual_private_alpha_smoke_test_label_only" \
  "smoke_test_disabled_in_test_build"
do
  require_pattern_in "$smoke_content" "$blocked_reason" "rust blocked reason $blocked_reason"
  require_pattern_in "$doc_content" "$blocked_reason" "doc blocked reason $blocked_reason"
done

require_pattern_in "$doc_content" "private_alpha_tor_browsing_smoke_test_scaffold_only" "doc default state"

for safe_phrase in \
  "experimental prototype" \
  "private alpha" \
  "Manual validation required" \
  "does not guarantee anonymity" \
  "not production ready" \
  "not intended for high-risk browsing" \
  "diagnostics/check-only" \
  "manual/private-alpha only" \
  "CI remains network-free" \
  "fails closed"
do
  require_pattern_in "$doc_content" "$safe_phrase" "doc safe wording $safe_phrase"
done

for boundary in \
  "does not make network requests" \
  "does not fetch resources" \
  "does not run DNS/leak tests" \
  "does not probe SOCKS" \
  "does not query the control port" \
  "does not launch Tor" \
  "does not apply live CEF proxy settings" \
  "does not call CEF proxy mutation APIs" \
  "does not unlock external browsing"
do
  require_pattern_in "$doc_content" "$boundary" "doc boundary $boundary"
done

require_pattern_in "$smoke_content" "plan_private_alpha_tor_browsing_smoke_test" "rust plan function"
require_pattern_in "$smoke_content" "attempt_private_alpha_tor_browsing_smoke_test" "rust manual function"
require_pattern_in "$smoke_content" "PrivateAlphaTorBrowsingSmokeTestDiagnostics" "rust diagnostics struct"
require_pattern_in "$smoke_content" "plan_cef_external_browsing_tor_gated_unlock" "rust upstream external browsing gate"
require_pattern_in "$smoke_content" "#[cfg(not(test))]" "rust manual function gated out of test builds"
require_pattern_in "$smoke_content" "#[cfg(test)]" "rust test-build smoke stub"
require_pattern_in "$smoke_content" "DEFAULT_PRIVATE_ALPHA_TOR_BROWSING_SMOKE_TEST_LIVE_TOR_READINESS_REQUIRED" "rust requires live tor readiness"
require_pattern_in "$smoke_content" "DEFAULT_PRIVATE_ALPHA_TOR_BROWSING_SMOKE_TEST_PROXY_APPLY_GATE_REQUIRED" "rust requires proxy gate"
require_pattern_in "$smoke_content" "DEFAULT_PRIVATE_ALPHA_TOR_BROWSING_SMOKE_TEST_EXTERNAL_BROWSING_GATE_REQUIRED" "rust requires external browsing gate"
require_pattern_in "$smoke_content" "DEFAULT_PRIVATE_ALPHA_TOR_BROWSING_SMOKE_TEST_DOES_NOT_PROVE_ANONYMITY" "rust does not prove anonymity"

require_pattern_absent_in "$smoke_content" "std::process::Command" "no Command spawn"
require_pattern_absent_in "$smoke_content" ".kill(" "no kill"
require_pattern_absent_in "$smoke_content" ".wait(" "no wait"
require_pattern_absent_in "$smoke_content" "127.0.0.1" "no socket connect literal"
require_pattern_absent_in "$smoke_content" "TcpStream" "no tcp connect"
require_pattern_absent_in "$smoke_content" "reqwest" "no http client"

require_pattern_in "$session_content" "private_alpha_tor_browsing_smoke_test_diagnostics" "session diagnostics"
require_pattern_in "$prototype_content" "private-alpha-tor-browsing-smoke-test-check" "prototype command"
require_pattern_in "$cef_enforcement_content" "feature/private-alpha-tor-browsing-smoke-test" "cef enforcement branch ref"

echo "OK: private-alpha Tor browsing smoke test validated."
echo "  document: present"
echo "  rust diagnostics: present"
echo "  manual smoke-test readiness: present and blocked by default/CI"
echo "  session integration: present"
echo "  prototype check command: present"
echo
echo "Note: this check is CI-safe — no smoke test, network request, resource fetch, Tor spawn, connect, SOCKS probe, control-port query, or DNS/leak test."
