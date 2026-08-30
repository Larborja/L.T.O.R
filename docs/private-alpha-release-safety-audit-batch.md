# Lethe Browser Private-Alpha Release Safety Audit Batch

Lethe Browser: Cross the river of forgetfulness. Leave no digital tracks behind.

Lethe Browser is an **experimental Tor-first privacy browser prototype** in **private alpha** (formerly L.T.O.R). This document audits the **private-alpha release path** after packaging warnings and local RC build preparation. It is **docs/check-only** and **does not publish, sign, notarize, upload, or create a GitHub release**. The repo remains **private**.

**This is not a public release.** **Public release remains not ready.** The app remains **experimental**. **Manual validation required**. It does not guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

**Passing this audit does not mean the app is safe for distribution, browsing works, or traffic is routed through Tor. It confirms conservative gates and blocked release posture remain in place.**

## Status: Release Safety Audit PREPARED — No Release; BLOCKED

| Aspect | Finding |
|--------|---------|
| Document type | Private-alpha release safety audit batch — **not public release** |
| Recording date | 2026-08-28 |
| Branch | `feature/private-alpha-release-safety-audit-batch` |
| Commit SHA (at recording) | `768faa7` (from latest `main` — local RC build batch merged) |
| Change type | **Docs/check-only** — safety audit, gates, artifact boundaries; no release |
| Tor bootstrap | **LIMITED OBSERVED** — `pass_limited_bootstrap_observed` |
| SOCKS readiness | **`pass_socks_ready`** |
| CEF proxy readiness | **`pass_cef_proxy_ready`** |
| Local app smoke | **`pass_local_app_tor_proxy_smoke`** |
| Packaging warnings | **PREPARED** |
| Local RC build path | **PREPARED** — template only; no RC artifact committed |
| Release safety audit | **PREPARED** — this batch |
| RC artifact committed | **NO** |
| Signing/notarization | **NO** |
| GitHub release | **NO** |
| Upload/publish | **NO** |
| Public repo visibility | **private** |
| External browsing/leak tests | **NOT RUN** |
| Control port | **NOT USED** |
| Direct clearnet fallback | **DISABLED** |
| Proxy bypass | **DISABLED** |
| Public release | **BLOCKED** |
| Downloadable app/release | **BLOCKED** — until local RC record and later gates |
| Repo visibility | **private** |

**Tor bootstrap, SOCKS readiness, CEF proxy readiness, local app smoke, packaging warnings, and local RC build path have been staged/recorded, but that is not an anonymity guarantee. Release safety audit is PREPARED. No release artifact is committed. Signing/notarization not added. GitHub release not created. Upload not added. Repo remains private. External browsing/leak tests remain NOT RUN. Control port remains NOT USED. Direct clearnet fallback remains DISABLED. Proxy bypass remains DISABLED. Public release remains BLOCKED. Downloadable app/release remains BLOCKED.**

## Release Path Audit Scope (Task 1)

The private-alpha release path must remain:

| Requirement | Audit status |
|-------------|--------------|
| Private-alpha only | **Required** — not public release |
| Local testing only | **Required** — maintainer machine only |
| Unsigned | **Required** — no signing added |
| Unnotarized | **Required** — no notarization added |
| No GitHub release | **Required** — no `gh release create` as current action |
| No upload | **Required** — no upload automation |
| No public repo visibility | **Required** — repo remains **private** |
| No production readiness | **Required** — warnings preserved |
| No anonymity guarantee | **Required** — `does not guarantee anonymity` |
| No leak-proof claim | **Required** — `not leak-proof` in warnings |
| Not for high-risk browsing | **Required** |
| External browsing/leak tests NOT RUN | **Required** |
| Tor control port NOT USED | **Required** |
| Direct clearnet fallback DISABLED | **Required** |
| Proxy bypass DISABLED | **Required** |

## Safety Audit Checklist

| Audit item | Evidence / check | Status |
|------------|------------------|--------|
| Readiness: `pass_limited_bootstrap_observed` | [private-alpha-tor-bootstrap-manual-run-record-3.md](private-alpha-tor-bootstrap-manual-run-record-3.md) | **pass** |
| Readiness: `pass_socks_ready` | [private-alpha-tor-socks-readiness-record.md](private-alpha-tor-socks-readiness-record.md) | **pass** |
| Readiness: `pass_cef_proxy_ready` | [private-alpha-cef-tor-proxy-readiness-record.md](private-alpha-cef-tor-proxy-readiness-record.md) | **pass** |
| Readiness: `pass_local_app_tor_proxy_smoke` | [private-alpha-local-app-tor-proxy-smoke-record.md](private-alpha-local-app-tor-proxy-smoke-record.md) | **pass** |
| Warning text present | [private-alpha-standalone-packaging-warning-batch.md](private-alpha-standalone-packaging-warning-batch.md) | **pass** |
| Release-notes template present | [private-alpha-release-notes-template.md](private-alpha-release-notes-template.md) | **pass** |
| Packaging checklist present | [private-alpha-packaging-checklist.md](private-alpha-packaging-checklist.md) | **pass** |
| Local RC build batch present | [private-alpha-local-release-candidate-build-batch.md](private-alpha-local-release-candidate-build-batch.md) | **pass** |
| Local RC build record template present | [private-alpha-local-release-candidate-build-record-template.md](private-alpha-local-release-candidate-build-record-template.md) | **pass** |
| Lethe Browser branding assets present | `assets/brand/`, `check-lethe-browser-brand-assets.sh` | **pass** |
| Blocked public release status | **BLOCKED** in docs | **pass** |
| Blocked downloadable release status | **BLOCKED** in docs | **pass** |
| No signing/notarization automation | no active `codesign`/`notarytool` in CI/scripts | **pass** |
| No GitHub release automation | no active `gh release create` as current action | **pass** |
| No upload/publish action | no upload workflow as current action | **pass** |
| No public visibility change | repo **private** in docs | **pass** |
| No bundled Tor binary committed | `git ls-files` + `.gitignore` | **pass** |
| No CEF SDK committed | `third_party_local/cef/` gitignored | **pass** |
| No generated app/zip artifacts committed | artifact boundaries check | **pass** |
| No personal secrets/tokens committed | conservative grep on tracked files | **pass** |
| No Keychain automation | no active Keychain calls in Lethe scripts | **pass** |
| No `osascript`/AppleScript/System Events/Accessibility/`lldb` | prohibition + script scan | **pass** |
| No CyberHealthScore integration | excluded from browser UI/docs | **pass** |
| No LetheSec UI integration | excluded from browser UI/docs | **pass** |
| Internal `ltor` identifiers allowed | crates/scripts/env unchanged | **pass** |

## What This Batch Does and Does NOT Do

**Does:**

- Audits private-alpha release path safety gates
- Adds CI-safe check scripts for audit and artifact boundaries
- Preserves `GATED`/`DISABLED`/`BLOCKED`/`private`/`NOT RUN` invariants
- Documents next branch for local RC build record

**Does NOT:**

- Create a GitHub release or upload assets
- Sign or notarize any binary
- Change repo visibility to public
- Build or commit release artifacts on this audit branch
- Run external browsing or leak tests
- Download Tor or CEF
- Integrate CyberHealthScore/LetheSec UI
- Claim production readiness, anonymity, or leak-proof behavior

## Release Safety Gate Scripts (Task 2)

CI-safe checks:

- `scripts/check-private-alpha-release-safety-audit-batch.sh` — verifies audit doc, readiness records, warning/checklist/template/RC docs, blocked status, no overclaims, no signing/release/upload automation, no forbidden automation, no CyberHealthScore/LetheSec integration
- `scripts/check-private-alpha-release-artifact-boundaries.sh` — verifies gitignore, no tracked `.app`/`.zip`/CEF/Tor binaries, no active release/signing commands

Prototype commands:

- `./scripts/ltor-prototype.sh private-alpha-release-safety-audit-batch-check`
- `./scripts/ltor-prototype.sh private-alpha-release-artifact-boundaries-check`

## Artifact and Source-Control Safety (Task 3)

Generated outputs must remain **uncommitted**:

- `build/private-alpha-release-candidate/` — gitignored RC output
- `build/private-alpha-release/` — gitignored legacy staging
- `build/local-macos-alpha-package/` — local package output (gitignored via `build/`)
- No tracked `.app` bundles, private-alpha `.zip` artifacts, CEF framework binaries, or Tor binaries

See `scripts/check-private-alpha-release-artifact-boundaries.sh`.

## Cross-Reference Status and Next Branch (Task 4)

Conservative status:

- Tor bootstrap: **LIMITED OBSERVED** (`pass_limited_bootstrap_observed`)
- SOCKS readiness: **`pass_socks_ready`**
- CEF proxy readiness: **`pass_cef_proxy_ready`**
- Local app Tor-proxy smoke: **`pass_local_app_tor_proxy_smoke`**
- Packaging warnings: **PREPARED**
- Local RC build path: **RECORDED** — `local_rc_build_created_blocked` ([private-alpha-local-release-candidate-build-record.md](private-alpha-local-release-candidate-build-record.md); artifact local-only/not committed)
- Release safety audit: **PREPARED** (this batch)
- Final release branding: **PENDING**
- External browsing/leak tests: **NOT RUN**
- Public release: **BLOCKED**
- Downloadable app/release: **BLOCKED until final release branding and release checks**
- Repo visibility: **PRIVATE**

## Next Branch Decision (Task 5)

**Completed record branch:**

`feature/private-alpha-local-release-candidate-build-record` — see [private-alpha-local-release-candidate-build-record.md](private-alpha-local-release-candidate-build-record.md) (`local_rc_build_created_blocked`; artifact not committed).

**Completed branding branch:**

`feature/lethe-browser-release-branding-final-pass` — see [lethe-browser-release-branding-final-pass.md](lethe-browser-release-branding-final-pass.md) (release branding PREPARED; no public release).

**Completed readiness branch:**

`feature/open-source-public-release-readiness-final-pass` — see [open-source-public-release-readiness-final-pass.md](open-source-public-release-readiness-final-pass.md).

**Completed draft checklist branch:**

`feature/private-alpha-github-release-draft-checklist` — see [private-alpha-github-release-draft-checklist.md](private-alpha-github-release-draft-checklist.md) (no GitHub release; no upload).

**Future human decision only:**

- Option A (default): continue private testing
- Option B: `feature/repo-public-visibility-preflight`
- Option C: `feature/private-alpha-github-release-draft-preflight` (after explicit publication approval)

## Validation

```sh
./scripts/check-private-alpha-release-safety-audit-batch.sh
./scripts/check-private-alpha-release-artifact-boundaries.sh
./scripts/ltor-prototype.sh private-alpha-release-safety-audit-batch-check
./scripts/ltor-prototype.sh private-alpha-release-artifact-boundaries-check
```

Do **not** run external browsing, leak tests, Tor, CEF launch, sign, notarize, upload, or create GitHub release.

Upstream: [private-alpha-local-release-candidate-build-batch.md](private-alpha-local-release-candidate-build-batch.md), [private-alpha-standalone-packaging-warning-batch.md](private-alpha-standalone-packaging-warning-batch.md), [private-alpha-packaging-checklist.md](private-alpha-packaging-checklist.md).

## Path A Validated Artifact Note

- Validated artifact SHA: `a7067bdb83c15c8d0c6e04f4be453f1cb2fe32c85023e97ef4db0f7041736690`
- App/zip are generated/ignored, not committed
- CEF/Tor binaries are not committed
- No upload yet
- Release-upload preflight `PREPARED` (`docs/v0.1.1-path-a-release-upload-preflight.md`)
- Final human approval still required; repo remains private
