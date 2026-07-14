#!/bin/sh
# CI-safe validator for docs/private-alpha-tor-bootstrap-manual-run-record-2.md.
# Doc-check only. No Tor launch, connect, control port, SOCKS probe, CEF launch, app open,
# network tests, signing, notarization, packaging, publishing, downloading, or release actions.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
DOC="$ROOT/docs/private-alpha-tor-bootstrap-manual-run-record-2.md"
PROTOTYPE="$ROOT/scripts/ltor-prototype.sh"
EXEC_DOC="$ROOT/docs/private-alpha-tor-bootstrap-live-run-execution-scaffold.md"
CMD_DOC="$ROOT/docs/private-alpha-tor-bootstrap-live-run-command-scaffold.md"
PRIOR_RECORD="$ROOT/docs/private-alpha-tor-bootstrap-manual-run-record.md"

usage() {
  cat <<EOF
Usage: $0 [--help]

Validates the private-alpha Tor bootstrap manual run record 2 document and conservative
boundaries. CI-safe: no Tor launch, connect, control port, SOCKS probe, CEF launch, app open,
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

require_file "$DOC" "bootstrap manual run record 2 doc"
require_file "$PROTOTYPE" "ltor-prototype script"
require_file "$EXEC_DOC" "live-run execution scaffold doc"
require_file "$CMD_DOC" "live-run command scaffold doc"
require_file "$PRIOR_RECORD" "prior manual run record doc"

doc_content="$(cat "$DOC")"
prototype_content="$(cat "$PROTOTYPE")"

echo "==> L.T.O.R private-alpha Tor bootstrap manual run record 2"
echo "Repository: $ROOT"
echo

require_heading "$doc_content" "# L.T.O.R Private-Alpha Tor Bootstrap Manual Run Record 2"
require_heading "$doc_content" "## Status: Manual Run EXECUTED — Result INCONCLUSIVE; Tor Bootstrap NOT CONFIRMED"
require_heading "$doc_content" "## Operator Preflight (Performed)"
require_heading "$doc_content" "## Exact Commands Used"
require_heading "$doc_content" "## Plan Result"
require_heading "$doc_content" "## Execute Result"
require_heading "$doc_content" "## Shutdown / Cleanup Result"
require_heading "$doc_content" "## Follow-Up Branch"
require_heading "$doc_content" "## Public Release Remains Blocked"

for phrase in \
  "private alpha" \
  "experimental" \
  "not a public release" \
  "does not guarantee anonymity" \
  "not production ready" \
  "Manual validation required" \
  "INCONCLUSIVE" \
  "inconclusive" \
  "inconclusive_no_output" \
  "NOT CONFIRMED" \
  "NOT USED" \
  "NOT LAUNCHED" \
  "NOT PERFORMED" \
  "NOT PROBED" \
  "NOT RUN" \
  "GATED" \
  "BLOCKED" \
  "--manual-bootstrap-plan" \
  "--manual-bootstrap-run" \
  "ltor-tor-bootstrap-manual-run" \
  "LTOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_ENABLE" \
  "LTOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_ATTEMPT" \
  "live_run_command_planned" \
  "daemon_start_attempted" \
  "feature/private-alpha-tor-bootstrap-observe-failure-record"
do
  require_pattern_in "$doc_content" "$phrase" "doc wording: $phrase"
done

require_pattern_in "$doc_content" "private-alpha-tor-bootstrap-manual-run-record-2-check" "doc check command"
require_pattern_in "$prototype_content" "private-alpha-tor-bootstrap-manual-run-record-2-check" "prototype check command"

require_pattern_in "$doc_content" "Raw Tor direct / ad-hoc shell daemon start: avoided" "raw Tor avoided"
require_pattern_in "$doc_content" "observation bound" "observation bound noted"

for forbidden in \
  "guaranteed anonymous" \
  "guarantees anonymity" \
  "production ready release" \
  "public release ready" \
  "bootstrap confirmed" \
  "socks readiness confirmed" \
  "browsing confirmed" \
  "pass_limited_bootstrap_observed"
do
  require_pattern_absent_in "$doc_content" "$forbidden" "doc overclaim guard: $forbidden"
done

echo
echo "OK: private-alpha Tor bootstrap manual run record 2 validated (CI-safe; doc/check only; public release remains BLOCKED)."
