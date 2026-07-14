#!/bin/sh
# CI-safe validator for docs/private-alpha-tor-bootstrap-live-enable-scaffold.md and the Rust scaffold.
# No Tor launch, daemon start, live capture, shutdown, cleanup, connect, control port, SOCKS probe,
# CEF launch, network, signing, notarization, packaging, publishing, download, or release.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
DOC="$ROOT/docs/private-alpha-tor-bootstrap-live-enable-scaffold.md"
RS="$ROOT/crates/ltor-tor/src/private_alpha_tor_bootstrap_live_enable_scaffold.rs"
PROTOTYPE="$ROOT/scripts/ltor-prototype.sh"
SESSION="$ROOT/crates/ltor-session/src/lib.rs"
HARNESS_DOC="$ROOT/docs/private-alpha-tor-bootstrap-attempt-harness-scaffold.md"
MANUAL_DOC="$ROOT/docs/private-alpha-tor-bootstrap-harness-manual-run-plan.md"
CONFIG="$ROOT/crates/ltor-core/src/config.rs"

usage() {
  cat <<EOF
Usage: $0 [--help]

Validates the private-alpha Tor bootstrap live-enable scaffold doc and Rust invariants.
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

require_file "$DOC" "bootstrap live-enable scaffold doc"
require_file "$RS" "bootstrap live-enable scaffold rust module"
require_file "$PROTOTYPE" "ltor-prototype script"
require_file "$SESSION" "ltor-session"
require_file "$HARNESS_DOC" "bootstrap attempt harness scaffold doc"
require_file "$MANUAL_DOC" "bootstrap harness manual run plan doc"
require_file "$CONFIG" "ltor-core config"

doc_content="$(cat "$DOC")"
rs_content="$(cat "$RS")"
prototype_content="$(cat "$PROTOTYPE")"
session_content="$(cat "$SESSION")"
config_content="$(cat "$CONFIG")"

echo "==> L.T.O.R private-alpha Tor bootstrap live-enable scaffold"
echo "Repository: $ROOT"
echo

require_heading "$doc_content" "# L.T.O.R Private-Alpha Tor Bootstrap Live-Enable Scaffold"
require_heading "$doc_content" "## Status: Live-Enable SCAFFOLDED / NOT EXECUTED"
require_heading "$doc_content" "## Live-Enable States / Types"
require_heading "$doc_content" "## Composed With Harness Scaffold"
require_heading "$doc_content" "## Env Gates (Live-Enable Evaluation)"
require_heading "$doc_content" "## Follow-Up Branch"
require_heading "$doc_content" "## Public Release Remains Blocked"

for phrase in \
  "private alpha" \
  "experimental" \
  "not a public release" \
  "does not guarantee anonymity" \
  "not production ready" \
  "Manual validation required" \
  "SCAFFOLDED / NOT EXECUTED" \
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
  "live_enable_not_configured" \
  "live_enable_gated_blocked" \
  "live_enable_planned" \
  "live_enable_ready_for_manual_run" \
  "live_enable_ci_blocked" \
  "live_bootstrap_not_started" \
  "LTOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_ENABLE" \
  "LTOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_ATTEMPT" \
  "LTOR_RUN_TOR_RUNTIME_TESTS" \
  "LTOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTE" \
  "feature/private-alpha-tor-bootstrap-manual-run-record"
do
  require_pattern_in "$doc_content" "$phrase" "doc wording: $phrase"
done

require_pattern_in "$doc_content" "private-alpha-tor-bootstrap-live-enable-scaffold-check" "doc check command"
require_pattern_in "$prototype_content" "private-alpha-tor-bootstrap-live-enable-scaffold-check" "prototype check command"

require_pattern_in "$rs_content" "plan_tor_runtime_private_alpha_tor_bootstrap_live_enable_scaffold" "rust plan fn"
require_pattern_in "$rs_content" "evaluate_private_alpha_tor_bootstrap_live_enable_plan" "rust evaluate fn"
require_pattern_in "$rs_content" "evaluate_private_alpha_tor_bootstrap_attempt_harness_plan" "composes harness"
require_pattern_in "$rs_content" "LTOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_ENABLE" "live enable env gate"
require_pattern_in "$rs_content" "ClearedTorRuntimeTestEnv" "rust env lock"
require_pattern_in "$rs_content" "live_enable_ready_for_manual_run_not_executed" "ready not executed"
require_pattern_absent_in "$rs_content" "Command::new" "scaffold must not spawn"
require_pattern_absent_in "$rs_content" "process::Command" "scaffold must not import Command"
require_pattern_absent_in "$rs_content" "TcpStream" "scaffold must not open sockets"
require_pattern_absent_in "$rs_content" "std::fs::remove" "scaffold must not delete paths"
require_pattern_absent_in "$rs_content" "libc::kill" "scaffold must not libc kill"

require_pattern_in "$session_content" "tor_runtime_private_alpha_tor_bootstrap_live_enable_scaffold_diagnostics" "session diagnostics"
require_pattern_in "$config_content" "DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_ENABLE_SCAFFOLD_ENABLED" "config enabled constant"
require_pattern_in "$config_content" "LTOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_ENABLE" "config live-enable env"
require_pattern_in "$config_content" "private-alpha-tor-bootstrap-live-enable-scaffold-check" "config check command"

for forbidden in \
  "guaranteed anonymous" \
  "guarantees anonymity" \
  "production ready release" \
  "public release ready" \
  "bootstrap confirmed" \
  "live enable executed in ci" \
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

echo "OK: private-alpha Tor bootstrap live-enable scaffold validated (CI-safe; scaffold only; public release remains BLOCKED)."
