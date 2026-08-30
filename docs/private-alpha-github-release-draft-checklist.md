# Lethe Browser Private-Alpha GitHub Release Draft Checklist

Lethe Browser: Cross the river of forgetfulness. Leave no digital tracks behind.

Lethe Browser is an **experimental Tor-first privacy browser prototype** in **private alpha** (formerly L.T.O.R). This document is a **GitHub release draft checklist only** — it does **not** create a release, upload artifacts, sign, notarize, or change repository visibility.

**This branch does not create a GitHub release.** **This branch does not upload artifacts.** **This branch does not make the repo public.** **This branch does not sign or notarize.** **Manual validation required.**

It does not guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

**Passing this document's check does not mean the browser is safe, browsing works, traffic is routed through Tor, or leak safety is confirmed. Release remains blocked until explicit future human approval. Repo remains private.**

## Status: Private-Alpha GitHub Release Draft Checklist PREPARED — No Release; BLOCKED

| Aspect | Finding |
|--------|---------|
| Document type | GitHub release draft checklist — **draft/checklist only** |
| Recording date | 2026-08-29 |
| Branch | `feature/private-alpha-github-release-draft-checklist` |
| GitHub release created | **NO** |
| Artifact uploaded | **NO** |
| Repo visibility change | **NO** — repo remains **private** |
| Signing/notarization | **NO** |
| Local RC artifact | **generated/ignored/not committed** — `local_rc_build_created_blocked` |
| RC artifact status | **unsigned** and **unnotarized** |
| App status | **private-alpha only** — **local testing only** |
| External browsing/leak tests | **NOT RUN** |
| Public release | **BLOCKED** until explicit human approval |
| Downloadable app/release | **BLOCKED** until explicit human approval |

**Tor bootstrap (`pass_limited_bootstrap_observed`), SOCKS readiness (`pass_socks_ready`), CEF proxy readiness (`pass_cef_proxy_ready`), and local app smoke (`pass_local_app_tor_proxy_smoke`) have been staged/recorded, but that is not an anonymity guarantee. External browsing/leak tests have not been run. No anonymity guarantee. Not leak-proof. Not production ready. Not for high-risk browsing.**

## Pre-Release Readiness Checklist

Complete **all** items before any future human considers a GitHub release draft (still blocked until explicit approval):

| # | Item | Doc / check | Status |
|---|------|-------------|--------|
| 1 | Tor bootstrap LIMITED OBSERVED | [private-alpha-tor-bootstrap-manual-run-record-3.md](private-alpha-tor-bootstrap-manual-run-record-3.md) | **verified** — `pass_limited_bootstrap_observed` |
| 2 | SOCKS readiness | [private-alpha-tor-socks-readiness-record.md](private-alpha-tor-socks-readiness-record.md) | **verified** — `pass_socks_ready` |
| 3 | CEF proxy readiness | [private-alpha-cef-tor-proxy-readiness-record.md](private-alpha-cef-tor-proxy-readiness-record.md) | **verified** — `pass_cef_proxy_ready` |
| 4 | Local app Tor-proxy smoke | [private-alpha-local-app-tor-proxy-smoke-record.md](private-alpha-local-app-tor-proxy-smoke-record.md) | **verified** — `pass_local_app_tor_proxy_smoke` |
| 5 | Packaging warnings | [private-alpha-standalone-packaging-warning-batch.md](private-alpha-standalone-packaging-warning-batch.md) | **PREPARED** |
| 6 | Release safety audit | [private-alpha-release-safety-audit-batch.md](private-alpha-release-safety-audit-batch.md) | **PREPARED** |
| 7 | Release branding final pass | [lethe-browser-release-branding-final-pass.md](lethe-browser-release-branding-final-pass.md) | **PREPARED** |
| 8 | Open-source/public-release readiness | [open-source-public-release-readiness-final-pass.md](open-source-public-release-readiness-final-pass.md) | **PREPARED** |
| 9 | Local RC artifact record | [private-alpha-local-release-candidate-build-record.md](private-alpha-local-release-candidate-build-record.md) | **verified** — `local_rc_build_created_blocked` |
| 10 | Artifact boundary check | `check-private-alpha-release-artifact-boundaries.sh` | **pass** |
| 11 | Release draft body template | [private-alpha-github-release-draft-body.md](private-alpha-github-release-draft-body.md) | **PREPARED** |
| 12 | Artifact upload instructions | [private-alpha-github-release-artifact-instructions.md](private-alpha-github-release-artifact-instructions.md) | **PREPARED** |
| 13 | Human approval gates | [private-alpha-human-release-approval-gates.md](private-alpha-human-release-approval-gates.md) | **PREPARED** |
| 14 | Repo-public visibility preflight | [repo-public-visibility-preflight.md](repo-public-visibility-preflight.md) | **PREPARED** — no visibility change |
| 15 | Morning release readiness review | [private-alpha-morning-release-readiness-review.md](private-alpha-morning-release-readiness-review.md) | **PREPARED** — default continue private testing |
| 16 | Release-note warning text | [private-alpha-release-notes-template.md](private-alpha-release-notes-template.md) | **present** |
| 17 | Artifact checksum verification | RC record SHA-256 or re-record if rebuilt | **required before any future upload** |
| 18 | Human approval required | see human approval gates doc | **required** — default: **do not release** |
| 19 | No repo visibility change | unless separately approved | **blocked by default** |
| 20 | No upload | unless separately approved | **blocked by default** |
| 21 | No signing/notarization | unless separately approved | **blocked by default** |
| 22 | No public claims | beyond private-alpha local testing | **required** |

## Draft Release Assets (Not Published)

| Asset | Path | Status |
|-------|------|--------|
| Release body template | [private-alpha-github-release-draft-body.md](private-alpha-github-release-draft-body.md) | draft only |
| Artifact instructions | [private-alpha-github-release-artifact-instructions.md](private-alpha-github-release-artifact-instructions.md) | manual future only |
| Local RC zip (if rebuilt) | `build/private-alpha-release-candidate/Lethe-Browser-private-alpha-rc-unsigned.zip` | gitignored; not committed |

Recorded checksum (from RC build record): `2615c32480896cd48aa80281896c0ff57d2b496c16f4c68140177b1cc04ab2ec`

## Strict Safety

This checklist branch must not browse, leak-test, sign, notarize, upload, create GitHub release, or change repo visibility.

## Validation

```sh
./scripts/check-private-alpha-github-release-draft-checklist.sh
./scripts/ltor-prototype.sh private-alpha-github-release-draft-checklist-check
```

Validated by `./scripts/check-private-alpha-github-release-draft-checklist.sh` (doc/check only; no release).

## Path A Validated Artifact Note

- Validated artifact SHA: `a7067bdb83c15c8d0c6e04f4be453f1cb2fe32c85023e97ef4db0f7041736690`
- App/zip are generated/ignored, not committed
- CEF/Tor binaries are not committed
- No upload yet
- Release-upload preflight `PREPARED` (`docs/v0.1.1-path-a-release-upload-preflight.md`)
- Final human approval still required
