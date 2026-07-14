#!/bin/sh
# CI-safe validator for docs/private-alpha-tor-bootstrap-manual-run-record.md.
# Doc-check only. No Tor launch, connect, control port, SOCKS probe, CEF launch, app open,
# network tests, signing, notarization, packaging, publishing, downloading, or release actions.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
DOC="$ROOT/docs/private-alpha-tor-bootstrap-manual-run-record.md"
PROTOTYPE="$ROOT/scripts/ltor-prototype.sh"
LIVE_ENABLE_DOC="$ROOT/docs/private-alpha-tor-bootstrap-live-enable-scaffold.md"
MANUAL_PLAN_DOC="$ROOT/docs/private-alpha-tor-bootstrap-harness-manual-run-plan.md"
HARNESS_DOC="$ROOT/docs/private-alpha-tor-bootstrap-attempt-harness-scaffold.md"

usage() {
  cat <<EOF
Usage: $0 [--help]

Validates the private-alpha Tor bootstrap manual run record document and conservative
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

require_file "$DOC" "bootstrap manual run record doc"
require_file "$PROTOTYPE" "ltor-prototype script"
require_file "$LIVE_ENABLE_DOC" "live-enable scaffold doc"
require_file "$MANUAL_PLAN_DOC" "harness manual run plan doc"
require_file "$HARNESS_DOC" "bootstrap attempt harness scaffold doc"

doc_content="$(cat "$DOC")"
prototype_content="$(cat "$PROTOTYPE")"

echo "==> L.T.O.R private-alpha Tor bootstrap manual run record"
echo "Repository: $ROOT"
echo

require_heading "$doc_content" "# L.T.O.R Private-Alpha Tor Bootstrap Manual Run Record"
require_heading "$doc_content" "## Status: Manual Run BLOCKED BY MISSING LIVE BOOTSTRAP RUN IMPLEMENTATION; Tor Bootstrap NOT CONFIRMED"
require_heading "$doc_content" "## Operator Preflight (Performed)"
require_heading "$doc_content" "## Command Inventory (Why Live Bootstrap Was Not Run)"
require_heading "$doc_content" "## Attempt Decision"
require_heading "$doc_content" "## Follow-Up Branch"
require_heading "$doc_content" "## Public Release Remains Blocked"

for phrase in \
  "private alpha" \
  "experimental" \
  "not a public release" \
  "does not guarantee anonymity" \
  "not production ready" \
  "Manual validation required" \
  "BLOCKED BY MISSING LIVE BOOTSTRAP RUN IMPLEMENTATION" \
  "FAIL BLOCKED" \
  "NOT CONFIRMED" \
  "NOT USED" \
  "NOT LAUNCHED" \
  "NOT PERFORMED" \
  "NOT PROBED" \
  "NOT RUN" \
  "LIMITED CONFIRMED" \
  "GATED" \
  "BLOCKED" \
  "docs/check-only" \
  "tor --version" \
  "LTOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_ENABLE" \
  "LTOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_ATTEMPT" \
  "LTOR_RUN_TOR_RUNTIME_TESTS" \
  "Raw Tor" \
  "feature/private-alpha-tor-bootstrap-live-run-command-scaffold"
do
  require_pattern_in "$doc_content" "$phrase" "doc wording: $phrase"
done

require_pattern_in "$doc_content" "private-alpha-tor-bootstrap-manual-run-record-check" "doc check command"
require_pattern_in "$prototype_content" "private-alpha-tor-bootstrap-manual-run-record-check" "prototype check command"

require_pattern_in "$doc_content" "2082218" "recorded commit sha"
require_pattern_in "$doc_content" "ltor-tor-manual-live-spawn" "inspected live spawn binary"
require_pattern_in "$doc_content" "does not start the Tor daemon" "daemon not started by version harness"

for forbidden in \
  "guaranteed anonymous" \
  "guarantees anonymity" \
  "production ready release" \
  "public release ready" \
  "bootstrap confirmed" \
  "LIMITED OBSERVED" \
  "socks readiness confirmed" \
  "browsing confirmed" \
  "daemon start was attempted: yes" \
  "Raw Tor direct command used"
do
  require_pattern_absent_in "$doc_content" "$forbidden" "doc overclaim guard: $forbidden"
done

if git -C "$ROOT" ls-files | grep -Eiq '(^|/)tor-real$|(^|/)tor\.exe$|/tor-browser/|third_party_local/tor/'; then
  echo "error: tracked Tor binary files detected in git index" >&2
  exit 1
fi

if git -C "$ROOT" ls-files | grep -Eiq 'libcef\.(dylib|so|dll)$|Chromium Embedded Framework|cef_binary_.*/Release/'; then
  echo "error: tracked CEF SDK binary files detected in git index" >&2
  exit 1
fi

echo "OK: private-alpha Tor bootstrap manual run record validated (CI-safe; doc/check only; public release remains BLOCKED)."
