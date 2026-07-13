# L.T.O.R Private-Alpha Local App Confirmation

L.T.O.R is an **experimental Tor-first privacy browser prototype** in **private alpha**. This document provides a **private-alpha local app confirmation checkpoint only** — a conservative statement of whether the project has a usable local private-alpha app for the developer's own testing, based **only on honest recorded first-run and local validation results**.

**This is not a public release.** **Public release remains not ready.** The app remains **experimental**. **Manual validation required**. It does not guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

This branch adds **local app confirmation documentation and doc-checking only**. It does not create a public release, add signing, add notarization, add GitHub release automation, bundle Tor binaries, bundle CEF SDK files, add third-party binary downloads, automate Tor launch, automate CEF launch, automate network browsing, automate leak checks, automate packaging distribution, fabricate successful local app confirmation, or make public release claims.

**Passing doc checks does not mean the app is confirmed.** **No PASS or CONFIRMED result may be marked unless the manual step was actually performed and recorded.** If real local results are absent, status must remain **NOT CONFIRMED**, **PENDING**, or **BLOCKED**.

## Status: Local App Confirmation Checkpoint Only

| Aspect | Confirmation finding |
|--------|----------------------|
| Checkpoint type | Local app confirmation — **not public release** |
| Public release decision | **Not ready** — remains blocked |
| Purpose | State whether a usable local private-alpha app exists for developer testing |
| Default confirmation | **NOT CONFIRMED** / **PENDING** — defaults to NOT CONFIRMED / PENDING unless real manual results exist |
| Evidence basis | Real local/manual evidence only — see upstream scaffolds |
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

This checkpoint confirms (or does not confirm) whether a developer has a **usable local private-alpha app** for their own testing, based on evidence recorded in:

- [private-alpha-local-package-runbook.md](private-alpha-local-package-runbook.md)
- [private-alpha-local-package-validation-results.md](private-alpha-local-package-validation-results.md)
- [private-alpha-local-package-first-run-notes.md](private-alpha-local-package-first-run-notes.md)
- [local-alpha-runtime-validation.md](local-alpha-runtime-validation.md)
- [local-macos-alpha-package.md](local-macos-alpha-package.md)

This checkpoint does **not**:

- fabricate or invent confirmation
- claim anonymity, production readiness, or high-risk browsing safety
- change the public release decision
- run Tor, CEF, network tests, leak tests, signing, notarization, packaging distribution, or publishing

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
```

Passing these checks means the **documentation and diagnostics chain is present and conservative**. It does **not** mean the app is confirmed.

## Evidence Required for Confirmation

Allowed statuses: **CONFIRMED**, **NOT CONFIRMED**, **PASS**, **FAIL**, **NOT RUN**, **BLOCKED**, **NEEDS REVIEW**, **PENDING**.

**Rule:** mark **CONFIRMED** or **PASS** only when the manual step was actually performed, observed, and recorded in upstream scaffolds. Otherwise use **NOT CONFIRMED**, **PENDING**, **NOT RUN**, **BLOCKED**, or **NEEDS REVIEW**.

Minimum evidence before any local-app confirmation:

1. Upstream CI-safe documentation checks green
2. Honest entries in validation-results and first-run notes scaffolds
3. Explicit local package build/open result (if claiming app usability)
4. No fabricated PASS or CONFIRMED entries in upstream scaffolds

## Current Evidence Summary

| Evidence source | Status | Notes |
|-----------------|--------|-------|
| [private-alpha-local-package-validation-results.md](private-alpha-local-package-validation-results.md) | PENDING | Default NOT RUN until manual work recorded |
| [private-alpha-local-package-first-run-notes.md](private-alpha-local-package-first-run-notes.md) | PENDING | Default NOT RUN until first run recorded |
| Local alpha runtime validation results | PENDING | See [local-alpha-runtime-validation.md](local-alpha-runtime-validation.md) |
| Real local/manual evidence present | **NOT CONFIRMED** | See [private-alpha-manual-run-results.md](private-alpha-manual-run-results.md) — 2026-07-13 |

## Local Package Build / Open Status

| Step | Status | Notes |
|------|--------|-------|
| Local unsigned `.app` built (opt-in) | NOT RUN | |
| Local unsigned `.app` opened on macOS | NOT RUN | |
| App launch observed on developer machine | NOT RUN | |
| Usable local private-alpha app for developer testing | **NOT CONFIRMED** | Default until real evidence recorded |

## Tor Supplied / Detected Status

| Step | Status | Notes |
|------|--------|-------|
| Developer-supplied Tor located | BLOCKED | `tor` not on `PATH`; `LTOR_TOR_BINARY` not set — 2026-07-13 |
| Tor required for planned local testing | PENDING | |
| Tor bundled by repository workflow | BLOCKED | Must remain not bundled |

## Tor Runtime Manual Status

| Step | Status | Notes |
|------|--------|-------|
| Live Tor bootstrap attempted (manual/opt-in) | NOT RUN | |
| Tor bootstrap succeeded on developer machine | NOT RUN | Does not prove anonymity |
| Control port queried from CI/default runtime | BLOCKED | Must remain blocked |

## CEF / Private-Alpha Package Status

| Step | Status | Notes |
|------|--------|-------|
| External CEF SDK configured | BLOCKED | `LTOR_CEF_ROOT` not set — 2026-07-13 |
| CEF launcher path exercised locally | NOT RUN | |
| Live CEF proxy apply by default | BLOCKED | Must remain blocked |
| CEF SDK bundled by repository workflow | BLOCKED | Must remain not bundled |

## External Browsing Gate Status

| Step | Status | Notes |
|------|--------|-------|
| External browsing remained gated/fail-closed by default | NOT RUN | |
| Direct clearnet fallback observed | NOT RUN | Must remain denied |
| Proxy bypass observed | NOT RUN | Must remain denied |

## Browsing Smoke-Test Status

| Step | Status | Notes |
|------|--------|-------|
| Manual browsing smoke-test performed | NOT RUN | |
| Basic navigation observed (manual) | NOT RUN | |
| High-risk browsing attempted | BLOCKED | Not intended |

## Manual Leak-Review Status

| Step | Status | Notes |
|------|--------|-------|
| Out-of-band leak review performed | NOT RUN | Manual/out-of-band — [private-alpha-network-leak-manual-validation.md](private-alpha-network-leak-manual-validation.md) |
| Leak-free behavior claimed | BLOCKED | Cannot be claimed |

## Shutdown Cleanup Status

| Step | Status | Notes |
|------|--------|-------|
| Shutdown cleanup scaffold reviewed | NOT RUN | Placeholder/manual-only |
| Live shutdown cleanup exercised (manual/opt-in) | NOT RUN | |
| Secure deletion claimed | BLOCKED | Not provided |

## Stop / Fail-Closed Findings

Record any finding that blocks local app confirmation. Default: **none recorded — confirmation NOT CONFIRMED**.

| Finding | Status | Notes |
|---------|--------|-------|
| Upstream scaffold shows fabricated PASS/CONFIRMED | NOT RUN | Stop if observed |
| Package build/open not recorded but usability claimed | NOT RUN | |
| Missing developer-supplied Tor when required | NOT RUN | |
| Missing external CEF SDK when required | NOT RUN | |
| Unexpected clearnet routing or proxy bypass | NOT RUN | |
| External browsing unlock without explicit opt-in | NOT RUN | |
| Signing/notarization/publishing attempted | NOT RUN | Must not occur |

## Issues Found

| Issue ID | Severity | Status | Description |
|----------|----------|--------|-------------|
| — | — | PENDING | No issues recorded — local app NOT CONFIRMED |

## Follow-Up Actions

| Action | Status | Notes |
|--------|--------|-------|
| Perform real local package run per runbook | PENDING | |
| Update validation-results and first-run notes honestly | PENDING | |
| Revisit this confirmation only after real evidence exists | PENDING | |
| Complete out-of-band leak manual validation | PENDING | |
| Do not treat doc-check pass as app confirmation | PENDING | |

## Decision: Local Private-Alpha App Status

| Decision field | Current value |
|----------------|---------------|
| Local private-alpha app confirmed for developer testing | **NOT CONFIRMED** |
| Confirmation basis | Real local/manual evidence only — currently **PENDING** |
| Local app usable for meaningful testing | **NOT CONFIRMED** / **PENDING** |
| Anonymity guaranteed | **no** — does not guarantee anonymity |
| Production ready | **no** — not production ready |
| Intended for high-risk browsing | **no** — not intended for high-risk browsing |
| Wider distribution ready | **no** |
| Public release decision | **not ready** — public release remains not ready |

**No local app confirmation is claimed by this checkpoint branch.** Update fields only after actual manual evidence is recorded in upstream scaffolds.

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
- [private-alpha-manual-run-attempt.md](private-alpha-manual-run-attempt.md)
- [private-alpha-manual-run-results.md](private-alpha-manual-run-results.md)
- [private-alpha-local-env-setup-guide.md](private-alpha-local-env-setup-guide.md)
- [private-alpha-local-env-validation-results.md](private-alpha-local-env-validation-results.md)
- [private-alpha-local-cef-env-wire-up.md](private-alpha-local-cef-env-wire-up.md)
- [private-alpha-local-tor-env-wire-up.md](private-alpha-local-tor-env-wire-up.md)

Passing this local app confirmation doc check does **not** change the public release decision.

Recorded results: [private-alpha-manual-run-results.md](private-alpha-manual-run-results.md) (2026-07-13 — app NOT CONFIRMED).

Env validation: [private-alpha-local-env-validation-results.md](private-alpha-local-env-validation-results.md) (2026-07-13 — Tor/CEF BLOCKED; env NOT READY).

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
App-run retry record: [private-alpha-local-app-run-retry.md](private-alpha-local-app-run-retry.md) (2026-07-13 — app run ATTEMPTED; Keychain prompt DENIED; app closed on its own; app NOT CONFIRMED; public release not ready).
Prerequisite final blocked summary: [private-alpha-local-prereq-final-blocked-summary.md](private-alpha-local-prereq-final-blocked-summary.md) (2026-07-13 — prerequisites still BLOCKED; env NOT READY; app-run retry blocked; pause app-run work).
Prerequisite manual action checklist: [private-alpha-local-prereq-manual-action-checklist.md](private-alpha-local-prereq-manual-action-checklist.md) (doc-check only; manual Tor/CEF actions outside repo; public release not ready).


## Next Recommended Branch

Likely next branch: `feature/private-alpha-local-tor-env-wire-up`

The next branch may document local Tor environment wire-up for `PATH` / `LTOR_TOR_BINARY`. It must remain private-alpha only and must not claim public release readiness.

## CI-Safe Doc Check

```sh
./scripts/ltor-prototype.sh private-alpha-local-app-confirmation-check
```

Validated by `./scripts/check-private-alpha-local-app-confirmation.sh` (doc-check only; no Tor, CEF, network, signing, notarization, packaging, publishing, or release actions).
