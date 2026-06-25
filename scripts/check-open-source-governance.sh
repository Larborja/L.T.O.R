#!/bin/sh
# CI-safe validator for L.T.O.R open-source governance docs.
# No CEF SDK, Tor, macOS, Xcode, network, signing, or notarization required.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
GOV_DOC="$ROOT/docs/open-source-governance.md"
CONTRIBUTING="$ROOT/CONTRIBUTING.md"
CONDUCT="$ROOT/CODE_OF_CONDUCT.md"
SECURITY="$ROOT/SECURITY.md"

usage() {
  cat <<EOF
Usage: $0 [--help]

Validates open-source governance documents:
  - CONTRIBUTING.md, CODE_OF_CONDUCT.md, SECURITY.md
  - docs/open-source-governance.md
  - required references, boundaries, and safe wording
  - no unsafe standalone overclaiming

CI-safe: no CEF, Tor, network, or signing required.
See docs/open-source-governance.md
EOF
}

if [ "$#" -gt 0 ]; then
  case "$1" in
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
  doc_label="$3"
  if ! printf '%s' "$content" | grep -q "^$heading$"; then
    echo "error: $doc_label missing required heading: $heading" >&2
    exit 1
  fi
}

require_pattern_in() {
  content="$1"
  pattern="$2"
  label="$3"
  doc_label="$4"
  if ! printf '%s' "$content" | grep -qi "$pattern"; then
    echo "error: $doc_label missing required content: $label" >&2
    exit 1
  fi
}

require_file "$GOV_DOC" "governance overview"
require_file "$CONTRIBUTING" "CONTRIBUTING.md"
require_file "$CONDUCT" "CODE_OF_CONDUCT.md"
require_file "$SECURITY" "SECURITY.md"

gov_content="$(cat "$GOV_DOC")"
contributing_content="$(cat "$CONTRIBUTING")"
conduct_content="$(cat "$CONDUCT")"
security_content="$(cat "$SECURITY")"
all_content="$gov_content
$contributing_content
$conduct_content
$security_content"

echo "==> L.T.O.R open-source governance check"
echo "Repository: $ROOT"
echo

require_heading "$gov_content" "# L.T.O.R Open-Source Governance" "open-source-governance.md"
require_heading "$gov_content" "## Purpose" "open-source-governance.md"
require_heading "$gov_content" "## Project Status" "open-source-governance.md"
require_heading "$gov_content" "## Contribution Boundaries" "open-source-governance.md"
require_heading "$gov_content" "## Security Disclosure" "open-source-governance.md"
require_heading "$gov_content" "## Dependency and Vendoring Policy" "open-source-governance.md"
require_heading "$gov_content" "## CI and Validation Policy" "open-source-governance.md"
require_heading "$gov_content" "## Safe Wording Policy" "open-source-governance.md"
require_heading "$gov_content" "## Maintainer Review Checklist" "open-source-governance.md"
require_heading "$gov_content" "## Known Governance Limitations" "open-source-governance.md"
require_heading "$gov_content" "## Future Governance Work" "open-source-governance.md"

# Top-level file requirements
require_pattern_in "$contributing_content" "experimental Tor-first privacy browser prototype" "project status" "CONTRIBUTING.md"
require_pattern_in "$contributing_content" "How to contribute" "contribution workflow" "CONTRIBUTING.md"
require_pattern_in "$contributing_content" "pull request" "PR expectations" "CONTRIBUTING.md"
require_pattern_in "$contributing_content" "CI-safe" "CI-safe validation" "CONTRIBUTING.md"
require_pattern_in "$contributing_content" "secrets, tokens\|no secrets" "no secrets rule" "CONTRIBUTING.md"
require_pattern_in "$contributing_content" "Vendor CEF SDK\|vendored CEF" "no vendored CEF" "CONTRIBUTING.md"
require_pattern_in "$contributing_content" "Vendor Tor\|vendored Tor" "no vendored Tor" "CONTRIBUTING.md"
require_pattern_in "$contributing_content" "live external network" "no live network in CI" "CONTRIBUTING.md"
require_pattern_in "$contributing_content" "custom cryptography" "no custom crypto" "CONTRIBUTING.md"
require_pattern_in "$contributing_content" "custom Tor protocol" "no custom Tor protocol" "CONTRIBUTING.md"
require_pattern_in "$contributing_content" "safe wording\|no-overclaim" "safe wording policy" "CONTRIBUTING.md"
require_pattern_in "$contributing_content" "manual validation" "manual validation separate from CI" "CONTRIBUTING.md"

require_pattern_in "$conduct_content" "respectful" "respectful collaboration" "CODE_OF_CONDUCT.md"
require_pattern_in "$conduct_content" "Unacceptable behavior" "unacceptable behavior" "CODE_OF_CONDUCT.md"
require_pattern_in "$conduct_content" "Reporting" "reporting process" "CODE_OF_CONDUCT.md"
require_pattern_in "$conduct_content" "maintainer" "maintainer expectations" "CODE_OF_CONDUCT.md"
require_pattern_in "$conduct_content" "harassment" "no harassment" "CODE_OF_CONDUCT.md"
require_pattern_in "$conduct_content" "Doxxing\|doxxing" "no doxxing" "CODE_OF_CONDUCT.md"
require_pattern_in "$conduct_content" "high-risk" "no high-risk encouragement" "CODE_OF_CONDUCT.md"

require_pattern_in "$security_content" "responsible disclosure" "responsible disclosure" "SECURITY.md"
require_pattern_in "$security_content" "scope" "report scope" "SECURITY.md"
require_pattern_in "$security_content" "publicly disclose" "no public disclosure before review" "SECURITY.md"
require_pattern_in "$security_content" "secrets" "no secrets in reports" "SECURITY.md"
require_pattern_in "$security_content" "destructive" "no destructive testing" "SECURITY.md"
require_pattern_in "$security_content" "third-party" "no third-party live attacks" "SECURITY.md"
require_pattern_in "$security_content" "not production ready" "experimental prototype status" "SECURITY.md"
require_pattern_in "$security_content" "no bug bounty\|No bug bounty" "no bug bounty" "SECURITY.md"
require_pattern_in "$security_content" "does not prove anonymity\|do not prove anonymity" "no anonymity proof claim" "SECURITY.md"

# Governance doc references
for ref in \
  "CONTRIBUTING.md" \
  "CODE_OF_CONDUCT.md" \
  "SECURITY.md" \
  "security-threat-model-alpha.md" \
  "runtime-leak-validation.md" \
  "prototype-release-prep.md" \
  "macos-packaging-scaffold.md"
do
  if ! printf '%s' "$gov_content" | grep -q "$ref"; then
    echo "error: governance doc missing required reference: $ref" >&2
    exit 1
  fi
done

# Boundary phrases (across governance docs)
for phrase in \
  "no CEF SDK vendoring" \
  "No Tor binary vendoring" \
  "No secrets" \
  "signing" \
  "notarization" \
  "live external network" \
  "custom cryptography" \
  "custom Tor protocol" \
  "production ready" \
  "high-risk" \
  "manual validation required"
do
  if ! printf '%s' "$all_content" | grep -qi "$phrase"; then
    echo "error: governance docs missing boundary phrase: $phrase" >&2
    exit 1
  fi
done

# Claim boundaries
for phrase in \
  "does not guarantee anonymity" \
  "does not claim leak-free behavior" \
  "does not claim fingerprint-proofing" \
  "does not provide secure deletion" \
  "does not claim to be untraceable" \
  "not production ready" \
  "not intended for high-risk browsing"
do
  if ! printf '%s' "$all_content" | grep -qi "$phrase"; then
    echo "error: governance docs missing claim boundary: $phrase" >&2
    exit 1
  fi
done

# Approved safe wording
for phrase in \
  "experimental prototype" \
  "Tor-first privacy browser prototype" \
  "reduces traceability" \
  "reduces accidental clearnet exposure" \
  "reduces fingerprinting surface" \
  "best-effort cleanup" \
  "manual validation required" \
  "CI-safe" \
  "responsible disclosure"
do
  if ! printf '%s' "$all_content" | grep -qi "$phrase"; then
    echo "error: governance docs missing approved phrase: $phrase" >&2
    exit 1
  fi
done

require_pattern_in "$gov_content" "Rejected standalone claims" "rejected claims section" "open-source-governance.md"

is_negated_context() {
  line="$1"
  normalized="$(printf '%s' "$line" | tr -d '*`[]')"
  printf '%s' "$normalized" | grep -Eqi \
    'does not guarantee|does not claim|does not provide|does not prove|do not use|do not claim|do not perform|not claim|not provide|not production|no production|no bug bounty|no SLA|no guaranteed|no leak-free|no fingerprint-proof|no secure deletion|not signed|not notarized|not App Store|not intended|must not|forbidden|prohibited|rejected standalone|rejected examples|do not use these|example boundary|listing as rejected|out of scope|limitations|experimental|manual validation|responsible disclosure|best-effort|scaffold|placeholder|governance'
}

is_prohibited_list_context() {
  line="$1"
  normalized="$(printf '%s' "$line" | tr -d '*`[]')"
  printf '%s' "$normalized" | grep -Eqi \
    'rejected standalone|do not use these|^-[[:space:]]|prohibited standalone|must not|Contributors must not'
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
    'production ready' \
    battle-tested \
    military-grade \
    audited \
    'formally verified' \
    'signed release' \
    'notarized release' \
    'App Store ready'
  do
    if ! check_unsafe_line "$trimmed" "$phrase"; then
      unsafe_found=1
    fi
  done
done <<EOF
$all_content
EOF

if [ "$unsafe_found" -ne 0 ]; then
  exit 1
fi

echo "OK: open-source governance validated."
echo "  governance files: present"
echo "  headings and references: present"
echo "  boundary and safe wording: present"
echo "  unsafe standalone claims: none detected"
