#!/bin/sh
# CI-safe validator for docs/private-alpha-tor-bootstrap-manual-run-record-3-template.md.
# Doc-check only. No Tor launch, connect, control port, SOCKS probe, CEF launch, app open,
# network tests, signing, notarization, packaging, publishing, downloading, or release actions.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
DOC="$ROOT/docs/private-alpha-tor-bootstrap-manual-run-record-3-template.md"
PROTOTYPE="$ROOT/scripts/ltor-prototype.sh"
BATCH_DOC="$ROOT/docs/private-alpha-tor-bootstrap-observation-batch.md"

usage() {
  cat <<EOF
Usage: $0 [--help]

Validates the private-alpha Tor bootstrap manual run record 3 template document.
CI-safe: no Tor launch, connect, control port, SOCKS probe, CEF launch, app open,
network, signing, notarization, packaging, publishing, download, or release.

See $DOC
EOF
}

while [ $# -gt 0 ]; do
  case "$1" in
    --help | -h)
      usage
      exit 0
      ;;
    *)
      echo "error: unknown argument: $1" >&2
      usage >&2
      exit 1
      ;;
  esac
done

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
    echo "error: doc missing required heading: $heading" >&2
    exit 1
  fi
}

require_pattern_in() {
  content="$1"
  pattern="$2"
  label="$3"
  if ! printf '%s' "$content" | grep -qiF -e "$pattern"; then
    echo "error: missing required content ($label): $pattern" >&2
    exit 1
  fi
}

require_pattern_absent_in() {
  content="$1"
  pattern="$2"
  label="$3"
  if printf '%s' "$content" | grep -qiF -e "$pattern"; then
    echo "error: forbidden content ($label): $pattern" >&2
    exit 1
  fi
}

require_file "$DOC" "record 3 template doc"
require_file "$PROTOTYPE" "ltor-prototype script"
require_file "$BATCH_DOC" "observation batch doc"

doc_content="$(cat "$DOC")"
prototype_content="$(cat "$PROTOTYPE")"
batch_content="$(cat "$BATCH_DOC")"

echo "==> L.T.O.R private-alpha Tor bootstrap manual run record 3 template"
echo "Repository: $ROOT"
echo

require_heading "$doc_content" "# L.T.O.R Private-Alpha Tor Bootstrap Manual Run Record 3 — Template"
require_heading "$doc_content" "## Status: Manual Run Record 3 TEMPLATE — NOT YET RUN; Tor Bootstrap NOT CONFIRMED"
require_heading "$doc_content" "## Commands To Be Used (When Run)"
require_heading "$doc_content" "## Gates To Be Used (All Must Be Satisfied)"
require_heading "$doc_content" "## Evidence Fields To Record (Fill When Run Branch Executes)"
require_heading "$doc_content" "## Strict Safety (Template Must Preserve)"
require_heading "$doc_content" "## Next-Run Checklist"
require_heading "$doc_content" "## Follow-Up Branches"
require_heading "$doc_content" "## Public Release Remains Blocked"

for phrase in \
  "private alpha" \
  "experimental" \
  "not a public release" \
  "does not guarantee anonymity" \
  "not production ready" \
  "Manual validation required" \
  "template only" \
  "NOT YET RUN" \
  "inconclusive_no_output" \
  "NOT CONFIRMED" \
  "NOT USED" \
  "NOT LAUNCHED" \
  "NOT PERFORMED" \
  "NOT RUN" \
  "GATED" \
  "BLOCKED" \
  "private" \
  "No explicit Tor logging args are added" \
  "feature/private-alpha-tor-bootstrap-manual-run-record-3" \
  "private-alpha-tor-bootstrap-observation-batch.md" \
  "Commands To Be Used" \
  "Gates To Be Used" \
  "PID assigned" \
  "stdout_attached" \
  "sanitized_line_count" \
  "bootstrap_marker_count" \
  "highest_bootstrap_percent" \
  "observation_timed_out" \
  "shutdown" \
  "pass_limited_bootstrap_observed" \
  "inconclusive_no_bootstrap_marker" \
  "inconclusive_no_output" \
  "fail_start" \
  "fail_shutdown" \
  "fail_safety" \
  "Do not fill in fake live results" \
  "TBD"
do
  require_pattern_in "$doc_content" "$phrase" "doc wording: $phrase"
done

require_pattern_in "$doc_content" "private-alpha-tor-bootstrap-manual-run-record-3-template-check" "doc check command"
require_pattern_in "$prototype_content" "private-alpha-tor-bootstrap-manual-run-record-3-template-check" "prototype check command"
require_pattern_in "$batch_content" "private-alpha-tor-bootstrap-manual-run-record-3-template.md" "batch doc must reference template"

# Ensure comparison to forbidden claims
for forbidden in \
  "guaranteed anonymous" \
  "guarantees anonymity" \
  "production ready release" \
  "public release ready" \
  "bootstrap confirmed" \
  "socks readiness confirmed" \
  "browsing confirmed"
do
  require_pattern_absent_in "$doc_content" "$forbidden" "doc overclaim guard: $forbidden"
done

# Ensure template does not claim live run
if printf '%s' "$doc_content" | grep -qiF -e "live run was performed" && ! printf '%s' "$doc_content" | grep -qiF -e "no live run was performed"; then
  echo "error: template must state no live run was performed" >&2
  exit 1
fi

echo
echo "OK: private-alpha Tor bootstrap manual run record 3 template validated (CI-safe; template only; no live run; public release remains BLOCKED)."
