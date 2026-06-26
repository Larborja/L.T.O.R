#!/bin/sh
# CI-safe validator for Tor runtime manual validation plan docs and diagnostics.
# No Tor spawn, network, signing, or bundled Tor binaries required.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
DOC="$ROOT/docs/tor-runtime-manual-validation-plan.md"
MANUAL_PLAN_RS="$ROOT/crates/ltor-tor/src/manual_validation_plan.rs"
TOR_RUNTIME_DOC="$ROOT/docs/tor-runtime.md"
LOCAL_ALPHA_DOC="$ROOT/docs/local-alpha-runtime-validation.md"
CEF_ENFORCEMENT_DOC="$ROOT/docs/cef-enforcement-plan.md"
SESSION_RS="$ROOT/crates/ltor-session/src/lib.rs"
README="$ROOT/README.md"
PROTOTYPE="$ROOT/scripts/ltor-prototype.sh"

usage() {
  cat <<EOF
Usage: $0 [--help]

Validates Tor runtime manual validation plan documentation and scaffold boundaries.
CI-safe: no Tor spawn, connect, network, CEF proxy apply, or external browsing unlock.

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

require_file "$DOC" "manual validation plan doc"
require_file "$MANUAL_PLAN_RS" "manual validation plan rust module"
require_file "$TOR_RUNTIME_DOC" "tor-runtime doc"
require_file "$LOCAL_ALPHA_DOC" "local alpha validation doc"
require_file "$SESSION_RS" "ltor-session"
require_file "$PROTOTYPE" "ltor-prototype script"

doc_content="$(cat "$DOC")"
plan_rs_content="$(cat "$MANUAL_PLAN_RS")"
tor_runtime_content="$(cat "$TOR_RUNTIME_DOC")"
local_alpha_content="$(cat "$LOCAL_ALPHA_DOC")"
cef_enforcement_content="$(cat "$CEF_ENFORCEMENT_DOC")"
session_content="$(cat "$SESSION_RS")"
readme_content="$(cat "$README")"
prototype_content="$(cat "$PROTOTYPE")"

echo "==> L.T.O.R Tor runtime manual validation plan check"
echo "Repository: $ROOT"
echo

for heading in \
  "Prerequisites" \
  "Explicit Env Gates" \
  "Expected Diagnostics Before Opt-In" \
  "Expected Diagnostics With Env Labels Present" \
  "Expected CEF Summary Fields" \
  "What Must Remain Blocked" \
  "Private-Alpha Validation Notes" \
  "Deferred to Later Branches"
do
  require_pattern_in "$doc_content" "$heading" "doc section $heading"
done

for field in \
  "tor_manual_validation_plan_enabled" \
  "tor_manual_validation_required" \
  "tor_binary_bundled" \
  "tor_spawn_in_default_runtime" \
  "tor_connect_attempted" \
  "tor_control_port_used" \
  "network_validation_performed" \
  "dns_leak_validation_deferred" \
  "cef_proxy_live_apply_enabled" \
  "external_browsing_unlocked" \
  "direct_clearnet_fallback_allowed" \
  "proxy_bypass_allowed" \
  "cef_proxy_apply_blocked_until_tor_ready" \
  "external_navigation_blocked_until_tor_ready"
do
  require_pattern_in "$plan_rs_content" "$field" "rust diagnostic $field"
  require_pattern_in "$doc_content" "$field" "doc diagnostic $field"
done

for env_var in \
  "LTOR_RUN_TOR_RUNTIME_TESTS" \
  "LTOR_TOR_BINARY"
do
  require_pattern_in "$doc_content" "$env_var" "doc env gate $env_var"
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
  "does not bundle Tor" \
  "does not launch Tor" \
  "does not connect to Tor" \
  "does not use Tor control port" \
  "does not apply CEF proxy settings" \
  "does not unlock external browsing"
do
  require_pattern_in "$doc_content" "$forbidden" "doc boundary $forbidden"
done

require_pattern_in "$plan_rs_content" "plan_tor_runtime_manual_validation" "rust plan function"
require_pattern_in "$plan_rs_content" "TorRuntimeManualValidationPlanDiagnostics" "rust diagnostics struct"
require_pattern_in "$session_content" "tor_runtime_manual_validation_plan_diagnostics" "session diagnostics"
require_pattern_in "$tor_runtime_content" "tor-runtime-manual-validation-plan.md" "tor-runtime cross-link"
require_pattern_in "$local_alpha_content" "tor-runtime-manual-validation-plan.md" "local alpha cross-link"
require_pattern_in "$prototype_content" "tor-runtime-manual-validation-plan-check" "prototype command"
require_pattern_in "$cef_enforcement_content" "feature/tor-runtime-manual-validation-plan" "cef enforcement branch ref"

echo "OK: Tor runtime manual validation plan validated."
echo "  document: present"
echo "  rust diagnostics: present"
echo "  session integration: present"
echo "  prototype check command: present"
echo
echo "Note: this check is CI-safe — no Tor spawn, connect, network, or CEF proxy apply."
