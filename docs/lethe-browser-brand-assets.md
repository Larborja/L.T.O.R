# Lethe Browser Brand Assets

Lethe Browser: Cross the river of forgetfulness. Leave no digital tracks behind.

Lethe Browser is an **experimental Tor-first privacy browser prototype** in **private alpha** (formerly L.T.O.R). This document records the **Lethe Browser** brand assets imported from Figma for README, UI chrome, favicon, and local unsigned package resources. **Brand assets only** — not production ready, not a security guarantee, and **does not guarantee anonymity**.

**Public release remains BLOCKED.** **Downloadable app/release remains BLOCKED until final release readiness checks.** **Repository visibility: PRIVATE.** No Tor/SOCKS/CEF/proxy behavior changes on this branch. public release and downloadable release checks in CI must remain blocked.

## Figma source

- **Link:** [Lethe brand identity system (Figma Make)](https://www.figma.com/make/rG79kbZDn1ssQRptrmjcuL/App-Builder?code-node-id=0-6&p=f&t=CSe1sfESUzhUmalf-0&fullscreen=1)
- **File key:** `rG79kbZDn1ssQRptrmjcuL`
- **Primary node inspected:** `0:6` (brand identity App Builder)

## Selected Lethe Browser assets

From the Figma Make brand system, **Direction A — Fading Strata** is the selected shared Lethe symbol for this browser repo:

| Asset | Path | Format | Use |
|-------|------|--------|-----|
| Shared Lethe symbol | `assets/brand/lethe-browser-symbol.svg` | SVG | Icon/favicon base; three horizontal bars dissolving right |
| Lethe Browser wordmark | `assets/brand/lethe-browser-wordmark.svg` | SVG | Text-only lockup (`Lethe` + mineral green ` Browser`) |
| Lethe Browser horizontal logo | `assets/brand/lethe-browser-logo.svg` | SVG | Symbol + wordmark lockup |
| Favicon / app tile | `assets/brand/lethe-browser-favicon.svg` | SVG | Dark tile with white symbol |
| App icon (large) | `assets/brand/lethe-browser-icon-512.png` | PNG | Docs / package reference |
| App icon (README) | `assets/brand/lethe-browser-icon-128.png` | PNG | README header |
| Raster source | `assets/brand/lethe-browser-icon-source.png` | PNG | Local regeneration input |

**Product wordmark in this repo:** `Lethe Browser` only.

**Browser accent colour (from Figma):** mineral green `#4A7C6F` on the ` Browser` portion of the wordmark.

The shared Lethe symbol is used for favicon/app-icon candidates because it is part of the Lethe Browser lockup in Figma.

## Intentionally excluded assets

The Figma file also contains LetheSec, parent-brand, and commercial ecosystem concepts. These are **not** imported into this browser repo:

| Excluded | Reason |
|----------|--------|
| LetheSec horizontal/stacked lockups | Separate product; teal `#3B7A8A` accent |
| LetheSec wordmark / `LetheSec` product naming in UI | Browser repo uses `Lethe Browser` only |
| Parent `LETHE` standalone wordmark as primary browser logo | Browser product lockup required |
| CyberHealthScore branding | Not part of this branch |
| Company/parent wording (Group, Holdings, Ltd, etc.) | Not added |
| Commercial SaaS cards, upsells, outbound links | Not added to browser UI |
| Analytics / telemetry hooks | Not added |
| Directions B–F concept marks as shipped browser identity | Exploration only in Figma; Direction A selected |

If a future branch needs ambiguous frames resolved, stop and report exact Figma frame names rather than guessing.

## File locations

```
assets/brand/
  lethe-browser-symbol.svg
  lethe-browser-wordmark.svg
  lethe-browser-logo.svg
  lethe-browser-favicon.svg
  lethe-browser-icon-512.png
  lethe-browser-icon-128.png
  lethe-browser-icon-source.png
  lethe-browser-source.png          # high-res raster reference
  ltor-icon-*.png                   # legacy internal filenames for macOS package pipeline
  favicon.png                       # 32×32 PNG fallback

apps/desktop/ui/public/
  favicon.svg
  favicon.png

apps/desktop/ui/src/assets/
  lethe-browser-logo.svg
  lethe-browser-symbol.svg
```

Internal `ltor` crate/module/script/env/binary identifiers remain unchanged on this branch.

## Usage guidance

- **README:** display `lethe-browser-icon-128.png` or link to `lethe-browser-logo.svg`.
- **UI chrome:** header uses symbol + existing `Lethe Browser` text; favicon from `public/favicon.svg`.
- **macOS local package:** existing builder still copies `ltor-icon-1024.png` / `favicon.png` regenerated from `lethe-browser-icon-source.png`.
- **Do not** use LetheSec lockups, teal LetheSec accent branding, or CyberHealthScore links in browser UI, README hero, favicon, app icon, or start page.

Regenerate legacy PNG variants locally (macOS `sips`):

```sh
./scripts/generate-brand-icon-assets.sh assets/brand/lethe-browser-icon-source.png
```

Validate (CI-safe):

```sh
./scripts/check-lethe-browser-brand-assets.sh
./scripts/ltor-prototype.sh lethe-browser-brand-assets-check
```

## Safety and release boundaries

This branch improves branding only. Technical status is unchanged:

| Item | Status |
|------|--------|
| Tor bootstrap | LIMITED OBSERVED |
| SOCKS readiness | `pass_socks_ready` |
| CEF proxy apply | NOT PERFORMED |
| CEF app | NOT LAUNCHED |
| Browsing/leak tests | NOT RUN |
| External browsing | GATED / fail-closed |
| Public release | BLOCKED |
| Downloadable app/release | BLOCKED until final release readiness checks |
| Release branding final pass | **PREPARED** — [lethe-browser-release-branding-final-pass.md](lethe-browser-release-branding-final-pass.md) |
| GitHub release draft checklist | **PREPARED** — [private-alpha-github-release-draft-checklist.md](private-alpha-github-release-draft-checklist.md) |
| Final release readiness | **PREPARED** — [open-source-public-release-readiness-final-pass.md](open-source-public-release-readiness-final-pass.md) |
| Repo visibility | PRIVATE |

See also: [open-source-public-release-readiness-final-pass.md](open-source-public-release-readiness-final-pass.md), [lethe-browser-release-branding-final-pass.md](lethe-browser-release-branding-final-pass.md), [assets/brand/README.md](../assets/brand/README.md), [lethe-browser-rename-notes.md](lethe-browser-rename-notes.md), [alpha-hardening-checklist.md](alpha-hardening-checklist.md).
