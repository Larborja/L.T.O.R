# L.T.O.R Private-Alpha Local App-Run Retry

L.T.O.R is an **experimental Tor-first privacy browser prototype** in **private alpha**. This document records **private-alpha local app-run retry only** — the first conservative CEF dev-scaffold window attempt after [private-alpha-local-prereq-recheck.md](private-alpha-local-prereq-recheck.md) reported Tor and CEF prerequisites **PASS**.

**This is not a public release.** **Public release remains not ready.** The app remains **experimental**. **Manual validation required**. It does not guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

This retry used the repo's sanctioned opt-in CEF first-window path only. It does **not** confirm the app, the private-alpha `L.T.O.R.app` package, browsing over Tor, Tor bootstrap, proxy application, or leak safety.

**Passing app-run retry doc checks does not mean the local private-alpha app is confirmed.**

## Status: App-Run Retry Only

| Aspect | Retry finding |
|--------|---------------|
| Document type | Local app-run retry — **not public release** |
| Recording date | 2026-07-13 |
| Public release decision | **Not ready** — remains blocked |
| Prerequisite state (upstream) | Tor **PASS** via `LTOR_TOR_BINARY`; CEF **PASS** via `LTOR_CEF_ROOT` |
| Local environment | **READY** — prerequisites configured |
| Staged artifact | `build/local-cef-attempt-window/L.T.O.R CEF Dev.app` |
| Manual run path used | `build/local-cef-attempt-window/L.T.O.R CEF Dev.app/Contents/MacOS/ltor-cef-runtime` |
| Alpha-package `L.T.O.R.app` | **NOT RUN** — `build/local-macos-alpha-package/L.T.O.R.app` absent |
| App run | **ATTEMPTED** — app opened briefly then closed on its own |
| CEF launch | **ATTEMPTED** |
| macOS Keychain / Safe Storage prompt | **OBSERVED** |
| Keychain access | **DENIED** — password not entered |
| Tor launched during retry | **no** — `tor_spawn_attempted: false` |
| Live CEF proxy apply | **BLOCKED** — `cef_proxy_apply_performed: false` |
| External browsing | **BLOCKED** — `external_browsing_allowed: false` |
| Local private-alpha app confirmed | **NOT CONFIRMED** |
| Signing / notarization | **Not performed** |
| GitHub release automation | **Not used** |
| Leak validation | **NOT RUN** — manual/out-of-band only |

**Defaults to NOT RUN / PENDING / BLOCKED / NOT CONFIRMED unless real manual evidence exists.**

## Scope

This app-run retry documents the first conservative local CEF dev-scaffold window attempt after:

- [private-alpha-local-prereq-recheck.md](private-alpha-local-prereq-recheck.md)
- [private-alpha-local-prereq-final-blocked-summary.md](private-alpha-local-prereq-final-blocked-summary.md)
- [private-alpha-manual-run-attempt.md](private-alpha-manual-run-attempt.md)
- [private-alpha-manual-run-results.md](private-alpha-manual-run-results.md)
- [private-alpha-local-package-runbook.md](private-alpha-local-package-runbook.md)

It builds on:

- [private-alpha-local-app-confirmation.md](private-alpha-local-app-confirmation.md)
- [private-alpha-local-tor-env-wire-up.md](private-alpha-local-tor-env-wire-up.md)
- [private-alpha-local-cef-env-wire-up.md](private-alpha-local-cef-env-wire-up.md)
- [private-alpha-local-env-recheck.md](private-alpha-local-env-recheck.md)
- [local-alpha-runtime-validation.md](local-alpha-runtime-validation.md)
- [cef-enforcement-plan.md](cef-enforcement-plan.md)
- [tor-runtime.md](tor-runtime.md)

This app-run retry does **not**:

- confirm the private-alpha `L.T.O.R.app` package or wider developer testing readiness
- launch Tor, connect to Tor, query Tor control port, or probe SOCKS
- apply live CEF proxy settings or unlock external browsing
- run network, DNS, IP, WebRTC, leak, or browsing smoke tests
- package, sign, notarize, or publish
- bundle Tor or CEF in git — binaries remain developer-supplied / external and **not bundled**
- change the public release decision

## Branch Discipline

| Check | Result |
|-------|--------|
| Current branch | `feature/private-alpha-app-run-retry` |
| Latest completed branch | `feature/private-alpha-local-prereq-recheck` (merged as PR #172) |
| Branch created from latest `main` | **yes** — fast-forwarded to include PR #172 before retry work |
| Untracked `" 2"` cloud-sync duplicates | **none** found |

## Prerequisite State (From Previous Branch)

From [private-alpha-local-prereq-recheck.md](private-alpha-local-prereq-recheck.md) (2026-07-13):

| Prerequisite | Status | Notes |
|--------------|--------|-------|
| Tor on `PATH` | **NOT FOUND** | Acceptable; `LTOR_TOR_BINARY` used |
| `LTOR_TOR_BINARY` | **PASS** | Set and executable |
| `LTOR_CEF_ROOT` | **PASS** | Directory exists |
| CEF Release framework | **PASS** | Found under `LTOR_CEF_ROOT` |
| CEF Debug framework | **PASS** | Found under `LTOR_CEF_ROOT` |
| Local environment | **READY** | For retry planning only |
| Prior local app | **NOT CONFIRMED** | Unchanged until new evidence |

## Pre-Run Diagnostics Actually Run

Commands run before the app-run retry (read-only / print-only unless noted):

```sh
printf '%s\n' "${LTOR_TOR_BINARY:-}"
test -n "${LTOR_TOR_BINARY:-}" && test -x "${LTOR_TOR_BINARY}" && echo "LTOR_TOR_BINARY executable"
printf '%s\n' "${LTOR_CEF_ROOT:-}"
test -n "${LTOR_CEF_ROOT:-}" && test -d "${LTOR_CEF_ROOT}" && echo "LTOR_CEF_ROOT directory exists"
find "${LTOR_CEF_ROOT}" -maxdepth 2 -name "Chromium Embedded Framework.framework" -print

./scripts/check-private-alpha-local-tor-env-wire-up.sh --local-diagnostics
./scripts/check-private-alpha-local-cef-env-wire-up.sh --local-diagnostics
./scripts/check-private-alpha-local-env-recheck.sh --local-diagnostics
```

| Diagnostic | Result |
|------------|--------|
| `LTOR_TOR_BINARY` printable | **yes** |
| `LTOR_TOR_BINARY` executable | **yes** |
| `LTOR_CEF_ROOT` printable | **yes** |
| `LTOR_CEF_ROOT` is directory | **yes** |
| Release `Chromium Embedded Framework.framework` | **found** |
| Debug `Chromium Embedded Framework.framework` | **found** |
| Tor env wire-up check | **PASS** (doc-check + diagnostics) |
| CEF env wire-up check | **PASS** (doc-check + diagnostics) |
| Env recheck | **PASS** (doc-check + diagnostics) |
| `build/local-macos-alpha-package/L.T.O.R.app` | **absent** |

## Build Blocker Findings (Pre-Retry)

The sanctioned `--attempt-window` path rebuilds from a clean `build/local-cef-attempt-window/` directory. On current `main`, the linked CEF runtime did not compile until minimal correctness fixes were applied on this branch:

| Blocker | Location | Fix (correctness only) |
|---------|----------|------------------------|
| Duplicate struct member `tor_binary_bundled` | `cef_browser_runtime.hpp` | Removed duplicate declaration |
| Missing `<ostream>` include in policy report `.cpp` files | 22 CEF scaffold sources | Added `#include <ostream>` where `std::ostream` is streamed |

These fixes restore compilation for the existing local-only CEF demo path. They do **not** weaken default-deny CEF hardening, add clearnet fallback, add proxy bypass, or change Tor/CEF gating behavior.

**Note:** CI builds with `LTOR_ENABLE_LOCAL_CEF=OFF` and did not catch these compile errors until a local linked build was attempted.

## App-Run Retry Path Selected

After reviewing [private-alpha-local-package-runbook.md](private-alpha-local-package-runbook.md) and `scripts/run-local-cef-demo.sh`, the safest existing manual path for a first window attempt with prerequisites configured was:

```sh
export LTOR_TOR_BINARY="/Users/larborja/Developer/ltor-local-prereqs/tor/tor/tor"
export LTOR_CEF_ROOT="/Users/larborja/Developer/ltor-local-prereqs/cef/cef_binary_150.0.11+gb887805+chromium-150.0.7871.115_macosarm64"

./scripts/run-local-cef-demo.sh --attempt-window --timeout 25
```

Why this path (not bare `ltor-cef-runtime`):

- macOS requires a staged `.app` bundle with helper apps and framework layout
- script sets `LTOR_CEF_ATTEMPT_FIRST_WINDOW=1`, ephemeral profile paths, and generated local start page only
- external browsing remains disabled; Tor is not launched by the script
- bounded timeout sends SIGTERM instead of hanging indefinitely

The prior `build/local-cef-attempt-window/L.T.O.R CEF Dev.app` from an earlier session was removed by the script's clean rebuild step, then re-staged by the `--attempt-window` build.

After staging, the developer separately performed a manual direct launch of the staged app executable to observe first-open behavior:

```sh
build/local-cef-attempt-window/L.T.O.R CEF Dev.app/Contents/MacOS/ltor-cef-runtime
```

## Actual Local App-Run Result (Manual)

Observed by the developer during the manual launch on 2026-07-13:

| Observation | Result |
|-------------|--------|
| App run | **ATTEMPTED** |
| CEF launch | **ATTEMPTED** |
| App/window | **briefly opened then closed on its own** |
| macOS Keychain / Chromium Safe Storage prompt | **OBSERVED** |
| Prompt text | "L.T.O.R CEF Dev wants to use your confidential information stored in Chromium Safe Storage in your keychain." |
| Password entered | **no** |
| Keychain access | **DENIED** |
| Process after attempt | **none** — `ps aux \| grep -i "ltor-cef-runtime" \| grep -v grep \|\| true` showed no running process |
| Local private-alpha app | **NOT CONFIRMED** |

Logs inspected:

- `build/local-cef-attempt-window/attempt-window.log`
- `build/local-cef-attempt-window/ephemeral/chrome_debug.log`

Relevant log evidence from `chrome_debug.log`:

```
Keychain lookup failed: Error Domain=NSOSStatusErrorDomain Code=-128 "userCanceledErr" (-128)
```

Relevant safety evidence from `attempt-window.log`:

- `keychain_integration_used_by_ltor: false`
- `chromium_safe_storage_note: deny_if_prompted_private_alpha_testing`
- `tor_binary_bundled: false`
- `tor_spawn_attempted: false`
- `tor_control_port_used: false`
- `cef_proxy_apply_performed: false`
- `cef_proxy_apply_live_mutation_api_called: false`
- `direct_clearnet_fallback_allowed: false`
- `proxy_bypass_allowed: false`
- `network_validation_performed: false`
- `manual_validation_required: true`
- `Privacy note: experimental prototype — does not guarantee anonymity.`

Interpretation: denying the macOS Safe Storage/Keychain prompt is the documented private-alpha behavior (`keychain_integration_used_by_ltor: false`; "choose Deny"). The app closing on its own after the denied prompt is a first-open blocker to record — it is **not** app confirmation. This behavior motivates the likely follow-up fix branch `feature/cef-keychain-safe-storage-avoidance`.

## What Was Actually Run Manually

| Activity | Performed | Result | Notes |
|----------|-----------|--------|-------|
| Linked CEF runtime rebuild (`--attempt-window`) | **yes** | **PASS** | After compile fixes |
| Staged unsigned `L.T.O.R CEF Dev.app` | **yes** | **PASS** | Helper apps + framework staged |
| Direct manual launch of staged executable | **yes** | **ATTEMPTED** | App opened briefly, then closed on its own |
| macOS Keychain / Safe Storage prompt handling | **yes** | **DENIED** | Password not entered; access denied |
| Local generated start page load | partial | **NEEDS REVIEW** | `generated_static` only; window closed after keychain denial |
| Manual window close (clean shutdown) | **no** | **NOT RUN** | App closed on its own after keychain denial |
| Alpha-package `L.T.O.R.app` build (`--build-app`) | **no** | **NOT RUN** | |
| Alpha-package `L.T.O.R.app` open | **no** | **NOT RUN** | |
| Live Tor bootstrap | **no** | **NOT ATTEMPTED** | `tor_spawn_attempted: false` |
| Live CEF proxy apply | **no** | **NOT PERFORMED** | `cef_proxy_apply_performed: false` |
| External browsing observation | **no** | **NOT RUN** | Remained gated/fail-closed |
| Browsing smoke-test | **no** | **NOT RUN** | |
| Out-of-band leak review | **no** | **NOT RUN** | |

## First-Window Attempt Summary (Recorded)

The values below are from the earlier scripted `--attempt-window --timeout 25` run captured in `build/local-cef-attempt-window/attempt-window.log` (2026-07-13). In that scripted run the window was terminated by the script timeout (SIGTERM). In the **separate manual direct launch** (see "Actual Local App-Run Result (Manual)" above), the app instead closed on its own after the Keychain prompt was denied. Both are recorded honestly; neither confirms the app.

| Field | Recorded value |
|-------|----------------|
| `staged_app` | `build/local-cef-attempt-window/L.T.O.R CEF Dev.app` |
| `helper_apps_staged` | **true** |
| `libcef_linked` | **true** |
| `sdk_layout_kind` | `macos_framework` |
| `first_window_attempt_requested` | **true** |
| `cef_initialize_called` | **true** |
| `browser_window_created` | **true** |
| `cef_message_loop_entered` | **true** |
| `browser_window_launch` | `local_launch_attempted` |
| `start_page_source` | `generated_static` |
| `resolved_start_page_target` | staged `ltor-start-page.html` under `.app/Contents/Resources/` |
| `runtime_privacy_enforcement` | `not_complete` |
| `tor_spawn_attempted` | **false** |
| `tor_process_supervision_live` | **false** |
| `tor_local_launch_state` | `launch_blocked_by_default` |
| `external_browsing_allowed` | **false** |
| `cef_proxy_apply_performed` | **false** |
| `clearnet_fallback_allowed` | **false** |
| `storage_mode` | `ephemeral_session` |
| `keychain_integration_used_by_ltor` | **false** |
| `cef_shutdown_called` | **true** |
| `shutdown_clean` | **false** |
| `shutdown_outcome` | `script_timeout` |
| `SCRIPT_EXIT` | **0** |

Observed benign Chromium log during retry:

- macOS Safe Storage Keychain prompt denied (`userCanceledErr` / code -128) — expected when `keychain_integration_used_by_ltor: false`; choose **Deny** for private-alpha testing

## Tor / CEF / Package Status

| Topic | Status | Notes |
|-------|--------|-------|
| Tor prerequisite (`LTOR_TOR_BINARY`) | **PASS** | Detected passively; not launched |
| CEF prerequisite (`LTOR_CEF_ROOT`) | **PASS** | Linked build + window attempt |
| CEF dev scaffold window | **PASS** | First-window attempt only |
| Alpha-package `L.T.O.R.app` | **NOT RUN** | Not built or opened |
| Tor bootstrap | **NOT CONFIRMED** | Tor not launched |
| Proxy application | **NOT CONFIRMED** | Live apply blocked |
| Leak safety | **NOT CONFIRMED** | No leak review performed |

## Conclusion

| Item | Result |
|------|--------|
| App run | **ATTEMPTED** |
| CEF launch | **ATTEMPTED** |
| Keychain prompt | **OBSERVED** |
| Keychain access | **DENIED** |
| App/window | **briefly opened then closed** |
| Local private-alpha app | **NOT CONFIRMED** |
| Tor launch | **NOT ATTEMPTED** |
| Tor bootstrap | **NOT CONFIRMED** |
| CEF proxy apply | **NOT PERFORMED** |
| External browsing | **remains gated/fail-closed** |
| Public release | **BLOCKED** |

## What This Retry Does Not Confirm

This retry does **not** confirm the app, browsing, Tor bootstrap, proxy application, or leak safety.

| Topic | Status |
|-------|--------|
| Private-alpha `L.T.O.R.app` confirmed | **NOT CONFIRMED** |
| Browsing works | **NOT CONFIRMED** |
| Tor bootstrap | **NOT CONFIRMED** |
| Proxy application | **NOT CONFIRMED** |
| Leak safety | **NOT CONFIRMED** |
| Public release decision | **not ready** |
| Anonymity guarantee | **denied** — does not guarantee anonymity |
| Production readiness | **denied** — not production ready |

Passing app-run retry doc checks does not mean the app is confirmed.

## Stop / Fail-Closed Conditions

Stop and record honestly if:

- Fabricating alpha-package app confirmation, browsing PASS, or leak safety → **stop**
- Launching Tor or applying live proxy during doc-only work → **stop**; out of scope unless explicitly gated manual step
- Running leak tests or external browsing smoke tests on this branch → **stop**
- Treating CEF dev-scaffold window PASS as alpha-package CONFIRMED → **stop**
- Claiming release readiness → **stop**
- Signing, notarizing, or publishing → **stop**

## Result Recording Rules

| Outcome | Record as | Do not claim |
|---------|-----------|--------------|
| CEF dev first-window attempt observed | **PASS** (dev scaffold only) | Alpha-package app confirmed |
| Tor binary detected but not launched | **PASS** (passive detection) | Tor bootstrap success |
| Proxy scaffold present, live apply blocked | **BLOCKED** | Proxy applied |
| Script timeout shutdown | `shutdown_clean: false` | Clean manual shutdown |
| Alpha package not built/opened | **NOT CONFIRMED** | Manual package run PASS |
| Public release | **not ready** | Production ready |

Passing app-run retry doc checks does not mean the local private-alpha app is confirmed.

## Public Release Remains Blocked

Public release remains **not ready**. Distribution blockers still apply. This app-run retry does **not** change the public release decision.

Upstream prerequisite recheck: [private-alpha-local-prereq-recheck.md](private-alpha-local-prereq-recheck.md) (2026-07-13 — Tor/CEF PASS; env READY for retry planning; app NOT CONFIRMED; public release not ready).

## Next Recommended Branch

Likely next branch: `feature/private-alpha-app-run-retry-keychain-failure-record`

That branch records the keychain/Safe-Storage first-open failure in more detail: [private-alpha-app-run-retry-keychain-failure-record.md](private-alpha-app-run-retry-keychain-failure-record.md). A likely follow-up fix branch after that is `feature/cef-keychain-safe-storage-avoidance`, which may investigate avoiding the Chromium Safe Storage keychain prompt for private-alpha local runs.

All branches must remain private-alpha only and must not claim public release readiness, anonymity guarantees, or production readiness.

## CI-Safe Doc Check

```sh
./scripts/ltor-prototype.sh private-alpha-local-app-run-retry-check
./scripts/ltor-prototype.sh private-alpha-local-prereq-recheck-check
./scripts/ltor-prototype.sh private-alpha-manual-run-attempt-check
./scripts/ltor-prototype.sh private-alpha-manual-run-results-check
./scripts/ltor-prototype.sh private-alpha-local-app-confirmation-check
./scripts/ltor-prototype.sh private-alpha-local-package-runbook-check
```

Validated by `./scripts/check-private-alpha-local-app-run-retry.sh` (doc-check only by default; optional `--local-diagnostics` is non-failing; no Tor launch, connect, control port, SOCKS probe, CEF launch, app open, network, signing, notarization, packaging, publishing, downloading, or release actions).
