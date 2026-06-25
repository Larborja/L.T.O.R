#!/bin/sh
# L.T.O.R local CEF launcher for unsigned macOS alpha package.
# Installed to L.T.O.R.app/Contents/Resources/ by build-local-macos-alpha-package.sh
# Attempts the existing local CEF demo/start-page path. Does not open Safari/default browser.
# Does not download CEF/Tor, make network calls, or claim anonymity.

set -eu

LTOR_APP_RESOURCES="$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)"
LTOR_MACOS="$(CDPATH= cd -- "$LTOR_APP_RESOURCES/../MacOS" && pwd)"

ltor_print_banner() {
  cat <<'EOF'
L.T.O.R local unsigned macOS alpha package — CEF launcher path
Experimental prototype — does not guarantee anonymity.
Manual validation required. Not production ready. Not signed. Not notarized.
EOF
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

Local CEF SDK not detected — cannot launch CEF runtime path.
This launcher does not open Safari or the default browser.

Install/configure CEF separately (not bundled):
  - Set LTOR_CEF_ROOT to your unpacked CEF SDK path
  - Or use third_party_local/cef/ convention in the repo checkout
  - See: apps/desktop/cef/README.md
  - See: docs/cef-local-build.md

Diagnostics:
  ./scripts/run-local-cef-demo.sh --check-only
  ./scripts/run-local-alpha-runtime-validation.sh --detect
  ./scripts/ltor-prototype.sh status

Repo root: ${repo:-not found}
EOF
}

ltor_print_missing_repo() {
  cat <<EOF

Could not locate L.T.O.R repository root.
The app launcher needs scripts/run-local-cef-demo.sh from a repo checkout.

Try:
  - Open the .app from build/local-macos-alpha-package/ inside your clone
  - Or set LTOR_REPO_ROOT=/path/to/ltor-browser-code
  - Or run: ./scripts/build-local-macos-alpha-package.sh --build-app

See: docs/local-macos-alpha-package.md
EOF
}

ltor_launch_cef_path() {
  repo="$1"
  cef_root="$2"

  cef_demo="$repo/scripts/run-local-cef-demo.sh"
  if [ ! -x "$cef_demo" ] && [ ! -f "$cef_demo" ]; then
    echo "error: missing CEF demo script: $cef_demo" >&2
    return 1
  fi

  export LTOR_CEF_ROOT="$cef_root"
  echo "Repo root: $repo"
  echo "CEF SDK: $cef_root"
  echo "Primary launch path: $cef_demo --start-page"
  echo "(Uses existing Tor-gated start page + local CEF runtime scaffold.)"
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
  echo "CEF launch paths failed. This is not a fake success — manual validation required."
  echo "Try: LTOR_CEF_LINK_LIBCEF=ON ./scripts/run-local-cef-demo.sh --attempt-window"
  echo "See: docs/local-macos-alpha-package.md (Troubleshooting)"
  return 1
}

ltor_print_banner
echo "App resources: $LTOR_APP_RESOURCES"
echo "MacOS entry: $LTOR_MACOS/ltor"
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

if ! ltor_launch_cef_path "$repo_root" "$cef_root"; then
  exit 1
fi

exit 0
