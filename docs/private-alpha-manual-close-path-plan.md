# L.T.O.R Private-Alpha Manual-Close Path Plan

L.T.O.R is an **experimental Tor-first privacy browser prototype** in **private alpha**. This document plans (and, on this branch, minimally scaffolds) a **manual-close-friendly** local CEF first-window run path so an attended developer run can cleanly record `shutdown_clean: true`, instead of the run always ending by a short timeout/SIGTERM.

**This is not a public release.** **Public release remains not ready.** The app remains **experimental**. **Manual validation required**. It does not guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

**This branch adds a local-only, opt-in script mode plus this plan/check.** It does not run the app in CI, does not launch Tor, and does not claim app confirmation.

**Passing this plan's doc check does not mean the app is confirmed.**

## Status: Manual-Close Path Planned + Minimal Local Scaffold

| Aspect | Finding |
|--------|---------|
| Document type | Manual-close path plan + minimal local scaffold — **not public release** |
| Recording date | 2026-07-14 |
| Public release decision | **BLOCKED** — remains not ready |
| Change type | Local-only opt-in script mode in `run-local-cef-demo.sh` + docs/check |
| Implemented on this branch | **yes** — `--attempt-window-manual-close` (also `--timeout 0` / `LTOR_CEF_ATTEMPT_WINDOW_TIMEOUT=0`) |
| Existing timeout/SIGTERM behavior | **retained** — default `--attempt-window` still uses the 45s SIGTERM path |
| GUI automation added | **no** — no AppleScript, no System Events, no Accessibility, no click automation |
| App/CEF/Tor launched on this branch | **no** — planning + scaffolding only |
| Keychain access | **avoided/denied** — never requested; if a prompt appears, Deny it |
| Local private-alpha app confirmed | **NOT CONFIRMED** — pending an attended manual-close run |
| Tor launch | **NOT ATTEMPTED** |
| CEF proxy apply | **NOT PERFORMED** |
| External browsing | **remained gated/fail-closed** |

**Defaults to NOT RUN / PENDING / BLOCKED / NOT CONFIRMED unless real attended manual-close evidence exists.**

## Why Timeout/SIGTERM Is Insufficient for Clean First-Window Confirmation

The default `--attempt-window` path launches the staged CEF app, waits a fixed number of seconds (default 45), then sends SIGTERM (and SIGKILL if needed) to end the run. When the run ends this way:

- `shutdown_clean: false` is recorded because the shutdown was script-initiated (signal), not a user window close.
- It cannot demonstrate that the app **stays open** and then **exits cleanly on a user close**.

An attended, clean first-window confirmation requires the human to close the window, producing `OnBeforeClose` → `CefQuitMessageLoop` → `cef_shutdown_called: true` with `shutdown_clean: true`. A short SIGTERM timeout prevents recording that outcome.

## Target Manual-Close Flow

1. Developer runs the opt-in manual-close command on a local machine (not CI).
2. The script performs the linked build, stages the macOS `.app`, and launches one first-window attempt.
3. The window and local Tor-gated start page appear.
4. If a macOS Keychain / Chromium Safe Storage prompt appears, the developer **Denies** it (no password, no Allow, no Always Allow).
5. The app **stays open** — the script does **not** send SIGTERM.
6. The developer **manually closes** the window (red button or Cmd+Q).
7. The app process exits on its own; the script waits for that exit and reports the summary.
8. Clean shutdown is judged **only** from logs/process evidence (`shutdown_clean: true`, no leftover process), never assumed.

## Exact Proposed / Implemented Command

```sh
cd "/Users/larborja/Documents/LTOR/ltor-browser-code"
./scripts/run-local-cef-demo.sh --attempt-window-manual-close
# Equivalent forms:
#   ./scripts/run-local-cef-demo.sh --attempt-window --timeout 0
#   LTOR_CEF_ATTEMPT_WINDOW_TIMEOUT=0 ./scripts/run-local-cef-demo.sh --attempt-window
```

Behavior of the manual-close mode:

- Waits indefinitely for the app process to exit after a **manual** window close (no SIGTERM timeout).
- Prints warnings that it is local-only and must not run in CI.
- Prints the exact run mode and manual-close instructions.
- Instructs the developer to **Deny** any Keychain / Chromium Safe Storage prompt.
- Never automates GUI clicking; never uses AppleScript, System Events, or Accessibility automation; never interacts with the Keychain.

## Did This Branch Implement or Only Plan?

This branch **implemented** the minimal local-only script mode in `scripts/run-local-cef-demo.sh` (`--attempt-window-manual-close`, plus `--timeout 0` / `LTOR_CEF_ATTEMPT_WINDOW_TIMEOUT=0`), and added this plan and its CI-safe check. The default timeout/SIGTERM `--attempt-window` behavior remains available and unchanged.

No app/CEF/Tor launch was performed on this branch; only script syntax and `--help` output were validated.

## How to Interpret Future Results

- If a Keychain / Chromium Safe Storage prompt appears again → local app remains **NOT CONFIRMED**; record on the failure-record branch.
- If the app opens but closes on its own → local app remains **NOT CONFIRMED**.
- If the app opens and stays running but is ended by timeout/SIGTERM → record only a **limited local first-window** improvement, not full confirmation.
- If the app opens, no Keychain prompt appears, the local start page appears/begins loading, the user closes it manually, the process exits, and logs show clean shutdown → record only a **limited local first-window confirmation for this developer machine**.
- Clean shutdown must be judged only from logs/process evidence, never assumed.

## Suggested Future Successful Confirmation Criteria

For the next attended manual-close run to count as a limited local first-window confirmation:

- Attended run performed by the user.
- No macOS Keychain / Chromium Safe Storage prompt appears (or, if it appears, it is Denied and the app still proceeds).
- App/window appears.
- Packaged local start page appears or begins loading.
- App remains open until the user closes it.
- User closes the app/window manually.
- Process exits after the manual close.
- Logs show:
  - `first_window_attempt_requested: true`
  - `cef_initialize_called: true`
  - `browser_window_created: true`
  - `cef_message_loop_entered: true`
  - `cef_shutdown_called: true`
  - `shutdown_clean: true`
  - `tor_spawn_attempted: false`
  - `cef_proxy_apply_performed: false`
  - `direct_clearnet_fallback_allowed: false`
  - `proxy_bypass_allowed: false`
- `chrome_debug.log` shows no Keychain / Safe Storage / OSCrypt / `userCanceledErr` issue.
- Confirmation remains limited to local first-window behavior only.

## What This Plan Does Not Do / Does Not Confirm

This plan does **not**:

- launch Tor, connect to Tor, query the Tor control port, or probe SOCKS
- enable external browsing, add direct clearnet fallback, or add proxy bypass
- weaken default-deny CEF hardening
- automate any GUI clicking or use AppleScript / System Events / Accessibility automation
- read or write the Keychain, or ask the user to click Allow
- store passwords, cookies, tokens, or secrets; add custom crypto
- add any automatic app launch to CI
- package, sign, notarize, or publish
- bundle Tor or CEF in git — binaries remain developer-supplied / external and **not bundled**

It does **not** confirm the app, browsing, Tor bootstrap, proxy application, leak safety, anonymity, or production readiness. Local app remains **NOT CONFIRMED** until an attended manual-close run succeeds.

## Stop / Fail-Closed Conditions

Stop and record honestly if:

- Fabricating app confirmation, clean shutdown, browsing PASS, or leak safety → **stop**
- Recording `shutdown_clean: true` without an actual attended clean manual close → **stop**
- Automating a window close or any GUI click → **stop**
- Entering a keychain password or clicking Allow to "get past" a prompt → **stop**; Deny the prompt
- Launching Tor, connecting to Tor, querying the control port, or probing SOCKS → **stop**; out of scope
- Weakening default-deny CEF hardening, adding clearnet fallback, or adding proxy bypass → **stop**
- Adding the manual-close mode to CI → **stop**; it is local-only
- Claiming release readiness → **stop**

## Follow-Up Branch

Recommended next branch: `feature/private-alpha-attended-manual-close-run`

That branch is for a developer to perform the attended manual-close run and honestly record the result (limited local first-window confirmation, or a failure record). If the script needs further work before an attended run, use `feature/private-alpha-manual-close-script-mode`.

**Downstream:** A successful attended manual-close run is recorded in [private-alpha-local-first-window-confirmation-summary.md](private-alpha-local-first-window-confirmation-summary.md) (limited local first-window confirmation for that developer machine only).

## Public Release Remains Blocked

Public release remains **BLOCKED** / not ready. Distribution blockers still apply. This plan does **not** change the public release decision.

Upstream records: [private-alpha-local-first-window-confirmation.md](private-alpha-local-first-window-confirmation.md), [private-alpha-app-run-retry-after-keychain-avoidance.md](private-alpha-app-run-retry-after-keychain-avoidance.md), and [cef-keychain-safe-storage-avoidance.md](cef-keychain-safe-storage-avoidance.md).

## CI-Safe Doc Check

```sh
./scripts/ltor-prototype.sh private-alpha-manual-close-path-plan-check
./scripts/ltor-prototype.sh private-alpha-local-first-window-confirmation-check
```

Validated by `./scripts/check-private-alpha-manual-close-path-plan.sh` (doc/check only; no Tor launch, connect, control port, SOCKS probe, CEF launch, app open, network, signing, notarization, packaging, publishing, downloading, or release actions).
