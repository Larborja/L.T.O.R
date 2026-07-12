#!/bin/sh
# CI-safe validator for private-alpha network leak manual validation.
# Leak validation is manual/private-alpha only. The manual function is compiled out of test builds
# and blocked without private-alpha Tor browsing smoke-test readiness. This check performs no leak
# validation, network request, resource fetch, Tor spawn, connect, SOCKS probe, control-port query,
# or automated DNS/IP/WebRTC/leak test.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
DOC="$ROOT/docs/private-alpha-network-leak-manual-validation.md"
LEAK_RS="$ROOT/crates/ltor-tor/src/private_alpha_network_leak_manual_validation.rs"
SESSION_RS="$ROOT/crates/ltor-session/src/lib.rs"
CEF_ENFORCEMENT_DOC="$ROOT/docs/cef-enforcement-plan.md"
PROTOTYPE="$ROOT/scripts/ltor-prototype.sh"

usage() {
  cat <<EOF
Usage: $0 [--help]

Validates private-alpha network leak manual-validation documentation and gating.
CI-safe: no leak validation, network request, resource fetch, Tor spawn, connect, SOCKS probe,
control-port query, or automated DNS/IP/WebRTC/leak test.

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

require_file "$DOC" "private-alpha network leak manual validation doc"
require_file "$LEAK_RS" "private-alpha network leak manual validation rust module"
require_file "$SESSION_RS" "ltor-session"
require_file "$PROTOTYPE" "ltor-prototype script"

doc_content="$(cat "$DOC")"
leak_content="$(cat "$LEAK_RS")"
session_content="$(cat "$SESSION_RS")"
prototype_content="$(cat "$PROTOTYPE")"
cef_enforcement_content="$(cat "$CEF_ENFORCEMENT_DOC")"

echo "==> L.T.O.R private-alpha network leak manual validation check"
echo "Repository: $ROOT"
echo

for field in \
  "private_alpha_network_leak_manual_validation_enabled" \
  "private_alpha_network_leak_manual_validation_diagnostics_only" \
  "private_alpha_network_leak_manual_validation_enabled_by_default" \
  "private_alpha_network_leak_manual_validation_state" \
  "private_alpha_network_leak_manual_validation_decision" \
  "manual_private_alpha_only" \
  "private_alpha_tor_browsing_smoke_test_required" \
  "private_alpha_tor_browsing_smoke_test_present" \
  "manual_validation_opt_in_required" \
  "manual_validation_performed" \
  "manual_validation_called_in_ci_or_default" \
  "network_request_performed" \
  "resource_fetch_performed" \
  "dns_leak_test_performed" \
  "ip_leak_test_performed" \
  "webrtc_leak_test_performed" \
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
  "proxy_failure_warning_present" \
  "webrtc_warning_present" \
  "public_release_ready" \
  "does_not_prove_anonymity" \
  "next_step_recommendation"
do
  require_pattern_in "$leak_content" "$field" "rust diagnostic $field"
  require_pattern_in "$doc_content" "$field" "doc diagnostic $field"
done

for blocked_reason in \
  "explicit_opt_in_required" \
  "manual_validation_required" \
  "blocked_missing_smoke_test_readiness" \
  "manual_leak_validation_env_var_required" \
  "manual_private_alpha_leak_validation_label_only" \
  "leak_validation_disabled_in_test_build"
do
  require_pattern_in "$leak_content" "$blocked_reason" "rust blocked reason $blocked_reason"
  require_pattern_in "$doc_content" "$blocked_reason" "doc blocked reason $blocked_reason"
done

require_pattern_in "$doc_content" "private_alpha_network_leak_manual_validation_scaffold_only" "doc default state"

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
  "does not run automated DNS/leak tests" \
  "does not run automated IP leak tests" \
  "does not run automated WebRTC leak tests" \
  "does not probe SOCKS" \
  "does not query the control port" \
  "does not launch Tor" \
  "does not apply live CEF proxy settings" \
  "does not call CEF proxy mutation APIs" \
  "does not unlock external browsing"
do
  require_pattern_in "$doc_content" "$boundary" "doc boundary $boundary"
done

require_pattern_in "$leak_content" "plan_private_alpha_network_leak_manual_validation" "rust plan function"
require_pattern_in "$leak_content" "attempt_private_alpha_network_leak_manual_validation" "rust manual function"
require_pattern_in "$leak_content" "PrivateAlphaNetworkLeakManualValidationDiagnostics" "rust diagnostics struct"
require_pattern_in "$leak_content" "plan_private_alpha_tor_browsing_smoke_test" "rust upstream smoke test"
require_pattern_in "$leak_content" "#[cfg(not(test))]" "rust manual function gated out of test builds"
require_pattern_in "$leak_content" "#[cfg(test)]" "rust test-build leak stub"
require_pattern_in "$leak_content" "DEFAULT_PRIVATE_ALPHA_NETWORK_LEAK_MANUAL_VALIDATION_SMOKE_TEST_REQUIRED" "rust requires smoke test"
require_pattern_in "$leak_content" "DEFAULT_PRIVATE_ALPHA_NETWORK_LEAK_MANUAL_VALIDATION_DOES_NOT_PROVE_ANONYMITY" "rust does not prove anonymity"

require_pattern_absent_in "$leak_content" "std::process::Command" "no Command spawn"
require_pattern_absent_in "$leak_content" ".kill(" "no kill"
require_pattern_absent_in "$leak_content" ".wait(" "no wait"
require_pattern_absent_in "$leak_content" "127.0.0.1" "no socket connect literal"
require_pattern_absent_in "$leak_content" "TcpStream" "no tcp connect"
require_pattern_absent_in "$leak_content" "reqwest" "no http client"

require_pattern_in "$session_content" "private_alpha_network_leak_manual_validation_diagnostics" "session diagnostics"
require_pattern_in "$prototype_content" "private-alpha-network-leak-manual-validation-check" "prototype command"
require_pattern_in "$cef_enforcement_content" "feature/private-alpha-network-leak-manual-validation" "cef enforcement branch ref"

echo "OK: private-alpha network leak manual validation validated."
echo "  document: present"
echo "  rust diagnostics: present"
echo "  manual leak-validation checklist: present and blocked by default/CI"
echo "  session integration: present"
echo "  prototype check command: present"
echo
echo "Note: this check is CI-safe — no leak validation, network request, resource fetch, Tor spawn, connect, SOCKS probe, control-port query, or automated DNS/IP/WebRTC/leak test."
