# L.T.O.R Private-Alpha Manual Run Results

L.T.O.R is an **experimental Tor-first privacy browser prototype** in **private alpha**. This document records **private-alpha manual run results only** — honest observations from the first manual run recording session on the developer machine, based on [private-alpha-manual-run-attempt.md](private-alpha-manual-run-attempt.md) and upstream scaffolds.

**This is not a public release.** **Public release remains not ready.** The app remains **experimental**. **Manual validation required**. It does not guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

**No PASS or CONFIRMED result is claimed unless the manual step was actually performed and observed.** This branch records results honestly. It does not fabricate successful local run results.

## Status: Manual Run Results Recorded

| Aspect | Recorded finding |
|--------|------------------|
| Results type | First manual run results recording session |
| Recording date | 2026-07-13 |
| Public release decision | **Not ready** — remains blocked |
| Local private-alpha app confirmed | **NOT CONFIRMED** |
| Manual run attempt performed | **Partial** — CI-safe checks and package plan only; no app build/open |
| Tor binary | **BLOCKED** — developer-supplied Tor not found on `PATH`; `LTOR_TOR_BINARY` not set |
| CEF SDK | **BLOCKED** — `LTOR_CEF_ROOT` not set; external SDK not configured |
| Signing / notarization | **Not performed** |
| GitHub release automation | **Not used** |

## What Was Actually Run Manually

| Activity | Performed | Result | Notes |
|----------|-----------|--------|-------|
| Local unsigned `.app` built (`--build-app`) | **no** | NOT RUN | `build/local-macos-alpha-package/` contains no `L.T.O.R.app` |
| Local unsigned `.app` opened on macOS | **no** | NOT RUN | No app launch observed |
| Live Tor bootstrap (manual/opt-in) | **no** | BLOCKED | Tor missing — cannot attempt |
| CEF launcher path exercised | **no** | BLOCKED | CEF SDK missing — cannot attempt |
| External browsing observation | **no** | NOT RUN | No app run to observe |
| Browsing smoke-test (manual) | **no** | NOT RUN | |
| Out-of-band leak review | **no** | NOT RUN | Manual/out-of-band |
| Live shutdown cleanup (manual/opt-in) | **no** | NOT RUN | |

## What Was Only Checked by Docs / Scripts

The following were run as **CI-safe doc/check or plan-only** commands. These do **not** mean the app was built, opened, or manually run.

| Check / command | Result | Notes |
|-----------------|--------|-------|
| `./scripts/check-local-macos-alpha-package.sh` (via `--check-only`) | PASS | Doc/script validation only |
| `./scripts/build-local-macos-alpha-package.sh --check-only` | PASS | Doc/script validation only |
| `./scripts/build-local-macos-alpha-package.sh --plan` | PASS | Build plan reviewed; no build executed |
| `./scripts/check-private-alpha-manual-run-attempt.sh` | PASS | Doc-check only |
| `./scripts/check-private-alpha-local-app-confirmation.sh` | PASS | Doc-check only |
| `./scripts/check-private-alpha-local-package-first-run-notes.sh` | PASS | Doc-check only |
| `./scripts/check-private-alpha-local-package-validation-results.sh` | PASS | Doc-check only |
| `./scripts/check-private-alpha-local-package-runbook.sh` | PASS | Doc-check only |
| `./scripts/check-cef-runtime-scaffold.sh` | PASS | Scaffold check only; no CEF launch |
| `./scripts/check-local-alpha-runtime-validation.sh` | PASS | Doc-check only |
| Upstream private-alpha prototype checks | PASS | Doc-check chain only |

Environment observations (not automated tests):

| Observation | Finding |
|-------------|---------|
| `which tor` | not found |
| `LTOR_CEF_ROOT` | not set |
| `build/local-macos-alpha-package/L.T.O.R.app` | not present |

## Package Build / Open Status

| Step | Status | Notes |
|------|--------|-------|
| `./scripts/build-local-macos-alpha-package.sh --check-only` | PASS | CI-safe validation only |
| `./scripts/build-local-macos-alpha-package.sh --plan` | PASS | Plan reviewed; no `--build-app` executed |
| `./scripts/build-local-macos-alpha-package.sh --build-app` | NOT RUN | Not performed this session |
| Local unsigned `.app` built | NOT RUN | |
| Local unsigned `.app` opened | NOT RUN | |
| No signing/notarization performed | PASS | Remains true |

## Tor Supplied / Detected Status

| Step | Status | Notes |
|------|--------|-------|
| Developer-supplied Tor on `PATH` | BLOCKED | `tor` not found |
| `LTOR_TOR_BINARY` set | BLOCKED | Not set |
| Tor bundled by repository | BLOCKED | Correctly not bundled |

## Tor Runtime Manual Status

| Step | Status | Notes |
|------|--------|-------|
| Live Tor bootstrap attempted | BLOCKED | Tor missing |
| Tor bootstrap succeeded | NOT RUN | Cannot attempt without Tor |
| Control port queried from CI/default runtime | BLOCKED | Must remain blocked |

## CEF / Private-Alpha Package Status

| Step | Status | Notes |
|------|--------|-------|
| External CEF SDK configured (`LTOR_CEF_ROOT`) | BLOCKED | Not set |
| CEF launcher path exercised | BLOCKED | CEF SDK missing |
| Live CEF proxy apply by default | BLOCKED | Must remain blocked |
| CEF SDK bundled by repository | BLOCKED | Correctly not bundled |

## External Browsing Gate Status

| Step | Status | Notes |
|------|--------|-------|
| External browsing gate observed during run | NOT RUN | No app run |
| Direct clearnet fallback observed | NOT RUN | No app run |
| Proxy bypass observed | NOT RUN | No app run |

## Browsing Smoke-Test Status

| Step | Status | Notes |
|------|--------|-------|
| Manual browsing smoke-test performed | NOT RUN | No app run |
| High-risk browsing attempted | BLOCKED | Not intended |

## Manual Leak-Review Status

| Step | Status | Notes |
|------|--------|-------|
| Leak checklist reviewed | NOT RUN | Manual/out-of-band |
| Out-of-band leak review performed | NOT RUN | |
| Leak-free behavior claimed | BLOCKED | Cannot be claimed |

## Shutdown Cleanup Status

| Step | Status | Notes |
|------|--------|-------|
| Shutdown cleanup scaffold reviewed | NOT RUN | |
| Live shutdown cleanup exercised | NOT RUN | |
| Secure deletion claimed | BLOCKED | Not provided |

## Stop / Fail-Closed Findings

| Finding | Status | Notes |
|---------|--------|-------|
| Developer-supplied Tor missing when required for planned Tor steps | **observed** | Mark Tor runtime BLOCKED; do not claim bootstrap success |
| External CEF SDK missing when required for planned CEF steps | **observed** | Mark CEF/package run BLOCKED; do not claim launcher success |
| No local `.app` build or open performed | **observed** | Do not mark app CONFIRMED |
| Doc-check pass treated as manual run pass | **avoided** | Recorded honestly |

## Issues Found

| Issue ID | Severity | Status | Description |
|----------|----------|--------|-------------|
| MR-001 | blocker | open | Developer-supplied Tor not available on machine (`PATH` / `LTOR_TOR_BINARY`) |
| MR-002 | blocker | open | External CEF SDK not configured (`LTOR_CEF_ROOT`) |
| MR-003 | info | open | Local unsigned `.app` not built or opened during this recording session |

## Follow-Up Actions

| Action | Status | Notes |
|--------|--------|-------|
| Install/configure developer-supplied Tor before Tor runtime manual steps | PENDING | See [tor-runtime.md](tor-runtime.md) |
| Install/configure external CEF SDK before CEF manual steps | PENDING | See `apps/desktop/cef/README.md` |
| Run `./scripts/build-local-macos-alpha-package.sh --build-app` when prerequisites understood | PENDING | Opt-in manual only |
| Open local `.app` and record observations | PENDING | |
| Complete out-of-band leak manual validation | PENDING | |
| Revisit [private-alpha-local-app-confirmation.md](private-alpha-local-app-confirmation.md) only after real build/open evidence | PENDING | |

## Decision: Local Private-Alpha App Status

| Decision field | Recorded value |
|----------------|----------------|
| Manual run attempt performed | **partial** — doc/plan checks only |
| Local unsigned `.app` built | **no** |
| Local unsigned `.app` opened | **no** |
| Local private-alpha app confirmed for developer testing | **NOT CONFIRMED** |
| Anonymity guaranteed | **no** — does not guarantee anonymity |
| Production ready | **no** — not production ready |
| Intended for high-risk browsing | **no** — not intended for high-risk browsing |
| Wider distribution ready | **no** |
| Public release decision | **not ready** — public release remains not ready |

## Public Release Remains Blocked

Public release remains **not ready**. Distribution blockers still apply. Passing manual run results doc checks does **not** change the public release decision.

Upstream scaffolds updated to reflect these honest results:

- [private-alpha-manual-run-attempt.md](private-alpha-manual-run-attempt.md)
- [private-alpha-local-package-validation-results.md](private-alpha-local-package-validation-results.md)
- [private-alpha-local-package-first-run-notes.md](private-alpha-local-package-first-run-notes.md)
- [private-alpha-local-app-confirmation.md](private-alpha-local-app-confirmation.md)

Next step after recording blockers: [private-alpha-local-env-setup-guide.md](private-alpha-local-env-setup-guide.md) (local environment setup guide; doc-check only; setup default NOT RUN/PENDING; public release not ready).

Recorded env validation: [private-alpha-local-env-validation-results.md](private-alpha-local-env-validation-results.md) (2026-07-13 — Tor/CEF still BLOCKED; app NOT CONFIRMED; public release not ready).

CEF env wire-up: [private-alpha-local-cef-env-wire-up.md](private-alpha-local-cef-env-wire-up.md) (2026-07-13 — `LTOR_CEF_ROOT` still BLOCKED; app NOT CONFIRMED; public release not ready).

Tor env wire-up: [private-alpha-local-tor-env-wire-up.md](private-alpha-local-tor-env-wire-up.md) (2026-07-13 — `tor`/`LTOR_TOR_BINARY` still BLOCKED; app NOT CONFIRMED; public release not ready).

Local env recheck: [private-alpha-local-env-recheck.md](private-alpha-local-env-recheck.md) (2026-07-13 — Tor/CEF still BLOCKED; env NOT READY; app NOT CONFIRMED; public release not ready).

Blocker-resolution plan: [private-alpha-local-env-blocker-resolution-plan.md](private-alpha-local-env-blocker-resolution-plan.md) (doc-check only; ordered CEF/Tor prerequisite resolution; public release not ready).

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


## CI-Safe Doc Check

```sh
./scripts/ltor-prototype.sh private-alpha-manual-run-results-check
```

Validated by `./scripts/check-private-alpha-manual-run-results.sh` (doc-check only; no Tor, CEF, network, signing, notarization, packaging, publishing, or release actions).
