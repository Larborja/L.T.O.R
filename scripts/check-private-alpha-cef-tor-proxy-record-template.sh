#!/bin/sh
# CI-safe validator for docs/private-alpha-cef-tor-proxy-record-template.md.
# No CEF launch, no proxy apply, no network.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
DOC="$ROOT/docs/private-alpha-cef-tor-proxy-record-template.md"
PROTOTYPE="$ROOT/scripts/ltor-prototype.sh"
BATCH="$ROOT/docs/private-alpha-cef-tor-proxy-gated-readiness-batch.md"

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

require_file "$DOC" "CEF proxy record template doc"
require_file "$PROTOTYPE" "ltor-prototype"
require_file "$BATCH" "CEF batch doc"

doc_content="$(cat "$DOC")"
prototype_content="$(cat "$PROTOTYPE")"
batch_content="$(cat "$BATCH")"

echo "==> Lethe Browser private-alpha CEF Tor-proxy record template"
echo "Repository: $ROOT"
echo

require_heading "$doc_content" "# Lethe Browser Private-Alpha CEF Tor-Proxy Record — Template"
require_heading "$doc_content" "## Status: CEF Proxy Record TEMPLATE — NOT YET RUN; CEF Proxy NOT PERFORMED"
require_heading "$doc_content" "## Commands To Be Used (When Record Branch Runs)"
require_heading "$doc_content" "## Gates To Be Used (All Must Be Satisfied)"
require_heading "$doc_content" "## Evidence Fields To Record (Fill When Record Branch Executes)"
require_heading "$doc_content" "## Strict Safety (Template Must Preserve)"
require_heading "$doc_content" "## Next-Run Checklist"
require_heading "$doc_content" "## Follow-Up Branch"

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
  "NOT PERFORMED" \
  "no live CEF proxy apply was performed on this branch" \
  "CEF proxy remains NOT PERFORMED until the next human-attended record branch" \
  "NOT LAUNCHED" \
  "NOT RUN" \
  "GATED" \
  "BLOCKED" \
  "DISABLED" \
  "private" \
  "pass_socks_ready" \
  "pass_limited_bootstrap_observed" \
  "command_used" \
  "gates_used" \
  "bootstrap_precondition" \
  "socks_precondition" \
  "cef_proxy_apply_attempted" \
  "cef_proxy_configuration_applied" \
  "cef_app_launched" \
  "browsing_remained_blocked" \
  "external_browsing_remained_gated" \
  "direct_clearnet_fallback_remained_disabled" \
  "proxy_bypass_remained_disabled" \
  "control_port_remained_unused" \
  "socks_remained_local_only" \
  "shutdown_cleanup_result" \
  "final_category" \
  "Do not fill in fake live results" \
  "TBD" \
  "127.0.0.1:9050"
do
  require_pattern_in "$doc_content" "$phrase" "doc wording: $phrase"
done

require_pattern_in "$doc_content" "private-alpha-cef-tor-proxy-record-template-check" "doc check command"
require_pattern_in "$prototype_content" "private-alpha-cef-tor-proxy-record-template-check" "prototype check"
require_pattern_in "$batch_content" "private-alpha-cef-tor-proxy-record-template.md" "batch must reference template"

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
echo "OK: private-alpha CEF Tor-proxy record template validated (CI-safe; template only; CEF NOT PERFORMED)."
