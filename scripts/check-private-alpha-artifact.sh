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
VALIDATION_REPORT_TEMPLATE="$ROOT/docs/templates/private-alpha-validation-report.md"
PACKAGE_BUILDER="$ROOT/scripts/build-local-macos-alpha-package.sh"
BRAND_SOURCE="$ROOT/assets/brand/ltor-icon-source.png"
README="$ROOT/README.md"
ROADMAP="$ROOT/docs/prototype-roadmap.md"
OUTPUT_ROOT="$ROOT/build/private-alpha-release"
ARTIFACT_ZIP="$OUTPUT_ROOT/LTOR-macOS-private-alpha-unsigned.zip"
CHECKSUMS="$OUTPUT_ROOT/CHECKSUMS.txt"
RELEASE_NOTES="$OUTPUT_ROOT/RELEASE-NOTES.md"
ARTIFACT_CHECKLIST="$OUTPUT_ROOT/ARTIFACT-CHECKLIST.md"
BUILD_MANIFEST="$OUTPUT_ROOT/BUILD-MANIFEST.txt"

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
require_file "$VALIDATION_REPORT_TEMPLATE" "private alpha validation report template"
require_file "$PACKAGE_BUILDER" "build-local-macos-alpha-package.sh"
require_file "$BRAND_SOURCE" "brand source icon"

doc_content="$(cat "$DOC")"
builder_content="$(cat "$BUILDER")"
readme_content="$(cat "$README")"
prep_content="$(cat "$PREP_DOC")"
notes_content="$(cat "$NOTES_TEMPLATE")"
checklist_content="$(cat "$CHECKLIST_TEMPLATE")"
all_content="$doc_content
$builder_content
$readme_content
$prep_content
$notes_content
$checklist_content"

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
require_pattern_in "$doc_content" "feature/v0.1.1-private-alpha-release-prep" "v0.1.1 release prep branch"
require_pattern_in "$doc_content" "v0.1.1-private-alpha" "v0.1.1 release name"
require_pattern_in "$doc_content" "L.T.O.R v0.1.1 Private Alpha" "v0.1.1 release title"
require_pattern_in "$doc_content" "external browsing" "external browsing boundary"
require_pattern_in "$doc_content" "Tor not launched" "Tor not launched boundary"
require_pattern_in "$doc_content" "clean shutdown" "clean shutdown diagnostics"
require_pattern_in "$doc_content" "generated outputs" "generated outputs ignored"
require_pattern_in "$doc_content" "shasum" "checksum tooling"
require_pattern_in "$doc_content" "CEF SDK" "CEF external"
require_pattern_in "$doc_content" "Tor" "Tor external"
require_pattern_in "$doc_content" "LTOR_INCLUDE_LOCAL_CEF_BUNDLE=1" "standalone CEF opt-in"
require_pattern_in "$doc_content" "Chromium Embedded Framework.framework" "CEF framework artifact"
require_pattern_in "$doc_content" "ltor-cef-runtime" "bundled CEF runtime"
require_pattern_in "$doc_content" "helper app" "CEF helper apps"
require_pattern_in "$doc_content" "generated start page" "generated start page"
require_pattern_in "$doc_content" "Chromium Safe Storage" "Safe Storage prompt warning"
require_pattern_in "$doc_content" "private-alpha-validation-report.md" "validation report template"
require_pattern_in "$doc_content" "Manual GUI launch is not required in CI" "no GUI in CI"
require_pattern_in "$doc_content" "keychain_integration_used_by_ltor" "keychain integration false"
require_pattern_in "$doc_content" "ephemeral_profile_enabled" "ephemeral profile enabled"

require_pattern_in "$notes_content" "v0.1.1-private-alpha" "release notes v0.1.1 name"
require_pattern_in "$notes_content" "L.T.O.R v0.1.1 Private Alpha" "release notes v0.1.1 title"
require_pattern_in "$notes_content" "standalone bundled CEF" "release notes bundled CEF"
require_pattern_in "$notes_content" "clean shutdown diagnostics" "release notes shutdown"
require_pattern_in "$notes_content" "ephemeral CEF profile" "release notes ephemeral paths"
require_pattern_in "$notes_content" "keychain_integration_used_by_ltor" "release notes keychain false"
require_pattern_in "$notes_content" "Chromium Safe Storage" "release notes Safe Storage"
require_pattern_in "$notes_content" "private-alpha-validation-report.md" "release notes validation report"
require_pattern_in "$notes_content" "External browsing disabled" "release notes external browsing"
require_pattern_in "$notes_content" "Tor not launched" "release notes Tor not launched"
require_pattern_in "$notes_content" "BUILD-MANIFEST.txt" "release notes manifest"
require_pattern_in "$notes_content" "ARTIFACT-CHECKLIST.md" "release notes checklist"

require_pattern_in "$checklist_content" "v0.1.1-private-alpha" "checklist v0.1.1 name"
require_pattern_in "$checklist_content" "L.T.O.R v0.1.1 Private Alpha" "checklist v0.1.1 title"
require_pattern_in "$checklist_content" "Checksum verified" "checklist checksum verified"
require_pattern_in "$checklist_content" "generated outputs" "checklist generated outputs ignored"
require_pattern_in "$checklist_content" "BUILD-MANIFEST.txt" "checklist manifest file"
require_pattern_in "$checklist_content" "RELEASE-NOTES.md" "checklist release notes file"
require_pattern_in "$checklist_content" "validation report path" "checklist validation report path"
require_pattern_in "$checklist_content" "CEF helper app count" "checklist helper count"
require_pattern_in "$checklist_content" "Bundled CEF included" "checklist bundled CEF"

require_pattern_in "$builder_content" "Release name: v0.1.1-private-alpha" "builder manifest release name"
require_pattern_in "$builder_content" "Release title: L.T.O.R v0.1.1 Private Alpha" "builder manifest release title"
require_pattern_in "$builder_content" "--check-only" "check-only flag"
require_pattern_in "$builder_content" "--plan" "plan flag"
require_pattern_in "$builder_content" "--build" "build flag"
require_pattern_in "$builder_content" "LTOR_INCLUDE_LOCAL_CEF_BUNDLE" "standalone CEF bundle env"
require_pattern_in "$builder_content" "--clean" "clean flag"
require_pattern_in "$builder_content" "LTOR-macOS-private-alpha-unsigned.zip" "builder artifact name"
require_pattern_in "$builder_content" "build/private-alpha-release/" "builder output dir"
require_pattern_in "$builder_content" "CHECKSUMS.txt" "builder checksums"
require_pattern_in "$builder_content" "bundled_cef_requested" "builder CEF requested diagnostics"
require_pattern_in "$builder_content" "bundled_cef_included" "builder CEF included diagnostics"
require_pattern_in "$builder_content" "helper_app_count" "builder helper count diagnostics"
require_pattern_in "$builder_content" "generated_start_page_path" "builder start page diagnostics"
require_pattern_in "$builder_content" "Artifact zip path" "builder manifest artifact path"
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

zip_list_entries() {
  zip_path="$1"
  if command -v zipinfo >/dev/null 2>&1; then
    zipinfo -1 "$zip_path"
    return $?
  fi
  if command -v unzip >/dev/null 2>&1; then
    unzip -Z1 "$zip_path"
    return $?
  fi
  echo "error: zipinfo or unzip is required to validate local artifact structure." >&2
  return 1
}

require_zip_exact() {
  entries="$1"
  path="$2"
  label="$3"
  if ! printf '%s\n' "$entries" | grep -F -x "$path" >/dev/null; then
    echo "error: artifact zip missing $label: $path" >&2
    exit 1
  fi
}

require_zip_prefix() {
  entries="$1"
  prefix="$2"
  label="$3"
  if ! printf '%s\n' "$entries" | grep -F "$prefix" >/dev/null; then
    echo "error: artifact zip missing $label under: $prefix" >&2
    exit 1
  fi
}

zip_has_prefix() {
  entries="$1"
  prefix="$2"
  printf '%s\n' "$entries" | grep -F "$prefix" >/dev/null
}

zip_helper_count() {
  entries="$1"
  printf '%s\n' "$entries" | awk -F/ '
    $1 == "L.T.O.R.app" &&
    $2 == "Contents" &&
    $3 == "Frameworks" &&
    $4 ~ /^ltor-cef-runtime Helper.*\.app$/ {
      print $1 "/" $2 "/" $3 "/" $4
    }
  ' | sort -u | wc -l | tr -d ' '
}

manifest_value() {
  field="$1"
  sed -n "s/^$field: //p" "$BUILD_MANIFEST" | head -n 1
}

validate_local_artifact_outputs() {
  if [ ! -f "$ARTIFACT_ZIP" ]; then
    echo "  local artifact structure: skipped (no local zip present)"
    return 0
  fi

  require_file "$CHECKSUMS" "private alpha checksums"
  require_file "$RELEASE_NOTES" "generated release notes"
  require_file "$ARTIFACT_CHECKLIST" "generated artifact checklist"
  require_file "$BUILD_MANIFEST" "build manifest"

  manifest_content="$(cat "$BUILD_MANIFEST")"
  require_pattern_in "$manifest_content" "Release name: v0.1.1-private-alpha" "manifest release name"
  require_pattern_in "$manifest_content" "Release title: L.T.O.R v0.1.1 Private Alpha" "manifest release title"
  require_pattern_in "$manifest_content" "Bundled CEF requested:" "manifest CEF requested"
  require_pattern_in "$manifest_content" "Bundled CEF included:" "manifest CEF included"
  require_pattern_in "$manifest_content" "CEF framework detected:" "manifest CEF framework"
  require_pattern_in "$manifest_content" "CEF helper app count:" "manifest helper count"
  require_pattern_in "$manifest_content" "Generated start page path:" "manifest start page"
  require_pattern_in "$manifest_content" "Artifact zip path:" "manifest artifact path"
  require_pattern_in "$manifest_content" "Checksum path:" "manifest checksum path"
  require_pattern_in "$manifest_content" "Manifest path:" "manifest path"

  if ! command -v shasum >/dev/null 2>&1; then
    echo "error: shasum is required to validate CHECKSUMS.txt for local artifact outputs." >&2
    exit 1
  fi
  expected_checksum="$(awk 'length($1) == 64 && $2 == "LTOR-macOS-private-alpha-unsigned.zip" { print $1; exit }' "$CHECKSUMS")"
  if [ -z "$expected_checksum" ]; then
    echo "error: CHECKSUMS.txt does not contain a sha256 entry for LTOR-macOS-private-alpha-unsigned.zip" >&2
    exit 1
  fi
  actual_checksum="$(shasum -a 256 "$ARTIFACT_ZIP" | awk '{ print $1 }')"
  if [ "$actual_checksum" != "$expected_checksum" ]; then
    echo "error: checksum validation failed for $ARTIFACT_ZIP" >&2
    exit 1
  fi

  entries="$(zip_list_entries "$ARTIFACT_ZIP")"

  require_zip_prefix "$entries" "L.T.O.R.app/" "L.T.O.R.app bundle"
  require_zip_exact "$entries" "L.T.O.R.app/Contents/MacOS/ltor" "app launcher"
  require_zip_exact "$entries" "BUILD-NOTES.txt" "build notes"

  bundled_requested="$(manifest_value "Bundled CEF requested")"
  bundled_included="$(manifest_value "Bundled CEF included")"
  manifest_helper_count="$(manifest_value "CEF helper app count")"
  helper_count="$(zip_helper_count "$entries")"

  if [ "$bundled_requested" = "true" ] && [ "$bundled_included" != "true" ]; then
    echo "error: manifest says bundled CEF was requested but not included." >&2
    exit 1
  fi

  if [ "$bundled_included" = "true" ]; then
    require_zip_exact "$entries" "L.T.O.R.app/Contents/MacOS/ltor-cef-runtime" "bundled CEF runtime"
    require_zip_prefix "$entries" "L.T.O.R.app/Contents/Frameworks/Chromium Embedded Framework.framework/" "CEF framework"
    require_zip_exact "$entries" "L.T.O.R.app/Contents/Resources/ltor-start-page.html" "generated Tor-gated start page"
    if [ "$helper_count" -lt 5 ]; then
      echo "error: expected at least 5 CEF helper app bundles in artifact zip; found $helper_count" >&2
      exit 1
    fi
    if [ "$manifest_helper_count" -lt 5 ]; then
      echo "error: manifest helper count is too low: $manifest_helper_count" >&2
      exit 1
    fi
  elif zip_has_prefix "$entries" "L.T.O.R.app/Contents/Frameworks/Chromium Embedded Framework.framework/"; then
    echo "error: artifact zip contains bundled CEF framework but manifest does not mark bundled CEF included." >&2
    exit 1
  fi

  echo "  local artifact structure: validated"
  echo "  checksum file: validated"
  echo "  bundled CEF included: $bundled_included"
  echo "  helper app count: $helper_count"
}

validate_local_artifact_outputs

echo "OK: private alpha release artifact workflow validated."
echo "  docs and build script: present"
echo "  artifact naming and output directory: documented"
echo "  checksum and manual upload boundary: present"
echo "  no GitHub API/upload/tag automation: verified"
echo "  safe boundaries: present"
echo "  unsafe standalone claims: none detected"
