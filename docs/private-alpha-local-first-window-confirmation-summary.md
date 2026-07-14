# L.T.O.R Private-Alpha Local First-Window Confirmation Summary

L.T.O.R is an **experimental Tor-first privacy browser prototype** in **private alpha**. This document records a **limited local first-window confirmation** for this developer machine after a successful **attended manual-close** run using the local-only manual-close mode (see [private-alpha-attended-manual-close-run.md](private-alpha-attended-manual-close-run.md), [private-alpha-manual-close-path-plan.md](private-alpha-manual-close-path-plan.md), and [cef-keychain-safe-storage-avoidance.md](cef-keychain-safe-storage-avoidance.md)).

**This is not a public release.** **Public release remains not ready.** The app remains **experimental**. **Manual validation required**. It does not guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

**This is a limited local first-window confirmation only.** It confirms the local CEF app can open the locked packaged start page on this developer machine and that the attended manual-close path can exit cleanly. It does **not** confirm browsing, Tor bootstrap, CEF proxy application, leak safety, production readiness, or public release readiness.

**Passing this summary's doc check does not mean the full browser app is confirmed or production ready.**

## Status: Limited Local First-Window Confirmation (This Developer Machine)

| Aspect | Finding |
|--------|---------|
| Document type | Limited local first-window confirmation summary — **not public release** |
| Recording date | 2026-07-14 |
| Public release decision | **BLOCKED** — remains not ready |
| Exact command | `./scripts/run-local-cef-demo.sh --attempt-window-manual-close` |
| Attended run performed | **yes** — human at the developer machine |
| macOS Keychain / Chromium Safe Storage prompt | **NOT OBSERVED** during this observed run |
| Password entered | **no** |
| Keychain "Allow" / "Always Allow" clicked | **no** |
| App/window appeared | **yes** — L.T.O.R CEF Dev window appeared |
| Local start page appeared/loaded | **yes** — packaged local start page loaded |
| Start page title/status | `Browsing locked — Tor-first routing pending` |
| Browsing locked reason shown | Tor stopped / not ready (expected fail-closed posture) |
| App stayed open until manual close | **yes** |
| User manually closed the window | **yes** |
| Terminal command returned after close | **yes** |
| Shutdown clean | **yes** — `shutdown_clean: true`, `shutdown_outcome: user_closed_window` |
| Process after close | **not running** |
| Local first-window run | **LIMITED CONFIRMED** — this developer machine only |
| Full browser app | **NOT PRODUCTION READY** |
| Browsing readiness | **NOT CONFIRMED** |
| Tor launch | **NOT ATTEMPTED** |
| Tor bootstrap | **NOT CONFIRMED** |
| CEF proxy apply | **NOT PERFORMED** |
| External browsing | **remained gated/fail-closed** |
| Leak safety | **NOT CONFIRMED** |
| Anonymity | **NOT CLAIMED** |

**Limited local first-window confirmation only. Public release remains BLOCKED.**

## Scope

This summary follows:

- [private-alpha-attended-manual-close-run.md](private-alpha-attended-manual-close-run.md)
- [private-alpha-manual-close-path-plan.md](private-alpha-manual-close-path-plan.md)
- [private-alpha-local-first-window-confirmation.md](private-alpha-local-first-window-confirmation.md)
- [private-alpha-app-run-retry-after-keychain-avoidance.md](private-alpha-app-run-retry-after-keychain-avoidance.md)
- [cef-keychain-safe-storage-avoidance.md](cef-keychain-safe-storage-avoidance.md)

This summary does **not**:

- claim full app confirmation or production readiness
- claim browsing readiness, Tor bootstrap, proxy application, or leak safety
- claim anonymity or untraceability
- launch Tor, connect to Tor, query the Tor control port, or probe SOCKS
- enable external browsing, add direct clearnet fallback, or add proxy bypass
- weaken default-deny CEF hardening
- add any automatic app launch to CI
- package, sign, notarize, or publish
- bundle Tor or CEF in git
- unblock public release

## Environment

| Variable | Value |
|----------|-------|
| `LTOR_TOR_BINARY` | `/Users/larborja/Developer/ltor-local-prereqs/tor/tor/tor` (executable; not launched) |
| `LTOR_CEF_ROOT` | `/Users/larborja/Developer/ltor-local-prereqs/cef/cef_binary_150.0.11+gb887805+chromium-150.0.7871.115_macosarm64` (directory) |

Tor was **not** launched during this run.

## Attended Manual-Close Run

### Exact Command

```sh
cd "/Users/larborja/Documents/LTOR/ltor-browser-code"
./scripts/run-local-cef-demo.sh --attempt-window-manual-close
```

### Visual Result

- L.T.O.R CEF Dev window appeared.
- Packaged local start page loaded.
- Page title/status showed: `Browsing locked — Tor-first routing pending`.
- The page clearly showed browsing locked because Tor is stopped / not ready (expected fail-closed posture).
- No macOS Keychain / Chromium Safe Storage prompt appeared during the observed run.
- User manually closed the app/window.
- Terminal command returned after manual close.

### Keychain Result

- macOS Keychain / Chromium Safe Storage prompt: **NOT OBSERVED** during this observed run.
- Password entered: **no**.
- Allow / Always Allow clicked: **no**.

### Manual Close Result

- User manually closed the app/window: **yes**.
- Process exited after manual close.
- Shutdown judged clean from logs: `shutdown_clean: true`, `shutdown_outcome: user_closed_window`.

## Log Evidence

From `build/local-cef-attempt-window/attempt-window.log`:

- `local_launch_attempted: true`
- `cef_initialize_called: true`
- `browser_window_created: true`
- `cef_message_loop_entered: true`
- `close_requested: true`
- `cef_shutdown_called: true`
- `shutdown_clean: true`
- `shutdown_outcome: user_closed_window`
- `First window attempt: Minimal local CEF window attempt completed with clean shutdown (safe local start page only).`
- `tor_spawn_attempted: false`
- `cef_proxy_apply_performed: false`
- `direct_clearnet_fallback_allowed: false`
- `proxy_bypass_allowed: false`

Keychain avoidance diagnostics (present):

- `cef_keychain_safe_storage_avoidance_present: true`
- `cef_keychain_safe_storage_avoidance_enabled: true`
- `cef_keychain_safe_storage_prompt_expected: false`
- `cef_keychain_access_requested_by_ltor: false`
- `cef_keychain_secret_storage_allowed: false`
- `cef_chromium_safe_storage_dependency_allowed: false`
- `keychain_integration_used_by_ltor: false`

## Chrome Debug Log

From `build/local-cef-attempt-window/ephemeral/chrome_debug.log`:

- No Keychain / Chromium Safe Storage / OSCrypt / `userCanceledErr (-128)` line observed.
- Only benign OAuth warning observed:
  `Desktop Identity Consistency cannot be enabled as no OAuth client ID and client secret have been configured.`

## What This Summary Confirms

| Item | Status |
|------|--------|
| Local CEF app opens locked packaged start page on this developer machine | **LIMITED CONFIRMED** |
| Attended manual-close path exits cleanly | **LIMITED CONFIRMED** |
| Keychain prompt did not appear during this observed run | **recorded** |
| Browsing readiness | **NOT CONFIRMED** |
| Tor bootstrap | **NOT CONFIRMED** |
| CEF proxy application | **NOT CONFIRMED** |
| Leak safety | **NOT CONFIRMED** |
| Full browser app production ready | **denied** — not production ready |
| Public release | **BLOCKED** — not ready |
| Anonymity guarantee | **denied** — does not guarantee anonymity |

## What This Summary Does Not Confirm

This summary does **not** confirm the full browser app, browsing, Tor bootstrap, proxy application, or leak safety. It does **not** make the app production ready. It does **not** unblock public release.

Passing this summary's doc check does not mean the full browser app is confirmed.

## Stop / Fail-Closed Conditions

Stop and record honestly if:

- Upgrading this to full app confirmation, browsing PASS, or leak safety → **stop**
- Claiming production readiness or public release readiness → **stop**
- Launching Tor, connecting to Tor, querying the control port, or probing SOCKS → **stop**; out of scope
- Weakening default-deny CEF hardening, adding clearnet fallback, or adding proxy bypass → **stop**
- Adding any automatic app launch to CI → **stop**
- Entering a keychain password or clicking Allow → **stop**; Deny the prompt

## Follow-Up Branch

Recommended next branch: `feature/private-alpha-tor-launch-readiness-review`

That branch may review Tor launch readiness as a separate gated step. It must remain private-alpha only and must not claim browsing readiness, leak safety, anonymity, production readiness, or public release readiness without separate evidence.

**Downstream:** Tor launch readiness was reviewed in [private-alpha-tor-launch-readiness-review.md](private-alpha-tor-launch-readiness-review.md) (scaffold READY FOR EXPLICIT OPT-IN PLANNING; live spawn BLOCKED; Tor NOT ATTEMPTED). The manual opt-in launch plan is in [private-alpha-tor-launch-manual-opt-in-plan.md](private-alpha-tor-launch-manual-opt-in-plan.md) (planning only; future attempt branch only).

## Public Release Remains Blocked

Public release remains **BLOCKED** / not ready. Distribution blockers still apply. This summary does **not** change the public release decision.

Upstream records: [private-alpha-attended-manual-close-run.md](private-alpha-attended-manual-close-run.md), [private-alpha-manual-close-path-plan.md](private-alpha-manual-close-path-plan.md), [private-alpha-app-run-retry-after-keychain-avoidance.md](private-alpha-app-run-retry-after-keychain-avoidance.md), and [cef-keychain-safe-storage-avoidance.md](cef-keychain-safe-storage-avoidance.md).

## CI-Safe Doc Check

```sh
./scripts/ltor-prototype.sh private-alpha-local-first-window-confirmation-summary-check
./scripts/ltor-prototype.sh private-alpha-attended-manual-close-run-check
```

Validated by `./scripts/check-private-alpha-local-first-window-confirmation-summary.sh` (doc-check only; no Tor launch, connect, control port, SOCKS probe, CEF launch, app open, network, signing, notarization, packaging, publishing, downloading, or release actions).
