# L.T.O.R Private-Alpha App-Run Retry After Keychain Avoidance

L.T.O.R is an **experimental Tor-first privacy browser prototype** in **private alpha**. This document records a **single conservative manual private-alpha app-run retry** performed after the CEF Keychain / Chromium Safe Storage avoidance policy was added (see [cef-keychain-safe-storage-avoidance.md](cef-keychain-safe-storage-avoidance.md)).

**This is not a public release.** **Public release remains not ready.** The app remains **experimental**. **Manual validation required**. It does not guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

**Passing this result-record doc check does not mean the app is confirmed.** This retry records a **limited local first-window run** improvement only.

## Status: App-Run Retry Result Record

| Aspect | Retry finding |
|--------|---------------|
| Document type | App-run retry result record after keychain avoidance — **not public release** |
| Recording date | 2026-07-14 |
| Public release decision | **BLOCKED** — remains not ready |
| App run | **ATTEMPTED** (single sanctioned local retry) |
| CEF launch | **ATTEMPTED** — clean rebuild with keychain avoidance policy |
| macOS Keychain / Chromium Safe Storage prompt | **did not appear** (based on log evidence; see below) |
| Password entered | **no** |
| Keychain "Allow" / "Always Allow" clicked | **no** |
| App/window appeared | **yes** — `browser_window_created: true`; local start page loaded |
| App stayed open or closed on its own | **stayed open** for the full attempt window; did **not** close on its own |
| Attempt termination | script 45s timeout SIGTERM (unattended run), not self-close, not keychain denial |
| Process after attempt | **not running** |
| Keychain avoidance diagnostics | **present** (`cef_keychain_safe_storage_handler_hook_wired: true`) |
| Local private-alpha app confirmed | **NOT CONFIRMED** — limited local first-window run only |
| Tor launch | **NOT ATTEMPTED** |
| CEF proxy apply | **NOT PERFORMED** |
| External browsing | **remained gated/fail-closed** |

**Defaults to NOT RUN / PENDING / BLOCKED / NOT CONFIRMED unless real manual evidence exists.**

## Scope

This result record documents one sanctioned local app-run retry after:

- [cef-keychain-safe-storage-avoidance.md](cef-keychain-safe-storage-avoidance.md)
- [private-alpha-app-run-retry-keychain-failure-record.md](private-alpha-app-run-retry-keychain-failure-record.md)
- [private-alpha-local-app-run-retry.md](private-alpha-local-app-run-retry.md)

This retry does **not**:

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

## Environment Used

| Variable | Value |
|----------|-------|
| `LTOR_TOR_BINARY` | `/Users/larborja/Developer/ltor-local-prereqs/tor/tor/tor` (executable) |
| `LTOR_CEF_ROOT` | `/Users/larborja/Developer/ltor-local-prereqs/cef/cef_binary_150.0.11+gb887805+chromium-150.0.7871.115_macosarm64` (directory) |
| CEF framework | Release and Debug `Chromium Embedded Framework.framework` found under `LTOR_CEF_ROOT` |

Tor was **not** launched. `LTOR_TOR_BINARY` was only confirmed present/executable; no Tor process was started.

## Local Diagnostics (Re-Confirmed)

Re-run before the retry (all non-failing / OK):

- `./scripts/check-private-alpha-local-tor-env-wire-up.sh --local-diagnostics` — `LTOR_TOR_BINARY is executable`
- `./scripts/check-private-alpha-local-cef-env-wire-up.sh --local-diagnostics` — `LTOR_CEF_ROOT directory exists`; frameworks found
- `./scripts/check-private-alpha-local-env-recheck.sh --local-diagnostics` — Tor/CEF present; `build/local-macos-alpha-package/L.T.O.R.app absent`
- `./scripts/check-cef-keychain-safe-storage-avoidance.sh` — OK
- `./scripts/ltor-prototype.sh cef-keychain-safe-storage-avoidance-check` — OK

## Exact Command Used

```sh
./scripts/run-local-cef-demo.sh --attempt-window
```

This sanctioned path performs a clean linked rebuild (so the new keychain avoidance `OnBeforeCommandLineProcessing` hook is compiled in), stages the macOS `.app`, launches a single first-window attempt with the generated local Tor-gated start page, and sends SIGTERM after a 45s timeout. This command was **not** added to CI. The run was unattended, so "prompt did not appear" is based on log evidence rather than a person watching the screen; no password was entered and no "Allow" was clicked.

## What Happened (Recorded)

1. App run: **ATTEMPTED** (single sanctioned local retry).
2. CEF launch: **ATTEMPTED** — clean rebuild with keychain avoidance; `libcef_linked: true`.
3. macOS Keychain / Chromium Safe Storage prompt: **did not appear** — `chrome_debug.log` contains **no** keychain lookup, Safe Storage, OSCrypt, or `userCanceledErr (-128)` lines (unlike the previous retry).
4. Password entered: **no**. "Allow" / "Always Allow" clicked: **no**.
5. App/window appeared: **yes** — `browser_window_created: true`; the local start page began loading.
6. App stayed open: **yes** — it ran for the full ~45s attempt window and did **not** close on its own. Termination was the script's SIGTERM timeout (`close_requested: true (signal)`), not a self-close and not a keychain denial.
7. Process after attempt: **not running**.

## Log Evidence

Logs inspected:

- `build/local-cef-attempt-window/attempt-window.log`
- `build/local-cef-attempt-window/ephemeral/chrome_debug.log`

Relevant lifecycle evidence from `attempt-window.log`:

```
first_window_attempt_requested: true
cef_initialize_called: true
browser_window_created: true
cef_message_loop_entered: true
close_requested: true (signal)
cef_shutdown_called: true
shutdown_clean: false
libcef_linked: true
browser_window_launch: local_launch_attempted
```

`shutdown_clean: false` here is expected and benign: the unattended run reached the 45s timeout and the script sent SIGTERM. A manual run that closes the window yields `shutdown_clean: true`. It does **not** indicate a keychain denial or a self-close.

Relevant safety evidence from `attempt-window.log`:

```
keychain_integration_used_by_ltor: false
chromium_safe_storage_note: deny_if_prompted_private_alpha_testing
tor_spawn_attempted: false
tor_control_port_used: false
cef_proxy_apply_performed: false
direct_clearnet_fallback_allowed: false
proxy_bypass_allowed: false
```

Relevant content of `chrome_debug.log` (only a benign OAuth warning; **no** keychain / Safe Storage / `userCanceledErr` line):

```
WARNING:.../account_consistency_mode_manager.cc] Desktop Identity Consistency cannot be enabled as no OAuth client ID and client secret have been configured.
```

## Keychain Avoidance Diagnostics Observed

Observed in `attempt-window.log` during the run:

- `cef_keychain_safe_storage_avoidance_present: true`
- `cef_keychain_safe_storage_avoidance_enabled: true`
- `cef_keychain_safe_storage_prompt_expected: false`
- `cef_keychain_access_requested_by_ltor: false`
- `cef_keychain_secret_storage_allowed: false`
- `cef_chromium_safe_storage_dependency_allowed: false`
- `cef_keychain_safe_storage_handler_hook_wired: true`
- `cef_keychain_password_store_basic_switch_enabled: true`
- `cef_keychain_use_mock_keychain_switch_enabled: true`
- `manual_validation_required: true`
- switches applied: `--password-store=basic`, `--use-mock-keychain`

## Result Interpretation

| Item | Finding |
|------|---------|
| Keychain / Safe Storage prompt | did not appear (log evidence: no keychain lookup / no `userCanceledErr`) |
| First-window run | improved — window created, message loop entered, app stayed up for the full attempt window |
| Is this app confirmation? | **no** — unattended, timeout-terminated, no browsing/Tor/proxy; limited local first-window run only |
| Keychain avoidance effectiveness | appears effective in this run; **manual validation still required** to generalize |
| Safety posture | preserved — Tor not launched, proxy not applied, external browsing gated/fail-closed |

Per the outcome rules: because no Keychain prompt appeared and the window stayed open with expected logs, this is recorded as a **limited local first-window run** improvement only — not full app confirmation.

## What This Retry Does Not Confirm

This retry does **not** confirm the app, browsing, Tor bootstrap, proxy application, or leak safety.

| Topic | Status |
|-------|--------|
| Private-alpha app confirmed | **NOT CONFIRMED** — limited local first-window run only |
| Browsing works | **NOT CONFIRMED** |
| Tor bootstrap | **NOT CONFIRMED** |
| Proxy application | **NOT CONFIRMED** |
| Leak safety | **NOT CONFIRMED** |
| Keychain prompt permanently eliminated | **NOT VERIFIED** — one unattended run; manual validation required |
| Public release decision | **BLOCKED** — not ready |
| Anonymity guarantee | **denied** — does not guarantee anonymity |
| Production readiness | **denied** — not production ready |

Passing this result-record doc check does not mean the app is confirmed.

## Stop / Fail-Closed Conditions

Stop and record honestly if:

- Fabricating app confirmation, browsing PASS, or leak safety → **stop**
- Claiming the Keychain prompt is permanently gone from a single unattended run → **stop**
- Entering a keychain password or clicking Allow to "get past" a prompt → **stop**; deny the prompt
- Launching Tor, connecting to Tor, querying the control port, or probing SOCKS → **stop**; out of scope
- Weakening default-deny CEF hardening, adding clearnet fallback, or adding proxy bypass → **stop**
- Adding any automatic app launch to CI → **stop**
- Claiming release readiness → **stop**

## Follow-Up Branch

Because the Keychain prompt did not appear and the first window was stable for the attempt window, the recommended next branch is:

`feature/private-alpha-local-first-window-confirmation`

That branch may perform an **attended** manual run that closes the window itself (targeting `shutdown_clean: true`) to more thoroughly record a limited local first-window confirmation. If a Keychain prompt reappears or the app closes on its own, record it instead on `feature/private-alpha-keychain-avoidance-retry-failure-record`. Either way the follow-up must remain private-alpha only and must not claim browsing readiness, Tor bootstrap, proxy application, leak safety, anonymity, production readiness, or public release readiness.

**Downstream:** A successful attended manual-close run with clean shutdown is recorded in [private-alpha-local-first-window-confirmation-summary.md](private-alpha-local-first-window-confirmation-summary.md) (limited local first-window confirmation for that developer machine only).

## Public Release Remains Blocked

Public release remains **BLOCKED** / not ready. Distribution blockers still apply. This retry record does **not** change the public release decision.

Upstream records: [cef-keychain-safe-storage-avoidance.md](cef-keychain-safe-storage-avoidance.md), [private-alpha-app-run-retry-keychain-failure-record.md](private-alpha-app-run-retry-keychain-failure-record.md), and [private-alpha-local-app-run-retry.md](private-alpha-local-app-run-retry.md).

## CI-Safe Doc Check

```sh
./scripts/ltor-prototype.sh private-alpha-app-run-retry-after-keychain-avoidance-check
./scripts/ltor-prototype.sh cef-keychain-safe-storage-avoidance-check
```

Validated by `./scripts/check-private-alpha-app-run-retry-after-keychain-avoidance.sh` (doc-check only; no Tor launch, connect, control port, SOCKS probe, CEF launch, app open, network, signing, notarization, packaging, publishing, downloading, or release actions).
