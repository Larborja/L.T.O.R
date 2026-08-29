# Lethe Browser Release Branding Final Pass

Lethe Browser: Cross the river of forgetfulness. Leave no digital tracks behind.

Lethe Browser is an **experimental Tor-first privacy browser prototype** in **private alpha** (formerly L.T.O.R). This document records the **final release-branding pass** before open-source/public-release readiness review. It is **docs/check-only** and **does not publish, sign, notarize, upload, or create a GitHub release**. The repo remains **private**.

**This is not a public release.** **Public release remains not ready.** **Manual validation required**. It does not guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

**Passing this document's check does not mean the browser is safe, browsing works, traffic is routed through Tor, or leak safety is confirmed. Repo remains private. Downloadable app/release remains blocked until final release readiness checks.**

## Status: Release Branding Final Pass PREPARED — No Public Release; BLOCKED

| Aspect | Finding |
|--------|---------|
| Document type | Release branding final pass — **not public release** |
| Recording date | 2026-08-28 |
| Branch | `feature/lethe-browser-release-branding-final-pass` |
| Commit SHA (at recording) | `1823d97` (from latest `main` — local RC build record merged) |
| Product identity (user-facing) | **Lethe Browser** |
| Tagline (exact) | `Lethe Browser: Cross the river of forgetfulness. Leave no digital tracks behind.` |
| Internal identifiers | `ltor`, `L.T.O.R`, crate/script/env names — **allowed** during private alpha |
| Local RC bundle name | `L.T.O.R.app` in unsigned RC zip — **internal/historical**; user-facing identity is Lethe Browser |
| Brand assets | **present** under `assets/brand/` |
| UI product name | **Lethe Browser** (`apps/desktop/ui/`, native bridge, app config) |
| LetheSec UI | **excluded** — not integrated |
| CyberHealthScore UI | **excluded** — not integrated |
| Telemetry/analytics | **not added** |
| Outbound commercial links | **not added** |
| Tor bootstrap | **LIMITED OBSERVED** — `pass_limited_bootstrap_observed` |
| SOCKS readiness | **`pass_socks_ready`** |
| CEF proxy readiness | **`pass_cef_proxy_ready`** |
| Local app smoke | **`pass_local_app_tor_proxy_smoke`** |
| Packaging warnings | **PREPARED** |
| Local RC build record | **`local_rc_build_created_blocked`** — artifact local-only, not committed |
| Release safety audit | **PREPARED** |
| Release branding final pass | **PREPARED** (this batch) |
| Final release readiness | **PREPARED** — [open-source-public-release-readiness-final-pass.md](open-source-public-release-readiness-final-pass.md) |
| External browsing/leak tests | **NOT RUN** |
| Public release | **BLOCKED** until explicit human decision |
| Downloadable app/release | **BLOCKED** until explicit human decision |
| Repo visibility | **PRIVATE** |

**Tor bootstrap, SOCKS readiness, CEF proxy readiness, local app smoke, packaging warnings, local RC record, release safety audit, and release branding have been staged/recorded, but that is not an anonymity guarantee. Release branding is PREPARED. Open-source/public-release readiness is PREPARED. Local RC artifact exists locally/generated only and was not committed. External browsing/leak tests remain NOT RUN. No anonymity guarantee. Not leak-proof. Not production ready. Public release remains BLOCKED until explicit human decision. Downloadable app/release remains blocked until explicit human decision. Repo remains private.**

## Task 1 — App Identity and Icon Consistency

User-facing identity consistently uses **Lethe Browser** and the exact tagline where shown:

| Location | Status |
|----------|--------|
| `README.md` | Lethe Browser + tagline + brand icon |
| `apps/desktop/ui/src/App.tsx` | Lethe Browser header + tagline |
| `apps/desktop/ui/index.html` | Lethe Browser title + favicon |
| `apps/desktop/native/src/app_config.cpp` | Lethe Browser app name |
| `crates/ltor-native-bridge/` | Lethe Browser display strings |
| `assets/brand/` | Lethe Browser SVG/PNG assets (Direction A Fading Strata) |
| `docs/lethe-browser-brand-assets.md` | Brand asset guidance |

Internal `ltor` / `L.T.O.R` identifiers remain in crates, scripts, env vars, and the local macOS RC packaging path (`L.T.O.R.app`) to avoid churn. Docs explain this is historical/internal during private alpha.

## Task 2 — Release Notes and Private-Alpha Wording

Conservative wording preserved in:

- [private-alpha-release-notes-template.md](private-alpha-release-notes-template.md)
- [private-alpha-packaging-checklist.md](private-alpha-packaging-checklist.md)
- [private-alpha-local-release-candidate-build-record.md](private-alpha-local-release-candidate-build-record.md)
- [private-alpha-release-safety-audit-batch.md](private-alpha-release-safety-audit-batch.md)
- `README.md` status sections

Required phrases include: private-alpha prototype, local testing only, unsigned, unnotarized, not uploaded, not a GitHub release, not public, not production-ready, does not guarantee anonymity, not leak-proof, not for high-risk browsing, external browsing/leak tests NOT RUN, public release BLOCKED, repo private.

No marketing overclaims (anonymous browser, untraceable, leak-proof, production-ready, military-grade, etc.).

## Task 3 — LetheSec/CyberHealthScore Separation

- No LetheSec UI integration in browser chrome
- No CyberHealthScore integration
- No commercial dashboard cards, upsells, telemetry, analytics, or outbound commercial links
- Docs may note intentional exclusion (see [lethe-browser-brand-assets.md](lethe-browser-brand-assets.md))

Future ecosystem positioning remains separate: `feature/lethe-cyberhealthscore-ecosystem-positioning`.

## Task 4 — Release Branding Check Script

- `scripts/check-lethe-browser-release-branding-final-pass.sh` — CI-safe branding validator
- `./scripts/ltor-prototype.sh lethe-browser-release-branding-final-pass-check`

Also run artifact boundary and release safety checks as part of the validation path.

## Task 5 — Next Branch

**Completed on branding branch:** release branding PREPARED.

**Default next branch (completed by separate readiness branch):**

`feature/open-source-public-release-readiness-final-pass` — see [open-source-public-release-readiness-final-pass.md](open-source-public-release-readiness-final-pass.md)

**After readiness pass merges — human decision only (not automatic):**

- Continue private testing (default), or
- `feature/private-alpha-github-release-draft-checklist`, or
- `feature/repo-public-visibility-preflight`

## Strict Safety

This branch must not browse, leak-test, sign, notarize, upload, create GitHub release, change repo visibility, integrate CyberHealthScore/LetheSec UI, add telemetry/analytics, or commit generated RC artifacts.

## Validation

```sh
./scripts/check-lethe-browser-release-branding-final-pass.sh
./scripts/check-private-alpha-local-release-candidate-build-record.sh
./scripts/check-private-alpha-release-safety-audit-batch.sh
./scripts/check-private-alpha-release-artifact-boundaries.sh
./scripts/ltor-prototype.sh lethe-browser-release-branding-final-pass-check
./scripts/ltor-prototype.sh lethe-browser-brand-assets-check
./scripts/ltor-prototype.sh lethe-browser-public-identity-check
```

Validated by `./scripts/check-lethe-browser-release-branding-final-pass.sh` (doc/check only; no release).
