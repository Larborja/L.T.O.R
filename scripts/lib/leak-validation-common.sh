#!/bin/sh
# Shared helpers for runtime leak validation demos.

ltor_run_runtime_leak_validation_report() {
  root="$1"
  mode="${2:-}"

  if ! command -v cargo >/dev/null 2>&1; then
    echo "error: cargo is required for the runtime leak validation report." >&2
    return 1
  fi

  (
    cd "$root" || exit 1
    if [ "$mode" = "--manual-plan" ]; then
      cargo run -q -p ltor-native-bridge --bin ltor-runtime-leak-validation-demo -- --manual-plan
    elif [ "$mode" = "--json" ]; then
      cargo run -q -p ltor-native-bridge --bin ltor-runtime-leak-validation-demo -- --json
    else
      cargo run -q -p ltor-native-bridge --bin ltor-runtime-leak-validation-demo
    fi
  )
}

ltor_print_local_leak_validation_intro() {
  cat <<'EOF'
L.T.O.R runtime leak validation
-------------------------------
Experimental prototype — does not guarantee anonymity.

This path documents manual runtime leak checks for local CEF/Tor setups.
It does not prove absence of network leaks or anonymity.

Default modes are CI-safe (no network, CEF, or Tor required).
Manual runtime checks require a local CEF SDK and Tor installation.
EOF
}

ltor_detect_local_cef_sdk() {
  root="$1"
  if [ -d "$root/third_party/cef" ] || [ -d "$root/.local/cef" ]; then
    printf '%s\n' "detected"
    return 0
  fi
  printf '%s\n' "not detected"
}

ltor_detect_local_tor() {
  if command -v tor >/dev/null 2>&1; then
    printf '%s\n' "detected"
    return 0
  fi
  if [ -x "/opt/homebrew/bin/tor" ] || [ -x "/usr/local/bin/tor" ]; then
    printf '%s\n' "detected"
    return 0
  fi
  printf '%s\n' "not detected"
}
