#!/bin/sh
# CI-safe validator for docs/private-alpha-local-app-tor-proxy-smoke-record-template.md.
# No CEF launch, no browsing.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
DOC="$ROOT/docs/private-alpha-local-app-tor-proxy-smoke-record-template.md"
PROTOTYPE="$ROOT/scripts/ltor-prototype.sh"
BATCH="$ROOT/docs/private-alpha-local-app-tor-proxy-smoke-batch.md"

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

require_file "$DOC" "smoke record template doc"
require_file "$PROTOTYPE" "ltor-prototype"
require_file "$BATCH" "smoke batch doc"

doc_content="$(cat "$DOC")"
prototype_content="$(cat "$PROTOTYPE")"
batch_content="$(cat "$BATCH")"

echo "==> Lethe Browser private-alpha local app Tor-proxy smoke record template"
echo "Repository: $ROOT"
echo

require_heading "$doc_content" "# Lethe Browser Private-Alpha Local App Tor-Proxy Smoke Record — Template"
require_heading "$doc_content" "## Status: Local App Smoke Record TEMPLATE — NOT YET RUN; CEF NOT LAUNCHED"
require_heading "$doc_content" "## Commands To Be Used (When Record Branch Runs)"
require_heading "$doc_content" "## Gates To Be Used (All Must Be Satisfied)"
require_heading "$doc_content" "## Evidence Fields To Record (Fill When Record Branch Executes)"
require_heading "$doc_content" "## Strict Safety (Template Must Preserve)"
require_heading "$doc_content" "## Next-Run Checklist"

for phrase in \
  "Lethe Browser" \
  "Cross the river of forgetfulness" \
  "private alpha" \
  "experimental" \
  "not a public release" \
  "does not guarantee anonymity" \
  "not production ready" \
  "Manual validation required" \
  "template only" \
  "NOT YET RUN" \
  "NOT LAUNCHED" \
  "NOT RUN" \
  "GATED" \
  "DISABLED" \
  "BLOCKED" \
  "private" \
  "pass_socks_ready" \
  "pass_cef_proxy_ready" \
  "LTOR_PRIVATE_ALPHA_LOCAL_APP_TOR_PROXY_SMOKE" \
  "command_used" \
  "gates_used" \
  "cef_app_launched" \
  "local_start_page_loaded" \
  "cef_proxy_readiness_applied" \
  "external_navigation_attempted" \
  "browsing_remained_blocked" \
  "control_port_remained_unused" \
  "final_category" \
  "Do not fill in fake live results" \
  "TBD" \
  "127.0.0.1" \
  "9050"
do
  require_pattern_in "$doc_content" "$phrase" "doc wording: $phrase"
done

require_pattern_in "$doc_content" "private-alpha-local-app-tor-proxy-smoke-record-template-check" "doc check command"
require_pattern_in "$prototype_content" "private-alpha-local-app-tor-proxy-smoke-record-template-check" "prototype check"
require_pattern_in "$batch_content" "private-alpha-local-app-tor-proxy-smoke-record-template.md" "batch must reference template"

for forbidden in \
  "guaranteed anonymous" \
  "guarantees anonymity" \
  "production ready release" \
  "public release ready" \
  "browsing confirmed"
do
  require_pattern_absent_in "$doc_content" "$forbidden" "overclaim: $forbidden"
done

echo
echo "OK: private-alpha local app Tor-proxy smoke record template validated (CI-safe; template only; CEF NOT LAUNCHED)."
