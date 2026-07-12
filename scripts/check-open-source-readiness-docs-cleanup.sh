#!/bin/sh
# CI-safe validator for open-source readiness docs cleanup.
# No CEF SDK, Tor, macOS, Xcode, network, signing, or notarization required.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
CLEANUP_DOC="$ROOT/docs/open-source-readiness-docs-cleanup.md"
README="$ROOT/README.md"
SECURITY="$ROOT/SECURITY.md"
CONTRIBUTING="$ROOT/CONTRIBUTING.md"
CONDUCT="$ROOT/CODE_OF_CONDUCT.md"
GOV_DOC="$ROOT/docs/open-source-governance.md"
SECURITY_REVIEW="$ROOT/docs/open-source-readiness-security-review.md"
THREAT_MODEL="$ROOT/docs/security-threat-model-alpha.md"
ALPHA_HARDENING="$ROOT/docs/alpha-hardening-checklist.md"
LOCAL_ALPHA="$ROOT/docs/local-alpha-runtime-validation.md"
TOR_RUNTIME_DOC="$ROOT/docs/tor-runtime.md"
CEF_ENFORCEMENT="$ROOT/docs/cef-enforcement-plan.md"
PROTOTYPE="$ROOT/scripts/ltor-prototype.sh"

usage() {
  cat <<EOF
Usage: $0 [--help]

Validates open-source readiness docs cleanup documentation and conservative
public-facing wording. CI-safe: no CEF, Tor, network, or signing required.

See $CLEANUP_DOC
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
    'does not guarantee|does not claim|does not provide|does not prove|do not use|do not claim|do not perform|not claim|not provide|not production|no production|no bug bounty|no SLA|no guaranteed|no leak-free|no fingerprint-proof|no secure deletion|no untraceable|no military-grade|no anonymity|not signed|not notarized|not App Store|not intended|must not|forbidden|prohibited|rejected standalone|rejected examples|do not use these|example boundary|listing as rejected|out of scope|limitations|experimental|manual validation|responsible disclosure|best-effort|scaffold|placeholder|governance|not launched|not active|blocked|deferred|does not spawn|no spawn|no live|not ready|private alpha|private testing|manual pre-release|not a replacement|\| No '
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

require_file "$CLEANUP_DOC" "docs cleanup doc"
require_file "$README" "README.md"
require_file "$SECURITY" "SECURITY.md"
require_file "$CONTRIBUTING" "CONTRIBUTING.md"
require_file "$CONDUCT" "CODE_OF_CONDUCT.md"
require_file "$GOV_DOC" "open-source governance doc"
require_file "$SECURITY_REVIEW" "open-source readiness security review"
require_file "$THREAT_MODEL" "security threat model"
require_file "$ALPHA_HARDENING" "alpha hardening checklist"
require_file "$LOCAL_ALPHA" "local alpha runtime validation"
require_file "$TOR_RUNTIME_DOC" "tor runtime doc"
require_file "$CEF_ENFORCEMENT" "cef enforcement plan"
require_file "$PROTOTYPE" "ltor-prototype script"

cleanup_content="$(cat "$CLEANUP_DOC")"
readme_content="$(cat "$README")"
security_content="$(cat "$SECURITY")"
contributing_content="$(cat "$CONTRIBUTING")"
conduct_content="$(cat "$CONDUCT")"
gov_content="$(cat "$GOV_DOC")"
threat_content="$(cat "$THREAT_MODEL")"
alpha_content="$(cat "$ALPHA_HARDENING")"
local_alpha_content="$(cat "$LOCAL_ALPHA")"
tor_content="$(cat "$TOR_RUNTIME_DOC")"
cef_content="$(cat "$CEF_ENFORCEMENT")"
prototype_content="$(cat "$PROTOTYPE")"

security_review_content="$(cat "$SECURITY_REVIEW")"

public_content="$readme_content
$security_content
$contributing_content
$conduct_content
$cleanup_content
$gov_content
$security_review_content
$threat_content
$alpha_content
$local_alpha_content
$tor_content
$cef_content"

echo "==> L.T.O.R open-source readiness docs cleanup check"
echo "Repository: $ROOT"
echo

require_heading "$cleanup_content" "# Open-Source Readiness Docs Cleanup" "cleanup doc title"
require_heading "$cleanup_content" "## Purpose" "cleanup purpose"
require_heading "$cleanup_content" "## This Checkpoint Does Not" "cleanup boundaries"
require_heading "$cleanup_content" "## Docs Cleanup Checklist" "cleanup checklist"
require_heading "$cleanup_content" "## Wording Policy" "wording policy"
require_heading "$cleanup_content" "## Runtime Boundaries (Unchanged)" "runtime boundaries"
require_heading "$cleanup_content" "## Public Release Status" "public release status"
require_heading "$cleanup_content" "## Manual Notes Before Making the Repository Public" "manual notes"

for phrase in \
  "experimental" \
  "private alpha" \
  "Manual validation required" \
  "does not guarantee anonymity" \
  "not production ready" \
  "not intended for high-risk browsing" \
  "make the repository public" \
  "change GitHub visibility" \
  "not ready" \
  "Tor not launched" \
  "external browsing" \
  "live CEF proxy" \
  "open-source-readiness-docs-cleanup-check" \
  "feature/tor-runtime-private-alpha-live-spawn-planning"
do
  require_pattern_in "$cleanup_content" "$phrase" "cleanup doc: $phrase"
done

require_pattern_in "$readme_content" "experimental" "README experimental status"
require_pattern_in "$readme_content" "private alpha" "README private alpha"
require_pattern_in "$readme_content" "does not guarantee" "README anonymity boundary"
require_pattern_in "$readme_content" "not production ready" "README not production ready"
require_pattern_in "$readme_content" "Tor not launched\|no Tor spawn\|does not spawn Tor" "README Tor not launched"
require_pattern_in "$readme_content" "external browsing" "README external browsing boundary"
require_pattern_in "$readme_content" "not applied\|not live-applied\|planned only" "README CEF proxy not live"
require_pattern_in "$readme_content" "open-source-readiness-docs-cleanup" "README docs cleanup reference"
require_pattern_in "$readme_content" "manual pre-release\|private testing\|unsigned" "README release not public-ready"
require_pattern_in "$prototype_content" "open-source-readiness-docs-cleanup-check" "prototype command"

require_pattern_in "$tor_content" "does not spawn\|does not:" "tor runtime no spawn"
require_pattern_in "$cef_content" "not active\|No CEF" "cef enforcement not active"
require_pattern_in "$local_alpha_content" "manual validation\|Manual validation" "local alpha manual validation"

unsafe_found=0
while IFS= read -r line || [ -n "$line" ]; do
  trimmed="$(printf '%s' "$line" | sed 's/^[[:space:]]*//;s/[[:space:]]*$//')"
  if [ -z "$trimmed" ]; then
    continue
  fi

  for phrase in \
    untraceable \
    'guaranteed anonymous' \
    leak-free \
    fingerprint-proof \
    'secure deletion' \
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

echo "OK: open-source readiness docs cleanup validated."
echo "  cleanup document: present"
echo "  public-facing docs: present"
echo "  conservative wording: present"
echo "  unsafe standalone claims: none detected"
echo
echo "Note: this check is CI-safe — no Tor execution, spawn, connect, CEF apply, network, or signing."
