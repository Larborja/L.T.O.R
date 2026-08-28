#!/bin/sh
# CI-safe validator for docs/private-alpha-tor-bootstrap-manual-run-record-3.md.
# Doc-check only. No Tor launch, SOCKS probe, CEF launch, browsing, network, release.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
DOC="$ROOT/docs/private-alpha-tor-bootstrap-manual-run-record-3.md"
PROTOTYPE="$ROOT/scripts/ltor-prototype.sh"
BATCH="$ROOT/docs/private-alpha-tor-bootstrap-observation-batch.md"

require_file() {
  path="$1"
  label="$2"
  if [ ! -f "$path" ]; then
    echo "error: missing $label: $path" >&2
    exit 1
  fi
}
require_heading() {
  content="$1"
  heading="$2"
  if ! printf '%s' "$content" | grep -q "^$heading$"; then
    echo "error: missing heading: $heading" >&2
    exit 1
  fi
}
require_pattern_in() {
  content="$1"
  pattern="$2"
  label="$3"
  if ! printf '%s' "$content" | grep -qiF -e "$pattern"; then
    echo "error: missing $label: $pattern" >&2
    exit 1
  fi
}
require_pattern_absent_in() {
  content="$1"
  pattern="$2"
  label="$3"
  if printf '%s' "$content" | grep -qiF -e "$pattern"; then
    echo "error: forbidden $label: $pattern" >&2
    exit 1
  fi
}

require_file "$DOC" "manual run record 3 doc"
require_file "$PROTOTYPE" "ltor-prototype"
require_file "$BATCH" "observation batch doc"

doc_content="$(cat "$DOC")"
prototype_content="$(cat "$PROTOTYPE")"

echo "==> L.T.O.R private-alpha Tor bootstrap manual run record 3"
echo "Repository: $ROOT"
echo

require_heading "$doc_content" "# L.T.O.R Private-Alpha Tor Bootstrap Manual Run Record 3"
require_heading "$doc_content" "## Status: Manual Run EXECUTED — Result pass_limited_bootstrap_observed; SOCKS NOT PROBED"

for phrase in \
  "private alpha" \
  "experimental" \
  "not a public release" \
  "does not guarantee anonymity" \
  "not production ready" \
  "Manual validation required" \
  "pass_limited_bootstrap_observed" \
  "LIMITED OBSERVED" \
  "NOT PROBED" \
  "NOT USED" \
  "NOT LAUNCHED" \
  "NOT PERFORMED" \
  "NOT RUN" \
  "GATED" \
  "BLOCKED" \
  "private" \
  "Stdio::piped()" \
  "BufReader" \
  "Bootstrapped 42%"
do
  require_pattern_in "$doc_content" "$phrase" "doc wording: $phrase"
done

require_pattern_in "$doc_content" "private-alpha-tor-bootstrap-manual-run-record-3-check" "doc check command"
require_pattern_in "$prototype_content" "private-alpha-tor-bootstrap-manual-run-record-3-check" "prototype check"

require_pattern_in "$doc_content" "pid_reported" "pid field"
require_pattern_in "$doc_content" "stdout_attached" "stdout field"
require_pattern_in "$doc_content" "sanitized_line_count" "line count"
require_pattern_in "$doc_content" "bootstrap_marker_count" "marker count"
require_pattern_in "$doc_content" "highest_bootstrap_percent" "percent field"

for forbidden in \
  "guaranteed anonymous" \
  "guarantees anonymity" \
  "production ready release" \
  "public release ready" \
  "browsing confirmed" \
  "socks readiness confirmed"
do
  require_pattern_absent_in "$doc_content" "$forbidden" "overclaim: $forbidden"
done

echo
echo "OK: private-alpha Tor bootstrap manual run record 3 validated (CI-safe; limited observed; SOCKS NOT PROBED; public release BLOCKED)."
