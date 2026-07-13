# L.T.O.R Private-Alpha Local Prerequisite Local Setup Guide

L.T.O.R is an **experimental Tor-first privacy browser prototype** in **private alpha**. This document provides **private-alpha local prerequisite local setup guide only** — clearer step-by-step guidance for the developer to manually configure developer-supplied Tor and external CEF SDK **outside the repository** before prerequisite recheck or any app-run retry planning.

**This is not a public release.** **Public release remains not ready.** The app remains **experimental**. **Manual validation required**. It does not guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

**No PASS, READY, or CONFIRMED result is claimed unless the developer actually verified and observed the prerequisite step.** This guide documents local-only setup steps only. It does not fabricate successful setup, app validation, Tor readiness, CEF readiness, or leak validation.

**Passing local setup guide checks does not mean the app is confirmed.**

## Status: Local Setup Guide Only

| Aspect | Guide status |
|--------|--------------|
| Document type | Local prerequisite setup guide — **not public release** |
| Recording date | 2026-07-13 |
| Public release decision | **Not ready** — remains blocked |
| Local environment ready | **NOT READY** — prerequisites still unresolved on this machine |
| Local private-alpha app confirmed | **NOT CONFIRMED** — unchanged |
| App-run retry allowed | **no** — still blocked until prerequisites verified |
| Tor on `PATH` | **BLOCKED** — not found (per [private-alpha-local-prereq-blocked-record.md](private-alpha-local-prereq-blocked-record.md)) |
| `LTOR_TOR_BINARY` | **BLOCKED** — unset |
| `LTOR_CEF_ROOT` | **BLOCKED** — unset |
| CEF SDK layout verified | **NOT RUN** |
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

This guide provides clearer local-only setup steps after:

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

This guide does **not**:

- install, download, bundle, or vendor Tor or CEF binaries via scripts or CI
- add third-party binary downloads, download URLs, or package-manager install commands to scripts/CI
- bundle Tor or CEF in git — binaries are developer-supplied / external and **not bundled**
- launch Tor, connect to Tor, query Tor control port, or probe SOCKS
- launch CEF, open the app, or apply live CEF proxy settings
- edit shell profiles from scripts or CI
- automate external browsing, leak checks, signing, notarization, packaging distribution, or publishing
- treat prior `build/` artifacts as current alpha-package PASS without current validation
- fabricate setup PASS, READY, CONFIRMED, or app-ready results
- weaken existing CEF hardening scaffolds
- change the public release decision

Developers may acquire Tor and CEF through their own trusted local process **outside this repository**. This guide does not prescribe or automate that acquisition.

## Current Blocked State

From [private-alpha-local-prereq-blocked-record.md](private-alpha-local-prereq-blocked-record.md) (2026-07-13):

| Prerequisite | Blocked-record status | Setup action |
|--------------|----------------------|--------------|
| Tor on `PATH` | **BLOCKED** | Configure Option A or B below |
| `LTOR_TOR_BINARY` | **BLOCKED** | Configure Option B if `tor` not on `PATH` |
| `LTOR_CEF_ROOT` | **BLOCKED** | Set to external macOS CEF SDK root |
| CEF SDK layout | **NOT RUN** | Verify framework after setting `LTOR_CEF_ROOT` |
| Alpha-package `.app` | **NOT RUN** | Absent — do not treat as PASS |
| Prior `build/` artifacts | **NEEDS REVIEW** | Review only |
| Local environment | **NOT READY** | Both Tor and CEF required |
| App-run retry | **blocked** | Unchanged until prerequisites verified |

No prerequisite configuration was verified when the blocked record was recorded. This guide helps the developer resolve blockers manually.

## Choose External Local Prerequisite Locations

Choose directories **outside the repository** before configuring environment variables:

| Purpose | Example location pattern | Notes |
|---------|-------------------------|-------|
| Developer-installed Tor (Option B) | `/Users/<you>/local/tor/bin/tor` | Use absolute path; **do not copy into repo** |
| External macOS CEF SDK | `/Users/<you>/local/cef/cef_binary_<version>_macos<arch>` | SDK root only; **do not copy into repo** |

Replace placeholder paths with your own absolute paths. Do not commit paths or binaries to git.

## Configure Tor Locally

Tor is **developer-supplied** and **not bundled**. Obtain Tor through your own trusted local process outside this repository.

### Option A: `tor` on `PATH`

1. Ensure a `tor` executable exists on your machine outside the repo (your own method).
2. Add its directory to `PATH` in the shell used for L.T.O.R work.
3. Verify with commands below — mark **PASS** only after `command -v tor` returns a path.
4. **Do not launch Tor** during prerequisite setup.

### Option B: `LTOR_TOR_BINARY`

Use when `tor` is not on `PATH` but a local executable exists:

1. Locate the developer-supplied `tor` binary outside the repo.
2. Use temporary export commands below (or optional shell profile — developer edits manually).
3. Verify executable bit with commands below.
4. Mark **PASS** only after `test -x "$LTOR_TOR_BINARY"`.
5. **Do not launch Tor** during prerequisite setup.

### Tor setup defaults

| Step | Default status |
|------|----------------|
| Tor not yet obtained | **PENDING** |
| `tor` not on `PATH` and `LTOR_TOR_BINARY` unset | **BLOCKED** |
| Developer verified path or binary | **PASS** (prerequisite only; not Tor launched) |

## Configure CEF Locally

CEF SDK is **developer-supplied / external** and **not bundled**. Obtain a macOS CEF binary distribution through your own trusted local process outside this repository.

1. Place or reference the external macOS CEF SDK outside the repo (developer-supplied).
2. Set `LTOR_CEF_ROOT` to the SDK root directory (temporary export or optional shell profile).
3. Verify directory exists and `Chromium Embedded Framework.framework` is found within maxdepth 3.
4. Mark **PASS** only after developer personally confirms root + framework.
5. **Do not copy the CEF SDK into git. Do not launch CEF** during prerequisite setup.

### CEF setup defaults

| Step | Default status |
|------|----------------|
| CEF SDK not yet obtained | **PENDING** |
| `LTOR_CEF_ROOT` unset | **BLOCKED** |
| Directory missing or framework not found | **FAIL** / **BLOCKED** |
| Developer verified root + framework | **PASS** (prerequisite only; not CEF launched) |

## Temporary Environment Variables for Current Terminal

Use these in the **current terminal session only** for quick verification. Replace placeholder paths with your absolute paths. **Do not commit** these values.

```sh
export LTOR_TOR_BINARY="/absolute/path/to/tor"
export LTOR_CEF_ROOT="/absolute/path/to/cef_binary_<version>_macos<arch>"
```

If using Option A (`tor` on `PATH`), you may omit `LTOR_TOR_BINARY` when `command -v tor` succeeds.

Unset for a clean retest:

```sh
unset LTOR_TOR_BINARY
unset LTOR_CEF_ROOT
```

## Optional Local Shell Profile Note

To persist variables across terminal sessions, the developer may **manually** add exports to their own shell profile (for example `~/.zshrc` or `~/.bash_profile`):

```sh
# Example only — developer edits manually; do not commit paths
export LTOR_TOR_BINARY="/absolute/path/to/tor"
export LTOR_CEF_ROOT="/absolute/path/to/cef_binary_<version>_macos<arch>"
```

**Scripts and CI must not edit shell profiles.** Reload the profile or open a new terminal after manual edits.

## Verification Commands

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

Existing build artifacts must not be treated as current alpha-package PASS without current validation.

## Diagnostics to Rerun

After configuring prerequisites locally, rerun optional non-failing diagnostics:

```sh
./scripts/check-private-alpha-local-tor-env-wire-up.sh --local-diagnostics
./scripts/check-private-alpha-local-cef-env-wire-up.sh --local-diagnostics
./scripts/check-private-alpha-local-env-recheck.sh --local-diagnostics
```

Then run CI-safe doc checks:

```sh
./scripts/ltor-prototype.sh private-alpha-local-tor-env-wire-up-check
./scripts/ltor-prototype.sh private-alpha-local-cef-env-wire-up-check
./scripts/ltor-prototype.sh private-alpha-local-env-recheck-check
```

Mark results honestly. Diagnostics are non-failing and do not launch Tor, CEF, or the app.

## App-Run Retry Decision Gate

Proceed toward app-run retry **only if all** gates pass with honest manual developer evidence:

| Gate | Required | Current default |
|------|----------|-----------------|
| `LTOR_CEF_ROOT` set, directory exists, framework found | **PASS** | **BLOCKED** |
| `tor` on `PATH` or executable `LTOR_TOR_BINARY` | **PASS** | **BLOCKED** |
| Combined environment | **READY** for retry planning | **NOT READY** |
| Prerequisite recheck recorded | **PASS** on `feature/private-alpha-local-prereq-recheck` | **NOT RUN** |
| App confirmation | **NOT CONFIRMED** until manual app run | **NOT CONFIRMED** |
| Public release | **not ready** | **not ready** |

App-run retry remains **blocked** until both Tor and CEF prerequisites are verified and recorded on a prerequisite recheck branch. Only after recheck **PASS** should `feature/private-alpha-app-run-retry` be considered.

If prerequisites remain **BLOCKED** after setup attempts, update the blocked record or setup status record honestly — do not fabricate PASS.

## What Not to Do

- Do **not** add Tor or CEF binaries to git
- Do **not** add download URLs, package-manager install commands, or fetch automation for Tor or CEF to scripts or CI
- Do **not** launch Tor, connect, probe SOCKS, or query control port during setup
- Do **not** launch CEF or open the app before both prerequisites are verified
- Do **not** edit shell profiles from scripts or CI
- Do **not** fabricate PASS, READY, or CONFIRMED without developer verification
- Do **not** treat prior `build/` outputs as current alpha-package PASS
- Do **not** weaken CEF hardening, enable clearnet fallback, or add proxy bypass
- Do **not** claim anonymity, production readiness, or high-risk browsing safety

## Stop / Fail-Closed Conditions

Stop and record honestly if:

- Prerequisites remain **BLOCKED** after setup attempts → keep **NOT READY**; do not attempt app run
- Only one of Tor or CEF is verified → partial improvement only; app-run retry still **blocked**
- Fabricating PASS, READY, or CONFIRMED → **stop**
- Launching Tor, CEF, or the app during setup guide work → **stop**; out of scope
- Adding Tor/CEF to git or download automation → **stop**
- Treating prior `build/` artifacts as PASS → **stop**; mark **NEEDS REVIEW**
- Adding download URLs or package-manager install commands to repo docs/scripts → **stop**

## Result Recording Rules

| Outcome | Record as | Do not claim |
|---------|-----------|--------------|
| Prerequisite not attempted | **NOT RUN** / **PENDING** | PASS / READY |
| Prerequisite missing | **BLOCKED** / **NOT READY** | CONFIRMED |
| Tor path or binary verified | **PASS** (Tor prereq only) | Tor launched / connected |
| CEF root + framework verified | **PASS** (CEF prereq only) | CEF launched |
| Both prerequisites verified | **READY** for prereq recheck / retry planning | App confirmed |
| App not manually opened | **NOT CONFIRMED** | Manual run PASS |

Passing local setup guide checks does not mean the app is confirmed.

## Public Release Remains Blocked

Public release remains **not ready**. Distribution blockers still apply. This local setup guide does **not** change the public release decision.

Recorded prerequisite blocked record: [private-alpha-local-prereq-blocked-record.md](private-alpha-local-prereq-blocked-record.md) (2026-07-13 — Tor/CEF BLOCKED; env NOT READY; app-run retry blocked).

Recorded prerequisite install notes: [private-alpha-local-prereq-install-notes.md](private-alpha-local-prereq-install-notes.md) (doc-check only; developer-supplied Tor/CEF setup outside repo).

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
./scripts/ltor-prototype.sh private-alpha-local-prereq-local-setup-guide-check
./scripts/ltor-prototype.sh private-alpha-local-prereq-setup-status-record-check
./scripts/ltor-prototype.sh private-alpha-local-prereq-manual-action-checklist-check
./scripts/ltor-prototype.sh private-alpha-local-prereq-action-status-record-check
./scripts/ltor-prototype.sh private-alpha-local-prereq-final-blocked-summary-check
./scripts/ltor-prototype.sh private-alpha-local-prereq-recheck-check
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

Validated by `./scripts/check-private-alpha-local-prereq-local-setup-guide.sh` (doc-check only by default; optional `--local-diagnostics` is non-failing; no Tor launch, connect, control port, SOCKS probe, CEF launch, app open, network, signing, notarization, packaging, publishing, downloading, or release actions).
