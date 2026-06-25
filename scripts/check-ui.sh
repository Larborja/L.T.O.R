#!/bin/sh
# Build the React/Vite browser chrome placeholder.
# Required tools: Node.js, npm
# Does not require Rust, CMake, CEF, or Tor.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
UI_DIR="$ROOT/apps/desktop/ui"

echo "==> L.T.O.R UI check"
echo "Repository: $ROOT"
echo "UI directory: $UI_DIR"

if ! command -v node >/dev/null 2>&1; then
  echo "error: node is not installed." >&2
  echo "Install Node.js 18+ from https://nodejs.org/ or your package manager." >&2
  exit 1
fi

if ! command -v npm >/dev/null 2>&1; then
  echo "error: npm is not installed." >&2
  echo "Install Node.js/npm from https://nodejs.org/ or your package manager." >&2
  exit 1
fi

cd "$UI_DIR"

if [ ! -f package.json ]; then
  echo "error: missing $UI_DIR/package.json" >&2
  exit 1
fi

if [ ! -d node_modules ]; then
  if [ -f package-lock.json ]; then
    echo "==> Installing UI dependencies with npm ci"
    npm ci
  else
    echo "==> Installing UI dependencies with npm install"
    npm install
  fi
fi

echo "==> Building UI (npm run build)"
npm run build

echo "OK: UI build completed. Output is in apps/desktop/ui/dist/"
