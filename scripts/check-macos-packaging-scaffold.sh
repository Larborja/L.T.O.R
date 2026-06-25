#!/bin/sh
# CI-safe validator for docs/macos-packaging-scaffold.md.
# No macOS, Xcode, CEF SDK, Tor, network, signing, or notarization required.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
DOC="$ROOT/docs/macos-packaging-scaffold.md"

usage() {
  cat <<EOF
Usage: $0 [--help]

Validates the macOS packaging scaffold document:
  - required file and section headings
  - required doc references and safe boundary phrases
  - no unsafe standalone overclaiming

CI-safe: no macOS, Xcode, CEF, Tor, network, or signing required.
See docs/macos-packaging-scaffold.md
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
  echo "error: missing macOS packaging scaffold document: $DOC" >&2
  exit 1
fi

content="$(cat "$DOC")"

require_heading() {
  heading="$1"
  if ! printf '%s' "$content" | grep -q "^$heading$"; then
    echo "error: macOS packaging doc missing required heading: $heading" >&2
    exit 1
  fi
}

require_pattern() {
  pattern="$1"
  label="$2"
  if ! printf '%s' "$content" | grep -qi "$pattern"; then
    echo "error: macOS packaging doc missing required content: $label" >&2
    exit 1
  fi
}

echo "==> L.T.O.R macOS packaging scaffold check"
echo "Document: $DOC"
echo

require_heading "# L.T.O.R macOS Packaging Scaffold"
require_heading "## Purpose"
require_heading "## Non-Goals"
require_heading "## Packaging Boundaries"
require_heading "## Proposed App Bundle Layout"
require_heading "## Local Prerequisites"
require_heading "## Scaffold Commands"
require_heading "## Validation Expectations"
require_heading "## Security and Privacy Wording"
require_heading "## Known Limitations"
require_heading "## Future Packaging Work"

# Scaffold boundaries
require_pattern "packaging scaffold only" "scaffold boundary"
require_pattern "no signed app" "no signed app boundary"
require_pattern "no notarized app" "no notarized app boundary"
require_pattern "no DMG release" "no DMG boundary"
require_pattern "no App Store-ready artifact" "no App Store boundary"
require_pattern "no bundled CEF SDK" "no bundled CEF boundary"
require_pattern "no bundled Tor binary" "no bundled Tor boundary"
require_pattern "no production readiness claim" "no production readiness boundary"
require_pattern "no anonymity guarantee" "no anonymity guarantee boundary"

# Bundle layout
require_pattern "L.T.O.R.app/" "app bundle root"
require_pattern "Info.plist" "Info.plist layout"
require_pattern "MacOS/" "MacOS directory layout"
require_pattern "ltor" "launcher name layout"
require_pattern "Contents/Resources/" "Resources layout"
require_pattern "start.html" "start page placeholder"
require_pattern "target layout" "target layout disclaimer"

# Required references
for ref in \
  "prototype-release-prep.md" \
  "security-threat-model-alpha.md" \
  "runtime-leak-validation.md" \
  "local-demo.md" \
  "apps/desktop/cef/README.md"
do
  if ! printf '%s' "$content" | grep -q "$ref"; then
    echo "error: macOS packaging doc missing required reference: $ref" >&2
    exit 1
  fi
done

# Safe boundary phrases
for phrase in \
  "does not guarantee anonymity" \
  "does not claim leak-free behavior" \
  "does not claim fingerprint-proofing" \
  "does not provide secure deletion" \
  "not production ready" \
  "not signed" \
  "not notarized" \
  "not App Store ready" \
  "packaging scaffold only" \
  "placeholder" \
  "manual validation required" \
  "unsigned local scaffold"
do
  if ! printf '%s' "$content" | grep -qi "$phrase"; then
    echo "error: macOS packaging doc missing safe boundary phrase: $phrase" >&2
    exit 1
  fi
done

require_pattern "Rejected standalone claims" "rejected claims section"

is_negated_context() {
  line="$1"
  normalized="$(printf '%s' "$line" | tr -d '*`')"
  printf '%s' "$normalized" | grep -Eqi \
    'does not guarantee|does not claim|does not provide|does not prove|do not use|not claim|not provide|not production|no production|no signed|no notarized|no bundled|no DMG|no App Store|no anonymity|not signed|not notarized|not App Store|not intended|must not|forbidden|prohibited|rejected standalone|rejected claims|example boundary|listing|boundary|scaffold only|placeholder|experimental|manual validation|local-only|out of scope|limitations|future packaging'
}

is_prohibited_list_context() {
  line="$1"
  normalized="$(printf '%s' "$line" | tr -d '*`')"
  printf '%s' "$normalized" | grep -Eqi \
    'rejected standalone|do not use as positive|^-[[:space:]]|explicitly does not'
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
    'signed release' \
    notarized \
    'App Store ready'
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

# Verify scaffold scripts exist
for script in check-macos-packaging-scaffold.sh package-macos-scaffold.sh; do
  if [ ! -f "$ROOT/scripts/$script" ]; then
    echo "error: missing script: scripts/$script" >&2
    exit 1
  fi
done

echo "OK: macOS packaging scaffold validated."
echo "  sections: present"
echo "  doc references: present"
echo "  safe boundary wording: present"
echo "  unsafe standalone claims: none detected"
echo "  scaffold scripts: present"
