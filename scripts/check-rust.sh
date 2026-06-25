#!/bin/sh
# Run Rust formatting and workspace tests using the pinned toolchain.
# Required tools: Rust toolchain (cargo, rustfmt) from rust-toolchain.toml
# Optional: set LTOR_CLIPPY_CHECK=1 to also run Clippy with -D warnings
# Does not require Node.js, CMake, CEF, or Tor.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"

echo "==> L.T.O.R Rust check"
echo "Repository: $ROOT"

if ! command -v cargo >/dev/null 2>&1; then
  echo "error: cargo is not installed." >&2
  echo "Install Rust with rustup: https://rustup.rs/" >&2
  echo "On macOS/Linux: curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh" >&2
  echo "rustup will install the pinned toolchain from rust-toolchain.toml on first use." >&2
  exit 1
fi

cd "$ROOT"

if [ ! -f Cargo.toml ]; then
  echo "error: missing workspace Cargo.toml at $ROOT/Cargo.toml" >&2
  exit 1
fi

if [ -f rust-toolchain.toml ]; then
  echo "==> Using pinned toolchain from rust-toolchain.toml"
  if command -v rustup >/dev/null 2>&1; then
    rustup show active-toolchain 2>/dev/null || true
  fi
else
  echo "warning: rust-toolchain.toml not found; using the active default toolchain." >&2
fi

echo "==> Checking Rust formatting (cargo fmt --all --check)"
cargo fmt --all --check

echo "==> Running workspace tests (cargo test --workspace)"
cargo test --workspace

if [ "${LTOR_CLIPPY_CHECK:-0}" = "1" ]; then
  echo "==> Running Clippy (LTOR_CLIPPY_CHECK=1)"
  cargo clippy --workspace --all-targets -- -D warnings
else
  echo "Note: Clippy skipped. Set LTOR_CLIPPY_CHECK=1 to run:"
  echo "  cargo clippy --workspace --all-targets -- -D warnings"
fi

echo "OK: Rust formatting and tests passed."
