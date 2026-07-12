#!/bin/sh
# CI-safe validator for CEF external browsing Tor-gated unlock.
# The unlock function is compiled out of test builds and blocked without the upstream
# CEF proxy-apply gate and private-alpha live Tor readiness. This check performs no
# external browsing unlock, CEF proxy apply, mutation API calls, Tor spawn, connect,
# network, DNS/leak tests, SOCKS probe, or control-port query.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
DOC="$ROOT/docs/cef-external-browsing-tor-gated-unlock.md"
GATE_RS="$ROOT/crates/ltor-tor/src/cef_external_browsing_tor_gated_unlock.rs"
SESSION_RS="$ROOT/crates/ltor-session/src/lib.rs"
CEF_ENFORCEMENT_DOC="$ROOT/docs/cef-enforcement-plan.md"
PROTOTYPE="$ROOT/scripts/ltor-prototype.sh"

usage() {
  cat <<EOF
Usage: $0 [--help]

Validates CEF external browsing Tor-gated unlock documentation and gating.
CI-safe: no external browsing unlock, CEF proxy apply, mutation APIs, Tor spawn,
connect, SOCKS probe, control-port query, or network/DNS/leak tests.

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

require_file "$DOC" "CEF external browsing Tor-gated unlock doc"
require_file "$GATE_RS" "CEF external browsing Tor-gated unlock rust module"
require_file "$SESSION_RS" "ltor-session"
require_file "$PROTOTYPE" "ltor-prototype script"

doc_content="$(cat "$DOC")"
gate_content="$(cat "$GATE_RS")"
session_content="$(cat "$SESSION_RS")"
prototype_content="$(cat "$PROTOTYPE")"
cef_enforcement_content="$(cat "$CEF_ENFORCEMENT_DOC")"

echo "==> L.T.O.R CEF external browsing Tor-gated unlock check"
echo "Repository: $ROOT"
echo

for field in \
  "cef_external_browsing_tor_gated_unlock_enabled" \
  "cef_external_browsing_tor_gated_unlock_diagnostics_only" \
  "cef_external_browsing_tor_gated_unlock_enabled_by_default" \
  "cef_external_browsing_tor_gated_unlock_state" \
  "cef_external_browsing_tor_gated_unlock_decision" \
  "external_browsing_unlocked_by_default" \
  "external_browsing_unlock_performed_in_ci_or_default" \
  "cef_proxy_apply_performed" \
  "cef_proxy_mutation_api_called" \
  "direct_clearnet_fallback_allowed" \
  "proxy_bypass_allowed" \
  "public_release_ready" \
  "next_step_recommendation" \
  "tor_upstream_external_browsing_unlock_prerequisites_met"
do
  require_pattern_in "$gate_content" "$field" "rust diagnostic $field"
  require_pattern_in "$doc_content" "$field" "doc diagnostic $field"
done

for blocked_reason in \
  "explicit_opt_in_required" \
  "manual_validation_required" \
  "proxy_apply_gate_required" \
  "manual_unlock_env_var_required" \
  "manual_private_alpha_unlock_label_only" \
  "unlock_disabled_in_test_build"
do
  require_pattern_in "$gate_content" "$blocked_reason" "rust blocked reason $blocked_reason"
  require_pattern_in "$doc_content" "$blocked_reason" "doc blocked reason $blocked_reason"
done

require_pattern_in "$doc_content" "cef_external_browsing_tor_gated_unlock_scaffold_only" "doc default state"

for safe_phrase in \
  "experimental prototype" \
  "private alpha" \
  "Manual validation required" \
  "does not guarantee anonymity" \
  "not production ready" \
  "not intended for high-risk browsing" \
  "diagnostics/check-only" \
  "fails closed"
do
  require_pattern_in "$doc_content" "$safe_phrase" "doc safe wording $safe_phrase"
done

for boundary in \
  "does not unlock external browsing" \
  "does not apply live CEF proxy settings" \
  "does not connect to Tor" \
  "does not query the control port" \
  "does not probe SOCKS" \
  "does not call CEF proxy mutation APIs"
do
  require_pattern_in "$doc_content" "$boundary" "doc boundary $boundary"
done

require_pattern_in "$gate_content" "plan_cef_external_browsing_tor_gated_unlock" "rust plan function"
require_pattern_in "$gate_content" "attempt_cef_external_browsing_tor_gated_unlock" "rust unlock function"
require_pattern_in "$gate_content" "CefExternalBrowsingTorGatedUnlockDiagnostics" "rust diagnostics struct"
require_pattern_in "$gate_content" "plan_cef_tor_proxy_apply_gated_live_readiness" "rust upstream proxy gate"
require_pattern_in "$gate_content" "#[cfg(not(test))]" "rust unlock gated out of test builds"
require_pattern_in "$gate_content" "#[cfg(test)]" "rust test-build unlock stub"
require_pattern_in "$gate_content" "DEFAULT_CEF_EXTERNAL_BROWSING_TOR_GATED_UNLOCK_REQUIRES_LIVE_TOR_READINESS" "rust requires live tor readiness"
require_pattern_in "$gate_content" "DEFAULT_CEF_EXTERNAL_BROWSING_TOR_GATED_UNLOCK_REQUIRES_PROXY_APPLY_GATE" "rust requires proxy apply gate"
require_pattern_in "$gate_content" "DEFAULT_CEF_EXTERNAL_BROWSING_TOR_GATED_UNLOCK_DOES_NOT_PROVE_ANONYMITY" "rust does not prove anonymity"

require_pattern_absent_in "$gate_content" "std::process::Command" "no Command spawn"
require_pattern_absent_in "$gate_content" ".kill(" "no kill"
require_pattern_absent_in "$gate_content" ".wait(" "no wait"
require_pattern_absent_in "$gate_content" "127.0.0.1" "no socket connect literal"
require_pattern_absent_in "$gate_content" "TcpStream" "no tcp connect"

require_pattern_in "$session_content" "cef_external_browsing_tor_gated_unlock_diagnostics" "session diagnostics"
require_pattern_in "$prototype_content" "cef-external-browsing-tor-gated-unlock-check" "prototype command"
require_pattern_in "$cef_enforcement_content" "feature/cef-external-browsing-tor-gated-unlock" "cef enforcement branch ref"

echo "OK: CEF external browsing Tor-gated unlock validated."
echo "  document: present"
echo "  rust diagnostics: present"
echo "  gated external browsing unlock: present and blocked by default/CI"
echo "  session integration: present"
echo "  prototype check command: present"
echo
echo "Note: this check is CI-safe — no external browsing unlock, CEF proxy apply, mutation APIs, Tor spawn, connect, SOCKS probe, control-port query, or network/DNS/leak tests."
