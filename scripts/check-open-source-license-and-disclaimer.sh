#!/bin/sh
# CI-safe validator for open-source license and disclaimer readiness.
# No CEF SDK, Tor, macOS, Xcode, network, signing, or notarization required.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
READINESS_DOC="$ROOT/docs/open-source-license-and-disclaimer.md"
DISCLAIMER_DOC="$ROOT/docs/open-source-disclaimer.md"
LICENSE_FILE="$ROOT/LICENSE"
README="$ROOT/README.md"
SECURITY="$ROOT/SECURITY.md"
CONTRIBUTING="$ROOT/CONTRIBUTING.md"
CONDUCT="$ROOT/CODE_OF_CONDUCT.md"
GOV_DOC="$ROOT/docs/open-source-governance.md"
DOCS_CLEANUP="$ROOT/docs/open-source-readiness-docs-cleanup.md"
SECURITY_REVIEW="$ROOT/docs/open-source-readiness-security-review.md"
CI_WORKFLOW="$ROOT/.github/workflows/ci.yml"
PROTOTYPE="$ROOT/scripts/ltor-prototype.sh"

usage() {
  cat <<EOF
Usage: $0 [--help]

Validates open-source license and disclaimer readiness documentation.
CI-safe: no CEF, Tor, network, or signing required.

See $READINESS_DOC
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
    'does not guarantee|does not claim|does not provide|does not prove|do not use|do not claim|do not perform|not claim|not provide|not production|no production|no bug bounty|no SLA|no guaranteed|no leak-free|no fingerprint-proof|no secure deletion|no untraceable|no military-grade|no anonymity|not signed|not notarized|not App Store|not intended|must not|forbidden|prohibited|rejected standalone|rejected examples|do not use these|example boundary|listing as rejected|out of scope|limitations|experimental|manual validation|responsible disclosure|best-effort|scaffold|placeholder|governance|not launched|not active|blocked|deferred|does not spawn|no spawn|no live|not ready|private alpha|private testing|manual pre-release|not a replacement|\| No |without warranty'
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

require_file "$LICENSE_FILE" "LICENSE"
require_file "$DISCLAIMER_DOC" "open-source disclaimer doc"
require_file "$READINESS_DOC" "license/disclaimer readiness doc"
require_file "$README" "README.md"
require_file "$SECURITY" "SECURITY.md"
require_file "$CONTRIBUTING" "CONTRIBUTING.md"
require_file "$CONDUCT" "CODE_OF_CONDUCT.md"
require_file "$GOV_DOC" "open-source governance doc"
require_file "$DOCS_CLEANUP" "docs cleanup doc"
require_file "$SECURITY_REVIEW" "security review doc"
require_file "$CI_WORKFLOW" "CI workflow"
require_file "$PROTOTYPE" "ltor-prototype script"

license_content="$(cat "$LICENSE_FILE")"
disclaimer_content="$(cat "$DISCLAIMER_DOC")"
readiness_content="$(cat "$READINESS_DOC")"
readme_content="$(cat "$README")"
security_content="$(cat "$SECURITY")"
contributing_content="$(cat "$CONTRIBUTING")"
conduct_content="$(cat "$CONDUCT")"
gov_content="$(cat "$GOV_DOC")"
ci_content="$(cat "$CI_WORKFLOW")"
prototype_content="$(cat "$PROTOTYPE")"

public_content="$readme_content
$security_content
$contributing_content
$conduct_content
$disclaimer_content
$readiness_content
$gov_content"

echo "==> L.T.O.R open-source license and disclaimer check"
echo "Repository: $ROOT"
echo

require_heading "$readiness_content" "# Open-Source License and Disclaimer Readiness" "readiness doc title"
require_heading "$readiness_content" "## Purpose" "readiness purpose"
require_heading "$readiness_content" "## This Checkpoint Does Not" "readiness boundaries"
require_heading "$readiness_content" "## Readiness Checklist" "readiness checklist"
require_heading "$readiness_content" "## Public Release Status" "public release status"
require_heading "$readiness_content" "## Manual Notes Before Making the Repository Public" "manual notes"

require_heading "$disclaimer_content" "# L.T.O.R Open-Source Disclaimer" "disclaimer title"
require_heading "$disclaimer_content" "## No Anonymity or Security Guarantees" "disclaimer guarantees section"

require_pattern_in "$license_content" "MIT License" "LICENSE MIT header"
require_pattern_in "$license_content" "Permission is hereby granted" "LICENSE permission grant"
require_pattern_in "$license_content" "THE SOFTWARE IS PROVIDED \"AS IS\"" "LICENSE as-is warranty disclaimer"

require_pattern_in "$readme_content" "LICENSE" "README license link"
require_pattern_in "$readme_content" "open-source-disclaimer" "README disclaimer link"
require_pattern_in "$readme_content" "experimental" "README experimental"
require_pattern_in "$readme_content" "private alpha" "README private alpha"
require_pattern_in "$readme_content" "does not guarantee" "README no guarantee"
require_pattern_in "$readme_content" "not production ready" "README not production ready"
require_pattern_in "$readme_content" "not intended for high-risk" "README high-risk boundary"
require_pattern_in "$readme_content" "not ready\|manual pre-release\|private testing" "README release not ready"
require_pattern_in "$readme_content" "open-source-license-and-disclaimer" "README readiness doc link"
require_pattern_in "$prototype_content" "open-source-license-and-disclaimer-check" "prototype command"
require_pattern_in "$readiness_content" "open-source-license-and-disclaimer-check" "readiness prototype command"
require_pattern_in "$readiness_content" "feature/tor-runtime-private-alpha-live-spawn-planning" "next branch reference"

for forbidden_ci in \
  "notarytool" \
  "codesign" \
  "gh release create" \
  "softprops/action-gh-release"
do
  if printf '%s' "$ci_content" | grep -qi "$forbidden_ci"; then
    echo "error: CI workflow contains prohibited release/signing pattern: $forbidden_ci" >&2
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
  echo "error: possible bundled Tor or CEF binary detected in git-tracked files" >&2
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
    military-grade \
    'formally verified'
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

echo "OK: open-source license and disclaimer readiness validated."
echo "  LICENSE (MIT): present"
echo "  disclaimer doc: present"
echo "  readiness doc: present"
echo "  README links: present"
echo "  conservative wording: present"
echo "  unsafe standalone claims: none detected"
echo "  tracked Tor/CEF binaries: none detected"
echo
echo "Note: this check is CI-safe — no Tor execution, spawn, connect, CEF apply, network, or signing."
