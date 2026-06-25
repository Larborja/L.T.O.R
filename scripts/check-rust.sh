#!/bin/sh
# Run Rust formatting and workspace tests.
# Required tools: Rust toolchain (cargo, rustfmt)
# Does not require Node.js, CMake, CEF, or Tor.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"

echo "==> L.T.O.R Rust check"
echo "Repository: $ROOT"

if ! command -v cargo >/dev/null 2>&1; then
  echo "error: cargo is not installed." >&2
  echo "Install Rust with rustup: https://rustup.rs/" >&2
  echo "On macOS/Linux: curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh" >&2
  exit 1
fi

cd "$ROOT"

if [ ! -f Cargo.toml ]; then
  echo "error: missing workspace Cargo.toml at $ROOT/Cargo.toml" >&2
  exit 1
fi

echo "==> Checking Rust formatting (cargo fmt --all --check)"
cargo fmt --all --check

echo "==> Running workspace tests (cargo test --workspace)"
cargo test --workspace

echo "OK: Rust formatting and tests passed."
