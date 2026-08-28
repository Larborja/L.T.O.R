#!/bin/sh
# CI-safe validator for docs/private-alpha-cef-tor-proxy-readiness-record.md.
# No CEF launch, no browsing, no network.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
DOC="$ROOT/docs/private-alpha-cef-tor-proxy-readiness-record.md"
PROTOTYPE="$ROOT/scripts/ltor-prototype.sh"
BATCH="$ROOT/docs/private-alpha-cef-tor-proxy-gated-readiness-batch.md"
TEMPLATE="$ROOT/docs/private-alpha-cef-tor-proxy-record-template.md"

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

require_file "$DOC" "CEF proxy readiness record doc"
require_file "$PROTOTYPE" "ltor-prototype"
require_file "$BATCH" "CEF proxy gated readiness batch doc"
require_file "$TEMPLATE" "CEF proxy record template"

doc_content="$(cat "$DOC")"
prototype_content="$(cat "$PROTOTYPE")"

echo "==> Lethe Browser private-alpha CEF Tor-proxy readiness record"
echo "Repository: $ROOT"
echo

require_heading "$doc_content" "# Lethe Browser Private-Alpha CEF Tor-Proxy Readiness Record"
require_heading "$doc_content" "## Status: CEF Tor-Proxy Readiness Record EXECUTED — Result pass_cef_proxy_ready; Browsing Still Blocked"

for phrase in \
  "Lethe Browser" \
  "Cross the river of forgetfulness" \
  "private alpha" \
  "experimental" \
  "not a public release" \
  "does not guarantee anonymity" \
  "not production ready" \
  "Manual validation required" \
  "pass_cef_proxy_ready" \
  "LIMITED OBSERVED" \
  "pass_limited_bootstrap_observed" \
  "pass_socks_ready" \
  "127.0.0.1" \
  "9050" \
  "CEF proxy apply was attempted" \
  "CEF proxy configuration was planned/accepted/applied" \
  "CEF proxy mutation API was called" \
  "CEF app was not launched" \
  "browsing remained blocked" \
  "external browsing remained gated" \
  "direct clearnet fallback remained disabled" \
  "proxy bypass remained disabled" \
  "control port remained unused" \
  "SOCKS remained local-only" \
  "browsing/leak tests remained not run" \
  "NOT USED" \
  "NOT LAUNCHED" \
  "NOT RUN" \
  "GATED" \
  "DISABLED" \
  "BLOCKED" \
  "private"
do
  require_pattern_in "$doc_content" "$phrase" "doc wording: $phrase"
done

require_pattern_in "$doc_content" "private-alpha-cef-tor-proxy-readiness-record-check" "doc check command"
require_pattern_in "$prototype_content" "private-alpha-cef-tor-proxy-readiness-record-check" "prototype check"

# Ensure exact command/gates recorded
require_pattern_in "$doc_content" "--manual-cef-proxy-readiness-plan" "plan command"
require_pattern_in "$doc_content" "--manual-cef-proxy-readiness-run" "run command"
require_pattern_in "$doc_content" "LTOR_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS=1" "gate"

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

echo
echo "OK: private-alpha CEF Tor-proxy readiness record validated (CI-safe; pass_cef_proxy_ready; CEF NOT LAUNCHED, browsing BLOCKED, public release BLOCKED)."
