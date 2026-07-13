# L.T.O.R Private-Alpha Local Prerequisite Manual Action Checklist

L.T.O.R is an **experimental Tor-first privacy browser prototype** in **private alpha**. This document provides **private-alpha local prerequisite manual action checklist only** — a clear ordered checklist of manual actions the developer must complete **outside the repository** before the next prerequisite recheck or any app-run retry planning.

**This is not a public release.** **Public release remains not ready.** The app remains **experimental**. **Manual validation required**. It does not guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

**No PASS, READY, or CONFIRMED result is claimed unless the developer actually verified and observed the prerequisite step.** This checklist documents manual actions only. It does not fabricate successful setup, app validation, Tor readiness, CEF readiness, or leak validation.

**Passing manual-action-checklist checks does not mean the app is confirmed.**

## Status: Manual Action Checklist Only

| Aspect | Checklist status |
|--------|----------------|
| Document type | Local prerequisite manual action checklist — **not public release** |
| Recording date | 2026-07-13 |
| Public release decision | **Not ready** — remains blocked |
| Local environment ready | **NOT READY** — prerequisites still unresolved on this machine |
| Local private-alpha app confirmed | **NOT CONFIRMED** — unchanged |
| App-run retry allowed | **no** — still blocked until prerequisites verified and rechecked |
| Tor on `PATH` | **BLOCKED** — not found (per [private-alpha-local-prereq-setup-status-record.md](private-alpha-local-prereq-setup-status-record.md)) |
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

This checklist provides ordered manual actions after:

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

This checklist does **not**:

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

Developers may acquire Tor and CEF through their own trusted local process **outside this repository**. This checklist does not prescribe or automate that acquisition.

## Current Blocked State

From [private-alpha-local-prereq-setup-status-record.md](private-alpha-local-prereq-setup-status-record.md) (2026-07-13):

| Prerequisite | Setup-status result | Checklist default |
|--------------|--------------------|-------------------|
| Tor on `PATH` | **BLOCKED** | **PENDING** until developer verifies |
| `LTOR_TOR_BINARY` | **BLOCKED** | **PENDING** until developer verifies |
| `LTOR_CEF_ROOT` | **BLOCKED** | **PENDING** until developer verifies |
| CEF SDK layout | **NOT RUN** | **PENDING** until developer verifies |
| Alpha-package `.app` | **NOT RUN** | **NOT RUN** — do not treat as PASS |
| Prior `build/` artifacts | **NEEDS REVIEW** | **NEEDS REVIEW** only |
| Local environment | **NOT READY** | **NOT READY** until both Tor and CEF PASS |
| App-run retry | **blocked** | **blocked** until prerequisites verified and rechecked |

No prerequisite configuration was verified when the setup status record was recorded. Complete the manual actions below honestly before recheck.

## Manual CEF Action Checklist

CEF SDK is **developer-supplied / external** and **not bundled**. Complete these actions manually outside the repo.

| Step | Manual action | Default status | Mark PASS only when |
|------|---------------|----------------|---------------------|
| 1 | Choose and document where the external macOS CEF SDK lives outside the repo (absolute path; do not commit) | **PENDING** | Developer has a path outside repo |
| 2 | Export `LTOR_CEF_ROOT` in the current terminal session | **PENDING** | `export LTOR_CEF_ROOT="/absolute/path/to/cef_binary_<version>_macos<arch>"` |
| 3 | Verify `LTOR_CEF_ROOT` directory exists | **NOT RUN** | `test -d "$LTOR_CEF_ROOT"` succeeds |
| 4 | Verify `Chromium Embedded Framework.framework` exists under CEF SDK root (maxdepth 3) | **NOT RUN** | `find` returns framework path |

Example verification commands (read-only; no CEF launch):

```sh
printf '%s\n' "${LTOR_CEF_ROOT:-}"
test -n "${LTOR_CEF_ROOT:-}" && test -d "${LTOR_CEF_ROOT}" && echo "LTOR_CEF_ROOT directory exists"
test -n "${LTOR_CEF_ROOT:-}" && find "${LTOR_CEF_ROOT}" -maxdepth 3 -name "Chromium Embedded Framework.framework" -print
```

**Do not copy CEF SDK into git. Do not launch CEF** during checklist work.

## Manual Tor Action Checklist

Tor is **developer-supplied** and **not bundled**. Complete these actions manually outside the repo.

| Step | Manual action | Default status | Mark PASS only when |
|------|---------------|----------------|---------------------|
| 5 | Choose whether Tor will be found through `PATH` or `LTOR_TOR_BINARY` | **PENDING** | Developer chose Option A or B |
| 6a | Option A: ensure `tor` is on `PATH` in current terminal | **BLOCKED** | `command -v tor` returns a path |
| 6b | Option B: export `LTOR_TOR_BINARY` if PATH Tor is not used | **BLOCKED** | `export LTOR_TOR_BINARY="/absolute/path/to/tor"` |
| 7 | Verify Tor executable path only (do not launch Tor) | **NOT RUN** | `test -x "$LTOR_TOR_BINARY"` or `command -v tor` succeeds |

Example verification commands (read-only; no Tor launch, connect, or probe):

```sh
command -v tor || true
printf '%s\n' "${LTOR_TOR_BINARY:-}"
test -n "${LTOR_TOR_BINARY:-}" && test -x "${LTOR_TOR_BINARY}" && echo "LTOR_TOR_BINARY executable"
```

**Do not launch Tor, connect, probe SOCKS, or query control port** during checklist work.

## Verification and Diagnostics Checklist

After completing CEF and Tor manual actions, rerun optional non-failing diagnostics:

| Step | Manual action | Default status |
|------|---------------|----------------|
| 8 | Run `./scripts/check-private-alpha-local-cef-env-wire-up.sh --local-diagnostics` | **NOT RUN** |
| 9 | Run `./scripts/check-private-alpha-local-tor-env-wire-up.sh --local-diagnostics` | **NOT RUN** |
| 10 | Run `./scripts/check-private-alpha-local-env-recheck.sh --local-diagnostics` | **NOT RUN** |
| 11 | Record honest results on `feature/private-alpha-local-prereq-recheck` if both prerequisites PASS | **NOT RUN** |
| 12 | Only consider app-run retry after both prerequisites are **PASS** and recheck recorded | **blocked** |

Diagnostics are non-failing and do not launch Tor, CEF, or the app.

Optional artifact review (do not treat as PASS):

```sh
find . -maxdepth 5 \( -name "*.app" -o -name "*.dmg" -o -name "*.pkg" -o -name "*.zip" \) -print
test -d build/local-macos-alpha-package/L.T.O.R.app
```

Existing build artifacts must not be treated as current alpha-package PASS without current validation.

## App-Run Retry Decision Gate

Proceed toward app-run retry **only if all** gates pass with honest manual developer evidence:

| Gate | Required | Current default |
|------|----------|-----------------|
| `LTOR_CEF_ROOT` set, directory exists, framework found | **PASS** | **BLOCKED** |
| `tor` on `PATH` or executable `LTOR_TOR_BINARY` | **PASS** | **BLOCKED** |
| Combined environment | **READY** for retry planning | **NOT READY** |
| Prerequisite recheck recorded | **PASS** on recheck branch | **NOT RUN** |
| App confirmation | **NOT CONFIRMED** until manual app run | **NOT CONFIRMED** |
| Public release | **not ready** | **not ready** |

App-run retry remains **blocked** until both Tor and CEF prerequisites are verified and recorded on a prerequisite recheck branch. Only after recheck **PASS** should `feature/private-alpha-app-run-retry` be considered.

If only one prerequisite is verified, record partial improvement only — app-run retry still **blocked**.

## What Not to Do

- Do **not** add Tor or CEF binaries to git
- Do **not** add download URLs, package-manager install commands, or fetch automation to scripts or CI
- Do **not** use automated installers or scripts that edit shell profiles
- Do **not** launch Tor, connect, probe SOCKS, or query control port
- Do **not** launch CEF or open the app
- Do **not** run network, leak, or smoke-test commands from this checklist
- Do **not** fabricate PASS, READY, or CONFIRMED without developer verification
- Do **not** treat prior `build/` outputs as current alpha-package PASS
- Do **not** weaken CEF hardening, enable clearnet fallback, or add proxy bypass
- Do **not** claim anonymity, production readiness, or high-risk browsing safety

## Stop / Fail-Closed Conditions

Stop and record honestly if:

- Prerequisites remain **BLOCKED** after manual actions → keep **NOT READY**; do not attempt app run
- Only one of Tor or CEF is verified → partial improvement only; app-run retry still **blocked**
- Fabricating PASS, READY, or CONFIRMED → **stop**
- Launching Tor, CEF, or the app during checklist work → **stop**; out of scope
- Adding Tor/CEF to git or download automation → **stop**
- Treating prior `build/` artifacts as PASS → **stop**; mark **NEEDS REVIEW**
- Adding download URLs or package-manager install commands to repo docs/scripts → **stop**

## Result Recording Rules

| Outcome | Record as | Do not claim |
|---------|-----------|--------------|
| Action not attempted | **NOT RUN** / **PENDING** | PASS / READY |
| Prerequisite missing | **BLOCKED** / **NOT READY** | CONFIRMED |
| Tor path or binary verified | **PASS** (Tor prereq only) | Tor launched / connected |
| CEF root + framework verified | **PASS** (CEF prereq only) | CEF launched |
| Both prerequisites verified | **READY** for prereq recheck / retry planning | App confirmed |
| App not manually opened | **NOT CONFIRMED** | Manual run PASS |

Passing manual-action-checklist checks does not mean the app is confirmed.

## Public Release Remains Blocked

Public release remains **not ready**. Distribution blockers still apply. This manual action checklist does **not** change the public release decision.

Recorded setup status record: [private-alpha-local-prereq-setup-status-record.md](private-alpha-local-prereq-setup-status-record.md) (2026-07-13 — Tor/CEF BLOCKED; env NOT READY; app-run retry blocked).

Recorded local setup guide: [private-alpha-local-prereq-local-setup-guide.md](private-alpha-local-prereq-local-setup-guide.md) (doc-check only; manual Tor/CEF configuration outside repo).

Recorded prerequisite action status record: [private-alpha-local-prereq-action-status-record.md](private-alpha-local-prereq-action-status-record.md) (2026-07-13 — prerequisites still BLOCKED; env NOT READY; app-run retry blocked).

Recorded prerequisite final blocked summary: [private-alpha-local-prereq-final-blocked-summary.md](private-alpha-local-prereq-final-blocked-summary.md) (2026-07-13 — pause app-run work; prerequisites still BLOCKED; public release not ready).

Recorded prerequisite recheck: [private-alpha-local-prereq-recheck.md](private-alpha-local-prereq-recheck.md) (2026-07-13 — Tor/CEF PASS; env READY for retry planning; app NOT CONFIRMED; public release not ready).

## Next Recommended Branch

If prerequisites are configured locally with honest manual evidence after completing this checklist:

Likely next branch: `feature/private-alpha-app-run-retry`

If prerequisites remain blocked after manual actions:

Pause app-run work and continue non-runtime scaffolding (or `feature/private-alpha-local-prereq-recheck` if prerequisites configured)

If both prerequisites are verified and combined recheck shows **READY**:

Likely next branch: `feature/private-alpha-app-run-retry`

All branches must remain private-alpha only and must not claim public release readiness, anonymity guarantees, or production readiness.

## CI-Safe Doc Check

```sh
./scripts/ltor-prototype.sh private-alpha-local-prereq-manual-action-checklist-check
./scripts/ltor-prototype.sh private-alpha-local-prereq-action-status-record-check
./scripts/ltor-prototype.sh private-alpha-local-prereq-final-blocked-summary-check
./scripts/ltor-prototype.sh private-alpha-local-prereq-recheck-check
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

Validated by `./scripts/check-private-alpha-local-prereq-manual-action-checklist.sh` (doc-check only by default; optional `--local-diagnostics` is non-failing; no Tor launch, connect, control port, SOCKS probe, CEF launch, app open, network, signing, notarization, packaging, publishing, downloading, or release actions).
