#!/bin/sh
# Optional visible demo for the native placeholder shell status dashboard.
# Builds/runs ltor-desktop and prints startup output.
# Does not require CEF SDK, Tor, or network access.
# Not part of scripts/check-all.sh.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"

echo "==> L.T.O.R visible shell demo"
echo "Repository: $ROOT"
echo "This demo prints the native prototype status dashboard from the placeholder shell."
echo "No CEF SDK, Tor binary, or network access is required."
echo

if ! "$ROOT/scripts/check-native-placeholder.sh" >/tmp/ltor-visible-demo.log 2>&1; then
  echo "error: native placeholder build/smoke failed." >&2
  cat /tmp/ltor-visible-demo.log >&2
  exit 1
fi

echo
echo "==> Startup dashboard excerpt"
if command -v cmake >/dev/null 2>&1; then
  BINARY="$ROOT/build/apps/desktop/native/ltor-desktop"
else
  BINARY="$ROOT/build/check-native-placeholder/ltor-desktop"
fi

if [ ! -x "$BINARY" ]; then
  echo "error: expected demo binary at $BINARY" >&2
  exit 1
fi

cd "$ROOT"
"$BINARY" 2>&1 | sed -n '1,/^Navigation gating/p'

echo
echo "OK: visible shell demo completed."
