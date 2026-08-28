#!/bin/sh
# CI-safe validator for docs/private-alpha-tor-bootstrap-observe-failure-record.md.
# Doc-check only. No Tor launch, connect, control port, SOCKS probe, CEF launch, app open,
# network tests, signing, notarization, packaging, publishing, downloading, or release actions.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
DOC="$ROOT/docs/private-alpha-tor-bootstrap-observe-failure-record.md"
PROTOTYPE="$ROOT/scripts/ltor-prototype.sh"
PRIOR_RECORD="$ROOT/docs/private-alpha-tor-bootstrap-manual-run-record-2.md"
EXEC_DOC="$ROOT/docs/private-alpha-tor-bootstrap-live-run-execution-scaffold.md"
CMD_DOC="$ROOT/docs/private-alpha-tor-bootstrap-live-run-command-scaffold.md"
TOR_RUNTIME="$ROOT/docs/tor-runtime.md"
README="$ROOT/README.md"
CHECKLIST="$ROOT/docs/alpha-hardening-checklist.md"

usage() {
  cat <<EOF
Usage: $0 [--help]

Validates the private-alpha Tor bootstrap observe-failure record document and conservative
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

require_file "$DOC" "bootstrap observe failure record doc"
require_file "$PROTOTYPE" "ltor-prototype script"
require_file "$PRIOR_RECORD" "prior manual run record 2 doc"
require_file "$EXEC_DOC" "live-run execution scaffold doc"
require_file "$CMD_DOC" "live-run command scaffold doc"
require_file "$TOR_RUNTIME" "tor-runtime doc"
require_file "$README" "README"
require_file "$CHECKLIST" "alpha hardening checklist"

doc_content="$(cat "$DOC")"
prototype_content="$(cat "$PROTOTYPE")"
readme_content="$(cat "$README")"
checklist_content="$(cat "$CHECKLIST")"
prior_content="$(cat "$PRIOR_RECORD")"
exec_content="$(cat "$EXEC_DOC")"
tor_runtime_content="$(cat "$TOR_RUNTIME")"

echo "==> L.T.O.R private-alpha Tor bootstrap observe failure record"
echo "Repository: $ROOT"
echo

require_heading "$doc_content" "# L.T.O.R Private-Alpha Tor Bootstrap Observe Failure Record"
require_heading "$doc_content" "## Status: Observe-Failure RECORDED — Result inconclusive_no_output; Tor Bootstrap NOT CONFIRMED"
require_heading "$doc_content" "## Previous Manual Run Outcome (Recap)"
require_heading "$doc_content" "## Observe-Failure Diagnosis Plan"
require_heading "$doc_content" "## Likely Causes of No Sanitized Output"
require_heading "$doc_content" "## Evidence Needed Before Another Live Attempt"
require_heading "$doc_content" "## Safest Next Branch to Fix Observation Without Touching CEF/Proxy/Browsing"
require_heading "$doc_content" "## What Remains NOT CONFIRMED / Blocked"
require_heading "$doc_content" "## Strict Safety"
require_heading "$doc_content" "## Follow-Up Branch"
require_heading "$doc_content" "## Public Release Remains Blocked"

for phrase in \
  "private alpha" \
  "experimental" \
  "not a public release" \
  "does not guarantee anonymity" \
  "not production ready" \
  "Manual validation required" \
  "docs/check-only" \
  "inconclusive_no_output" \
  "inconclusive" \
  "NOT CONFIRMED" \
  "no limited bootstrap observation was achieved" \
  "NOT USED" \
  "NOT LAUNCHED" \
  "NOT PERFORMED" \
  "NOT PROBED" \
  "NOT RUN" \
  "GATED" \
  "BLOCKED" \
  "private" \
  "feature/private-alpha-tor-bootstrap-manual-run-record-2" \
  "feature/private-alpha-tor-bootstrap-output-observation-fix" \
  "Tor wrote no output because stdout/stderr behavior differs" \
  "child process started but exited before capture attached" \
  "output pipes not configured correctly" \
  "Tor logging defaults may not emit bootstrap lines to captured streams" \
  "sanitizer/classifier dropped lines unexpectedly" \
  "observation window too short or process not retained correctly" \
  "harness did not surface PID/output fields" \
  "Evidence Needed Before Another Live Attempt" \
  "Do not run live Tor" \
  "Do not launch CEF" \
  "Do not apply CEF proxy" \
  "Do not browse" \
  "Do not query Tor control port" \
  "Do not probe SOCKS" \
  "Do not bypass macOS protections" \
  "repo remains private"
do
  require_pattern_in "$doc_content" "$phrase" "doc wording: $phrase"
done

require_pattern_in "$doc_content" "previous run outcome was \`inconclusive_no_output\`" "previous run outcome phrasing"
require_pattern_in "$doc_content" "Tor bootstrap remains NOT CONFIRMED" "tor bootstrap not confirmed phrasing"
require_pattern_in "$doc_content" "no limited bootstrap observation was achieved" "limited observation phrasing"
require_pattern_in "$doc_content" "control port was not used" "control port phrasing lower"
require_pattern_in "$doc_content" "SOCKS" "socks mention"
require_pattern_in "$doc_content" "CEF app was not launched" "cef app not launched phrasing"
require_pattern_in "$doc_content" "CEF proxy was not applied" "cef proxy phrasing"
require_pattern_in "$doc_content" "browsing/leak tests were not run" "browsing leak phrasing"
require_pattern_in "$doc_content" "external browsing remains gated/fail-closed" "external browsing gated phrasing"
require_pattern_in "$doc_content" "public release remains blocked" "public release blocked phrasing"
require_pattern_in "$doc_content" "Strict safety" "strict safety heading"

require_pattern_in "$doc_content" "private-alpha-tor-bootstrap-observe-failure-record-check" "doc check command"
require_pattern_in "$prototype_content" "private-alpha-tor-bootstrap-observe-failure-record-check" "prototype check command"

# Cross-reference guards
require_pattern_in "$readme_content" "private-alpha-tor-bootstrap-observe-failure-record.md" "readme cross-ref"
require_pattern_in "$checklist_content" "private-alpha-tor-bootstrap-observe-failure-record" "checklist cross-ref"
require_pattern_in "$prior_content" "private-alpha-tor-bootstrap-observe-failure-record.md" "prior record cross-ref"
require_pattern_in "$exec_content" "private-alpha-tor-bootstrap-observe-failure-record.md" "execution scaffold cross-ref"
require_pattern_in "$tor_runtime_content" "private-alpha-tor-bootstrap-observe-failure-record.md" "tor-runtime cross-ref"

for forbidden in \
  "guaranteed anonymous" \
  "guarantees anonymity" \
  "production ready release" \
  "public release ready" \
  "bootstrap confirmed" \
  "socks readiness confirmed" \
  "browsing confirmed" \
  "pass_limited_bootstrap_observed" \
  "anonymity confirmed" \
  "leak safety confirmed"
do
  require_pattern_absent_in "$doc_content" "$forbidden" "doc overclaim guard: $forbidden"
done

echo
echo "OK: private-alpha Tor bootstrap observe failure record validated (CI-safe; doc/check only; public release remains BLOCKED; repo remains private)."
