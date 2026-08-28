# Lethe Browser Private-Alpha Standalone Packaging Warning Batch

Lethe Browser: Cross the river of forgetfulness. Leave no digital tracks behind.

Lethe Browser is an **experimental Tor-first privacy browser prototype** in **private alpha** (formerly L.T.O.R). This document prepares the **private-alpha standalone packaging and warning path** after `pass_local_app_tor_proxy_smoke`. It is **docs/check-only** and **does not publish, sign, notarize, upload, or create a GitHub release**. The repo remains **private**.

**This is not a public release.** **Public release remains not ready.** The app remains **experimental**. **Manual validation required**. It does not guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

**Passing this document's check does not mean the package is safe, browsing works, or traffic is routed through Tor. Repo remains private. Downloadable app/release remains blocked until local release-candidate build and release safety audit pass.**

## Status: Packaging-Warning Batch PREPARED — No Packaging, No Release; BLOCKED

| Aspect | Finding |
|--------|---------|
| Document type | Private-alpha standalone packaging warning batch — **not public release** |
| Recording date | 2026-07-14 |
| Branch | `feature/private-alpha-standalone-packaging-warning-batch` |
| Commit SHA (at recording) | `34f1d0b` (from latest `main` — smoke-fix `pass_local_app_tor_proxy_smoke`) |
| Change type | **Docs/check-only** — warnings, checklist, release-notes template, guardrails; no packaging artifact |
| Previous smoke record | `feature/private-alpha-local-app-tor-proxy-smoke-fix` — `pass_local_app_tor_proxy_smoke` verified from [private-alpha-local-app-tor-proxy-smoke-record.md](private-alpha-local-app-tor-proxy-smoke-record.md) |
| Tor bootstrap previous | **LIMITED OBSERVED** — `pass_limited_bootstrap_observed` |
| SOCKS readiness previous | **`pass_socks_ready`** |
| CEF proxy readiness previous | **`pass_cef_proxy_ready`** |
| Local app smoke previous | **`pass_local_app_tor_proxy_smoke`** — `cef_app_launched: true`, `local_start_page_loaded: true` |
| Packaging warning batch | **PREPARED** — warnings present, checklist/template present, no artifact |
| Warning text present | **YES** — see `## Private-Alpha Warning` |
| Packaging artifact created | **NO** — **no packaging/release artifact was created** (unless safe local dry-run) |
| Signing/notarization | **NO** — **no signing/notarization yet** |
| GitHub release | **NO** — **no GitHub release yet** |
| Public repo visibility | **private** — repo remains **private** |
| External browsing/leak tests | **NOT RUN** |
| Direct clearnet fallback | **DISABLED** |
| Proxy bypass | **DISABLED** |
| Control port | **NOT USED** |
| Public release | **BLOCKED** |
| Downloadable app/release | **BLOCKED until final release branding and release checks** |
| Repo visibility | **private** — repo remains **private** |

**Tor bootstrap, SOCKS readiness, CEF proxy readiness, and local app smoke have been staged/recorded, but that is not an anonymity guarantee. Packaging-warning batch is PREPARED. No packaging/release artifact was created. Signing/notarization not added. GitHub release not created. Repo remains private. External browsing/leak tests remain NOT RUN. Control port remains NOT USED. Direct clearnet fallback remains DISABLED. Proxy bypass remains DISABLED. Public release remains BLOCKED. Downloadable app/release remains BLOCKED until local release-candidate build and release safety audit pass.**

## Private-Alpha Warning

> **Lethe Browser Private Alpha — Local Testing Only**
>
> Lethe Browser is a **private-alpha prototype** for **local testing only**.
> It is **not production-ready**.
> It **does not guarantee anonymity**.
> It is **not leak-proof**.
> It is **not intended for high-risk browsing**.
> External browsing and leak tests have **not been run** on this batch.
> The Tor bootstrap (`pass_limited_bootstrap_observed`), SOCKS readiness (`pass_socks_ready`), CEF proxy readiness (`pass_cef_proxy_ready`), and local app smoke (`pass_local_app_tor_proxy_smoke`) have been **staged/recorded locally**, but that is **not an anonymity guarantee**, **not a leak-proof claim**, and **not a safety guarantee**.
> Do **not** use this build to browse external websites with sensitive or high-risk content.
> Do **not** rely on it to hide your network activity from adversaries.
> **Public release is BLOCKED.** **Downloadable app/release is BLOCKED until local release-candidate build and release safety audit pass.** **Repo remains private.**
> **Do not package, sign, notarize, upload, or create a GitHub release from this batch.**
> For local validation only: follow `docs/private-alpha-local-app-tor-proxy-smoke-record.md` and `docs/private-alpha-packaging-checklist.md`.

Conservative wording only. Do not add marketing claims. Do not claim “secure,” “anonymous,” “untraceable,” “leak-proof,” “production ready,” or “safe for high-risk browsing.”

## What This Batch Does and Does NOT Do

**Does:**

- Prepares warning text and checklist for future local packaging
- Documents that `pass_limited_bootstrap_observed` + `pass_socks_ready` + `pass_cef_proxy_ready` + `pass_local_app_tor_proxy_smoke` are satisfied
- Keeps Lethe Browser branding assets present (`assets/brand/`)
- Keeps warning text present in docs
- Keeps `GATED`/`DISABLED`/`BLOCKED`/`private` invariants

**Does NOT:**

- Create a distributable release artifact (zip/dmg/app) as a public artifact
- Sign or notarize any binary
- Upload to GitHub Releases
- Change repo visibility to public
- Bundle Tor binary as a source-controlled asset (unless a later explicit bundling policy branch approves it)
- Bundle CEF SDK files beyond what the local app build process requires for private local validation (`third_party_local/cef` remains local-only, not committed)
- Download CEF/Tor
- Modify macOS permissions, bypass Gatekeeper, or use Keychain automation
- Integrate CyberHealthScore/LetheSec UI
- Run external browsing or leak tests

## Packaging Checklist and Release-Notes Template (Task 2)

See:

- `docs/private-alpha-packaging-checklist.md` — requires `pass_limited_bootstrap_observed`, `pass_socks_ready`, `pass_cef_proxy_ready`, `pass_local_app_tor_proxy_smoke`, Lethe Browser branding assets present, warning text present, no external browsing/anonymity/leak claims, no direct clearnet fallback, no proxy bypass, no Tor control-port dependency, no Keychain dependency introduced by Lethe code, no bundled Tor binary (unless later policy approves), no bundled CEF SDK files beyond local build, no signing/notarization yet, no GitHub release yet, no public visibility yet.
- `docs/private-alpha-release-notes-template.md` — sections: Private-alpha warning, What works, What is not validated, Known limitations, Safety boundaries, How to run locally, What not to use it for, Current status, Next validation steps.

## Packaging Guard / Check Script (Task 3)

CI-safe check:

- `scripts/check-private-alpha-standalone-packaging-warning-batch.sh` — verifies warning doc exists, packaging checklist exists, release notes template exists, required conservative warning phrases exist, required readiness records exist, `BLOCKED`/`private` remain, no production/anonymity/leak-proof claims in new docs, no GitHub release instructions as current action, no signing/notarization automation, no `osascript`/AppleScript/System Events/Accessibility/Keychain/lldb, no CyberHealthScore/LetheSec, internal `ltor` allowed.

Prototype command:

- `./scripts/ltor-prototype.sh private-alpha-standalone-packaging-warning-batch-check`

## Optional Local-Only Dry-Run Packaging Plan (Task 4)

Inspected:

- `scripts/` — `check-private-alpha-standalone-packaging-warning-batch.sh` will be the primary guard; no existing safe dry-run packaging artifact creation was found that is appropriate for this batch.
- `.github/workflows/` — `ci.yml` runs `check-ui.sh`, `check-rust.sh`, `check-native-placeholder.sh`; no packaging/signing/upload.
- `apps/desktop/cef` — `CMakeLists.txt` builds `ltor-cef-runtime` with `LTOR_ENABLE_LOCAL_CEF=ON` + `LTOR_CEF_ROOT`; no packaging.
- `apps/desktop/native` — `CMakeLists.txt` placeholder `ltor-desktop`; no packaging.
- `crates/ltor-native-bridge` — generates `policy_summary.json` etc.; no packaging.
- `README` packaging/build sections — describe `build/private-alpha-release/LTOR-macOS-private-alpha-unsigned.zip` as *manual* private GitHub pre-release upload only, not CI.

**Decision:** No new safe local-only dry-run packaging command is added on this branch beyond the warning/check docs. Packaging remains **not ready**; release remains **blocked**. If a small safe dry-run check is useful later, it could be `scripts/check-private-alpha-local-packaging-prerequisites.sh` (checks local prerequisites and docs, does not create distributable release artifacts), with prototype `private-alpha-local-packaging-prerequisites-check`, but it is **not added on this branch** to keep scope minimal. What is missing for packaging: local release-candidate build and release safety audit must still pass before any downloadable app/release.

## Cross-Reference Status and Next Branch (Task 5)

Update conservative cross-references:

- `README.md` — adds Lethe Browser packaging-warning batch + checklist/template bullets and checks
- `docs/alpha-hardening-checklist.md` — adds row for `feature/private-alpha-standalone-packaging-warning-batch`
- `docs/tor-runtime.md` — adds packaging-warning batch paragraph + checks
- `docs/local-alpha-runtime-validation.md` — notes packaging-warning batch `PREPARED`, `BLOCKED`
- `docs/lethe-browser-brand-assets.md` — notes Lethe Browser branding assets present, no Tor/SOCKS/CEF/proxy change
- Any release/prep docs that already exist — remain `BLOCKED`

Docs must clearly state:

- Tor bootstrap: **LIMITED OBSERVED** (`pass_limited_bootstrap_observed`)
- SOCKS readiness: **`pass_socks_ready`**
- CEF proxy readiness: **`pass_cef_proxy_ready`**
- Local app Tor-proxy smoke: **`pass_local_app_tor_proxy_smoke`**
- Packaging-warning batch: **PREPARED** (warnings present, no artifact)
- Local RC build path: **RECORDED** — `local_rc_build_created_blocked` ([private-alpha-local-release-candidate-build-record.md](private-alpha-local-release-candidate-build-record.md); artifact local-only/gitignored/not committed)
- Release safety audit: **PREPARED** (see [private-alpha-release-safety-audit-batch.md](private-alpha-release-safety-audit-batch.md))
- Final release branding: **PENDING**
- External browsing/leak tests: **NOT RUN**
- Public release: **BLOCKED**
- Downloadable app/release: **BLOCKED until final release branding and release checks**
- Repo visibility: **PRIVATE**

Define the next branch as:

- `feature/private-alpha-local-release-candidate-build-batch` — **completed**; see [private-alpha-local-release-candidate-build-batch.md](private-alpha-local-release-candidate-build-batch.md)
- `feature/private-alpha-release-safety-audit-batch` — **completed**; see [private-alpha-release-safety-audit-batch.md](private-alpha-release-safety-audit-batch.md)
- `feature/private-alpha-local-release-candidate-build-record` — **completed**; see [private-alpha-local-release-candidate-build-record.md](private-alpha-local-release-candidate-build-record.md)

Then:

- `feature/lethe-browser-release-branding-final-pass`

but only after this packaging-warning branch passes (all checks `OK`, `BLOCKED`/`private` preserved, no new claims).

## Strict Safety

This branch must not:

- browse external websites
- navigate to external URLs
- run IP/DNS/WebRTC/leak tests
- claim anonymity
- claim leak safety
- claim production readiness
- package/sign/notarize
- create a GitHub release
- upload assets
- change GitHub visibility
- integrate CyberHealthScore
- add LetheSec UI
- use Tor control port
- add direct clearnet fallback
- add proxy bypass
- weaken default-deny policy
- add telemetry
- add analytics
- add outbound commercial links
- ask for macOS permissions
- use AppleScript
- use osascript
- use System Events
- use Accessibility automation
- use GUI automation
- use Keychain automation
- use lldb
- read/write Keychain
- handle secrets/passwords/tokens
- download Tor
- download CEF
- bundle Tor binaries
- bundle CEF SDK files as source-controlled assets

## CI-Safe Doc Checks

```sh
./scripts/ltor-prototype.sh private-alpha-standalone-packaging-warning-batch-check
./scripts/check-private-alpha-standalone-packaging-warning-batch.sh
```

Validated by `./scripts/check-private-alpha-standalone-packaging-warning-batch.sh` (doc/check only; no packaging, no network).

Upstream: [private-alpha-local-app-tor-proxy-smoke-record.md](private-alpha-local-app-tor-proxy-smoke-record.md), [private-alpha-local-app-tor-proxy-smoke-batch.md](private-alpha-local-app-tor-proxy-smoke-batch.md), [private-alpha-cef-tor-proxy-readiness-record.md](private-alpha-cef-tor-proxy-readiness-record.md), and [tor-runtime.md](tor-runtime.md).
