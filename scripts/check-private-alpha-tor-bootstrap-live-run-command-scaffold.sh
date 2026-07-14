#!/bin/sh
# CI-safe validator for docs/private-alpha-tor-bootstrap-live-run-command-scaffold.md and the Rust scaffold.
# No Tor launch, daemon start, live capture, shutdown, cleanup, connect, control port, SOCKS probe,
# CEF launch, network, signing, notarization, packaging, publishing, download, or release.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
DOC="$ROOT/docs/private-alpha-tor-bootstrap-live-run-command-scaffold.md"
RS="$ROOT/crates/ltor-tor/src/private_alpha_tor_bootstrap_live_run_command_scaffold.rs"
BIN="$ROOT/crates/ltor-native-bridge/src/bin/tor_bootstrap_manual_run.rs"
PROTOTYPE="$ROOT/scripts/ltor-prototype.sh"
SESSION="$ROOT/crates/ltor-session/src/lib.rs"
RUN_SCRIPT="$ROOT/scripts/run-local-tor-demo.sh"
BRIDGE_CARGO="$ROOT/crates/ltor-native-bridge/Cargo.toml"
MANUAL_RECORD_DOC="$ROOT/docs/private-alpha-tor-bootstrap-manual-run-record.md"
LIVE_ENABLE_DOC="$ROOT/docs/private-alpha-tor-bootstrap-live-enable-scaffold.md"
CONFIG="$ROOT/crates/ltor-core/src/config.rs"

usage() {
  cat <<EOF
Usage: $0 [--help]

Validates the private-alpha Tor bootstrap live-run command scaffold doc and Rust invariants.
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

require_file "$DOC" "bootstrap live-run command scaffold doc"
require_file "$RS" "bootstrap live-run command scaffold rust module"
require_file "$BIN" "bootstrap manual run binary"
require_file "$PROTOTYPE" "ltor-prototype script"
require_file "$SESSION" "ltor-session"
require_file "$RUN_SCRIPT" "run-local-tor-demo script"
require_file "$BRIDGE_CARGO" "ltor-native-bridge Cargo.toml"
require_file "$MANUAL_RECORD_DOC" "manual run record doc"
require_file "$LIVE_ENABLE_DOC" "live-enable scaffold doc"
require_file "$CONFIG" "ltor-core config"

doc_content="$(cat "$DOC")"
rs_content="$(cat "$RS")"
bin_content="$(cat "$BIN")"
prototype_content="$(cat "$PROTOTYPE")"
session_content="$(cat "$SESSION")"
run_script_content="$(cat "$RUN_SCRIPT")"
bridge_cargo_content="$(cat "$BRIDGE_CARGO")"
config_content="$(cat "$CONFIG")"

echo "==> L.T.O.R private-alpha Tor bootstrap live-run command scaffold"
echo "Repository: $ROOT"
echo

require_heading "$doc_content" "# L.T.O.R Private-Alpha Tor Bootstrap Live-Run Command Scaffold"
require_heading "$doc_content" "## Status: Live-Run Command SCAFFOLDED / EXECUTION DELEGATED"
require_heading "$doc_content" "## Repo-Supported Commands"
require_heading "$doc_content" "## Plan / Dry-Run Behavior"
require_heading "$doc_content" "## Execute Behavior"
require_heading "$doc_content" "## Follow-Up Branch"
require_heading "$doc_content" "## Public Release Remains Blocked"

for phrase in \
  "private alpha" \
  "experimental" \
  "not a public release" \
  "does not guarantee anonymity" \
  "not production ready" \
  "Manual validation required" \
  "EXECUTION DELEGATED" \
  "NOT CONFIRMED" \
  "NOT USED" \
  "NOT LAUNCHED" \
  "NOT PERFORMED" \
  "LIMITED CONFIRMED" \
  "GATED" \
  "BLOCKED" \
  "live_run_execution_scaffold_requires_human_attended_gates" \
  "live_run_command_not_configured" \
  "live_run_command_gated_blocked" \
  "live_run_command_ci_blocked" \
  "live_run_command_planned" \
  "live_run_execute_delegated_to_execution_scaffold" \
  "live_bootstrap_not_started" \
  "ltor-tor-bootstrap-manual-run" \
  "--manual-bootstrap-plan" \
  "--manual-bootstrap-run" \
  "LTOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_ENABLE" \
  "LTOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_ATTEMPT" \
  "feature/private-alpha-tor-bootstrap-manual-run-record-2"
do
  require_pattern_in "$doc_content" "$phrase" "doc wording: $phrase"
done

require_pattern_in "$doc_content" "private-alpha-tor-bootstrap-live-run-command-scaffold-check" "doc check command"
require_pattern_in "$prototype_content" "private-alpha-tor-bootstrap-live-run-command-scaffold-check" "prototype check command"

require_pattern_in "$rs_content" "evaluate_private_alpha_tor_bootstrap_live_run_command_plan" "rust plan fn"
require_pattern_in "$rs_content" "attempt_private_alpha_tor_bootstrap_live_run_command_execute" "rust execute fn"
require_pattern_in "$rs_content" "evaluate_private_alpha_tor_bootstrap_live_enable_plan" "composes live-enable"
require_pattern_in "$rs_content" "attempt_private_alpha_tor_bootstrap_live_run_execution" "delegates to execution scaffold"
require_pattern_in "$rs_content" "live_daemon_execution_compiled_out_of_test_builds" "test compile-out path"
require_pattern_in "$rs_content" "ClearedTorRuntimeTestEnv" "rust env lock"
require_pattern_absent_in "$rs_content" "Command::new" "scaffold must not spawn"
require_pattern_absent_in "$rs_content" "process::Command" "scaffold must not import Command"
require_pattern_absent_in "$rs_content" "TcpStream" "scaffold must not open sockets"
require_pattern_absent_in "$rs_content" "std::fs::remove" "scaffold must not delete paths"
require_pattern_absent_in "$rs_content" "libc::kill" "scaffold must not libc kill"

require_pattern_in "$bin_content" "ltor-tor-bootstrap-manual-run" "binary name in help"
require_pattern_in "$bin_content" "evaluate_private_alpha_tor_bootstrap_live_run_command_plan" "binary calls plan"
require_pattern_in "$bin_content" "attempt_private_alpha_tor_bootstrap_live_run_command_execute" "binary calls execute"
require_pattern_in "$bin_content" "gated bounded live-run execution scaffold" "binary documents execution scaffold"
require_pattern_in "$bin_content" "binary_is_non_bundled" "binary rejects bundled Tor paths"
require_pattern_in "$bin_content" "data_dir_is_approved_temp_runtime_path" "binary gates approved temp data dir"
require_pattern_in "$bin_content" "extra arguments are not accepted" "binary rejects arbitrary argv"
require_pattern_absent_in "$bin_content" "Command::new" "binary must not spawn directly"
require_pattern_absent_in "$bin_content" "process::Command" "binary must not import Command"

require_pattern_in "$bridge_cargo_content" "ltor-tor-bootstrap-manual-run" "bin registered in Cargo.toml"
require_pattern_in "$run_script_content" "--manual-bootstrap-plan" "run script plan mode"
require_pattern_in "$run_script_content" "--manual-bootstrap-run" "run script execute mode"
require_pattern_in "$run_script_content" "ltor-tor-bootstrap-manual-run" "run script delegates to binary"

require_pattern_in "$session_content" "tor_runtime_private_alpha_tor_bootstrap_live_run_command_scaffold_diagnostics" "session diagnostics"
require_pattern_in "$config_content" "DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_COMMAND_SCAFFOLD_ENABLED" "config enabled constant"
require_pattern_in "$config_content" "live_run_execution_scaffold_requires_human_attended_gates" "config execute blocker"
require_pattern_in "$config_content" "private-alpha-tor-bootstrap-live-run-command-scaffold-check" "config check command"

for forbidden in \
  "guaranteed anonymous" \
  "guarantees anonymity" \
  "production ready release" \
  "public release ready" \
  "bootstrap confirmed" \
  "socks readiness confirmed" \
  "browsing confirmed" \
  "daemon start confirmed"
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

echo "OK: private-alpha Tor bootstrap live-run command scaffold validated (CI-safe; scaffold only; public release remains BLOCKED)."
