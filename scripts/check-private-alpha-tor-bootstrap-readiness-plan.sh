#!/bin/sh
# CI-safe validator for docs/private-alpha-tor-bootstrap-readiness-plan.md.
# Doc-check only. No Tor launch, connect, control port, SOCKS probe, CEF launch, app open,
# network tests, signing, notarization, packaging, publishing, downloading, or release actions.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
DOC="$ROOT/docs/private-alpha-tor-bootstrap-readiness-plan.md"
PROTOTYPE="$ROOT/scripts/ltor-prototype.sh"
MIN_SUCCESS_DOC="$ROOT/docs/private-alpha-tor-launch-minimal-success-record.md"
LIVE_ATTEMPT_DOC="$ROOT/docs/private-alpha-tor-launch-live-attempt-record.md"
TOR_RUNTIME_DOC="$ROOT/docs/tor-runtime.md"
CEF_ENFORCEMENT_DOC="$ROOT/docs/cef-enforcement-plan.md"

usage() {
  cat <<EOF
Usage: $0 [--help]

Validates the private-alpha Tor bootstrap readiness plan document and conservative boundaries.
CI-safe: no Tor launch, connect, control port, SOCKS probe, CEF launch, app open, network,
signing, notarization, packaging, publishing, download, or release.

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

require_file "$DOC" "bootstrap readiness plan doc"
require_file "$PROTOTYPE" "ltor-prototype script"
require_file "$MIN_SUCCESS_DOC" "minimal success record doc"
require_file "$LIVE_ATTEMPT_DOC" "live attempt record doc"
require_file "$TOR_RUNTIME_DOC" "tor runtime doc"
require_file "$CEF_ENFORCEMENT_DOC" "cef enforcement plan doc"

doc_content="$(cat "$DOC")"
prototype_content="$(cat "$PROTOTYPE")"

echo "==> L.T.O.R private-alpha Tor bootstrap readiness plan"
echo "Repository: $ROOT"
echo

require_heading "$doc_content" "# L.T.O.R Private-Alpha Tor Bootstrap Readiness Plan"
require_heading "$doc_content" "## Status: Bootstrap Readiness PLAN Only; Bootstrap NOT CONFIRMED"
require_heading "$doc_content" "## Upstream Context (Already Confirmed Narrowly)"
require_heading "$doc_content" "## What “Bootstrap Readiness” Means (Private Alpha)"
require_heading "$doc_content" "## Safest Next Tor Runtime Step After Minimal Spawn"
require_heading "$doc_content" "## How Bootstrap Should Be Observed (Decision)"
require_heading "$doc_content" "## Future Bootstrap Attempt Gates (Proposed)"
require_heading "$doc_content" "## Future Success Evidence (Proposed)"
require_heading "$doc_content" "## Pass / Fail / Stop Criteria"
require_heading "$doc_content" "## Logs / Evidence Required In A Future Branch"
require_heading "$doc_content" "## Cleanup / Shutdown Requirements"
require_heading "$doc_content" "## What Must Remain Blocked"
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
  "LIMITED CONFIRMED" \
  "NOT CONFIRMED" \
  "NOT USED" \
  "NOT LAUNCHED" \
  "NOT PERFORMED" \
  "NOT PROBED" \
  "GATED" \
  "BLOCKED" \
  "tor --version" \
  "LTOR_RUN_TOR_RUNTIME_TESTS" \
  "LTOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTE" \
  "LTOR_PRIVATE_ALPHA_MANUAL_VALIDATION_ACKNOWLEDGED" \
  "LTOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_ATTEMPT" \
  "LTOR_TOR_BINARY" \
  "LTOR_TOR_DATA_DIR" \
  "LTOR_TOR_SOCKS_HOST" \
  "LTOR_TOR_SOCKS_PORT" \
  "LTOR_TOR_CONTROL_PORT" \
  "LTOR_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS" \
  "PRIMARY" \
  "DISABLED BY DEFAULT" \
  "DEFERRED" \
  "feature/private-alpha-tor-daemon-lifecycle-scaffold" \
  "feature/private-alpha-tor-bootstrap-manual-attempt-plan"
do
  require_pattern_in "$doc_content" "$phrase" "doc wording: $phrase"
done

for reference in \
  "private-alpha-tor-launch-minimal-success-record.md" \
  "private-alpha-tor-launch-live-attempt-record.md" \
  "tor-runtime-private-alpha-live-bootstrap-readiness.md" \
  "tor-runtime.md" \
  "cef-enforcement-plan.md"
do
  require_pattern_in "$doc_content" "$reference" "doc upstream reference: $reference"
done

require_pattern_in "$doc_content" "private-alpha-tor-bootstrap-readiness-plan-check" "doc check command"
require_pattern_in "$prototype_content" "private-alpha-tor-bootstrap-readiness-plan-check" "prototype check command"

for forbidden in \
  "guaranteed anonymous" \
  "guarantees anonymity" \
  "production ready release" \
  "public release ready" \
  "bootstrap confirmed" \
  "browsing confirmed" \
  "socks readiness confirmed" \
  "traffic routed through tor confirmed" \
  "daemon lifecycle confirmed" \
  "fully confirmed browser"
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

echo "OK: private-alpha Tor bootstrap readiness plan validated (CI-safe; doc/check only; public release remains BLOCKED)."
