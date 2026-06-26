#!/bin/sh
# L.T.O.R local CEF launcher for unsigned macOS alpha package.
# Prefers bundled CEF runtime inside the .app when present.
# Falls back to repo-local CEF demo path. Does not open Safari/default browser.

set -eu

LTOR_APP_RESOURCES="$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)"
LTOR_APP_BUNDLE="$(CDPATH= cd -- "$LTOR_APP_RESOURCES/../.." && pwd)"
LTOR_APP_CONTENTS="$(CDPATH= cd -- "$LTOR_APP_RESOURCES/.." && pwd)"
LTOR_MACOS="$(CDPATH= cd -- "$LTOR_APP_RESOURCES/../MacOS" && pwd)"
LTOR_CEF_RUNTIME_NAME="ltor-cef-runtime"

ltor_print_banner() {
  cat <<'EOF'
L.T.O.R local unsigned macOS alpha package — CEF launcher path
Experimental prototype — does not guarantee anonymity.
Manual validation required. Not production ready. Not signed. Not notarized.
External browsing is not enabled. Tor is not launched by this launcher.
EOF
}

ltor_bundled_runtime_path() {
  printf '%s/%s\n' "$LTOR_MACOS" "$LTOR_CEF_RUNTIME_NAME"
}

ltor_bundled_framework_path() {
  printf '%s/Contents/Frameworks/Chromium Embedded Framework.framework\n' "$LTOR_APP_BUNDLE"
}

ltor_bundled_start_page_path() {
  printf '%s/ltor-start-page.html\n' "$LTOR_APP_RESOURCES"
}

ltor_count_bundled_helpers() {
  count=0
  for helper_app in "$LTOR_APP_CONTENTS/Frameworks/${LTOR_CEF_RUNTIME_NAME} Helper"*.app; do
    if [ -d "$helper_app" ]; then
      count=$((count + 1))
    fi
  done
  printf '%s\n' "$count"
}

ltor_print_diagnostics() {
  runtime_path="$(ltor_bundled_runtime_path)"
  framework_path="$(ltor_bundled_framework_path)"
  start_page="$(ltor_bundled_start_page_path)"
  helper_count="$(ltor_count_bundled_helpers)"

  bundled_runtime=false
  bundled_framework=false
  bundled_helpers=false
  bundled_start_page=false

  if [ -x "$runtime_path" ]; then
    bundled_runtime=true
  fi
  if [ -f "$framework_path/Chromium Embedded Framework" ] \
    || [ -L "$framework_path/Chromium Embedded Framework" ]; then
    bundled_framework=true
  fi
  if [ "$helper_count" -ge 1 ]; then
    bundled_helpers=true
  fi
  if [ -f "$start_page" ]; then
    bundled_start_page=true
  fi

  echo "App bundle: $LTOR_APP_BUNDLE"
  echo "bundled_cef_runtime_detected: $bundled_runtime"
  echo "bundled_cef_framework_detected: $bundled_framework"
  echo "bundled_helper_apps_detected: $bundled_helpers (count: $helper_count)"
  echo "bundled_start_page_detected: $bundled_start_page"
  echo "start_page_path: $start_page"
  echo "shutdown_behavior: close window or Cmd+Q for clean CefShutdown; manual validation only (no automation permissions)"
  echo "ephemeral_profile_enabled: true"
  echo "keychain_integration_used_by_ltor: false"
  echo "chromium_safe_storage_note: deny_if_prompted_private_alpha_testing"
  echo "Privacy note: experimental prototype — does not guarantee anonymity."
  echo "Runtime privacy enforcement remains incomplete."
  echo ""

  if [ "$bundled_runtime" = true ] \
    && [ "$bundled_framework" = true ] \
    && [ "$bundled_helpers" = true ] \
    && [ "$bundled_start_page" = true ]; then
    return 0
  fi
  return 1
}

ltor_set_bundled_ephemeral_storage_env() {
  repo_root=""
  if repo_root="$(ltor_find_repo_root 2>/dev/null)"; then
    :
  fi

  if [ -n "$repo_root" ] && [ -d "$repo_root/build" ]; then
    storage_root="$repo_root/build/local-macos-alpha-package/ephemeral"
  else
    storage_root="${TMPDIR:-/tmp}/ltor-cef-ephemeral/L.T.O.R.app"
  fi

  export LTOR_CEF_STORAGE_CWD="$storage_root"
  export LTOR_CEF_EPHEMERAL_ROOT_CACHE_PATH="$storage_root"
  export LTOR_CEF_EPHEMERAL_PROFILE_PATH="$storage_root/profile"
  export LTOR_CEF_EPHEMERAL_CACHE_PATH="$storage_root/cache"
  mkdir -p "$LTOR_CEF_EPHEMERAL_PROFILE_PATH" "$LTOR_CEF_EPHEMERAL_CACHE_PATH"
}

ltor_launch_bundled_cef() {
  runtime_path="$(ltor_bundled_runtime_path)"
  framework_path="$(ltor_bundled_framework_path)"
  start_page="$(ltor_bundled_start_page_path)"
  resources_path="$framework_path/Resources"

  echo "cef_launch_mode: bundled_standalone"
  echo "Using bundled CEF runtime inside the app bundle (no LTOR_CEF_ROOT required)."
  echo "Runtime binary: $runtime_path"
  echo "Framework: $framework_path"
  echo "Start page: $start_page"
  echo "Close the window or use Cmd+Q to validate clean shutdown (cef_shutdown_called, shutdown_clean).
If macOS prompts for Chromium Safe Storage or Keychain access, deny it for private-alpha testing.
L.T.O.R does not ask for, store, log, or handle passwords in this path."
  echo ""

  ltor_set_bundled_ephemeral_storage_env
  echo "cef_profile_path_label: $LTOR_CEF_EPHEMERAL_PROFILE_PATH"
  echo "cef_cache_path_label: $LTOR_CEF_EPHEMERAL_CACHE_PATH"
  echo "ephemeral_profile_enabled: true"
  echo "keychain_integration_used_by_ltor: false"
  echo ""

  export LTOR_CEF_ATTEMPT_FIRST_WINDOW=1
  export LTOR_CEF_MACOS_APP_BUNDLE=1
  export LTOR_CEF_MAIN_BUNDLE_PATH="$LTOR_APP_BUNDLE"
  export LTOR_CEF_FRAMEWORK_DIR_PATH="$framework_path"
  export LTOR_CEF_RESOURCES_PATH="$resources_path"
  export LTOR_CEF_START_PAGE_MODE=generated_static
  export LTOR_CEF_GENERATED_START_PAGE_PATH="$start_page"

  exec "$runtime_path"
}

ltor_find_repo_root() {
  if [ -n "${LTOR_REPO_ROOT:-}" ] && [ -f "${LTOR_REPO_ROOT}/scripts/run-local-cef-demo.sh" ]; then
    printf '%s\n' "$LTOR_REPO_ROOT"
    return 0
  fi

  if [ -f "$LTOR_APP_RESOURCES/LTOR_REPO_ROOT_hint.txt" ]; then
    hint="$(sed 's/^[[:space:]]*//;s/[[:space:]]*$//' "$LTOR_APP_RESOURCES/LTOR_REPO_ROOT_hint.txt")"
    if [ -n "$hint" ] && [ -f "$hint/scripts/run-local-cef-demo.sh" ]; then
      printf '%s\n' "$hint"
      return 0
    fi
  fi

  search="$(CDPATH= cd -- "$LTOR_APP_RESOURCES/../.." && pwd)"
  while [ -n "$search" ] && [ "$search" != "/" ]; do
    if [ -f "$search/scripts/run-local-cef-demo.sh" ]; then
      printf '%s\n' "$search"
      return 0
    fi
    search="$(dirname "$search")"
  done

  return 1
}

ltor_detect_cef_root() {
  repo="$1"
  if [ -f "$repo/scripts/lib/cef-common.sh" ]; then
    # shellcheck source=/dev/null
    . "$repo/scripts/lib/cef-common.sh"
    if cef_root="$(ltor_find_cef_root "$repo" 2>/dev/null)"; then
      printf '%s\n' "$cef_root"
      return 0
    fi
  fi

  if [ -n "${LTOR_CEF_ROOT:-}" ] && [ -d "${LTOR_CEF_ROOT}/include" ]; then
    printf '%s\n' "$LTOR_CEF_ROOT"
    return 0
  fi

  return 1
}

ltor_print_missing_cef() {
  repo="$1"
  cat <<EOF

Local CEF SDK not detected — cannot launch repo-local CEF runtime path.
Bundled standalone CEF runtime was not complete inside this app bundle.
This launcher does not open Safari or the default browser.

Install/configure CEF separately (not bundled in repo-local mode):
  - Set LTOR_CEF_ROOT to your unpacked CEF SDK path
  - Or rebuild with: ./scripts/build-local-macos-alpha-package.sh --build-standalone-cef
  - See: apps/desktop/cef/README.md
  - See: docs/cef-local-build.md

Repo root: ${repo:-not found}
EOF
}

ltor_print_missing_repo() {
  cat <<EOF

Could not locate L.T.O.R repository root and bundled CEF runtime is incomplete.
Rebuild the standalone bundle:
  ./scripts/build-local-macos-alpha-package.sh --build-standalone-cef

See: docs/local-macos-alpha-package.md
EOF
}

ltor_launch_repo_cef_path() {
  repo="$1"
  cef_root="$2"

  cef_demo="$repo/scripts/run-local-cef-demo.sh"
  if [ ! -x "$cef_demo" ] && [ ! -f "$cef_demo" ]; then
    echo "error: missing CEF demo script: $cef_demo" >&2
    return 1
  fi

  export LTOR_CEF_ROOT="$cef_root"
  echo "cef_launch_mode: repo_local"
  echo "Repo root: $repo"
  echo "CEF SDK: $cef_root"
  echo "Primary launch path: $cef_demo --start-page"
  echo ""

  if sh "$cef_demo" --start-page; then
    return 0
  fi

  echo ""
  echo "start-page path failed — trying run-local-cef-demo.sh --run ..."
  if sh "$cef_demo" --run; then
    return 0
  fi

  echo ""
  echo "CEF launch paths failed. Manual validation required."
  return 1
}

ltor_print_banner
echo "App resources: $LTOR_APP_RESOURCES"
echo "MacOS entry: $LTOR_MACOS/ltor"
echo ""

if ltor_print_diagnostics; then
  ltor_launch_bundled_cef
fi

echo "Bundled standalone CEF runtime incomplete — falling back to repo-local CEF path."
echo ""

if ! repo_root="$(ltor_find_repo_root)"; then
  ltor_print_missing_repo
  exit 1
fi

echo "Located repository: $repo_root"

if ! cef_root="$(ltor_detect_cef_root "$repo_root")"; then
  ltor_print_missing_cef "$repo_root"
  exit 1
fi

if ! ltor_launch_repo_cef_path "$repo_root" "$cef_root"; then
  exit 1
fi

exit 0
