#!/bin/sh
# CI-safe validator for docs/private-alpha-tor-launch-manual-opt-in-plan.md.
# Doc-check only. No Tor launch, connect, control port, SOCKS probe, CEF launch, app open,
# network tests, signing, notarization, packaging, publishing, downloading, or release actions.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
DOC="$ROOT/docs/private-alpha-tor-launch-manual-opt-in-plan.md"
PROTOTYPE="$ROOT/scripts/ltor-prototype.sh"
READINESS_DOC="$ROOT/docs/private-alpha-tor-launch-readiness-review.md"
SUMMARY_DOC="$ROOT/docs/private-alpha-local-first-window-confirmation-summary.md"
TOR_RUNTIME_DOC="$ROOT/docs/tor-runtime.md"
CEF_ENFORCEMENT_DOC="$ROOT/docs/cef-enforcement-plan.md"
TOR_CRATE_RUNTIME="$ROOT/crates/ltor-tor/src/runtime.rs"

usage() {
  cat <<EOF
Usage: $0 [--help]

Validates the private-alpha Tor launch manual opt-in plan and conservative safety boundaries.
CI-safe: no Tor launch, connect, control port, SOCKS probe, CEF launch, app open, network,
signing, notarization, packaging, publishing, download, or release actions.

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

require_file "$DOC" "tor launch manual opt-in plan doc"
require_file "$PROTOTYPE" "ltor-prototype script"
require_file "$READINESS_DOC" "tor launch readiness review doc"
require_file "$SUMMARY_DOC" "local first-window confirmation summary doc"
require_file "$TOR_RUNTIME_DOC" "tor runtime doc"
require_file "$CEF_ENFORCEMENT_DOC" "cef enforcement plan doc"
require_file "$TOR_CRATE_RUNTIME" "ltor-tor runtime.rs"

doc_content="$(cat "$DOC")"
prototype_content="$(cat "$PROTOTYPE")"
runtime_rs_content="$(cat "$TOR_CRATE_RUNTIME")"

echo "==> L.T.O.R private-alpha Tor launch manual opt-in plan"
echo "Repository: $ROOT"
echo

require_heading "$doc_content" "# L.T.O.R Private-Alpha Tor Launch Manual Opt-In Plan" "opt-in plan"
require_heading "$doc_content" "## Status: Manual Opt-In Tor Launch Plan (No Launch Performed)" "opt-in plan"
require_heading "$doc_content" "## Prior Context" "opt-in plan"
require_heading "$doc_content" "## What This Branch Does Not Do" "opt-in plan"
require_heading "$doc_content" "## 1. Required Local Environment Variables (Future Attempt)" "opt-in plan"
require_heading "$doc_content" "## 2. Required Preflight Checks (Future Attempt)" "opt-in plan"
require_heading "$doc_content" "## 3. Expected Manual Launch Behavior (Future Attempt Branch Only)" "opt-in plan"
require_heading "$doc_content" "## 4. Pass/Fail Criteria (Future Attempt)" "opt-in plan"
require_heading "$doc_content" "## 5. Evidence to Record (Future Attempt Branch)" "opt-in plan"
require_heading "$doc_content" "## 6. Stop Conditions" "opt-in plan"
require_heading "$doc_content" "## 7. Future Branch Options" "opt-in plan"
require_heading "$doc_content" "## What This Plan Does Not Confirm" "opt-in plan"
require_heading "$doc_content" "## Follow-Up Branch" "opt-in plan"
require_heading "$doc_content" "## Public Release Remains Blocked" "opt-in plan"

for safe_phrase in \
  "private alpha" \
  "experimental" \
  "not a public release" \
  "public release remains not ready" \
  "does not guarantee anonymity" \
  "not production ready" \
  "not intended for high-risk browsing" \
  "Manual validation required" \
  "planning branch only" \
  "future branch only" \
  "LIMITED CONFIRMED" \
  "NOT ATTEMPTED" \
  "NOT CONFIRMED" \
  "NOT PERFORMED" \
  "NOT CLAIMED" \
  "GATED" \
  "BLOCKED" \
  "LTOR_RUN_TOR_RUNTIME_TESTS" \
  "LTOR_TOR_BINARY" \
  "LTOR_TOR_DATA_DIR" \
  "LTOR_TOR_SOCKS_HOST" \
  "LTOR_TOR_SOCKS_PORT" \
  "LTOR_TOR_CONTROL_PORT" \
  "LTOR_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS" \
  "direct_clearnet_fallback_allowed: false" \
  "proxy_bypass_allowed: false" \
  "execution_blocked" \
  "launch Tor, connect to Tor" \
  "probe SOCKS" \
  "apply CEF proxy settings live" \
  "Keychain" \
  "Deny it" \
  "feature/private-alpha-tor-launch-manual-opt-in-attempt" \
  "feature/private-alpha-tor-launch-opt-in-gate-hardening"
do
  require_pattern_in "$doc_content" "$safe_phrase" "doc safe wording: $safe_phrase"
done

for reference in \
  "private-alpha-tor-launch-readiness-review.md" \
  "private-alpha-local-first-window-confirmation-summary.md" \
  "tor-runtime.md" \
  "cef-enforcement-plan.md"
do
  require_pattern_in "$doc_content" "$reference" "doc upstream reference: $reference"
done

for check_cmd in \
  "private-alpha-tor-launch-manual-opt-in-plan-check" \
  "private-alpha-tor-launch-readiness-review-check"
do
  require_pattern_in "$doc_content" "$check_cmd" "doc check command: $check_cmd"
done

require_pattern_in "$prototype_content" "private-alpha-tor-launch-manual-opt-in-plan-check" "prototype check command"

# Scaffold invariant: tor_spawn_enabled remains hardwired false.
require_pattern_in "$runtime_rs_content" "pub fn tor_spawn_enabled()" "runtime tor_spawn_enabled fn"

for forbidden in \
  "guaranteed anonymous" \
  "guarantees anonymity" \
  "production ready release" \
  "public release ready" \
  "safe for high-risk" \
  "military-grade" \
  "untraceable" \
  "tor confirmed successfully" \
  "browsing confirmed" \
  "traffic routed through tor confirmed" \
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

echo "OK: private-alpha Tor launch manual opt-in plan validated (CI-safe; doc-check only)."
