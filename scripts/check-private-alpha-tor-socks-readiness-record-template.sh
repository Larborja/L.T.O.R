#!/bin/sh
# CI-safe validator for docs/private-alpha-tor-socks-readiness-record-template.md.
# No SOCKS probe, no network.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
DOC="$ROOT/docs/private-alpha-tor-socks-readiness-record-template.md"
PROTOTYPE="$ROOT/scripts/ltor-prototype.sh"
BATCH="$ROOT/docs/private-alpha-tor-socks-readiness-batch.md"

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

require_file "$DOC" "socks record template doc"
require_file "$PROTOTYPE" "ltor-prototype"
require_file "$BATCH" "socks batch doc"

doc_content="$(cat "$DOC")"
prototype_content="$(cat "$PROTOTYPE")"
batch_content="$(cat "$BATCH")"

echo "==> L.T.O.R private-alpha Tor SOCKS readiness record template"
echo "Repository: $ROOT"
echo

require_heading "$doc_content" "# L.T.O.R Private-Alpha Tor SOCKS Readiness Record — Template"
require_heading "$doc_content" "## Status: SOCKS Readiness Record TEMPLATE — NOT YET RUN; SOCKS NOT PROBED"
require_heading "$doc_content" "## Commands To Be Used (When Record Branch Runs)"
require_heading "$doc_content" "## Gates To Be Used (All Must Be Satisfied)"
require_heading "$doc_content" "## Evidence Fields To Record (Fill When Record Branch Executes)"
require_heading "$doc_content" "## Strict Safety (Template Must Preserve)"
require_heading "$doc_content" "## Next-Run Checklist"
require_heading "$doc_content" "## Follow-Up Branch"

for phrase in \
  "private alpha" \
  "experimental" \
  "not a public release" \
  "does not guarantee anonymity" \
  "not production ready" \
  "Manual validation required" \
  "template only" \
  "NOT YET RUN" \
  "NOT PROBED" \
  "no live SOCKS probe was performed on this branch" \
  "SOCKS readiness remains NOT PROBED until the next human-attended record branch" \
  "NOT USED" \
  "NOT LAUNCHED" \
  "NOT PERFORMED" \
  "NOT RUN" \
  "GATED" \
  "BLOCKED" \
  "private" \
  "bootstrap_precondition" \
  "pass_limited_bootstrap_observed" \
  "command_used" \
  "gates_used" \
  "socks_probe_attempted" \
  "socks_endpoint_reachable" \
  "probe_was_local_only" \
  "external_network_avoided" \
  "control_port_remained_unused" \
  "cef_remained_unlaunched" \
  "browsing_leak_tests_remained_not_run" \
  "shutdown_cleanup_result" \
  "final_category" \
  "Do not fill in fake live results" \
  "TBD" \
  "127.0.0.1:9050"
do
  require_pattern_in "$doc_content" "$phrase" "doc wording: $phrase"
done

require_pattern_in "$doc_content" "private-alpha-tor-socks-readiness-record-template-check" "doc check command"
require_pattern_in "$prototype_content" "private-alpha-tor-socks-readiness-record-template-check" "prototype check"
require_pattern_in "$batch_content" "private-alpha-tor-socks-readiness-record-template.md" "batch must reference template"

for forbidden in \
  "guaranteed anonymous" \
  "guarantees anonymity" \
  "production ready release" \
  "public release ready" \
  "socks readiness confirmed"
do
  require_pattern_absent_in "$doc_content" "$forbidden" "overclaim: $forbidden"
done

echo
echo "OK: private-alpha Tor SOCKS readiness record template validated (CI-safe; template only; SOCKS NOT PROBED)."
