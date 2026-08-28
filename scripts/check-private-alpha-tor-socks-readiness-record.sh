#!/bin/sh
# CI-safe validator for docs/private-alpha-tor-socks-readiness-record.md.
# Doc-check only. No SOCKS probe, no CEF launch, no browsing, no network.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
DOC="$ROOT/docs/private-alpha-tor-socks-readiness-record.md"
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

require_file "$DOC" "socks readiness record doc"
require_file "$PROTOTYPE" "ltor-prototype"
require_file "$BATCH" "socks readiness batch doc"

doc_content="$(cat "$DOC")"
prototype_content="$(cat "$PROTOTYPE")"

echo "==> Lethe Browser private-alpha Tor SOCKS readiness record"
echo "Repository: $ROOT"
echo

require_heading "$doc_content" "# Lethe Browser Private-Alpha Tor SOCKS Readiness Record"
require_heading "$doc_content" "## Status: SOCKS Readiness Record EXECUTED — Result pass_socks_ready; CEF NOT LAUNCHED"

for phrase in \
  "private alpha" \
  "experimental" \
  "not a public release" \
  "does not guarantee anonymity" \
  "not production ready" \
  "Manual validation required" \
  "pass_socks_ready" \
  "pass_limited_bootstrap_observed" \
  "NOT USED" \
  "NOT LAUNCHED" \
  "NOT PERFORMED" \
  "NOT RUN" \
  "GATED" \
  "BLOCKED" \
  "private" \
  "127.0.0.1:9050" \
  "socks_probe_attempted" \
  "socks_endpoint_reachable" \
  "probe_was_local_only" \
  "external_network_avoided" \
  "control_port_remained_unused" \
  "cef_remained_unlaunched" \
  "browsing_leak_tests_remained_not_run" \
  "shutdown_cleanup_result" \
  "final_category"
do
  require_pattern_in "$doc_content" "$phrase" "doc wording: $phrase"
done

require_pattern_in "$doc_content" "private-alpha-tor-socks-readiness-record-check" "doc check command"
require_pattern_in "$prototype_content" "private-alpha-tor-socks-readiness-record-check" "prototype check"

for forbidden in \
  "guaranteed anonymous" \
  "guarantees anonymity" \
  "production ready release" \
  "public release ready" \
  "socks readiness confirmed" \
  "browsing confirmed"
do
  require_pattern_absent_in "$doc_content" "$forbidden" "overclaim: $forbidden"
done

echo
echo "OK: private-alpha Tor SOCKS readiness record validated (CI-safe; pass_socks_ready; SOCKS local-only; CEF NOT LAUNCHED; public release BLOCKED)."
