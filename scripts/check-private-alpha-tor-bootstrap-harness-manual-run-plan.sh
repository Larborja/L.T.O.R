#!/bin/sh
# CI-safe validator for docs/private-alpha-tor-bootstrap-harness-manual-run-plan.md.
# Doc-check only. No Tor launch, daemon start, connect, control port, SOCKS probe, CEF launch,
# network tests, signing, notarization, packaging, publishing, downloading, or release actions.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
DOC="$ROOT/docs/private-alpha-tor-bootstrap-harness-manual-run-plan.md"
PROTOTYPE="$ROOT/scripts/ltor-prototype.sh"
HARNESS_DOC="$ROOT/docs/private-alpha-tor-bootstrap-attempt-harness-scaffold.md"
SHUTDOWN_DOC="$ROOT/docs/private-alpha-tor-daemon-shutdown-cleanup-scaffold.md"
OUTPUT_DOC="$ROOT/docs/private-alpha-tor-bootstrap-output-capture-scaffold.md"
LIFECYCLE_DOC="$ROOT/docs/private-alpha-tor-daemon-lifecycle-scaffold.md"
MANUAL_ATTEMPT_DOC="$ROOT/docs/private-alpha-tor-bootstrap-manual-attempt-plan.md"
TOR_RUNTIME_DOC="$ROOT/docs/tor-runtime.md"

usage() {
  cat <<EOF
Usage: $0 [--help]

Validates the private-alpha Tor bootstrap harness manual run plan document and conservative
boundaries. CI-safe: no Tor launch, daemon start, connect, control port, SOCKS probe, CEF launch,
app open, network, signing, notarization, packaging, publishing, download, or release.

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

require_file "$DOC" "bootstrap harness manual run plan doc"
require_file "$PROTOTYPE" "ltor-prototype script"
require_file "$HARNESS_DOC" "bootstrap attempt harness scaffold doc"
require_file "$SHUTDOWN_DOC" "shutdown cleanup scaffold doc"
require_file "$OUTPUT_DOC" "output capture scaffold doc"
require_file "$LIFECYCLE_DOC" "daemon lifecycle scaffold doc"
require_file "$MANUAL_ATTEMPT_DOC" "bootstrap manual attempt plan doc"
require_file "$TOR_RUNTIME_DOC" "tor runtime doc"

doc_content="$(cat "$DOC")"
prototype_content="$(cat "$PROTOTYPE")"

echo "==> L.T.O.R private-alpha Tor bootstrap harness manual run plan"
echo "Repository: $ROOT"
echo

require_heading "$doc_content" "# L.T.O.R Private-Alpha Tor Bootstrap Harness Manual Run Plan"
require_heading "$doc_content" "## Status: Bootstrap Harness Manual Run PLANNED / NOT PERFORMED"
require_heading "$doc_content" "## Upstream Context"
require_heading "$doc_content" "## Exact Manual Run Scope"
require_heading "$doc_content" "## Exact Operator Preflight Checklist (Future Run)"
require_heading "$doc_content" "## Exact Future Env Gates"
require_heading "$doc_content" "## Exact Future Command Shape"
require_heading "$doc_content" "## Expected Harness Pre-Run State"
require_heading "$doc_content" "## Evidence That Must Be Recorded (Future Run Branch)"
require_heading "$doc_content" "## Future Bounded Observation Expectations"
require_heading "$doc_content" "## Future Shutdown / Cleanup Expectations"
require_heading "$doc_content" "## Pass / Fail / Inconclusive Categories"
require_heading "$doc_content" "## Stop Conditions"
require_heading "$doc_content" "## What Must Remain Blocked / Unconfirmed"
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
  "PLANNED / NOT PERFORMED" \
  "LIMITED CONFIRMED" \
  "NOT LIVE CONFIRMED" \
  "NOT LIVE ACTIVE" \
  "LIVE BLOCKED" \
  "NOT CONFIRMED" \
  "NOT USED" \
  "NOT LAUNCHED" \
  "NOT PERFORMED" \
  "GATED" \
  "BLOCKED" \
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
  "--DataDirectory" \
  "--SocksPort" \
  "127.0.0.1:9050" \
  "daemon_lifecycle_composed" \
  "output_capture_composed" \
  "shutdown_cleanup_composed" \
  "bootstrap_harness_planned_live_blocked" \
  "PASS LIMITED" \
  "FAIL BLOCKED" \
  "FAIL START" \
  "FAIL OBSERVE" \
  "FAIL SHUTDOWN" \
  "FAIL SAFETY" \
  "INCONCLUSIVE" \
  "feature/private-alpha-tor-bootstrap-live-enable-scaffold" \
  "feature/private-alpha-tor-bootstrap-attempt-harness-hardening" \
  "feature/private-alpha-tor-bootstrap-runbook-record-template"
do
  require_pattern_in "$doc_content" "$phrase" "doc wording: $phrase"
done

for reference in \
  "private-alpha-tor-bootstrap-attempt-harness-scaffold.md" \
  "private-alpha-tor-daemon-shutdown-cleanup-scaffold.md" \
  "private-alpha-tor-bootstrap-output-capture-scaffold.md" \
  "private-alpha-tor-daemon-lifecycle-scaffold.md" \
  "private-alpha-tor-bootstrap-manual-attempt-plan.md" \
  "tor-runtime.md"
do
  require_pattern_in "$doc_content" "$reference" "upstream reference: $reference"
done

require_pattern_in "$doc_content" "private-alpha-tor-bootstrap-harness-manual-run-plan-check" "doc check command"
require_pattern_in "$prototype_content" "private-alpha-tor-bootstrap-harness-manual-run-plan-check" "prototype check command"

for forbidden in \
  "guaranteed anonymous" \
  "guarantees anonymity" \
  "production ready release" \
  "public release ready" \
  "bootstrap confirmed" \
  "manual run performed" \
  "socks readiness confirmed" \
  "browsing confirmed"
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

echo "OK: private-alpha Tor bootstrap harness manual run plan validated (CI-safe; doc/check only; public release remains BLOCKED)."
