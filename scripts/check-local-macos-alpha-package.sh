#!/bin/sh
# CI-safe validator for docs/local-macos-alpha-package.md and build script.
# No macOS, Xcode, CEF SDK, Tor, network, signing, or notarization required.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
DOC="$ROOT/docs/local-macos-alpha-package.md"
BUILDER="$ROOT/scripts/build-local-macos-alpha-package.sh"

usage() {
  cat <<EOF
Usage: $0 [--help]

Validates local macOS alpha package documentation and build script presence:
  - required headings, references, boundaries, output paths
  - no unsafe standalone overclaiming

CI-safe: no macOS, Xcode, CEF, Tor, network, or signing required.
See docs/local-macos-alpha-package.md
EOF
}

if [ "$#" -gt 0 ]; then
  case "$1" in
    --help | -h)
      usage
      exit 0
      ;;
    *)
      echo "error: unknown option: $1" >&2
      usage >&2
      exit 1
      ;;
  esac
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
  doc_label="$4"
  if ! printf '%s' "$content" | grep -qi "$pattern"; then
    echo "error: $doc_label missing required content: $label" >&2
    exit 1
  fi
}

require_file "$DOC" "local macOS alpha package doc"
require_file "$BUILDER" "build-local-macos-alpha-package.sh"

doc_content="$(cat "$DOC")"
builder_content="$(cat "$BUILDER")"
all_content="$doc_content
$builder_content"

echo "==> L.T.O.R local macOS alpha package check"
echo "Repository: $ROOT"
echo

require_heading "$doc_content" "# L.T.O.R Local macOS Alpha Package" "local-macos-alpha-package.md"
require_heading "$doc_content" "## Purpose" "local-macos-alpha-package.md"
require_heading "$doc_content" "## What This Package Is and Is Not" "local-macos-alpha-package.md"
require_heading "$doc_content" "## Local Prerequisites" "local-macos-alpha-package.md"
require_heading "$doc_content" "## CI-Safe Checks" "local-macos-alpha-package.md"
require_heading "$doc_content" "## Local Package Build Flow" "local-macos-alpha-package.md"
require_heading "$doc_content" "## App Bundle Layout" "local-macos-alpha-package.md"
require_heading "$doc_content" "## Optional Local Archive" "local-macos-alpha-package.md"
require_heading "$doc_content" "## Runtime Dependency Boundaries" "local-macos-alpha-package.md"
require_heading "$doc_content" "## Validation Before Packaging" "local-macos-alpha-package.md"
require_heading "$doc_content" "## Running the Local Package" "local-macos-alpha-package.md"
require_heading "$doc_content" "## Known Limitations" "local-macos-alpha-package.md"
require_heading "$doc_content" "## Security and Privacy Claim Boundaries" "local-macos-alpha-package.md"
require_heading "$doc_content" "## Failure Handling" "local-macos-alpha-package.md"
require_heading "$doc_content" "## Recommended Next Phase" "local-macos-alpha-package.md"

# Package messaging
require_pattern_in "$doc_content" "local unsigned macOS package" "unsigned package statement" "local-macos-alpha-package.md"
require_pattern_in "$doc_content" "private/developer testing" "private testing" "local-macos-alpha-package.md"
require_pattern_in "$doc_content" "not a public release" "not public release" "local-macos-alpha-package.md"
require_pattern_in "$doc_content" "not signed" "not signed" "local-macos-alpha-package.md"
require_pattern_in "$doc_content" "not notarized" "not notarized" "local-macos-alpha-package.md"
require_pattern_in "$doc_content" "not App Store ready" "not App Store ready" "local-macos-alpha-package.md"
require_pattern_in "$doc_content" "not production ready" "not production ready" "local-macos-alpha-package.md"
require_pattern_in "$doc_content" "does not guarantee anonymity" "no anonymity guarantee" "local-macos-alpha-package.md"
require_pattern_in "$doc_content" "does not prove leak-free behavior" "no leak-free proof" "local-macos-alpha-package.md"
require_pattern_in "$doc_content" "does not prove fingerprint-proofing" "no fingerprint proof" "local-macos-alpha-package.md"
require_pattern_in "$doc_content" "does not provide secure deletion" "no secure deletion" "local-macos-alpha-package.md"
require_pattern_in "$doc_content" "local alpha runtime validation" "runtime validation before packaging" "local-macos-alpha-package.md"
require_pattern_in "$doc_content" "macOS may warn" "unsigned app warning" "local-macos-alpha-package.md"

# Prerequisites
require_pattern_in "$doc_content" "LTOR_CEF_ROOT" "CEF env var" "local-macos-alpha-package.md"
require_pattern_in "$doc_content" "No vendored CEF SDK" "no vendored CEF" "local-macos-alpha-package.md"
require_pattern_in "$doc_content" "No vendored Tor binaries" "no vendored Tor" "local-macos-alpha-package.md"
require_pattern_in "$doc_content" "No secrets/tokens/signing credentials" "no secrets" "local-macos-alpha-package.md"

# CI-safe checks
require_pattern_in "$doc_content" "check-local-macos-alpha-package.sh" "checker script" "local-macos-alpha-package.md"
require_pattern_in "$doc_content" "local-macos-package-check" "launcher check command" "local-macos-alpha-package.md"
require_pattern_in "$doc_content" "ltor-prototype.sh check" "prototype check" "local-macos-alpha-package.md"

# Build flow and output
require_pattern_in "$doc_content" "build/local-macos-alpha-package/" "output path" "local-macos-alpha-package.md"
require_pattern_in "$doc_content" "L.T.O.R.app" "app bundle name" "local-macos-alpha-package.md"
require_pattern_in "$doc_content" "Contents/Info.plist" "Info.plist" "local-macos-alpha-package.md"
require_pattern_in "$doc_content" "Contents/MacOS/ltor" "MacOS launcher" "local-macos-alpha-package.md"
require_pattern_in "$doc_content" "README-LOCAL-ALPHA.txt" "local alpha readme" "local-macos-alpha-package.md"
require_pattern_in "$doc_content" "start.html" "start page" "local-macos-alpha-package.md"
require_pattern_in "$doc_content" "LTOR-local-macos-alpha.zip" "local zip name" "local-macos-alpha-package.md"
require_pattern_in "$doc_content" "sign, notarize, upload" "no signing in flow" "local-macos-alpha-package.md"
require_pattern_in "$doc_content" "notarize" "notarization boundary" "local-macos-alpha-package.md"
require_pattern_in "$doc_content" "not upload" "no upload" "local-macos-alpha-package.md"

# Doc references
for ref in \
  "local-alpha-runtime-validation.md" \
  "macos-packaging-scaffold.md" \
  "alpha-hardening-checklist.md" \
  "prototype-release-prep.md" \
  "runtime-leak-validation.md" \
  "security-threat-model-alpha.md" \
  "build-local-macos-alpha-package.sh"
do
  if ! printf '%s' "$doc_content" | grep -q "$ref"; then
    echo "error: local macOS package doc missing reference: $ref" >&2
    exit 1
  fi
done

require_pattern_in "$doc_content" "feature/private-alpha-release-artifact" "next phase branch" "local-macos-alpha-package.md"

# Builder command references
for cmd in \
  "--check-only" \
  "--plan" \
  "--build-app" \
  "--build-standalone-cef" \
  "--zip" \
  "--clean"
do
  if ! printf '%s' "$all_content" | grep -e "$cmd" >/dev/null 2>&1; then
    echo "error: missing builder command reference: $cmd" >&2
    exit 1
  fi
done

# Builder script boundaries
require_pattern_in "$builder_content" "build/local-macos-alpha-package" "builder output path" "build script"
require_pattern_in "$builder_content" "build-standalone-cef" "standalone CEF build mode" "build script"
require_pattern_in "$builder_content" "ltor_stage_macos_cef_bundle_contents" "standalone CEF staging" "build script"
require_pattern_in "$builder_content" "does not guarantee anonymity" "builder safe wording" "build script"
require_pattern_in "$builder_content" "not signed" "builder not signed" "build script"
require_pattern_in "$builder_content" "not notarized" "builder not notarized" "build script"
require_pattern_in "$builder_content" "local unsigned package" "builder local unsigned" "build script"

# Claim boundaries
for phrase in \
  "does not guarantee anonymity" \
  "does not claim leak-free behavior" \
  "does not claim fingerprint-proofing" \
  "does not provide secure deletion" \
  "not production ready" \
  "not intended for high-risk browsing" \
  "local unsigned package"
do
  if ! printf '%s' "$all_content" | grep -qi "$phrase"; then
    echo "error: docs missing claim boundary: $phrase" >&2
    exit 1
  fi
done

require_pattern_in "$doc_content" "best-effort cleanup" "best-effort cleanup" "local-macos-alpha-package.md"
require_pattern_in "$doc_content" "manual validation required" "manual validation" "local-macos-alpha-package.md"
require_pattern_in "$doc_content" "Manual private-alpha validation pass" "manual private alpha pass" "local-macos-alpha-package.md"
require_pattern_in "$doc_content" "private-alpha-validation-report.md" "validation report template" "local-macos-alpha-package.md"
require_pattern_in "$doc_content" "Chromium Safe Storage" "Safe Storage guidance" "local-macos-alpha-package.md"

is_negated_context() {
  line="$1"
  normalized="$(printf '%s' "$line" | tr -d '*`[]')"
  printf '%s' "$normalized" | grep -Eqi \
    'does not guarantee|does not claim|does not provide|does not prove|do not use|do not claim|do not perform|not claim|not provide|not production|no production|no signed|no notarized|no DMG|not signed|not notarized|not App Store|not intended|not audited|not formally|must not|forbidden|prohibited|rejected standalone|do not use these|out of scope|limitations|experimental|manual validation|local validation|local unsigned|local testing|private|developer testing|not a public|not secure deletion|what this package is not|is not'
}

is_prohibited_list_context() {
  line="$1"
  normalized="$(printf '%s' "$line" | tr -d '*`[]')"
  printf '%s' "$normalized" | grep -Eqi \
    'rejected standalone|do not use these|^-[[:space:]]|prohibited standalone|must not|Is not'
}

check_unsafe_line() {
  line="$1"
  phrase="$2"

  if ! printf '%s' "$line" | grep -Eqi "$phrase"; then
    return 0
  fi

  if is_negated_context "$line"; then
    return 0
  fi

  if is_prohibited_list_context "$line"; then
    return 0
  fi

  echo "error: unsafe standalone claim detected ($phrase): $line" >&2
  return 1
}

unsafe_found=0
while IFS= read -r line || [ -n "$line" ]; do
  trimmed="$(printf '%s' "$line" | sed 's/^[[:space:]]*//;s/[[:space:]]*$//')"
  if [ -z "$trimmed" ]; then
    continue
  fi

  for phrase in \
    untraceable \
    'guaranteed anonymous' \
    leak-free \
    fingerprint-proof \
    'secure deletion' \
    'production ready' \
    battle-tested \
    military-grade \
    audited \
    'formally verified' \
    'signed release' \
    'notarized release' \
    'App Store ready'
  do
    if ! check_unsafe_line "$trimmed" "$phrase"; then
      unsafe_found=1
    fi
  done
done <<EOF
$all_content
EOF

if [ "$unsafe_found" -ne 0 ]; then
  exit 1
fi

echo "OK: local macOS alpha package validated."
echo "  document and build script: present"
echo "  headings and references: present"
echo "  output path and boundaries: present"
echo "  unsafe standalone claims: none detected"
