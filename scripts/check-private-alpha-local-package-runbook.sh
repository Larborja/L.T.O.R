#!/bin/sh
# CI-safe validator for docs/private-alpha-local-package-runbook.md.
# Doc-check only. This script performs no network tests, Tor launch, CEF launch, signing,
# notarization, packaging, publishing, resource fetch, or release actions.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
DOC="$ROOT/docs/private-alpha-local-package-runbook.md"
PROTOTYPE="$ROOT/scripts/ltor-prototype.sh"
CEF_ENFORCEMENT_DOC="$ROOT/docs/cef-enforcement-plan.md"
FINAL_REVIEW_DOC="$ROOT/docs/private-alpha-final-review-notes.md"
USAGE_DOC="$ROOT/docs/private-alpha-usage.md"
LOCAL_PACKAGE_DOC="$ROOT/docs/private-alpha-local-package-manual-validation.md"

usage() {
  cat <<EOF
Usage: $0 [--help]

Validates private-alpha local package runbook documentation and conservative safety boundaries.
CI-safe: no Tor, CEF, network, signing, notarization, packaging, publishing, or release actions.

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

require_file "$DOC" "private-alpha local package runbook doc"
require_file "$PROTOTYPE" "ltor-prototype script"

doc_content="$(cat "$DOC")"
prototype_content="$(cat "$PROTOTYPE")"
cef_enforcement_content="$(cat "$CEF_ENFORCEMENT_DOC")"
final_review_content="$(cat "$FINAL_REVIEW_DOC")"
usage_content="$(cat "$USAGE_DOC")"
local_package_content="$(cat "$LOCAL_PACKAGE_DOC")"

echo "==> L.T.O.R private-alpha local package runbook check"
echo "Repository: $ROOT"
echo

require_heading "$doc_content" "# L.T.O.R Private-Alpha Local Package Runbook" "private-alpha-local-package-runbook.md"
require_heading "$doc_content" "## Status: Local Private-Alpha Runbook Only" "private-alpha-local-package-runbook.md"
require_heading "$doc_content" "## Prerequisites" "private-alpha-local-package-runbook.md"
require_heading "$doc_content" "## Required Upstream Checks" "private-alpha-local-package-runbook.md"
require_heading "$doc_content" "## Required Local Inputs" "private-alpha-local-package-runbook.md"
require_heading "$doc_content" "## Developer-Supplied Tor Notes" "private-alpha-local-package-runbook.md"
require_heading "$doc_content" "## External CEF SDK Notes" "private-alpha-local-package-runbook.md"
require_heading "$doc_content" "## Local Package Preparation Checklist" "private-alpha-local-package-runbook.md"
require_heading "$doc_content" "## Local Validation Sequence" "private-alpha-local-package-runbook.md"
require_heading "$doc_content" "## Manual Tor Runtime Validation Notes" "private-alpha-local-package-runbook.md"
require_heading "$doc_content" "## Manual CEF / Private-Alpha Package Notes" "private-alpha-local-package-runbook.md"
require_heading "$doc_content" "## Manual Browsing Smoke-Test Notes" "private-alpha-local-package-runbook.md"
require_heading "$doc_content" "## Manual Leak-Review Notes" "private-alpha-local-package-runbook.md"
require_heading "$doc_content" "## Result Recording Template" "private-alpha-local-package-runbook.md"
require_heading "$doc_content" "## Stop Conditions / Fail-Closed Conditions" "private-alpha-local-package-runbook.md"
require_heading "$doc_content" "## What This Runbook Does Not Authorize" "private-alpha-local-package-runbook.md"
require_heading "$doc_content" "## Public Release Remains Blocked" "private-alpha-local-package-runbook.md"
require_heading "$doc_content" "## Next Recommended Branch" "private-alpha-local-package-runbook.md"

for safe_phrase in \
  "private alpha" \
  "experimental" \
  "local package runbook only" \
  "not a public release" \
  "public release remains not ready" \
  "does not guarantee anonymity" \
  "not production ready" \
  "not intended for high-risk browsing" \
  "Manual validation required" \
  "developer-supplied" \
  "not bundled" \
  "external" \
  "not added" \
  "notarization" \
  "GitHub release automation" \
  "third-party binary downloads" \
  "manual/out-of-band" \
  "gated and fail-closed" \
  "Clearnet fallback" \
  "denied" \
  "proxy bypass"
do
  require_pattern_in "$doc_content" "$safe_phrase" "doc safe wording: $safe_phrase"
done

for reference in \
  "private-alpha-final-review-notes.md" \
  "private-alpha-distribution-blockers.md" \
  "private-alpha-release-readiness-review.md" \
  "private-alpha-usage.md" \
  "private-alpha-local-package-manual-validation.md" \
  "macos-private-alpha-tor-enabled-package.md" \
  "private-alpha-tor-runtime-safety-review.md" \
  "private-alpha-network-leak-manual-validation.md" \
  "private-alpha-tor-browsing-smoke-test.md" \
  "local-macos-alpha-package.md" \
  "local-alpha-runtime-validation.md" \
  "macos-packaging-scaffold.md" \
  "tor-runtime.md"
do
  require_pattern_in "$doc_content" "$reference" "doc upstream reference: $reference"
done

for check_cmd in \
  "private-alpha-local-package-runbook-check" \
  "private-alpha-final-review-notes-check" \
  "private-alpha-distribution-blockers-check" \
  "private-alpha-release-readiness-review-check" \
  "private-alpha-usage-docs-check" \
  "private-alpha-tor-runtime-safety-review-check" \
  "macos-private-alpha-tor-enabled-package-check" \
  "private-alpha-local-package-manual-validation-check"
do
  require_pattern_in "$doc_content" "$check_cmd" "doc check command: $check_cmd"
done

require_pattern_in "$doc_content" "Result Recording Template" "result recording template section"
require_pattern_in "$doc_content" "Stop Conditions" "stop/fail-closed conditions section"
require_pattern_in "$doc_content" "feature/private-alpha-local-package-validation-results" "next branch name"
require_pattern_in "$prototype_content" "private-alpha-local-package-runbook-check" "prototype check command"
require_pattern_in "$cef_enforcement_content" "private-alpha-local-package-runbook.md" "cef enforcement cross-reference"
require_pattern_in "$final_review_content" "private-alpha-local-package-runbook.md" "final review cross-reference"
require_pattern_in "$usage_content" "private-alpha-local-package-runbook.md" "usage doc cross-reference"
require_pattern_in "$local_package_content" "private-alpha-local-package-runbook.md" "local package manual validation cross-reference"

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

echo "OK: private-alpha local package runbook documentation validated (CI-safe; doc-check only)."
