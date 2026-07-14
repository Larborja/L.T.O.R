#!/bin/sh
# CI-safe validator for docs/private-alpha-tor-launch-minimal-success-record.md.
# Doc-check only. No Tor launch, connect, control port, SOCKS probe, CEF launch, app open,
# network tests, signing, notarization, packaging, publishing, downloading, or release actions.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
DOC="$ROOT/docs/private-alpha-tor-launch-minimal-success-record.md"
PROTOTYPE="$ROOT/scripts/ltor-prototype.sh"
LIVE_ATTEMPT_DOC="$ROOT/docs/private-alpha-tor-launch-live-attempt-record.md"
HARNESS_DOC="$ROOT/docs/private-alpha-tor-launch-gated-live-attempt.md"

usage() {
  cat <<EOF
Usage: $0 [--help]

Validates the private-alpha Tor launch minimal success record document and conservative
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

require_file "$DOC" "minimal success record doc"
require_file "$PROTOTYPE" "ltor-prototype script"
require_file "$LIVE_ATTEMPT_DOC" "live attempt record doc"
require_file "$HARNESS_DOC" "gated live attempt harness doc"

doc_content="$(cat "$DOC")"
prototype_content="$(cat "$PROTOTYPE")"

echo "==> L.T.O.R private-alpha Tor launch minimal success record"
echo "Repository: $ROOT"
echo

require_heading "$doc_content" "# L.T.O.R Private-Alpha Tor Launch Minimal Success Record"
require_heading "$doc_content" "## Status: Minimal Gated Live Spawn LIMITED CONFIRMED; Bootstrap NOT CONFIRMED"
require_heading "$doc_content" "## Upstream Evidence (Single Attempt)"
require_heading "$doc_content" "## What Was Confirmed (Narrow)"
require_heading "$doc_content" "## What Remains Unconfirmed"
require_heading "$doc_content" "## What This Branch Does Not Do"
require_heading "$doc_content" "## Next Gated Step"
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
  "NOT PROBED" \
  "NOT LAUNCHED" \
  "NOT PERFORMED" \
  "NOT CLAIMED" \
  "NOT RUN" \
  "GATED" \
  "BLOCKED" \
  "tor --version" \
  "process_spawned: true" \
  "process_id_assigned: true" \
  "control_port_used: false" \
  "socks_port_probed: false" \
  "cef_proxy_apply_performed: false" \
  "external_browsing_unlocked: false" \
  "--manual-live-spawn" \
  "feature/private-alpha-tor-bootstrap-readiness-plan" \
  "Tor bootstrap readiness planning"
do
  require_pattern_in "$doc_content" "$phrase" "doc wording: $phrase"
done

for reference in \
  "private-alpha-tor-launch-live-attempt-record.md" \
  "private-alpha-tor-launch-gated-live-attempt.md" \
  "private-alpha-tor-launch-opt-in-gate-hardening.md" \
  "private-alpha-tor-launch-manual-opt-in-plan.md" \
  "tor-runtime.md"
do
  require_pattern_in "$doc_content" "$reference" "doc upstream reference: $reference"
done

require_pattern_in "$doc_content" "private-alpha-tor-launch-minimal-success-record-check" "doc check command"
require_pattern_in "$prototype_content" "private-alpha-tor-launch-minimal-success-record-check" "prototype check command"

for forbidden in \
  "guaranteed anonymous" \
  "guarantees anonymity" \
  "production ready release" \
  "public release ready" \
  "bootstrap confirmed" \
  "browsing confirmed" \
  "socks readiness confirmed" \
  "traffic routed through tor confirmed" \
  "tor daemon confirmed" \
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

echo "OK: private-alpha Tor launch minimal success record validated (CI-safe; doc/check only; public release remains BLOCKED)."
