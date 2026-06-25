#!/bin/sh
# Optional Tor SOCKS connectivity checks (explicit opt-in only).
# Requires: cargo, a listening Tor SOCKS proxy when enabled
# Does not run from scripts/check-all.sh

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"

echo "==> L.T.O.R optional Tor connectivity check"
echo "Repository: $ROOT"

if [ "${LTOR_RUN_TOR_CONNECTIVITY_TESTS:-0}" != "1" ]; then
  echo "error: Tor connectivity tests require explicit opt-in." >&2
  echo "Set LTOR_RUN_TOR_CONNECTIVITY_TESTS=1 and ensure a Tor SOCKS proxy is listening." >&2
  echo "Optional: LTOR_TOR_SOCKS_HOST (default 127.0.0.1), LTOR_TOR_SOCKS_PORT (default 9050)" >&2
  exit 1
fi

if ! command -v cargo >/dev/null 2>&1; then
  echo "error: cargo is not installed." >&2
  exit 1
fi

cd "$ROOT"

echo "==> Running optional Tor connectivity tests (cargo test -p ltor-policy-tests --test tor_connectivity)"
LTOR_RUN_TOR_CONNECTIVITY_TESTS=1 cargo test -p ltor-policy-tests --test tor_connectivity -- --nocapture

echo "OK: Tor connectivity tests completed."
