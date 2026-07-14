#!/bin/sh
# CI-safe validator for docs/private-alpha-tor-launch-opt-in-gate-hardening.md.
# Doc-check only. No Tor launch, connect, control port, SOCKS probe, CEF launch, app open,
# network tests, signing, notarization, packaging, publishing, downloading, or release actions.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
DOC="$ROOT/docs/private-alpha-tor-launch-opt-in-gate-hardening.md"
PROTOTYPE="$ROOT/scripts/ltor-prototype.sh"
ATTEMPT_DOC="$ROOT/docs/private-alpha-tor-launch-manual-opt-in-attempt.md"
PLAN_DOC="$ROOT/docs/private-alpha-tor-launch-manual-opt-in-plan.md"
READINESS_DOC="$ROOT/docs/private-alpha-tor-launch-readiness-review.md"
IMPL_DOC="$ROOT/docs/tor-runtime-private-alpha-live-spawn-execution-implementation.md"
TOR_RUNTIME_DOC="$ROOT/docs/tor-runtime.md"
RUN_SCRIPT="$ROOT/scripts/run-local-tor-demo.sh"
TOR_CRATE_RUNTIME="$ROOT/crates/ltor-tor/src/runtime.rs"
IMPL_RS="$ROOT/crates/ltor-tor/src/private_alpha_live_spawn_execution_implementation.rs"
CONFIG_RS="$ROOT/crates/ltor-core/src/config.rs"

usage() {
  cat <<EOF
Usage: $0 [--help]

Validates the private-alpha Tor launch opt-in gate hardening document, the underlying code
invariants (default blocked, gated spawn compiled out of tests, explicit env gates), and
conservative safety boundaries. CI-safe: no Tor launch, connect, control port, SOCKS probe,
CEF launch, app open, network, signing, notarization, packaging, publishing, download, or release.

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
  doc_label="$3"
  if ! printf '%s' "$content" | grep -q "^$heading$"; then
    echo "error: $doc_label missing required heading: $heading" >&2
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

require_file "$DOC" "tor launch opt-in gate hardening doc"
require_file "$PROTOTYPE" "ltor-prototype script"
require_file "$ATTEMPT_DOC" "tor launch manual opt-in attempt doc"
require_file "$PLAN_DOC" "tor launch manual opt-in plan doc"
require_file "$READINESS_DOC" "tor launch readiness review doc"
require_file "$IMPL_DOC" "live spawn execution implementation doc"
require_file "$TOR_RUNTIME_DOC" "tor runtime doc"
require_file "$RUN_SCRIPT" "run-local-tor-demo script"
require_file "$TOR_CRATE_RUNTIME" "ltor-tor runtime.rs"
require_file "$IMPL_RS" "live spawn execution implementation rs"
require_file "$CONFIG_RS" "ltor-core config.rs"

doc_content="$(cat "$DOC")"
prototype_content="$(cat "$PROTOTYPE")"
run_script_content="$(cat "$RUN_SCRIPT")"
runtime_rs_content="$(cat "$TOR_CRATE_RUNTIME")"
impl_rs_content="$(cat "$IMPL_RS")"
config_rs_content="$(cat "$CONFIG_RS")"

echo "==> L.T.O.R private-alpha Tor launch opt-in gate hardening"
echo "Repository: $ROOT"
echo

require_heading "$doc_content" "# L.T.O.R Private-Alpha Tor Launch Opt-In Gate Hardening" "gate hardening"
require_heading "$doc_content" "## Status: Opt-In Gate Hardening (Docs/Check-Only; Default Remains Blocked)" "gate hardening"
require_heading "$doc_content" "## Prior Context" "gate hardening"
require_heading "$doc_content" "## What This Branch Does Not Do" "gate hardening"
require_heading "$doc_content" "## Existing Gated Spawn Implementation (Reviewed, Not Changed)" "gate hardening"
require_heading "$doc_content" "## Hardened Explicit Gate Contract (All Required Before Any Live Attempt)" "gate hardening"
require_heading "$doc_content" "## Exact Remaining Code Blocker Before a Live Attempt" "gate hardening"
require_heading "$doc_content" "## Tests / Default Blocked Behavior" "gate hardening"
require_heading "$doc_content" "## What This Document Does Not Confirm" "gate hardening"
require_heading "$doc_content" "## Stop / Fail-Closed Conditions" "gate hardening"
require_heading "$doc_content" "## Follow-Up Branch" "gate hardening"
require_heading "$doc_content" "## Public Release Remains Blocked" "gate hardening"

for safe_phrase in \
  "private alpha" \
  "experimental" \
  "not a public release" \
  "public release remains not ready" \
  "does not guarantee anonymity" \
  "not production ready" \
  "not intended for high-risk browsing" \
  "Manual validation required" \
  "docs/check-only" \
  "Default behavior remains blocked" \
  "NOT ATTEMPTED" \
  "NOT CONFIRMED" \
  "NOT PERFORMED" \
  "NOT LAUNCHED" \
  "NOT CLAIMED" \
  "GATED" \
  "BLOCKED" \
  "LIMITED CONFIRMED" \
  "LTOR_RUN_TOR_RUNTIME_TESTS" \
  "LTOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTE" \
  "LTOR_TOR_BINARY" \
  "LTOR_TOR_DATA_DIR" \
  "LTOR_TOR_SOCKS_HOST" \
  "LTOR_TOR_SOCKS_PORT" \
  "LTOR_TOR_CONTROL_PORT" \
  "LTOR_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS" \
  "cfg(not(test))" \
  "tor --version" \
  "cef_proxy_apply_performed: false" \
  "external_browsing_unlocked: false" \
  "direct_clearnet_fallback_allowed: false" \
  "proxy_bypass_allowed: false" \
  "does not spawn" \
  "feature/private-alpha-tor-launch-gated-live-attempt" \
  "feature/private-alpha-tor-launch-spawn-boundary-implementation"
do
  require_pattern_in "$doc_content" "$safe_phrase" "doc safe wording: $safe_phrase"
done

for reference in \
  "private-alpha-tor-launch-manual-opt-in-attempt.md" \
  "private-alpha-tor-launch-manual-opt-in-plan.md" \
  "private-alpha-tor-launch-readiness-review.md" \
  "tor-runtime-private-alpha-live-spawn-execution-implementation.md" \
  "tor-runtime.md"
do
  require_pattern_in "$doc_content" "$reference" "doc upstream reference: $reference"
done

for check_cmd in \
  "private-alpha-tor-launch-opt-in-gate-hardening-check" \
  "private-alpha-tor-launch-manual-opt-in-attempt-check"
do
  require_pattern_in "$doc_content" "$check_cmd" "doc check command: $check_cmd"
done

require_pattern_in "$prototype_content" "private-alpha-tor-launch-opt-in-gate-hardening-check" "prototype check command"

# Code invariants must remain intact (this branch does not change them).
require_pattern_in "$runtime_rs_content" "pub fn tor_spawn_enabled()" "runtime tor_spawn_enabled fn"
require_pattern_in "$impl_rs_content" "#[cfg(not(test))]" "gated spawn compiled out of tests"
require_pattern_in "$impl_rs_content" "attempt_private_alpha_live_spawn_execution_implementation" "gated spawn execution fn"
require_pattern_in "$impl_rs_content" "manual_execute_env_var_required" "manual execute env var gate"
require_pattern_in "$config_rs_content" "LTOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTE" "config manual execute env var constant"

# run-local-tor-demo must not gain a runnable live launch mode on this branch.
require_pattern_in "$run_script_content" "Tor is never spawned" "run script never spawn statement"
require_pattern_absent_in "$run_script_content" "--manual-live-launch" "run script no live launch mode added"

for forbidden in \
  "guaranteed anonymous" \
  "guarantees anonymity" \
  "production ready release" \
  "public release ready" \
  "tor confirmed successfully" \
  "browsing confirmed" \
  "traffic routed through tor confirmed" \
  "bootstrap confirmed" \
  "fully confirmed browser"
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

echo "OK: private-alpha Tor launch opt-in gate hardening validated (CI-safe; doc/check only; default remains blocked)."
