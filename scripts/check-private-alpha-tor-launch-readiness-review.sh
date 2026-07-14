#!/bin/sh
# CI-safe validator for docs/private-alpha-tor-launch-readiness-review.md.
# Doc-check only. No Tor launch, connect, control port, SOCKS probe, CEF launch, app open,
# network tests, signing, notarization, packaging, publishing, downloading, or release actions.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
DOC="$ROOT/docs/private-alpha-tor-launch-readiness-review.md"
PROTOTYPE="$ROOT/scripts/ltor-prototype.sh"
SUMMARY_DOC="$ROOT/docs/private-alpha-local-first-window-confirmation-summary.md"
TOR_RUNTIME_DOC="$ROOT/docs/tor-runtime.md"
CEF_ENFORCEMENT_DOC="$ROOT/docs/cef-enforcement-plan.md"
LOCAL_ALPHA_DOC="$ROOT/docs/local-alpha-runtime-validation.md"
TOR_CRATE_RUNTIME="$ROOT/crates/ltor-tor/src/runtime.rs"

usage() {
  cat <<EOF
Usage: $0 [--help]

Validates the private-alpha Tor launch readiness review and conservative safety boundaries.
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

require_file "$DOC" "tor launch readiness review doc"
require_file "$PROTOTYPE" "ltor-prototype script"
require_file "$SUMMARY_DOC" "local first-window confirmation summary doc"
require_file "$TOR_RUNTIME_DOC" "tor runtime doc"
require_file "$CEF_ENFORCEMENT_DOC" "cef enforcement plan doc"
require_file "$LOCAL_ALPHA_DOC" "local alpha runtime validation doc"
require_file "$TOR_CRATE_RUNTIME" "ltor-tor runtime.rs"

doc_content="$(cat "$DOC")"
prototype_content="$(cat "$PROTOTYPE")"
runtime_rs_content="$(cat "$TOR_CRATE_RUNTIME")"

echo "==> L.T.O.R private-alpha Tor launch readiness review"
echo "Repository: $ROOT"
echo

require_heading "$doc_content" "# L.T.O.R Private-Alpha Tor Launch Readiness Review" "readiness review"
require_heading "$doc_content" "## Status: Tor Launch Readiness Review (No Launch Performed)" "readiness review"
require_heading "$doc_content" "## Prior Context" "readiness review"
require_heading "$doc_content" "## What This Review Answers" "readiness review"
require_heading "$doc_content" "## Review Area 1: Tor Runtime Scaffold (\`crates/ltor-tor\`)" "readiness review"
require_heading "$doc_content" "## Review Area 2: CEF Tor Proxy Scaffolds" "readiness review"
require_heading "$doc_content" "## Review Area 3: Key Documentation Cross-Check" "readiness review"
require_heading "$doc_content" "## Review Area 4: Manual Prerequisite State" "readiness review"
require_heading "$doc_content" "## Explicit Opt-In Gates Before Any Live Tor Launch" "readiness review"
require_heading "$doc_content" "## Missing Evidence (Still Required Before Tor Works Claims)" "readiness review"
require_heading "$doc_content" "## What Must Remain Fail-Closed" "readiness review"
require_heading "$doc_content" "## Validation Allowed Without Launching Tor" "readiness review"
require_heading "$doc_content" "## Readiness Conclusion" "readiness review"
require_heading "$doc_content" "## What This Review Does Not Do / Does Not Confirm" "readiness review"
require_heading "$doc_content" "## Stop / Fail-Closed Conditions" "readiness review"
require_heading "$doc_content" "## Follow-Up Branch" "readiness review"
require_heading "$doc_content" "## Public Release Remains Blocked" "readiness review"

for safe_phrase in \
  "private alpha" \
  "experimental" \
  "not a public release" \
  "public release remains not ready" \
  "does not guarantee anonymity" \
  "not production ready" \
  "not intended for high-risk browsing" \
  "Manual validation required" \
  "readiness review only" \
  "LIMITED CONFIRMED" \
  "NOT ATTEMPTED" \
  "NOT CONFIRMED" \
  "NOT PERFORMED" \
  "GATED" \
  "BLOCKED" \
  "READY FOR REVIEW" \
  "READY FOR EXPLICIT OPT-IN PLANNING" \
  "NOT READY FOR PUBLIC RELEASE" \
  "LTOR_TOR_BINARY" \
  "LTOR_RUN_TOR_RUNTIME_TESTS" \
  "tor_spawn_enabled" \
  "execution_blocked" \
  "direct_clearnet_fallback_allowed: false" \
  "proxy_bypass_allowed: false" \
  "cef_proxy_apply_performed: false" \
  "Browsing locked" \
  "does not mean Tor works" \
  "feature/private-alpha-tor-launch-manual-opt-in-plan" \
  "feature/private-alpha-tor-launch-readiness-blockers"
do
  require_pattern_in "$doc_content" "$safe_phrase" "doc safe wording: $safe_phrase"
done

for reference in \
  "private-alpha-local-first-window-confirmation-summary.md" \
  "tor-runtime.md" \
  "cef-enforcement-plan.md" \
  "local-alpha-runtime-validation.md" \
  "private-alpha-local-app-confirmation.md"
do
  require_pattern_in "$doc_content" "$reference" "doc upstream reference: $reference"
done

for check_cmd in \
  "private-alpha-tor-launch-readiness-review-check" \
  "private-alpha-local-first-window-confirmation-summary-check"
do
  require_pattern_in "$doc_content" "$check_cmd" "doc check command: $check_cmd"
done

require_pattern_in "$prototype_content" "private-alpha-tor-launch-readiness-review-check" "prototype check command"

# Scaffold invariants: tor_spawn_enabled must remain hardwired false in runtime.rs.
require_pattern_in "$runtime_rs_content" "pub fn tor_spawn_enabled()" "runtime tor_spawn_enabled fn"
require_pattern_in "$runtime_rs_content" "false" "runtime tor_spawn_enabled returns false"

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

echo "OK: private-alpha Tor launch readiness review validated (CI-safe; doc-check only)."
