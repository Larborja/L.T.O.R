#!/bin/sh
# CI-safe validator for final open-source public repository readiness review.
# No CEF SDK, Tor, macOS, Xcode, network, signing, or notarization required.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
FINAL_DOC="$ROOT/docs/open-source-public-repo-final-review.md"
README="$ROOT/README.md"
LICENSE_FILE="$ROOT/LICENSE"
DISCLAIMER="$ROOT/docs/open-source-disclaimer.md"
SECURITY="$ROOT/SECURITY.md"
CONTRIBUTING="$ROOT/CONTRIBUTING.md"
CONDUCT="$ROOT/CODE_OF_CONDUCT.md"
GOV_DOC="$ROOT/docs/open-source-governance.md"
SECURITY_REVIEW_DOC="$ROOT/docs/open-source-readiness-security-review.md"
DOCS_CLEANUP_DOC="$ROOT/docs/open-source-readiness-docs-cleanup.md"
LICENSE_READINESS_DOC="$ROOT/docs/open-source-license-and-disclaimer.md"
CI_AUDIT_DOC="$ROOT/docs/open-source-ci-safety-audit.md"
THREAT_MODEL="$ROOT/docs/security-threat-model-alpha.md"
CI_WORKFLOW="$ROOT/.github/workflows/ci.yml"
PROTOTYPE="$ROOT/scripts/ltor-prototype.sh"

usage() {
  cat <<EOF
Usage: $0 [--help]

Validates final open-source public repository readiness documentation.
CI-safe: no CEF, Tor, network, or signing required.

See $FINAL_DOC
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

is_negated_context() {
  line="$1"
  normalized="$(printf '%s' "$line" | tr -d '*`[]')"
  printf '%s' "$normalized" | grep -Eqi \
    'does not guarantee|does not claim|does not provide|does not prove|do not use|do not claim|do not perform|not claim|not provide|not production|no production|no bug bounty|no SLA|no guaranteed|no leak-free|no fingerprint-proof|no secure deletion|no untraceable|no military-grade|no anonymity|not signed|not notarized|not App Store|not intended|must not|forbidden|prohibited|rejected standalone|rejected examples|do not use these|example boundary|listing as rejected|out of scope|limitations|experimental|manual validation|responsible disclosure|best-effort|scaffold|placeholder|governance|not launched|not active|blocked|deferred|does not spawn|no spawn|no live|not ready|private alpha|private testing|manual pre-release|not a replacement|manual maintainer|manually|\| No |without warranty|unchanged by this branch'
}

is_prohibited_list_context() {
  line="$1"
  normalized="$(printf '%s' "$line" | tr -d '*`[]')"
  printf '%s' "$normalized" | grep -Eqi \
    'rejected standalone|do not use these|^-[[:space:]]|prohibited standalone|must not|Contributors must not|Rejected standalone'
}

check_unsafe_line() {
  line="$1"
  phrase="$2"

  if ! printf '%s' "$line" | grep -Eqi "$phrase"; then
    return 0
  fi

  if is_negated_context "$line"; then
    return 0
  fi

  if is_prohibited_list_context "$line"; then
    return 0
  fi

  echo "error: unsafe standalone claim detected ($phrase): $line" >&2
  return 1
}

is_bundled_binary_name() {
  base="$1"
  case "$base" in
    tor|tor.exe|libcef.so|libcef.dylib) return 0 ;;
    Chromium\ Embedded\ Framework) return 0 ;;
    *) return 1 ;;
  esac
}

require_file "$FINAL_DOC" "final review doc"
require_file "$README" "README.md"
require_file "$LICENSE_FILE" "LICENSE"
require_file "$DISCLAIMER" "disclaimer doc"
require_file "$SECURITY" "SECURITY.md"
require_file "$CONTRIBUTING" "CONTRIBUTING.md"
require_file "$CONDUCT" "CODE_OF_CONDUCT.md"
require_file "$GOV_DOC" "governance doc"
require_file "$SECURITY_REVIEW_DOC" "security review doc"
require_file "$DOCS_CLEANUP_DOC" "docs cleanup doc"
require_file "$LICENSE_READINESS_DOC" "license readiness doc"
require_file "$CI_AUDIT_DOC" "CI safety audit doc"
require_file "$THREAT_MODEL" "threat model doc"
require_file "$CI_WORKFLOW" "CI workflow"
require_file "$PROTOTYPE" "ltor-prototype script"

for check_script in \
  "$ROOT/scripts/check-open-source-governance.sh" \
  "$ROOT/scripts/check-open-source-readiness-security-review.sh" \
  "$ROOT/scripts/check-open-source-readiness-docs-cleanup.sh" \
  "$ROOT/scripts/check-open-source-license-and-disclaimer.sh" \
  "$ROOT/scripts/check-open-source-ci-safety-audit.sh" \
  "$ROOT/scripts/check-open-source-public-repo-final-review.sh"
do
  require_file "$check_script" "open-source readiness check script"
done

final_content="$(cat "$FINAL_DOC")"
readme_content="$(cat "$README")"
security_content="$(cat "$SECURITY")"
contributing_content="$(cat "$CONTRIBUTING")"
conduct_content="$(cat "$CONDUCT")"
disclaimer_content="$(cat "$DISCLAIMER")"
ci_content="$(cat "$CI_WORKFLOW")"
prototype_content="$(cat "$PROTOTYPE")"

public_content="$readme_content
$security_content
$contributing_content
$conduct_content
$disclaimer_content
$final_content"

echo "==> L.T.O.R open-source public repository final review check"
echo "Repository: $ROOT"
echo

require_heading "$final_content" "# Open-Source Public Repository Final Review" "final doc title"
require_heading "$final_content" "## Purpose" "final purpose"
require_heading "$final_content" "## This Checkpoint Does Not" "final boundaries"
require_heading "$final_content" "## Consolidated Readiness Chain" "readiness chain"
require_heading "$final_content" "## Final Readiness Checklist" "final checklist"
require_heading "$final_content" "## How to Make the Repository Public (Manual, After Merge)" "manual visibility steps"
require_heading "$final_content" "## Public Release Status" "public release status"

for phrase in \
  "experimental" \
  "private alpha" \
  "Manual validation required" \
  "does not guarantee anonymity" \
  "not production ready" \
  "not intended for high-risk browsing" \
  "make the repository public" \
  "change GitHub visibility" \
  "manual maintainer" \
  "not ready" \
  "open-source-public-repo-final-review-check" \
  "feature/tor-runtime-private-alpha-live-spawn-planning"
do
  require_pattern_in "$final_content" "$phrase" "final doc: $phrase"
done

for link in \
  "open-source-readiness-security-review" \
  "open-source-readiness-docs-cleanup" \
  "open-source-license-and-disclaimer" \
  "open-source-ci-safety-audit" \
  "open-source-disclaimer" \
  "LICENSE"
do
  require_pattern_in "$readme_content" "$link" "README link: $link"
done

require_pattern_in "$readme_content" "SECURITY.md" "README SECURITY link"
require_pattern_in "$readme_content" "CONTRIBUTING.md" "README CONTRIBUTING link"
require_pattern_in "$readme_content" "CODE_OF_CONDUCT.md" "README conduct link"
require_pattern_in "$readme_content" "open-source-public-repo-final-review" "README final review link"
require_pattern_in "$prototype_content" "open-source-public-repo-final-review-check" "prototype command"

for forbidden_ci in \
  "notarytool" \
  "codesign" \
  "gh release create" \
  "softprops/action-gh-release" \
  "secrets\."
do
  if printf '%s' "$ci_content" | grep -qi "$forbidden_ci"; then
    echo "error: CI workflow contains prohibited pattern: $forbidden_ci" >&2
    exit 1
  fi
done

tracked_binary_hits=""
while IFS= read -r f; do
  [ -n "$f" ] || continue
  if is_bundled_binary_name "$(basename "$f")"; then
    tracked_binary_hits="${tracked_binary_hits}${f}
"
  fi
done <<EOF
$(git -C "$ROOT" ls-files 2>/dev/null || true)
EOF

if [ -n "$tracked_binary_hits" ]; then
  echo "error: possible bundled Tor or CEF binary in git-tracked files" >&2
  printf '%s' "$tracked_binary_hits"
  exit 1
fi

unsafe_found=0
while IFS= read -r line || [ -n "$line" ]; do
  trimmed="$(printf '%s' "$line" | sed 's/^[[:space:]]*//;s/[[:space:]]*$//')"
  if [ -z "$trimmed" ]; then
    continue
  fi

  for phrase in \
    untraceable \
    'guaranteed anonymous' \
    battle-tested \
    military-grade
  do
    if ! check_unsafe_line "$trimmed" "$phrase"; then
      unsafe_found=1
    fi
  done

  if printf '%s' "$trimmed" | grep -Eqi 'production ready'; then
    if ! check_unsafe_line "$trimmed" 'production ready'; then
      unsafe_found=1
    fi
  fi
done <<EOF
$public_content
EOF

if [ "$unsafe_found" -ne 0 ]; then
  exit 1
fi

echo "OK: open-source public repository final review validated."
echo "  final review document: present"
echo "  readiness chain docs/checks: present"
echo "  LICENSE and disclaimer: present"
echo "  governance docs: linked from README"
echo "  conservative wording: present"
echo "  unsafe standalone claims: none detected"
echo "  tracked Tor/CEF binaries: none detected"
echo "  CI workflow: no release/signing/secrets patterns"
echo
echo "Note: making the repository public remains a manual maintainer action."
echo "Note: this check is CI-safe — no Tor execution, spawn, connect, CEF apply, network, or signing."
