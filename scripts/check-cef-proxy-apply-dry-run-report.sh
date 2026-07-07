#!/bin/sh
# CI-safe validator for CEF proxy-apply dry-run report docs and diagnostics.
# No live CEF proxy apply, Tor spawn, connect, network, DNS/leak tests, or browsing unlock.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
DOC="$ROOT/docs/cef-proxy-apply-dry-run-report.md"
REPORT_RS="$ROOT/crates/ltor-tor/src/proxy_apply_dry_run_report.rs"
REPORT_CPP="$ROOT/apps/desktop/cef/src/cef_proxy_apply_dry_run_report.cpp"
REPORT_HPP="$ROOT/apps/desktop/cef/include/ltor_cef/cef_proxy_apply_dry_run_report.hpp"
SESSION_RS="$ROOT/crates/ltor-session/src/lib.rs"
CEF_ENFORCEMENT_DOC="$ROOT/docs/cef-enforcement-plan.md"
PROTOTYPE="$ROOT/scripts/ltor-prototype.sh"
RUNTIME_HPP="$ROOT/apps/desktop/cef/include/ltor_cef/cef_browser_runtime.hpp"

usage() {
  cat <<EOF
Usage: $0 [--help]

Validates CEF proxy-apply dry-run report documentation and scaffold boundaries.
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

require_file "$DOC" "proxy-apply dry-run report doc"
require_file "$REPORT_RS" "proxy-apply dry-run report rust module"
require_file "$REPORT_CPP" "proxy-apply dry-run report cpp module"
require_file "$REPORT_HPP" "proxy-apply dry-run report header"
require_file "$SESSION_RS" "ltor-session"
require_file "$PROTOTYPE" "ltor-prototype script"
require_file "$RUNTIME_HPP" "cef browser runtime header"

doc_content="$(cat "$DOC")"
report_rs_content="$(cat "$REPORT_RS")"
report_cpp_content="$(cat "$REPORT_CPP")"
report_hpp_content="$(cat "$REPORT_HPP")"
session_content="$(cat "$SESSION_RS")"
cef_enforcement_content="$(cat "$CEF_ENFORCEMENT_DOC")"
prototype_content="$(cat "$PROTOTYPE")"
runtime_hpp_content="$(cat "$RUNTIME_HPP")"

echo "==> L.T.O.R CEF proxy-apply dry-run report check"
echo "Repository: $ROOT"
echo

for field in \
  "cef_proxy_apply_dry_run_report_enabled" \
  "cef_proxy_apply_dry_run_only" \
  "cef_proxy_apply_planned" \
  "cef_proxy_apply_performed" \
  "cef_proxy_apply_requires_tor_readiness" \
  "cef_proxy_apply_current_state" \
  "cef_proxy_apply_future_mode" \
  "cef_proxy_apply_future_socks_host" \
  "cef_proxy_apply_future_socks_port" \
  "cef_proxy_apply_future_scheme" \
  "cef_proxy_apply_future_bypass_list_empty" \
  "cef_proxy_apply_direct_clearnet_fallback_allowed" \
  "cef_proxy_apply_unlocks_external_browsing" \
  "cef_proxy_apply_network_validation_performed" \
  "cef_proxy_apply_dns_leak_warning_present" \
  "cef_proxy_apply_manual_validation_required"
do
  require_pattern_in "$report_rs_content" "$field" "rust diagnostic $field"
  require_pattern_in "$report_cpp_content" "$field" "cpp diagnostic $field"
  require_pattern_in "$doc_content" "$field" "doc diagnostic $field"
done

for state in \
  "dry_run_only" \
  "blocked_until_tor_ready" \
  "manual_validation_required"
do
  require_pattern_in "$report_cpp_content" "$state" "cpp state $state"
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
  "does not spawn Tor" \
  "does not connect to Tor" \
  "does not unlock external browsing"
do
  require_pattern_in "$doc_content" "$forbidden" "doc boundary $forbidden"
done

require_pattern_in "$report_rs_content" "plan_cef_proxy_apply_dry_run_report" "rust plan function"
require_pattern_in "$report_hpp_content" "CefProxyApplyDryRunReportScaffold" "cpp scaffold class"
require_pattern_in "$report_cpp_content" 'cef_proxy_apply_current_state = "dry_run_only"' "cpp dry-run default"
require_pattern_in "$session_content" "cef_proxy_apply_dry_run_report_diagnostics" "session diagnostics"
require_pattern_in "$runtime_hpp_content" "cef_proxy_apply_dry_run_report_present" "runtime summary fields"
require_pattern_in "$prototype_content" "cef-proxy-apply-dry-run-report-check" "prototype command"
require_pattern_in "$cef_enforcement_content" "feature/cef-proxy-apply-dry-run-report" "cef enforcement branch ref"

echo "OK: CEF proxy-apply dry-run report validated."
echo "  document: present"
echo "  rust/cpp diagnostics: present"
echo "  session integration: present"
echo "  prototype check command: present"
echo
echo "Note: this check is CI-safe — no live CEF proxy apply, Tor spawn, or network."
