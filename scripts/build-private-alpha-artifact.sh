#!/bin/sh
# Local private alpha release artifact staging builder.
# Default --check-only is CI-safe. --build is explicit opt-in on a maintainer machine.
# Does not create tags, GitHub Releases, uploads, signing, notarization, or network calls.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
# shellcheck source=scripts/lib/cef-common.sh
. "$ROOT/scripts/lib/cef-common.sh"
DOC="$ROOT/docs/private-alpha-artifact-build.md"
OUTPUT_ROOT="$ROOT/build/private-alpha-release"
ARTIFACT_ZIP="$OUTPUT_ROOT/LTOR-macOS-private-alpha-unsigned.zip"
CHECKSUMS="$OUTPUT_ROOT/CHECKSUMS.txt"
RELEASE_NOTES="$OUTPUT_ROOT/RELEASE-NOTES.md"
ARTIFACT_CHECKLIST="$OUTPUT_ROOT/ARTIFACT-CHECKLIST.md"
BUILD_MANIFEST="$OUTPUT_ROOT/BUILD-MANIFEST.txt"
NOTES_TEMPLATE="$ROOT/docs/templates/private-alpha-release-notes.md"
CHECKLIST_TEMPLATE="$ROOT/docs/templates/private-alpha-artifact-checklist.md"
PACKAGE_BUILDER="$ROOT/scripts/build-local-macos-alpha-package.sh"
PACKAGE_ROOT="$ROOT/build/local-macos-alpha-package"
PACKAGE_APP="$PACKAGE_ROOT/L.T.O.R.app"
PACKAGE_ZIP="$PACKAGE_ROOT/LTOR-local-macos-alpha.zip"

usage() {
  cat <<EOF
Usage: $0 [--check-only|--plan|--build|--clean|--help]

Modes:
  --check-only   Run CI-safe doc/prerequisite validator (default)
  --plan         Print private alpha artifact build plan
  --build        Build staging directory under build/private-alpha-release/
  --clean        Remove build/private-alpha-release/ only (normal file removal)
  --help         Show this help

Environment:
  LTOR_INCLUDE_LOCAL_CEF_BUNDLE=1   Build standalone CEF bundle into .app before zipping (local SDK required)

Private alpha — local unsigned package — manual GitHub Release upload only.
Not signed. Not notarized. Not production ready. Does not guarantee anonymity.
No tags. No GitHub Release. No upload. No GitHub API calls.

See $DOC
EOF
}

ltor_print_safe_footer() {
  cat <<'EOF'

Private alpha artifact staging — manual validation required.
Does not guarantee anonymity. Not production ready.
Not signed. Not notarized. Not a public release.
Upload manually via GitHub UI — repo scripts do not create releases.
Output is gitignored under build/private-alpha-release/
EOF
}

ltor_print_plan() {
  cat <<EOF
L.T.O.R private alpha artifact build — plan
===========================================
Experimental prototype — private alpha — does not guarantee anonymity.
Local unsigned package for private testing only. Manual upload only.

Prerequisites (CI-safe checks):
  ./scripts/check-private-alpha-artifact.sh
  ./scripts/check-brand-icon-assets.sh
  ./scripts/check-private-alpha-release-prep.sh

Build steps (--build):
  1. Create/clean build/private-alpha-release/
  2. Run ./scripts/build-local-macos-alpha-package.sh --build-app and --zip
     Or, with LTOR_INCLUDE_LOCAL_CEF_BUNDLE=1, build standalone CEF app first
  3. Copy/rename zip to:
     build/private-alpha-release/LTOR-macOS-private-alpha-unsigned.zip
  4. Write CHECKSUMS.txt (shasum -a 256, local only)
  5. Copy docs/templates/private-alpha-release-notes.md -> RELEASE-NOTES.md
  6. Copy docs/templates/private-alpha-artifact-checklist.md -> ARTIFACT-CHECKLIST.md
  7. Write optional BUILD-MANIFEST.txt (local metadata; no secrets)

Generated files:
  build/private-alpha-release/LTOR-macOS-private-alpha-unsigned.zip
  build/private-alpha-release/CHECKSUMS.txt
  build/private-alpha-release/RELEASE-NOTES.md
  build/private-alpha-release/ARTIFACT-CHECKLIST.md
  build/private-alpha-release/BUILD-MANIFEST.txt

Manual upload boundary:
  - Maintainer uploads files via private GitHub Release UI
  - No tag created by this script
  - No GitHub Release created by this script
  - No gh release create / no GitHub API / no upload

Warnings:
  - Unsigned local macOS test artifact
  - Not notarized. Not App Store ready.
  - CEF runtime is bundled only when LTOR_INCLUDE_LOCAL_CEF_BUNDLE=1 at build time
  - Tor is NOT bundled
  - Private repository assumption — trusted testers only

See: $DOC
EOF
}

ltor_read_version() {
  if [ -f "$ROOT/Cargo.toml" ]; then
    sed -n 's/^version = "\(.*\)"/\1/p' "$ROOT/Cargo.toml" | head -n 1
  else
    printf '%s\n' "0.1.0"
  fi
}

ltor_git_commit() {
  if command -v git >/dev/null 2>&1; then
    git -C "$ROOT" rev-parse --short HEAD 2>/dev/null || printf '%s\n' unknown
  else
    printf '%s\n' unknown
  fi
}

ltor_check_prerequisites() {
  exec "$ROOT/scripts/check-private-alpha-artifact.sh"
}

ltor_bundled_cef_requested() {
  [ "${LTOR_INCLUDE_LOCAL_CEF_BUNDLE:-0}" = "1" ]
}

ltor_bool_text() {
  if "$@"; then
    printf '%s\n' "true"
  else
    printf '%s\n' "false"
  fi
}

ltor_bundle_requested_text() {
  if ltor_bundled_cef_requested; then
    printf '%s\n' "true"
  else
    printf '%s\n' "false"
  fi
}

ltor_print_artifact_diagnostics() {
  label="$1"
  runtime_path="$(ltor_cef_macos_app_runtime_path "$PACKAGE_APP")"
  framework_path="$(ltor_cef_macos_app_framework_path "$PACKAGE_APP")"
  generated_start_page_path="$(ltor_cef_macos_app_start_page_path "$PACKAGE_APP")"
  helper_count="$(ltor_cef_macos_count_helper_apps "$PACKAGE_APP")"

  echo
  echo "Private alpha artifact diagnostics ($label):"
  echo "  bundled_cef_requested: $(ltor_bundle_requested_text)"
  echo "  bundled_cef_included: $(ltor_bool_text ltor_cef_macos_standalone_bundle_complete "$PACKAGE_APP")"
  echo "  bundled_cef_runtime_detected: $(ltor_bool_text ltor_cef_macos_runtime_detected "$PACKAGE_APP")"
  echo "  cef_framework_detected: $(ltor_bool_text ltor_cef_macos_framework_detected "$PACKAGE_APP")"
  echo "  helper_app_count: $helper_count"
  echo "  generated_start_page_detected: $(ltor_bool_text ltor_cef_macos_start_page_detected "$PACKAGE_APP")"
  echo "  generated_start_page_path: $generated_start_page_path"
  echo "  app_bundle_path: $PACKAGE_APP"
  echo "  local_package_zip_path: $PACKAGE_ZIP"
  echo "  artifact_zip_path: $ARTIFACT_ZIP"
  echo "  build_manifest_path: $BUILD_MANIFEST"
  echo "  checksums_path: $CHECKSUMS"
  echo "  runtime_path: $runtime_path"
  echo "  framework_path: $framework_path"
}

ltor_validate_cef_request_boundary() {
  if ltor_bundled_cef_requested; then
    if ! ltor_cef_macos_standalone_bundle_complete "$PACKAGE_APP"; then
      ltor_print_artifact_diagnostics "standalone-cef-incomplete"
      echo "error: LTOR_INCLUDE_LOCAL_CEF_BUNDLE=1 was requested but the staged L.T.O.R.app is incomplete." >&2
      exit 1
    fi
  elif ltor_cef_macos_framework_detected "$PACKAGE_APP"; then
    ltor_print_artifact_diagnostics "unexpected-cef-default"
    echo "error: CEF framework detected in default artifact path; rebuild with LTOR_INCLUDE_LOCAL_CEF_BUNDLE=1 or clean generated output." >&2
    exit 1
  fi
}

ltor_build_artifact() {
  echo "Building private alpha release artifact staging directory..."
  echo "Private alpha — unsigned — manual upload only. No GitHub Release created."
  echo "bundled_cef_requested: $(ltor_bundle_requested_text)"

  rm -rf "$OUTPUT_ROOT"
  mkdir -p "$OUTPUT_ROOT"

  if [ "${LTOR_INCLUDE_LOCAL_CEF_BUNDLE:-0}" = "1" ]; then
    echo "LTOR_INCLUDE_LOCAL_CEF_BUNDLE=1 — building standalone CEF app bundle first."
    if ! "$PACKAGE_BUILDER" --build-standalone-cef; then
      echo "error: standalone CEF macOS package build failed" >&2
      exit 1
    fi
    if [ ! -d "$ROOT/build/local-macos-alpha-package/L.T.O.R.app" ]; then
      echo "error: expected standalone app bundle missing after build" >&2
      exit 1
    fi
    ltor_validate_cef_request_boundary
    if ! LTOR_INCLUDE_LOCAL_CEF_BUNDLE=1 "$PACKAGE_BUILDER" --zip; then
      echo "error: zip creation failed after standalone build" >&2
      exit 1
    fi
  else
    echo "LTOR_INCLUDE_LOCAL_CEF_BUNDLE is not set — building default repo-local CEF launcher package."
    if ! LTOR_INCLUDE_LOCAL_CEF_BUNDLE=0 "$PACKAGE_BUILDER" --build-app; then
      echo "error: default local macOS app build failed" >&2
      exit 1
    fi
    ltor_validate_cef_request_boundary
    if ! LTOR_INCLUDE_LOCAL_CEF_BUNDLE=0 "$PACKAGE_BUILDER" --zip; then
      echo "error: local macOS package zip build failed" >&2
      echo "See docs/local-macos-alpha-package.md and docs/private-alpha-artifact-build.md" >&2
      exit 1
    fi
  fi

  if [ ! -f "$PACKAGE_ZIP" ]; then
    echo "error: expected package zip not found: $PACKAGE_ZIP" >&2
    exit 1
  fi

  ltor_validate_cef_request_boundary
  ltor_print_artifact_diagnostics "local-package-ready"

  cp "$PACKAGE_ZIP" "$ARTIFACT_ZIP"
  echo "Artifact: $ARTIFACT_ZIP"

  if ! command -v shasum >/dev/null 2>&1; then
    echo "error: shasum not found (required for CHECKSUMS.txt)" >&2
    exit 1
  fi

  {
    echo "# L.T.O.R private alpha artifact checksums (local generation only)"
    echo "# Experimental prototype — private alpha — not signed — not notarized"
    echo "# Generated: $(date -u +%Y-%m-%dT%H:%M:%SZ 2>/dev/null || date)"
    echo "# Does not guarantee anonymity. Manual validation required."
    echo
    (cd "$OUTPUT_ROOT" && shasum -a 256 "$(basename "$ARTIFACT_ZIP")")
  } >"$CHECKSUMS"
  echo "Checksums: $CHECKSUMS"

  {
    echo "<!-- Generated by scripts/build-private-alpha-artifact.sh -->"
    echo "<!-- Customize before manual private GitHub Release upload -->"
    echo "<!-- Git commit at generation: $(ltor_git_commit) -->"
    echo
    cat "$NOTES_TEMPLATE"
  } >"$RELEASE_NOTES"
  echo "Release notes: $RELEASE_NOTES"

  {
    echo "<!-- Generated by scripts/build-private-alpha-artifact.sh -->"
    echo "<!-- Complete checklist before manual upload -->"
    echo "<!-- Git commit at generation: $(ltor_git_commit) -->"
    echo
    cat "$CHECKLIST_TEMPLATE"
  } >"$ARTIFACT_CHECKLIST"
  echo "Artifact checklist: $ARTIFACT_CHECKLIST"

  artifact_size="$(wc -c <"$ARTIFACT_ZIP" | tr -d ' ')"
  bundled_cef_requested="$(ltor_bundle_requested_text)"
  bundled_cef_included="$(ltor_bool_text ltor_cef_macos_standalone_bundle_complete "$PACKAGE_APP")"
  bundled_cef_runtime_detected="$(ltor_bool_text ltor_cef_macos_runtime_detected "$PACKAGE_APP")"
  cef_framework_detected="$(ltor_bool_text ltor_cef_macos_framework_detected "$PACKAGE_APP")"
  generated_start_page_detected="$(ltor_bool_text ltor_cef_macos_start_page_detected "$PACKAGE_APP")"
  helper_count="$(ltor_cef_macos_count_helper_apps "$PACKAGE_APP")"
  generated_start_page_path="$(ltor_cef_macos_app_start_page_path "$PACKAGE_APP")"
  runtime_path="$(ltor_cef_macos_app_runtime_path "$PACKAGE_APP")"
  framework_path="$(ltor_cef_macos_app_framework_path "$PACKAGE_APP")"
  cat >"$BUILD_MANIFEST" <<EOF
L.T.O.R private alpha artifact build manifest
=============================================
Release name: v0.1.1-private-alpha
Release title: L.T.O.R v0.1.1 Private Alpha
Experimental prototype — private alpha — local unsigned package.
Does not guarantee anonymity. Not production ready.
Not signed. Not notarized. Not App Store ready.
Manual validation required. Private testing only.

Generated: $(date -u +%Y-%m-%dT%H:%M:%SZ 2>/dev/null || date)
Repository: $ROOT
Git commit: $(ltor_git_commit)
Project version: $(ltor_read_version)

Output directory: $OUTPUT_ROOT
Primary artifact: LTOR-macOS-private-alpha-unsigned.zip
Artifact size (bytes): $artifact_size
Package source: $PACKAGE_ZIP
Builder: scripts/build-private-alpha-artifact.sh --build

Bundled CEF requested: $bundled_cef_requested
Bundled CEF included: $bundled_cef_included
Bundled CEF runtime detected: $bundled_cef_runtime_detected
CEF framework detected: $cef_framework_detected
CEF helper app count: $helper_count
Generated start page detected: $generated_start_page_detected
Generated start page path: $generated_start_page_path
App bundle path: $PACKAGE_APP
Runtime path: $runtime_path
Framework path: $framework_path
Artifact zip path: $ARTIFACT_ZIP
Checksum path: $CHECKSUMS
Manifest path: $BUILD_MANIFEST

Companion files:
  CHECKSUMS.txt
  RELEASE-NOTES.md
  ARTIFACT-CHECKLIST.md

Boundaries:
  - No tag created by this script
  - No GitHub Release created by this script
  - No upload performed
  - No signing or notarization
  - CEF runtime bundled only when LTOR_INCLUDE_LOCAL_CEF_BUNDLE=1
  - Tor not bundled
  - Upload manually via private GitHub Release UI

See: $DOC
EOF
  echo "Build manifest: $BUILD_MANIFEST"
  ltor_print_artifact_diagnostics "staging-complete"

  echo
  echo "Private alpha artifact staging complete."
  echo
  echo "Next manual steps (maintainer only):"
  echo "  1. Review RELEASE-NOTES.md and ARTIFACT-CHECKLIST.md — customize as needed"
  echo "  2. Confirm repository is private and validation results are recorded"
  echo "  3. Upload LTOR-macOS-private-alpha-unsigned.zip via GitHub UI (private Release)"
  echo "  4. Optionally attach CHECKSUMS.txt and customized release notes"
  echo "  5. Do NOT use repo scripts to create tags or releases automatically"
  echo
  echo "This script did not upload, tag, sign, or notarize anything."
}

ltor_clean() {
  if [ -d "$OUTPUT_ROOT" ]; then
    rm -rf "$OUTPUT_ROOT"
    echo "Removed $OUTPUT_ROOT (normal file removal only; not secure deletion)."
  else
    echo "Nothing to clean: $OUTPUT_ROOT does not exist."
  fi
}

if [ "$#" -eq 0 ]; then
  MODE="--check-only"
else
  case "$1" in
    --check-only | --plan | --build | --clean)
      MODE="$1"
      ;;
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

case "$MODE" in
  --check-only)
    ltor_check_prerequisites
    ;;
  --plan)
    ltor_print_plan
    ltor_print_safe_footer
    ;;
  --build)
    ltor_build_artifact
    ltor_print_safe_footer
    ;;
  --clean)
    ltor_clean
    ;;
esac
