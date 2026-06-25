#!/bin/sh
# CI-safe validator for L.T.O.R brand icon assets.
# No CEF SDK, Tor, macOS, Xcode, network, signing, or notarization required.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
BRAND_README="$ROOT/assets/brand/README.md"
BRAND_DIR="$ROOT/assets/brand"
README="$ROOT/README.md"
DOC_MACOS="$ROOT/docs/local-macos-alpha-package.md"
DOC_ROADMAP="$ROOT/docs/prototype-roadmap.md"
BUILDER="$ROOT/scripts/build-local-macos-alpha-package.sh"
GENERATOR="$ROOT/scripts/generate-brand-icon-assets.sh"

usage() {
  cat <<EOF
Usage: $0 [--help]

Validates L.T.O.R brand icon assets:
  - source PNG and required size variants
  - brand README with safe wording
  - README/docs/builder references

CI-safe: no CEF, Tor, network, macOS, or signing required.
See assets/brand/README.md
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

require_pattern_in() {
  content="$1"
  pattern="$2"
  label="$3"
  if ! printf '%s' "$content" | grep -F -e "$pattern" -i >/dev/null; then
    echo "error: missing required content ($label): $pattern" >&2
    exit 1
  fi
}

require_file "$BRAND_README" "brand README"
require_file "$GENERATOR" "generate-brand-icon-assets.sh"
require_file "$BUILDER" "build-local-macos-alpha-package.sh"

brand_readme="$(cat "$BRAND_README")"
readme_content="$(cat "$README")"
doc_macos="$(cat "$DOC_MACOS")"
doc_roadmap="$(cat "$DOC_ROADMAP")"
builder_content="$(cat "$BUILDER")"
all_content="$brand_readme
$readme_content
$doc_macos
$doc_roadmap
$builder_content"

echo "==> L.T.O.R brand icon assets check"
echo "Repository: $ROOT"
echo

require_file "$BRAND_DIR/ltor-icon-source.png" "source icon"
for name in \
  ltor-icon-1024.png \
  ltor-icon-512.png \
  ltor-icon-256.png \
  ltor-icon-128.png \
  ltor-icon-64.png \
  ltor-icon-32.png \
  ltor-icon-16.png \
  favicon.png
do
  require_file "$BRAND_DIR/$name" "icon variant $name"
done

require_pattern_in "$brand_readme" "ltor-icon-source.png" "source path in brand README"
require_pattern_in "$brand_readme" "experimental prototype" "experimental prototype"
require_pattern_in "$brand_readme" "brand asset" "brand asset wording"
require_pattern_in "$brand_readme" "not production ready" "not production ready"
require_pattern_in "$brand_readme" "generate-brand-icon-assets.sh" "regeneration instructions"
require_pattern_in "$brand_readme" "does not guarantee anonymity" "anonymity boundary"
require_pattern_in "$brand_readme" "favicon.png" "favicon mention"

require_pattern_in "$readme_content" "assets/brand" "README brand reference"
require_pattern_in "$doc_macos" "brand" "macOS package brand doc"
require_pattern_in "$doc_roadmap" "brand-icon-assets" "roadmap branch"
require_pattern_in "$builder_content" "ltor-icon-1024.png" "builder icon copy"
require_pattern_in "$builder_content" "favicon.png" "builder favicon copy"

for phrase in \
  "does not guarantee anonymity" \
  "not production ready" \
  "brand asset"
do
  if ! printf '%s' "$all_content" | grep -F -e "$phrase" -i >/dev/null; then
    echo "error: missing safe phrase: $phrase" >&2
    exit 1
  fi
done

is_negated_context() {
  line="$1"
  normalized="$(printf '%s' "$line" | tr -d '*`[]')"
  printf '%s' "$normalized" | grep -Eqi \
    'does not guarantee|does not claim|does not provide|does not prove|not claim|not provide|not production|no production|not signed|not notarized|not App Store|not intended|must not|forbidden|prohibited|rejected|do not|out of scope|limitations|experimental|manual validation|local unsigned|private testing|brand asset|not a security|not secure deletion|no public signed|no public release|signed/notarized release in this'
}

is_prohibited_list_context() {
  line="$1"
  normalized="$(printf '%s' "$line" | tr -d '*`[]')"
  printf '%s' "$normalized" | grep -Eqi \
    'rejected|do not describe|^-[[:space:]]|must not|Is not|bug|Avoid:'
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

echo "OK: brand icon assets validated."
echo "  source and PNG variants: present"
echo "  brand README and doc references: present"
echo "  safe boundaries: present"
echo "  unsafe standalone claims: none detected"
if [ -f "$BRAND_DIR/ltor-icon.icns" ]; then
  echo "  optional ltor-icon.icns: present (local macOS asset)"
else
  echo "  optional ltor-icon.icns: not present (acceptable for CI)"
fi
