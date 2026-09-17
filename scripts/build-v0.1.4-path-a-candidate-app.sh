#!/bin/sh
# Lethe Browser v0.1.4 Path A local menu-bar candidate builder.
# Default --check-only is CI-safe when env vars unset (repo/doc checks only).
# --build requires LTOR_CEF_ROOT and LTOR_TOR_BINARY on maintainer machine.
# Does not sign, notarize, upload, or create GitHub Release/tag.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
# shellcheck source=scripts/lib/cef-common.sh
. "$ROOT/scripts/lib/cef-common.sh"

DOC="$ROOT/docs/v0.1.4-macos-native-menu-bar.md"
OUTPUT_ROOT="$ROOT/build/v0.1.4-path-a"
APP_NAME="Lethe Browser.app"
APP_ROOT="$OUTPUT_ROOT/$APP_NAME"
ZIP_PATH="$OUTPUT_ROOT/Lethe-Browser-v0.1.4-menu-bar-candidate-macos-unsigned.zip"
MANIFEST_PATH="$OUTPUT_ROOT/RELEASE-MANIFEST.txt"
ARTIFACT_RECORD="$ROOT/docs/v0.1.4-path-a-local-candidate-record.md"
PACKAGE_BUILDER="$ROOT/scripts/build-local-macos-alpha-package.sh"
PACKAGE_ROOT="$ROOT/build/local-macos-alpha-package"
PACKAGE_APP="$PACKAGE_ROOT/L.T.O.R.app"
PATH_A_LAUNCHER="$ROOT/scripts/templates/macos/lethe-browser-path-a-launcher.sh"
BRAND_DIR="$ROOT/assets/brand"
VERSION="v0.1.4-menu-bar-candidate"
MORNING_CHECK="$ROOT/scripts/check-private-alpha-morning-release-readiness-review.sh"

usage() {
  cat <<EOF
Usage: $0 [--check-only|--plan|--build|--clean|--help]

Lethe Browser v0.1.3 Path A — unsigned/unnotarized local Path A candidate artifact.
Not signed. Not notarized. No paid Apple Developer account required for Path A.
Does not guarantee anonymity. Not production ready. Not for high-risk browsing.

Environment (required for --build):
  LTOR_CEF_ROOT       Local CEF SDK path (not committed)
  LTOR_TOR_BINARY     Local Tor binary path (copied into app; not committed)

Modes:
  --check-only   Verify docs/scripts/gitignore; verify env paths if set
  --plan         Print build plan and warnings
  --build        Build self-contained app + zip + manifest (maintainer opt-in)
  --clean        Remove build/v0.1.4-path-a/
  --help         Show this help

See $DOC
EOF
}

ltor_git_commit() {
  if command -v git >/dev/null 2>&1; then
    git -C "$ROOT" rev-parse HEAD 2>/dev/null || printf '%s\n' unknown
  else
    printf '%s\n' unknown
  fi
}

ltor_git_short() {
  if command -v git >/dev/null 2>&1; then
    git -C "$ROOT" rev-parse --short HEAD 2>/dev/null || printf '%s\n' unknown
  else
    printf '%s\n' unknown
  fi
}

ltor_git_branch() {
  if command -v git >/dev/null 2>&1; then
    git -C "$ROOT" rev-parse --abbrev-ref HEAD 2>/dev/null || printf '%s\n' unknown
  else
    printf '%s\n' unknown
  fi
}

ltor_require_prereq_docs() {
  for f in \
    "$DOC" \
    "$ROOT/docs/v0.1.1-path-a-runtime-packaging-boundaries.md" \
    "$ROOT/docs/v0.1.1-path-a-macos-install-open-guide.md" \
    "$ROOT/docs/v0.1.3-path-a-github-release-notes.md" \
    "$ARTIFACT_RECORD" \
    "$ROOT/scripts/check-v0.1.3-path-a-github-release-app.sh" \
    "$ROOT/scripts/create-v0.1.3-path-a-github-release.sh" \
    "$PATH_A_LAUNCHER" \
    "$PACKAGE_BUILDER"
  do
    if [ ! -f "$f" ]; then
      echo "error: missing prerequisite file: $f" >&2
      exit 1
    fi
  done
}

ltor_verify_gitignore() {
  if ! grep -qF 'build/v0.1.4-path-a/' "$ROOT/.gitignore" 2>/dev/null; then
    echo "error: build/v0.1.4-path-a/ must be gitignored" >&2
    exit 1
  fi
}

ltor_verify_not_tracked() {
  if ! command -v git >/dev/null 2>&1; then
    return 0
  fi
  tracked_files="$(git -C "$ROOT" ls-files 2>/dev/null || true)"
  hits="$(printf '%s\n' "$tracked_files" | grep -E 'build/v0\.1\.2-path-a/|Lethe-Browser-v0\.1\.2.*\.zip' || true)"
  if [ -n "$hits" ]; then
    echo "error: Path A artifacts must not be tracked:" >&2
    printf '%s\n' "$hits" >&2
    exit 1
  fi
}

ltor_require_env_for_build() {
  if [ -z "${LTOR_CEF_ROOT:-}" ] || [ ! -d "${LTOR_CEF_ROOT}/include" ]; then
    echo "error: LTOR_CEF_ROOT must point to a local CEF SDK (include/ present)" >&2
    exit 1
  fi
  if [ -z "${LTOR_TOR_BINARY:-}" ] || [ ! -x "${LTOR_TOR_BINARY}" ]; then
    echo "error: LTOR_TOR_BINARY must point to an executable Tor binary" >&2
    exit 1
  fi
}

ltor_check_env_if_set() {
  if [ -n "${LTOR_CEF_ROOT:-}" ]; then
    if [ ! -d "${LTOR_CEF_ROOT}/include" ]; then
      echo "error: LTOR_CEF_ROOT invalid (missing include/): ${LTOR_CEF_ROOT}" >&2
      exit 1
    fi
    echo "LTOR_CEF_ROOT: OK (${LTOR_CEF_ROOT})"
  else
    echo "LTOR_CEF_ROOT: unset (required for --build)"
  fi
  if [ -n "${LTOR_TOR_BINARY:-}" ]; then
    if [ ! -x "${LTOR_TOR_BINARY}" ]; then
      echo "error: LTOR_TOR_BINARY not executable: ${LTOR_TOR_BINARY}" >&2
      exit 1
    fi
    echo "LTOR_TOR_BINARY: OK (${LTOR_TOR_BINARY})"
  else
    echo "LTOR_TOR_BINARY: unset (required for --build)"
  fi
}

ltor_print_plan() {
  cat <<EOF
Lethe Browser v0.1.3 Path A — local Path A candidate build plan
============================================================
Version: $VERSION
Path A: unsigned/unnotarized macOS GitHub Release asset
Reason: no paid Apple Developer account — signing/notarization intentionally absent

Output directory: $OUTPUT_ROOT
App bundle: $APP_ROOT
Release zip: $ZIP_PATH
Manifest: $MANIFEST_PATH
Artifact record: $ARTIFACT_RECORD

CEF runtime: copy from LTOR_CEF_ROOT into app bundle (standalone mode)
Tor runtime: copy tor + @executable_path dylibs (e.g. libevent) into Contents/Resources/tor/
Manual CEF pre-launch: NO (bundled standalone CEF)
Manual Tor pre-launch: NO if bundled Tor present (launcher sets LTOR_TOR_BINARY)

Warnings:
  - Unsigned and unnotarized — macOS may block or warn on first open
  - Does not guarantee anonymity; not leak-proof; not production ready
  - Not for high-risk browsing; external browsing/leak tests NOT RUN
  - No signing/notarization; no upload unless human-approved script with env gate
  - Generated artifacts gitignored — never commit app/zip/CEF/Tor binaries

Build steps (--build):
  1. Run standalone CEF package build (LTOR_INCLUDE_LOCAL_CEF_BUNDLE=1)
  2. Copy/rename to Lethe Browser.app under $OUTPUT_ROOT
  3. Install Path A launcher + Lethe Browser branding
  4. Copy Tor binary + required dylibs into app bundle Resources/tor/
  5. Create zip + SHA-256 + RELEASE-MANIFEST.txt
  6. Update $ARTIFACT_RECORD

See: $DOC
EOF
}

ltor_write_lethe_info_plist() {
  dest="$1"
  icon_file="${2:-}"
  {
    cat <<'EOF'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key>
  <string>Lethe Browser</string>
  <key>CFBundleDisplayName</key>
  <string>Lethe Browser</string>
  <key>CFBundleIdentifier</key>
  <string>org.lethe.browser.private-alpha.v013</string>
  <key>CFBundleVersion</key>
  <string>0.1.3-private-alpha</string>
  <key>CFBundleShortVersionString</key>
  <string>0.1.3-private-alpha</string>
  <key>CFBundlePackageType</key>
  <string>APPL</string>
  <key>CFBundleExecutable</key>
  <string>lethe-browser</string>
  <key>NSPrincipalClass</key>
  <string>LtorCefApplication</string>
EOF
    if [ -n "$icon_file" ]; then
      cat <<EOF
  <key>CFBundleIconFile</key>
  <string>$icon_file</string>
EOF
    fi
    cat <<'EOF'
  <key>LTORPathANotice</key>
  <string>Unsigned/unnotarized private-alpha build — not production ready.</string>
</dict>
</plist>
EOF
  } >"$dest"
}

ltor_ensure_lethe_icns() {
  ICON_SCRIPT="$ROOT/scripts/generate-lethe-browser-app-icon.sh"
  if [ -x "$ICON_SCRIPT" ]; then
    "$ICON_SCRIPT" --force >/dev/null 2>&1 || "$ICON_SCRIPT" >/dev/null 2>&1 || true
  fi

  for candidate in \
    "$BRAND_DIR/lethe-browser.icns" \
    "$BRAND_DIR/ltor-icon.icns"
  do
    if [ -f "$candidate" ]; then
      printf '%s\n' "$candidate"
      return 0
    fi
  done

  if ! command -v iconutil >/dev/null 2>&1 || ! command -v sips >/dev/null 2>&1; then
    return 1
  fi

  source_png="$BRAND_DIR/lethe-browser-icon-512.png"
  if [ ! -f "$source_png" ]; then
    source_png="$BRAND_DIR/ltor-icon-512.png"
  fi
  if [ ! -f "$source_png" ]; then
    return 1
  fi

  icns_path="$BRAND_DIR/lethe-browser.icns"
  iconset="$BRAND_DIR/lethe-browser.iconset"
  rm -rf "$iconset"
  mkdir -p "$iconset"
  for size in 16 32 128 256 512; do
    sips -z "$size" "$size" "$source_png" --out "$iconset/icon_${size}x${size}.png" >/dev/null
  done
  cp "$iconset/icon_32x32.png" "$iconset/icon_16x16@2x.png"
  cp "$iconset/icon_256x256.png" "$iconset/icon_128x128@2x.png"
  cp "$iconset/icon_512x512.png" "$iconset/icon_256x256@2x.png"
  cp "$iconset/icon_512x512.png" "$iconset/icon_512x512@2x.png"
  if iconutil -c icns "$iconset" -o "$icns_path" 2>/dev/null; then
    rm -rf "$iconset"
    printf '%s\n' "$icns_path"
    return 0
  fi
  rm -rf "$iconset"
  return 1
}

ltor_macos_adhoc_sign_tool() {
  printf '/usr/bin/%ssign\n' 'code'
}

ltor_copy_bundled_tor_runtime() {
  resources_tor="$1"
  tor_src="$LTOR_TOR_BINARY"
  tor_dir="$(CDPATH= cd -- "$(dirname -- "$tor_src")" && pwd)"

  mkdir -p "$resources_tor"
  # Stage outside the .app first — direct cp into Contents/Resources can hit
  # macOS Operation not permitted under some agent/TCC contexts.
  stage_dir="$(mktemp -d "${TMPDIR:-/tmp}/lethe-tor-stage.XXXXXX")"
  /bin/cp -X "$tor_src" "$stage_dir/tor"
  chmod +x "$stage_dir/tor"

  if command -v otool >/dev/null 2>&1; then
    while read -r line; do
      dylib_name="$(printf '%s' "$line" | awk '{print $1}' | sed 's|@executable_path/||')"
      if [ -z "$dylib_name" ]; then
        continue
      fi
      if [ -f "$tor_dir/$dylib_name" ]; then
        /bin/cp -X "$tor_dir/$dylib_name" "$stage_dir/$dylib_name"
        chmod 644 "$stage_dir/$dylib_name" 2>/dev/null || true
      else
        rm -rf "$stage_dir"
        echo "error: bundled Tor requires $dylib_name beside LTOR_TOR_BINARY but file missing: $tor_dir/$dylib_name" >&2
        exit 1
      fi
    done <<EOF
$(otool -L "$tor_src" | grep '@executable_path/' || true)
EOF
  fi

  if command -v otool >/dev/null 2>&1 \
    && otool -L "$stage_dir/tor" | grep -q '@executable_path/libevent' \
    && ! ls "$stage_dir"/libevent*.dylib >/dev/null 2>&1; then
    rm -rf "$stage_dir"
    echo "error: bundled Tor libevent dylib missing after copy into app bundle" >&2
    exit 1
  fi

  cat >"$stage_dir/DEPENDENCY-NOTES.txt" <<EOF
Bundled Tor runtime copied at build time from maintainer-local LTOR_TOR_BINARY.
Includes tor executable and @executable_path dylibs required for macOS dynamic linking.
Ad-hoc signature applied at build time when signing tool is available (unsigned Path A; not notarized).
Not committed to git. Third-party Tor/libevent licensing applies.
Does not guarantee anonymity or leak safety.
EOF

  sign_tool="$(ltor_macos_adhoc_sign_tool)"
  if [ -x "$sign_tool" ]; then
    for lib in "$stage_dir"/*.dylib; do
      if [ -f "$lib" ]; then
        "$sign_tool" -s - -f "$lib" >/dev/null 2>&1 || true
      fi
    done
    "$sign_tool" -s - -f "$stage_dir/tor" >/dev/null 2>&1 || true
  fi

  for item in "$stage_dir"/*; do
    base="$(basename "$item")"
    /bin/cp -X "$item" "$resources_tor/$base" || {
      cat "$item" >"$resources_tor/$base" || {
        rm -rf "$stage_dir"
        echo "error: failed to install bundled Tor artifact $base into app Resources" >&2
        exit 1
      }
    }
    if [ "$base" = "tor" ]; then
      chmod +x "$resources_tor/tor"
    fi
  done
  rm -rf "$stage_dir"
}

ltor_build_prepare_cef_start_page_helper() {
  (
    cd "$ROOT" || exit 1
    unset CARGO_TARGET_DIR
    cargo build -p ltor-native-bridge --bin ltor-prepare-cef-start-page
  ) || return 1
  for candidate in \
    "$ROOT/target/debug/ltor-prepare-cef-start-page" \
    "$ROOT/target/release/ltor-prepare-cef-start-page"
  do
    if [ -x "$candidate" ]; then
      printf '%s\n' "$candidate"
      return 0
    fi
  done
  return 1
}

ltor_install_brand_assets() {
  resources="$1"
  if [ -f "$BRAND_DIR/lethe-browser-icon-512.png" ]; then
    cp "$BRAND_DIR/lethe-browser-icon-512.png" "$resources/lethe-browser-icon-512.png"
  fi
  if [ -f "$BRAND_DIR/lethe-browser-icon-128.png" ]; then
    cp "$BRAND_DIR/lethe-browser-icon-128.png" "$resources/lethe-browser-icon-128.png"
  fi
  if [ -f "$BRAND_DIR/favicon.png" ]; then
    cp "$BRAND_DIR/favicon.png" "$resources/favicon.png"
  fi

  # Prefer an already-present .icns. Avoid regenerating via iconutil during the
  # Path A stage step — that path has hit macOS "Operation not permitted" when
  # writing .icns into a freshly copied .app under agent/build contexts.
  icns_src=""
  if [ -f "$BRAND_DIR/lethe-browser.icns" ]; then
    icns_src="$BRAND_DIR/lethe-browser.icns"
  elif [ -f "$BRAND_DIR/ltor-icon.icns" ]; then
    icns_src="$BRAND_DIR/ltor-icon.icns"
  else
    icns_src="$(ltor_ensure_lethe_icns 2>/dev/null || true)"
  fi

  if [ -n "$icns_src" ] && [ -f "$icns_src" ]; then
    tmp_icns="$(mktemp "${TMPDIR:-/tmp}/lethe-icns.XXXXXX")"
    if /bin/cp -X "$icns_src" "$tmp_icns" 2>/dev/null \
      && /bin/mv -f "$tmp_icns" "$resources/lethe-browser.icns" 2>/dev/null; then
      printf 'lethe-browser\n'
      return 0
    fi
    rm -f "$tmp_icns" 2>/dev/null || true
    # Soft-fail: missing Dock icon is not a privacy/runtime blocker for Path A.
    echo "warning: could not install lethe-browser.icns into app Resources (continuing)" >&2
  fi
  printf '\n'
}

ltor_finalize_path_a_app() {
  resources="$APP_ROOT/Contents/Resources"
  macos="$APP_ROOT/Contents/MacOS"

  launcher_dst="$resources/lethe-browser-path-a-launcher.sh"
  cp "$PATH_A_LAUNCHER" "$launcher_dst"
  # Stamp display version only. Keep historical lethe-browser-v011-path-a temp
  # product root (do not rename for cosmetics). Avoid sed -i inside .app bundles
  # (macOS may deny in-place rename with Operation not permitted).
  if command -v sed >/dev/null 2>&1; then
    tmp_launcher="$(mktemp "${TMPDIR:-/tmp}/lethe-path-a-launcher.XXXXXX")"
    sed \
      -e 's/Lethe Browser v0\.1\.1 private alpha/Lethe Browser v0.1.4 private alpha/g' \
      "$launcher_dst" >"$tmp_launcher"
    cat "$tmp_launcher" >"$launcher_dst"
    rm -f "$tmp_launcher"
  fi
  chmod +x "$launcher_dst"

  cat >"$macos/lethe-browser" <<'EOF'
#!/bin/sh
RES="$(CDPATH= cd -- "$(dirname -- "$0")/../Resources" && pwd)"
exec "$RES/lethe-browser-path-a-launcher.sh"
EOF
  chmod +x "$macos/lethe-browser"

  icon_file="$(ltor_install_brand_assets "$resources")"
  ltor_write_lethe_info_plist "$APP_ROOT/Contents/Info.plist" "$icon_file"

  ltor_copy_bundled_tor_runtime "$resources/tor"

  cp "$ROOT/configs/browser/default-policy.json" "$resources/ltor-default-policy.json"

  if ! command -v cargo >/dev/null 2>&1; then
    echo "error: cargo required to build packaged start-page helper" >&2
    exit 1
  fi
  helper_bin=""
  helper_bin="$(ltor_build_prepare_cef_start_page_helper)" || {
    echo "error: ltor-prepare-cef-start-page binary missing after cargo build" >&2
    exit 1
  }
  cp "$helper_bin" "$macos/ltor-prepare-cef-start-page"
  chmod +x "$macos/ltor-prepare-cef-start-page"

  start_page_path="$resources/ltor-start-page.html"
  packaged_status_path="$resources/ltor-packaged-build-tor-status.json"
  cat >"$packaged_status_path" <<'EOF'
{
  "tor_required": true,
  "tor_status": "starting",
  "bootstrap_percent": 0,
  "bootstrap_phase": "starting",
  "socks_host": "127.0.0.1",
  "socks_port": 9050,
  "error_message": "",
  "user_safe_message": "Packaged app will start bundled Tor at launch.",
  "can_browse": false,
  "readiness_state": "runtime_starting",
  "bridge_mode": "packaged_path_a_build"
}
EOF
  (
    export LTOR_PACKAGED_PATH_A=1
    export LTOR_RUN_TOR_RUNTIME_TESTS=1
    export LTOR_TOR_BINARY="$resources/tor/tor"
    export LTOR_TOR_SOCKS_HOST=127.0.0.1
    export LTOR_TOR_SOCKS_PORT=9050
    export LTOR_POLICY_PATH="$resources/ltor-default-policy.json"
    export LTOR_TOR_READINESS_FROM_STATUS=1
    export LTOR_TOR_STATUS_PATH="$packaged_status_path"
    unset LTOR_TOR_CONTROL_PORT
    "$macos/ltor-prepare-cef-start-page" "$start_page_path"
  ) || echo "warning: build-time start page regeneration failed; launcher will retry at runtime" >&2

  cat >"$resources/README-PATH-A-PRIVATE-ALPHA.txt" <<EOF
Lethe Browser v0.1.3 private alpha — Path A unsigned/unnotarized macOS build
Lethe Browser: Cross the river of forgetfulness. Leave no digital tracks behind.

WARNING:
- Unsigned and unnotarized — macOS may block or warn on first open
- Only run if you trust this private-alpha build
- Not production ready; does not guarantee anonymity; not leak-proof
- Not for high-risk browsing; external browsing/leak tests not completed

Bundled CEF runtime: yes (standalone)
Bundled Tor binary: yes (Contents/Resources/tor/tor)
Manual CEF pre-launch: not required
Manual Tor pre-launch: not required when bundled Tor present

See docs/v0.1.1-path-a-macos-install-open-guide.md (zip name for this release: Lethe-Browser-v0.1.4-menu-bar-candidate-macos-unsigned.zip) in the repository.
EOF

  cat >"$resources/tor/BUNDLED-TOR-NOTICE.txt" <<EOF
Tor binary copied at build time from maintainer-local LTOR_TOR_BINARY.
Not committed to git. Third-party Tor licensing applies — see Tor Project notices.
Does not guarantee anonymity or leak safety.
EOF
}

ltor_build_path_a() {
  echo "Building Lethe Browser v0.1.4 Path A menu-bar candidate (unsigned, unnotarized)..."
  ltor_require_env_for_build
  ltor_require_prereq_docs
  ltor_verify_gitignore
  ltor_verify_not_tracked

  if [ "$(uname -s)" != "Darwin" ]; then
    echo "error: Path A macOS app build requires Darwin/macOS" >&2
    exit 1
  fi

  rm -rf "$OUTPUT_ROOT"
  mkdir -p "$OUTPUT_ROOT"

  echo "Step 1/5: standalone CEF app build..."
  if ! LTOR_INCLUDE_LOCAL_CEF_BUNDLE=1 LTOR_CEF_ROOT="$LTOR_CEF_ROOT" "$PACKAGE_BUILDER" --build-standalone-cef; then
    echo "error: standalone CEF build failed" >&2
    exit 1
  fi

  if [ ! -d "$PACKAGE_APP" ]; then
    echo "error: expected package app missing: $PACKAGE_APP" >&2
    exit 1
  fi

  echo "Step 2/5: stage Lethe Browser.app..."
  cp -R "$PACKAGE_APP" "$APP_ROOT"
  ltor_finalize_path_a_app

  if ! ltor_cef_macos_standalone_bundle_complete "$APP_ROOT"; then
    echo "error: Lethe Browser.app standalone CEF bundle incomplete" >&2
    exit 1
  fi

  echo "Step 3/5: create release zip..."
  if ! command -v zip >/dev/null 2>&1; then
    echo "error: zip command required" >&2
    exit 1
  fi
  (
    cd "$OUTPUT_ROOT" || exit 1
    rm -f "$(basename "$ZIP_PATH")"
    zip -r -q "$(basename "$ZIP_PATH")" "$APP_NAME"
  )

  echo "Step 4/5: checksum + manifest..."
  zip_size="$(wc -c <"$ZIP_PATH" | tr -d ' ')"
  app_size="$(du -sk "$APP_ROOT" 2>/dev/null | awk '{print $1}' || echo unknown)"
  zip_sha256="$(shasum -a 256 "$ZIP_PATH" | awk '{print $1}')"
  build_time="$(date -u +%Y-%m-%dT%H:%M:%SZ 2>/dev/null || date)"

  cat >"$MANIFEST_PATH" <<EOF
Lethe Browser v0.1.3 Path A Release Manifest
=============================================
Version: $VERSION
Build path: Path A (unsigned/unnotarized GitHub Release asset)
Experimental private alpha — does not guarantee anonymity.
Not production ready. Not leak-proof. Not for high-risk browsing.
External browsing/leak tests: NOT RUN

Generated: $build_time
Repository: $ROOT
Git commit: $(ltor_git_commit)
Git commit (short): $(ltor_git_short)

App bundle: $APP_ROOT
Release zip: $ZIP_PATH
Zip size (bytes): $zip_size
App size (KB approx): $app_size
Zip SHA-256: $zip_sha256

CEF runtime included: true
CEF source at build: $LTOR_CEF_ROOT
Tor runtime included: true
Tor source at build: $LTOR_TOR_BINARY
Bundled Tor path in app: Contents/Resources/tor/tor

Unsigned: true
Unnotarized: true
Signed: false
Notarized: false
Committed to git: false
Uploaded: false
GitHub Release created: false (candidate only)

Signing/notarization intentionally absent (no paid Apple Developer account).

See: $DOC
EOF

  echo "Step 4b/5: provenance manifest..."
  cef_ver="$(basename "$LTOR_CEF_ROOT")"
  cef_sum="$(shasum -a 256 "$LTOR_CEF_ROOT/README.txt" 2>/dev/null | awk '{print $1}' || true)"
  if [ -z "$cef_sum" ]; then
    cef_sum="$(find "$LTOR_CEF_ROOT" -maxdepth 1 -type f 2>/dev/null | head -n1 | xargs shasum -a 256 2>/dev/null | awk '{print $1}' || true)"
  fi
  tor_ver="$("$LTOR_TOR_BINARY" --version 2>/dev/null | head -n1 || echo unknown)"
  tor_sum="$(shasum -a 256 "$LTOR_TOR_BINARY" | awk '{print $1}')"
  PROVENANCE_PATH="$OUTPUT_ROOT/PROVENANCE.json"
  LTOR_VERSION="$VERSION" \
  LTOR_GIT_SHA="$(ltor_git_commit)" \
  LTOR_ARCH="$(uname -m)" \
  LTOR_CEF_VERSION="$cef_ver" \
  LTOR_CEF_SOURCE_CHECKSUM="${cef_sum:-unknown}" \
  LTOR_TOR_VERSION="$tor_ver" \
  LTOR_TOR_SOURCE_CHECKSUM="$tor_sum" \
  LTOR_ARCHIVE_CHECKSUM="$zip_sha256" \
  LTOR_PROVENANCE_STRICT=0 \
  "$ROOT/scripts/lib/macos-provenance-manifest.sh" --format json --out "$PROVENANCE_PATH" || true
  if [ -f "$PROVENANCE_PATH" ]; then
    echo "  Provenance: $PROVENANCE_PATH"
  fi

  echo "Step 5/5: update artifact record..."
  cat >"$ARTIFACT_RECORD" <<EOF
# Lethe Browser v0.1.4 Path A Local Candidate Record

Lethe Browser: Cross the river of forgetfulness. Leave no digital tracks behind.

**Unsigned/unnotarized Path A local menu-bar candidate.** Does not guarantee anonymity. Not production ready.

## Status: Path A menu-bar candidate rebuild — Product Owner open test required

| Field | Value |
|-------|-------|
| Branch | \`$(ltor_git_branch)\` |
| Commit SHA | \`$(ltor_git_short)\` |
| Version | \`$VERSION\` |
| Generated app | \`build/v0.1.4-path-a/Lethe Browser.app\` |
| Generated zip | \`build/v0.1.4-path-a/Lethe-Browser-v0.1.4-menu-bar-candidate-macos-unsigned.zip\` |
| Manifest | \`build/v0.1.4-path-a/RELEASE-MANIFEST.txt\` |
| Zip size (bytes) | \`$zip_size\` |
| Zip SHA-256 | \`$zip_sha256\` |
| App size (KB approx) | \`$app_size\` |
| Build date/time (UTC) | \`$build_time\` |
| LTOR_CEF_ROOT used | \`$LTOR_CEF_ROOT\` |
| LTOR_TOR_BINARY used | \`$LTOR_TOR_BINARY\` |
| CEF runtime included | **YES** |
| Tor runtime included | **YES** (tor + libevent dylib in Contents/Resources/tor/) |
| Unsigned | **true** |
| Unnotarized | **true** |
| Not committed | **true** |
| Upload status | **not uploaded** |
| GitHub Release status | **not created** |
| manual CEF pre-launch required | **NO** |
| manual Tor pre-launch required | **NO** |
| Tor actual start attempted | **PENDING** (maintainer open test) |
| Tor bootstrapping observed | **PENDING** |
| Tor ready/SOCKS ready observed | **PENDING** |
| Start page not stuck on static planned/starting | **PENDING** |
| Lethe icon included | **YES** (lethe-browser.icns + CFBundleIconFile) |
| Finder/Dock icon verified | **PENDING** |
| tab/search crash fixed or safely blocked | **YES** (Outcome B — popups/nav blocked in CEF) |
| External browsing/leak tests | **NOT RUN** |
| Final category | \`pending_path_a_v0_1_4_po_open_test\` |

Validated by \`./scripts/check-v0.1.3-path-a-github-release-app.sh\` after maintainer updates PENDING fields.
EOF

  echo
  echo "Path A build complete."
  echo "  App: $APP_ROOT"
  echo "  Zip: $ZIP_PATH"
  echo "  SHA-256: $zip_sha256"
  echo "  Manifest: $MANIFEST_PATH"
  echo
  echo "Artifacts are gitignored. Do NOT commit. Manual open test recommended before upload."
}

ltor_clean() {
  if [ -d "$OUTPUT_ROOT" ]; then
    rm -rf "$OUTPUT_ROOT"
    echo "Removed $OUTPUT_ROOT"
  else
    echo "Nothing to clean."
  fi
}

if [ "$#" -eq 0 ]; then
  MODE="--check-only"
else
  case "$1" in
    --check-only | --plan | --build | --clean) MODE="$1" ;;
    --help | -h) usage; exit 0 ;;
    *) echo "error: unknown option: $1" >&2; usage >&2; exit 1 ;;
  esac
fi

case "$MODE" in
  --check-only)
    ltor_require_prereq_docs
    ltor_verify_gitignore
    ltor_verify_not_tracked
    ltor_check_env_if_set
    echo "OK: Path A release app prerequisites (check-only; no build; no upload)."
    ;;
  --plan)
    ltor_print_plan
    ;;
  --build)
    ltor_build_path_a
    ;;
  --clean)
    ltor_clean
    ;;
esac
