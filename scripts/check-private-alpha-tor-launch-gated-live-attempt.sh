#!/bin/sh
# CI-safe validator for docs/private-alpha-tor-launch-gated-live-attempt.md and the local-only
# gated live spawn harness. Doc + invariant check only. No Tor launch, connect, control port,
# SOCKS probe, CEF launch, app open, network, signing, notarization, packaging, publishing,
# downloading, or release actions.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
DOC="$ROOT/docs/private-alpha-tor-launch-gated-live-attempt.md"
PROTOTYPE="$ROOT/scripts/ltor-prototype.sh"
RUN_SCRIPT="$ROOT/scripts/run-local-tor-demo.sh"
HARNESS_RS="$ROOT/crates/ltor-native-bridge/src/bin/tor_manual_live_spawn.rs"
BRIDGE_CARGO="$ROOT/crates/ltor-native-bridge/Cargo.toml"
IMPL_RS="$ROOT/crates/ltor-tor/src/private_alpha_live_spawn_execution_implementation.rs"
GATE_HARDENING_DOC="$ROOT/docs/private-alpha-tor-launch-opt-in-gate-hardening.md"

usage() {
  cat <<EOF
Usage: $0 [--help]

Validates the private-alpha gated live Tor spawn harness document and the harness invariants
(local-only, dry-run default, refuses without gates, delegates only to the existing gated spawn
implementation, no direct spawn, no CEF/proxy/browsing). CI-safe: no Tor launch, connect, control
port, SOCKS probe, CEF launch, app open, network, signing, notarization, packaging, publishing,
download, or release.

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

require_file "$DOC" "gated live attempt doc"
require_file "$PROTOTYPE" "ltor-prototype script"
require_file "$RUN_SCRIPT" "run-local-tor-demo script"
require_file "$HARNESS_RS" "gated live spawn harness bin"
require_file "$BRIDGE_CARGO" "ltor-native-bridge Cargo.toml"
require_file "$IMPL_RS" "live spawn execution implementation rs"
require_file "$GATE_HARDENING_DOC" "gate hardening doc"

doc_content="$(cat "$DOC")"
prototype_content="$(cat "$PROTOTYPE")"
run_script_content="$(cat "$RUN_SCRIPT")"
harness_content="$(cat "$HARNESS_RS")"
bridge_cargo_content="$(cat "$BRIDGE_CARGO")"

echo "==> L.T.O.R private-alpha Tor launch gated live attempt (harness)"
echo "Repository: $ROOT"
echo

require_heading "$doc_content" "# L.T.O.R Private-Alpha Tor Launch Gated Live Attempt (Harness)"
require_heading "$doc_content" "## Status: Harness Added; Live Attempt NOT PERFORMED On This Branch"
require_heading "$doc_content" "## What The Harness Is"
require_heading "$doc_content" "## Exact Command Available"
require_heading "$doc_content" "## Exact Env Gates Required (for \`--execute\`)"
require_heading "$doc_content" "## What The Harness Does Not Do"
require_heading "$doc_content" "## Tests (Deterministic; No Real Tor Spawn)"
require_heading "$doc_content" "## Live Attempt Record"
require_heading "$doc_content" "## Stop / Fail-Closed Conditions"
require_heading "$doc_content" "## Follow-Up Branch"
require_heading "$doc_content" "## Public Release Remains Blocked"

for phrase in \
  "private alpha" \
  "experimental" \
  "not a public release" \
  "does not guarantee anonymity" \
  "not production ready" \
  "Manual validation required" \
  "NOT ATTEMPTED" \
  "NOT CONFIRMED" \
  "NOT PERFORMED" \
  "NOT LAUNCHED" \
  "GATED" \
  "BLOCKED" \
  "no-spawn" \
  "LTOR_RUN_TOR_RUNTIME_TESTS" \
  "LTOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTE" \
  "LTOR_PRIVATE_ALPHA_MANUAL_VALIDATION_ACKNOWLEDGED" \
  "LTOR_TOR_BINARY" \
  "LTOR_TOR_DATA_DIR" \
  "LTOR_TOR_SOCKS_HOST" \
  "LTOR_TOR_SOCKS_PORT" \
  "LTOR_TOR_CONTROL_PORT" \
  "LTOR_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS" \
  "ltor-tor-manual-live-spawn" \
  "--manual-live-spawn-plan" \
  "--manual-live-spawn" \
  "tor --version" \
  "feature/private-alpha-tor-launch-live-attempt-record" \
  "feature/private-alpha-tor-launch-minimal-success-record" \
  "feature/private-alpha-tor-launch-spawn-boundary-implementation"
do
  require_pattern_in "$doc_content" "$phrase" "doc wording: $phrase"
done

for reference in \
  "private-alpha-tor-launch-opt-in-gate-hardening.md" \
  "private-alpha-tor-launch-manual-opt-in-attempt.md" \
  "tor-runtime-private-alpha-live-spawn-execution-implementation.md" \
  "tor-runtime.md"
do
  require_pattern_in "$doc_content" "$reference" "doc upstream reference: $reference"
done

require_pattern_in "$doc_content" "private-alpha-tor-launch-gated-live-attempt-check" "doc check command"
require_pattern_in "$prototype_content" "private-alpha-tor-launch-gated-live-attempt-check" "prototype check command"

# Harness invariants: delegates to the gated implementation and never spawns directly.
require_pattern_in "$harness_content" "attempt_private_alpha_live_spawn_execution_implementation" "harness delegates to gated impl"
require_pattern_in "$harness_content" "PrivateAlphaLiveSpawnExecutionRequest" "harness builds gated request"
require_pattern_in "$harness_content" "refusing to execute" "harness refuses when gates unmet"
require_pattern_in "$harness_content" "public_release: BLOCKED" "harness prints blocked release"
require_pattern_in "$harness_content" "cef_app_launched: false" "harness reports no CEF launch"
require_pattern_in "$harness_content" "cef_proxy_apply_performed: false" "harness reports no CEF proxy apply"
require_pattern_in "$harness_content" "external_browsing_unlocked: false" "harness reports no browsing unlock"

# The harness must NOT itself call Command::spawn or open sockets — only the gated impl may spawn.
require_pattern_absent_in "$harness_content" "Command::new" "harness must not spawn directly"
require_pattern_absent_in "$harness_content" "process::Command" "harness must not import Command for spawn"
require_pattern_absent_in "$harness_content" "TcpStream" "harness must not open sockets"
require_pattern_absent_in "$harness_content" "127.0.0.1:9050" "harness must not connect to socks endpoint"

# Bin must be registered; run script must expose local-only modes; gated impl spawn stays cfg(not(test)).
require_pattern_in "$bridge_cargo_content" "ltor-tor-manual-live-spawn" "bin registered in Cargo.toml"
require_pattern_in "$run_script_content" "--manual-live-spawn-plan" "run script plan mode"
require_pattern_in "$run_script_content" "--manual-live-spawn" "run script execute mode"
require_pattern_in "$run_script_content" "must never run in CI" "run script refuses in CI"

for forbidden in \
  "guaranteed anonymous" \
  "guarantees anonymity" \
  "production ready release" \
  "public release ready" \
  "tor confirmed working" \
  "browsing confirmed" \
  "bootstrap confirmed"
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

echo "OK: private-alpha Tor launch gated live attempt harness validated (CI-safe; local-only; default remains blocked)."
