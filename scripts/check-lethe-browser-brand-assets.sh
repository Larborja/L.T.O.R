#!/bin/sh
# CI-safe validator for Lethe Browser brand assets from Figma.
# No Tor, SOCKS, CEF, network, signing, or release packaging required.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
BRAND_DIR="$ROOT/assets/brand"
BRAND_DOC="$ROOT/docs/lethe-browser-brand-assets.md"
README="$ROOT/README.md"
UI_APP="$ROOT/apps/desktop/ui/src/App.tsx"
UI_INDEX="$ROOT/apps/desktop/ui/index.html"
ALPHA="$ROOT/docs/alpha-hardening-checklist.md"

usage() {
  cat <<EOF
Usage: $0 [--help]

Validates Lethe Browser brand assets:
  - Figma-derived SVG/PNG assets under assets/brand/
  - README/docs/UI references to Lethe Browser (not LetheSec)
  - tagline exactness and conservative release boundaries
  - no LetheSec/CyberHealthScore integration in browser UI

CI-safe: no Tor, SOCKS, CEF, network, or signing required.
See docs/lethe-browser-brand-assets.md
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
  if ! printf '%s' "$content" | grep -F -e "$pattern" >/dev/null; then
    echo "error: missing required content ($label): $pattern" >&2
    exit 1
  fi
}

require_pattern_absent_in() {
  content="$1"
  pattern="$2"
  label="$3"
  if printf '%s' "$content" | grep -qiF -e "$pattern"; then
    echo "error: forbidden $label: $pattern" >&2
    exit 1
  fi
}

require_file "$BRAND_DOC" "brand assets doc"
require_file "$README" "README"
require_file "$UI_APP" "App.tsx"
require_file "$UI_INDEX" "index.html"

readme_content="$(cat "$README")"
brand_doc_content="$(cat "$BRAND_DOC")"
ui_app_content="$(cat "$UI_APP")"
ui_index_content="$(cat "$UI_INDEX")"
alpha_content="$(cat "$ALPHA")"

ui_brand_content="$ui_app_content
$ui_index_content"

echo "==> Lethe Browser brand assets check"
echo "Repository: $ROOT"
echo

for asset in \
  lethe-browser-symbol.svg \
  lethe-browser-wordmark.svg \
  lethe-browser-logo.svg \
  lethe-browser-favicon.svg \
  lethe-browser-icon-512.png \
  lethe-browser-icon-128.png
do
  require_file "$BRAND_DIR/$asset" "Lethe Browser asset $asset"
done

require_pattern_in "$readme_content" "Lethe Browser" "README Lethe Browser"
require_pattern_in "$readme_content" \
  "Lethe Browser: Cross the river of forgetfulness. Leave no digital tracks behind." \
  "README tagline exact"
require_pattern_in "$readme_content" "assets/brand/lethe-browser-logo.svg" "README logo path"
require_pattern_in "$readme_content" "experimental" "README experimental"
require_pattern_in "$readme_content" "private alpha" "README private alpha"
require_pattern_in "$readme_content" "not production ready" "README not production ready"
require_pattern_in "$readme_content" "does not guarantee anonymity" "README anonymity boundary"
require_pattern_in "$readme_content" "Public downloadable release is not ready" "README public release blocked"
require_pattern_in "$readme_content" "BLOCKED" "README BLOCKED"

require_pattern_in "$brand_doc_content" "Lethe Browser" "brand doc product name"
require_pattern_in "$brand_doc_content" \
  "Lethe Browser: Cross the river of forgetfulness. Leave no digital tracks behind." \
  "brand doc tagline exact"
require_pattern_in "$brand_doc_content" "figma.com/make/rG79kbZDn1ssQRptrmjcuL" "brand doc Figma source"
require_pattern_in "$brand_doc_content" "Fading Strata" "brand doc selected mark"
require_pattern_in "$brand_doc_content" "LetheSec" "brand doc LetheSec exclusion note"
require_pattern_in "$brand_doc_content" "CyberHealthScore" "brand doc CyberHealthScore exclusion"
require_pattern_in "$brand_doc_content" "public release" "brand doc release boundary"
require_pattern_in "$brand_doc_content" "BLOCKED" "brand doc BLOCKED"
require_pattern_in "$brand_doc_content" "PRIVATE" "brand doc PRIVATE"

require_pattern_in "$ui_app_content" "Lethe Browser" "UI App.tsx product name"
require_pattern_in "$ui_index_content" "Lethe Browser" "UI index title"
require_pattern_in "$ui_index_content" "favicon.svg" "UI favicon link"

for forbidden in \
  LetheSec \
  CyberHealthScore \
  cyberhealthscore.app \
  lethesec
do
  require_pattern_absent_in "$ui_brand_content" "$forbidden" "browser UI integration: $forbidden"
done

for forbidden in \
  "guaranteed anonymous" \
  "guarantees anonymity" \
  "production ready release" \
  "public release ready" \
  "leak-free browser" \
  "anonymity guaranteed"
do
  require_pattern_absent_in "$readme_content" "$forbidden" "README overclaim: $forbidden"
  require_pattern_absent_in "$brand_doc_content" "$forbidden" "brand doc overclaim: $forbidden"
done

for phrase in \
  "Tor bootstrap" \
  "LIMITED OBSERVED" \
  "pass_socks_ready" \
  "NOT PERFORMED" \
  "NOT LAUNCHED" \
  "NOT RUN" \
  "GATED"
do
  require_pattern_in "$alpha_content" "$phrase" "alpha checklist status: $phrase"
done

if ! printf '%s' "$ui_app_content" | grep -q "ltor"; then
  :
fi

if ! printf '%s' "$readme_content" | grep -q "ltor"; then
  echo "note: README may omit internal ltor identifiers (allowed)"
fi

echo
echo "OK: Lethe Browser brand assets validated (CI-safe)."
echo "  SVG/PNG assets: present under assets/brand/"
echo "  Lethe Browser identity + tagline: present"
echo "  LetheSec/CyberHealthScore UI integration: excluded"
echo "  public release: BLOCKED; repo: PRIVATE (docs preserved)"
echo "  Tor/SOCKS/CEF/proxy behavior: unchanged by this check"
