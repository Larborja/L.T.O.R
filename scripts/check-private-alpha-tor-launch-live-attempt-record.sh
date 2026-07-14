#!/bin/sh
# CI-safe validator for docs/private-alpha-tor-launch-live-attempt-record.md.
# Doc-check only. No Tor launch, connect, control port, SOCKS probe, CEF launch, app open,
# network tests, signing, notarization, packaging, publishing, downloading, or release actions.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
DOC="$ROOT/docs/private-alpha-tor-launch-live-attempt-record.md"
PROTOTYPE="$ROOT/scripts/ltor-prototype.sh"
HARNESS_DOC="$ROOT/docs/private-alpha-tor-launch-gated-live-attempt.md"
RUN_SCRIPT="$ROOT/scripts/run-local-tor-demo.sh"

usage() {
  cat <<EOF
Usage: $0 [--help]

Validates the private-alpha Tor launch live attempt record document and conservative safety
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

require_file "$DOC" "live attempt record doc"
require_file "$PROTOTYPE" "ltor-prototype script"
require_file "$HARNESS_DOC" "gated live attempt harness doc"
require_file "$RUN_SCRIPT" "run-local-tor-demo script"

doc_content="$(cat "$DOC")"
prototype_content="$(cat "$PROTOTYPE")"
run_script_content="$(cat "$RUN_SCRIPT")"

echo "==> L.T.O.R private-alpha Tor launch live attempt record"
echo "Repository: $ROOT"
echo

require_heading "$doc_content" "# L.T.O.R Private-Alpha Tor Launch Live Attempt Record"
require_heading "$doc_content" "## Status: Minimal Live Spawn SUCCESS; Tor Bootstrap NOT CONFIRMED"
require_heading "$doc_content" "## Exact Env Vars Used"
require_heading "$doc_content" "## Preflight / Plan Dry-Run"
require_heading "$doc_content" "## Exact Live Command Used"
require_heading "$doc_content" "## Live Attempt Result (Harness Output)"
require_heading "$doc_content" "## Process / Output Evidence"
require_heading "$doc_content" "## Data Dir / Cleanup"
require_heading "$doc_content" "## What Remains NOT CONFIRMED"
require_heading "$doc_content" "## What This Branch Did Not Do"
require_heading "$doc_content" "## Follow-Up Branch"
require_heading "$doc_content" "## Public Release Remains Blocked"

for phrase in \
  "private alpha" \
  "experimental" \
  "not a public release" \
  "does not guarantee anonymity" \
  "not production ready" \
  "Manual validation required" \
  "Minimal Live Spawn SUCCESS" \
  "NOT CONFIRMED" \
  "NOT PERFORMED" \
  "NOT LAUNCHED" \
  "NOT CLAIMED" \
  "GATED" \
  "BLOCKED" \
  "tor --version" \
  "LTOR_RUN_TOR_RUNTIME_TESTS" \
  "LTOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTE" \
  "LTOR_PRIVATE_ALPHA_MANUAL_VALIDATION_ACKNOWLEDGED" \
  "LTOR_TOR_BINARY" \
  "LTOR_TOR_DATA_DIR" \
  "LTOR_TOR_SOCKS_HOST" \
  "LTOR_TOR_SOCKS_PORT" \
  "LTOR_TOR_CONTROL_PORT" \
  "LTOR_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS" \
  "--manual-live-spawn-plan" \
  "--manual-live-spawn" \
  "manual_private_alpha_spawn_performed" \
  "process_spawned: true" \
  "process_id_assigned: true" \
  "control_port_used: false" \
  "socks_port_probed: false" \
  "cef_proxy_apply_performed: false" \
  "external_browsing_unlocked: false" \
  "LTOR_TOR_DATA_DIR removed" \
  "feature/private-alpha-tor-launch-minimal-success-record" \
  "feature/private-alpha-tor-bootstrap-readiness-plan"
do
  require_pattern_in "$doc_content" "$phrase" "doc wording: $phrase"
done

for reference in \
  "private-alpha-tor-launch-gated-live-attempt.md" \
  "private-alpha-tor-launch-opt-in-gate-hardening.md" \
  "tor-runtime-private-alpha-live-spawn-execution-implementation.md" \
  "tor-runtime.md"
do
  require_pattern_in "$doc_content" "$reference" "doc upstream reference: $reference"
done

require_pattern_in "$doc_content" "private-alpha-tor-launch-live-attempt-record-check" "doc check command"
require_pattern_in "$prototype_content" "private-alpha-tor-launch-live-attempt-record-check" "prototype check command"
require_pattern_in "$run_script_content" "--manual-live-spawn" "run script still exposes live mode"

for forbidden in \
  "guaranteed anonymous" \
  "guarantees anonymity" \
  "production ready release" \
  "public release ready" \
  "bootstrap confirmed" \
  "browsing confirmed" \
  "traffic routed through tor confirmed" \
  "tor daemon started" \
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

echo "OK: private-alpha Tor launch live attempt record validated (CI-safe; doc/check only; public release remains BLOCKED)."
