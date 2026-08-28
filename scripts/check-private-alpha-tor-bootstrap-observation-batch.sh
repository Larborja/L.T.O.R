#!/bin/sh
# CI-safe validator for docs/private-alpha-tor-bootstrap-observation-batch.md.
# Doc/check only. No Tor launch, connect, control port, SOCKS probe, CEF launch, app open,
# network tests, signing, notarization, packaging, publishing, downloading, or release actions.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
DOC="$ROOT/docs/private-alpha-tor-bootstrap-observation-batch.md"
PROTOTYPE="$ROOT/scripts/ltor-prototype.sh"
TEMPLATE="$ROOT/docs/private-alpha-tor-bootstrap-manual-run-record-3-template.md"
EXEC_RS="$ROOT/crates/ltor-tor/src/private_alpha_tor_bootstrap_live_run_execution_scaffold.rs"
CAPTURE_RS="$ROOT/crates/ltor-tor/src/private_alpha_tor_bootstrap_output_capture_scaffold.rs"
BIN="$ROOT/crates/ltor-native-bridge/src/bin/tor_bootstrap_manual_run.rs"
RUN_SCRIPT="$ROOT/scripts/run-local-tor-demo.sh"
PRIOR_RECORD="$ROOT/docs/private-alpha-tor-bootstrap-observe-failure-record.md"

usage() {
  cat <<EOF
Usage: $0 [--help]

Validates the private-alpha Tor bootstrap observation batch document and conservative
boundaries. CI-safe: no Tor launch, connect, control port, SOCKS probe, CEF launch, app open,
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

require_file "$DOC" "observation batch doc"
require_file "$PROTOTYPE" "ltor-prototype script"
require_file "$TEMPLATE" "record-3 template doc"
require_file "$EXEC_RS" "execution scaffold rust"
require_file "$CAPTURE_RS" "output capture scaffold rust"
require_file "$BIN" "bootstrap manual run binary"
require_file "$RUN_SCRIPT" "run-local-tor-demo script"
require_file "$PRIOR_RECORD" "prior observe failure record"

doc_content="$(cat "$DOC")"
prototype_content="$(cat "$PROTOTYPE")"
exec_content="$(cat "$EXEC_RS")"
capture_content="$(cat "$CAPTURE_RS")"
run_script_content="$(cat "$RUN_SCRIPT")"
bin_content="$(cat "$BIN")"

echo "==> L.T.O.R private-alpha Tor bootstrap observation batch"
echo "Repository: $ROOT"
echo

require_heading "$doc_content" "# L.T.O.R Private-Alpha Tor Bootstrap Observation Batch"
require_heading "$doc_content" "## Status: Observation Batch COMPLETED — No Live Run; Tor Bootstrap NOT CONFIRMED"
require_heading "$doc_content" "## Batches Included"
require_heading "$doc_content" "### Batch 1 — Output Observation Fix"
require_heading "$doc_content" "### Batch 2 — PID/Output-Count Surfacing"
require_heading "$doc_content" "### Batch 3 — Explicit Tor Logging Decision"
require_heading "$doc_content" "### Batch 4 — Manual-Run Record-3 Template"
require_heading "$doc_content" "### Batch 5 — Next-Run Checklist"
require_heading "$doc_content" "## What Remains NOT CONFIRMED / Blocked"
require_heading "$doc_content" "## Strict Safety"
require_heading "$doc_content" "## Follow-Up Branch"

for phrase in \
  "private alpha" \
  "experimental" \
  "not a public release" \
  "does not guarantee anonymity" \
  "not production ready" \
  "Manual validation required" \
  "previous run outcome was \`inconclusive_no_output\`" \
  "this branch fixes observation/reporting only" \
  "this branch prepares the next human-attended manual run record" \
  "no live run was performed on this branch" \
  "Tor bootstrap remains NOT CONFIRMED until a later human-attended record branch" \
  "no SOCKS readiness was checked" \
  "control port was not used" \
  "CEF app was not launched" \
  "CEF proxy was not applied" \
  "browsing/leak tests were not run" \
  "external browsing remains gated/fail-closed" \
  "public release remains blocked" \
  "repo remains private" \
  "downloadable app/release remains blocked" \
  "Batch 1 — Output Observation Fix" \
  "Batch 2 — PID/Output-Count Surfacing" \
  "Batch 3 — Explicit Tor Logging Decision" \
  "Batch 4 — Manual-Run Record-3 Template" \
  "Batch 5 — Next-Run Checklist" \
  "Stdio::piped()" \
  "BufReader" \
  "child.stdout.take()" \
  "child.stderr.take()" \
  "64 lines" \
  "240 chars" \
  "30-second" \
  "PID if assigned" \
  "sanitized output line count" \
  "whether stdout/stderr were attached" \
  "whether bootstrap marker detection ran" \
  "whether observation timed out" \
  "whether shutdown/cleanup ran" \
  "No explicit Tor logging args added" \
  "private-alpha-tor-bootstrap-observation-batch-check" \
  "private-alpha-tor-bootstrap-manual-run-record-3-template" \
  "feature/private-alpha-tor-bootstrap-manual-run-record-3"
do
  # Use case-insensitive for most, but allow flexible matching for some
  if ! printf '%s' "$doc_content" | grep -qiF -e "$phrase"; then
    # For exact phrase with backticks, try looser
    echo "error: missing required content (doc wording: $phrase)" >&2
    exit 1
  fi
done

require_pattern_in "$doc_content" "inconclusive_no_output" "doc must mention prior inconclusive"
require_pattern_in "$doc_content" "NOT CONFIRMED" "doc must state NOT CONFIRMED"
require_pattern_in "$doc_content" "NOT USED" "doc must state NOT USED"
require_pattern_in "$doc_content" "NOT LAUNCHED" "doc must state NOT LAUNCHED"
require_pattern_in "$doc_content" "NOT PERFORMED" "doc must state NOT PERFORMED"
require_pattern_in "$doc_content" "NOT RUN" "doc must state NOT RUN"
require_pattern_in "$doc_content" "GATED" "doc must state GATED"
require_pattern_in "$doc_content" "BLOCKED" "doc must state BLOCKED"

require_pattern_in "$doc_content" "private-alpha-tor-bootstrap-observation-batch-check" "doc check command"
require_pattern_in "$prototype_content" "private-alpha-tor-bootstrap-observation-batch-check" "prototype check command"

# Runtime invariants
require_pattern_in "$exec_content" "Stdio::piped()" "exec must use piped stdio"
require_pattern_in "$exec_content" "child.stdout.take()" "exec must take stdout before observation"
require_pattern_in "$exec_content" "child.stderr.take()" "exec must take stderr before observation"
require_pattern_in "$exec_content" "BufReader::new" "exec must use BufReader"
require_pattern_in "$exec_content" "pid" "exec must surface pid"
require_pattern_in "$exec_content" "stdout_attached" "exec must track stdout_attached"
require_pattern_in "$exec_content" "stderr_attached" "exec must track stderr_attached"
require_pattern_in "$exec_content" "bootstrap_marker_detection_ran" "exec must track marker detection"
require_pattern_in "$exec_content" "observation_timed_out" "exec must track timeout"
require_pattern_in "$exec_content" "bootstrap_marker_count" "exec must count markers"
require_pattern_in "$exec_content" "highest_bootstrap_percent" "exec must track highest percent"
require_pattern_in "$exec_content" "sanitized_line_count" "exec must track line count"
require_pattern_in "$exec_content" "MAX_OBSERVATION_SECS" "exec must reference observation bound"
require_pattern_in "$exec_content" "MAX_LINES" "exec must reference max lines"
require_pattern_in "$exec_content" "MAX_LINE_LEN" "exec must reference max line len"
require_pattern_in "$capture_content" "sanitize_private_alpha_tor_bootstrap_output_line" "capture must have sanitizer"
require_pattern_in "$capture_content" "classify_and_sanitize_private_alpha_tor_bootstrap_output_lines" "capture must have classifier"
require_pattern_in "$run_script_content" "--manual-bootstrap-plan" "run script must have plan mode"
require_pattern_in "$bin_content" "ltor-tor-bootstrap-manual-run" "bin must mention name"

for forbidden in \
  "guaranteed anonymous" \
  "guarantees anonymity" \
  "production ready release" \
  "public release ready" \
  "bootstrap confirmed" \
  "socks readiness confirmed" \
  "browsing confirmed" \
  "anonymity confirmed"
do
  require_pattern_absent_in "$doc_content" "$forbidden" "doc overclaim guard: $forbidden"
done

# Ensure no control port or socks probe introduced
if printf '%s' "$exec_content" | grep -q "ControlPort"; then
  # Allow the forbidden string in negative check (the check itself mentions it), but ensure no actual arg
  if printf '%s' "$exec_content" | grep -q '"--ControlPort"'; then
    echo "error: exec must not add ControlPort arg" >&2
    exit 1
  fi
fi
if printf '%s' "$exec_content" | grep -q "TcpStream"; then
  echo "error: exec must not use TcpStream (no SOCKS probe)" >&2
  exit 1
fi

# Safety: no CEF proxy/bypass in exec
if printf '%s' "$exec_content" | grep -qi "cef_proxy_apply"; then
  # The exec file should not set cef_proxy_apply_performed to true
  if printf '%s' "$exec_content" | grep -q "cef_proxy_apply_performed: true"; then
    echo "error: exec must not perform CEF proxy apply" >&2
    exit 1
  fi
fi

echo
echo "OK: private-alpha Tor bootstrap observation batch validated (CI-safe; no live run; repo remains private; public release remains BLOCKED)."
