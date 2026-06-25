#!/bin/sh
# Generate L.T.O.R brand icon PNG variants from the repo-local source image.
# Uses macOS sips when available. Optional .icns via iconutil (local macOS only).
# Does not use the network, install dependencies, or require CEF/Tor.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
BRAND_DIR="$ROOT/assets/brand"
DEFAULT_SOURCE="$BRAND_DIR/ltor-icon-source.png"

usage() {
  cat <<EOF
Usage: $0 [source-image-path]

Generates brand icon PNG variants under assets/brand/ from the source image.
Default source: assets/brand/ltor-icon-source.png

Outputs:
  ltor-icon-1024.png .. ltor-icon-16.png, favicon.png
  optional ltor-icon.icns (macOS iconutil only; not required for CI)

Experimental prototype brand assets only — does not guarantee anonymity.
Not production ready. Not a security guarantee.

See assets/brand/README.md
EOF
}

SOURCE="$DEFAULT_SOURCE"
if [ "$#" -gt 0 ]; then
  case "$1" in
    --help | -h)
      usage
      exit 0
      ;;
    *)
      SOURCE="$1"
      ;;
  esac
fi

if ! command -v sips >/dev/null 2>&1; then
  echo "error: sips not found (macOS built-in image tool required for local generation)" >&2
  echo "Install or run on macOS, or copy pre-generated PNGs into assets/brand/." >&2
  exit 1
fi

if [ ! -f "$SOURCE" ]; then
  echo "error: source image not found: $SOURCE" >&2
  echo "Copy the logo to assets/brand/ltor-icon-source.png first." >&2
  exit 1
fi

mkdir -p "$BRAND_DIR"

ltor_resize() {
  size="$1"
  dest="$2"
  sips -z "$size" "$size" "$SOURCE" --out "$dest" >/dev/null
  echo "  wrote $(basename "$dest") (${size}x${size})"
}

echo "L.T.O.R brand icon generation"
echo "Source: $SOURCE"
echo "Output: $BRAND_DIR"
echo "Experimental prototype — brand asset only. Does not guarantee anonymity."
echo

if [ "$SOURCE" != "$DEFAULT_SOURCE" ]; then
  cp "$SOURCE" "$DEFAULT_SOURCE"
  echo "Updated repo source: assets/brand/ltor-icon-source.png"
fi

echo "Generating PNG variants..."
for size in 1024 512 256 128 64 32 16; do
  ltor_resize "$size" "$BRAND_DIR/ltor-icon-${size}.png"
done

cp "$BRAND_DIR/ltor-icon-32.png" "$BRAND_DIR/favicon.png"
echo "  wrote favicon.png (32x32 copy)"

ICNS_PATH="$BRAND_DIR/ltor-icon.icns"
if command -v iconutil >/dev/null 2>&1; then
  ICONSET="$BRAND_DIR/ltor-icon.iconset"
  rm -rf "$ICONSET"
  mkdir -p "$ICONSET"
  cp "$BRAND_DIR/ltor-icon-16.png" "$ICONSET/icon_16x16.png"
  cp "$BRAND_DIR/ltor-icon-32.png" "$ICONSET/icon_16x16@2x.png"
  cp "$BRAND_DIR/ltor-icon-32.png" "$ICONSET/icon_32x32.png"
  cp "$BRAND_DIR/ltor-icon-64.png" "$ICONSET/icon_32x32@2x.png"
  cp "$BRAND_DIR/ltor-icon-128.png" "$ICONSET/icon_128x128.png"
  cp "$BRAND_DIR/ltor-icon-256.png" "$ICONSET/icon_256x256.png"
  cp "$BRAND_DIR/ltor-icon-256.png" "$ICONSET/icon_128x128@2x.png"
  cp "$BRAND_DIR/ltor-icon-512.png" "$ICONSET/icon_512x512.png"
  cp "$BRAND_DIR/ltor-icon-1024.png" "$ICONSET/icon_512x512@2x.png"
  cp "$BRAND_DIR/ltor-icon-1024.png" "$ICONSET/icon_1024x1024.png"
  if iconutil -c icns "$ICONSET" -o "$ICNS_PATH" 2>/dev/null; then
    echo "  wrote ltor-icon.icns (optional local macOS app icon)"
  else
    echo "note: iconutil failed — ltor-icon.icns not generated (PNG assets still valid)"
    rm -f "$ICNS_PATH"
  fi
  rm -rf "$ICONSET"
else
  echo "note: iconutil not available — skipping optional ltor-icon.icns"
fi

echo
echo "Done. Validate: ./scripts/check-brand-icon-assets.sh"
