# L.T.O.R Private-Alpha Manual Run Attempt

L.T.O.R is an **experimental Tor-first privacy browser prototype** in **private alpha**. This document provides a **private-alpha manual run attempt checkpoint only** — a safe checklist for the developer's first real local app run attempt after reviewing [private-alpha-local-app-confirmation.md](private-alpha-local-app-confirmation.md), [private-alpha-local-package-runbook.md](private-alpha-local-package-runbook.md), and upstream validation scaffolds.

**This is not a public release.** **Public release remains not ready.** The app remains **experimental**. **Manual validation required**. It does not guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

This branch adds **manual run attempt documentation and doc-checking only**. It does not create a public release, add signing, add notarization, add GitHub release automation, bundle Tor binaries, bundle CEF SDK files, add third-party binary downloads, automate Tor launch, automate CEF launch, automate external browsing, automate leak checks, automate packaging distribution, fabricate successful local run results, or make public release claims.

**Passing doc checks does not mean the app was built or opened.** **No PASS or CONFIRMED result may be marked unless the manual step was actually performed and observed.** If manual run evidence is absent, all real run fields must remain **NOT RUN**, **PENDING**, or **BLOCKED**.

## Status: Manual Run Attempt Checkpoint Only

| Aspect | Manual run finding |
|--------|------------------|
| Checkpoint type | Manual run attempt — **not public release** |
| Public release decision | **Not ready** — remains blocked |
| Purpose | Prepare and record the first conservative real local app run attempt |
| Default run posture | **NOT RUN** / **PENDING** — defaults to NOT RUN / PENDING unless real manual evidence exists |
| Runtime default | Inert; CI network-free and signing-free |
| Tor binary | Developer-supplied — **not bundled** |
| CEF SDK | External developer install — **not bundled** |
| Signing / notarization | **Not added** |
| GitHub release automation | **Not added** |
| Third-party binary downloads | **Not added** |
| External browsing | Gated and fail-closed by default |
| Clearnet fallback | Denied |
| Proxy bypass | Denied |
| Distribution blockers | Still apply — see [private-alpha-distribution-blockers.md](private-alpha-distribution-blockers.md) |

## Scope

This checkpoint prepares and records a **manual local app run attempt** on a developer machine. It builds on:

- [private-alpha-local-package-runbook.md](private-alpha-local-package-runbook.md)
- [private-alpha-local-package-validation-results.md](private-alpha-local-package-validation-results.md)
- [private-alpha-local-package-first-run-notes.md](private-alpha-local-package-first-run-notes.md)
- [private-alpha-local-app-confirmation.md](private-alpha-local-app-confirmation.md)
- [local-macos-alpha-package.md](local-macos-alpha-package.md)
- [local-alpha-runtime-validation.md](local-alpha-runtime-validation.md)

This checkpoint does **not**:

- automate Tor launch, CEF launch, external browsing, leak checks, signing, notarization, packaging distribution, or publishing
- fabricate or invent run results
- claim anonymity, production readiness, or high-risk browsing safety
- change the public release decision

## Required Upstream Checks

Run CI-safe checks first (no Tor, no CEF, no network):

```sh
cd "/Users/larborja/Documents/LTOR/ltor-browser-code"

./scripts/ltor-prototype.sh private-alpha-tor-runtime-safety-review-check
./scripts/ltor-prototype.sh macos-private-alpha-tor-enabled-package-check
./scripts/ltor-prototype.sh private-alpha-local-package-manual-validation-check
./scripts/ltor-prototype.sh private-alpha-usage-docs-check
./scripts/ltor-prototype.sh private-alpha-release-readiness-review-check
./scripts/ltor-prototype.sh private-alpha-distribution-blockers-check
./scripts/ltor-prototype.sh private-alpha-final-review-notes-check
./scripts/ltor-prototype.sh private-alpha-local-package-runbook-check
./scripts/ltor-prototype.sh private-alpha-local-package-validation-results-check
./scripts/ltor-prototype.sh private-alpha-local-package-first-run-notes-check
./scripts/ltor-prototype.sh private-alpha-local-app-confirmation-check
./scripts/ltor-prototype.sh private-alpha-manual-run-attempt-check
```

Passing these checks means the **documentation and diagnostics chain is present and conservative**. It does **not** mean the app was built, opened, or manually run.

## Local Environment Prerequisites

| Requirement | Status | Notes |
|-------------|--------|-------|
| macOS developer machine | PENDING | Recommended for local `.app` workflows |
| Local repo checkout | PENDING | |
| Developer-supplied Tor (if planned) | NOT RUN | `LTOR_TOR_BINARY` or `PATH` |
| External CEF SDK (if planned) | NOT RUN | `LTOR_CEF_ROOT` |
| Runbook reviewed | NOT RUN | |
| Local app confirmation reviewed | NOT RUN | Default NOT CONFIRMED until evidence exists |
| Manual validation mindset | PENDING | Record pass/fail/not-run honestly |

Do **not** commit machine-specific private paths, secrets, or Tor control passwords.

## Required Local Inputs

| Input | Status | Notes |
|-------|--------|-------|
| Upstream scaffolds reviewed | NOT RUN | |
| Real manual run planned | PENDING | |
| Real manual run performed | **NOT RUN** | Default until developer performs run |
| Results to propagate upstream | PENDING | Update validation-results and first-run notes honestly |

## Manual Run Attempt Plan

Allowed statuses: **PASS**, **FAIL**, **NOT RUN**, **BLOCKED**, **NEEDS REVIEW**, **PENDING**, **CONFIRMED**, **NOT CONFIRMED**.

**Rule:** mark **PASS** or **CONFIRMED** only when the manual step was actually performed and observed during the run attempt. Otherwise use **NOT RUN**, **PENDING**, **BLOCKED**, **NOT CONFIRMED**, or **NEEDS REVIEW**.

Recommended manual run sequence (developer machine only):

1. Confirm upstream CI-safe checks green
2. Review runbook, validation-results, first-run notes, and app confirmation scaffolds
3. Confirm local prerequisites (Tor, CEF SDK) if needed for planned observations
4. Review package build plan — `./scripts/build-local-macos-alpha-package.sh --plan`
5. Opt-in build only when understood — `./scripts/build-local-macos-alpha-package.sh --build-app`
6. Open local unsigned `.app` manually on macOS (expect unsigned-app warning)
7. Record observations honestly in this document and upstream scaffolds
8. Do **not** sign, notarize, upload, tag, or publish

## Manual Command Checklist

Commands below are **manual/user-run examples only**. This document and its check script do **not** execute them.

| Command | Status | Notes |
|---------|--------|-------|
| `./scripts/check-local-macos-alpha-package.sh` | NOT RUN | CI-safe |
| `./scripts/check-local-alpha-runtime-validation.sh` | NOT RUN | CI-safe |
| `./scripts/build-local-macos-alpha-package.sh --check-only` | NOT RUN | CI-safe |
| `./scripts/build-local-macos-alpha-package.sh --plan` | NOT RUN | Manual review |
| `./scripts/build-local-macos-alpha-package.sh --build-app` | NOT RUN | Opt-in manual only |
| `./scripts/run-local-alpha-runtime-validation.sh --manual-plan` | NOT RUN | Manual plan only |
| Open `build/local-macos-alpha-package/L.T.O.R.app` | NOT RUN | Manual only |

## Package Build / Open Observation

| Step | Status | Notes |
|------|--------|-------|
| Package build plan reviewed | NOT RUN | |
| Local unsigned `.app` built (opt-in) | NOT RUN | |
| Local unsigned `.app` opened on macOS | NOT RUN | |
| App window or launcher behavior observed | NOT RUN | |
| Unsigned-app warning handled | NOT RUN | |

## Tor Supplied / Detected Observation

| Step | Status | Notes |
|------|--------|-------|
| Developer-supplied Tor located before run | NOT RUN | |
| Tor version noted (manual) | NOT RUN | Do not commit private paths |
| Tor bundled by repository workflow | BLOCKED | Must remain not bundled |

## Tor Runtime Observation

| Step | Status | Notes |
|------|--------|-------|
| Tor planning/demo scripts reviewed | NOT RUN | Opt-in only |
| Live Tor bootstrap attempted (manual/opt-in) | NOT RUN | |
| Tor bootstrap succeeded during run attempt | NOT RUN | Does not prove anonymity |
| Control port queried from CI/default runtime | BLOCKED | Must remain blocked |

## CEF / Private-Alpha Package Observation

| Step | Status | Notes |
|------|--------|-------|
| External CEF SDK configured before run | NOT RUN | |
| CEF launcher path exercised during run | NOT RUN | |
| Live CEF proxy apply by default during run | BLOCKED | Must remain blocked |
| CEF SDK bundled by repository workflow | BLOCKED | Must remain not bundled |

## External Browsing Gate Observation

| Step | Status | Notes |
|------|--------|-------|
| External browsing remained gated/fail-closed by default | NOT RUN | |
| External browsing unlock without prerequisites observed | NOT RUN | Stop if yes |
| Direct clearnet fallback observed | NOT RUN | Must remain denied |
| Proxy bypass observed | NOT RUN | Must remain denied |

## Browsing Smoke-Test Observation

| Step | Status | Notes |
|------|--------|-------|
| Smoke-test readiness labels reviewed | NOT RUN | [private-alpha-tor-browsing-smoke-test.md](private-alpha-tor-browsing-smoke-test.md) |
| Basic navigation observed (manual) | NOT RUN | |
| High-risk browsing attempted | BLOCKED | Not intended |

## Manual Leak-Review Observation

| Step | Status | Notes |
|------|--------|-------|
| Leak checklist reviewed before/after run | NOT RUN | Manual/out-of-band — [private-alpha-network-leak-manual-validation.md](private-alpha-network-leak-manual-validation.md) |
| Out-of-band leak review performed | NOT RUN | |
| Leak-free behavior claimed after run | BLOCKED | Cannot be claimed |

## Shutdown Cleanup Observation

| Step | Status | Notes |
|------|--------|-------|
| Shutdown cleanup scaffold reviewed | NOT RUN | Placeholder/manual-only |
| Live shutdown cleanup exercised (manual/opt-in) | NOT RUN | |
| Secure deletion claimed | BLOCKED | Not provided |

## Stop / Fail-Closed Findings

Record any finding that should halt the manual run attempt or wider use. Default: **none recorded — manual run NOT RUN**.

| Finding | Status | Notes |
|---------|--------|-------|
| Upstream CI-safe check failure | NOT RUN | Stop if observed |
| Package build failed | NOT RUN | |
| App failed to open | NOT RUN | |
| Missing developer-supplied Tor when required | NOT RUN | |
| Missing external CEF SDK when required | NOT RUN | |
| Unexpected clearnet routing or proxy bypass | NOT RUN | |
| External browsing unlock without explicit opt-in | NOT RUN | |
| Signing/notarization/publishing attempted | NOT RUN | Must not occur |

## Issues Found

| Issue ID | Severity | Status | Description |
|----------|----------|--------|-------------|
| — | — | PENDING | No issues recorded — manual run NOT RUN |

## Follow-Up Actions

| Action | Status | Notes |
|--------|--------|-------|
| Perform real manual run attempt per plan above | PENDING | |
| Update validation-results and first-run notes honestly | PENDING | |
| Revisit local app confirmation after real evidence exists | PENDING | |
| Complete out-of-band leak manual validation | PENDING | |
| Do not treat doc-check pass as manual run pass | PENDING | |

## Decision: Local Private-Alpha App Status

| Decision field | Current value |
|----------------|---------------|
| Manual run attempt performed | **partial** — doc/plan checks only; see [private-alpha-manual-run-results.md](private-alpha-manual-run-results.md) |
| Manual run attempt succeeded | **NOT RUN** / **PENDING** |
| Local private-alpha app confirmed for developer testing | **NOT CONFIRMED** |
| Anonymity guaranteed | **no** — does not guarantee anonymity |
| Production ready | **no** — not production ready |
| Intended for high-risk browsing | **no** — not intended for high-risk browsing |
| Wider distribution ready | **no** |
| Public release decision | **not ready** — public release remains not ready |

**No PASS or CONFIRMED manual run results are claimed by this checkpoint branch.** Update fields only after actual manual run work is performed and observed.

## Public Release Remains Blocked

Public release remains **not ready**. Distribution blockers still apply. See:

- [private-alpha-distribution-blockers.md](private-alpha-distribution-blockers.md)
- [private-alpha-release-readiness-review.md](private-alpha-release-readiness-review.md)
- [private-alpha-usage.md](private-alpha-usage.md)
- [private-alpha-local-package-manual-validation.md](private-alpha-local-package-manual-validation.md)
- [private-alpha-final-review-notes.md](private-alpha-final-review-notes.md)
- [private-alpha-local-package-runbook.md](private-alpha-local-package-runbook.md)
- [private-alpha-local-package-validation-results.md](private-alpha-local-package-validation-results.md)
- [private-alpha-local-package-first-run-notes.md](private-alpha-local-package-first-run-notes.md)
- [private-alpha-local-app-confirmation.md](private-alpha-local-app-confirmation.md)
- [private-alpha-manual-run-results.md](private-alpha-manual-run-results.md)
- [private-alpha-local-env-setup-guide.md](private-alpha-local-env-setup-guide.md)
- [private-alpha-local-env-validation-results.md](private-alpha-local-env-validation-results.md)
- [private-alpha-local-cef-env-wire-up.md](private-alpha-local-cef-env-wire-up.md)
- [private-alpha-local-tor-env-wire-up.md](private-alpha-local-tor-env-wire-up.md)

Passing this manual run attempt doc check does **not** change the public release decision.

Recorded results: [private-alpha-manual-run-results.md](private-alpha-manual-run-results.md) (2026-07-13 — app NOT CONFIRMED; Tor/CEF BLOCKED).

Env validation: [private-alpha-local-env-validation-results.md](private-alpha-local-env-validation-results.md) (2026-07-13 — Tor/CEF still BLOCKED).

CEF wire-up: [private-alpha-local-cef-env-wire-up.md](private-alpha-local-cef-env-wire-up.md) (2026-07-13 — `LTOR_CEF_ROOT` still BLOCKED).

Tor wire-up: [private-alpha-local-tor-env-wire-up.md](private-alpha-local-tor-env-wire-up.md) (2026-07-13 — `tor`/`LTOR_TOR_BINARY` still BLOCKED).

Local env recheck: [private-alpha-local-env-recheck.md](private-alpha-local-env-recheck.md) (2026-07-13 — Tor/CEF still BLOCKED; env NOT READY; app NOT CONFIRMED).

Blocker-resolution plan: [private-alpha-local-env-blocker-resolution-plan.md](private-alpha-local-env-blocker-resolution-plan.md) (doc-check only; ordered CEF/Tor prerequisite resolution).

Blocker follow-up: [private-alpha-local-env-blocker-follow-up.md](private-alpha-local-env-blocker-follow-up.md) (2026-07-13 — no blockers resolved; env NOT READY; app-run retry blocked).

Prerequisite install notes: [private-alpha-local-prereq-install-notes.md](private-alpha-local-prereq-install-notes.md) (doc-check only; developer-supplied Tor/CEF setup outside repo).

Prerequisite blocked record: [private-alpha-local-prereq-blocked-record.md](private-alpha-local-prereq-blocked-record.md) (2026-07-13 — prerequisites still BLOCKED; env NOT READY; app-run retry blocked).

Prerequisite local setup guide: [private-alpha-local-prereq-local-setup-guide.md](private-alpha-local-prereq-local-setup-guide.md) (doc-check only; manual Tor/CEF configuration outside repo; public release not ready).

Prerequisite setup status record: [private-alpha-local-prereq-setup-status-record.md](private-alpha-local-prereq-setup-status-record.md) (2026-07-13 — prerequisites still BLOCKED; env NOT READY; app-run retry blocked).
Prerequisite action status record: [private-alpha-local-prereq-action-status-record.md](private-alpha-local-prereq-action-status-record.md) (2026-07-13 — prerequisites still BLOCKED; env NOT READY; app-run retry blocked).
Prerequisite recheck record: [private-alpha-local-prereq-recheck.md](private-alpha-local-prereq-recheck.md) (2026-07-13 — Tor/CEF PASS; env READY for retry planning; app NOT CONFIRMED; public release not ready).
App-run retry record: [private-alpha-local-app-run-retry.md](private-alpha-local-app-run-retry.md) (2026-07-13 — app run ATTEMPTED; Keychain prompt DENIED; app closed on its own; Tor not launched; app NOT CONFIRMED; public release not ready).
Prerequisite final blocked summary: [private-alpha-local-prereq-final-blocked-summary.md](private-alpha-local-prereq-final-blocked-summary.md) (2026-07-13 — prerequisites still BLOCKED; env NOT READY; app-run retry blocked; pause app-run work).
Prerequisite manual action checklist: [private-alpha-local-prereq-manual-action-checklist.md](private-alpha-local-prereq-manual-action-checklist.md) (doc-check only; manual Tor/CEF actions outside repo; public release not ready).


## Next Recommended Branch

Likely next branch: `feature/private-alpha-local-tor-env-wire-up`

The next branch may document local Tor environment wire-up for `PATH` / `LTOR_TOR_BINARY`. It must remain private-alpha only and must not claim public release readiness.

## CI-Safe Doc Check

```sh
./scripts/ltor-prototype.sh private-alpha-manual-run-attempt-check
```

Validated by `./scripts/check-private-alpha-manual-run-attempt.sh` (doc-check only; no Tor, CEF, network, signing, notarization, packaging, publishing, or release actions).
