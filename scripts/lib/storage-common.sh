#!/bin/sh
# Shared helpers for local storage isolation demos.
# Source from scripts/*.sh after setting ROOT.

ltor_run_storage_isolation_report() {
  root="$1"
  if ! command -v cargo >/dev/null 2>&1; then
    echo "error: cargo is required for the storage isolation report." >&2
    return 1
  fi
  (
    cd "$root" || exit 1
    cargo run -q -p ltor-native-bridge --bin ltor-storage-isolation-demo
  )
}

ltor_print_local_storage_demo_intro() {
  cat <<'EOF'
L.T.O.R storage isolation runtime demo
--------------------------------------
Experimental prototype — does not guarantee anonymity.

This path plans ephemeral session profile/cache directories and New Identity
best-effort cleanup. It does not claim secure deletion.

No CEF SDK, Tor spawn, backend, or database required.
EOF
}
