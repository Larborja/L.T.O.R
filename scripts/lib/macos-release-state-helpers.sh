#!/usr/bin/env bash
# Release-state honesty helpers for Lethe Browser macOS public releases.
#
# Allowed progressive states:
#   BUILT | CHECKSUMMED | SIGNED | NOTARISED | STAPLED | UPLOADED | VERIFIED
#
# Never invent UPLOADED/VERIFIED. Prefer REVIEW_REQUIRED when evidence conflicts
# or is missing. State file defaults to a temp path (does not dirty the repo).
# Override with LTOR_RELEASE_STATE_FILE.

set -euo pipefail

ROOT="${LTOR_ROOT:-$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd)}"
PROJECT_ROOT="${LTOR_PROJECT_ROOT:-$ROOT}"

VALID_STATES="BUILT|CHECKSUMMED|SIGNED|NOTARISED|STAPLED|UPLOADED|VERIFIED|NONE|REVIEW_REQUIRED"

STATES_FILE="${LTOR_RELEASE_STATE_FILE:-${TMPDIR:-/tmp}/ltor-macos-release-state.status}"

usage() {
  cat <<'EOF'
Usage: macos-release-state-helpers.sh <command>

Commands:
  show                         Print current state file
  honesty                      Print honesty rules + current assessment
  validate-state <STATE>       Exit 0 if STATE is in the allowed set
  mark <STATE>                 Record STATE (requires evidence flags for late states)
  assess-upload-docs           Assess Path A upload doc drift → REVIEW_REQUIRED if conflict
  reset                        Reset state file to NONE

Environment:
  LTOR_RELEASE_STATE_FILE      Path to state file (default under $TMPDIR)
  LTOR_UPLOAD_EVIDENCE=1       Required to mark UPLOADED
  LTOR_VERIFY_EVIDENCE=1       Required to mark VERIFIED
EOF
}

ensure_states_file() {
  if [[ ! -f "$STATES_FILE" ]]; then
    mkdir -p "$(dirname -- "$STATES_FILE")"
    cat >"$STATES_FILE" <<'EOF'
# Lethe Browser macOS Release State (local scratch; not a claim of release progress)
Current state: NONE
Notes: scaffolding only
Evidence:
  built: unset
  checksummed: unset
  signed: unset
  notarised: unset
  stapled: unset
  uploaded: unset
  verified: unset
EOF
  fi
}

is_valid_state() {
  local state="$1"
  [[ "$state" =~ ^($VALID_STATES)$ ]]
}

print_honesty_rules() {
  cat <<'EOF'
Honesty rules:
- Do not claim Gatekeeper PASS for unsigned or ad-hoc builds.
- Do not mark UPLOADED without LTOR_UPLOAD_EVIDENCE=1 and concrete evidence.
- Do not mark VERIFIED without LTOR_VERIFY_EVIDENCE=1 and prior UPLOADED.
- Doc conflicts (e.g. Path A local "not uploaded" vs post-upload "VERIFIED") → REVIEW_REQUIRED.
- Plan/dry-run scaffolding never advances NOTARISED/STAPLED/UPLOADED/VERIFIED.
EOF
}

show_states() {
  ensure_states_file
  echo "State file: $STATES_FILE"
  cat "$STATES_FILE"
}

current_state() {
  ensure_states_file
  grep '^Current state:' "$STATES_FILE" | sed 's/^Current state: //' | head -n1
}

set_current_state() {
  local state="$1"
  ensure_states_file
  if ! is_valid_state "$state"; then
    echo "error: invalid state '$state' (allowed: $VALID_STATES)" >&2
    return 1
  fi
  # portable in-place edit without assuming GNU sed
  local tmp
  tmp="$(mktemp)"
  sed "s/^Current state:.*$/Current state: $state/" "$STATES_FILE" >"$tmp"
  mv "$tmp" "$STATES_FILE"
}

set_evidence() {
  local key="$1"
  local value="$2"
  ensure_states_file
  local tmp
  tmp="$(mktemp)"
  sed "s/^  ${key}:.*$/  ${key}: ${value}/" "$STATES_FILE" >"$tmp"
  mv "$tmp" "$STATES_FILE"
}

mark_state() {
  local state="${1:-}"
  if [[ -z "$state" ]]; then
    echo "error: mark requires a STATE" >&2
    return 1
  fi
  if ! is_valid_state "$state"; then
    echo "error: invalid state '$state'" >&2
    return 1
  fi

  case "$state" in
    UPLOADED)
      if [[ "${LTOR_UPLOAD_EVIDENCE:-0}" != "1" ]]; then
        echo "error: refusing to mark UPLOADED without LTOR_UPLOAD_EVIDENCE=1" >&2
        set_current_state "REVIEW_REQUIRED"
        set_evidence uploaded "review_required"
        return 1
      fi
      set_current_state "UPLOADED"
      set_evidence uploaded "yes"
      ;;
    VERIFIED)
      if [[ "${LTOR_VERIFY_EVIDENCE:-0}" != "1" ]]; then
        echo "error: refusing to mark VERIFIED without LTOR_VERIFY_EVIDENCE=1" >&2
        set_current_state "REVIEW_REQUIRED"
        set_evidence verified "review_required"
        return 1
      fi
      local cur
      cur="$(current_state)"
      if [[ "$cur" != "UPLOADED" && "$cur" != "VERIFIED" && "$cur" != "STAPLED" ]]; then
        echo "error: VERIFIED requires prior upload/staple evidence; current=$cur → REVIEW_REQUIRED" >&2
        set_current_state "REVIEW_REQUIRED"
        return 1
      fi
      set_current_state "VERIFIED"
      set_evidence verified "yes"
      ;;
    BUILT)
      set_current_state "BUILT"; set_evidence built "yes"
      ;;
    CHECKSUMMED)
      set_current_state "CHECKSUMMED"; set_evidence checksummed "yes"
      ;;
    SIGNED)
      set_current_state "SIGNED"; set_evidence signed "yes"
      ;;
    NOTARISED)
      set_current_state "NOTARISED"; set_evidence notarised "yes"
      ;;
    STAPLED)
      set_current_state "STAPLED"; set_evidence stapled "yes"
      ;;
    REVIEW_REQUIRED|NONE)
      set_current_state "$state"
      ;;
    *)
      echo "error: unhandled state $state" >&2
      return 1
      ;;
  esac
  echo "RELEASE_STATE: $state (file=$STATES_FILE)"
}

assess_upload_docs() {
  # Path A doc drift: local artifact says not uploaded; post-upload doc historically claimed VERIFIED.
  local local_doc="$PROJECT_ROOT/docs/v0.1.1-path-a-local-artifact-record.md"
  local post_doc="$PROJECT_ROOT/docs/v0.1.1-path-a-github-release-post-upload-verification.md"
  echo "=== Upload doc honesty assessment ==="
  if [[ ! -f "$local_doc" || ! -f "$post_doc" ]]; then
    echo "STATUS: REVIEW_REQUIRED (missing Path A upload docs)"
    set_current_state "REVIEW_REQUIRED"
    return 0
  fi
  local local_not_uploaded=0
  local post_review=0
  if grep -qi 'not uploaded' "$local_doc"; then
    local_not_uploaded=1
  fi
  if grep -qi 'REVIEW_REQUIRED\|Doc Drift A9' "$post_doc"; then
    post_review=1
  fi
  if [[ "$local_not_uploaded" -eq 1 ]]; then
    echo "Local artifact record: not uploaded (honoured)"
  fi
  if [[ "$post_review" -eq 1 ]]; then
    echo "Post-upload verification doc: Doc Drift A9 / REVIEW_REQUIRED present"
  else
    echo "Post-upload verification doc: missing REVIEW_REQUIRED drift note"
  fi
  echo "Combined STATUS: REVIEW_REQUIRED — do not invent UPLOADED/VERIFIED from checksum references alone."
  set_current_state "REVIEW_REQUIRED"
  set_evidence uploaded "review_required"
  set_evidence verified "review_required"
}

honesty() {
  print_honesty_rules
  echo
  echo "Current state: $(current_state)"
  assess_upload_docs
}

reset_state() {
  rm -f "$STATES_FILE"
  ensure_states_file
  echo "RELEASE_STATE: reset to NONE ($STATES_FILE)"
}

case "${1:-show}" in
  show) show_states ;;
  honesty) honesty ;;
  validate-state)
    shift
    is_valid_state "${1:-}" && echo "OK: $1" || { echo "error: invalid state ${1:-}" >&2; exit 1; }
    ;;
  mark)
    shift
    mark_state "${1:-}"
    ;;
  assess-upload-docs) assess_upload_docs ;;
  reset) reset_state ;;
  --help|-h|help) usage ;;
  *)
    echo "error: unknown command: ${1:-}" >&2
    usage >&2
    exit 1
    ;;
esac
