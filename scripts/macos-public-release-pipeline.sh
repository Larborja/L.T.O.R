#!/usr/bin/env bash
# Top-level macOS public-release pipeline for Lethe Browser (plan-first).
#
# Subcommands:
#   plan-public | plan | dry-run   — Developer ID sign + notary plan (fail-closed)
#   plan-adhoc                    — Ad-hoc / development plan
#   sign-plan                     — Alias for plan-public
#   verify-plan                   — codesign --verify --deep --strict plan
#   notary-plan                   — notarytool / stapler / spctl plan only
#   gatekeeper-status             — Honest Gatekeeper N/A/FAIL/UNKNOWN
#   checksum                      — SHA-256 of app zip / file
#   provenance                    — Write/print provenance manifest
#   state                         — Release-state honesty helpers
#
# Build is not required here. Default is plan. Execute signing only via
# scripts/lib/macos-release-signing.sh execute (explicit). CI must not require execute.

set -euo pipefail

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
SIGNING_LIB="$ROOT/scripts/lib/macos-release-signing.sh"
PROVENANCE_LIB="$ROOT/scripts/lib/macos-provenance-manifest.sh"
STATE_LIB="$ROOT/scripts/lib/macos-release-state-helpers.sh"

# shellcheck source=lib/macos-release-signing.sh
source "$SIGNING_LIB"

usage() {
  cat <<'EOF'
Usage: macos-public-release-pipeline.sh <command> [options]

Commands:
  plan-public | plan | dry-run | sign-plan
  plan-adhoc
  verify-plan
  notary-plan
  gatekeeper-status
  checksum [--file PATH | --zip PATH]
  provenance [--out PATH]
  state <show|honesty|...>

Options passed through to signing helpers:
  --app PATH   --zip PATH   --identity NAME

See docs/macos-public-release-signing.md
EOF
}

cmd="${1:-}"
if [[ -z "$cmd" || "$cmd" == "--help" || "$cmd" == "-h" ]]; then
  usage
  exit 0
fi
shift || true

case "$cmd" in
  plan-public|plan|dry-run|sign-plan)
    ltor_signing_main plan-public "$@"
    ;;
  plan-adhoc)
    ltor_signing_main plan-adhoc "$@"
    ;;
  verify-plan)
    ltor_signing_main verify-plan "$@"
    ;;
  notary-plan)
    ltor_signing_main notary-plan "$@"
    ;;
  gatekeeper-status)
    ltor_signing_main gatekeeper-status "$@"
    ;;
  checksum)
    file=""
    while [[ $# -gt 0 ]]; do
      case "$1" in
        --file|--zip)
          file="${2:?$1 requires a path}"
          shift 2
          ;;
        --app)
          # checksum of app is unusual; allow but prefer zip
          file="${2:?--app requires a path}"
          shift 2
          ;;
        *)
          echo "error: unknown checksum option: $1" >&2
          exit 1
          ;;
      esac
    done
    if [[ -z "$file" ]]; then
      file="$(ltor_default_zip_path)"
    fi
    if [[ ! -f "$file" ]]; then
      echo "error: checksum target not found: $file" >&2
      echo "hint: pass --file /path/to/artifact.zip after building Path A zip" >&2
      exit 1
    fi
    if command -v shasum >/dev/null 2>&1; then
      shasum -a 256 "$file"
    elif command -v sha256sum >/dev/null 2>&1; then
      sha256sum "$file"
    else
      echo "error: neither shasum nor sha256sum found" >&2
      exit 1
    fi
    ;;
  provenance)
    bash "$PROVENANCE_LIB" "$@"
    ;;
  state)
    bash "$STATE_LIB" "$@"
    ;;
  execute)
    echo "error: pipeline defaults to plan and must not run Apple signing tools." >&2
    echo "error: after reviewing plan-public, Product Owner may run on a build Mac:" >&2
    echo "  LTOR_HUMAN_APPROVED_CODESIGN_EXECUTE=1 LTOR_SIGNING_MODE=public \\" >&2
    echo "    $SIGNING_LIB execute --app \"\$APP\"" >&2
    echo "error: Stage A / CI must not invoke execute." >&2
    exit 1
    ;;
  *)
    echo "error: unknown command: $cmd" >&2
    usage >&2
    exit 1
    ;;
esac
