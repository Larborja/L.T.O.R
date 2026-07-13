# L.T.O.R Private-Alpha Local Prerequisite Install Notes

L.T.O.R is an **experimental Tor-first privacy browser prototype** in **private alpha**. This document provides **private-alpha local prerequisite notes only** — practical guidance for the developer to install and configure developer-supplied Tor and external CEF SDK **outside the repository** before attempting another private-alpha app run.

**This is not a public release.** **Public release remains not ready.** The app remains **experimental**. **Manual validation required**. It does not guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

**No PASS, READY, or CONFIRMED result is claimed unless the developer actually verified and observed the prerequisite step.** These are install/configuration notes only. They do not fabricate successful setup, app validation, Tor readiness, CEF readiness, or leak validation.

**Passing prerequisite notes checks does not mean the app is confirmed.**

## Status: Local Prerequisite Notes Only

| Aspect | Notes status |
|--------|--------------|
| Document type | Local prerequisite install notes — **not public release** |
| Recording date | 2026-07-13 |
| Public release decision | **Not ready** — remains blocked |
| Local environment ready | **NOT READY** — prerequisites still unresolved on this machine |
| Local private-alpha app confirmed | **NOT CONFIRMED** — unchanged |
| App-run retry allowed | **no** — still blocked until prerequisites verified |
| Tor on `PATH` | **BLOCKED** — not found (per [private-alpha-local-env-blocker-follow-up.md](private-alpha-local-env-blocker-follow-up.md)) |
| `LTOR_TOR_BINARY` | **BLOCKED** — unset |
| `LTOR_CEF_ROOT` | **BLOCKED** — unset |
| CEF SDK layout verified | **NOT RUN** |
| Alpha-package `L.T.O.R.app` | **NOT RUN** — absent |
| Prior `build/` artifacts | **NEEDS REVIEW** only |
| Tor binary files in Git | **Not added** — no Tor download is added to scripts/CI |
| CEF SDK files in Git | **Not added** — no CEF download is added to scripts/CI |
| Signing / notarization | **Not performed** |
| GitHub release automation | **Not used** |
| External browsing | Gated and fail-closed by default |
| Clearnet fallback | Denied |
| Proxy bypass | Denied |
| Leak validation | Manual/out-of-band only |

**Defaults to NOT RUN / PENDING / BLOCKED / NOT READY unless real manual evidence exists.**

## Scope

These notes address unresolved blockers recorded in:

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

These notes do **not**:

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

## Current Blockers

From [private-alpha-local-env-blocker-follow-up.md](private-alpha-local-env-blocker-follow-up.md) (2026-07-13):

| Blocker | Status | Notes action |
|---------|--------|--------------|
| `tor` not on `PATH` | **BLOCKED** | Install or locate developer-supplied Tor; add to `PATH` or set `LTOR_TOR_BINARY` |
| `LTOR_TOR_BINARY` unset | **BLOCKED** | Set to local executable if `tor` not on `PATH` |
| `LTOR_CEF_ROOT` unset | **BLOCKED** | Set to external macOS CEF SDK root |
| CEF SDK layout | **NOT RUN** | Verify framework under `LTOR_CEF_ROOT` after setting |
| `build/local-macos-alpha-package/L.T.O.R.app` | **NOT RUN** | Absent — do not treat as PASS |
| Prior `build/` artifacts | **NEEDS REVIEW** | Review only |
| Local environment | **NOT READY** | Both Tor and CEF prerequisites required |
| App-run retry | **Blocked** | Unchanged until prerequisites verified |

## Tor Prerequisite Notes

Tor is **developer-supplied** and **not bundled**. The developer must obtain and install Tor **outside the repository** using their own chosen method (package manager, official distribution, or local build). **Do not copy Tor into the repo. No Tor download is added to scripts/CI.**

### Option A: Tor on `PATH`

1. Install Tor to a system or user location using the developer's own method.
2. Ensure the `tor` executable is on `PATH` in the shell used for L.T.O.R work.
3. Verify with local commands below — mark **PASS** only after the developer personally confirms `command -v tor` returns a path.

### Option B: `LTOR_TOR_BINARY`

Use when `tor` is not on `PATH` but a local executable exists:

1. Locate the developer-supplied `tor` binary outside the repo.
2. `export LTOR_TOR_BINARY=/absolute/path/to/tor` (session or shell profile; **do not commit**).
3. Verify executable bit with local commands below.
4. Mark **PASS** only after the developer personally confirms `test -x "$LTOR_TOR_BINARY"`.

### Tor status defaults

| Step | Default status |
|------|----------------|
| Tor not yet installed | **PENDING** |
| `tor` not on `PATH` and `LTOR_TOR_BINARY` unset | **BLOCKED** |
| Developer verified path or binary | **PASS** (prerequisite only; not Tor launched) |

**Do not launch Tor, connect, probe SOCKS, or query control port** as part of prerequisite install notes.

## CEF Prerequisite Notes

CEF SDK is **developer-supplied / external** and **not bundled**. The developer must obtain a macOS CEF binary distribution **outside the repository** using their own chosen method. **Do not copy the CEF SDK into the repo. No CEF download is added to scripts/CI.**

1. Obtain an external macOS CEF SDK separately (developer-supplied).
2. `export LTOR_CEF_ROOT=/absolute/path/to/cef_binary_...` (session or shell profile; **do not commit**).
3. Verify directory exists and expected framework layout with local commands below.
4. Mark **PASS** only after the developer personally confirms:
   - `LTOR_CEF_ROOT` is a directory, and
   - `Chromium Embedded Framework.framework` is found within maxdepth 3.

### CEF status defaults

| Step | Default status |
|------|----------------|
| CEF SDK not yet obtained | **PENDING** |
| `LTOR_CEF_ROOT` unset | **BLOCKED** |
| Directory missing or framework not found | **FAIL** / **BLOCKED** |
| Developer verified root + framework | **PASS** (prerequisite only; not CEF launched) |

## Local Verification Commands

Developer shell only. Read-only / print-only. **No Tor launch, connect, probe, CEF launch, or app open.**

### Tor verification

```sh
command -v tor || true
printf '%s\n' "${LTOR_TOR_BINARY:-}"
test -n "${LTOR_TOR_BINARY:-}" && test -x "${LTOR_TOR_BINARY}" && echo "LTOR_TOR_BINARY executable"
```

### CEF verification

```sh
printf '%s\n' "${LTOR_CEF_ROOT:-}"
test -n "${LTOR_CEF_ROOT:-}" && test -d "${LTOR_CEF_ROOT}" && echo "LTOR_CEF_ROOT directory exists"
test -n "${LTOR_CEF_ROOT:-}" && find "${LTOR_CEF_ROOT}" -maxdepth 3 -name "Chromium Embedded Framework.framework" -print
```

### Artifact review (do not treat as PASS)

```sh
find . -maxdepth 5 \( -name "*.app" -o -name "*.dmg" -o -name "*.pkg" -o -name "*.zip" \) -print
test -d build/local-macos-alpha-package/L.T.O.R.app
```

### Optional non-failing diagnostics

```sh
./scripts/check-private-alpha-local-tor-env-wire-up.sh --local-diagnostics
./scripts/check-private-alpha-local-cef-env-wire-up.sh --local-diagnostics
./scripts/check-private-alpha-local-env-recheck.sh --local-diagnostics
```

Existing build artifacts must not be treated as current alpha-package PASS without current validation.

## What Not to Do

- Do **not** add Tor or CEF binaries to git
- Do **not** add download/fetch automation for Tor or CEF to scripts or CI
- Do **not** launch Tor, connect, probe SOCKS, or query control port during prerequisite setup
- Do **not** launch CEF or open the app before both prerequisites are verified
- Do **not** fabricate PASS, READY, or CONFIRMED without developer verification
- Do **not** treat prior `build/` outputs as current alpha-package PASS
- Do **not** weaken CEF hardening, enable clearnet fallback, or add proxy bypass
- Do **not** claim anonymity, production readiness, or high-risk browsing safety

## After Prerequisites Are Configured

When the developer believes prerequisites are set (outside this doc's default **BLOCKED** state):

1. Run local verification commands above and record results honestly.
2. Run CI-safe diagnostics/checks:
   ```sh
   ./scripts/ltor-prototype.sh private-alpha-local-tor-env-wire-up-check
   ./scripts/ltor-prototype.sh private-alpha-local-cef-env-wire-up-check
   ./scripts/ltor-prototype.sh private-alpha-local-env-recheck-check
   ```
3. Record updated status on `feature/private-alpha-local-prereq-recheck` or update blocker record honestly.
4. Only if **both** Tor and CEF prerequisites show **PASS** with manual evidence, consider `feature/private-alpha-app-run-retry`.
5. If still **BLOCKED**, keep app-run retry blocked and use `feature/private-alpha-local-prereq-blocked-record`.

## App-Run Retry Decision Gate

Proceed toward app-run retry **only if all** gates pass with honest manual developer evidence:

| Gate | Required | Current default |
|------|----------|-----------------|
| `LTOR_CEF_ROOT` set, directory exists, framework found | **PASS** | **BLOCKED** |
| `tor` on `PATH` or executable `LTOR_TOR_BINARY` | **PASS** | **BLOCKED** |
| Combined environment | **READY** for retry planning | **NOT READY** |
| App confirmation | **NOT CONFIRMED** until manual app run | **NOT CONFIRMED** |
| Public release | **not ready** | **not ready** |

App-run retry remains **blocked** on this machine until both Tor and CEF prerequisites are verified. These notes alone do not unblock retry.

## Stop / Fail-Closed Conditions

Stop and record honestly if:

- Prerequisites remain **BLOCKED** → keep **NOT READY**; do not attempt app run
- Only one of Tor or CEF is verified → partial improvement only; app-run retry still **blocked**
- Fabricating PASS, READY, or CONFIRMED → **stop**
- Launching Tor, CEF, or the app during prerequisite notes work → **stop**; out of scope
- Adding Tor/CEF to git or download automation → **stop**
- Treating prior `build/` artifacts as PASS → **stop**; mark **NEEDS REVIEW**

## Result Recording Rules

| Outcome | Record as | Do not claim |
|---------|-----------|--------------|
| Prerequisite not attempted | **NOT RUN** / **PENDING** | PASS / READY |
| Prerequisite missing | **BLOCKED** / **NOT READY** | CONFIRMED |
| Tor path or binary verified | **PASS** (Tor prereq only) | Tor launched / connected |
| CEF root + framework verified | **PASS** (CEF prereq only) | CEF launched |
| Both prerequisites verified | **READY** for prereq recheck / retry planning | App confirmed |
| App not manually opened | **NOT CONFIRMED** | Manual run PASS |

Passing prerequisite notes checks does not mean the app is confirmed.

## Public Release Remains Blocked

Public release remains **not ready**. Distribution blockers still apply. These prerequisite install notes do **not** change the public release decision.

Recorded blocker follow-up: [private-alpha-local-env-blocker-follow-up.md](private-alpha-local-env-blocker-follow-up.md) (2026-07-13 — no blockers resolved; env NOT READY; app-run retry blocked).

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

If both prerequisites are verified and combined recheck shows **READY**:

Likely next branch: `feature/private-alpha-app-run-retry`

All branches must remain private-alpha only and must not claim public release readiness, anonymity guarantees, or production readiness.

## CI-Safe Doc Check

```sh
./scripts/ltor-prototype.sh private-alpha-local-prereq-install-notes-check
./scripts/ltor-prototype.sh private-alpha-local-prereq-local-setup-guide-check
./scripts/ltor-prototype.sh private-alpha-local-prereq-setup-status-record-check
./scripts/ltor-prototype.sh private-alpha-local-prereq-manual-action-checklist-check
./scripts/ltor-prototype.sh private-alpha-local-prereq-action-status-record-check
./scripts/ltor-prototype.sh private-alpha-local-prereq-final-blocked-summary-check
./scripts/ltor-prototype.sh private-alpha-local-prereq-recheck-check
./scripts/ltor-prototype.sh private-alpha-local-prereq-blocked-record-check
./scripts/ltor-prototype.sh private-alpha-local-env-blocker-follow-up-check
./scripts/ltor-prototype.sh private-alpha-local-env-blocker-resolution-plan-check
./scripts/ltor-prototype.sh private-alpha-local-env-recheck-check
./scripts/ltor-prototype.sh private-alpha-local-tor-env-wire-up-check
./scripts/ltor-prototype.sh private-alpha-local-cef-env-wire-up-check
./scripts/ltor-prototype.sh private-alpha-local-env-validation-results-check
./scripts/ltor-prototype.sh private-alpha-local-env-setup-guide-check
```

Validated by `./scripts/check-private-alpha-local-prereq-install-notes.sh` (doc-check only; no Tor launch, connect, control port, SOCKS probe, CEF launch, app open, network, signing, notarization, packaging, publishing, downloading, or release actions).
