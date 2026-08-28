# Lethe Browser Private-Alpha Local Release-Candidate Build Batch

Lethe Browser: Cross the river of forgetfulness. Leave no digital tracks behind.

Lethe Browser is an **experimental Tor-first privacy browser prototype** in **private alpha** (formerly L.T.O.R). This document defines the **local private-alpha release-candidate (RC) build path** after packaging warnings are **PREPARED**. It is **local developer-machine only** and **does not publish, sign, notarize, upload, or create a GitHub release**. The repo remains **private**.

**This is not a public release.** **Public release remains not ready.** The app remains **experimental**. **Manual validation required**. It does not guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

**Passing this document's check does not mean the RC artifact is safe, browsing works, or traffic is routed through Tor. Repo remains private. Downloadable app/release remains blocked until release safety audit pass.**

## Status: Local RC Build Batch PREPARED — No RC Artifact on Batch Branch; BLOCKED

| Aspect | Finding |
|--------|---------|
| Document type | Private-alpha local RC build batch — **not public release** |
| Recording date | 2026-08-28 |
| Branch | `feature/private-alpha-local-release-candidate-build-batch` |
| Commit SHA (at recording) | `8714ca2` (from latest `main` — standalone packaging-warning batch merged) |
| Change type | **Docs/check + optional local RC build script** — no GitHub release, no upload |
| Tor bootstrap previous | **LIMITED OBSERVED** — `pass_limited_bootstrap_observed` |
| SOCKS readiness previous | **`pass_socks_ready`** |
| CEF proxy readiness previous | **`pass_cef_proxy_ready`** |
| Local app smoke previous | **`pass_local_app_tor_proxy_smoke`** |
| Packaging warnings previous | **PREPARED** — [private-alpha-standalone-packaging-warning-batch.md](private-alpha-standalone-packaging-warning-batch.md) |
| Local RC build | **PREPARED** — plan/check/script; artifact via opt-in local `--build` only |
| RC artifact on batch branch | **NO** — template record only unless maintainer runs local `--build` |
| Signing/notarization | **NO** — **no signing/notarization added** |
| GitHub release | **NO** — **no GitHub release added** |
| Upload/publish | **NO** — **no upload/publish action** |
| Public repo visibility | **private** — repo remains **private** |
| External browsing/leak tests | **NOT RUN** |
| Direct clearnet fallback | **DISABLED** |
| Proxy bypass | **DISABLED** |
| Control port | **NOT USED** |
| Public release | **BLOCKED** |
| Downloadable app/release | **BLOCKED until release safety audit pass** |
| Repo visibility | **private** — repo remains **private** |

**Tor bootstrap, SOCKS readiness, CEF proxy readiness, local app smoke, and packaging warnings have been staged/recorded, but that is not an anonymity guarantee. Local RC build batch is PREPARED. No RC artifact is committed on this batch branch. Signing/notarization not added. GitHub release not created. Upload not added. Repo remains private. External browsing/leak tests remain NOT RUN. Control port remains NOT USED. Direct clearnet fallback remains DISABLED. Proxy bypass remains DISABLED. Public release remains BLOCKED. Downloadable app/release remains BLOCKED until release safety audit pass.**

## Local RC Build Scope (Task 1)

The local RC build path is **conservative** and **local-only**:

| Requirement | Status |
|-------------|--------|
| Local developer-machine build only | **Required** |
| Private-alpha candidate only | **Required** |
| Unsigned | **Required** — no signing added by this batch |
| Unnotarized | **Required** — no notarization added |
| Not public | **Required** — repo remains private |
| Not uploaded | **Required** — no upload automation |
| Not a GitHub release | **Required** — no `gh release create` |
| Not production-ready | **Required** — warnings preserved |
| Not an anonymity guarantee | **Required** |
| Not leak-proof | **Required** |
| Not intended for high-risk browsing | **Required** |

### Required Preconditions (All Must Be Satisfied)

| Precondition | Record |
|--------------|--------|
| `pass_limited_bootstrap_observed` | [private-alpha-tor-bootstrap-manual-run-record-3.md](private-alpha-tor-bootstrap-manual-run-record-3.md) |
| `pass_socks_ready` | [private-alpha-tor-socks-readiness-record.md](private-alpha-tor-socks-readiness-record.md) |
| `pass_cef_proxy_ready` | [private-alpha-cef-tor-proxy-readiness-record.md](private-alpha-cef-tor-proxy-readiness-record.md) |
| `pass_local_app_tor_proxy_smoke` | [private-alpha-local-app-tor-proxy-smoke-record.md](private-alpha-local-app-tor-proxy-smoke-record.md) |
| Packaging warnings prepared | [private-alpha-standalone-packaging-warning-batch.md](private-alpha-standalone-packaging-warning-batch.md) — **PREPARED** |
| Lethe Browser branding assets present | `assets/brand/`, `check-lethe-browser-brand-assets.sh` |
| Release notes template present | [private-alpha-release-notes-template.md](private-alpha-release-notes-template.md) |
| Packaging checklist present | [private-alpha-packaging-checklist.md](private-alpha-packaging-checklist.md) |
| Public release blocked | **BLOCKED** in docs |
| Repo private | **private** in docs |

If any precondition is missing, **do not build RC**. RC build remains **BLOCKED**.

## What This Batch Does and Does NOT Do

**Does:**

- Defines local RC build scope and preconditions
- Adds CI-safe check script and optional local `--build` script (ignored output only)
- Prepares RC build record template for human-attended local builds
- Preserves `GATED`/`DISABLED`/`BLOCKED`/`private` invariants

**Does NOT:**

- Create a GitHub release
- Upload assets
- Sign or notarize
- Change repo visibility to public
- Commit build artifacts, app bundles, zips, CEF SDK, or Tor binaries
- Download Tor or CEF
- Run live Tor, browse external sites, or run leak tests
- No CyberHealthScore/LetheSec integration
- No `osascript`, AppleScript, System Events, Accessibility automation, Keychain automation, or `lldb`
- Claim production readiness, anonymity, or leak-proof behavior

## Local RC Build / Check Script (Task 2)

CI-safe check:

- `scripts/check-private-alpha-local-release-candidate-build-batch.sh` — verifies RC build doc, checklist/template, readiness records, brand assets doc, `BLOCKED`/`private`, no signing/notarization/GitHub release/upload automation, no forbidden automation, no CyberHealthScore/LetheSec, no Tor/CEF download/bundling policy introduced.

Prototype command:

- `./scripts/ltor-prototype.sh private-alpha-local-release-candidate-build-batch-check`

## Optional Local Unsigned RC Artifact Path (Task 3)

Inspected:

- `scripts/build-private-alpha-artifact.sh` — existing private-alpha staging under `build/private-alpha-release/`; manual upload boundary; no GitHub API.
- `scripts/build-local-macos-alpha-package.sh` — local unsigned `.app` + zip; brand icons from `assets/brand/`.
- `scripts/build-private-alpha-local-rc.sh` — **added on this branch** — RC-specific output under `build/private-alpha-release-candidate/` (gitignored).

**Modes:**

| Mode | CI-safe | Description |
|------|---------|-------------|
| `--check-only` | **Yes** | Run RC precondition checks only (default) |
| `--plan` | **Yes** | Print RC build plan and boundaries |
| `--build` | **No** | Local maintainer opt-in; writes ignored output only |
| `--clean` | **Yes** | Remove `build/private-alpha-release-candidate/` |

**`--build` boundaries:**

- Fails if required docs/records missing (runs check scripts first)
- Fails if working tree is dirty (except ignored `build/` output)
- Uses existing local prerequisites only (`LTOR_CEF_ROOT` when `LTOR_INCLUDE_LOCAL_CEF_BUNDLE=1`)
- Does not require Tor binary unless a later explicit policy requires it
- Does not run live Tor, browse, or leak tests
- Does not sign, notarize, upload, or commit artifacts
- Prints warning: local/private-alpha/unsigned/unnotarized/not for distribution

**Decision on batch branch:** No RC artifact is built or committed during this batch. Use `--check-only` / `--plan` in CI. Human-attended `--build` fills [private-alpha-local-release-candidate-build-record-template.md](private-alpha-local-release-candidate-build-record-template.md) on a future record branch.

## Local RC Record / Template (Task 4)

Template (no artifact on batch branch):

- `docs/private-alpha-local-release-candidate-build-record-template.md` — `TBD` fields; final categories: `local_rc_build_created_blocked`, `inconclusive_rc_not_built`, `fail_precondition`, `fail_build`, `fail_safety`.

Check:

- `scripts/check-private-alpha-local-release-candidate-build-record-template.sh`
- `./scripts/ltor-prototype.sh private-alpha-local-release-candidate-build-record-template-check`

When a maintainer runs local `--build`, create `docs/private-alpha-local-release-candidate-build-record.md` with `local_rc_build_created_blocked` and add `check-private-alpha-local-release-candidate-build-record.sh` on a record branch.

**Status:** Record branch `feature/private-alpha-local-release-candidate-build-record` completed — see [private-alpha-local-release-candidate-build-record.md](private-alpha-local-release-candidate-build-record.md).

## Cross-Reference Status and Next Branch (Task 5)

Conservative status:

- Tor bootstrap: **LIMITED OBSERVED** (`pass_limited_bootstrap_observed`)
- SOCKS readiness: **`pass_socks_ready`**
- CEF proxy readiness: **`pass_cef_proxy_ready`**
- Local app Tor-proxy smoke: **`pass_local_app_tor_proxy_smoke`**
- Packaging warnings: **PREPARED**
- Local RC build: **RECORDED** — `local_rc_build_created_blocked` ([private-alpha-local-release-candidate-build-record.md](private-alpha-local-release-candidate-build-record.md); artifact local-only/not committed)
- Release safety audit: **PREPARED** — `feature/private-alpha-release-safety-audit-batch` **completed**; see [private-alpha-release-safety-audit-batch.md](private-alpha-release-safety-audit-batch.md)
- Final release branding: **PENDING**
- External browsing/leak tests: **NOT RUN**
- Public release: **BLOCKED**
- Downloadable app/release: **BLOCKED until final release branding and release checks**
- Repo visibility: **PRIVATE**

**Next branch:** `feature/lethe-browser-release-branding-final-pass` — final app name/icon/logo, release notes wording, private-alpha warnings; no public release yet.

## Validation

```sh
./scripts/check-private-alpha-local-release-candidate-build-batch.sh
./scripts/check-private-alpha-local-release-candidate-build-record-template.sh
./scripts/ltor-prototype.sh private-alpha-local-release-candidate-build-batch-check
./scripts/ltor-prototype.sh private-alpha-local-release-candidate-build-record-template-check
./scripts/build-private-alpha-local-rc.sh --check-only
./scripts/build-private-alpha-local-rc.sh --plan
```

Do **not** run `--build` in CI. Do **not** upload, sign, notarize, or create GitHub release.

Upstream: [private-alpha-standalone-packaging-warning-batch.md](private-alpha-standalone-packaging-warning-batch.md), [private-alpha-packaging-checklist.md](private-alpha-packaging-checklist.md), [private-alpha-release-notes-template.md](private-alpha-release-notes-template.md), [lethe-browser-brand-assets.md](lethe-browser-brand-assets.md).
