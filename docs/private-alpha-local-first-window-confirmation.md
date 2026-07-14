# L.T.O.R Private-Alpha Local First-Window Confirmation

L.T.O.R is an **experimental Tor-first privacy browser prototype** in **private alpha**. This document records the status of an **attended** private-alpha local first-window confirmation attempt after the CEF Keychain / Chromium Safe Storage avoidance retry improved (see [private-alpha-app-run-retry-after-keychain-avoidance.md](private-alpha-app-run-retry-after-keychain-avoidance.md) and [cef-keychain-safe-storage-avoidance.md](cef-keychain-safe-storage-avoidance.md)).

**This is not a public release.** **Public release remains not ready.** The app remains **experimental**. **Manual validation required**. It does not guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

**Passing this record's doc check does not mean the app is confirmed.** The attended first-window confirmation is **PENDING** in the automated session that created this record.

**Outcome:** A successful attended manual-close run was later performed by a developer and is recorded in [private-alpha-local-first-window-confirmation-summary.md](private-alpha-local-first-window-confirmation-summary.md) (limited local first-window confirmation for that developer machine only; public release remains BLOCKED).

## Status: Attended Confirmation Pending (Not Performed in This Session)

| Aspect | Finding |
|--------|---------|
| Document type | Attended local first-window confirmation status record — **not public release** |
| Recording date | 2026-07-14 |
| Public release decision | **BLOCKED** — remains not ready |
| Attended run performed this session | **no** — attended confirmation is **PENDING** |
| Attended vs unattended | attended run requires a human at the machine (not performed in this automated session) |
| macOS Keychain / Chromium Safe Storage prompt | not observed this session (no attended run); prior unattended retry showed none in logs |
| Password entered | **no** |
| Keychain "Allow" / "Always Allow" clicked | **no** |
| App/window appeared this session | **no** (no attended run this session) |
| Local start page appeared/began loading this session | **no** (no attended run this session) |
| App stayed open this session | N/A this session |
| User manually closed the window this session | **no** |
| Shutdown clean this session | **not achieved** — attended clean close not performed |
| Process after attempt | **not running** |
| Keychain avoidance diagnostics | **present** (checks pass; observed in prior retry logs) |
| Local private-alpha app confirmed | **NOT CONFIRMED** — attended confirmation **PENDING** |
| Tor launch | **NOT ATTEMPTED** |
| CEF proxy apply | **NOT PERFORMED** |
| External browsing | **remained gated/fail-closed** |

**Defaults to NOT RUN / PENDING / BLOCKED / NOT CONFIRMED unless real attended manual evidence exists.**

## Scope

This confirmation status record follows:

- [private-alpha-app-run-retry-after-keychain-avoidance.md](private-alpha-app-run-retry-after-keychain-avoidance.md)
- [cef-keychain-safe-storage-avoidance.md](cef-keychain-safe-storage-avoidance.md)
- [private-alpha-app-run-retry-keychain-failure-record.md](private-alpha-app-run-retry-keychain-failure-record.md)

This record does **not**:

- claim an attended first-window confirmation occurred
- launch Tor, connect to Tor, query the Tor control port, or probe SOCKS
- apply live CEF proxy settings or unlock external browsing
- add direct clearnet fallback or proxy bypass
- weaken default-deny CEF hardening
- run network, DNS, IP, WebRTC, leak, or browsing smoke tests
- add any automatic app launch to CI
- package, sign, notarize, or publish
- bundle Tor or CEF in git — binaries remain developer-supplied / external and **not bundled**
- change the public release decision
- confirm browsing readiness, Tor bootstrap, proxy application, leak safety, anonymity, or production readiness

## Environment Reconfirmed

| Variable | Value |
|----------|-------|
| `LTOR_TOR_BINARY` | `/Users/larborja/Developer/ltor-local-prereqs/tor/tor/tor` (executable) |
| `LTOR_CEF_ROOT` | `/Users/larborja/Developer/ltor-local-prereqs/cef/cef_binary_150.0.11+gb887805+chromium-150.0.7871.115_macosarm64` (directory) |
| CEF framework | Release and Debug `Chromium Embedded Framework.framework` found under `LTOR_CEF_ROOT` |

Tor was **not** launched. `LTOR_TOR_BINARY` was only confirmed present/executable.

## Local Diagnostics (Re-Confirmed)

All non-failing / OK before the (deferred) attended attempt:

- `./scripts/check-private-alpha-local-tor-env-wire-up.sh --local-diagnostics` — `LTOR_TOR_BINARY is executable`
- `./scripts/check-private-alpha-local-cef-env-wire-up.sh --local-diagnostics` — `LTOR_CEF_ROOT directory exists`; frameworks found
- `./scripts/check-private-alpha-local-env-recheck.sh --local-diagnostics` — Tor/CEF present; `build/local-macos-alpha-package/L.T.O.R.app absent`
- `./scripts/check-cef-keychain-safe-storage-avoidance.sh` — OK
- `./scripts/check-private-alpha-app-run-retry-after-keychain-avoidance.sh` — OK
- `./scripts/ltor-prototype.sh private-alpha-app-run-retry-after-keychain-avoidance-check` — OK

## Attended Attempt Status

The attended manual first-window confirmation was **not performed in this session**. An attended run requires a person at the developer machine to:

- watch for a macOS Keychain / Chromium Safe Storage prompt and **Deny** it if it appears,
- observe the window and local start page,
- **manually close** the window (red close button or Cmd+Q) within the attempt timeout so a clean shutdown (`shutdown_clean: true`) can be recorded.

This automated session cannot attend a GUI Keychain dialog or click the window's close control, so the attended confirmation is **PENDING**.

## Why Attended Confirmation Is Still Pending

The sanctioned command `./scripts/run-local-cef-demo.sh --attempt-window` supports a clean manual close **only** when a human closes the window within the attempt timeout (`OnBeforeClose` → `shutdown_clean: true`). Without an attended human close, the script terminates the run with SIGTERM at timeout, yielding `shutdown_clean: false` — a **limited local first-window** improvement only, not a clean attended confirmation.

Because no attended human close was performed here, this record does not upgrade the status beyond the prior limited improvement.

## Sanctioned Attended Run Instructions

For a follow-up attended run on a developer machine (not CI, no automatic launch). Give yourself time to observe and close the window:

```sh
cd "/Users/larborja/Documents/LTOR/ltor-browser-code"
LTOR_CEF_ATTEMPT_WINDOW_TIMEOUT=120 ./scripts/run-local-cef-demo.sh --attempt-window
# Watch for a Keychain / Chromium Safe Storage prompt. If it appears, Deny it.
# Do not enter a password. Do not click Allow / Always Allow.
# When the window/start page appears, close the window yourself (Cmd+Q or red button)
# before the timeout to record shutdown_clean: true.
```

Then inspect:

```sh
pgrep -fl ltor-cef-runtime || echo "no process"
tail -n 220 "build/local-cef-attempt-window/attempt-window.log"
echo "---- chrome_debug.log ----"
tail -n 220 "build/local-cef-attempt-window/ephemeral/chrome_debug.log"
```

## Prior Evidence (Unattended Retry)

The prior unattended retry ([private-alpha-app-run-retry-after-keychain-avoidance.md](private-alpha-app-run-retry-after-keychain-avoidance.md)) recorded, via logs:

- `first_window_attempt_requested: true`, `cef_initialize_called: true`, `browser_window_created: true`, `cef_message_loop_entered: true`, `cef_shutdown_called: true`
- `shutdown_clean: false` (script SIGTERM timeout — unattended, not a self-close)
- no Keychain / Chromium Safe Storage / `userCanceledErr` lines in `chrome_debug.log`
- `tor_spawn_attempted: false`, `cef_proxy_apply_performed: false`, `direct_clearnet_fallback_allowed: false`, `proxy_bypass_allowed: false`

That was a **limited local first-window** improvement only, not full confirmation.

## Keychain Avoidance Diagnostics (Reference)

Present in the prior retry logs and validated by checks:

- `cef_keychain_safe_storage_avoidance_present: true`
- `cef_keychain_safe_storage_avoidance_enabled: true`
- `cef_keychain_safe_storage_prompt_expected: false`
- `cef_keychain_access_requested_by_ltor: false`
- `cef_keychain_secret_storage_allowed: false`
- `cef_chromium_safe_storage_dependency_allowed: false`
- `cef_keychain_safe_storage_handler_hook_wired: true`
- `keychain_integration_used_by_ltor: false`

## Result Interpretation

| Item | Finding |
|------|---------|
| Attended clean-close confirmation | **PENDING** — not performed in this session |
| Best current evidence | limited local first-window improvement (prior unattended retry) |
| Is this app confirmation? | **no** — attended clean close with `shutdown_clean: true` not recorded |
| Keychain avoidance effectiveness | appears effective in prior logs; manual attended validation still required |
| Safety posture | preserved — Tor not launched, proxy not applied, external browsing gated/fail-closed |

## What This Record Does Not Confirm

This record does **not** confirm the app, browsing, Tor bootstrap, proxy application, or leak safety.

| Topic | Status |
|-------|--------|
| Private-alpha app confirmed | **NOT CONFIRMED** — attended confirmation PENDING |
| Attended clean-close first-window confirmation | **PENDING** |
| Browsing works | **NOT CONFIRMED** |
| Tor bootstrap | **NOT CONFIRMED** |
| Proxy application | **NOT CONFIRMED** |
| Leak safety | **NOT CONFIRMED** |
| Public release decision | **BLOCKED** — not ready |
| Anonymity guarantee | **denied** — does not guarantee anonymity |
| Production readiness | **denied** — not production ready |

Passing this record's doc check does not mean the app is confirmed.

## Stop / Fail-Closed Conditions

Stop and record honestly if:

- Fabricating an attended confirmation, browsing PASS, or leak safety → **stop**
- Recording `shutdown_clean: true` without an actual attended clean manual close → **stop**
- Entering a keychain password or clicking Allow to "get past" a prompt → **stop**; deny the prompt
- Launching Tor, connecting to Tor, querying the control port, or probing SOCKS → **stop**; out of scope
- Weakening default-deny CEF hardening, adding clearnet fallback, or adding proxy bypass → **stop**
- Adding any automatic app launch to CI → **stop**
- Claiming release readiness → **stop**

## Follow-Up Branch

Because an attended clean manual close was not performed and the unattended path exits only via SIGTERM timeout, the recommended next branch is:

`feature/private-alpha-manual-close-path-plan`

That branch may plan a manual-close-friendly path (for example, a mode that waits for an explicit manual close without a short timeout) so an attended developer run can cleanly record `shutdown_clean: true`. Alternatively, if an attended run is completed and closes cleanly, record it on `feature/private-alpha-local-first-window-confirmation-summary`; if a Keychain prompt reappears or the app self-closes, record it on `feature/private-alpha-keychain-avoidance-retry-failure-record`. Either way the follow-up must remain private-alpha only and must not claim browsing readiness, Tor bootstrap, proxy application, leak safety, anonymity, production readiness, or public release readiness.

## Public Release Remains Blocked

Public release remains **BLOCKED** / not ready. Distribution blockers still apply. This record does **not** change the public release decision.

Upstream records: [private-alpha-app-run-retry-after-keychain-avoidance.md](private-alpha-app-run-retry-after-keychain-avoidance.md), [cef-keychain-safe-storage-avoidance.md](cef-keychain-safe-storage-avoidance.md), and [private-alpha-app-run-retry-keychain-failure-record.md](private-alpha-app-run-retry-keychain-failure-record.md).

## CI-Safe Doc Check

```sh
./scripts/ltor-prototype.sh private-alpha-local-first-window-confirmation-check
./scripts/ltor-prototype.sh private-alpha-app-run-retry-after-keychain-avoidance-check
```

Validated by `./scripts/check-private-alpha-local-first-window-confirmation.sh` (doc-check only; no Tor launch, connect, control port, SOCKS probe, CEF launch, app open, network, signing, notarization, packaging, publishing, downloading, or release actions).
