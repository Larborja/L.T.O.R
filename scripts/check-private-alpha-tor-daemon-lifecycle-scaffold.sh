#!/bin/sh
# CI-safe validator for docs/private-alpha-tor-daemon-lifecycle-scaffold.md and the Rust scaffold.
# No Tor launch, daemon start, connect, control port, SOCKS probe, CEF launch, network, or release.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
DOC="$ROOT/docs/private-alpha-tor-daemon-lifecycle-scaffold.md"
RS="$ROOT/crates/ltor-tor/src/private_alpha_tor_daemon_lifecycle_scaffold.rs"
PROTOTYPE="$ROOT/scripts/ltor-prototype.sh"
SESSION="$ROOT/crates/ltor-session/src/lib.rs"
PLAN_DOC="$ROOT/docs/private-alpha-tor-bootstrap-readiness-plan.md"
CONFIG="$ROOT/crates/ltor-core/src/config.rs"

usage() {
  cat <<EOF
Usage: $0 [--help]

Validates the private-alpha Tor daemon lifecycle scaffold doc and Rust invariants.
CI-safe: no Tor launch, daemon start, connect, control port, SOCKS probe, CEF launch,
network, signing, notarization, packaging, publishing, download, or release.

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

require_file "$DOC" "daemon lifecycle scaffold doc"
require_file "$RS" "daemon lifecycle scaffold rust module"
require_file "$PROTOTYPE" "ltor-prototype script"
require_file "$SESSION" "ltor-session"
require_file "$PLAN_DOC" "bootstrap readiness plan doc"
require_file "$CONFIG" "ltor-core config"

doc_content="$(cat "$DOC")"
rs_content="$(cat "$RS")"
prototype_content="$(cat "$PROTOTYPE")"
session_content="$(cat "$SESSION")"
config_content="$(cat "$CONFIG")"

echo "==> L.T.O.R private-alpha Tor daemon lifecycle scaffold"
echo "Repository: $ROOT"
echo

require_heading "$doc_content" "# L.T.O.R Private-Alpha Tor Daemon Lifecycle Scaffold"
require_heading "$doc_content" "## Status: Daemon Lifecycle SCAFFOLDED / NOT LIVE CONFIRMED"
require_heading "$doc_content" "## Lifecycle Stages"
require_heading "$doc_content" "## Future Daemon Command Shape (Planned; Never Executed Here)"
require_heading "$doc_content" "## Env Gates Considered"
require_heading "$doc_content" "## Follow-Up Branch"
require_heading "$doc_content" "## Public Release Remains Blocked"

for phrase in \
  "private alpha" \
  "experimental" \
  "not a public release" \
  "does not guarantee anonymity" \
  "not production ready" \
  "Manual validation required" \
  "NOT LIVE CONFIRMED" \
  "NOT CONFIRMED" \
  "NOT USED" \
  "NOT LAUNCHED" \
  "NOT PERFORMED" \
  "LIMITED CONFIRMED" \
  "GATED" \
  "BLOCKED" \
  "not_configured" \
  "gated_blocked" \
  "command_planned" \
  "daemon_start_not_attempted" \
  "output_capture_not_active" \
  "shutdown_not_requested" \
  "cleanup_not_attempted" \
  "--DataDirectory" \
  "--SocksPort" \
  "127.0.0.1:9050" \
  "LTOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_ATTEMPT" \
  "LTOR_RUN_TOR_RUNTIME_TESTS" \
  "feature/private-alpha-tor-bootstrap-manual-attempt-plan"
do
  require_pattern_in "$doc_content" "$phrase" "doc wording: $phrase"
done

require_pattern_in "$doc_content" "private-alpha-tor-daemon-lifecycle-scaffold-check" "doc check command"
require_pattern_in "$prototype_content" "private-alpha-tor-daemon-lifecycle-scaffold-check" "prototype check command"

require_pattern_in "$rs_content" "plan_tor_runtime_private_alpha_tor_daemon_lifecycle_scaffold" "rust plan fn"
require_pattern_in "$rs_content" "evaluate_private_alpha_tor_daemon_lifecycle_plan" "rust evaluate fn"
require_pattern_in "$rs_content" "planned_private_alpha_tor_daemon_command_shape" "rust planned command shape"
require_pattern_in "$rs_content" "ClearedTorRuntimeTestEnv" "rust env lock"
require_pattern_in "$rs_content" "command_planned_daemon_start_blocked" "rust blocked start after plan"
require_pattern_in "$rs_content" "control_port_must_remain_unset" "rust control port gate"
require_pattern_absent_in "$rs_content" "Command::new" "scaffold must not spawn"
require_pattern_absent_in "$rs_content" "process::Command" "scaffold must not import Command"
require_pattern_absent_in "$rs_content" "TcpStream" "scaffold must not open sockets"

require_pattern_in "$session_content" "tor_runtime_private_alpha_tor_daemon_lifecycle_scaffold_diagnostics" "session diagnostics"
require_pattern_in "$config_content" "LTOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_ATTEMPT" "config bootstrap attempt env var"
require_pattern_in "$config_content" "DEFAULT_TOR_PRIVATE_ALPHA_TOR_DAEMON_LIFECYCLE_SCAFFOLD_ENABLED" "config enabled constant"

for forbidden in \
  "guaranteed anonymous" \
  "guarantees anonymity" \
  "production ready release" \
  "public release ready" \
  "bootstrap confirmed" \
  "daemon lifecycle confirmed" \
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

echo "OK: private-alpha Tor daemon lifecycle scaffold validated (CI-safe; scaffold only; public release remains BLOCKED)."
