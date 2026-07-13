# L.T.O.R Private-Alpha Local Package First-Run Notes

L.T.O.R is an **experimental Tor-first privacy browser prototype** in **private alpha**. This document provides a **private-alpha local package first-run notes scaffold only** — a conservative place to record notes from the first real local run attempt for the private-alpha package after following [private-alpha-local-package-runbook.md](private-alpha-local-package-runbook.md) and [private-alpha-local-package-validation-results.md](private-alpha-local-package-validation-results.md).

**This is not a public release.** **Public release remains not ready.** The app remains **experimental**. **Manual validation required**. It does not guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

This branch adds **first-run notes scaffold documentation and doc-checking only**. It does not create a public release, add signing, add notarization, add GitHub release automation, bundle Tor binaries, bundle CEF SDK files, add third-party binary downloads, automate Tor launch, automate CEF launch, automate network browsing, automate leak checks, automate packaging distribution, fabricate successful first-run results, or make public release claims.

**Passing doc checks does not mean the app was built or opened.** **No result may be marked PASS unless the manual step was actually performed.** If the app was not built or run locally during manual validation, results must remain **NOT RUN**, **PENDING**, or **BLOCKED**.

## Status: First-Run Notes Scaffold Only

| Aspect | First-run finding |
|--------|-------------------|
| Document type | Local package first-run notes scaffold — **not public release** |
| Public release decision | **Not ready** — remains blocked |
| Purpose | Record honest notes from first real local private-alpha package run attempt |
| Default result posture | **NOT RUN** / **PENDING** until manual first-run work is performed |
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

This scaffold records first-run notes for:

- first local unsigned package build/open attempt — see [local-macos-alpha-package.md](local-macos-alpha-package.md)
- developer-supplied Tor detection/supply on first run
- manual Tor runtime observations (opt-in only)
- manual CEF/private-alpha package observations
- external browsing gate behavior on first run
- manual browsing smoke-test observations
- manual leak-review observations (out-of-band)
- shutdown cleanup observations (manual/placeholder)
- broader local alpha context — see [local-alpha-runtime-validation.md](local-alpha-runtime-validation.md)

This scaffold does **not**:

- run Tor, CEF, network tests, leak tests, signing, notarization, packaging distribution, or publishing
- fabricate or invent first-run results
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
```

Passing these checks means the **documentation and diagnostics chain is present and conservative**. It does **not** mean the app was built, opened, or validated on first run.

## Local Environment Notes

| Field | Value |
|-------|-------|
| First-run date recorded | PENDING |
| Maintainer | PENDING |
| Machine/OS | PENDING |
| Repo path | PENDING |
| Tor binary source | developer-supplied (not bundled) — PENDING confirmation |
| CEF SDK source | external (not bundled) — PENDING confirmation |
| First local run performed | **NOT RUN** (default until manual work is done) |

Do **not** commit machine-specific private paths, secrets, or Tor control passwords.

## First-Run Result Table

Allowed statuses: **PASS**, **FAIL**, **NOT RUN**, **BLOCKED**, **NEEDS REVIEW**.

**Rule:** mark **PASS** only when the manual step was actually performed and observed on first run. Otherwise use **NOT RUN**, **BLOCKED**, or **NEEDS REVIEW**.

| Step | Status | Notes |
|------|--------|-------|
| Runbook followed on first attempt | NOT RUN | |
| Validation-results scaffold reviewed | NOT RUN | |
| Upstream CI-safe checks green before first run | NOT RUN | |
| Local environment prerequisites confirmed | NOT RUN | |
| First-run notes recorded honestly | NOT RUN | |

## Package Build / Open Result

| Step | Status | Notes |
|------|--------|-------|
| `./scripts/build-local-macos-alpha-package.sh --plan` reviewed | PASS | CI-safe plan review only — 2026-07-13 |
| `./scripts/build-local-macos-alpha-package.sh --build-app` (opt-in) | NOT RUN | Manual only |
| Local unsigned `.app` built | NOT RUN | |
| Local unsigned `.app` opened on macOS | NOT RUN | |
| Unsigned-app warning handled (right-click → Open) | NOT RUN | |
| No signing/notarization performed | NOT RUN | Must remain true |

## Tor Supplied / Detected Result

| Step | Status | Notes |
|------|--------|-------|
| Developer-supplied Tor located (`LTOR_TOR_BINARY` or `PATH`) | NOT RUN | |
| Tor binary version noted (manual) | NOT RUN | Do not commit private paths |
| Tor missing when required for planned first run | NOT RUN | Stop if observed |
| Tor bundled by repository workflow | BLOCKED | Must remain not bundled |

## Tor Runtime Manual Result

| Step | Status | Notes |
|------|--------|-------|
| Tor planning/demo scripts reviewed before first run | NOT RUN | Opt-in only |
| Live Tor bootstrap attempted (manual/opt-in) | NOT RUN | Not performed in CI |
| Tor bootstrap succeeded on first run | NOT RUN | Does not prove anonymity |
| Unexpected clearnet routing observed | NOT RUN | Stop if yes |
| Control port queried from CI/default runtime | BLOCKED | Must remain blocked |

## CEF / Private-Alpha Package Result

| Step | Status | Notes |
|------|--------|-------|
| External CEF SDK configured (`LTOR_CEF_ROOT`) | NOT RUN | |
| CEF launcher path exercised on first run | NOT RUN | |
| CEF missing when required for planned first run | NOT RUN | |
| Live CEF proxy apply by default on first run | BLOCKED | Must remain blocked |
| CEF SDK bundled by repository workflow | BLOCKED | Must remain not bundled |

## External Browsing Gate Result

| Step | Status | Notes |
|------|--------|-------|
| External browsing remained gated/fail-closed by default | NOT RUN | |
| External browsing unlock attempted without prerequisites | NOT RUN | Stop if observed |
| Direct clearnet fallback observed | NOT RUN | Must remain denied |
| Proxy bypass observed | NOT RUN | Must remain denied |

## Browsing Smoke-Test Result

| Step | Status | Notes |
|------|--------|-------|
| Smoke-test readiness labels reviewed before first run | NOT RUN | Label-only |
| Basic navigation observed (manual) | NOT RUN | |
| High-risk browsing attempted on first run | BLOCKED | Not intended |

## Manual Leak-Review Result

| Step | Status | Notes |
|------|--------|-------|
| Leak checklist reviewed before/after first run | NOT RUN | [private-alpha-network-leak-manual-validation.md](private-alpha-network-leak-manual-validation.md) |
| Out-of-band leak review performed | NOT RUN | Manual/out-of-band |
| Leak-free behavior claimed after first run | BLOCKED | Cannot be claimed |

## Shutdown Cleanup Result

| Step | Status | Notes |
|------|--------|-------|
| Shutdown cleanup scaffold reviewed | NOT RUN | Placeholder/manual-only |
| Live shutdown cleanup exercised (manual/opt-in) | NOT RUN | |
| Secure deletion claimed | BLOCKED | Not provided |

## Stop / Fail-Closed Findings

Record any finding that should halt wider use after first run. Default: **none recorded — first run NOT RUN**.

| Finding | Status | Notes |
|---------|--------|-------|
| Upstream CI-safe check failure before first run | NOT RUN | Stop if observed |
| Package build failed unexpectedly | NOT RUN | |
| App failed to open on macOS | NOT RUN | |
| Missing developer-supplied Tor when required | NOT RUN | |
| Missing external CEF SDK when required | NOT RUN | |
| Unexpected clearnet routing or proxy bypass | NOT RUN | |
| External browsing unlock without explicit opt-in | NOT RUN | |
| Signing/notarization/publishing attempted | NOT RUN | Must not occur |

## Issues Found

| Issue ID | Severity | Status | Description |
|----------|----------|--------|-------------|
| — | — | PENDING | No issues recorded — first run NOT RUN |

## Follow-Up Actions

| Action | Status | Notes |
|--------|--------|-------|
| Perform first real local package run per runbook | PENDING | |
| Update [private-alpha-local-package-validation-results.md](private-alpha-local-package-validation-results.md) honestly | PENDING | |
| Complete out-of-band leak manual validation | PENDING | |
| Revisit distribution blockers after first-run notes | PENDING | |
| Do not treat doc-check pass as first-run pass | PENDING | |

## Decision: Local Private-Alpha App Status

| Decision field | Current value |
|----------------|---------------|
| First local run performed | **NOT RUN** — doc/plan checks only; no app open |
| Local private-alpha app opened successfully | **NOT RUN** / **PENDING** |
| Local private-alpha app usable for meaningful testing | **NOT RUN** / **PENDING** |
| Anonymity guaranteed | **no** — does not guarantee anonymity |
| Production ready | **no** — not production ready |
| Intended for high-risk browsing | **no** — not intended for high-risk browsing |
| Wider distribution ready | **no** |
| Public release decision | **not ready** — public release remains not ready |

**No PASS first-run results are claimed by this scaffold branch.** Update fields only after actual manual first-run work.

## Public Release Remains Blocked

Public release remains **not ready**. Distribution blockers still apply. See:

- [private-alpha-distribution-blockers.md](private-alpha-distribution-blockers.md)
- [private-alpha-release-readiness-review.md](private-alpha-release-readiness-review.md)
- [private-alpha-usage.md](private-alpha-usage.md)
- [private-alpha-local-package-manual-validation.md](private-alpha-local-package-manual-validation.md)
- [private-alpha-final-review-notes.md](private-alpha-final-review-notes.md)
- [private-alpha-local-package-runbook.md](private-alpha-local-package-runbook.md)
- [private-alpha-local-package-validation-results.md](private-alpha-local-package-validation-results.md)
- [private-alpha-local-app-confirmation.md](private-alpha-local-app-confirmation.md)
- [private-alpha-manual-run-attempt.md](private-alpha-manual-run-attempt.md)
- [private-alpha-manual-run-results.md](private-alpha-manual-run-results.md)
- [private-alpha-local-env-setup-guide.md](private-alpha-local-env-setup-guide.md)
- [private-alpha-local-env-validation-results.md](private-alpha-local-env-validation-results.md)
- [private-alpha-local-cef-env-wire-up.md](private-alpha-local-cef-env-wire-up.md)
- [private-alpha-local-tor-env-wire-up.md](private-alpha-local-tor-env-wire-up.md)
- [private-alpha-local-env-recheck.md](private-alpha-local-env-recheck.md) (2026-07-13 — Tor/CEF still BLOCKED; env NOT READY; app NOT CONFIRMED)
- [private-alpha-local-env-blocker-resolution-plan.md](private-alpha-local-env-blocker-resolution-plan.md) (doc-check only; ordered CEF/Tor prerequisite resolution)
- [private-alpha-local-env-blocker-follow-up.md](private-alpha-local-env-blocker-follow-up.md) (2026-07-13 — no blockers resolved; env NOT READY; app-run retry blocked)
- [private-alpha-local-prereq-install-notes.md](private-alpha-local-prereq-install-notes.md) (doc-check only; developer-supplied Tor/CEF setup outside repo)
- [private-alpha-local-prereq-blocked-record.md](private-alpha-local-prereq-blocked-record.md) (2026-07-13 — prerequisites still BLOCKED; env NOT READY; app-run retry blocked)
- [private-alpha-local-prereq-local-setup-guide.md](private-alpha-local-prereq-local-setup-guide.md) (doc-check only; manual Tor/CEF configuration outside repo)
- [private-alpha-local-prereq-setup-status-record.md](private-alpha-local-prereq-setup-status-record.md) (2026-07-13 — prerequisites still BLOCKED; env NOT READY; app-run retry blocked)
- [private-alpha-local-prereq-manual-action-checklist.md](private-alpha-local-prereq-manual-action-checklist.md) (doc-check only; manual Tor/CEF actions outside repo; public release not ready)
- [private-alpha-local-prereq-action-status-record.md](private-alpha-local-prereq-action-status-record.md) (2026-07-13 — prerequisites still BLOCKED; env NOT READY; app-run retry blocked)
- [private-alpha-local-prereq-final-blocked-summary.md](private-alpha-local-prereq-final-blocked-summary.md) (2026-07-13 — prerequisites still BLOCKED; pause app-run work)
- [private-alpha-local-prereq-recheck.md](private-alpha-local-prereq-recheck.md) (2026-07-13 — Tor/CEF PASS; app NOT CONFIRMED; public release not ready)

Passing this first-run notes doc check does **not** change the public release decision.

## Next Recommended Branch

Likely next branch: `feature/private-alpha-local-tor-env-wire-up`

The next branch may document local Tor environment wire-up for `PATH` / `LTOR_TOR_BINARY`. It must remain private-alpha only and must not claim public release readiness.

## CI-Safe Doc Check

```sh
./scripts/ltor-prototype.sh private-alpha-local-package-first-run-notes-check
```

Validated by `./scripts/check-private-alpha-local-package-first-run-notes.sh` (doc-check only; no Tor, CEF, network, signing, notarization, packaging, publishing, or release actions).
