#!/bin/sh
# Local-only storage isolation runtime demo runner.
# Default --check-only mode is CI-safe (no CEF SDK or Tor required).
# Not part of check-all.sh or CI.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
# shellcheck source=scripts/lib/storage-common.sh
. "$ROOT/scripts/lib/storage-common.sh"

DOC="docs/storage-isolation.md"
MODE="--check-only"

usage() {
  cat <<EOF
Usage: $0 [--check-only|--summary|--help]

Modes:
  --check-only  Validate storage isolation report content (default, CI-safe)
  --summary     Print human-readable storage isolation report
  --help        Show this help

No CEF startup, Tor spawn, UI dev server, backend, database, or network calls.
See $DOC
EOF
}

if [ "$#" -eq 0 ]; then
  MODE="--check-only"
else
  case "$1" in
    --check-only | --summary)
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

validate_report() {
  report="$1"

  for pattern in \
    "storage isolation runtime report" \
    "does not guarantee anonymity" \
    "best-effort" \
    "storage_mode: ephemeral_session" \
    "persistent_storage_disabled: true" \
    "cookies_storage_policy: session_only_not_persisted" \
    "download_metadata_policy: not_persisted" \
    "download_metadata_persistence: false" \
    "persist_session_cookies: false" \
    "persist_user_preferences: false" \
    "cleanup_method: best_effort_remove_dir" \
    "secure_deletion_claimed: false" \
    "new_identity_cleanup_available: true" \
    "profile_root_path_label: build/local-storage-demo/sessions/"
  do
    if ! printf '%s' "$report" | grep -q "$pattern"; then
      echo "error: storage report missing expected line: $pattern" >&2
      exit 1
    fi
  done

  if printf '%s' "$report" | grep -qi "untraceable"; then
    echo "error: storage report must not claim untraceability." >&2
    exit 1
  fi

  if printf '%s' "$report" | grep -qi "guaranteed anonymous"; then
    echo "error: storage report must not claim guaranteed anonymity." >&2
    exit 1
  fi

  if printf '%s' "$report" | grep -Eqi '(claim|guarantee|perform).*secure deletion'; then
    echo "error: storage report must not claim secure deletion." >&2
    exit 1
  fi
}

run_check_only() {
  ltor_print_local_storage_demo_intro
  echo
  echo "Repository: $ROOT"
  echo "Mode: check-only (CI-safe)"
  echo

  if ! grep -q "ltor-storage-isolation-demo" "$ROOT/crates/ltor-native-bridge/Cargo.toml"; then
    echo "error: missing ltor-storage-isolation-demo binary." >&2
    exit 1
  fi

  if ! grep -q "mod storage_isolation" "$ROOT/crates/ltor-native-bridge/src/lib.rs"; then
    echo "error: storage isolation module not wired in native bridge." >&2
    exit 1
  fi

  echo "==> Storage isolation runtime report"
  report="$(ltor_run_storage_isolation_report "$ROOT")"
  printf '%s\n' "$report"
  validate_report "$report"

  echo
  echo "OK: storage isolation runtime dry-run completed."
  echo "See $DOC"
}

case "$MODE" in
  --check-only)
    run_check_only
    ;;
  --summary)
    ltor_run_storage_isolation_report "$ROOT"
    ;;
esac
