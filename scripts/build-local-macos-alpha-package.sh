#!/bin/sh
# Local unsigned macOS alpha package builder.
# Default --check-only is CI-safe. --build-app and --zip are explicit opt-in local actions.
# Does not sign, notarize, upload, tag, vendor CEF/Tor, or use the network.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
# shellcheck source=scripts/lib/cef-common.sh
. "$ROOT/scripts/lib/cef-common.sh"
DOC="$ROOT/docs/local-macos-alpha-package.md"
OUTPUT_ROOT="$ROOT/build/local-macos-alpha-package"
APP_ROOT="$OUTPUT_ROOT/L.T.O.R.app"
STANDALONE_CEF_BUILD_DIR="$ROOT/build/local-macos-standalone-cef"
ZIP_PATH="$OUTPUT_ROOT/LTOR-local-macos-alpha.zip"
LTOR_CEF_LAUNCHER_TEMPLATE="$ROOT/scripts/templates/macos/ltor-local-cef-launcher.sh"
BRAND_DIR="$ROOT/assets/brand"

usage() {
  cat <<EOF
Usage: $0 [--check-only|--plan|--build-app|--build-standalone-cef|--zip|--clean|--help]

Modes:
  --check-only           Run CI-safe doc/build validator (default)
  --plan                 Print local unsigned package build plan
  --build-app            Build local unsigned L.T.O.R.app (repo-local CEF launcher)
  --build-standalone-cef Build L.T.O.R.app with bundled CEF (local SDK required; macOS only)
  --zip                  Build .app if needed, then create local LTOR-local-macos-alpha.zip
  --clean                Remove build/local-macos-alpha-package/ only (normal file removal)
  --help                 Show this help

Local unsigned package — private/developer testing only.
Not signed. Not notarized. Not production ready. Does not guarantee anonymity.
No network calls. No upload. No tags/releases. Tor not bundled.
--build-standalone-cef copies CEF into build/ only (not committed to git).

See $DOC
EOF
}

ltor_read_version() {
  if [ -f "$ROOT/Cargo.toml" ]; then
    sed -n 's/^version = "\(.*\)"/\1/p' "$ROOT/Cargo.toml" | head -n 1
  else
    printf '%s\n' "0.1.0-local-alpha"
  fi
}

ltor_print_safe_footer() {
  cat <<'EOF'

Local unsigned package — manual validation required.
Does not guarantee anonymity. Not production ready.
Not intended for high-risk browsing. Not signed. Not notarized.
Output is gitignored under build/local-macos-alpha-package/
EOF
}

ltor_print_plan() {
  local version="$(ltor_read_version)"
  local commit="unknown"
  if command -v git >/dev/null 2>&1; then
    commit="$(git -C "$ROOT" rev-parse --short HEAD 2>/dev/null || echo unknown)"
  fi

  cat <<EOF
L.T.O.R local unsigned macOS alpha package — build plan
=======================================================
Experimental prototype — does not guarantee anonymity.
Local unsigned package for private/developer testing only.

Git release readiness note: This is an unsigned, unnotarized local alpha package.
It does not guarantee anonymity and is not production ready.

Recommended before --build-app:
  1. ./scripts/run-local-alpha-runtime-validation.sh --check-only
  2. ./scripts/run-local-alpha-runtime-validation.sh --detect
  3. ./scripts/run-local-alpha-runtime-validation.sh --manual-plan
  4. Record results in docs/templates/local-alpha-runtime-validation-results.md

Build steps (--build-app):
  1. Create build/local-macos-alpha-package/L.T.O.R.app/
  2. Write Contents/Info.plist (unsigned local alpha identifiers)
  3. Write Contents/MacOS/ltor entry (exec Resources/ltor-local-cef-launcher.sh)
  4. Install Contents/Resources/ltor-local-cef-launcher.sh (local CEF path)
  5. Write Contents/Resources/README-LOCAL-ALPHA.txt
  6. Copy or generate Contents/Resources/start.html
  7. Copy brand icon assets (ltor-icon-1024.png, favicon.png; optional ltor-icon.icns)
  8. Write CEF/Tor dependency notes (not bundled)
  9. Write BUILD-NOTES.txt

Launcher behavior:
  - Attempts scripts/run-local-cef-demo.sh --start-page (local CEF runtime path)
  - Does NOT open Safari/default browser for start.html
  - Fails with instructions if CEF SDK is missing

Optional (--zip):
  Create build/local-macos-alpha-package/LTOR-local-macos-alpha.zip

Boundaries:
  - Not signed. Not notarized. Not a public release.
  - No DMG. No upload. No tags. No network calls.
  - CEF SDK and Tor are not vendored.

Version: $version
Git: $commit
Release mode: local-alpha (unsigned, developer testing only)

See: $DOC
EOF
}

ltor_resolve_start_html() {
  dest="$1"
  generated="$ROOT/build/local-cef-demo/generated/start_page.html"
  if [ -f "$generated" ]; then
    cp "$generated" "$dest"
    echo "start.html: copied from build/local-cef-demo/generated/start_page.html"
    return 0
  fi
  cat >"$dest" <<'EOF'
<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <title>L.T.O.R Local Alpha</title>
</head>
<body>
  <h1>L.T.O.R local unsigned macOS alpha package</h1>
  <p>Experimental prototype — does not guarantee anonymity.</p>
  <p>Local testing only. Not signed. Not notarized. Not production ready.</p>
  <p>Manual validation required. Install CEF and Tor separately.</p>
  <p>See docs/local-macos-alpha-package.md</p>
</body>
</html>
EOF
  echo "start.html: generated local alpha placeholder"
}

ltor_install_cef_launcher() {
  dest="$1"
  if [ ! -f "$LTOR_CEF_LAUNCHER_TEMPLATE" ]; then
    echo "error: missing CEF launcher template: $LTOR_CEF_LAUNCHER_TEMPLATE" >&2
    exit 1
  fi
  cp "$LTOR_CEF_LAUNCHER_TEMPLATE" "$dest"
  chmod +x "$dest"
}

ltor_install_brand_assets() {
  resources="$1"
  installed=0

  if [ -f "$BRAND_DIR/ltor-icon-1024.png" ]; then
    cp "$BRAND_DIR/ltor-icon-1024.png" "$resources/ltor-icon-1024.png"
    installed=1
  fi
  if [ -f "$BRAND_DIR/favicon.png" ]; then
    cp "$BRAND_DIR/favicon.png" "$resources/favicon.png"
    installed=1
  fi
  if [ -f "$BRAND_DIR/ltor-icon.icns" ]; then
    cp "$BRAND_DIR/ltor-icon.icns" "$resources/ltor-icon.icns"
    installed=1
  fi

  if [ "$installed" -eq 1 ]; then
    echo "brand assets: copied from assets/brand/ (brand asset only; not a security guarantee)"
  else
    echo "brand assets: none found in assets/brand/ (optional)"
  fi
}

ltor_print_app_bundle_diagnostics() {
  label="$1"
  bundled_cef_requested="$2"
  runtime_path="$(ltor_cef_macos_app_runtime_path "$APP_ROOT")"
  framework_path="$(ltor_cef_macos_app_framework_path "$APP_ROOT")"
  generated_start_page_path="$(ltor_cef_macos_app_start_page_path "$APP_ROOT")"
  helper_count="$(ltor_cef_macos_count_helper_apps "$APP_ROOT")"
  bundled_cef_runtime_detected=false
  cef_framework_detected=false
  generated_start_page_detected=false
  bundled_cef_included=false

  if ltor_cef_macos_runtime_detected "$APP_ROOT"; then
    bundled_cef_runtime_detected=true
  fi
  if ltor_cef_macos_framework_detected "$APP_ROOT"; then
    cef_framework_detected=true
  fi
  if ltor_cef_macos_start_page_detected "$APP_ROOT"; then
    generated_start_page_detected=true
  fi
  if ltor_cef_macos_standalone_bundle_complete "$APP_ROOT"; then
    bundled_cef_included=true
  fi

  echo
  echo "Local macOS package diagnostics ($label):"
  echo "  bundled_cef_requested: $bundled_cef_requested"
  echo "  bundled_cef_included: $bundled_cef_included"
  echo "  bundled_cef_runtime_detected: $bundled_cef_runtime_detected"
  echo "  cef_framework_detected: $cef_framework_detected"
  echo "  helper_app_count: $helper_count"
  echo "  generated_start_page_detected: $generated_start_page_detected"
  echo "  generated_start_page_path: $generated_start_page_path"
  echo "  app_bundle_path: $APP_ROOT"
  echo "  zip_path: $ZIP_PATH"
  echo "  runtime_path: $runtime_path"
  echo "  framework_path: $framework_path"
}

ltor_write_info_plist() {
  version="$1"
  resources="$2"
  dest="$3"
  {
    cat <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key>
  <string>L.T.O.R</string>
  <key>CFBundleDisplayName</key>
  <string>L.T.O.R (Local Alpha)</string>
  <key>CFBundleIdentifier</key>
  <string>org.ltor.prototype.local-alpha</string>
  <key>CFBundleVersion</key>
  <string>${version}-local-alpha</string>
  <key>CFBundleShortVersionString</key>
  <string>${version}-local-alpha</string>
  <key>CFBundlePackageType</key>
  <string>APPL</string>
  <key>CFBundleExecutable</key>
  <string>ltor</string>
EOF
    if [ -f "$resources/ltor-icon.icns" ]; then
      cat <<'EOF'
  <key>CFBundleIconFile</key>
  <string>ltor-icon</string>
EOF
    fi
    cat <<'EOF'
  <key>LTORLocalAlphaNotice</key>
  <string>Unsigned local alpha test package — not a public release.</string>
</dict>
</plist>
EOF
  } >"$dest"
}

ltor_build_app() {
  version="$(ltor_read_version)"
  commit="unknown"
  if command -v git >/dev/null 2>&1; then
    commit="$(git -C "$ROOT" rev-parse --short HEAD 2>/dev/null || echo unknown)"
  fi

  ALPHA_NOTICE="L.T.O.R local unsigned macOS alpha package.
Experimental prototype — does not guarantee anonymity.
Local unsigned package for private/developer testing only.
Not signed. Not notarized. Not App Store ready. Not production ready.
Manual validation required. Best-effort cleanup only — not secure deletion.
Does not claim leak-free behavior or fingerprint-proofing.
Default package mode does not bundle CEF. Standalone CEF mode copies CEF runtime files into build/ only.
Tor is NOT bundled. Install Tor separately for runtime validation.
See docs/local-macos-alpha-package.md"

  rm -rf "$APP_ROOT"
  mkdir -p \
    "$APP_ROOT/Contents/MacOS" \
    "$APP_ROOT/Contents/Resources/cef" \
    "$APP_ROOT/Contents/Resources/tor"

  ltor_install_brand_assets "$APP_ROOT/Contents/Resources"
  ltor_write_info_plist "$version" "$APP_ROOT/Contents/Resources" "$APP_ROOT/Contents/Info.plist"

  cat >"$APP_ROOT/Contents/MacOS/ltor" <<'EOF'
#!/bin/sh
# Local unsigned alpha app entry — delegates to CEF launcher in Resources.
# Does not open Safari/default browser. See ltor-local-cef-launcher.sh.
RES="$(CDPATH= cd -- "$(dirname -- "$0")/../Resources" && pwd)"
LAUNCHER="$RES/ltor-local-cef-launcher.sh"
if [ ! -x "$LAUNCHER" ]; then
  echo "error: missing CEF launcher script: $LAUNCHER" >&2
  echo "Rebuild: ./scripts/build-local-macos-alpha-package.sh --build-app" >&2
  exit 1
fi
exec "$LAUNCHER"
EOF
  chmod +x "$APP_ROOT/Contents/MacOS/ltor"

  ltor_install_cef_launcher "$APP_ROOT/Contents/Resources/ltor-local-cef-launcher.sh"
  printf '%s\n' "$ROOT" >"$APP_ROOT/Contents/Resources/LTOR_REPO_ROOT_hint.txt"

  cat >"$APP_ROOT/Contents/Resources/README-LOCAL-ALPHA.txt" <<EOF
$ALPHA_NOTICE

Built from commit: $commit
Version: $version-local-alpha

macOS may warn when opening unsigned local apps — use right-click -> Open if needed.

App launcher: Contents/Resources/ltor-local-cef-launcher.sh
  - Attempts local CEF runtime via scripts/run-local-cef-demo.sh --start-page
  - Does NOT open Safari/default browser for start.html
  - Fails with instructions if CEF SDK is missing (not bundled)

Validate docs: ./scripts/check-local-macos-alpha-package.sh
CEF launcher check: ./scripts/check-local-cef-app-launcher-package.sh
Brand icons: assets/brand/ (ltor-icon-1024.png, favicon.png; brand asset only)
Runtime validation: docs/local-alpha-runtime-validation.md
EOF

  ltor_resolve_start_html "$APP_ROOT/Contents/Resources/start.html"

  cat >"$APP_ROOT/Contents/Resources/cef/DEPENDENCY-NOTES.txt" <<EOF
$ALPHA_NOTICE

CEF SDK files are NOT vendored in this repository.
Default package mode does not bundle CEF runtime files.
Standalone CEF mode copies runtime framework/helper files into build/ only.
Install the SDK locally and set LTOR_CEF_ROOT when building linked runtime binaries.
See apps/desktop/cef/README.md and docs/cef-local-build.md
EOF

  cat >"$APP_ROOT/Contents/Resources/tor/DEPENDENCY-NOTES.txt" <<EOF
$ALPHA_NOTICE

Tor is NOT bundled in this local unsigned package.
Install Tor separately for local runtime validation.
See docs/tor-runtime.md and docs/local-alpha-runtime-validation.md
EOF

  cat >"$OUTPUT_ROOT/BUILD-NOTES.txt" <<EOF
$ALPHA_NOTICE

Generated: $(date -u +%Y-%m-%dT%H:%M:%SZ 2>/dev/null || date)
Output: $APP_ROOT
Git commit: $commit

This directory is gitignored. Do not commit package output.
Not a public release. Not signed. Not notarized.
EOF

  echo "Built local unsigned app bundle: $APP_ROOT"
  ltor_print_app_bundle_diagnostics "default-app" "false"
}

ltor_build_standalone_cef_app() {
  if [ "$(uname -s)" != "Darwin" ]; then
    echo "error: --build-standalone-cef requires macOS." >&2
    exit 1
  fi

  cef_root=""
  if [ -n "${LTOR_CEF_ROOT:-}" ] && [ -d "${LTOR_CEF_ROOT}/include" ]; then
    cef_root="$LTOR_CEF_ROOT"
  elif cef_root="$(ltor_find_cef_root "$ROOT" 2>/dev/null)"; then
    :
  else
    echo "error: local CEF SDK required for standalone bundle build." >&2
    ltor_print_cef_sdk_missing "docs/cef-local-build.md"
    exit 1
  fi

  echo "Building local unsigned standalone CEF macOS app bundle..."
  echo "Not signed. Not notarized. Local testing only."
  echo "CEF framework will be copied into build/ (not committed)."
  echo "LTOR_CEF_ROOT=$cef_root"
  echo

  if ! command -v cargo >/dev/null 2>&1; then
    echo "error: cargo is required to prepare the Tor-gated start page." >&2
    exit 1
  fi
  if ! command -v cmake >/dev/null 2>&1; then
    echo "error: cmake is required to build linked ltor-cef-runtime." >&2
    exit 1
  fi

  ltor_prepare_cef_start_page "$ROOT"
  start_page="$(ltor_cef_generated_start_page_path "$ROOT")"

  if ! ltor_build_linked_cef_runtime "$ROOT" "$STANDALONE_CEF_BUILD_DIR" "$cef_root"; then
    exit 1
  fi

  ltor_build_app

  if ! ltor_stage_macos_cef_bundle_contents "$APP_ROOT" "$STANDALONE_CEF_BUILD_DIR" "$cef_root" "$start_page"; then
    exit 1
  fi

  version="$(ltor_read_version)"
  commit="unknown"
  if command -v git >/dev/null 2>&1; then
    commit="$(git -C "$ROOT" rev-parse --short HEAD 2>/dev/null || echo unknown)"
  fi

  framework_used="Release"
  if [ ! -f "$cef_root/Release/Chromium Embedded Framework.framework/Chromium Embedded Framework" ]; then
    framework_used="Debug (Release framework binary missing locally)"
  fi

  cat >>"$APP_ROOT/Contents/Resources/README-LOCAL-ALPHA.txt" <<EOF

Standalone CEF bundle (local unsigned):
  - Bundled runtime: Contents/MacOS/ltor-cef-runtime
  - Bundled framework: Contents/Frameworks/Chromium Embedded Framework.framework
  - Helper apps: Contents/Frameworks/ltor-cef-runtime Helper*.app
  - Start page: Contents/Resources/ltor-start-page.html
  - CEF source at build time: $cef_root ($framework_used)
  - Does not require LTOR_CEF_ROOT or repo checkout at runtime
  - Tor is NOT bundled. External browsing is not enabled.
  - macOS quarantine may block first launch — try: xattr -dr com.apple.quarantine L.T.O.R.app
EOF

  cat >"$OUTPUT_ROOT/BUILD-NOTES.txt" <<EOF
L.T.O.R local unsigned standalone CEF macOS app bundle
Experimental prototype — does not guarantee anonymity.
Not signed. Not notarized. Not production ready. Manual validation required.

Generated: $(date -u +%Y-%m-%dT%H:%M:%SZ 2>/dev/null || date)
Output: $APP_ROOT
Git commit: $commit
Version: $version-local-alpha
Build mode: standalone-cef
LTOR_CEF_ROOT at build time: $cef_root
CEF framework source: $framework_used

This directory is gitignored. Do not commit package output or CEF binaries.
Not a public release. Tor is not bundled.
EOF

  echo
  echo "Built standalone unsigned app bundle: $APP_ROOT"
  echo "Run: $APP_ROOT/Contents/MacOS/ltor"
  echo "Optional quarantine cleanup: xattr -dr com.apple.quarantine \"$APP_ROOT\""
  ltor_print_app_bundle_diagnostics "standalone-cef" "true"
}

ltor_build_zip() {
  if ! command -v zip >/dev/null 2>&1; then
    echo "error: zip command not found (required for --zip)" >&2
    exit 1
  fi
  if [ "${LTOR_INCLUDE_LOCAL_CEF_BUNDLE:-0}" = "1" ]; then
    if [ ! -d "$APP_ROOT/Contents/Frameworks/Chromium Embedded Framework.framework" ]; then
      echo "Standalone CEF bundle missing — building with --build-standalone-cef ..."
      ltor_build_standalone_cef_app
    fi
  else
    if [ -d "$APP_ROOT" ]; then
      echo "Refreshing default app bundle before zip to avoid stale standalone CEF output."
    else
      echo "App bundle missing — building first..."
    fi
    ltor_build_app
  fi
  (
    cd "$OUTPUT_ROOT" || exit 1
    rm -f "$(basename "$ZIP_PATH")"
    zip -r -q "$(basename "$ZIP_PATH")" "L.T.O.R.app" BUILD-NOTES.txt
  )
  echo "Created local private test archive: $ZIP_PATH"
  echo "Local/private test output only — not a public release."
  if [ "${LTOR_INCLUDE_LOCAL_CEF_BUNDLE:-0}" = "1" ]; then
    ltor_print_app_bundle_diagnostics "zip" "true"
  else
    ltor_print_app_bundle_diagnostics "zip" "false"
  fi
  if command -v shasum >/dev/null 2>&1; then
    archive_sha="$(shasum -a 256 "$ZIP_PATH" | awk '{print $1}')"
    echo "SHA256: $archive_sha"
    echo "$archive_sha  $(basename "$ZIP_PATH")" > "$ZIP_PATH.sha256"
    echo "Checksum file: $ZIP_PATH.sha256"
  fi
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
    --check-only | --plan | --build-app | --build-standalone-cef | --zip | --clean)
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
    exec "$ROOT/scripts/check-local-macos-alpha-package.sh"
    ;;
  --plan)
    ltor_print_plan
    ltor_print_safe_footer
    ;;
  --build-app)
    echo "Building local unsigned macOS alpha package..."
    echo "Not signed. Not notarized. Local testing only."
    ltor_build_app
    ltor_print_safe_footer
    ;;
  --build-standalone-cef)
    ltor_build_standalone_cef_app
    ltor_print_safe_footer
    ;;
  --zip)
    echo "Creating local unsigned macOS alpha zip..."
    echo "Local/private test output only — not a public release."
    ltor_build_zip
    ltor_print_safe_footer
    ;;
  --clean)
    ltor_clean
    ;;
esac
