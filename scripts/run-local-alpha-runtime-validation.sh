#!/bin/sh
# Local alpha runtime validation runner — CI-safe by default.
# Manual/local modes require developer-installed CEF SDK and Tor for full validation.
# Does not download, install, or call external networks in default modes.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
# shellcheck source=scripts/lib/cef-common.sh
. "$ROOT/scripts/lib/cef-common.sh"
# shellcheck source=scripts/lib/leak-validation-common.sh
. "$ROOT/scripts/lib/leak-validation-common.sh"

DOC="docs/local-alpha-runtime-validation.md"
TEMPLATE="docs/templates/local-alpha-runtime-validation-results.md"
OUTPUT_DIR="$ROOT/build/local-alpha-validation"
MODE="--check-only"

usage() {
  cat <<EOF
Usage: $0 [--check-only|--manual-plan|--detect|--results-template|--run-local|--help]

Modes:
  --check-only         Run CI-safe document checker only (default)
  --manual-plan        Print local/manual validation checklist (no live tests)
  --detect             Report local CEF SDK and Tor presence (no network/install)
  --results-template   Print path to the results template
  --run-local          Opt-in local orchestration (existing scripts; gitignored summary)
  --help               Show this help

Default mode is CI-safe. Missing CEF or Tor is not a failure in default modes.
Does not guarantee anonymity. Manual validation required for runtime privacy behavior.
See $DOC
EOF
}

ltor_print_local_alpha_intro() {
  cat <<'EOF'
L.T.O.R local alpha runtime validation
--------------------------------------
Experimental prototype — does not guarantee anonymity.
Manual validation required. Not production ready.
Not intended for high-risk browsing.

Default modes are CI-safe (no CEF, Tor, network, or live runtime required).
EOF
}

ltor_detect_cef_detail() {
  if cef_root="$(ltor_find_cef_root "$ROOT" 2>/dev/null)"; then
    printf 'detected (%s)\n' "$cef_root"
    return 0
  fi
  if [ -n "${LTOR_CEF_ROOT:-}" ]; then
    printf 'path set but layout incomplete (%s)\n' "$LTOR_CEF_ROOT"
    return 0
  fi
  printf '%s\n' "not detected"
  return 0
}

ltor_detect_tor_detail() {
  if command -v tor >/dev/null 2>&1; then
    tor_path="$(command -v tor)"
    printf 'detected (%s)\n' "$tor_path"
    return 0
  fi
  for candidate in /opt/homebrew/bin/tor /usr/local/bin/tor /usr/bin/tor; do
    if [ -x "$candidate" ]; then
      printf 'detected (%s)\n' "$candidate"
      return 0
    fi
  done
  if [ -n "${LTOR_TOR_BINARY:-}" ] && [ -x "${LTOR_TOR_BINARY}" ]; then
    printf 'detected (%s)\n' "$LTOR_TOR_BINARY"
    return 0
  fi
  printf '%s\n' "not detected"
  return 0
}

ltor_print_manual_plan() {
  cat <<EOF
Local alpha runtime validation — manual plan
============================================
Manual validation required. Does not guarantee anonymity.
Does not prove leak-free behavior or fingerprint-proofing.
Best-effort cleanup only — not secure deletion.

1. Detect local dependencies
   ./scripts/run-local-alpha-runtime-validation.sh --detect

2. CEF runtime (if SDK available)
   ./scripts/run-local-cef-demo.sh --check-only
   ./scripts/run-local-cef-demo.sh --prepare-start-page
   ./scripts/run-local-cef-demo.sh --proxy-check
   ./scripts/run-local-cef-demo.sh --navigation-check
   ./scripts/run-local-cef-demo.sh --download-check
   ./scripts/run-local-cef-demo.sh --permission-check
   ./scripts/run-local-cef-demo.sh --protocol-check
   # With LTOR_CEF_ROOT: --run or --attempt-window

3. Tor runtime (if Tor available)
   ./scripts/run-local-tor-demo.sh --check-only
   ./scripts/run-local-tor-demo.sh --readiness

4. Integration and leak validation plan
   ./scripts/run-local-runtime-integration.sh --summary
   ./scripts/run-runtime-leak-validation.sh --manual-plan

5. Storage and fingerprint scaffolds
   ./scripts/run-local-storage-demo.sh --check-only
   ./scripts/run-local-fingerprint-demo.sh --check-only

6. Manual observation (record pass/fail/not-run)
   - DNS/host resolver behavior
   - Clearnet fallback behavior
   - WebRTC exposure behavior
   - Storage/cookie/New Identity cleanup (best-effort only)

7. Record results
   Copy: docs/templates/local-alpha-runtime-validation-results.md

Full guide: $DOC
EOF
}

ltor_run_step_optional() {
  label="$1"
  shift
  script_path="$1"
  shift

  echo ""
  echo "--- $label ---"
  if [ ! -x "$script_path" ] && [ ! -f "$script_path" ]; then
    echo "status: not-run (script missing: $script_path)"
    return 0
  fi
  if sh "$script_path" "$@"; then
    echo "status: completed"
  else
    echo "status: failed (see output above; record in results template)"
  fi
}

ltor_run_local_orchestration() {
  timestamp="$(date -u +%Y%m%dT%H%M%SZ 2>/dev/null || date +%Y%m%dT%H%M%S)"
  summary_file="$OUTPUT_DIR/summary-$timestamp.txt"
  mkdir -p "$OUTPUT_DIR"

  {
    echo "L.T.O.R local alpha runtime validation summary"
    echo "Generated: $timestamp"
    echo ""
    echo "WARNING: local/manual validation only."
    echo "Does not guarantee anonymity."
    echo "Does not prove leak-free behavior."
    echo "Best-effort cleanup only. Not production ready."
    echo ""
    echo "CEF SDK: $(ltor_detect_cef_detail)"
    echo "Tor: $(ltor_detect_tor_detail)"
    if command -v git >/dev/null 2>&1; then
      echo "Git commit: $(git -C "$ROOT" rev-parse --short HEAD 2>/dev/null || echo unknown)"
    fi
    echo ""
  } | tee "$summary_file"

  ltor_run_step_optional "CEF demo check-only" "$ROOT/scripts/run-local-cef-demo.sh" --check-only | tee -a "$summary_file"
  ltor_run_step_optional "CEF proxy check" "$ROOT/scripts/run-local-cef-demo.sh" --proxy-check | tee -a "$summary_file"
  ltor_run_step_optional "CEF prepare start page" "$ROOT/scripts/run-local-cef-demo.sh" --prepare-start-page | tee -a "$summary_file"
  ltor_run_step_optional "Tor demo check-only" "$ROOT/scripts/run-local-tor-demo.sh" --check-only | tee -a "$summary_file"
  ltor_run_step_optional "Tor readiness" "$ROOT/scripts/run-local-tor-demo.sh" --readiness | tee -a "$summary_file"
  ltor_run_step_optional "Runtime integration" "$ROOT/scripts/run-local-runtime-integration.sh" --summary | tee -a "$summary_file"
  ltor_run_step_optional "Storage isolation" "$ROOT/scripts/run-local-storage-demo.sh" --check-only | tee -a "$summary_file"
  ltor_run_step_optional "Fingerprint preferences" "$ROOT/scripts/run-local-fingerprint-demo.sh" --check-only | tee -a "$summary_file"

  echo "" | tee -a "$summary_file"
  echo "Record pass/fail/not-run in: $TEMPLATE" | tee -a "$summary_file"
  echo "Summary written to: $summary_file" | tee -a "$summary_file"
  echo "This output is gitignored under build/local-alpha-validation/" | tee -a "$summary_file"
}

if [ "$#" -eq 0 ]; then
  MODE="--check-only"
else
  case "$1" in
    --check-only | --manual-plan | --detect | --results-template | --run-local)
      MODE="$1"
      ;;
    --help | -h)
      usage
      exit 0
      ;;
    *)
      echo "error: unknown option: $1" >&2
      usage >&2
      exit 1
      ;;
  esac
fi

ltor_print_local_alpha_intro

case "$MODE" in
  --check-only)
    exec "$ROOT/scripts/check-local-alpha-runtime-validation.sh"
    ;;
  --manual-plan)
    ltor_print_manual_plan
    echo ""
    echo "Local CEF SDK: $(ltor_detect_cef_detail)"
    echo "Local Tor: $(ltor_detect_tor_detail)"
    echo "Manual plan printed (no live tests run)."
    ;;
  --detect)
    echo ""
    echo "Local dependency detection (no network, no install, no repo mutation):"
    echo "  CEF SDK: $(ltor_detect_cef_detail)"
    echo "  Tor: $(ltor_detect_tor_detail)"
    echo ""
    echo "Missing CEF or Tor is informational only — not a CI failure."
    echo "See $DOC for full local validation workflow."
    ;;
  --results-template)
    template_path="$ROOT/$TEMPLATE"
    if [ ! -f "$template_path" ]; then
      echo "error: missing results template: $template_path" >&2
      exit 1
    fi
    echo "$template_path"
    echo ""
    echo "Copy this template and record pass/fail/not-run for each category."
    echo "Manual validation required. Does not guarantee anonymity."
    ;;
  --run-local)
    echo ""
    echo "WARNING: --run-local is explicit opt-in local/manual validation."
    echo "Does not guarantee anonymity. Does not prove leak-free behavior."
    echo "No destructive cleanup outside controlled project paths."
    echo ""
    ltor_run_local_orchestration
    ;;
esac
