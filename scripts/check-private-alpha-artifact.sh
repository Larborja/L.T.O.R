#!/bin/sh
# CI-safe validator for private alpha release artifact workflow.
# No CEF SDK, Tor, macOS, Xcode, network, signing, or notarization required.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
DOC="$ROOT/docs/private-alpha-artifact-build.md"
BUILDER="$ROOT/scripts/build-private-alpha-artifact.sh"
PREP_DOC="$ROOT/docs/private-alpha-release-prep.md"
MACOS_DOC="$ROOT/docs/local-macos-alpha-package.md"
NOTES_TEMPLATE="$ROOT/docs/templates/private-alpha-release-notes.md"
CHECKLIST_TEMPLATE="$ROOT/docs/templates/private-alpha-artifact-checklist.md"
PACKAGE_BUILDER="$ROOT/scripts/build-local-macos-alpha-package.sh"
BRAND_SOURCE="$ROOT/assets/brand/ltor-icon-source.png"
README="$ROOT/README.md"
ROADMAP="$ROOT/docs/prototype-roadmap.md"

usage() {
  cat <<EOF
Usage: $0 [--help]

Validates private alpha release artifact docs and build script:
  - artifact naming and output directory
  - checksum and manual upload boundaries
  - no GitHub API/upload/tag automation
  - safe wording and claim boundaries

CI-safe: no CEF, Tor, network, macOS, or signing required.
See docs/private-alpha-artifact-build.md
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

require_pattern_in() {
  content="$1"
  pattern="$2"
  label="$3"
  if ! printf '%s' "$content" | grep -F -e "$pattern" -i >/dev/null; then
    echo "error: missing required content ($label): $pattern" >&2
    exit 1
  fi
}

require_file "$DOC" "private alpha artifact build doc"
require_file "$BUILDER" "build-private-alpha-artifact.sh"
require_file "$NOTES_TEMPLATE" "private alpha release notes template"
require_file "$CHECKLIST_TEMPLATE" "private alpha artifact checklist template"
require_file "$PACKAGE_BUILDER" "build-local-macos-alpha-package.sh"
require_file "$BRAND_SOURCE" "brand source icon"

doc_content="$(cat "$DOC")"
builder_content="$(cat "$BUILDER")"
readme_content="$(cat "$README")"
prep_content="$(cat "$PREP_DOC")"
all_content="$doc_content
$builder_content
$readme_content
$prep_content"

echo "==> L.T.O.R private alpha release artifact check"
echo "Repository: $ROOT"
echo

require_heading() {
  content="$1"
  heading="$2"
  label="$3"
  if ! printf '%s' "$content" | grep -F -e "$heading" >/dev/null; then
    echo "error: missing heading ($label): $heading" >&2
    exit 1
  fi
}

require_heading "$doc_content" "# L.T.O.R Private Alpha Artifact Build" "main title"
require_heading "$doc_content" "## Purpose" "purpose"
require_heading "$doc_content" "## What This Workflow Is and Is Not" "is/is not"
require_heading "$doc_content" "## Prerequisites" "prerequisites"
require_heading "$doc_content" "## Generated Files" "generated files"
require_heading "$doc_content" "## Artifact Naming Convention" "naming"
require_heading "$doc_content" "## Checksum Behavior" "checksum"
require_heading "$doc_content" "## Manual GitHub Release Upload Instructions" "manual upload"
require_heading "$doc_content" "## Claim Boundaries" "claim boundaries"
require_heading "$doc_content" "## Failure Handling" "failure handling"
require_heading "$doc_content" "## Recommended Next Phase" "next phase"

require_pattern_in "$doc_content" "build/private-alpha-release/" "output directory"
require_pattern_in "$doc_content" "LTOR-macOS-private-alpha-unsigned.zip" "artifact zip name"
require_pattern_in "$doc_content" "CHECKSUMS.txt" "checksums file"
require_pattern_in "$doc_content" "RELEASE-NOTES.md" "release notes output"
require_pattern_in "$doc_content" "ARTIFACT-CHECKLIST.md" "artifact checklist output"
require_pattern_in "$doc_content" "BUILD-MANIFEST.txt" "build manifest"
require_pattern_in "$doc_content" "private alpha" "private alpha"
require_pattern_in "$doc_content" "private repository" "private repository"
require_pattern_in "$doc_content" "manual" "manual upload"
require_pattern_in "$doc_content" "not signed" "not signed"
require_pattern_in "$doc_content" "not notarized" "not notarized"
require_pattern_in "$doc_content" "does not guarantee anonymity" "anonymity boundary"
require_pattern_in "$doc_content" "check-private-alpha-artifact.sh" "checker reference"
require_pattern_in "$doc_content" "build-private-alpha-artifact.sh" "builder reference"
require_pattern_in "$doc_content" "private-alpha-artifact-check" "launcher check command"
require_pattern_in "$doc_content" "feature/private-alpha-release-artifact" "roadmap branch"
require_pattern_in "$doc_content" "shasum" "checksum tooling"
require_pattern_in "$doc_content" "CEF SDK" "CEF external"
require_pattern_in "$doc_content" "Tor" "Tor external"

require_pattern_in "$builder_content" "--check-only" "check-only flag"
require_pattern_in "$builder_content" "--plan" "plan flag"
require_pattern_in "$builder_content" "--build" "build flag"
require_pattern_in "$builder_content" "LTOR_INCLUDE_LOCAL_CEF_BUNDLE" "standalone CEF bundle env"
require_pattern_in "$builder_content" "--clean" "clean flag"
require_pattern_in "$builder_content" "LTOR-macOS-private-alpha-unsigned.zip" "builder artifact name"
require_pattern_in "$builder_content" "build/private-alpha-release/" "builder output dir"
require_pattern_in "$builder_content" "CHECKSUMS.txt" "builder checksums"
require_pattern_in "$builder_content" "build-local-macos-alpha-package.sh" "package builder reuse"
require_pattern_in "$builder_content" "No GitHub Release" "no release creation"

require_pattern_in "$readme_content" "private-alpha-artifact-build" "README artifact doc"
require_pattern_in "$readme_content" "LTOR-macOS-private-alpha-unsigned.zip" "README artifact name"

is_negated_context() {
  line="$1"
  normalized="$(printf '%s' "$line" | tr -d '*`[]')"
  printf '%s' "$normalized" | grep -Eqi \
    'does not guarantee|does not claim|does not provide|does not prove|does not upload|does not create|do not use|do not claim|do not treat|not claim|not provide|not production|no production|not signed|not notarized|not App Store|not intended|must not|forbidden|prohibited|rejected|do not|out of scope|limitations|experimental|manual validation|local unsigned|private testing|private alpha|brand asset|not a security|not secure deletion|no public signed|no public release|no tag|no GitHub Release|no upload|no gh release|No gh release|no signing|no notarization|normal file removal|manual upload|Upload manually|did not upload|Manual upload|maintainer only|via GitHub UI'
}

is_prohibited_list_context() {
  line="$1"
  normalized="$(printf '%s' "$line" | tr -d '*`[]')"
  printf '%s' "$normalized" | grep -Eqi \
    'rejected|do not describe|^-[[:space:]]|must not|Is not|bug|Avoid:|Do not describe'
}

automation_found=0
while IFS= read -r line || [ -n "$line" ]; do
  trimmed="$(printf '%s' "$line" | sed 's/^[[:space:]]*//;s/[[:space:]]*$//')"
  if [ -z "$trimmed" ]; then
    continue
  fi
  if printf '%s' "$trimmed" | grep -Eqi 'gh release create|gh release upload'; then
    if ! is_negated_context "$trimmed"; then
      echo "error: builder must not automate GitHub release/upload: $trimmed" >&2
      automation_found=1
    fi
  fi
  if printf '%s' "$trimmed" | grep -Eqi 'github api|curl.*github|git tag|git push.*tag'; then
    if ! is_negated_context "$trimmed"; then
      echo "error: builder must not automate GitHub/tag operations: $trimmed" >&2
      automation_found=1
    fi
  fi
  if printf '%s' "$trimmed" | grep -Eqi 'upload.*release|release upload'; then
    if ! is_negated_context "$trimmed"; then
      if ! printf '%s' "$trimmed" | grep -Eqi 'Maintainer uploads|manual private GitHub Release upload|Customize before manual|Upload LTOR-macOS|Attach.*GitHub UI'; then
        echo "error: builder must not automate release upload: $trimmed" >&2
        automation_found=1
      fi
    fi
  fi
done <<EOF
$builder_content
EOF

if [ "$automation_found" -ne 0 ]; then
  exit 1
fi

for phrase in \
  "does not guarantee anonymity" \
  "not production ready" \
  "manual validation required" \
  "private alpha" \
  "local unsigned package"
do
  if ! printf '%s' "$all_content" | grep -F -e "$phrase" -i >/dev/null; then
    echo "error: missing safe phrase: $phrase" >&2
    exit 1
  fi
done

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

echo "OK: private alpha release artifact workflow validated."
echo "  docs and build script: present"
echo "  artifact naming and output directory: documented"
echo "  checksum and manual upload boundary: present"
echo "  no GitHub API/upload/tag automation: verified"
echo "  safe boundaries: present"
echo "  unsafe standalone claims: none detected"
