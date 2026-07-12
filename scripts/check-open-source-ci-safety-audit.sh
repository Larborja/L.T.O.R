#!/bin/sh
# CI-safe validator for open-source CI safety audit.
# No CEF SDK, Tor, macOS, Xcode, network, signing, or notarization required.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
AUDIT_DOC="$ROOT/docs/open-source-ci-safety-audit.md"
CI_WORKFLOW="$ROOT/.github/workflows/ci.yml"
README="$ROOT/README.md"
SECURITY_REVIEW="$ROOT/docs/open-source-readiness-security-review.md"
DOCS_CLEANUP="$ROOT/docs/open-source-readiness-docs-cleanup.md"
LICENSE_READINESS="$ROOT/docs/open-source-license-and-disclaimer.md"
PROTOTYPE="$ROOT/scripts/ltor-prototype.sh"
CHECK_UI="$ROOT/scripts/check-ui.sh"
CHECK_RUST="$ROOT/scripts/check-rust.sh"
CHECK_NATIVE="$ROOT/scripts/check-native-placeholder.sh"

usage() {
  cat <<EOF
Usage: $0 [--help]

Validates open-source CI safety audit documentation and conservative
CI workflow boundaries. CI-safe: no CEF, Tor, network, or signing required.

See $AUDIT_DOC
EOF
}

if [ "${1:-}" = "--help" ] || [ "${1:-}" = "-h" ]; then
  usage
  exit 0
fi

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
  label="$3"
  if ! printf '%s' "$content" | grep -q "^$heading$"; then
    echo "error: missing required heading ($label): $heading" >&2
    exit 1
  fi
}

require_pattern_in() {
  content="$1"
  pattern="$2"
  label="$3"
  if ! printf '%s' "$content" | grep -qi "$pattern"; then
    echo "error: missing required content ($label): $pattern" >&2
    exit 1
  fi
}

forbidden_in_ci_text() {
  text="$1"
  label="$2"

  for pattern in \
    "LTOR_ENABLE_LOCAL_CEF=ON" \
    "run-local-cef-demo" \
    "run-local-tor-demo" \
    "check-cef-runtime-scaffold.sh --build" \
    "build-private-alpha-artifact" \
    "notarytool" \
    "codesign" \
    "productsign" \
    "gh release create" \
    "softprops/action-gh-release" \
    "secrets\." \
    "LTOR_RUN_TOR_RUNTIME_TESTS=1" \
    "LTOR_TOR_BINARY" \
    "socks probe" \
    "control.port" \
    "dns.leak" \
    "leak.test" \
    "osascript" \
    "security find-generic-password" \
    "/usr/bin/lldb"
  do
    if printf '%s' "$text" | grep -qi "$pattern"; then
      echo "error: prohibited CI pattern detected ($label): $pattern" >&2
      exit 1
    fi
  done
}

require_file "$AUDIT_DOC" "CI safety audit doc"
require_file "$CI_WORKFLOW" "CI workflow"
require_file "$README" "README.md"
require_file "$SECURITY_REVIEW" "security review doc"
require_file "$DOCS_CLEANUP" "docs cleanup doc"
require_file "$LICENSE_READINESS" "license readiness doc"
require_file "$PROTOTYPE" "ltor-prototype script"
require_file "$CHECK_UI" "check-ui script"
require_file "$CHECK_RUST" "check-rust script"
require_file "$CHECK_NATIVE" "check-native-placeholder script"

for readiness_script in \
  "$ROOT/scripts/check-open-source-governance.sh" \
  "$ROOT/scripts/check-open-source-readiness-security-review.sh" \
  "$ROOT/scripts/check-open-source-readiness-docs-cleanup.sh" \
  "$ROOT/scripts/check-open-source-license-and-disclaimer.sh" \
  "$ROOT/scripts/check-open-source-ci-safety-audit.sh"
do
  require_file "$readiness_script" "open-source readiness script"
done

audit_content="$(cat "$AUDIT_DOC")"
workflow_content="$(cat "$CI_WORKFLOW")"
readme_content="$(cat "$README")"
prototype_content="$(cat "$PROTOTYPE")"
ci_scripts_content="$(cat "$CHECK_UI")
$(cat "$CHECK_RUST")
$(cat "$CHECK_NATIVE")"

workflows_content=""
for workflow in "$ROOT"/.github/workflows/*.yml "$ROOT"/.github/workflows/*.yaml; do
  if [ -f "$workflow" ]; then
    workflows_content="${workflows_content}$(cat "$workflow")
"
  fi
done

echo "==> L.T.O.R open-source CI safety audit check"
echo "Repository: $ROOT"
echo

require_heading "$audit_content" "# Open-Source CI Safety Audit" "audit doc title"
require_heading "$audit_content" "## Purpose" "audit purpose"
require_heading "$audit_content" "## This Checkpoint Does Not" "audit boundaries"
require_heading "$audit_content" "## CI Safety Checklist" "audit checklist"
require_heading "$audit_content" "## Public Release Status" "public release status"
require_heading "$audit_content" "## Manual Notes Before Making the Repository Public" "manual notes"

for phrase in \
  "experimental" \
  "private alpha" \
  "Manual validation required" \
  "does not guarantee anonymity" \
  "not production ready" \
  "CEF-free" \
  "Tor-free" \
  "signing-free" \
  "not ready" \
  "open-source-ci-safety-audit-check" \
  "feature/tor-runtime-private-alpha-live-spawn-planning"
do
  require_pattern_in "$audit_content" "$phrase" "audit doc: $phrase"
done

require_pattern_in "$workflow_content" "check-ui.sh" "CI UI check"
require_pattern_in "$workflow_content" "check-rust.sh" "CI rust check"
require_pattern_in "$workflow_content" "check-native-placeholder.sh" "CI native placeholder check"
require_pattern_in "$workflow_content" "contents: read" "CI read-only permissions"
require_pattern_in "$readme_content" "open-source-ci-safety-audit" "README CI audit reference"
require_pattern_in "$prototype_content" "open-source-ci-safety-audit-check" "prototype command"

forbidden_in_ci_text "$workflows_content" "GitHub workflows"
forbidden_in_ci_text "$ci_scripts_content" "CI-invoked scripts"

if printf '%s' "$workflows_content" | grep -Eqi 'curl[[:space:]]+http|wget[[:space:]]+http'; then
  echo "error: CI workflow appears to fetch arbitrary HTTP resources" >&2
  exit 1
fi

if printf '%s' "$workflows_content" | grep -Eqi '\btor\b'; then
  echo "error: CI workflow references tor binary/command" >&2
  exit 1
fi

echo "OK: open-source CI safety audit validated."
echo "  audit document: present"
echo "  CI workflow: offline-safe scope"
echo "  CI-invoked scripts: no prohibited patterns"
echo "  open-source readiness scripts: present"
echo
echo "Note: this check is CI-safe — no Tor execution, spawn, connect, CEF apply, network, or signing."
