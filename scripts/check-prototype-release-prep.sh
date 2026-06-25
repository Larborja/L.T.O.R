#!/bin/sh
# CI-safe validator for docs/prototype-release-prep.md.
# No CEF SDK, Tor, network, backend, or database required.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
DOC="$ROOT/docs/prototype-release-prep.md"

usage() {
  cat <<EOF
Usage: $0 [--help]

Validates the prototype release prep document:
  - required file and section headings
  - required doc references and safe boundary phrases
  - safe release wording section
  - no unsafe standalone overclaiming

CI-safe: no CEF, Tor, network, backend, or database required.
See docs/prototype-release-prep.md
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

if [ ! -f "$DOC" ]; then
  echo "error: missing release prep document: $DOC" >&2
  exit 1
fi

content="$(cat "$DOC")"

require_heading() {
  heading="$1"
  if ! printf '%s' "$content" | grep -q "^$heading$"; then
    echo "error: release prep missing required heading: $heading" >&2
    exit 1
  fi
}

require_pattern() {
  pattern="$1"
  label="$2"
  if ! printf '%s' "$content" | grep -qi "$pattern"; then
    echo "error: release prep missing required content: $label" >&2
    exit 1
  fi
}

echo "==> L.T.O.R prototype release prep check"
echo "Document: $DOC"
echo

require_heading "# L.T.O.R Prototype Release Prep"
require_heading "## Alpha Release Readiness Criteria"
require_heading "## Release Artifact Boundaries"
require_heading "## Pre-Release Checklist"
require_heading "## Validation Expectations"
require_heading "## Known Limitations"
require_heading "## Safe Release Wording"
require_heading "## Sample Alpha Release Notes"
require_heading "## Future Release Hardening"

# Opening claim boundaries
require_pattern "Tor-first experimental privacy browser prototype" "opening prototype statement"
require_pattern "does not guarantee anonymity" "anonymity boundary"
require_pattern "does not claim leak-free behavior" "leak-free boundary"
require_pattern "does not claim fingerprint-proofing" "fingerprint boundary"
require_pattern "does not provide secure deletion" "secure deletion boundary"
require_pattern "not production ready" "production readiness boundary"
require_pattern "not intended for high-risk browsing" "high-risk boundary"

# Required doc references
for ref in \
  "security-threat-model-alpha.md" \
  "runtime-leak-validation.md" \
  "runtime-integration.md" \
  "tor-proxy-settings.md" \
  "fingerprint-runtime-preferences.md" \
  "storage-isolation.md"
do
  if ! printf '%s' "$content" | grep -q "$ref"; then
    echo "error: release prep missing required reference: $ref" >&2
    exit 1
  fi
done

# Readiness criteria and artifact boundaries
for term in \
  "CI-safe checks pass" \
  "threat model is reviewed" \
  "runtime leak validation plan is reviewed" \
  "No vendored CEF SDK" \
  "No vendored Tor binaries" \
  "No packaged binaries" \
  "manual runtime validation remains separate" \
  "ltor-prototype.sh check"
do
  if ! printf '%s' "$content" | grep -qi "$term"; then
    echo "error: release prep missing required term: $term" >&2
    exit 1
  fi
done

# Approved safe release wording
for phrase in \
  "experimental prototype" \
  "Tor-first routing scaffold" \
  "manual validation required" \
  "does not guarantee anonymity" \
  "does not claim leak-free behavior" \
  "does not claim fingerprint-proofing" \
  "does not provide secure deletion" \
  "best-effort cleanup" \
  "not production ready" \
  "not intended for high-risk browsing"
do
  if ! printf '%s' "$content" | grep -qi "$phrase"; then
    echo "error: release prep missing approved phrase: $phrase" >&2
    exit 1
  fi
done

# Prohibited claims section (must list rejected examples)
require_pattern "Prohibited standalone claims" "prohibited claims section"

is_negated_context() {
  line="$1"
  normalized="$(printf '%s' "$line" | tr -d '*`')"
  printf '%s' "$normalized" | grep -Eqi \
    'does not guarantee|does not claim|does not provide|does not prove|do not claim|do not use|not claim|not provide|not production|no production|no guaranteed|no leak-free|no fingerprint-proof|no secure deletion|no vendored|no packaged|no claim|not ready|not intended|must not|forbidden|prohibited|rejected examples|acceptable|unacceptable|example of|listing them here|residual risk|best-effort|experimental|manual validation|scaffold|planned|pending|incomplete|limitations'
}

is_prohibited_list_context() {
  line="$1"
  normalized="$(printf '%s' "$line" | tr -d '*`')"
  printf '%s' "$normalized" | grep -Eqi \
    'prohibited standalone|rejected examples|do not use these|listing them here|^-[[:space:]]'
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
    military-grade
  do
    if ! check_unsafe_line "$trimmed" "$phrase"; then
      unsafe_found=1
    fi
  done
done <<EOF
$content
EOF

if [ "$unsafe_found" -ne 0 ]; then
  exit 1
fi

echo "OK: prototype release prep validated."
echo "  sections: present"
echo "  doc references: present"
echo "  safe release wording: present"
echo "  unsafe standalone claims: none detected"
