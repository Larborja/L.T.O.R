#!/bin/sh
# CI-safe validator for docs/private-alpha-distribution-blockers.md.
# Doc-check only. This script performs no network tests, Tor launch, CEF launch, signing,
# notarization, packaging, publishing, resource fetch, or release actions.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
DOC="$ROOT/docs/private-alpha-distribution-blockers.md"
PROTOTYPE="$ROOT/scripts/ltor-prototype.sh"
CEF_ENFORCEMENT_DOC="$ROOT/docs/cef-enforcement-plan.md"
RELEASE_READINESS_DOC="$ROOT/docs/private-alpha-release-readiness-review.md"
USAGE_DOC="$ROOT/docs/private-alpha-usage.md"

usage() {
  cat <<EOF
Usage: $0 [--help]

Validates private-alpha distribution blockers documentation and conservative safety boundaries.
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

require_file "$DOC" "private-alpha distribution blockers doc"
require_file "$PROTOTYPE" "ltor-prototype script"

doc_content="$(cat "$DOC")"
prototype_content="$(cat "$PROTOTYPE")"
cef_enforcement_content="$(cat "$CEF_ENFORCEMENT_DOC")"
release_readiness_content="$(cat "$RELEASE_READINESS_DOC")"
usage_content="$(cat "$USAGE_DOC")"

echo "==> L.T.O.R private-alpha distribution blockers check"
echo "Repository: $ROOT"
echo

require_heading "$doc_content" "# L.T.O.R Private-Alpha Distribution Blockers" "private-alpha-distribution-blockers.md"
require_heading "$doc_content" "## Status: Private Alpha Only" "private-alpha-distribution-blockers.md"
require_heading "$doc_content" "## Public Release Decision: Blocked / Not Ready" "private-alpha-distribution-blockers.md"
require_heading "$doc_content" "## Distribution Blockers" "private-alpha-distribution-blockers.md"
require_heading "$doc_content" "## Packaging Blockers" "private-alpha-distribution-blockers.md"
require_heading "$doc_content" "## Security and Privacy Blockers" "private-alpha-distribution-blockers.md"
require_heading "$doc_content" "## Validation Blockers" "private-alpha-distribution-blockers.md"
require_heading "$doc_content" "## Documentation Blockers" "private-alpha-distribution-blockers.md"
require_heading "$doc_content" "## macOS Trust and Signing Blockers" "private-alpha-distribution-blockers.md"
require_heading "$doc_content" "## Third-Party Binary and Bundling Blockers" "private-alpha-distribution-blockers.md"
require_heading "$doc_content" "## Manual Validation Requirements" "private-alpha-distribution-blockers.md"
require_heading "$doc_content" "## What Is Explicitly Not Included" "private-alpha-distribution-blockers.md"
require_heading "$doc_content" "## Non-Goals and Non-Guarantees" "private-alpha-distribution-blockers.md"
require_heading "$doc_content" "## Conditions Before Reconsidering Wider Distribution" "private-alpha-distribution-blockers.md"
require_heading "$doc_content" "## Next Recommended Steps" "private-alpha-distribution-blockers.md"

for safe_phrase in \
  "private alpha" \
  "experimental" \
  "not a public release" \
  "public release remains blocked" \
  "not ready" \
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
  "private-alpha-release-readiness-review.md" \
  "private-alpha-usage.md" \
  "private-alpha-local-package-manual-validation.md" \
  "macos-private-alpha-tor-enabled-package.md" \
  "private-alpha-tor-runtime-safety-review.md" \
  "private-alpha-network-leak-manual-validation.md" \
  "private-alpha-tor-browsing-smoke-test.md" \
  "local-macos-alpha-package.md" \
  "macos-packaging-scaffold.md" \
  "local-alpha-runtime-validation.md"
do
  require_pattern_in "$doc_content" "$reference" "doc upstream reference: $reference"
done

for check_cmd in \
  "private-alpha-distribution-blockers-check" \
  "private-alpha-release-readiness-review-check" \
  "private-alpha-usage-docs-check" \
  "private-alpha-tor-runtime-safety-review-check" \
  "macos-private-alpha-tor-enabled-package-check" \
  "private-alpha-local-package-manual-validation-check"
do
  require_pattern_in "$doc_content" "$check_cmd" "doc check command: $check_cmd"
done

require_pattern_in "$prototype_content" "private-alpha-distribution-blockers-check" "prototype check command"
require_pattern_in "$cef_enforcement_content" "private-alpha-distribution-blockers.md" "cef enforcement cross-reference"
require_pattern_in "$release_readiness_content" "private-alpha-distribution-blockers.md" "release readiness cross-reference"
require_pattern_in "$usage_content" "private-alpha-distribution-blockers.md" "usage doc cross-reference"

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

echo "OK: private-alpha distribution blockers documentation validated (CI-safe; doc-check only)."
