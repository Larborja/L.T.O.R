# L.T.O.R Private-Alpha Local CEF Environment Wire-Up

L.T.O.R is an **experimental Tor-first privacy browser prototype** in **private alpha**. This document is a **private-alpha local CEF environment wire-up guide/checkpoint only** — conservative documentation and CI-safe checking so the next manual app run can use a **developer-supplied external CEF SDK** consistently through `LTOR_CEF_ROOT`, based on [private-alpha-local-env-validation-results.md](private-alpha-local-env-validation-results.md) and upstream scaffolds.

**This is not a public release.** **Public release remains not ready.** The app remains **experimental**. **Manual validation required**. It does not guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

This branch adds **local CEF environment wire-up documentation and CI-safe checking only**. It does not create a public release, add signing, add notarization, add GitHub release automation, bundle CEF SDK files, add CEF SDK files to Git, download CEF, add third-party binary downloads, launch CEF, open the app, automate Tor launch, automate external browsing, automate leak checks, automate packaging distribution, fabricate successful CEF setup, or make public release claims.

**Passing CEF env docs/checks does not mean the app is confirmed.** **No PASS or CONFIRMED result may be marked unless the developer actually verified and observed the CEF setup step.** If setup evidence is absent, all real CEF wire-up result fields must remain **NOT RUN**, **PENDING**, or **BLOCKED**.

## Status: Local CEF Environment Wire-Up Only

| Aspect | Wire-up finding |
|--------|-----------------|
| Checkpoint type | Local CEF environment wire-up — **not public release** |
| Public release decision | **Not ready** — remains blocked |
| Purpose | Document and CI-safe-check `LTOR_CEF_ROOT` wiring for developer-supplied external CEF SDK |
| Default wire-up posture | **NOT RUN** / **PENDING** — defaults to NOT RUN / PENDING unless real manual evidence exists |
| Runtime default | Inert; CI network-free and signing-free |
| CEF SDK | Developer-supplied / **external** — **not bundled** |
| CEF SDK files in Git | **Not added** |
| CEF download by repository | **Not added** — no CEF download is added |
| Tor binary | Developer-supplied — **not bundled** (unchanged) |
| Signing / notarization | **Not added** |
| GitHub release automation | **Not added** |
| External browsing | Gated and fail-closed by default |
| Clearnet fallback | Denied |
| Proxy bypass | Denied |
| Leak validation | Manual/out-of-band only |
| Recorded `LTOR_CEF_ROOT` on developer machine (2026-07-13) | **BLOCKED** — unset |

## Scope

This checkpoint documents **local CEF environment wire-up** for private-alpha manual validation. It builds on:

- [private-alpha-local-env-validation-results.md](private-alpha-local-env-validation-results.md)
- [private-alpha-local-env-setup-guide.md](private-alpha-local-env-setup-guide.md)
- [private-alpha-manual-run-results.md](private-alpha-manual-run-results.md)
- [private-alpha-local-package-runbook.md](private-alpha-local-package-runbook.md)
- [local-macos-alpha-package.md](local-macos-alpha-package.md)
- [local-alpha-runtime-validation.md](local-alpha-runtime-validation.md)
- [cef-enforcement-plan.md](cef-enforcement-plan.md)
- `apps/desktop/cef/README.md`
- `docs/cef-local-build.md`

This checkpoint does **not**:

- download, bundle, or vendor CEF SDK files into the repository
- launch CEF, open the app, or apply live CEF proxy settings
- automate Tor launch, external browsing, leak checks, signing, notarization, packaging distribution, or publishing
- treat prior `build/` artifacts as current alpha-package PASS without current validation
- fabricate CEF setup PASS or CONFIRMED results
- weaken existing CEF hardening scaffolds
- change the public release decision

## Previous CEF Blocker

From [private-alpha-local-env-validation-results.md](private-alpha-local-env-validation-results.md) (2026-07-13):

| Blocker | Prior status | Wire-up session finding |
|---------|--------------|-------------------------|
| `LTOR_CEF_ROOT` unset | BLOCKED | **Still BLOCKED** — not set in shell session |
| CEF SDK directory exists | BLOCKED | Cannot verify — `LTOR_CEF_ROOT` unset |
| macOS CEF framework present | NOT RUN | Cannot verify without configured root |
| CEF launcher path exercised | NOT RUN | CEF env not wired — cannot attempt |
| Prior `build/local-cef-attempt-window/L.T.O.R CEF Dev.app` | NEEDS REVIEW | Not treated as current alpha-package PASS |
| Local private-alpha app | NOT CONFIRMED | **Still NOT CONFIRMED** |

## Required External CEF SDK Input

| Input | Status | Notes |
|-------|--------|-------|
| Developer-supplied external CEF SDK (outside repo) | NOT RUN | Must be obtained locally by developer — repository does not download |
| `LTOR_CEF_ROOT` pointing to SDK root | BLOCKED | Not set on recorded machine session |
| SDK layout verified manually | NOT RUN | |
| `LTOR_ENABLE_LOCAL_CEF` understood (opt-in local build) | PENDING | Off in CI; manual opt-in only |
| Runbook reviewed | NOT RUN | See [private-alpha-local-package-runbook.md](private-alpha-local-package-runbook.md) |

Do **not** commit `LTOR_CEF_ROOT` values, CEF binaries, or secrets to the repository.

## `LTOR_CEF_ROOT` Expectations

`LTOR_CEF_ROOT` must point to the **external CEF SDK root** — the top-level directory of an unpacked CEF binary distribution (example placeholder only):

```sh
export LTOR_CEF_ROOT="/path/to/your/local/cef_binary_distribution"
```

Conservative expectations:

| Expectation | Notes |
|-------------|-------|
| Path is outside Git | Do not vendor SDK under tracked paths |
| Path is absolute or resolvable in developer shell | Do not commit machine-specific paths |
| Path remains valid across manual validation sessions | Re-verify before each run |
| Passing path existence checks does not launch CEF | Diagnostics only |
| Passing wire-up docs/checks does not confirm the app | Manual build/open still required |

## Expected macOS CEF SDK Layout

A valid macOS CEF binary distribution typically includes (conservative checklist — exact layout varies by CEF version):

| Path (relative to `LTOR_CEF_ROOT`) | Purpose | Verified this session |
|------------------------------------|---------|----------------------|
| `include/` | CEF headers | NOT RUN |
| `libcef_dll/` | Wrapper sources | NOT RUN |
| `cmake/` or `CMakeLists.txt` | CMake integration | NOT RUN |
| `Release/Chromium Embedded Framework.framework/` | macOS framework binary | NOT RUN |

Manual framework discovery (developer machine only — does not launch CEF):

```sh
find "${LTOR_CEF_ROOT:-.}" -maxdepth 3 -name "Chromium Embedded Framework.framework" -print
```

See `docs/cef-local-build.md` and `./scripts/check-cef-local.sh` for additional local layout notes. Those scripts are **optional** and **not part of CI**.

## CI-Safe Verification Checks

Default validation is **doc-check only**. CI does **not** require `LTOR_CEF_ROOT` to be set.

```sh
cd "/Users/larborja/Documents/LTOR/ltor-browser-code"

./scripts/check-private-alpha-local-cef-env-wire-up.sh
./scripts/ltor-prototype.sh private-alpha-local-cef-env-wire-up-check
./scripts/check-cef-runtime-scaffold.sh
./scripts/check-private-alpha-local-env-validation-results.sh
./scripts/ltor-prototype.sh private-alpha-local-env-validation-results-check
./scripts/check-private-alpha-local-env-setup-guide.sh
./scripts/ltor-prototype.sh private-alpha-local-env-setup-guide-check
```

CI-safe wire-up checks verify:

| Check | CI behavior |
|-------|-------------|
| Wire-up doc exists with conservative wording | Required — PASS/FAIL doc-check |
| `LTOR_CEF_ROOT` documented | Required |
| No CEF SDK files added as tracked Git files | Required |
| No download/fetch/sign/notarize/publish in wire-up check script | Required |
| `LTOR_CEF_ROOT` set in CI environment | **Not required** — unset is OK |
| CEF launch / app open | **Not performed** |
| Network tests | **Not performed** |

Optional local diagnostics (developer machine only; non-failing in default CI):

```sh
./scripts/check-private-alpha-local-cef-env-wire-up.sh --local-diagnostics
```

When `LTOR_CEF_ROOT` is set locally, `--local-diagnostics` prints diagnostics-only status (path exists, framework search). It does **not** launch CEF, open the app, or make network calls. Unset `LTOR_CEF_ROOT` prints **BLOCKED** and exits successfully.

## Developer-Only Manual Verification Commands

Record results honestly. Do **not** fabricate PASS.

```sh
# CEF root — record honestly
printf '%s\n' "${LTOR_CEF_ROOT:-}"
test -n "${LTOR_CEF_ROOT:-}" && test -d "${LTOR_CEF_ROOT}" && echo "LTOR_CEF_ROOT directory exists" || echo "LTOR_CEF_ROOT not set or missing"

# macOS framework discovery — diagnostics only; does not launch CEF
find "${LTOR_CEF_ROOT:-.}" -maxdepth 3 -name "Chromium Embedded Framework.framework" -print

# Package artifact scan — prior artifacts are NEEDS REVIEW only
find . -maxdepth 5 \( -name "*.app" -o -name "*.dmg" -o -name "*.pkg" -o -name "*.zip" \) -print
```

| Manual step | Default status |
|-------------|----------------|
| `LTOR_CEF_ROOT` configured | NOT RUN |
| SDK directory exists | NOT RUN |
| Framework path found | NOT RUN |
| SDK layout verified | NOT RUN |
| CEF launcher exercised | NOT RUN |
| Alpha-package `L.T.O.R.app` built/opened | NOT RUN |

## What These Checks Do Not Prove

| Claim | Status |
|-------|--------|
| Local private-alpha app confirmed | NOT CONFIRMED by default |
| CEF launcher works with live proxy apply | NOT RUN until manually observed |
| External browsing gate behaves correctly | NOT RUN until manually observed |
| No network/DNS/IP/WebRTC leaks | BLOCKED — leak validation is manual/out-of-band |
| Anonymity or untraceability | BLOCKED — does not guarantee anonymity |
| Production readiness | BLOCKED — not production ready |
| High-risk browsing safety | BLOCKED — not intended for high-risk browsing |
| Public release readiness | BLOCKED — public release remains not ready |
| Prior `build/` artifacts prove current readiness | BLOCKED — NEEDS REVIEW only |

## Stop / Fail-Closed Conditions

Stop and record **BLOCKED** or **FAIL** (do not claim PASS or CONFIRMED) when:

| Condition | Required response |
|-----------|-------------------|
| `LTOR_CEF_ROOT` unset when CEF steps are planned | Mark CEF wire-up **BLOCKED** |
| `LTOR_CEF_ROOT` points to missing directory | Mark CEF wire-up **FAIL** or **BLOCKED** |
| Framework/layout incomplete for macOS | Mark SDK layout **FAIL** or **NEEDS REVIEW** |
| Attempting to download or vendor CEF into repository | **Stop** — not allowed |
| Attempting CEF launch or app open from CI/default check | **Stop** — not allowed |
| Attempting live CEF proxy apply or external browsing unlock | **Stop** — gated and fail-closed |
| Attempting direct clearnet fallback or proxy bypass | **Stop** — denied |
| Treating prior `build/` artifacts as current alpha-package PASS | **Stop** — record NEEDS REVIEW only |
| No real build/open evidence | Keep local app **NOT CONFIRMED** |

## Result Recording Guidance

Use only statuses defensible with manual evidence:

| Status | When to use |
|--------|-------------|
| PASS | Step actually performed and observed successfully |
| FAIL | Step attempted and observed failure |
| NOT RUN | Step not attempted |
| BLOCKED | Prerequisite missing or policy forbids the step |
| NEEDS REVIEW | Ambiguous outcome requiring human review |
| PENDING | Planned but not yet attempted |
| CONFIRMED | App actually built/opened with required manual observations |
| NOT CONFIRMED | Default until real build/open evidence exists |

**Defaults for this checkpoint:** all real-world CEF wire-up result fields remain **NOT RUN** or **PENDING** unless the developer supplies actual manual evidence. **Defaults to NOT RUN / PENDING unless real manual evidence exists.**

## Next Manual Validation Attempt

After configuring `LTOR_CEF_ROOT` on your machine (outside repository automation):

1. Set `LTOR_CEF_ROOT` to your external SDK root (do not commit the path)
2. Run developer-only manual verification commands above and record honestly
3. Optionally run `./scripts/check-private-alpha-local-cef-env-wire-up.sh --local-diagnostics`
4. Re-run CI-safe upstream checks from [private-alpha-local-package-runbook.md](private-alpha-local-package-runbook.md)
5. Review `./scripts/build-local-macos-alpha-package.sh --plan` before opt-in `--build-app`
6. Only then attempt opt-in local build/open — do not fabricate PASS or CONFIRMED

Tor wire-up remains a separate blocker — see [private-alpha-local-tor-env-wire-up.md](private-alpha-local-tor-env-wire-up.md).

Recorded Tor wire-up: [private-alpha-local-tor-env-wire-up.md](private-alpha-local-tor-env-wire-up.md) (2026-07-13 — `tor`/`LTOR_TOR_BINARY` still BLOCKED; public release not ready).

Local env recheck: [private-alpha-local-env-recheck.md](private-alpha-local-env-recheck.md) (2026-07-13 — Tor/CEF still BLOCKED; env NOT READY; app NOT CONFIRMED; public release not ready).

Blocker-resolution plan: [private-alpha-local-env-blocker-resolution-plan.md](private-alpha-local-env-blocker-resolution-plan.md) (doc-check only; ordered CEF/Tor prerequisite resolution; public release not ready).

Blocker follow-up: [private-alpha-local-env-blocker-follow-up.md](private-alpha-local-env-blocker-follow-up.md) (2026-07-13 — no blockers resolved; env NOT READY; app-run retry blocked).

Prerequisite install notes: [private-alpha-local-prereq-install-notes.md](private-alpha-local-prereq-install-notes.md) (doc-check only; developer-supplied Tor/CEF setup outside repo).

Prerequisite blocked record: [private-alpha-local-prereq-blocked-record.md](private-alpha-local-prereq-blocked-record.md) (2026-07-13 — prerequisites still BLOCKED; env NOT READY; app-run retry blocked).

Prerequisite local setup guide: [private-alpha-local-prereq-local-setup-guide.md](private-alpha-local-prereq-local-setup-guide.md) (doc-check only; manual Tor/CEF configuration outside repo; public release not ready).

Prerequisite setup status record: [private-alpha-local-prereq-setup-status-record.md](private-alpha-local-prereq-setup-status-record.md) (2026-07-13 — prerequisites still BLOCKED; env NOT READY; app-run retry blocked).
Prerequisite action status record: [private-alpha-local-prereq-action-status-record.md](private-alpha-local-prereq-action-status-record.md) (2026-07-13 — prerequisites still BLOCKED; env NOT READY; app-run retry blocked).
Prerequisite recheck record: [private-alpha-local-prereq-recheck.md](private-alpha-local-prereq-recheck.md) (2026-07-13 — Tor/CEF PASS; env READY for retry planning; app NOT CONFIRMED; public release not ready).
App-run retry record: [private-alpha-local-app-run-retry.md](private-alpha-local-app-run-retry.md) (2026-07-13 — app run ATTEMPTED; Keychain prompt DENIED; app closed on its own; CEF proxy apply NOT PERFORMED; app NOT CONFIRMED; public release not ready).
Prerequisite final blocked summary: [private-alpha-local-prereq-final-blocked-summary.md](private-alpha-local-prereq-final-blocked-summary.md) (2026-07-13 — prerequisites still BLOCKED; env NOT READY; app-run retry blocked; pause app-run work).
Prerequisite manual action checklist: [private-alpha-local-prereq-manual-action-checklist.md](private-alpha-local-prereq-manual-action-checklist.md) (doc-check only; manual Tor/CEF actions outside repo; public release not ready).


## Public Release Remains Blocked

Public release remains **not ready**. Distribution blockers still apply. CEF environment wire-up documentation does **not** change the public release decision.

## Next Recommended Branch

If prerequisites are configured locally:

Likely next branch: `feature/private-alpha-app-run-retry`

If prerequisites remain blocked and additional manual action guidance is needed:

Pause app-run work and continue non-runtime scaffolding (or `feature/private-alpha-local-prereq-recheck` if prerequisites configured)

## CI-Safe Doc Check

```sh
./scripts/ltor-prototype.sh private-alpha-local-cef-env-wire-up-check
```

Validated by `./scripts/check-private-alpha-local-cef-env-wire-up.sh` (doc-check only by default; optional `--local-diagnostics` is non-failing; no CEF launch, Tor launch, network, signing, notarization, packaging, publishing, downloading, or release actions).
