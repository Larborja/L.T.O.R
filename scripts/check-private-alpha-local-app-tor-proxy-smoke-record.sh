#!/bin/sh
# CI-safe validator for docs/private-alpha-local-app-tor-proxy-smoke-record.md.
# No CEF launch, no browsing.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
DOC="$ROOT/docs/private-alpha-local-app-tor-proxy-smoke-record.md"
PROTOTYPE="$ROOT/scripts/ltor-prototype.sh"
BATCH="$ROOT/docs/private-alpha-local-app-tor-proxy-smoke-batch.md"
TEMPLATE="$ROOT/docs/private-alpha-local-app-tor-proxy-smoke-record-template.md"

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

require_file "$DOC" "smoke record doc"
require_file "$PROTOTYPE" "ltor-prototype"
require_file "$BATCH" "smoke batch doc"
require_file "$TEMPLATE" "smoke record template"

doc_content="$(cat "$DOC")"
prototype_content="$(cat "$PROTOTYPE")"

echo "==> Lethe Browser private-alpha local app Tor-proxy smoke record"
echo "Repository: $ROOT"
echo

require_heading "$doc_content" "# Lethe Browser Private-Alpha Local App Tor-Proxy Smoke Record"
require_heading "$doc_content" "## Status: Local App Smoke Record EXECUTED — Result pass_local_app_tor_proxy_smoke; CEF Launched"

for phrase in \
  "Lethe Browser" \
  "Cross the river of forgetfulness" \
  "private alpha" \
  "experimental" \
  "not a public release" \
  "does not guarantee anonymity" \
  "not production ready" \
  "Manual validation required" \
  "pass_local_app_tor_proxy_smoke" \
  "pass_limited_bootstrap_observed" \
  "pass_socks_ready" \
  "pass_cef_proxy_ready" \
  "LTOR_PRIVATE_ALPHA_LOCAL_APP_TOR_PROXY_SMOKE=1" \
  "LTOR_CEF_ATTEMPT_FIRST_WINDOW=1" \
  "127.0.0.1" \
  "9050" \
  "LTOR_CEF_ROOT" \
  "CEF app launched" \
  "local start page loaded" \
  "CEF proxy readiness was applied/confirmed" \
  "external navigation was not attempted" \
  "browsing remained blocked" \
  "control port remained unused" \
  "direct clearnet fallback remained disabled" \
  "proxy bypass remained disabled" \
  "BLOCKED" \
  "private"
do
  require_pattern_in "$doc_content" "$phrase" "doc wording: $phrase"
done

require_pattern_in "$doc_content" "inconclusive_app_not_launched" "doc should mention previous inconclusive"
require_pattern_in "$doc_content" "private-alpha-local-app-tor-proxy-smoke-record-check" "doc check command"
require_pattern_in "$prototype_content" "private-alpha-local-app-tor-proxy-smoke-record-check" "prototype check"

# Ensure record does not claim browsing/leak production
for forbidden in \
  "guaranteed anonymous" \
  "guarantees anonymity" \
  "production ready release" \
  "public release ready" \
  "browsing confirmed" \
  "CyberHealthScore"
do
  require_pattern_absent_in "$doc_content" "$forbidden" "overclaim: $forbidden"
done

# Ensure it still says browsing/leak not run and control port not used
require_pattern_in "$doc_content" "browsing/leak tests remained not run" "browsing/leak not run"
require_pattern_in "$doc_content" "control port remained unused" "control port unused"
require_pattern_in "$doc_content" "downloadable app/release remains blocked" "downloadable blocked"

echo
echo "OK: private-alpha local app Tor-proxy smoke record validated (CI-safe; pass_local_app_tor_proxy_smoke; CEF launched, local start page, no browsing, public release BLOCKED)."
