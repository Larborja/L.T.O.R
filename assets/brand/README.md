# Lethe Browser brand icon assets

Experimental prototype brand assets for **Lethe Browser** (formerly L.T.O.R), a Tor-first privacy browser research project. These icons identify the project in README, documentation, favicon placeholders, UI chrome, and the local unsigned macOS alpha package. **Brand asset only** — not a security guarantee, not production ready, and **does not guarantee anonymity**.

## What the logo represents

The Lethe Browser icon uses the shared **Fading Strata** Lethe symbol from the Figma brand identity system: three horizontal bars dissolving to the right — traces fading away. It is used for recognition in docs and local test packages only. It does not guarantee leak-free behavior, fingerprint-proofing, or secure deletion, and it does not mean the software is audited, signed, notarized, or App Store ready.

**LetheSec** and **CyberHealthScore** assets from the same Figma file are intentionally **not** included in this browser repo.

## Figma source

See [docs/lethe-browser-brand-assets.md](../docs/lethe-browser-brand-assets.md) for the Figma link, selected assets, and exclusion list.

## Primary Lethe Browser assets (SVG)

| File | Use |
|------|-----|
| `lethe-browser-symbol.svg` | Shared Lethe symbol (Direction A — Fading Strata) |
| `lethe-browser-wordmark.svg` | `Lethe Browser` text lockup |
| `lethe-browser-logo.svg` | Symbol + wordmark horizontal lockup |
| `lethe-browser-favicon.svg` | Dark-tile favicon |

## Raster / legacy pipeline

| File | Size | Typical use |
|------|------|-------------|
| `lethe-browser-icon-source.png` | 1024×1024 | Canonical raster source for regeneration |
| `lethe-browser-icon-512.png` | 512×512 | docs, large displays |
| `lethe-browser-icon-128.png` | 128×128 | README header |
| `ltor-icon-source.png` | 1024×1024 | Legacy internal name; updated from Lethe Browser source |
| `ltor-icon-1024.png` … `ltor-icon-16.png` | various | macOS package resources (legacy filenames) |
| `favicon.png` | 32×32 | favicon / web placeholder |

Internal `ltor-icon-*` filenames remain for macOS package builder compatibility.

## Optional macOS `.icns`

- **Path (optional):** `assets/brand/ltor-icon.icns`
- Generated locally on macOS via `iconutil` when running `./scripts/generate-brand-icon-assets.sh`
- **Not required for normal CI.** PNG resources are sufficient for docs and package copying.

## Intended uses

- **README** — `lethe-browser-icon-128.png`
- **UI chrome** — `apps/desktop/ui/public/favicon.svg`
- **Favicon** — `favicon.png` / `lethe-browser-favicon.svg`
- **Local macOS package** — `ltor-icon-1024.png`, `favicon.png`, optional `ltor-icon.icns` under `Contents/Resources/`

## Regenerating icon variants locally

Requires macOS `sips` (built-in). Optional `iconutil` for `.icns`.

```sh
# From repo root — uses Lethe Browser raster source
./scripts/generate-brand-icon-assets.sh assets/brand/lethe-browser-icon-source.png

# Validate (CI-safe, no macOS required)
./scripts/check-brand-icon-assets.sh
./scripts/check-lethe-browser-brand-assets.sh
./scripts/ltor-prototype.sh lethe-browser-brand-assets-check
```

## Boundaries

- Experimental prototype — local unsigned package branding only
- Does not guarantee anonymity
- Public release remains **BLOCKED**; repo remains **PRIVATE**
- Does not claim leak-free behavior or fingerprint-proofing
- Not production ready. Not signed. Not notarized. Not App Store ready.
- Manual validation required for any runtime privacy behavior
- Icons are **brand assets only**, not a mark of security or privacy guarantees

See also: `docs/lethe-browser-brand-assets.md`, `docs/local-macos-alpha-package.md`, `docs/prototype-roadmap.md`.
