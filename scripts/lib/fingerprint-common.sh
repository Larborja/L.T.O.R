#!/bin/sh
# Shared helpers for local fingerprint runtime preference demos.

ltor_run_fingerprint_runtime_report() {
  root="$1"
  if ! command -v cargo >/dev/null 2>&1; then
    echo "error: cargo is required for the fingerprint runtime report." >&2
    return 1
  fi
  (
    cd "$root" || exit 1
    cargo run -q -p ltor-native-bridge --bin ltor-fingerprint-runtime-demo
  )
}

ltor_print_local_fingerprint_demo_intro() {
  cat <<'EOF'
L.T.O.R fingerprint runtime preferences demo
------------------------------------------
Experimental prototype — does not guarantee anonymity.

This path plans Chromium/CEF fingerprint preference settings. It reduces
fingerprinting surface but is not complete protection.

No CEF SDK, Tor spawn, backend, or database required.
EOF
}
