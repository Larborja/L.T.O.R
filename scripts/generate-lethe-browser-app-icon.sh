#!/bin/sh
# Generate Lethe Browser macOS app icon assets from Figma Direction A (Fading Strata).
# White MarkA symbol on near-black (#0D0D0D) — matches Figma App-Builder icon tiles.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
BRAND_DIR="$ROOT/assets/brand"
SOURCE_PNG="$BRAND_DIR/lethe-browser-app-icon-source.png"
ICON_512="$BRAND_DIR/lethe-browser-icon-512.png"
ICON_128="$BRAND_DIR/lethe-browser-icon-128.png"
ICNS_PATH="$BRAND_DIR/lethe-browser.icns"

FORCE=0
if [ "${1:-}" = "--force" ]; then
  FORCE=1
fi

if [ "$FORCE" != 1 ] && [ -f "$ICON_512" ] && [ -f "$ICNS_PATH" ]; then
  echo "Lethe Browser app icon assets already present (use --force to regenerate)."
  exit 0
fi

if ! command -v python3 >/dev/null 2>&1; then
  echo "error: python3 required to render Lethe Browser app icon" >&2
  exit 1
fi

mkdir -p "$BRAND_DIR"

python3 - "$SOURCE_PNG" <<'PY'
from PIL import Image, ImageDraw
import sys

out = sys.argv[1]
base = (13, 13, 13)
white = (245, 244, 241)
size = 1024
img = Image.new("RGB", (size, size), base)
draw = ImageDraw.Draw(img)
scale = (size * 0.52) / 28.0
ox = (size - 28.0 * scale) / 2.0
oy = (size - 22.0 * scale) / 2.0


def bar(x, y, w, h, alpha):
    color = tuple(int(white[i] * alpha + base[i] * (1 - alpha)) for i in range(3))
    x0 = ox + x * scale
    y0 = oy + y * scale
    x1 = x0 + w * scale
    y1 = y0 + h * scale
    draw.rectangle([x0, y0, x1, y1], fill=color)


bar(0, 0, 28, 3.5, 1.0)
bar(0, 9, 18, 3.5, 0.62)
bar(0, 18, 10, 3.5, 0.28)
img.save(out, format="PNG")
print(f"wrote {out}")
PY

if command -v sips >/dev/null 2>&1; then
  sips -z 512 512 "$SOURCE_PNG" --out "$ICON_512" >/dev/null
  sips -z 128 128 "$SOURCE_PNG" --out "$ICON_128" >/dev/null
else
  cp "$SOURCE_PNG" "$ICON_512"
  cp "$SOURCE_PNG" "$ICON_128"
fi

if command -v iconutil >/dev/null 2>&1 && command -v sips >/dev/null 2>&1; then
  iconset="$BRAND_DIR/lethe-browser.iconset"
  rm -rf "$iconset"
  mkdir -p "$iconset"
  for sz in 16 32 128 256 512; do
    sips -z "$sz" "$sz" "$SOURCE_PNG" --out "$iconset/icon_${sz}x${sz}.png" >/dev/null
  done
  cp "$iconset/icon_32x32.png" "$iconset/icon_16x16@2x.png"
  sips -z 64 64 "$SOURCE_PNG" --out "$iconset/icon_32x32@2x.png" >/dev/null
  cp "$iconset/icon_256x256.png" "$iconset/icon_128x128@2x.png"
  cp "$iconset/icon_512x512.png" "$iconset/icon_256x256@2x.png"
  sips -z 1024 1024 "$SOURCE_PNG" --out "$iconset/icon_512x512@2x.png" >/dev/null
  xattr -cr "$iconset" 2>/dev/null || true
  iconutil -c icns "$iconset" -o "$ICNS_PATH"
  rm -rf "$iconset"
  echo "wrote $(basename "$ICNS_PATH")"
fi

echo "OK: Lethe Browser app icon assets generated (Figma Direction A / Fading Strata)."
