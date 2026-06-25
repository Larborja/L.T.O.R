#!/bin/sh
# Shared helpers for local Tor runtime demo scripts.
# Source from scripts/*.sh after setting ROOT.

ltor_print_local_tor_demo_intro() {
  cat <<'EOF'
L.T.O.R local-only Tor runtime demo
------------------------------------
Experimental prototype — does not guarantee anonymity.

This is a developer check for Tor binary configuration, launch planning,
and local Tor readiness wiring. Tor is never spawned by this scaffold.
Browsing remains locked unless an explicit local status file opt-in reports ready.
EOF
}

ltor_run_tor_readiness_demo_report() {
  root="$1"
  ltor_require_cargo
  cd "$root"
  cargo run -q -p ltor-native-bridge --bin ltor-tor-readiness-demo
}

ltor_prepare_tor_readiness_demo_status() {
  root="$1"
  output_path="${2:-$root/build/local-tor-demo/tor_status_ready.json}"
  ltor_require_cargo
  cd "$root"
  cargo run -q -p ltor-native-bridge --bin ltor-prepare-tor-readiness-demo -- "$output_path"
}

ltor_require_cargo() {
  if ! command -v cargo >/dev/null 2>&1; then
    echo "error: cargo is not installed (required for Tor runtime demo)." >&2
    echo "Install Rust via https://rustup.rs/ (see rust-toolchain.toml)." >&2
    exit 1
  fi
}

ltor_run_tor_runtime_demo_report() {
  root="$1"
  ltor_require_cargo
  cd "$root"
  cargo run -q -p ltor-native-bridge --bin ltor-tor-runtime-demo
}

ltor_print_tor_setup_instructions() {
  doc="${1:-docs/tor-runtime.md}"
  cat <<EOF
Tor runtime launch is disabled by default.

To validate local launch planning (no spawn):

  export LTOR_RUN_TOR_RUNTIME_TESTS=1
  export LTOR_TOR_BINARY=/path/to/tor
  ./scripts/run-local-tor-demo.sh --plan

Optional SOCKS overrides:
  LTOR_TOR_SOCKS_HOST (default 127.0.0.1)
  LTOR_TOR_SOCKS_PORT (default 9050)

This project does not download Tor binaries. See $doc.
EOF
}
