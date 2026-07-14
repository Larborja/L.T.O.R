# L.T.O.R Private-Alpha Attended Manual-Close Run

L.T.O.R is an **experimental Tor-first privacy browser prototype** in **private alpha**. This document records the status of an **attended manual-close** first-window run using the local-only manual-close mode added on the previous branch (see [private-alpha-manual-close-path-plan.md](private-alpha-manual-close-path-plan.md), [private-alpha-local-first-window-confirmation.md](private-alpha-local-first-window-confirmation.md), and [cef-keychain-safe-storage-avoidance.md](cef-keychain-safe-storage-avoidance.md)).

**This is not a public release.** **Public release remains not ready.** The app remains **experimental**. **Manual validation required**. It does not guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

**Passing this record's doc check does not mean the app is confirmed.** The attended manual-close run is **PENDING** in the automated session that created this record.

**Outcome:** A successful attended manual-close run was later performed by a developer and is recorded in [private-alpha-local-first-window-confirmation-summary.md](private-alpha-local-first-window-confirmation-summary.md) (limited local first-window confirmation for that developer machine only; public release remains BLOCKED).

## Status: Attended Manual-Close Run Pending (Not Performed in This Session)

| Aspect | Finding |
|--------|---------|
| Document type | Attended manual-close run status record — **not public release** |
| Recording date | 2026-07-14 |
| Public release decision | **BLOCKED** — remains not ready |
| Exact command | `./scripts/run-local-cef-demo.sh --attempt-window-manual-close` |
| Attended run performed this session | **no** — attended manual-close run is **PENDING** |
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
| Local private-alpha app confirmed | **NOT CONFIRMED** — attended manual-close confirmation **PENDING** |
| Tor launch | **NOT ATTEMPTED** |
| CEF proxy apply | **NOT PERFORMED** |
| External browsing | **remained gated/fail-closed** |

**Defaults to NOT RUN / PENDING / BLOCKED / NOT CONFIRMED unless real attended manual-close evidence exists.**

## Scope

This attended manual-close run record follows:

- [private-alpha-manual-close-path-plan.md](private-alpha-manual-close-path-plan.md)
- [private-alpha-local-first-window-confirmation.md](private-alpha-local-first-window-confirmation.md)
- [private-alpha-app-run-retry-after-keychain-avoidance.md](private-alpha-app-run-retry-after-keychain-avoidance.md)
- [cef-keychain-safe-storage-avoidance.md](cef-keychain-safe-storage-avoidance.md)

This record does **not**:

- claim an attended manual-close confirmation occurred
- automate any GUI clicking or use AppleScript / System Events / Accessibility automation
- read or write the Keychain, or ask the user to click Allow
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
- `./scripts/check-private-alpha-manual-close-path-plan.sh` — OK
- `./scripts/check-cef-keychain-safe-storage-avoidance.sh` — OK
- `./scripts/check-private-alpha-app-run-retry-after-keychain-avoidance.sh` — OK
- `./scripts/ltor-prototype.sh private-alpha-manual-close-path-plan-check` — OK

## Attended Attempt Status

The attended manual-close run was **not performed in this session**. The manual-close mode (`--attempt-window-manual-close`) deliberately waits **indefinitely** for a human to close the window (no SIGTERM timeout), so it requires a person at the developer machine to:

- watch for a macOS Keychain / Chromium Safe Storage prompt and **Deny** it if it appears,
- observe the window and local start page,
- **manually close** the window (red close button or Cmd+Q) so a clean shutdown (`shutdown_clean: true`) can be recorded and the blocking command returns.

This automated session cannot attend a GUI Keychain dialog or click the window's close control, and running an indefinitely-waiting foreground command in this session is not appropriate, so the attended manual-close confirmation is **PENDING**.

## Why Attended Manual-Close Confirmation Is Still Pending

The manual-close path records a clean shutdown **only** when a human closes the window (`OnBeforeClose` → `CefQuitMessageLoop` → `cef_shutdown_called: true` with `shutdown_clean: true`). There is no timeout/SIGTERM in this mode, so nothing else can produce a clean close. Without an attended human close, no clean-shutdown evidence exists, and this record does not upgrade the status beyond the prior limited local first-window improvement.

## Sanctioned Attended Manual-Close Run Instructions

For a follow-up attended run on a developer machine (not CI, no automatic launch, no GUI automation). The command blocks until you close the window yourself:

```sh
cd "/Users/larborja/Documents/LTOR/ltor-browser-code"
./scripts/run-local-cef-demo.sh --attempt-window-manual-close
# Equivalent: ./scripts/run-local-cef-demo.sh --attempt-window --timeout 0
# Watch for a Keychain / Chromium Safe Storage prompt. If it appears, Deny it.
# Do not enter a password. Do not click Allow / Always Allow.
# When the window/start page appears, observe it, then close the window yourself
# (Cmd+Q or the red button). The command returns after the process exits.
```

Then inspect:

```sh
pgrep -fl ltor-cef-runtime || echo "no process"
tail -n 240 "build/local-cef-attempt-window/attempt-window.log"
echo "---- chrome_debug.log ----"
tail -n 240 "build/local-cef-attempt-window/ephemeral/chrome_debug.log"
```

Record the result honestly on the follow-up branch. Judge clean shutdown **only** from logs/process evidence (`shutdown_clean: true`, no leftover process), never assumed.

## Prior Evidence (Unattended Retry)

The prior unattended retry ([private-alpha-app-run-retry-after-keychain-avoidance.md](private-alpha-app-run-retry-after-keychain-avoidance.md)) recorded, via `build/local-cef-attempt-window/attempt-window.log`:

- `first_window_attempt_requested: true`, `cef_initialize_called: true`, `browser_window_created: true`, `cef_message_loop_entered: true`, `cef_shutdown_called: true`
- `shutdown_clean: false` (script SIGTERM timeout — unattended, not a self-close)
- no Keychain / Chromium Safe Storage / `userCanceledErr` lines in `chrome_debug.log`
- `tor_spawn_attempted: false`, `cef_proxy_apply_performed: false`, `direct_clearnet_fallback_allowed: false`, `proxy_bypass_allowed: false`

That was a **limited local first-window** improvement only, not full confirmation. The attended manual-close run is the step that could record `shutdown_clean: true`.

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
| Attended manual-close confirmation | **PENDING** — not performed in this session |
| Best current evidence | limited local first-window improvement (prior unattended retry) |
| Is this app confirmation? | **no** — attended clean close with `shutdown_clean: true` not recorded |
| Keychain avoidance effectiveness | appears effective in prior logs; manual attended validation still required |
| Safety posture | preserved — Tor not launched, proxy not applied, external browsing gated/fail-closed |

## How to Interpret the Future Attended Result

- If a Keychain / Chromium Safe Storage prompt appears, Deny it and record local app **NOT CONFIRMED**.
- If the app opens but closes on its own, record local app **NOT CONFIRMED**.
- If the app opens and no clean-close evidence is produced, record only limited improvement, not confirmation.
- If the app opens, no Keychain prompt appears, the local start page appears/begins loading, the user closes it manually, the process exits, and logs show `cef_shutdown_called: true` with `shutdown_clean: true`, record only a **limited local first-window confirmation for this developer machine**.
- Even if successful, do not claim browsing readiness, Tor bootstrap, CEF proxy application, leak safety, anonymity, production readiness, or public release readiness.

## What This Record Does Not Confirm

This record does **not** confirm the app, browsing, Tor bootstrap, proxy application, or leak safety.

| Topic | Status |
|-------|--------|
| Private-alpha app confirmed | **NOT CONFIRMED** — attended manual-close confirmation PENDING |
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

- Fabricating an attended confirmation, clean shutdown, browsing PASS, or leak safety → **stop**
- Recording `shutdown_clean: true` without an actual attended clean manual close → **stop**
- Automating a window close or any GUI click → **stop**
- Entering a keychain password or clicking Allow to "get past" a prompt → **stop**; Deny the prompt
- Launching Tor, connecting to Tor, querying the control port, or probing SOCKS → **stop**; out of scope
- Weakening default-deny CEF hardening, adding clearnet fallback, or adding proxy bypass → **stop**
- Adding any automatic app launch to CI → **stop**
- Claiming release readiness → **stop**

## Follow-Up Branch

Because an attended clean manual close was not performed in this session, the recommended next branch depends on the outcome of the attended run:

- If attended clean close succeeds: `feature/private-alpha-local-first-window-confirmation-summary`
- If a Keychain prompt reappears or the app self-closes: `feature/private-alpha-keychain-avoidance-retry-failure-record`
- If the manual-close mode needs more script work: `feature/private-alpha-manual-close-script-mode-follow-up`

Either way the follow-up must remain private-alpha only and must not claim browsing readiness, Tor bootstrap, proxy application, leak safety, anonymity, production readiness, or public release readiness.

## Public Release Remains Blocked

Public release remains **BLOCKED** / not ready. Distribution blockers still apply. This record does **not** change the public release decision.

Upstream records: [private-alpha-manual-close-path-plan.md](private-alpha-manual-close-path-plan.md), [private-alpha-local-first-window-confirmation.md](private-alpha-local-first-window-confirmation.md), [private-alpha-app-run-retry-after-keychain-avoidance.md](private-alpha-app-run-retry-after-keychain-avoidance.md), and [cef-keychain-safe-storage-avoidance.md](cef-keychain-safe-storage-avoidance.md).

## CI-Safe Doc Check

```sh
./scripts/ltor-prototype.sh private-alpha-attended-manual-close-run-check
./scripts/ltor-prototype.sh private-alpha-manual-close-path-plan-check
```

Validated by `./scripts/check-private-alpha-attended-manual-close-run.sh` (doc-check only; no Tor launch, connect, control port, SOCKS probe, CEF launch, app open, network, signing, notarization, packaging, publishing, downloading, or release actions).
