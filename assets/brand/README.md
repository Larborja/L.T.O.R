# L.T.O.R brand icon assets

Experimental prototype brand assets for the L.T.O.R Tor-first privacy browser project. These icons identify the project in README, documentation, favicon placeholders, and the local unsigned macOS alpha package. **Brand asset only** — not a security guarantee, not production ready, and **does not guarantee anonymity**.

## What the logo represents

The L.T.O.R icon is the project’s visual identity for this experimental prototype: a Tor-first privacy browser research effort. It is used for recognition in docs and local test packages only. It does **not** imply leak-free behavior, fingerprint-proofing, secure deletion, or that the software is audited, signed, notarized, or App Store ready.

## Source image

- **Repo path:** `assets/brand/ltor-icon-source.png`
- Original downloaded logo copied into the repository as the canonical source for resizing.

## Generated PNG variants

| File | Size | Typical use |
|------|------|-------------|
| `ltor-icon-1024.png` | 1024×1024 | macOS package resources, high-res reference |
| `ltor-icon-512.png` | 512×512 | docs, large displays |
| `ltor-icon-256.png` | 256×256 | docs |
| `ltor-icon-128.png` | 128×128 | README header |
| `ltor-icon-64.png` | 64×64 | UI placeholders |
| `ltor-icon-32.png` | 32×32 | small UI |
| `ltor-icon-16.png` | 16×16 | smallest UI |
| `favicon.png` | 32×32 | favicon / web placeholder |

## Optional macOS `.icns`

- **Path (optional):** `assets/brand/ltor-icon.icns`
- Generated locally on macOS via `iconutil` when running `./scripts/generate-brand-icon-assets.sh`
- **Not required for normal CI.** PNG resources are sufficient for docs and package copying.
- When present, the local macOS package builder may copy it into `L.T.O.R.app/Contents/Resources/` and set `CFBundleIconFile` in `Info.plist`.

## Intended uses

- **README** — project intro (`ltor-icon-128.png`)
- **Docs** — references and illustrations
- **Favicon** — `favicon.png` for future web UI (placeholder)
- **Local macOS package** — `ltor-icon-1024.png`, `favicon.png`, optional `ltor-icon.icns` under `Contents/Resources/`

## Regenerating icon variants locally

Requires macOS `sips` (built-in). Optional `iconutil` for `.icns`.

```sh
# From repo root — uses assets/brand/ltor-icon-source.png by default
./scripts/generate-brand-icon-assets.sh

# Or from a new source file (updates ltor-icon-source.png)
./scripts/generate-brand-icon-assets.sh "/path/to/new-logo.png"

# Validate (CI-safe, no macOS required)
./scripts/check-brand-icon-assets.sh
```

If `sips` is unavailable, copy pre-generated PNGs into this directory manually and run the checker.

## Boundaries

- Experimental prototype — local unsigned package branding only
- Does not guarantee anonymity
- Does not claim leak-free behavior or fingerprint-proofing
- Does not provide secure deletion
- Not production ready
- Not signed. Not notarized. Not App Store ready.
- Manual validation required for any runtime privacy behavior
- Icons are **brand assets only**, not a mark of security or privacy guarantees

See also: `docs/local-macos-alpha-package.md`, `docs/prototype-roadmap.md` (`feature/brand-icon-assets`).
