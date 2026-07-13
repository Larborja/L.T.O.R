# L.T.O.R Private-Alpha App-Run Retry Keychain Failure Record

L.T.O.R is an **experimental Tor-first privacy browser prototype** in **private alpha**. This document records a **private-alpha app-run retry keychain failure only** — a dedicated, honest record of the macOS Keychain / Chromium Safe Storage first-open blocker observed during the app-run retry documented in [private-alpha-local-app-run-retry.md](private-alpha-local-app-run-retry.md).

**This is not a public release.** **Public release remains not ready.** The app remains **experimental**. **Manual validation required**. It does not guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

This branch is **docs/check-only failure recording**. This branch does not implement the fix. It does not run the app, launch CEF, or launch Tor.

**Passing this failure-record doc check does not mean the app is confirmed.**

## Status: Keychain Failure Record Only

| Aspect | Failure-record finding |
|--------|------------------------|
| Document type | App-run retry keychain failure record — **not public release** |
| Recording date | 2026-07-13 |
| Public release decision | **BLOCKED** — remains not ready |
| Previous app-run retry | **ATTEMPTED** — see [private-alpha-local-app-run-retry.md](private-alpha-local-app-run-retry.md) |
| CEF launch | **ATTEMPTED** — launched far enough to trigger the Keychain / Safe Storage prompt |
| macOS Keychain / Chromium Safe Storage prompt | **OBSERVED** |
| Keychain access | **DENIED** — password not entered |
| Log evidence | `userCanceledErr (-128)` |
| App/window | **briefly opened then closed on its own** |
| Process after attempt | **not running** |
| Local private-alpha app confirmed | **NOT CONFIRMED** |
| Tor launch | **NOT ATTEMPTED** |
| CEF proxy apply | **NOT PERFORMED** |
| External browsing | **remained gated/fail-closed** |
| Fix implemented on this branch | **no** — docs/check-only |
| Follow-up fix branch | `feature/cef-keychain-safe-storage-avoidance` |

**Defaults to NOT RUN / PENDING / BLOCKED / NOT CONFIRMED unless real manual evidence exists.**

## Scope

This keychain failure record documents the first-open blocker after:

- [private-alpha-local-app-run-retry.md](private-alpha-local-app-run-retry.md)
- [private-alpha-local-prereq-recheck.md](private-alpha-local-prereq-recheck.md)
- [private-alpha-manual-run-results.md](private-alpha-manual-run-results.md)

This failure record does **not**:

- run the app, launch CEF, or launch Tor
- implement the keychain / Safe Storage avoidance fix
- connect to Tor, query Tor control port, or probe SOCKS
- apply live CEF proxy settings or unlock external browsing
- run network, DNS, IP, WebRTC, leak, or browsing smoke tests
- package, sign, notarize, or publish
- bundle Tor or CEF in git — binaries remain developer-supplied / external and **not bundled**
- change the public release decision
- confirm the app, browsing readiness, Tor bootstrap, proxy application, leak safety, anonymity, or production readiness

## What Happened (Recorded)

During the previous app-run retry ([private-alpha-local-app-run-retry.md](private-alpha-local-app-run-retry.md)), the developer manually launched the staged dev app executable:

```sh
build/local-cef-attempt-window/L.T.O.R CEF Dev.app/Contents/MacOS/ltor-cef-runtime
```

Observed sequence:

1. The previous app-run retry was **ATTEMPTED**.
2. CEF **launched far enough to trigger the macOS Keychain / Chromium Safe Storage prompt**:
   "L.T.O.R CEF Dev wants to use your confidential information stored in Chromium Safe Storage in your keychain."
3. The password was **not entered**; Keychain access was **DENIED**.
4. The **app briefly opened then closed on its own**.
5. The **process was not running after the attempt** — `ps aux | grep -i "ltor-cef-runtime" | grep -v grep || true` showed no running process.

## Log Evidence

Logs inspected (no app/CEF/Tor launched by this failure-record branch):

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

## Failure Interpretation

| Item | Finding |
|------|---------|
| Failure class | First-open blocker at macOS Keychain / Chromium Safe Storage prompt |
| Root cause (suspected) | Chromium requests Safe Storage keychain access on startup; denial leaves the app unable to continue and it exits |
| Expected private-alpha behavior | `keychain_integration_used_by_ltor: false`; deny the prompt during private-alpha testing |
| Is this app confirmation? | **no** — the app closing on its own is a blocker, not confirmation |
| Safety posture during failure | Preserved — Tor not launched, proxy not applied, external browsing gated/fail-closed |

## Conclusion

| Item | Result |
|------|--------|
| Previous app-run retry | **ATTEMPTED** |
| CEF launch | **ATTEMPTED** (reached Keychain / Safe Storage prompt) |
| Keychain prompt | **OBSERVED** |
| Keychain access | **DENIED** |
| Log evidence | `userCanceledErr (-128)` |
| App/window | **briefly opened then closed on its own** |
| Process after attempt | **not running** |
| Local private-alpha app | **NOT CONFIRMED** |
| Tor launch | **NOT ATTEMPTED** |
| CEF proxy apply | **NOT PERFORMED** |
| External browsing | **remained gated/fail-closed** |
| Public release | **BLOCKED** |

## What This Record Does Not Confirm

This record does **not** confirm the app, browsing, Tor bootstrap, proxy application, or leak safety.

| Topic | Status |
|-------|--------|
| Private-alpha app confirmed | **NOT CONFIRMED** |
| Browsing works | **NOT CONFIRMED** |
| Tor bootstrap | **NOT CONFIRMED** |
| Proxy application | **NOT CONFIRMED** |
| Leak safety | **NOT CONFIRMED** |
| Public release decision | **BLOCKED** — not ready |
| Anonymity guarantee | **denied** — does not guarantee anonymity |
| Production readiness | **denied** — not production ready |

Passing this failure-record doc check does not mean the app is confirmed.

## Stop / Fail-Closed Conditions

Stop and record honestly if:

- Fabricating app confirmation, browsing PASS, or leak safety → **stop**
- Entering a keychain password to "get past" the prompt during private-alpha testing → **stop**; deny the prompt
- Launching Tor, CEF, or the app on this docs/check-only branch → **stop**; out of scope
- Implementing the fix on this branch → **stop**; fix belongs on `feature/cef-keychain-safe-storage-avoidance`
- Claiming release readiness → **stop**

## Follow-Up Fix Branch

Likely follow-up fix branch: `feature/cef-keychain-safe-storage-avoidance`

That branch may investigate avoiding or safely handling the Chromium Safe Storage keychain prompt for private-alpha local runs (for example, configuring Chromium to use a basic/plaintext password store for the ephemeral local profile, or otherwise not requiring keychain access). It must remain private-alpha only and must not:

- weaken default-deny CEF hardening
- add direct clearnet fallback
- add proxy bypass
- bundle Tor or CEF, or add Tor/CEF downloads or installers
- claim app confirmation, browsing readiness, Tor bootstrap, proxy application, leak safety, anonymity, production readiness, or public release readiness

## Public Release Remains Blocked

Public release remains **BLOCKED** / not ready. Distribution blockers still apply. This failure record does **not** change the public release decision.

Upstream app-run retry record: [private-alpha-local-app-run-retry.md](private-alpha-local-app-run-retry.md) (2026-07-13 — app run ATTEMPTED; Keychain prompt DENIED; app closed on its own; app NOT CONFIRMED; public release not ready).

## CI-Safe Doc Check

```sh
./scripts/ltor-prototype.sh private-alpha-app-run-retry-keychain-failure-record-check
./scripts/ltor-prototype.sh private-alpha-local-app-run-retry-check
```

Validated by `./scripts/check-private-alpha-app-run-retry-keychain-failure-record.sh` (doc-check only; no Tor launch, connect, control port, SOCKS probe, CEF launch, app open, network, signing, notarization, packaging, publishing, downloading, or release actions).
