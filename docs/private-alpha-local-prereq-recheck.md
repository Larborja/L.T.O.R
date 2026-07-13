# L.T.O.R Private-Alpha Local Prerequisite Recheck

L.T.O.R is an **experimental Tor-first privacy browser prototype** in **private alpha**. This document records **private-alpha local prerequisite recheck only** — honest observations after [private-alpha-local-prereq-final-blocked-summary.md](private-alpha-local-prereq-final-blocked-summary.md), stating whether developer-supplied Tor and external CEF SDK prerequisites are now configured on this machine.

**This is not a public release.** **Public release remains not ready.** The app remains **experimental**. **Manual validation required**. It does not guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

**Tor and CEF prerequisites are now locally configured** on this machine per manual developer diagnostics. This recheck records prerequisite **PASS** only. It does **not** confirm the app, browsing, Tor bootstrap, proxy application, or leak safety.

**Passing prerequisite recheck checks does not mean the app is confirmed.**

## Status: Prerequisite Recheck Only

| Aspect | Recheck finding |
|--------|----------------|
| Document type | Local prerequisite recheck — **not public release** |
| Recording date | 2026-07-13 |
| Public release decision | **Not ready** — remains blocked |
| Local environment ready | **READY** — for app-run retry planning only |
| Local private-alpha app confirmed | **NOT CONFIRMED** — unchanged |
| App-run retry on this branch | **no** — allowed only on separate follow-up branch |
| Tor on `PATH` | **NOT FOUND** — acceptable; `LTOR_TOR_BINARY` used |
| `LTOR_TOR_BINARY` | **PASS** — set and executable |
| Tor prerequisite | **PASS** via `LTOR_TOR_BINARY` |
| `LTOR_CEF_ROOT` | **PASS** — set; directory exists |
| CEF SDK layout verified | **PASS** — Release and Debug frameworks found |
| CEF prerequisite | **PASS** via `LTOR_CEF_ROOT` |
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

This prerequisite recheck documents configuration status after:

- [private-alpha-local-prereq-final-blocked-summary.md](private-alpha-local-prereq-final-blocked-summary.md)
- [private-alpha-local-prereq-action-status-record.md](private-alpha-local-prereq-action-status-record.md)
- [private-alpha-local-prereq-manual-action-checklist.md](private-alpha-local-prereq-manual-action-checklist.md)
- [private-alpha-local-prereq-setup-status-record.md](private-alpha-local-prereq-setup-status-record.md)
- [private-alpha-local-prereq-local-setup-guide.md](private-alpha-local-prereq-local-setup-guide.md)
- [private-alpha-local-prereq-blocked-record.md](private-alpha-local-prereq-blocked-record.md)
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

This prerequisite recheck does **not**:

- run the app, launch Tor, launch CEF, or open the app
- connect to Tor, query Tor control port, or probe SOCKS
- run network, DNS, IP, WebRTC, leak, or smoke tests
- apply live CEF proxy settings or unlock external browsing
- package, sign, notarize, or publish
- confirm app validation, browsing, Tor bootstrap, proxy application, or leak safety
- bundle Tor or CEF in git — binaries are developer-supplied / external and **not bundled**
- change the public release decision

## Previous Final Blocked Summary

From [private-alpha-local-prereq-final-blocked-summary.md](private-alpha-local-prereq-final-blocked-summary.md) (2026-07-13):

| Topic | Final blocked finding | Recheck result |
|-------|----------------------|----------------|
| Tor on `PATH` | **BLOCKED** | **NOT FOUND** — acceptable |
| `LTOR_TOR_BINARY` | **BLOCKED** | **PASS** |
| `LTOR_CEF_ROOT` | **BLOCKED** | **PASS** |
| CEF SDK layout | **NOT RUN** | **PASS** |
| Local environment | **NOT READY** | **READY** for retry planning |
| App-run retry | **blocked** | allowed on **next branch only** |
| Local private-alpha app | **NOT CONFIRMED** | **NOT CONFIRMED** |

## Local Diagnostics Actually Run

Commands run manually in the developer Terminal session on 2026-07-13 (read-only / print-only; no Tor launch, connect, probe, CEF launch, app open, or network tests):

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
./scripts/check-private-alpha-local-prereq-recheck.sh --local-diagnostics
./scripts/check-private-alpha-local-tor-env-wire-up.sh --local-diagnostics
./scripts/check-private-alpha-local-cef-env-wire-up.sh --local-diagnostics
./scripts/check-private-alpha-local-env-recheck.sh --local-diagnostics
```

## Tor PATH Result

| Check | Result | Status |
|-------|--------|--------|
| `command -v tor` | No output — `tor` not found on `PATH` | **NOT FOUND** |

`tor` not on `PATH` is **acceptable** when `LTOR_TOR_BINARY` is set and executable.

## `LTOR_TOR_BINARY` Result

| Check | Result | Status |
|-------|--------|--------|
| `printf '%s\n' "${LTOR_TOR_BINARY:-}"` | `/Users/larborja/Developer/ltor-local-prereqs/tor/tor/tor` | **PASS** |
| Executable check | `LTOR_TOR_BINARY executable` | **PASS** |

Tor prerequisite: **PASS** via `LTOR_TOR_BINARY`. This does **not** confirm Tor bootstrap, connection, or proxy application.

## `LTOR_CEF_ROOT` Result

| Check | Result | Status |
|-------|--------|--------|
| `printf '%s\n' "${LTOR_CEF_ROOT:-}"` | `/Users/larborja/Developer/ltor-local-prereqs/cef/cef_binary_150.0.11+gb887805+chromium-150.0.7871.115_macosarm64` | **PASS** |
| Directory exists check | `LTOR_CEF_ROOT directory exists` | **PASS** |

CEF prerequisite path is outside the repository. No CEF files were added to git.

## CEF SDK Layout Result

| Check | Result | Status |
|-------|--------|--------|
| Release framework | `.../Release/Chromium Embedded Framework.framework` | **PASS** |
| Debug framework | `.../Debug/Chromium Embedded Framework.framework` | **PASS** |

Framework paths observed:

- `/Users/larborja/Developer/ltor-local-prereqs/cef/cef_binary_150.0.11+gb887805+chromium-150.0.7871.115_macosarm64/Release/Chromium Embedded Framework.framework`
- `/Users/larborja/Developer/ltor-local-prereqs/cef/cef_binary_150.0.11+gb887805+chromium-150.0.7871.115_macosarm64/Debug/Chromium Embedded Framework.framework`

CEF SDK layout verified. This does **not** confirm CEF launch or proxy application.

## Package / App Artifact Result

| Artifact | Result | Status |
|----------|--------|--------|
| `build/local-macos-alpha-package/L.T.O.R.app` | Absent | **NOT RUN** |
| Prior `build/` artifacts | Present from earlier work | **NEEDS REVIEW** only |

Existing build artifacts must not be treated as current alpha-package PASS without current validation.

## Combined Environment Recheck Result

| Prerequisite | Result | Notes |
|--------------|--------|-------|
| Tor via `LTOR_TOR_BINARY` | **PASS** | Executable path verified only |
| CEF via `LTOR_CEF_ROOT` | **PASS** | Directory and frameworks verified only |
| Combined local environment | **READY** | For app-run retry **planning** only |
| Local private-alpha app | **NOT CONFIRMED** | No app run on this branch |
| App-run retry on this branch | **no** | Separate follow-up branch only |
| Public release | **not ready** | Remains blocked |

## App-Run Retry Decision

| Gate | Required | Recheck result |
|------|----------|----------------|
| `LTOR_CEF_ROOT` verified | **PASS** | **PASS** |
| Tor prerequisite verified | **PASS** | **PASS** via `LTOR_TOR_BINARY` |
| Combined prerequisites | Both **PASS** | **PASS** |
| Prerequisite recheck recorded | This document | **PASS** |
| App-run retry on this branch | **no** | **not run** |
| App-run retry allowed | Next branch only | `feature/private-alpha-app-run-retry` |
| App confirmation | Manual app run | **NOT CONFIRMED** |
| Public release | **not ready** | **blocked** |

App-run retry is now allowed **only as a separate follow-up branch** (`feature/private-alpha-app-run-retry`). **Do not run the app on this branch.** No Tor launch, CEF launch, app open, or network tests were performed during this recheck.

## What This Recheck Does Not Confirm

| Claim | Status |
|-------|--------|
| App confirmed | **NOT CONFIRMED** |
| Browsing works | **NOT CONFIRMED** |
| Tor bootstrap | **NOT CONFIRMED** |
| Proxy application | **NOT CONFIRMED** |
| Leak safety | **NOT CONFIRMED** |
| Public release decision | **not ready** |
| Anonymity guarantee | **denied** — does not guarantee anonymity |
| Production readiness | **denied** — not production ready |

## Stop / Fail-Closed Conditions

Stop and record honestly if:

- Fabricating app confirmation, browsing PASS, or leak safety → **stop**
- Launching Tor, CEF, or the app during recheck work → **stop**; out of scope
- Running network, DNS, IP, WebRTC, or leak tests → **stop**
- Treating prior `build/` artifacts as PASS → **stop**; mark **NEEDS REVIEW**
- Claiming release readiness → **stop**
- Running app on this branch instead of follow-up branch → **stop**

## Result Recording Rules

| Outcome | Record as | Do not claim |
|---------|-----------|--------------|
| Tor path verified only | **PASS** (Tor prereq) | Tor launched / connected |
| CEF root + framework verified | **PASS** (CEF prereq) | CEF launched |
| Both prerequisites verified | **READY** for retry planning | App confirmed |
| App not manually opened | **NOT CONFIRMED** | Manual run PASS |
| Public release | **not ready** | Production ready |

Passing prerequisite recheck checks does not mean the app is confirmed.

## Public Release Remains Blocked

Public release remains **not ready**. Distribution blockers still apply. This prerequisite recheck does **not** change the public release decision.

Recorded final blocked summary: [private-alpha-local-prereq-final-blocked-summary.md](private-alpha-local-prereq-final-blocked-summary.md) (2026-07-13 — pause app-run work; prerequisites were BLOCKED; public release not ready).

## Next Recommended Branch

If both prerequisites remain verified and app-run retry planning is needed:

Likely next branch: `feature/private-alpha-app-run-retry`

App-run retry must remain a **separate follow-up branch**. Do not run the app on the prerequisite recheck branch.

All branches must remain private-alpha only and must not claim public release readiness, anonymity guarantees, or production readiness.

## CI-Safe Doc Check

```sh
./scripts/ltor-prototype.sh private-alpha-local-prereq-recheck-check
./scripts/ltor-prototype.sh private-alpha-local-prereq-final-blocked-summary-check
./scripts/ltor-prototype.sh private-alpha-local-prereq-action-status-record-check
./scripts/ltor-prototype.sh private-alpha-local-prereq-manual-action-checklist-check
./scripts/ltor-prototype.sh private-alpha-local-prereq-setup-status-record-check
./scripts/ltor-prototype.sh private-alpha-local-prereq-local-setup-guide-check
./scripts/ltor-prototype.sh private-alpha-local-prereq-blocked-record-check
./scripts/ltor-prototype.sh private-alpha-local-prereq-install-notes-check
./scripts/ltor-prototype.sh private-alpha-local-env-blocker-follow-up-check
./scripts/ltor-prototype.sh private-alpha-local-env-blocker-resolution-plan-check
./scripts/ltor-prototype.sh private-alpha-local-env-recheck-check
./scripts/ltor-prototype.sh private-alpha-local-tor-env-wire-up-check
./scripts/ltor-prototype.sh private-alpha-local-cef-env-wire-up-check
./scripts/ltor-prototype.sh private-alpha-local-env-validation-results-check
./scripts/ltor-prototype.sh private-alpha-local-env-setup-guide-check
```

Validated by `./scripts/check-private-alpha-local-prereq-recheck.sh` (doc-check only by default; optional `--local-diagnostics` is non-failing; no Tor launch, connect, control port, SOCKS probe, CEF launch, app open, network, signing, notarization, packaging, publishing, downloading, or release actions).
