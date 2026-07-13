# L.T.O.R Private-Alpha Local Tor Environment Wire-Up

L.T.O.R is an **experimental Tor-first privacy browser prototype** in **private alpha**. This document is a **private-alpha local Tor environment wire-up guide/checkpoint only** — conservative documentation and CI-safe checking so the next manual app run can use a **developer-supplied local Tor binary** consistently through `PATH` or `LTOR_TOR_BINARY`, based on [private-alpha-local-env-validation-results.md](private-alpha-local-env-validation-results.md), [private-alpha-local-cef-env-wire-up.md](private-alpha-local-cef-env-wire-up.md), and upstream scaffolds.

**This is not a public release.** **Public release remains not ready.** The app remains **experimental**. **Manual validation required**. It does not guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

This branch adds **local Tor environment wire-up documentation and CI-safe checking only**. It does not create a public release, add signing, add notarization, add GitHub release automation, bundle Tor binary files, add Tor binary files to Git, download Tor, add third-party binary downloads, launch Tor, connect to Tor, query Tor control port, probe SOCKS, launch CEF, open the app, automate external browsing, automate leak checks, automate packaging distribution, fabricate successful Tor setup, or make public release claims.

**Passing Tor env docs/checks does not mean the app is confirmed.** **No PASS or CONFIRMED result may be marked unless the developer actually verified and observed the Tor setup step.** If setup evidence is absent, all real Tor wire-up result fields must remain **NOT RUN**, **PENDING**, or **BLOCKED**.

## Status: Local Tor Environment Wire-Up Only

| Aspect | Wire-up finding |
|--------|-----------------|
| Checkpoint type | Local Tor environment wire-up — **not public release** |
| Public release decision | **Not ready** — remains blocked |
| Purpose | Document and CI-safe-check Tor `PATH` / `LTOR_TOR_BINARY` wiring for developer-supplied Tor |
| Default wire-up posture | **NOT RUN** / **PENDING** — defaults to NOT RUN / PENDING unless real manual evidence exists |
| Runtime default | Inert; CI network-free and signing-free |
| Tor binary | Developer-supplied — **not bundled** |
| Tor binary files in Git | **Not added** |
| Tor download by repository | **Not added** — no Tor download is added |
| CEF SDK | Developer-supplied / external — **not bundled** (unchanged) |
| Signing / notarization | **Not added** |
| GitHub release automation | **Not added** |
| External browsing | Gated and fail-closed by default |
| Clearnet fallback | Denied |
| Proxy bypass | Denied |
| Leak validation | Manual/out-of-band only |
| Tor control port query | **Not performed** in CI/default checks |
| SOCKS probing | **Not performed** in CI/default checks |
| Recorded `tor` on `PATH` (2026-07-13) | **BLOCKED** — not found |
| Recorded `LTOR_TOR_BINARY` (2026-07-13) | **BLOCKED** — unset |

## Scope

This checkpoint documents **local Tor environment wire-up** for private-alpha manual validation. It builds on:

- [private-alpha-local-env-validation-results.md](private-alpha-local-env-validation-results.md)
- [private-alpha-local-env-setup-guide.md](private-alpha-local-env-setup-guide.md)
- [private-alpha-local-cef-env-wire-up.md](private-alpha-local-cef-env-wire-up.md)
- [private-alpha-manual-run-results.md](private-alpha-manual-run-results.md)
- [private-alpha-local-package-runbook.md](private-alpha-local-package-runbook.md)
- [macos-private-alpha-tor-enabled-package.md](macos-private-alpha-tor-enabled-package.md)
- [local-macos-alpha-package.md](local-macos-alpha-package.md)
- [local-alpha-runtime-validation.md](local-alpha-runtime-validation.md)
- [tor-runtime.md](tor-runtime.md)
- [cef-enforcement-plan.md](cef-enforcement-plan.md)

This checkpoint does **not**:

- download, bundle, or vendor Tor binaries into the repository
- launch Tor, connect to Tor, query Tor control port, or probe SOCKS
- launch CEF, open the app, or apply live CEF proxy settings
- automate external browsing, leak checks, signing, notarization, packaging distribution, or publishing
- treat prior `build/` artifacts as current alpha-package PASS without current validation
- fabricate Tor setup PASS or CONFIRMED results
- weaken existing CEF hardening scaffolds
- change the public release decision

## Previous Tor Blocker

From [private-alpha-local-env-validation-results.md](private-alpha-local-env-validation-results.md) and [private-alpha-local-cef-env-wire-up.md](private-alpha-local-cef-env-wire-up.md) (2026-07-13):

| Blocker | Prior status | Wire-up session finding |
|---------|--------------|-------------------------|
| `tor` not on `PATH` | BLOCKED | **Still BLOCKED** — `tor` not found |
| `LTOR_TOR_BINARY` unset | BLOCKED | **Still BLOCKED** — not set in shell session |
| Tor binary executable verified | NOT RUN | Cannot verify — no path configured |
| Live Tor bootstrap attempted | NOT RUN | Tor env not wired — cannot attempt |
| Prior `build/` artifacts | NEEDS REVIEW | Not treated as current alpha-package PASS |
| Local private-alpha app | NOT CONFIRMED | **Still NOT CONFIRMED** |

## Required External Tor Input

| Input | Status | Notes |
|-------|--------|-------|
| Developer-supplied Tor binary (outside repo) | NOT RUN | Must be obtained locally by developer — repository does not download |
| `tor` on `PATH` or `LTOR_TOR_BINARY` set | BLOCKED | Neither available on recorded machine session |
| Tor version verified manually | NOT RUN | |
| Runbook reviewed | NOT RUN | See [private-alpha-local-package-runbook.md](private-alpha-local-package-runbook.md) |

Do **not** commit `LTOR_TOR_BINARY` values, Tor binaries, Tor control passwords, or secrets to the repository.

## PATH Tor Expectations

If Tor is installed locally and available on `PATH`:

```sh
command -v tor || true
tor --version
```

| Check | Default status |
|-------|----------------|
| `tor` found on `PATH` | NOT RUN |
| `tor --version` observed manually | NOT RUN |

If `command -v tor` fails, PATH Tor is **BLOCKED** for planned Tor runtime manual steps. Use `LTOR_TOR_BINARY` instead.

## `LTOR_TOR_BINARY` Expectations

If Tor is not on `PATH`, set `LTOR_TOR_BINARY` to a **developer-supplied local Tor binary** in your shell session (example placeholder only):

```sh
export LTOR_TOR_BINARY="/path/to/your/local/tor"
test -n "${LTOR_TOR_BINARY:-}" && test -x "${LTOR_TOR_BINARY}" && echo "LTOR_TOR_BINARY executable"
```

Conservative expectations:

| Expectation | Notes |
|-------------|-------|
| Path is outside Git | Do not vendor Tor under tracked paths |
| Path is executable | Verify with `test -x` only — do **not** launch Tor from CI checks |
| Passing path existence checks does not launch Tor | Diagnostics only |
| Passing wire-up docs/checks does not confirm the app | Manual build/open still required |
| No Tor control port query in wire-up checks | Must remain blocked in CI/default validation |
| No SOCKS probing in wire-up checks | Must remain blocked in CI/default validation |

## CI-Safe Verification Checks

Default validation is **doc-check only**. CI does **not** require Tor on `PATH` or `LTOR_TOR_BINARY` to be set.

```sh
cd "/Users/larborja/Documents/LTOR/ltor-browser-code"

./scripts/check-private-alpha-local-tor-env-wire-up.sh
./scripts/ltor-prototype.sh private-alpha-local-tor-env-wire-up-check
./scripts/check-private-alpha-local-cef-env-wire-up.sh
./scripts/ltor-prototype.sh private-alpha-local-cef-env-wire-up-check
./scripts/check-private-alpha-local-env-validation-results.sh
./scripts/ltor-prototype.sh private-alpha-local-env-validation-results-check
./scripts/check-private-alpha-local-env-setup-guide.sh
./scripts/ltor-prototype.sh private-alpha-local-env-setup-guide-check
```

CI-safe wire-up checks verify:

| Check | CI behavior |
|-------|-------------|
| Wire-up doc exists with conservative wording | Required — PASS/FAIL doc-check |
| `LTOR_TOR_BINARY` documented | Required |
| No Tor binary files added as tracked Git files | Required |
| No download/fetch/sign/notarize/publish in wire-up check script | Required |
| Tor on `PATH` or `LTOR_TOR_BINARY` set in CI | **Not required** — unset is OK |
| Tor launch / connect / control port / SOCKS | **Not performed** |
| CEF launch / app open | **Not performed** |
| Network tests | **Not performed** |

Optional local diagnostics (developer machine only; non-failing in default CI):

```sh
./scripts/check-private-alpha-local-tor-env-wire-up.sh --local-diagnostics
```

When `LTOR_TOR_BINARY` is set locally, `--local-diagnostics` prints diagnostics-only status (path exists, executable). It does **not** launch Tor, connect to Tor, query control port, probe SOCKS, launch CEF, open the app, or make network calls. Unset `LTOR_TOR_BINARY` and missing `PATH` Tor print **BLOCKED** and exit successfully.

## Developer-Only Manual Verification Commands

Record results honestly. Do **not** fabricate PASS.

```sh
# PATH Tor — record honestly
command -v tor || true

# Explicit Tor path — record honestly
printf '%s\n' "${LTOR_TOR_BINARY:-}"
test -n "${LTOR_TOR_BINARY:-}" && test -x "${LTOR_TOR_BINARY}" && echo "LTOR_TOR_BINARY executable" || echo "LTOR_TOR_BINARY not set or not executable"

# Package artifact scan — prior artifacts are NEEDS REVIEW only
find . -maxdepth 5 \( -name "*.app" -o -name "*.dmg" -o -name "*.pkg" -o -name "*.zip" \) -print
```

| Manual step | Default status |
|-------------|----------------|
| `tor` on `PATH` verified | NOT RUN |
| `LTOR_TOR_BINARY` configured | NOT RUN |
| Tor binary executable verified | NOT RUN |
| Live Tor bootstrap attempted | NOT RUN |
| Alpha-package `L.T.O.R.app` built/opened | NOT RUN |

## What These Checks Do Not Prove

| Claim | Status |
|-------|--------|
| Local private-alpha app confirmed | NOT CONFIRMED by default |
| Tor bootstrap succeeds on this machine | NOT RUN until manually observed |
| CEF launcher works with live proxy apply | NOT RUN until manually observed |
| External browsing gate behaves correctly | NOT RUN until manually observed |
| No network/DNS/IP/WebRTC leaks | BLOCKED — leak validation is manual/out-of-band |
| Anonymity or untraceability | BLOCKED — does not guarantee anonymity |
| Production readiness | BLOCKED — not production ready |
| High-risk browsing safety | BLOCKED — not intended for high-risk browsing |
| Public release readiness | BLOCKED — public release remains not ready |
| Prior `build/` artifacts prove current readiness | BLOCKED — NEEDS REVIEW only |

## Stop / Fail-Closed Conditions

Stop and record **BLOCKED** or **FAIL** (do not claim PASS or CONFIRMED) when:

| Condition | Required response |
|-----------|-------------------|
| Developer-supplied Tor missing (`PATH` and `LTOR_TOR_BINARY`) | Mark Tor wire-up **BLOCKED** |
| `LTOR_TOR_BINARY` points to missing or non-executable file | Mark Tor wire-up **FAIL** or **BLOCKED** |
| Attempting to download or vendor Tor into repository | **Stop** — not allowed |
| Attempting Tor launch, connect, control port query, or SOCKS probe from CI/default check | **Stop** — not allowed |
| Attempting CEF launch, app open, or live proxy apply | **Stop** — not allowed |
| Attempting signing, notarization, or GitHub release automation | **Stop** — not allowed |
| Treating prior `build/` artifacts as current alpha-package PASS | **Stop** — record NEEDS REVIEW only |
| No real build/open evidence | Keep local app **NOT CONFIRMED** |

## Result Recording Guidance

Use only statuses defensible with manual evidence:

| Status | When to use |
|--------|-------------|
| PASS | Step actually performed and observed successfully |
| FAIL | Step attempted and observed failure |
| NOT RUN | Step not attempted |
| BLOCKED | Prerequisite missing or policy forbids the step |
| NEEDS REVIEW | Ambiguous outcome requiring human review |
| PENDING | Planned but not yet attempted |
| CONFIRMED | App actually built/opened with required manual observations |
| NOT CONFIRMED | Default until real build/open evidence exists |

**Defaults for this checkpoint:** all real-world Tor wire-up result fields remain **NOT RUN** or **PENDING** unless the developer supplies actual manual evidence. **Defaults to NOT RUN / PENDING unless real manual evidence exists.**

## Next Manual Validation Attempt

After configuring Tor on your machine (outside repository automation):

1. Verify `tor` on `PATH` or set `LTOR_TOR_BINARY` (do not commit paths)
2. Run developer-only manual verification commands above and record honestly
3. Optionally run `./scripts/check-private-alpha-local-tor-env-wire-up.sh --local-diagnostics`
4. Ensure CEF wire-up is also addressed per [private-alpha-local-cef-env-wire-up.md](private-alpha-local-cef-env-wire-up.md)
5. Re-run CI-safe upstream checks from [private-alpha-local-package-runbook.md](private-alpha-local-package-runbook.md)
6. Only then attempt opt-in local build/open — do not fabricate PASS or CONFIRMED

Record combined env recheck: [private-alpha-local-env-recheck.md](private-alpha-local-env-recheck.md) (2026-07-13 — Tor/CEF still BLOCKED; env NOT READY; app NOT CONFIRMED; public release not ready).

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


## Public Release Remains Blocked

Public release remains **not ready**. Distribution blockers still apply. Tor environment wire-up documentation does **not** change the public release decision.

## Next Recommended Branch

If prerequisites are configured locally:

Likely next branch: `feature/private-alpha-app-run-retry`

If prerequisites remain blocked and additional manual action guidance is needed:

Pause app-run work and continue non-runtime scaffolding (or `feature/private-alpha-local-prereq-recheck` if prerequisites configured)

## CI-Safe Doc Check

```sh
./scripts/ltor-prototype.sh private-alpha-local-tor-env-wire-up-check
```

Validated by `./scripts/check-private-alpha-local-tor-env-wire-up.sh` (doc-check only by default; optional `--local-diagnostics` is non-failing; no Tor launch, connect, control port, SOCKS probe, CEF launch, network, signing, notarization, packaging, publishing, downloading, or release actions).
