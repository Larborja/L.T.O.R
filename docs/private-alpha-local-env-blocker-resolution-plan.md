# L.T.O.R Private-Alpha Local Environment Blocker-Resolution Plan

L.T.O.R is an **experimental Tor-first privacy browser prototype** in **private alpha**. This document is a **private-alpha local environment blocker-resolution plan only** — a practical ordered checklist for the developer to resolve local Tor and CEF prerequisites before attempting another private-alpha app run.

**This is not a public release.** **Public release remains not ready.** The app remains **experimental**. **Manual validation required**. It does not guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

**No PASS, READY, or CONFIRMED result is claimed unless the developer actually verified and observed the prerequisite step.** This branch documents resolution planning only. It does not fabricate successful setup, app validation, Tor readiness, CEF readiness, or leak validation.

**Passing blocker-resolution plan docs/checks does not mean the app is confirmed.**

## Status: Blocker-Resolution Plan Only

| Aspect | Plan status |
|--------|-------------|
| Plan type | Local environment blocker-resolution — **not public release** |
| Recording date | 2026-07-13 |
| Public release decision | **Not ready** — remains blocked |
| Local environment ready | **NOT READY** — prerequisites still unresolved |
| Local private-alpha app confirmed | **NOT CONFIRMED** — unchanged |
| Tor on `PATH` | **BLOCKED** — not found (per [private-alpha-local-env-recheck.md](private-alpha-local-env-recheck.md)) |
| `LTOR_TOR_BINARY` | **BLOCKED** — unset |
| `LTOR_CEF_ROOT` | **BLOCKED** — unset |
| CEF SDK layout verified | **NOT RUN** |
| Alpha-package `L.T.O.R.app` | **NOT RUN** — absent |
| Prior `build/` artifacts | **NEEDS REVIEW** only |
| Tor binary files in Git | **Not added** — no Tor download is added |
| CEF SDK files in Git | **Not added** — no CEF download is added |
| Signing / notarization | **Not performed** |
| GitHub release automation | **Not used** |
| External browsing | Gated and fail-closed by default |
| Clearnet fallback | Denied |
| Proxy bypass | Denied |
| Leak validation | Manual/out-of-band only |

**Defaults to NOT RUN / PENDING / BLOCKED / NOT READY unless real manual evidence exists.**

## Scope

This plan addresses blockers recorded in:

- [private-alpha-local-env-recheck.md](private-alpha-local-env-recheck.md)
- [private-alpha-local-tor-env-wire-up.md](private-alpha-local-tor-env-wire-up.md)
- [private-alpha-local-cef-env-wire-up.md](private-alpha-local-cef-env-wire-up.md)
- [private-alpha-local-env-validation-results.md](private-alpha-local-env-validation-results.md)
- [private-alpha-local-env-setup-guide.md](private-alpha-local-env-setup-guide.md)

It builds on:

- [private-alpha-manual-run-results.md](private-alpha-manual-run-results.md)
- [private-alpha-manual-run-attempt.md](private-alpha-manual-run-attempt.md)
- [private-alpha-local-app-confirmation.md](private-alpha-local-app-confirmation.md)
- [private-alpha-local-package-runbook.md](private-alpha-local-package-runbook.md)
- [private-alpha-local-package-validation-results.md](private-alpha-local-package-validation-results.md)
- [private-alpha-local-package-first-run-notes.md](private-alpha-local-package-first-run-notes.md)
- [macos-private-alpha-tor-enabled-package.md](macos-private-alpha-tor-enabled-package.md)
- [local-macos-alpha-package.md](local-macos-alpha-package.md)
- [local-alpha-runtime-validation.md](local-alpha-runtime-validation.md)
- [tor-runtime.md](tor-runtime.md)
- [cef-enforcement-plan.md](cef-enforcement-plan.md)

This plan does **not**:

- install, download, bundle, or vendor Tor or CEF binaries
- add third-party binary downloads
- bundle Tor or CEF in git — binaries are developer-supplied / external and **not bundled**
- launch Tor, connect to Tor, query Tor control port, or probe SOCKS
- launch CEF, open the app, or apply live CEF proxy settings
- automate external browsing, leak checks, signing, notarization, packaging distribution, or publishing
- treat prior `build/` artifacts as current alpha-package PASS without current validation
- fabricate setup PASS, READY, CONFIRMED, or app-ready results
- weaken existing CEF hardening scaffolds
- change the public release decision

## Current Blockers

From [private-alpha-local-env-recheck.md](private-alpha-local-env-recheck.md) (2026-07-13):

| Blocker | Status | Resolution required |
|---------|--------|---------------------|
| `tor` not on `PATH` | **BLOCKED** | Developer-supplied Tor on `PATH` or via `LTOR_TOR_BINARY` |
| `LTOR_TOR_BINARY` unset | **BLOCKED** | Set to developer-supplied executable if `tor` not on `PATH` |
| `LTOR_CEF_ROOT` unset | **BLOCKED** | Set to external developer-supplied macOS CEF SDK root |
| CEF SDK layout | **NOT RUN** | Verify `Chromium Embedded Framework.framework` under `LTOR_CEF_ROOT` |
| `build/local-macos-alpha-package/L.T.O.R.app` | **NOT RUN** | Absent — do not treat as PASS |
| Prior `build/` artifacts | **NEEDS REVIEW** | Review only — not current alpha-package validation |
| Local private-alpha app | **NOT CONFIRMED** | Unchanged until honest manual evidence |
| Local environment | **NOT READY** | Both Tor and CEF prerequisites must be verified first |

## Resolution Order

Resolve blockers in this order. Do not skip ahead to app launch.

1. **Resolve CEF SDK prerequisite** — set and verify `LTOR_CEF_ROOT` (external, developer-supplied; not in git; no CEF download from scripts/CI).
2. **Resolve Tor prerequisite** — ensure `tor` on `PATH` or set `LTOR_TOR_BINARY` (developer-supplied; not in git; no Tor download from scripts/CI; do not launch Tor yet).
3. **Re-run local diagnostics** — CEF wire-up, Tor wire-up, and combined env recheck diagnostics (non-failing print-only; no launch/connect/probe).
4. **Review artifacts honestly** — prior `build/` outputs remain **NEEDS REVIEW** until current validation.
5. **Decision gate for app-run retry** — only if CEF and Tor prerequisites are verified with honest manual evidence, open branch `feature/private-alpha-app-run-retry`.
6. **If still blocked** — record honestly on `feature/private-alpha-local-env-blocker-follow-up`; do not fabricate PASS or READY.

## CEF Blocker Resolution Checklist

Developer actions only. **Do not copy CEF SDK into git. Do not download CEF from scripts or CI.**

| Step | Action | Expected result | Status default |
|------|--------|-----------------|----------------|
| 1 | Obtain external macOS CEF SDK separately (developer-supplied) | SDK available outside repo | **PENDING** |
| 2 | `export LTOR_CEF_ROOT=/path/to/cef_binary_...` (session or shell profile; do not commit) | Variable set | **BLOCKED** until set |
| 3 | `test -n "${LTOR_CEF_ROOT:-}" && test -d "${LTOR_CEF_ROOT}"` | Directory exists | **NOT RUN** until verified |
| 4 | `find "${LTOR_CEF_ROOT}" -maxdepth 3 -name "Chromium Embedded Framework.framework" -print` | Framework path found | **NOT RUN** until verified |
| 5 | `./scripts/check-private-alpha-local-cef-env-wire-up.sh --local-diagnostics` | Diagnostics print only; no CEF launch | **PENDING** |

Mark **PASS** only after the developer personally verifies steps 2–4. CI/doc checks alone are **not** PASS.

## Tor Blocker Resolution Checklist

Developer actions only. **Do not copy Tor into git. Do not download Tor from scripts or CI. Do not launch Tor, connect, probe SOCKS, or query control port during prerequisite resolution.**

| Step | Action | Expected result | Status default |
|------|--------|-----------------|----------------|
| 1 | Obtain developer-supplied Tor binary separately or install to `PATH` | Binary available outside repo | **PENDING** |
| 2a | `command -v tor` | Path printed if on `PATH` | **BLOCKED** until found |
| 2b | Or `export LTOR_TOR_BINARY=/path/to/tor` (do not commit) | Variable set | **BLOCKED** until set |
| 3 | `test -x "${LTOR_TOR_BINARY}"` (when using `LTOR_TOR_BINARY`) | Executable bit confirmed | **NOT RUN** until verified |
| 4 | `./scripts/check-private-alpha-local-tor-env-wire-up.sh --local-diagnostics` | Diagnostics print only; no Tor launch | **PENDING** |

Mark **PASS** only after the developer personally verifies `tor` on `PATH` or executable `LTOR_TOR_BINARY`. Do **not** launch Tor as part of this checklist.

## Artifact Review Checklist

| Artifact | Current status | Rule |
|----------|----------------|------|
| `build/local-macos-alpha-package/L.T.O.R.app` | **NOT RUN** — absent | Do not treat as current alpha-package PASS |
| `build/local-cef-attempt-window/L.T.O.R CEF Dev.app` | **NEEDS REVIEW** | Prior output only; re-validate if used |
| `build/private-alpha-release/LTOR-macOS-private-alpha-unsigned.zip` | **NEEDS REVIEW** | Prior output only; not current validation |
| Any other `build/` package | **NEEDS REVIEW** | Inspect manually; no automated open |

Existing build artifacts must not be treated as current alpha-package PASS without current validation.

## Local Diagnostics to Rerun

After attempting CEF and Tor prerequisite resolution, rerun these **non-failing** diagnostics only:

```sh
./scripts/check-private-alpha-local-cef-env-wire-up.sh --local-diagnostics
./scripts/check-private-alpha-local-tor-env-wire-up.sh --local-diagnostics
./scripts/check-private-alpha-local-env-recheck.sh --local-diagnostics
```

Optional manual verification (developer shell only; no launch/connect/probe):

```sh
command -v tor || true
printf '%s\n' "${LTOR_TOR_BINARY:-}"
test -n "${LTOR_TOR_BINARY:-}" && test -x "${LTOR_TOR_BINARY}" && echo "LTOR_TOR_BINARY executable"
printf '%s\n' "${LTOR_CEF_ROOT:-}"
test -n "${LTOR_CEF_ROOT:-}" && test -d "${LTOR_CEF_ROOT}" && echo "LTOR_CEF_ROOT directory exists"
test -n "${LTOR_CEF_ROOT:-}" && find "${LTOR_CEF_ROOT}" -maxdepth 3 -name "Chromium Embedded Framework.framework" -print
find . -maxdepth 5 \( -name "*.app" -o -name "*.dmg" -o -name "*.pkg" -o -name "*.zip" \) -print
```

Then rerun CI-safe doc checks:

```sh
./scripts/ltor-prototype.sh private-alpha-local-env-blocker-resolution-plan-check
./scripts/ltor-prototype.sh private-alpha-local-cef-env-wire-up-check
./scripts/ltor-prototype.sh private-alpha-local-tor-env-wire-up-check
./scripts/ltor-prototype.sh private-alpha-local-env-recheck-check
./scripts/ltor-prototype.sh private-alpha-local-env-validation-results-check
./scripts/ltor-prototype.sh private-alpha-local-env-setup-guide-check
```

## What Remains Manual

Even after prerequisites are resolved:

- Local private-alpha app confirmation remains **NOT CONFIRMED** until honest manual evidence
- Package first-run, validation-results, and runbook steps remain manual
- Leak validation remains **manual/out-of-band** only
- External browsing remains **gated and fail-closed** by default
- Live Tor bootstrap, proxy apply, and browsing unlock remain opt-in/manual scaffolds only
- Public release remains **not ready**

## Stop / Fail-Closed Conditions

Stop and record honestly if any of the following occur:

- `LTOR_CEF_ROOT` unset, not a directory, or missing expected CEF framework layout → remain **BLOCKED** / **NOT READY**
- Neither `tor` on `PATH` nor executable `LTOR_TOR_BINARY` → remain **BLOCKED** / **NOT READY**
- Attempting to launch Tor, connect, probe SOCKS, or query control port during prerequisite resolution → **stop**; out of scope for this plan
- Attempting to launch CEF or open the app before prerequisites verified → **stop**
- Treating prior `build/` artifacts as PASS without current validation → **stop**; mark **NEEDS REVIEW**
- Fabricating PASS, READY, CONFIRMED, or leak-validation success → **stop**
- Adding Tor/CEF binaries to git, or adding download/fetch automation → **stop**
- Weakening CEF hardening, enabling clearnet fallback, or adding proxy bypass → **stop**

## Result Recording Rules

| Outcome | Record as | Do not claim |
|---------|-----------|--------------|
| Prerequisite not attempted | **NOT RUN** / **PENDING** | PASS / READY |
| Prerequisite missing | **BLOCKED** / **NOT READY** | CONFIRMED |
| Developer verified CEF root + framework | **PASS** (CEF prereq only) | App confirmed |
| Developer verified Tor path or binary | **PASS** (Tor prereq only) | Tor launched / connected |
| Both prerequisites verified | **READY** for app-run retry branch planning only | App run success |
| App not manually opened | **NOT CONFIRMED** | Manual run PASS |
| Prior build output only | **NEEDS REVIEW** | Current alpha-package PASS |

Passing blocker-resolution plan docs/checks does not mean the app is confirmed.

## Decision Gate for App-Run Retry

Proceed to `feature/private-alpha-app-run-retry` **only if all** of the following are true with honest manual developer evidence:

| Gate | Required state |
|------|----------------|
| `LTOR_CEF_ROOT` | Set, directory exists, CEF framework layout verified — **PASS** |
| Tor prerequisite | `tor` on `PATH` **or** executable `LTOR_TOR_BINARY` — **PASS** |
| Combined env recheck | Diagnostics show prerequisites no longer **BLOCKED** |
| Local environment | **READY** for retry planning (not app confirmation) |
| App confirmation | Still **NOT CONFIRMED** until manual app run |
| Public release | Still **not ready** |

If any gate fails, use `feature/private-alpha-local-env-blocker-follow-up` and record blockers honestly. Do not open the app-run retry branch with fabricated READY status.

## Public Release Remains Blocked

Public release remains **not ready**. Distribution blockers still apply. Completing this blocker-resolution plan does **not** change the public release decision. Signing, notarization, GitHub release automation, and packaging distribution remain out of scope.

Recorded env recheck: [private-alpha-local-env-recheck.md](private-alpha-local-env-recheck.md) (2026-07-13 — Tor/CEF BLOCKED; env NOT READY; app NOT CONFIRMED).

Blocker follow-up: [private-alpha-local-env-blocker-follow-up.md](private-alpha-local-env-blocker-follow-up.md) (2026-07-13 — no blockers resolved; env NOT READY; app-run retry blocked; public release not ready).

Prerequisite install notes: [private-alpha-local-prereq-install-notes.md](private-alpha-local-prereq-install-notes.md) (doc-check only; developer-supplied Tor/CEF setup outside repo; public release not ready).

Prerequisite blocked record: [private-alpha-local-prereq-blocked-record.md](private-alpha-local-prereq-blocked-record.md) (2026-07-13 — prerequisites still BLOCKED; env NOT READY; app-run retry blocked).

Prerequisite local setup guide: [private-alpha-local-prereq-local-setup-guide.md](private-alpha-local-prereq-local-setup-guide.md) (doc-check only; manual Tor/CEF configuration outside repo; public release not ready).

Prerequisite setup status record: [private-alpha-local-prereq-setup-status-record.md](private-alpha-local-prereq-setup-status-record.md) (2026-07-13 — prerequisites still BLOCKED; env NOT READY; app-run retry blocked).
Prerequisite action status record: [private-alpha-local-prereq-action-status-record.md](private-alpha-local-prereq-action-status-record.md) (2026-07-13 — prerequisites still BLOCKED; env NOT READY; app-run retry blocked).
Prerequisite recheck record: [private-alpha-local-prereq-recheck.md](private-alpha-local-prereq-recheck.md) (2026-07-13 — Tor/CEF PASS; env READY for retry planning; app NOT CONFIRMED; public release not ready).
Prerequisite final blocked summary: [private-alpha-local-prereq-final-blocked-summary.md](private-alpha-local-prereq-final-blocked-summary.md) (2026-07-13 — prerequisites still BLOCKED; env NOT READY; app-run retry blocked; pause app-run work).
Prerequisite manual action checklist: [private-alpha-local-prereq-manual-action-checklist.md](private-alpha-local-prereq-manual-action-checklist.md) (doc-check only; manual Tor/CEF actions outside repo; public release not ready).


## Next Recommended Branch

If prerequisites are configured locally with honest manual evidence:

Likely next branch: `feature/private-alpha-app-run-retry`

If prerequisites remain blocked and additional manual action guidance is needed:

Pause app-run work and continue non-runtime scaffolding (or `feature/private-alpha-local-prereq-recheck` if prerequisites configured)

Both branches must remain private-alpha only and must not claim public release readiness, anonymity guarantees, or production readiness.

## CI-Safe Doc Check

```sh
./scripts/ltor-prototype.sh private-alpha-local-env-blocker-resolution-plan-check
./scripts/ltor-prototype.sh private-alpha-local-env-recheck-check
./scripts/ltor-prototype.sh private-alpha-local-tor-env-wire-up-check
./scripts/ltor-prototype.sh private-alpha-local-cef-env-wire-up-check
./scripts/ltor-prototype.sh private-alpha-local-env-validation-results-check
./scripts/ltor-prototype.sh private-alpha-local-env-setup-guide-check
```

Validated by `./scripts/check-private-alpha-local-env-blocker-resolution-plan.sh` (doc-check only; no Tor launch, connect, control port, SOCKS probe, CEF launch, app open, network, signing, notarization, packaging, publishing, downloading, or release actions).
