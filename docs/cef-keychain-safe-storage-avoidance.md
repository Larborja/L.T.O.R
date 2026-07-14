# L.T.O.R CEF Keychain / Chromium Safe Storage Avoidance

L.T.O.R is an **experimental Tor-first privacy browser prototype** in **private alpha**. This document describes a **conservative, private-alpha CEF Keychain / Chromium Safe Storage avoidance scaffold** intended so that private-alpha app runs do **not** request macOS Keychain access.

**This is not a public release.** **Public release remains not ready.** The app remains **experimental**. **Manual validation required**. It does not guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

**This branch adds code-level avoidance scaffolding plus docs/check.** It does not run the app, launch CEF, or launch Tor in CI.

**Passing this doc/check does not mean the app is confirmed.** App confirmation still requires a follow-up manual retry.

## Status: Keychain / Safe Storage Avoidance Scaffold

| Aspect | Finding |
|--------|---------|
| Document type | CEF Keychain / Safe Storage avoidance scaffold — **not public release** |
| Recording date | 2026-07-14 |
| Public release decision | **BLOCKED** — remains not ready |
| Change type | Code-level CEF avoidance scaffolding + docs/check |
| Previous failure | macOS Keychain / Chromium Safe Storage prompt; access **DENIED**; app closed on its own |
| Log evidence | `userCanceledErr (-128)` |
| Keychain access requested by L.T.O.R | **no** — not intentionally requested |
| Secrets/passwords/tokens stored | **no** — none stored anywhere |
| Custom crypto added | **no** |
| Default-deny CEF hardening | **intact** |
| External browsing | **remains gated/fail-closed** |
| Tor launch | **NOT ATTEMPTED** |
| CEF proxy apply | **NOT PERFORMED** |
| Local private-alpha app confirmed | **NOT CONFIRMED** — pending manual retry |
| Follow-up branch | `feature/private-alpha-app-run-retry-after-keychain-avoidance` |

**Defaults to NOT RUN / PENDING / BLOCKED / NOT CONFIRMED unless real manual evidence exists.**

## Background: The Previous Failure

The previous local app-run retry (see [private-alpha-local-app-run-retry.md](private-alpha-local-app-run-retry.md) and [private-alpha-app-run-retry-keychain-failure-record.md](private-alpha-app-run-retry-keychain-failure-record.md)) showed:

1. App run: **ATTEMPTED**.
2. CEF launch: **ATTEMPTED** — launched far enough to trigger the macOS Keychain / Chromium Safe Storage prompt:
   "L.T.O.R CEF Dev wants to use your confidential information stored in Chromium Safe Storage in your keychain."
3. Keychain access: **DENIED** — password not entered.
4. Log evidence: `Keychain lookup failed: Error Domain=NSOSStatusErrorDomain Code=-128 "userCanceledErr" (-128)`.
5. The app **briefly opened then closed on its own**; the process was **not running after the attempt**.

## Avoidance Principles

- L.T.O.R **must not depend on the macOS Keychain** for private-alpha browser storage.
- Keychain access **must not be requested intentionally**.
- Any avoidance **must be conservative and testable**.
- Do **not** persist secrets. Do **not** read/write the Keychain. Do **not** request Keychain permissions.
- Do **not** ask the user to click "Allow".
- Do **not** store passwords, cookies, tokens, or browser secrets.
- Do **not** add custom crypto.
- Do **not** make strong guarantees that Keychain prompts can never occur unless verified by manual validation.
- Keep default-deny CEF hardening intact and keep the ephemeral profile/cache behavior intact.

## What This Scaffold Adds

Code:

- `apps/desktop/cef/include/ltor_cef/cef_keychain_safe_storage_avoidance.hpp`
- `apps/desktop/cef/src/cef_keychain_safe_storage_avoidance.cpp`

The policy exposes a locked summary and a conservative list of Chromium command-line switches. It is wired into the CEF first-window app via `CefApp::OnBeforeCommandLineProcessing`, which applies the switches to every process (browser + helpers) before Chromium initializes. Because the switches are applied before `CefInitialize`, they take effect for the OSCrypt / password-store code paths that would otherwise reach the macOS Keychain.

The avoidance report is also printed alongside the other CEF policy scaffolds in the runtime diagnostics output (and in the first-window attempt output), so it appears in `attempt-window.log`.

## Command-Line Switches (Exact, Documented, Not Invented)

These are documented, widely-used Chromium switches; they are **not invented** here. Only switches verified against known Chromium usage are enabled.

| Switch | Applied as | Why it is private-alpha safe |
|--------|-----------|------------------------------|
| `--password-store=basic` | `AppendSwitchWithValue("password-store", "basic")` | Forces the "basic" (non-OS) password store backend instead of the OS keychain/keyring backend. L.T.O.R stores no passwords and keeps ephemeral profile/cache, so no Keychain/keyring backend is needed. This is the standard, documented way to keep Chromium off the OS keyring in headless/CI/local contexts. |
| `--use-mock-keychain` | `AppendSwitch("use-mock-keychain")` | macOS: routes OSCrypt through an in-memory mock keychain instead of the real macOS Keychain, avoiding the Chromium Safe Storage prompt. Widely used in Chromium test infrastructure. Harmless (ignored) on non-macOS platforms. |

Notes:

- These switches reduce the likelihood of the Keychain / Safe Storage prompt during private-alpha runs. They are **best-effort and conservative**; this document does **not** guarantee that a Keychain prompt is impossible. If a prompt still appears during private-alpha testing, **deny it**.
- No secret is persisted. The mock keychain / basic store are in-memory / non-OS backends only; nothing is written to the real Keychain.

## Exposed Diagnostics

The policy prints diagnostics similar to the other CEF runtime status output:

- `cef_keychain_safe_storage_avoidance_present: true`
- `cef_keychain_safe_storage_avoidance_enabled: true`
- `cef_keychain_safe_storage_prompt_expected: false`
- `cef_keychain_access_requested_by_ltor: false`
- `cef_keychain_secret_storage_allowed: false`
- `cef_chromium_safe_storage_dependency_allowed: false`
- `cef_keychain_safe_storage_handler_hook_wired: true` when built with libcef linked; `false` in the CI scaffold (no CEF app running)
- `cef_keychain_password_store_basic_switch_enabled: true`
- `cef_keychain_use_mock_keychain_switch_enabled: true`
- `cef_keychain_secret_persistence_allowed: false`
- `cef_keychain_custom_crypto_used: false`
- `manual_validation_required: true`

No app confirmation is claimed by these diagnostics.

## What This Scaffold Does Not Do

This scaffold does **not**:

- run the app, launch CEF, or launch Tor
- connect to Tor, query the Tor control port, or probe SOCKS
- enable external browsing, add direct clearnet fallback, or add proxy bypass
- weaken default-deny CEF hardening
- change the ephemeral profile/cache behavior
- store passwords, cookies, tokens, or browser secrets
- read or write the macOS Keychain, or request Keychain permissions
- add custom crypto
- package, sign, notarize, or publish
- bundle Tor or CEF in git — binaries remain developer-supplied / external and **not bundled**
- confirm the app, browsing readiness, Tor bootstrap, proxy application, leak safety, anonymity, or production readiness

## What This Scaffold Does Not Confirm

This scaffold does **not** confirm the app, browsing, Tor bootstrap, proxy application, or leak safety.

| Topic | Status |
|-------|--------|
| Private-alpha app confirmed | **NOT CONFIRMED** — pending manual retry |
| Browsing works | **NOT CONFIRMED** |
| Tor bootstrap | **NOT CONFIRMED** |
| Proxy application | **NOT CONFIRMED** |
| Leak safety | **NOT CONFIRMED** |
| Keychain prompt eliminated | **NOT VERIFIED** — best-effort avoidance; requires manual retry |
| Public release decision | **BLOCKED** — not ready |
| Anonymity guarantee | **denied** — does not guarantee anonymity |
| Production readiness | **denied** — not production ready |

Passing this doc/check does not mean the app is confirmed. App confirmation still requires a follow-up manual retry.

## Stop / Fail-Closed Conditions

Stop and record honestly if:

- Fabricating app confirmation, browsing PASS, or leak safety → **stop**
- Claiming the Keychain prompt is guaranteed gone without a manual retry → **stop**
- Entering a keychain password to "get past" a prompt during private-alpha testing → **stop**; deny the prompt
- Weakening default-deny CEF hardening, adding clearnet fallback, or adding proxy bypass → **stop**
- Launching Tor, connecting to Tor, querying the control port, or probing SOCKS → **stop**; out of scope
- Claiming release readiness → **stop**

## Optional Local Manual Verification (Gated, Not CI)

This is optional, manual, and **not part of CI**. It does not run automatically. A developer with a local CEF SDK and staged app may, at their discretion, rebuild the staged dev app and manually retry a first-window attempt to observe whether the Keychain / Safe Storage prompt still appears. If a prompt appears, **deny it**. Record the honest result on the follow-up branch.

```sh
# Manual only. Not CI. Do not automate. Deny any Keychain prompt.
# (Local CEF SDK + staged app required; see docs/cef-local-build.md.)
```

## Follow-Up Branch

Likely next branch after this PR merges: `feature/private-alpha-app-run-retry-after-keychain-avoidance`

The manual app-run retry result is recorded in [private-alpha-app-run-retry-after-keychain-avoidance.md](private-alpha-app-run-retry-after-keychain-avoidance.md).

That branch may perform a manual app-run retry to check whether the Keychain / Safe Storage prompt is avoided. It must remain private-alpha only and must not weaken default-deny CEF hardening, add clearnet fallback, add proxy bypass, bundle Tor or CEF, or claim app confirmation, browsing readiness, Tor bootstrap, proxy application, leak safety, anonymity, production readiness, or public release readiness.

**Downstream:** Keychain avoidance was observed effective in a later attended manual-close run; see [private-alpha-local-first-window-confirmation-summary.md](private-alpha-local-first-window-confirmation-summary.md) (limited local first-window confirmation for that developer machine only; Keychain prompt NOT OBSERVED during that run).

## Public Release Remains Blocked

Public release remains **BLOCKED** / not ready. Distribution blockers still apply. This scaffold does **not** change the public release decision.

Upstream failure records: [private-alpha-local-app-run-retry.md](private-alpha-local-app-run-retry.md) and [private-alpha-app-run-retry-keychain-failure-record.md](private-alpha-app-run-retry-keychain-failure-record.md).

## CI-Safe Doc/Check

```sh
./scripts/ltor-prototype.sh cef-keychain-safe-storage-avoidance-check
./scripts/ltor-prototype.sh private-alpha-app-run-retry-keychain-failure-record-check
```

Validated by `./scripts/check-cef-keychain-safe-storage-avoidance.sh` (doc/check only; no Tor launch, connect, control port, SOCKS probe, CEF launch, app open, network, signing, notarization, packaging, publishing, downloading, or release actions).
