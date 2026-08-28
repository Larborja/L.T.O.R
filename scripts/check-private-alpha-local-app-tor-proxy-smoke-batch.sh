#!/bin/sh
# CI-safe validator for docs/private-alpha-local-app-tor-proxy-smoke-batch.md and scaffold.
# No CEF launch, no browsing, no network.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
DOC="$ROOT/docs/private-alpha-local-app-tor-proxy-smoke-batch.md"
PROTOTYPE="$ROOT/scripts/ltor-prototype.sh"
TEMPLATE="$ROOT/docs/private-alpha-local-app-tor-proxy-smoke-record-template.md"
SCAFFOLD="$ROOT/crates/ltor-tor/src/private_alpha_local_app_tor_proxy_smoke_scaffold.rs"
LIB="$ROOT/crates/ltor-tor/src/lib.rs"
CEF_DEMO="$ROOT/scripts/run-local-cef-demo.sh"

require_file() {
  path="$1"; label="$2"
  if [ ! -f "$path" ]; then echo "error: missing $label: $path" >&2; exit 1; fi
}
require_heading() {
  content="$1"; heading="$2"
  if ! printf '%s' "$content" | grep -q "^$heading$"; then echo "error: missing heading: $heading" >&2; exit 1; fi
}
require_pattern_in() {
  content="$1"; pattern="$2"; label="$3"
  if ! printf '%s' "$content" | grep -qiF -e "$pattern"; then echo "error: missing $label: $pattern" >&2; exit 1; fi
}
require_pattern_absent_in() {
  content="$1"; pattern="$2"; label="$3"
  if printf '%s' "$content" | grep -qiF -e "$pattern"; then echo "error: forbidden $label: $pattern" >&2; exit 1; fi
}

require_file "$DOC" "local app smoke batch doc"
require_file "$PROTOTYPE" "ltor-prototype"
require_file "$TEMPLATE" "smoke record template"
require_file "$SCAFFOLD" "smoke scaffold"
require_file "$LIB" "ltor-tor lib"
require_file "$CEF_DEMO" "run-local-cef-demo.sh"

doc_content="$(cat "$DOC")"
prototype_content="$(cat "$PROTOTYPE")"
scaffold_content="$(cat "$SCAFFOLD")"
lib_content="$(cat "$LIB")"
cef_demo_content="$(cat "$CEF_DEMO")"

echo "==> Lethe Browser private-alpha local app Tor-proxy smoke batch"
echo "Repository: $ROOT"
echo

require_heading "$doc_content" "# Lethe Browser Private-Alpha Local App Tor-Proxy Smoke Batch"
require_heading "$doc_content" "## Status: Local App Tor-Proxy Smoke Batch PREPARED — No Smoke Yet; CEF NOT LAUNCHED"
require_heading "$doc_content" "## Local App Smoke Plan (Task 1)"
require_heading "$doc_content" "## Gated App Smoke Harness (Task 2)"
require_heading "$doc_content" "## Preconditions/Gates/Tests (Task 3)"
require_heading "$doc_content" "## Local App Smoke Record/Template/Checks (Task 4)"
require_heading "$doc_content" "## Cross-Reference and Next Packaging Path (Task 5)"

for phrase in \
  "Lethe Browser" \
  "Cross the river of forgetfulness" \
  "private alpha" \
  "experimental" \
  "not a public release" \
  "does not guarantee anonymity" \
  "not production ready" \
  "Manual validation required" \
  "LIMITED OBSERVED" \
  "pass_socks_ready" \
  "pass_cef_proxy_ready" \
  "LTOR_PRIVATE_ALPHA_LOCAL_APP_TOR_PROXY_SMOKE" \
  "127.0.0.1" \
  "9050" \
  "no CEF app was launched on this batch branch" \
  "local app Tor-proxy smoke batch" \
  "private-alpha-local-app-tor-proxy-smoke-batch-check" \
  "private-alpha-local-app-tor-proxy-smoke-record-template-check" \
  "not anonymity validation" \
  "not leak testing" \
  "not production readiness"
do
  require_pattern_in "$doc_content" "$phrase" "doc wording: $phrase"
done

require_pattern_in "$doc_content" "NOT RUN" "NOT RUN"
require_pattern_in "$doc_content" "GATED" "GATED"
require_pattern_in "$doc_content" "DISABLED" "DISABLED"
require_pattern_in "$doc_content" "BLOCKED" "BLOCKED"
require_pattern_in "$doc_content" "private" "private"

require_pattern_in "$prototype_content" "private-alpha-local-app-tor-proxy-smoke-batch-check" "prototype batch check"
require_pattern_in "$prototype_content" "private-alpha-local-app-tor-proxy-smoke-record-template-check" "prototype template check"

require_pattern_in "$lib_content" "private_alpha_local_app_tor_proxy_smoke_scaffold" "lib must expose smoke scaffold"
require_pattern_in "$scaffold_content" "does_not_launch_or_browse" "scaffold must have no-launch guard"
require_pattern_in "$scaffold_content" "is_local_app_smoke_inert_by_default" "scaffold must have inert check"
require_pattern_in "$scaffold_content" "LTOR_PRIVATE_ALPHA_LOCAL_APP_TOR_PROXY_SMOKE" "scaffold must mention gate"
require_pattern_in "$doc_content" "127.0.0.1" "doc must reference 127.0.0.1"
require_pattern_in "$cef_demo_content" "--tor-proxy-smoke-plan" "CEF demo must have smoke plan"
require_pattern_in "$cef_demo_content" "--tor-proxy-smoke-run" "CEF demo must have smoke run"

# Ensure scaffold never launches CEF / uses network
if grep -q "CefInitialize" "$SCAFFOLD" && grep -q "live_smoke_performed: true" "$SCAFFOLD"; then
  # Only allow live_smoke_performed: true in the record scaffold, not batch (batch should be false)
  if grep -q "live_smoke_performed: true" "$SCAFFOLD" && ! grep -q "live_smoke_performed: false" "$SCAFFOLD"; then
    echo "error: batch scaffold must not set live_smoke_performed true" >&2
    exit 1
  fi
fi
if grep -q "TcpStream::" "$SCAFFOLD"; then echo "error: scaffold must not use TcpStream" >&2; exit 1; fi
if grep -q "^use std::net" "$SCAFFOLD"; then echo "error: scaffold must not use std::net" >&2; exit 1; fi

for forbidden in \
  "guaranteed anonymous" \
  "guarantees anonymity" \
  "production ready release" \
  "public release ready" \
  "browsing confirmed" \
  "anonymity confirmed"
do
  require_pattern_absent_in "$doc_content" "$forbidden" "overclaim: $forbidden"
done

echo
echo "OK: private-alpha local app Tor-proxy smoke batch validated (CI-safe; no CEF launch, no browsing, public release BLOCKED)."
