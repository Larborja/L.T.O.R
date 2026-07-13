# L.T.O.R Private-Alpha Local Environment Setup Guide

L.T.O.R is an **experimental Tor-first privacy browser prototype** in **private alpha**. This document is a **private-alpha local environment setup guide only** — conservative documentation to help a developer prepare local prerequisites before the next manual validation attempt, based on findings in [private-alpha-manual-run-results.md](private-alpha-manual-run-results.md) and upstream scaffolds.

**This is not a public release.** **Public release remains not ready.** The app remains **experimental**. **Manual validation required**. It does not guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

This branch adds **local environment setup documentation and doc-checking only**. It does not create a public release, add signing, add notarization, add GitHub release automation, bundle Tor binaries, bundle CEF SDK files, add third-party binary downloads, download Tor or CEF, automate Tor launch, automate CEF launch, automate external browsing, automate leak checks, automate packaging distribution, fabricate successful local setup, or make public release claims.

**Passing env docs/checks does not mean the app is confirmed.** **No PASS or CONFIRMED result may be marked unless the developer actually performed and observed the setup step.** If setup evidence is absent, all real setup result fields must remain **NOT RUN**, **PENDING**, or **BLOCKED**.

## Status: Local Environment Setup Guide Only

| Aspect | Setup guide finding |
|--------|---------------------|
| Guide type | Local environment setup — **not public release** |
| Public release decision | **Not ready** — remains blocked |
| Purpose | Document how to prepare developer-supplied Tor and external CEF SDK prerequisites for the next manual validation attempt |
| Default setup posture | **NOT RUN** / **PENDING** — defaults to NOT RUN / PENDING unless real manual evidence exists |
| Runtime default | Inert; CI network-free and signing-free |
| Tor binary | Developer-supplied — **not bundled** |
| CEF SDK | External developer install — **not bundled** |
| Signing / notarization | **Not added** |
| GitHub release automation | **Not added** |
| Third-party binary downloads | **Not added** by this repository |
| External browsing | Gated and fail-closed by default |
| Clearnet fallback | Denied |
| Proxy bypass | Denied |
| Leak validation | Manual/out-of-band only |

## Scope

This guide documents **local environment prerequisites** for private-alpha manual validation on a developer machine. It builds on:

- [private-alpha-manual-run-results.md](private-alpha-manual-run-results.md)
- [private-alpha-manual-run-attempt.md](private-alpha-manual-run-attempt.md)
- [private-alpha-local-app-confirmation.md](private-alpha-local-app-confirmation.md)
- [private-alpha-local-package-runbook.md](private-alpha-local-package-runbook.md)
- [private-alpha-local-package-first-run-notes.md](private-alpha-local-package-first-run-notes.md)
- [private-alpha-local-package-validation-results.md](private-alpha-local-package-validation-results.md)
- [local-macos-alpha-package.md](local-macos-alpha-package.md)
- [local-alpha-runtime-validation.md](local-alpha-runtime-validation.md)
- [tor-runtime.md](tor-runtime.md)
- [cef-enforcement-plan.md](cef-enforcement-plan.md)

This guide does **not**:

- install Tor, download CEF, or vendor third-party binaries into the repository
- automate Tor launch, CEF launch, external browsing, leak checks, signing, notarization, packaging distribution, or publishing
- fabricate or invent setup success
- claim anonymity, production readiness, or high-risk browsing safety
- weaken existing CEF hardening scaffolds or default-deny runtime posture
- change the public release decision

## Previous Manual-Run Blockers

From [private-alpha-manual-run-results.md](private-alpha-manual-run-results.md) (2026-07-13):

| Blocker | Recorded status | Impact |
|---------|-----------------|--------|
| `tor` not on `PATH` | BLOCKED | Tor runtime manual steps cannot proceed |
| `LTOR_TOR_BINARY` unset | BLOCKED | No explicit Tor binary path configured |
| `LTOR_CEF_ROOT` unset | BLOCKED | CEF launcher/package manual steps cannot proceed |
| `build/local-macos-alpha-package/L.T.O.R.app` absent | NOT RUN | App build/open not performed |
| Local private-alpha app | NOT CONFIRMED | No real build/open evidence |
| Package `--check-only` / `--plan` | PASS | CI-safe only; does not prove app works |

The next manual validation attempt should address Tor and CEF environment setup **before** claiming any runtime or package manual step as PASS or CONFIRMED.

## Required Local Inputs

| Input | Status | Notes |
|-------|--------|-------|
| macOS developer machine | PENDING | Recommended for local `.app` workflows |
| Local repo checkout | PENDING | |
| Developer-supplied Tor binary | NOT RUN | Required for planned Tor runtime manual steps |
| External CEF SDK root | NOT RUN | Required for planned CEF/package manual steps |
| Runbook reviewed | NOT RUN | See [private-alpha-local-package-runbook.md](private-alpha-local-package-runbook.md) |
| Manual run results reviewed | NOT RUN | See [private-alpha-manual-run-results.md](private-alpha-manual-run-results.md) |
| Local app confirmation reviewed | NOT RUN | Default NOT CONFIRMED until evidence exists |

Do **not** store secrets, Tor control passwords, signing credentials, or machine-specific absolute paths in the repository.

## Developer-Supplied Tor Setup Notes

- Tor is **developer-supplied** and **not bundled** by this repository.
- The repository does **not** download or install Tor for you.
- Normal CI and default runtime do **not** launch Tor, connect to Tor, query the Tor control port, or probe SOCKS.
- Live Tor testing is **manual and opt-in only** on a developer machine.

### Option A — Tor on `PATH`

If Tor is already installed locally and available on `PATH`:

```sh
which tor
tor --version
```

Record the result honestly. If `which tor` fails, Tor is **not** ready for manual runtime steps.

### Option B — `LTOR_TOR_BINARY`

If Tor is not on `PATH`, set `LTOR_TOR_BINARY` to point to a **developer-supplied local Tor binary** in your shell session (example placeholder only — use your actual local path):

```sh
export LTOR_TOR_BINARY="/path/to/your/local/tor"
test -x "$LTOR_TOR_BINARY" && "$LTOR_TOR_BINARY" --version
```

- Do **not** commit `LTOR_TOR_BINARY` values to the repository.
- Passing path detection labels does **not** prove correct bootstrap on every machine.
- See [tor-runtime.md](tor-runtime.md) for conservative Tor runtime documentation.

| Tor setup step | Default status |
|----------------|----------------|
| Tor located on `PATH` | NOT RUN |
| `LTOR_TOR_BINARY` configured | NOT RUN |
| Tor binary version verified manually | NOT RUN |
| Live Tor bootstrap attempted | NOT RUN |

## External CEF SDK Setup Notes

- CEF SDK is **external** and **not bundled** by this repository.
- The repository does **not** download or vendor CEF SDK files for you.
- Normal CI and default runtime do **not** launch CEF or apply live CEF proxy settings.
- Local CEF testing requires a developer-installed SDK **outside** the repo.
- Existing CEF hardening scaffolds remain **default-deny**; this guide does not weaken them.

### `LTOR_CEF_ROOT`

Set `LTOR_CEF_ROOT` to the **developer-supplied local CEF SDK root** in your shell session (example placeholder only — use your actual local path):

```sh
export LTOR_CEF_ROOT="/path/to/your/local/cef_binary_distribution"
test -d "$LTOR_CEF_ROOT"
```

Verify the SDK layout per `apps/desktop/cef/README.md` and [cef-local-build.md](cef-local-build.md). A valid macOS SDK typically includes framework or `Release/` layout plus `cmake/` and `libcef_dll/` directories.

- Do **not** commit `LTOR_CEF_ROOT` values to the repository.
- Do **not** add CEF binaries to Git.
- Passing CEF scaffold checks does **not** prove live proxy enforcement in all local setups.
- See [cef-enforcement-plan.md](cef-enforcement-plan.md) for CEF hardening posture.

| CEF setup step | Default status |
|----------------|----------------|
| External CEF SDK obtained locally (outside repo) | NOT RUN |
| `LTOR_CEF_ROOT` configured | NOT RUN |
| SDK layout verified manually | NOT RUN |
| CEF launcher path exercised | NOT RUN |

## Environment Variable Checklist

| Variable | Purpose | Default status | Notes |
|----------|---------|----------------|-------|
| `LTOR_TOR_BINARY` | Explicit path to developer-supplied Tor binary | NOT RUN | Use when Tor is not on `PATH` |
| `LTOR_CEF_ROOT` | Path to external CEF SDK root | NOT RUN | Required for local CEF launcher/package paths |
| `PATH` (with `tor`) | Implicit Tor discovery | NOT RUN | Alternative to `LTOR_TOR_BINARY` |

Optional opt-in variables for **manual** runtime testing only (do not set in CI):

| Variable | Purpose | Default |
|----------|---------|---------|
| `LTOR_RUN_TOR_RUNTIME_TESTS` | Opt-in Tor runtime test gate | unset / blocked in CI |
| `LTOR_ENABLE_LOCAL_CEF` | Opt-in local CEF build gate | unset / off in CI |

Record each variable as **NOT RUN**, **PENDING**, **PASS**, **FAIL**, or **BLOCKED** only after you actually verify it on your machine.

## Verification Commands for Local Developer Use

These commands help a developer **inspect** local prerequisites. They are **manual developer checks** — not automated proof of app confirmation.

### CI-safe doc/scaffold checks (no Tor, no CEF, no network)

```sh
cd "/Users/larborja/Documents/LTOR/ltor-browser-code"

./scripts/ltor-prototype.sh private-alpha-local-env-setup-guide-check
./scripts/ltor-prototype.sh private-alpha-manual-run-results-check
./scripts/ltor-prototype.sh private-alpha-manual-run-attempt-check
./scripts/ltor-prototype.sh private-alpha-local-app-confirmation-check
./scripts/ltor-prototype.sh private-alpha-local-package-runbook-check
./scripts/check-cef-runtime-scaffold.sh
./scripts/check-local-alpha-runtime-validation.sh
```

### Local prerequisite inspection (developer machine; manual only)

```sh
# Tor — record honestly; do not fabricate PASS
which tor || echo "tor not on PATH"
: "${LTOR_TOR_BINARY:-}"; test -n "${LTOR_TOR_BINARY:-}" && test -x "$LTOR_TOR_BINARY" && echo "LTOR_TOR_BINARY is executable" || echo "LTOR_TOR_BINARY not set or not executable"

# CEF — record honestly; do not fabricate PASS
: "${LTOR_CEF_ROOT:-}"; test -n "${LTOR_CEF_ROOT:-}" && test -d "$LTOR_CEF_ROOT" && echo "LTOR_CEF_ROOT directory exists" || echo "LTOR_CEF_ROOT not set or missing"

# Package output — record honestly
test -d "build/local-macos-alpha-package/L.T.O.R.app" && echo "L.T.O.R.app present" || echo "L.T.O.R.app not built"
```

Do **not** treat these inspection commands as CI checks. Do **not** add them to default validation pipelines.

## What These Checks Do Not Prove

Passing env docs/checks or local prerequisite inspection does **not** prove:

| Claim | Status |
|-------|--------|
| Local private-alpha app confirmed | NOT CONFIRMED by default |
| Tor bootstrap succeeds on this machine | NOT RUN until manually observed |
| CEF launcher works with live proxy apply | NOT RUN until manually observed |
| External browsing gate behaves correctly | NOT RUN until manually observed |
| No network/DNS/IP/WebRTC leaks | BLOCKED — leak validation is manual/out-of-band |
| Anonymity or untraceability | BLOCKED — does not guarantee anonymity |
| Production readiness | BLOCKED — not production ready |
| High-risk browsing safety | BLOCKED — not intended for high-risk browsing |
| Public release readiness | BLOCKED — public release remains not ready |

## Stop / Fail-Closed Conditions

Stop and record **BLOCKED** or **FAIL** (do not claim PASS or CONFIRMED) when:

| Condition | Required response |
|-----------|-------------------|
| Developer-supplied Tor missing when Tor steps are planned | Mark Tor runtime **BLOCKED**; do not claim bootstrap success |
| External CEF SDK missing when CEF steps are planned | Mark CEF/package run **BLOCKED**; do not claim launcher success |
| `LTOR_CEF_ROOT` points to invalid or incomplete SDK layout | Mark CEF setup **FAIL** or **BLOCKED** |
| `LTOR_TOR_BINARY` points to missing or non-executable file | Mark Tor setup **FAIL** or **BLOCKED** |
| Attempting to download or vendor Tor/CEF into the repository | **Stop** — not allowed on this branch |
| Attempting signing, notarization, or GitHub release automation | **Stop** — not allowed |
| Attempting automated network/DNS/IP/WebRTC/leak tests in CI/default runtime | **Stop** — not allowed |
| Attempting live CEF proxy apply or external browsing unlock by default | **Stop** — gated and fail-closed |
| Attempting direct clearnet fallback or proxy bypass | **Stop** — denied |
| No real build/open evidence exists | Keep local app **NOT CONFIRMED** |

## Result Recording Guidance

Record setup results honestly in the next validation branch. Use only statuses you can defend with manual evidence:

| Status | When to use |
|--------|-------------|
| PASS | Step actually performed and observed successfully |
| FAIL | Step attempted and observed failure |
| NOT RUN | Step not attempted |
| BLOCKED | Prerequisite missing or policy forbids the step |
| NEEDS REVIEW | Ambiguous outcome requiring human review |
| PENDING | Planned but not yet attempted |
| CONFIRMED | App actually built/opened with required manual observations recorded |
| NOT CONFIRMED | Default until real build/open evidence exists |

**Defaults for this guide:** all real-world setup result fields remain **NOT RUN** or **PENDING** until the developer supplies actual manual evidence on a follow-up branch.

Likely recording target: `feature/private-alpha-local-env-validation-results`

## Next Manual Validation Attempt

After completing local environment setup on your machine (outside this repository's automation):

1. Verify Tor availability (`PATH` or `LTOR_TOR_BINARY`) and record honestly
2. Verify `LTOR_CEF_ROOT` SDK layout and record honestly
3. Re-run CI-safe upstream checks from [private-alpha-local-package-runbook.md](private-alpha-local-package-runbook.md)
4. Review `./scripts/build-local-macos-alpha-package.sh --plan` before any opt-in `--build-app`
5. Only then attempt opt-in local build/open per the runbook
6. Record results on `feature/private-alpha-local-env-validation-results` — do not fabricate PASS or CONFIRMED

## Public Release Remains Blocked

Public release remains **not ready**. Distribution blockers still apply. Completing local environment setup documentation does **not** change the public release decision. Signing, notarization, GitHub release automation, and packaging distribution remain out of scope.

Recorded env validation: [private-alpha-local-env-validation-results.md](private-alpha-local-env-validation-results.md) (2026-07-13 — Tor/CEF still BLOCKED; env NOT READY; public release not ready).

CEF env wire-up: [private-alpha-local-cef-env-wire-up.md](private-alpha-local-cef-env-wire-up.md) (2026-07-13 — `LTOR_CEF_ROOT` still BLOCKED; public release not ready).

Tor env wire-up: [private-alpha-local-tor-env-wire-up.md](private-alpha-local-tor-env-wire-up.md) (2026-07-13 — `tor`/`LTOR_TOR_BINARY` still BLOCKED; public release not ready).

Local env recheck: [private-alpha-local-env-recheck.md](private-alpha-local-env-recheck.md) (2026-07-13 — Tor/CEF still BLOCKED; env NOT READY; app NOT CONFIRMED; public release not ready).

Blocker-resolution plan: [private-alpha-local-env-blocker-resolution-plan.md](private-alpha-local-env-blocker-resolution-plan.md) (doc-check only; ordered CEF/Tor prerequisite resolution; public release not ready).

Blocker follow-up: [private-alpha-local-env-blocker-follow-up.md](private-alpha-local-env-blocker-follow-up.md) (2026-07-13 — no blockers resolved; env NOT READY; app-run retry blocked).

Prerequisite install notes: [private-alpha-local-prereq-install-notes.md](private-alpha-local-prereq-install-notes.md) (doc-check only; developer-supplied Tor/CEF setup outside repo).

Prerequisite blocked record: [private-alpha-local-prereq-blocked-record.md](private-alpha-local-prereq-blocked-record.md) (2026-07-13 — prerequisites still BLOCKED; env NOT READY; app-run retry blocked).

Prerequisite local setup guide: [private-alpha-local-prereq-local-setup-guide.md](private-alpha-local-prereq-local-setup-guide.md) (doc-check only; manual Tor/CEF configuration outside repo; public release not ready).

Prerequisite setup status record: [private-alpha-local-prereq-setup-status-record.md](private-alpha-local-prereq-setup-status-record.md) (2026-07-13 — prerequisites still BLOCKED; env NOT READY; app-run retry blocked).
Prerequisite action status record: [private-alpha-local-prereq-action-status-record.md](private-alpha-local-prereq-action-status-record.md) (2026-07-13 — prerequisites still BLOCKED; env NOT READY; app-run retry blocked).
Prerequisite recheck record: [private-alpha-local-prereq-recheck.md](private-alpha-local-prereq-recheck.md) (2026-07-13 — Tor/CEF PASS; env READY for retry planning; app NOT CONFIRMED; public release not ready).
Prerequisite final blocked summary: [private-alpha-local-prereq-final-blocked-summary.md](private-alpha-local-prereq-final-blocked-summary.md) (2026-07-13 — prerequisites still BLOCKED; env NOT READY; app-run retry blocked; pause app-run work).
Prerequisite manual action checklist: [private-alpha-local-prereq-manual-action-checklist.md](private-alpha-local-prereq-manual-action-checklist.md) (doc-check only; manual Tor/CEF actions outside repo; public release not ready).


## Next Recommended Branch

Likely next branch: `feature/private-alpha-local-tor-env-wire-up`

## CI-Safe Doc Check

```sh
./scripts/ltor-prototype.sh private-alpha-local-env-setup-guide-check
```

Validated by `./scripts/check-private-alpha-local-env-setup-guide.sh` (doc-check only; no Tor, CEF, network, signing, notarization, packaging, publishing, downloading, or release actions).
