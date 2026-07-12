#!/bin/sh
# CI-safe validator for docs/private-alpha-usage.md.
# Doc-check only. This script performs no network tests, Tor launch, CEF launch, signing,
# notarization, packaging, resource fetch, or release actions.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
DOC="$ROOT/docs/private-alpha-usage.md"
PROTOTYPE="$ROOT/scripts/ltor-prototype.sh"
CEF_ENFORCEMENT_DOC="$ROOT/docs/cef-enforcement-plan.md"
LOCAL_VALIDATION_DOC="$ROOT/docs/local-alpha-runtime-validation.md"
LOCAL_PACKAGE_DOC="$ROOT/docs/private-alpha-local-package-manual-validation.md"

usage() {
  cat <<EOF
Usage: $0 [--help]

Validates private-alpha usage documentation and conservative safety boundaries.
CI-safe: no Tor, CEF, network, signing, notarization, packaging, or release actions.

See $DOC
EOF
}

if [ "${1:-}" = "--help" ] || [ "${1:-}" = "-h" ]; then
  usage
  exit 0
fi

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
  if ! printf '%s' "$content" | grep -qi "$pattern"; then
    echo "error: missing required content ($label): $pattern" >&2
    exit 1
  fi
}

require_pattern_absent_in() {
  content="$1"
  pattern="$2"
  label="$3"
  if printf '%s' "$content" | grep -qi "$pattern"; then
    echo "error: forbidden content ($label): $pattern" >&2
    exit 1
  fi
}

require_file "$DOC" "private-alpha usage doc"
require_file "$PROTOTYPE" "ltor-prototype script"

doc_content="$(cat "$DOC")"
prototype_content="$(cat "$PROTOTYPE")"
cef_enforcement_content="$(cat "$CEF_ENFORCEMENT_DOC")"
local_validation_content="$(cat "$LOCAL_VALIDATION_DOC")"
local_package_content="$(cat "$LOCAL_PACKAGE_DOC")"

echo "==> L.T.O.R private-alpha usage docs check"
echo "Repository: $ROOT"
echo

require_heading "$doc_content" "# L.T.O.R Private-Alpha Usage Guide" "private-alpha-usage.md"
require_heading "$doc_content" "## Status: Private Alpha Only" "private-alpha-usage.md"
require_heading "$doc_content" "## Prerequisites" "private-alpha-usage.md"
require_heading "$doc_content" "## Local-Only Manual Validation Sequence" "private-alpha-usage.md"
require_heading "$doc_content" "## Developer-Supplied Tor Requirement" "private-alpha-usage.md"
require_heading "$doc_content" "## External CEF SDK Requirement" "private-alpha-usage.md"
require_heading "$doc_content" "## Running Existing Check Commands" "private-alpha-usage.md"
require_heading "$doc_content" "## Manual Browsing Smoke-Test Notes" "private-alpha-usage.md"
require_heading "$doc_content" "## Manual Leak-Review Notes" "private-alpha-usage.md"
require_heading "$doc_content" "## Known Limitations" "private-alpha-usage.md"
require_heading "$doc_content" "## Safety Boundaries" "private-alpha-usage.md"
require_heading "$doc_content" "## What Is Explicitly Not Guaranteed" "private-alpha-usage.md"
require_heading "$doc_content" "## What Is Not Included in This Branch" "private-alpha-usage.md"
require_heading "$doc_content" "## Public Release Blockers" "private-alpha-usage.md"
require_heading "$doc_content" "## Next Steps" "private-alpha-usage.md"

for safe_phrase in \
  "private alpha" \
  "experimental" \
  "not a public release" \
  "does not guarantee anonymity" \
  "not production ready" \
  "not intended for high-risk browsing" \
  "Manual validation required" \
  "developer-supplied" \
  "not bundled" \
  "external" \
  "no signing" \
  "notarization" \
  "GitHub release automation" \
  "manual/out-of-band" \
  "gated and fail-closed" \
  "Clearnet fallback" \
  "denied" \
  "proxy bypass" \
  "public release remains not ready"
do
  require_pattern_in "$doc_content" "$safe_phrase" "doc safe wording: $safe_phrase"
done

for reference in \
  "private-alpha-tor-runtime-safety-review.md" \
  "macos-private-alpha-tor-enabled-package.md" \
  "private-alpha-local-package-manual-validation.md" \
  "private-alpha-network-leak-manual-validation.md" \
  "private-alpha-tor-browsing-smoke-test.md" \
  "local-alpha-runtime-validation.md" \
  "local-macos-alpha-package.md"
do
  require_pattern_in "$doc_content" "$reference" "doc upstream reference: $reference"
done

for check_cmd in \
  "private-alpha-usage-docs-check" \
  "private-alpha-tor-runtime-safety-review-check" \
  "macos-private-alpha-tor-enabled-package-check" \
  "private-alpha-local-package-manual-validation-check"
do
  require_pattern_in "$doc_content" "$check_cmd" "doc check command: $check_cmd"
done

require_pattern_in "$prototype_content" "private-alpha-usage-docs-check" "prototype check command"
require_pattern_in "$cef_enforcement_content" "private-alpha-usage.md" "cef enforcement cross-reference"
require_pattern_in "$local_validation_content" "private-alpha-usage.md" "local alpha validation cross-reference"
require_pattern_in "$local_package_content" "private-alpha-usage.md" "local package manual validation cross-reference"

# Conservative overclaim guardrails
for forbidden in \
  "guaranteed anonymous" \
  "guarantees anonymity" \
  "production ready release" \
  "public release ready" \
  "safe for high-risk" \
  "military-grade" \
  "untraceable"
do
  require_pattern_absent_in "$doc_content" "$forbidden" "doc overclaim guard: $forbidden"
done

echo "OK: private-alpha usage documentation validated (CI-safe; doc-check only)."
