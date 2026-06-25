#!/bin/sh
# Optional Tor runtime launch scaffold checks (explicit opt-in only).
# Requires: cargo, a developer-installed Tor binary when enabled
# Does not run from scripts/check-all.sh

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
# shellcheck source=scripts/lib/tor-common.sh
. "$ROOT/scripts/lib/tor-common.sh"

echo "==> L.T.O.R optional Tor runtime launch check"
echo "Repository: $ROOT"

if [ "${LTOR_RUN_TOR_RUNTIME_TESTS:-0}" != "1" ]; then
  echo "Tor runtime launch tests are disabled by default."
  echo "Set LTOR_RUN_TOR_RUNTIME_TESTS=1 to enable local Tor runtime validation."
  echo "Optional: LTOR_TOR_BINARY, LTOR_TOR_SOCKS_HOST (default 127.0.0.1),"
  echo "          LTOR_TOR_SOCKS_PORT (default 9050), LTOR_TOR_DATA_DIR (approved temp path only)."
  echo "This script does not download Tor and is not part of normal CI."
  echo ""
  echo "Local developer demo (CI-safe): ./scripts/run-local-tor-demo.sh --check-only"
  echo "Local readiness wiring demo: ./scripts/run-local-tor-demo.sh --readiness"
  exit 0
fi

ltor_require_cargo

cd "$ROOT"

if [ -z "${LTOR_TOR_BINARY:-}" ]; then
  echo "error: LTOR_RUN_TOR_RUNTIME_TESTS=1 requires LTOR_TOR_BINARY." >&2
  echo "Example: LTOR_TOR_BINARY=/usr/bin/tor LTOR_RUN_TOR_RUNTIME_TESTS=1 $0" >&2
  exit 1
fi

if [ ! -f "$LTOR_TOR_BINARY" ]; then
  echo "error: configured Tor binary was not found at the provided path." >&2
  exit 1
fi

echo "==> Running optional Tor runtime scaffold tests (cargo test -p ltor-tor --test tor_runtime)"
LTOR_RUN_TOR_RUNTIME_TESTS=1 cargo test -p ltor-tor --test tor_runtime -- --nocapture

echo ""
echo "==> Tor runtime demo report"
cargo run -q -p ltor-native-bridge --bin ltor-tor-runtime-demo

echo ""
echo "Optional native summary: cargo run -p ltor-native-bridge --bin ltor-tor-runtime-summary"
echo "  writes apps/desktop/native/generated/tor_runtime_summary.json"

echo "OK: Tor runtime scaffold tests completed."
