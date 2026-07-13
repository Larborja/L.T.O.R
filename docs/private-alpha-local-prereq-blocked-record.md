# L.T.O.R Private-Alpha Local Prerequisite Blocked Record

L.T.O.R is an **experimental Tor-first privacy browser prototype** in **private alpha**. This document records **private-alpha local prerequisite blocked record only** — honest observations after [private-alpha-local-prereq-install-notes.md](private-alpha-local-prereq-install-notes.md), confirming that developer-supplied Tor and external CEF SDK prerequisites remain **BLOCKED** on this machine and that app-run retry remains blocked.

**This is not a public release.** **Public release remains not ready.** The app remains **experimental**. **Manual validation required**. It does not guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

**No PASS, READY, or CONFIRMED result is claimed unless the developer actually verified and observed the prerequisite step.** This branch records blocked prerequisite status honestly. It does not fabricate successful setup, app validation, Tor readiness, CEF readiness, or leak validation.

**Passing prerequisite blocked-record checks does not mean the app is confirmed.**

## Status: Prerequisite Blocked Record Only

| Aspect | Blocked-record finding |
|--------|------------------------|
| Record type | Local prerequisite blocked record — **not public release** |
| Recording date | 2026-07-13 |
| Public release decision | **Not ready** — remains blocked |
| Local environment ready | **NOT READY** — prerequisites still unresolved on this machine |
| Local private-alpha app confirmed | **NOT CONFIRMED** — unchanged |
| App-run retry allowed | **no** — still blocked until prerequisites verified |
| Tor on `PATH` | **BLOCKED** — not found |
| `LTOR_TOR_BINARY` | **BLOCKED** — unset |
| `LTOR_CEF_ROOT` | **BLOCKED** — unset |
| CEF SDK layout verified | **NOT RUN** — cannot verify without `LTOR_CEF_ROOT` |
| Alpha-package `L.T.O.R.app` | **NOT RUN** — absent |
| Prior `build/` artifacts | **NEEDS REVIEW** only |
| Tor binary files in Git | **Not added** — no Tor download is added to scripts/CI |
| CEF SDK files in Git | **Not added** — no CEF download is added to scripts/CI |
| Signing / notarization | **Not performed** — no signing/notarization/release automation |
| GitHub release automation | **Not used** |
| External browsing | Gated and fail-closed by default |
| Clearnet fallback | Denied |
| Proxy bypass | Denied |
| Leak validation | Manual/out-of-band only |

**Defaults to NOT RUN / PENDING / BLOCKED / NOT READY unless real manual evidence exists.**

## Scope

This blocked record documents that prerequisites remain unresolved after:

- [private-alpha-local-prereq-install-notes.md](private-alpha-local-prereq-install-notes.md)
- [private-alpha-local-env-blocker-follow-up.md](private-alpha-local-env-blocker-follow-up.md)
- [private-alpha-local-env-blocker-resolution-plan.md](private-alpha-local-env-blocker-resolution-plan.md)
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

This blocked record does **not**:

- install, download, bundle, or vendor Tor or CEF binaries via scripts or CI
- add third-party binary downloads to scripts/CI
- bundle Tor or CEF in git — binaries are developer-supplied / external and **not bundled**
- launch Tor, connect to Tor, query Tor control port, or probe SOCKS
- launch CEF, open the app, or apply live CEF proxy settings
- automate external browsing, leak checks, signing, notarization, packaging distribution, or publishing
- treat prior `build/` artifacts as current alpha-package PASS without current validation
- fabricate setup PASS, READY, CONFIRMED, or app-ready results
- weaken existing CEF hardening scaffolds
- change the public release decision

## Previous Prerequisite Install Notes Summary

From [private-alpha-local-prereq-install-notes.md](private-alpha-local-prereq-install-notes.md) (2026-07-13):

| Topic | Install-notes guidance | Local status at recording |
|-------|------------------------|---------------------------|
| Tor on `PATH` | Install developer-supplied Tor outside repo; verify with `command -v tor` | **BLOCKED** — not found |
| `LTOR_TOR_BINARY` | Set to local executable if `tor` not on `PATH` | **BLOCKED** — unset |
| `LTOR_CEF_ROOT` | Set to external macOS CEF SDK root | **BLOCKED** — unset |
| CEF SDK layout | Verify `Chromium Embedded Framework.framework` under root | **NOT RUN** |
| Alpha-package `.app` | Do not treat absent package as PASS | **NOT RUN** — absent |
| Prior `build/` artifacts | Review only; not current PASS | **NEEDS REVIEW** |
| Local environment | Both Tor and CEF required | **NOT READY** |
| App-run retry | Blocked until both prerequisites verified | **blocked** |

Install notes documented how to configure prerequisites locally. **No prerequisite configuration was verified on this machine** during or after those notes.

## Local Commands Actually Run

Commands run on 2026-07-13 in the developer workspace (read-only / print-only; no Tor launch, connect, probe, CEF launch, or app open):

```sh
command -v tor || true
printf '%s\n' "${LTOR_TOR_BINARY:-}"
test -n "${LTOR_TOR_BINARY:-}" && test -x "${LTOR_TOR_BINARY}" && echo "LTOR_TOR_BINARY executable"
printf '%s\n' "${LTOR_CEF_ROOT:-}"
test -n "${LTOR_CEF_ROOT:-}" && test -d "${LTOR_CEF_ROOT}" && echo "LTOR_CEF_ROOT directory exists"
test -n "${LTOR_CEF_ROOT:-}" && find "${LTOR_CEF_ROOT}" -maxdepth 3 -name "Chromium Embedded Framework.framework" -print
find . -maxdepth 5 \( -name "*.app" -o -name "*.dmg" -o -name "*.pkg" -o -name "*.zip" \) -print
test -d build/local-macos-alpha-package/L.T.O.R.app
```

Optional non-failing diagnostics:

```sh
./scripts/check-private-alpha-local-prereq-blocked-record.sh --local-diagnostics
```

## Tor PATH Result

| Check | Result | Status |
|-------|--------|--------|
| `command -v tor` | No output — `tor` not found on `PATH` | **BLOCKED** |

**Unchanged** since prerequisite install notes and blocker follow-up.

## `LTOR_TOR_BINARY` Result

| Check | Result | Status |
|-------|--------|--------|
| `printf '%s\n' "${LTOR_TOR_BINARY:-}"` | Empty — variable unset | **BLOCKED** |
| Executable check | Not run — variable unset | **BLOCKED** |

**Unchanged** since prerequisite install notes and blocker follow-up.

## `LTOR_CEF_ROOT` Result

| Check | Result | Status |
|-------|--------|--------|
| `printf '%s\n' "${LTOR_CEF_ROOT:-}"` | Empty — variable unset | **BLOCKED** |
| Directory exists check | Not run — variable unset | **BLOCKED** |

**Unchanged** since prerequisite install notes and blocker follow-up.

## CEF SDK Layout Result

| Check | Result | Status |
|-------|--------|--------|
| Framework search under `LTOR_CEF_ROOT` | Not run — `LTOR_CEF_ROOT` unset | **NOT RUN** |

**Unchanged** since prerequisite install notes and blocker follow-up.

## Package / App Artifact Result

| Artifact | Result | Status |
|----------|--------|--------|
| `build/local-macos-alpha-package/L.T.O.R.app` | Absent | **NOT RUN** |
| `build/local-cef-attempt-window/L.T.O.R CEF Dev.app` | Present | **NEEDS REVIEW** |
| `build/private-alpha-release/LTOR-macOS-private-alpha-unsigned.zip` | Present | **NEEDS REVIEW** |

Existing build artifacts must not be treated as current alpha-package PASS without current validation.

## Prerequisite Change Summary

| Prerequisite | Install notes | Blocked record | Changed? |
|--------------|---------------|----------------|----------|
| Tor on `PATH` | BLOCKED | **BLOCKED** | **no** |
| `LTOR_TOR_BINARY` | BLOCKED | **BLOCKED** | **no** |
| `LTOR_CEF_ROOT` | BLOCKED | **BLOCKED** | **no** |
| CEF SDK layout | NOT RUN | **NOT RUN** | **no** |
| Alpha-package `.app` | NOT RUN | **NOT RUN** | **no** |
| Prior `build/` artifacts | NEEDS REVIEW | **NEEDS REVIEW** | **no** |
| Local environment | NOT READY | **NOT READY** | **no** |
| Local private-alpha app | NOT CONFIRMED | **NOT CONFIRMED** | **no** |

**No prerequisites were configured or verified** since install notes. The developer has not yet applied install/configuration steps with honest local evidence.

## Local Environment Readiness Decision

| Decision | Result |
|----------|--------|
| Local environment ready | **NOT READY** |
| Tor prerequisite | **BLOCKED** |
| CEF prerequisite | **BLOCKED** |
| Ready for manual app run attempt | **no** |
| Local private-alpha app confirmed | **NOT CONFIRMED** |

Do not mark **READY** unless both Tor and CEF prerequisites are verified with honest manual developer evidence.

## App-Run Retry Decision

| Gate | Required | Blocked-record result |
|------|----------|----------------------|
| `LTOR_CEF_ROOT` verified | PASS | **BLOCKED** — fail |
| Tor prerequisite verified | PASS | **BLOCKED** — fail |
| Combined prerequisites | Both PASS | **FAIL** |
| App-run retry allowed | Only when both PASS | **no** — **blocked** |

App-run retry remains **blocked**. Do not open `feature/private-alpha-app-run-retry` until both Tor and CEF prerequisites show honest **PASS** with developer verification. No app run was attempted on this branch.

## Stop / Fail-Closed Conditions

Stop and record honestly if:

- Prerequisites remain **BLOCKED** → keep **NOT READY**; do not attempt app run
- Only one of Tor or CEF is verified → partial improvement only; app-run retry still **blocked**
- Fabricating PASS, READY, or CONFIRMED → **stop**
- Launching Tor, CEF, or the app during blocked-record work → **stop**; out of scope
- Adding Tor/CEF to git or download automation → **stop**
- Treating prior `build/` artifacts as PASS → **stop**; mark **NEEDS REVIEW**
- Weakening CEF hardening, enabling clearnet fallback, or adding proxy bypass → **stop**

## Result Recording Rules

| Outcome | Record as | Do not claim |
|---------|-----------|--------------|
| Prerequisite not attempted | **NOT RUN** / **PENDING** | PASS / READY |
| Prerequisite missing | **BLOCKED** / **NOT READY** | CONFIRMED |
| Tor path or binary verified | **PASS** (Tor prereq only) | Tor launched / connected |
| CEF root + framework verified | **PASS** (CEF prereq only) | CEF launched |
| Both prerequisites verified | **READY** for prereq recheck / retry planning | App confirmed |
| App not manually opened | **NOT CONFIRMED** | Manual run PASS |

Passing prerequisite blocked-record checks does not mean the app is confirmed.

## Public Release Remains Blocked

Public release remains **not ready**. Distribution blockers still apply. Recording prerequisite blocked status does **not** change the public release decision.

Recorded prerequisite install notes: [private-alpha-local-prereq-install-notes.md](private-alpha-local-prereq-install-notes.md) (2026-07-13 — Tor/CEF BLOCKED; env NOT READY; app-run retry blocked).

Recorded blocker follow-up: [private-alpha-local-env-blocker-follow-up.md](private-alpha-local-env-blocker-follow-up.md) (2026-07-13 — no blockers resolved; env NOT READY; app-run retry blocked).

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

If both prerequisites are verified and combined recheck shows **READY**:

Likely next branch: `feature/private-alpha-app-run-retry`

All branches must remain private-alpha only and must not claim public release readiness, anonymity guarantees, or production readiness.

## CI-Safe Doc Check

```sh
./scripts/ltor-prototype.sh private-alpha-local-prereq-blocked-record-check
./scripts/ltor-prototype.sh private-alpha-local-prereq-local-setup-guide-check
./scripts/ltor-prototype.sh private-alpha-local-prereq-setup-status-record-check
./scripts/ltor-prototype.sh private-alpha-local-prereq-manual-action-checklist-check
./scripts/ltor-prototype.sh private-alpha-local-prereq-action-status-record-check
./scripts/ltor-prototype.sh private-alpha-local-prereq-final-blocked-summary-check
./scripts/ltor-prototype.sh private-alpha-local-prereq-recheck-check
./scripts/ltor-prototype.sh private-alpha-local-prereq-install-notes-check
./scripts/ltor-prototype.sh private-alpha-local-env-blocker-follow-up-check
./scripts/ltor-prototype.sh private-alpha-local-env-blocker-resolution-plan-check
./scripts/ltor-prototype.sh private-alpha-local-env-recheck-check
./scripts/ltor-prototype.sh private-alpha-local-tor-env-wire-up-check
./scripts/ltor-prototype.sh private-alpha-local-cef-env-wire-up-check
./scripts/ltor-prototype.sh private-alpha-local-env-validation-results-check
./scripts/ltor-prototype.sh private-alpha-local-env-setup-guide-check
```

Validated by `./scripts/check-private-alpha-local-prereq-blocked-record.sh` (doc-check only by default; optional `--local-diagnostics` is non-failing; no Tor launch, connect, control port, SOCKS probe, CEF launch, app open, network, signing, notarization, packaging, publishing, downloading, or release actions).
