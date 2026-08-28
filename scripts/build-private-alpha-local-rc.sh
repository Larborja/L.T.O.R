#!/bin/sh
# Local private-alpha release-candidate build helper.
# Default --check-only is CI-safe. --build is explicit opt-in on a maintainer machine.
# Does not create GitHub Releases, uploads, signing, notarization, or network calls.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
DOC="$ROOT/docs/private-alpha-local-release-candidate-build-batch.md"
OUTPUT_ROOT="$ROOT/build/private-alpha-release-candidate"
RC_ZIP="$OUTPUT_ROOT/Lethe-Browser-private-alpha-rc-unsigned.zip"
RC_MANIFEST="$OUTPUT_ROOT/RC-BUILD-MANIFEST.txt"
PACKAGE_BUILDER="$ROOT/scripts/build-local-macos-alpha-package.sh"
PACKAGE_ROOT="$ROOT/build/local-macos-alpha-package"
PACKAGE_APP="$PACKAGE_ROOT/L.T.O.R.app"
PACKAGE_ZIP="$PACKAGE_ROOT/LTOR-local-macos-alpha.zip"
BATCH_CHECK="$ROOT/scripts/check-private-alpha-local-release-candidate-build-batch.sh"

usage() {
  cat <<EOF
Usage: $0 [--check-only|--plan|--build|--clean|--help]

Modes:
  --check-only   Run CI-safe RC precondition checks (default)
  --plan         Print local RC build plan
  --build        Build local unsigned RC under build/private-alpha-release-candidate/
  --clean        Remove build/private-alpha-release-candidate/ only
  --help         Show this help

Environment:
  LTOR_INCLUDE_LOCAL_CEF_BUNDLE=1   Bundle local CEF into .app (requires LTOR_CEF_ROOT)

Private alpha — local unsigned RC — not for distribution.
Not signed. Not notarized. Not production ready. Does not guarantee anonymity.
No GitHub Release. No upload. No commit of artifacts.

See $DOC
EOF
}

ltor_print_safe_footer() {
  cat <<'EOF'

Lethe Browser private-alpha local RC — manual validation required.
Local/private-alpha/unsigned/unnotarized — NOT for distribution.
Does not guarantee anonymity. Not production ready.
No GitHub Release. No upload. Output is gitignored.
Public release remains BLOCKED until release safety audit pass.
EOF
}

ltor_print_plan() {
  cat <<EOF
Lethe Browser private-alpha local RC build — plan
=================================================
Experimental prototype — private alpha — does not guarantee anonymity.
Local unsigned RC candidate for private maintainer testing only.

Prerequisites (--check-only):
  ./scripts/check-private-alpha-local-release-candidate-build-batch.sh
  ./scripts/check-private-alpha-standalone-packaging-warning-batch.sh
  ./scripts/check-private-alpha-local-app-tor-proxy-smoke-record.sh
  ./scripts/check-private-alpha-cef-tor-proxy-readiness-record.sh
  ./scripts/check-private-alpha-tor-socks-readiness-record.sh
  ./scripts/check-private-alpha-tor-bootstrap-manual-run-record-3.sh
  ./scripts/check-lethe-browser-brand-assets.sh

Build steps (--build, maintainer machine only):
  1. Verify working tree clean (except ignored build/ output)
  2. Run all RC precondition checks
  3. Run ./scripts/build-local-macos-alpha-package.sh --build-app and --zip
     Or with LTOR_INCLUDE_LOCAL_CEF_BUNDLE=1 + LTOR_CEF_ROOT for bundled CEF
  4. Copy zip to:
     build/private-alpha-release-candidate/Lethe-Browser-private-alpha-rc-unsigned.zip
  5. Write RC-BUILD-MANIFEST.txt (local metadata; no secrets)

Generated files (gitignored):
  build/private-alpha-release-candidate/Lethe-Browser-private-alpha-rc-unsigned.zip
  build/private-alpha-release-candidate/RC-BUILD-MANIFEST.txt

Boundaries:
  - No signing or notarization
  - No GitHub Release or upload
  - No commit of artifacts
  - No live Tor, browsing, or leak tests
  - No osascript/AppleScript/System Events/Accessibility/Keychain/lldb
  - Tor not bundled; CEF bundled only when LTOR_INCLUDE_LOCAL_CEF_BUNDLE=1

See: $DOC
EOF
}

ltor_git_commit() {
  if command -v git >/dev/null 2>&1; then
    git -C "$ROOT" rev-parse --short HEAD 2>/dev/null || printf '%s\n' unknown
  else
    printf '%s\n' unknown
  fi
}

ltor_check_prerequisites() {
  "$BATCH_CHECK"
  "$ROOT/scripts/check-private-alpha-standalone-packaging-warning-batch.sh"
  "$ROOT/scripts/check-private-alpha-local-app-tor-proxy-smoke-record.sh"
  "$ROOT/scripts/check-private-alpha-cef-tor-proxy-readiness-record.sh"
  "$ROOT/scripts/check-private-alpha-tor-socks-readiness-record.sh"
  "$ROOT/scripts/check-private-alpha-tor-bootstrap-manual-run-record-3.sh"
  "$ROOT/scripts/check-lethe-browser-brand-assets.sh"
}

ltor_require_clean_worktree() {
  if ! command -v git >/dev/null 2>&1; then
    return 0
  fi
  if ! git -C "$ROOT" rev-parse --is-inside-work-tree >/dev/null 2>&1; then
    return 0
  fi
  dirty="$(git -C "$ROOT" status --porcelain | grep -v '^.. build/' || true)"
  if [ -n "$dirty" ]; then
    echo "error: working tree is dirty; commit or stash changes before --build" >&2
    echo "$dirty" >&2
    exit 1
  fi
}

ltor_require_cef_root_if_bundled() {
  if [ "${LTOR_INCLUDE_LOCAL_CEF_BUNDLE:-0}" = "1" ] && [ -z "${LTOR_CEF_ROOT:-}" ]; then
    echo "error: LTOR_INCLUDE_LOCAL_CEF_BUNDLE=1 requires LTOR_CEF_ROOT" >&2
    exit 1
  fi
}

ltor_build_rc() {
  echo "Building Lethe Browser private-alpha local RC (unsigned, unnotarized)..."
  echo "WARNING: local/private-alpha/unsigned/unnotarized — NOT for distribution."
  echo "Public release remains BLOCKED until release safety audit pass."

  ltor_require_clean_worktree
  ltor_check_prerequisites
  ltor_require_cef_root_if_bundled

  rm -rf "$OUTPUT_ROOT"
  mkdir -p "$OUTPUT_ROOT"

  if [ "${LTOR_INCLUDE_LOCAL_CEF_BUNDLE:-0}" = "1" ]; then
    echo "LTOR_INCLUDE_LOCAL_CEF_BUNDLE=1 — building standalone CEF app bundle first."
    if ! "$PACKAGE_BUILDER" --build-standalone-cef; then
      echo "error: standalone CEF macOS package build failed" >&2
      exit 1
    fi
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
    if ! LTOR_INCLUDE_LOCAL_CEF_BUNDLE=0 "$PACKAGE_BUILDER" --zip; then
      echo "error: local macOS package zip build failed" >&2
      exit 1
    fi
  fi

  if [ ! -f "$PACKAGE_ZIP" ]; then
    echo "error: expected package zip not found: $PACKAGE_ZIP" >&2
    exit 1
  fi

  cp "$PACKAGE_ZIP" "$RC_ZIP"
  artifact_size="$(wc -c <"$RC_ZIP" | tr -d ' ')"
  cat >"$RC_MANIFEST" <<EOF
Lethe Browser private-alpha local RC build manifest
===================================================
Experimental prototype — private alpha — local unsigned RC.
Does not guarantee anonymity. Not production ready.
Not signed. Not notarized. Not for distribution.
Manual validation required. Public release BLOCKED.

Generated: $(date -u +%Y-%m-%dT%H:%M:%SZ 2>/dev/null || date)
Repository: $ROOT
Git commit: $(ltor_git_commit)
Output directory: $OUTPUT_ROOT
Primary artifact: Lethe-Browser-private-alpha-rc-unsigned.zip
Artifact size (bytes): $artifact_size
Package source: $PACKAGE_ZIP
App bundle path: $PACKAGE_APP
Builder: scripts/build-private-alpha-local-rc.sh --build
LTOR_INCLUDE_LOCAL_CEF_BUNDLE: ${LTOR_INCLUDE_LOCAL_CEF_BUNDLE:-0}
LTOR_CEF_ROOT: ${LTOR_CEF_ROOT:-unset}

Boundaries:
  - Unsigned and unnotarized
  - Not uploaded
  - Not a GitHub release
  - Not committed to git
  - Repo remains private
  - Release safety audit still required
  - External browsing/leak tests not run

See: $DOC
EOF

  echo "RC artifact: $RC_ZIP"
  echo "RC manifest: $RC_MANIFEST"
  echo
  echo "Local RC build complete. Artifact is gitignored and must NOT be committed."
  echo "Fill docs/private-alpha-local-release-candidate-build-record.md with local_rc_build_created_blocked."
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
    ltor_build_rc
    ltor_print_safe_footer
    ;;
  --clean)
    ltor_clean
    ;;
esac
