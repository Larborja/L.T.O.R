#!/bin/sh
# CI-safe validator for docs/private-alpha-tor-bootstrap-attempt-harness-scaffold.md and the Rust scaffold.
# No Tor launch, daemon start, live capture, shutdown, cleanup, connect, control port, SOCKS probe,
# CEF launch, network, signing, notarization, packaging, publishing, download, or release.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
DOC="$ROOT/docs/private-alpha-tor-bootstrap-attempt-harness-scaffold.md"
RS="$ROOT/crates/ltor-tor/src/private_alpha_tor_bootstrap_attempt_harness_scaffold.rs"
PROTOTYPE="$ROOT/scripts/ltor-prototype.sh"
SESSION="$ROOT/crates/ltor-session/src/lib.rs"
SHUTDOWN_DOC="$ROOT/docs/private-alpha-tor-daemon-shutdown-cleanup-scaffold.md"
OUTPUT_DOC="$ROOT/docs/private-alpha-tor-bootstrap-output-capture-scaffold.md"
LIFECYCLE_DOC="$ROOT/docs/private-alpha-tor-daemon-lifecycle-scaffold.md"
CONFIG="$ROOT/crates/ltor-core/src/config.rs"

usage() {
  cat <<EOF
Usage: $0 [--help]

Validates the private-alpha Tor bootstrap attempt harness scaffold doc and Rust invariants.
CI-safe: no Tor launch, live capture, shutdown, cleanup, connect, control port, SOCKS probe,
CEF launch, network, signing, notarization, packaging, publishing, download, or release.

See $DOC
EOF
}

while [ $# -gt 0 ]; do
  case "$1" in
    --help | -h)
      usage
      exit 0
      ;;
    *)
      echo "error: unknown argument: $1" >&2
      usage >&2
      exit 1
      ;;
  esac
done

require_file() {
  path="$1"
  label="$2"
  if [ ! -f "$path" ]; then
    echo "error: missing $label: $path" >&2
    exit 1
  fi
}

require_heading() {
  content="$1"
  heading="$2"
  if ! printf '%s' "$content" | grep -q "^$heading$"; then
    echo "error: doc missing required heading: $heading" >&2
    exit 1
  fi
}

require_pattern_in() {
  content="$1"
  pattern="$2"
  label="$3"
  if ! printf '%s' "$content" | grep -qiF -e "$pattern"; then
    echo "error: missing required content ($label): $pattern" >&2
    exit 1
  fi
}

require_pattern_absent_in() {
  content="$1"
  pattern="$2"
  label="$3"
  if printf '%s' "$content" | grep -qiF -e "$pattern"; then
    echo "error: forbidden content ($label): $pattern" >&2
    exit 1
  fi
}

require_file "$DOC" "bootstrap attempt harness scaffold doc"
require_file "$RS" "bootstrap attempt harness scaffold rust module"
require_file "$PROTOTYPE" "ltor-prototype script"
require_file "$SESSION" "ltor-session"
require_file "$SHUTDOWN_DOC" "shutdown cleanup scaffold doc"
require_file "$OUTPUT_DOC" "output capture scaffold doc"
require_file "$LIFECYCLE_DOC" "daemon lifecycle scaffold doc"
require_file "$CONFIG" "ltor-core config"

doc_content="$(cat "$DOC")"
rs_content="$(cat "$RS")"
prototype_content="$(cat "$PROTOTYPE")"
session_content="$(cat "$SESSION")"
config_content="$(cat "$CONFIG")"

echo "==> L.T.O.R private-alpha Tor bootstrap attempt harness scaffold"
echo "Repository: $ROOT"
echo

require_heading "$doc_content" "# L.T.O.R Private-Alpha Tor Bootstrap Attempt Harness Scaffold"
require_heading "$doc_content" "## Status: Bootstrap Harness SCAFFOLDED / LIVE BLOCKED"
require_heading "$doc_content" "## Harness States / Types"
require_heading "$doc_content" "## Composed Scaffolds"
require_heading "$doc_content" "## Env Gates Considered (Future Live Use)"
require_heading "$doc_content" "## Follow-Up Branch"
require_heading "$doc_content" "## Public Release Remains Blocked"

for phrase in \
  "private alpha" \
  "experimental" \
  "not a public release" \
  "does not guarantee anonymity" \
  "not production ready" \
  "Manual validation required" \
  "LIVE BLOCKED" \
  "NOT LIVE ACTIVE" \
  "NOT LIVE CONFIRMED" \
  "NOT CONFIRMED" \
  "NOT USED" \
  "NOT LAUNCHED" \
  "NOT PERFORMED" \
  "LIMITED CONFIRMED" \
  "GATED" \
  "BLOCKED" \
  "PLANNED" \
  "bootstrap_harness_not_configured" \
  "bootstrap_harness_gated_blocked" \
  "bootstrap_harness_planned" \
  "daemon_lifecycle_composed" \
  "output_capture_composed" \
  "shutdown_cleanup_composed" \
  "live_bootstrap_attempt_not_started" \
  "live_bootstrap_attempt_blocked" \
  "bootstrap_not_confirmed" \
  "LTOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_ATTEMPT" \
  "LTOR_RUN_TOR_RUNTIME_TESTS" \
  "LTOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTE" \
  "feature/private-alpha-tor-bootstrap-harness-manual-run-plan"
do
  require_pattern_in "$doc_content" "$phrase" "doc wording: $phrase"
done

require_pattern_in "$doc_content" "private-alpha-tor-bootstrap-attempt-harness-scaffold-check" "doc check command"
require_pattern_in "$prototype_content" "private-alpha-tor-bootstrap-attempt-harness-scaffold-check" "prototype check command"

require_pattern_in "$rs_content" "plan_tor_runtime_private_alpha_tor_bootstrap_attempt_harness_scaffold" "rust plan fn"
require_pattern_in "$rs_content" "evaluate_private_alpha_tor_bootstrap_attempt_harness_plan" "rust evaluate fn"
require_pattern_in "$rs_content" "evaluate_private_alpha_tor_daemon_lifecycle_plan" "composes lifecycle"
require_pattern_in "$rs_content" "evaluate_private_alpha_tor_bootstrap_output_capture_plan" "composes output capture"
require_pattern_in "$rs_content" "evaluate_private_alpha_tor_daemon_shutdown_cleanup_plan" "composes shutdown cleanup"
require_pattern_in "$rs_content" "ClearedTorRuntimeTestEnv" "rust env lock"
require_pattern_in "$rs_content" "bootstrap_harness_planned_live_blocked" "rust blocked live after plan"
require_pattern_absent_in "$rs_content" "Command::new" "scaffold must not spawn"
require_pattern_absent_in "$rs_content" "process::Command" "scaffold must not import Command"
require_pattern_absent_in "$rs_content" "TcpStream" "scaffold must not open sockets"
require_pattern_absent_in "$rs_content" "std::fs::remove" "scaffold must not delete paths"
require_pattern_absent_in "$rs_content" "libc::kill" "scaffold must not libc kill"

require_pattern_in "$session_content" "tor_runtime_private_alpha_tor_bootstrap_attempt_harness_scaffold_diagnostics" "session diagnostics"
require_pattern_in "$config_content" "DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_ATTEMPT_HARNESS_SCAFFOLD_ENABLED" "config enabled constant"
require_pattern_in "$config_content" "private-alpha-tor-bootstrap-attempt-harness-scaffold-check" "config check command"

for forbidden in \
  "guaranteed anonymous" \
  "guarantees anonymity" \
  "production ready release" \
  "public release ready" \
  "bootstrap confirmed" \
  "harness live confirmed" \
  "socks readiness confirmed" \
  "browsing confirmed"
do
  require_pattern_absent_in "$doc_content" "$forbidden" "doc overclaim guard: $forbidden"
done

if git -C "$ROOT" ls-files | grep -Eiq '(^|/)tor-real$|(^|/)tor\.exe$|/tor-browser/|third_party_local/tor/'; then
  echo "error: tracked Tor binary files detected in git index" >&2
  exit 1
fi

if git -C "$ROOT" ls-files | grep -Eiq 'libcef\.(dylib|so|dll)$|Chromium Embedded Framework|cef_binary_.*/Release/'; then
  echo "error: tracked CEF SDK binary files detected in git index" >&2
  exit 1
fi

echo "OK: private-alpha Tor bootstrap attempt harness scaffold validated (CI-safe; scaffold only; public release remains BLOCKED)."
