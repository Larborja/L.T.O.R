#!/bin/sh
# CI-safe validator for CEF proxy-apply opt-in/manual path docs and diagnostics.
# No live CEF proxy apply, Tor spawn, connect, network, DNS/leak tests, or browsing unlock.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
DOC="$ROOT/docs/cef-proxy-apply-opt-in-manual-path.md"
PATH_RS="$ROOT/crates/ltor-tor/src/proxy_apply_opt_in_manual_path.rs"
PATH_CPP="$ROOT/apps/desktop/cef/src/cef_proxy_apply_opt_in_manual_path.cpp"
PATH_HPP="$ROOT/apps/desktop/cef/include/ltor_cef/cef_proxy_apply_opt_in_manual_path.hpp"
SESSION_RS="$ROOT/crates/ltor-session/src/lib.rs"
CEF_ENFORCEMENT_DOC="$ROOT/docs/cef-enforcement-plan.md"
PROTOTYPE="$ROOT/scripts/ltor-prototype.sh"
RUNTIME_HPP="$ROOT/apps/desktop/cef/include/ltor_cef/cef_browser_runtime.hpp"

usage() {
  cat <<EOF
Usage: $0 [--help]

Validates CEF proxy-apply opt-in/manual path documentation and scaffold boundaries.
CI-safe: no live proxy apply, Tor, network, or browsing unlock.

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

require_file "$DOC" "proxy-apply opt-in/manual path doc"
require_file "$PATH_RS" "proxy-apply opt-in/manual path rust module"
require_file "$PATH_CPP" "proxy-apply opt-in/manual path cpp module"
require_file "$PATH_HPP" "proxy-apply opt-in/manual path header"
require_file "$SESSION_RS" "ltor-session"
require_file "$PROTOTYPE" "ltor-prototype script"
require_file "$RUNTIME_HPP" "cef browser runtime header"

doc_content="$(cat "$DOC")"
path_rs_content="$(cat "$PATH_RS")"
path_cpp_content="$(cat "$PATH_CPP")"
path_hpp_content="$(cat "$PATH_HPP")"
session_content="$(cat "$SESSION_RS")"
cef_enforcement_content="$(cat "$CEF_ENFORCEMENT_DOC")"
prototype_content="$(cat "$PROTOTYPE")"
runtime_hpp_content="$(cat "$RUNTIME_HPP")"

echo "==> L.T.O.R CEF proxy-apply opt-in/manual path check"
echo "Repository: $ROOT"
echo

for field in \
  "cef_proxy_apply_opt_in_manual_path_enabled" \
  "cef_proxy_apply_opt_in_manual_path_enabled_by_default" \
  "cef_proxy_apply_opt_in_required" \
  "cef_proxy_apply_manual_validation_required" \
  "cef_proxy_apply_requires_tor_readiness" \
  "cef_proxy_apply_requires_dry_run_report" \
  "cef_proxy_apply_current_state" \
  "cef_proxy_apply_performed" \
  "cef_proxy_apply_live_mutation_api_called" \
  "cef_proxy_apply_unlocks_external_browsing" \
  "cef_proxy_apply_direct_clearnet_fallback_allowed" \
  "cef_proxy_apply_proxy_bypass_allowed" \
  "cef_proxy_apply_network_validation_performed" \
  "cef_proxy_apply_dns_leak_warning_present"
do
  require_pattern_in "$path_rs_content" "$field" "rust diagnostic $field"
  require_pattern_in "$path_cpp_content" "$field" "cpp diagnostic $field"
  require_pattern_in "$doc_content" "$field" "doc diagnostic $field"
done

for state in \
  "explicit_opt_in_required" \
  "blocked_until_tor_ready" \
  "dry_run_required" \
  "manual_validation_required"
do
  require_pattern_in "$path_cpp_content" "$state" "cpp state $state"
  require_pattern_in "$doc_content" "$state" "doc state $state"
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
  "does not apply live CEF proxy settings" \
  "does not call live CEF proxy mutation APIs" \
  "does not spawn Tor" \
  "does not connect to Tor" \
  "does not unlock external browsing"
do
  require_pattern_in "$doc_content" "$forbidden" "doc boundary $forbidden"
done

require_pattern_in "$path_rs_content" "plan_cef_proxy_apply_opt_in_manual_path" "rust plan function"
require_pattern_in "$path_hpp_content" "CefProxyApplyOptInManualPathScaffold" "cpp scaffold class"
require_pattern_in "$path_cpp_content" 'cef_proxy_apply_opt_in_manual_path_enabled_by_default = false' "cpp disabled default"
require_pattern_in "$session_content" "cef_proxy_apply_opt_in_manual_path_diagnostics" "session diagnostics"
require_pattern_in "$runtime_hpp_content" "cef_proxy_apply_opt_in_manual_path_present" "runtime summary fields"
require_pattern_in "$prototype_content" "cef-proxy-apply-opt-in-manual-path-check" "prototype command"
require_pattern_in "$cef_enforcement_content" "feature/cef-proxy-apply-opt-in-manual-path" "cef enforcement branch ref"

echo "OK: CEF proxy-apply opt-in/manual path validated."
echo "  document: present"
echo "  rust/cpp diagnostics: present"
echo "  session integration: present"
echo "  prototype check command: present"
echo
echo "Note: this check is CI-safe — no live CEF proxy apply, Tor spawn, or network."
