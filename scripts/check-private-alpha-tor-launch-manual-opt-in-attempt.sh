#!/bin/sh
# CI-safe validator for docs/private-alpha-tor-launch-manual-opt-in-attempt.md.
# Doc-check only. No Tor launch, connect, control port, SOCKS probe, CEF launch, app open,
# network tests, signing, notarization, packaging, publishing, downloading, or release actions.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
DOC="$ROOT/docs/private-alpha-tor-launch-manual-opt-in-attempt.md"
PROTOTYPE="$ROOT/scripts/ltor-prototype.sh"
PLAN_DOC="$ROOT/docs/private-alpha-tor-launch-manual-opt-in-plan.md"
READINESS_DOC="$ROOT/docs/private-alpha-tor-launch-readiness-review.md"
TOR_RUNTIME_DOC="$ROOT/docs/tor-runtime.md"
RUN_SCRIPT="$ROOT/scripts/run-local-tor-demo.sh"
TOR_CRATE_RUNTIME="$ROOT/crates/ltor-tor/src/runtime.rs"
EXEC_OPT_IN="$ROOT/crates/ltor-tor/src/private_alpha_live_spawn_execution_opt_in.rs"

usage() {
  cat <<EOF
Usage: $0 [--help]

Validates the private-alpha Tor launch manual opt-in attempt record and conservative safety
boundaries. CI-safe: no Tor launch, connect, control port, SOCKS probe, CEF launch, app open,
network, signing, notarization, packaging, publishing, download, or release actions.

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
  doc_label="$3"
  if ! printf '%s' "$content" | grep -q "^$heading$"; then
    echo "error: $doc_label missing required heading: $heading" >&2
    exit 1
  fi
}

require_pattern_in() {
  content="$1"
  pattern="$2"
  label="$3"
  if ! printf '%s' "$content" | grep -qi -e "$pattern"; then
    echo "error: missing required content ($label): $pattern" >&2
    exit 1
  fi
}

require_pattern_absent_in() {
  content="$1"
  pattern="$2"
  label="$3"
  if printf '%s' "$content" | grep -qi -e "$pattern"; then
    echo "error: forbidden content ($label): $pattern" >&2
    exit 1
  fi
}

require_file "$DOC" "tor launch manual opt-in attempt doc"
require_file "$PROTOTYPE" "ltor-prototype script"
require_file "$PLAN_DOC" "tor launch manual opt-in plan doc"
require_file "$READINESS_DOC" "tor launch readiness review doc"
require_file "$TOR_RUNTIME_DOC" "tor runtime doc"
require_file "$RUN_SCRIPT" "run-local-tor-demo script"
require_file "$TOR_CRATE_RUNTIME" "ltor-tor runtime.rs"
require_file "$EXEC_OPT_IN" "live spawn execution opt-in rs"

doc_content="$(cat "$DOC")"
prototype_content="$(cat "$PROTOTYPE")"
run_script_content="$(cat "$RUN_SCRIPT")"
runtime_rs_content="$(cat "$TOR_CRATE_RUNTIME")"
exec_opt_in_content="$(cat "$EXEC_OPT_IN")"

echo "==> L.T.O.R private-alpha Tor launch manual opt-in attempt"
echo "Repository: $ROOT"
echo

require_heading "$doc_content" "# L.T.O.R Private-Alpha Tor Launch Manual Opt-In Attempt" "attempt record"
require_heading "$doc_content" "## Status: BLOCKED BY EXECUTION BOUNDARY (Tor Launch NOT ATTEMPTED)" "attempt record"
require_heading "$doc_content" "## Environment Used (Preflight Only)" "attempt record"
require_heading "$doc_content" "## Preflight Checks (All Passed)" "attempt record"
require_heading "$doc_content" "## Live Command Assessment" "attempt record"
require_heading "$doc_content" "## Why Launch Was BLOCKED (Not Attempted)" "attempt record"
require_heading "$doc_content" "## Exact Command Attempted" "attempt record"
require_heading "$doc_content" "## Safety Confirmations" "attempt record"
require_heading "$doc_content" "## What This Record Does Not Confirm" "attempt record"
require_heading "$doc_content" "## Follow-Up Branch" "attempt record"
require_heading "$doc_content" "## Public Release Remains Blocked" "attempt record"

for safe_phrase in \
  "private alpha" \
  "experimental" \
  "not a public release" \
  "public release remains not ready" \
  "does not guarantee anonymity" \
  "not production ready" \
  "Manual validation required" \
  "BLOCKED BY EXECUTION BOUNDARY" \
  "NOT ATTEMPTED" \
  "NOT CONFIRMED" \
  "NOT PERFORMED" \
  "NOT LAUNCHED" \
  "NOT CLAIMED" \
  "NOT RUN" \
  "GATED" \
  "BLOCKED" \
  "LIMITED CONFIRMED" \
  "LTOR_RUN_TOR_RUNTIME_TESTS" \
  "LTOR_TOR_BINARY" \
  "tor_spawn_enabled: false" \
  "execution_blocked: true" \
  "Tor is never spawned" \
  "No live manual command" \
  "feature/private-alpha-tor-launch-opt-in-gate-hardening" \
  "feature/private-alpha-tor-launch-attempt-result-record" \
  "feature/private-alpha-tor-launch-success-record"
do
  require_pattern_in "$doc_content" "$safe_phrase" "doc safe wording: $safe_phrase"
done

for reference in \
  "private-alpha-tor-launch-manual-opt-in-plan.md" \
  "private-alpha-tor-launch-readiness-review.md" \
  "private-alpha-local-first-window-confirmation-summary.md" \
  "tor-runtime.md"
do
  require_pattern_in "$doc_content" "$reference" "doc upstream reference: $reference"
done

for check_cmd in \
  "private-alpha-tor-launch-manual-opt-in-attempt-check" \
  "private-alpha-tor-launch-manual-opt-in-plan-check"
do
  require_pattern_in "$doc_content" "$check_cmd" "doc check command: $check_cmd"
done

require_pattern_in "$prototype_content" "private-alpha-tor-launch-manual-opt-in-attempt-check" "prototype check command"

# run-local-tor-demo must not advertise a live spawn mode.
require_pattern_in "$run_script_content" "Tor is never spawned" "run script never spawn statement"
require_pattern_absent_in "$run_script_content" "--launch" "run script no --launch mode"

# Scaffold invariants unchanged.
require_pattern_in "$runtime_rs_content" "pub fn tor_spawn_enabled()" "runtime tor_spawn_enabled fn"
require_pattern_in "$exec_opt_in_content" "execution_blocked: true" "execution boundary blocked"

for forbidden in \
  "guaranteed anonymous" \
  "guarantees anonymity" \
  "production ready release" \
  "public release ready" \
  "tor confirmed successfully" \
  "browsing confirmed" \
  "traffic routed through tor confirmed" \
  "bootstrap confirmed" \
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

echo "OK: private-alpha Tor launch manual opt-in attempt record validated (CI-safe; doc-check only)."
