# L.T.O.R Private-Alpha Tor Launch Manual Opt-In Plan

L.T.O.R is an **experimental Tor-first privacy browser prototype** in **private alpha**. This document defines a **conservative manual opt-in Tor launch plan** for a future human-attended branch. It documents the exact sequence, preflight checks, pass/fail criteria, evidence to record, and stop conditions.

**This is a planning branch only.** This branch does **not** launch Tor, connect to Tor, query the control port, probe SOCKS, apply CEF proxy settings live, enable external browsing, run network/leak tests, or package/release anything.

**This is not a public release.** **Public release remains not ready.** The app remains **experimental**. **Manual validation required**. It does not guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

**Passing this plan's doc check does not mean Tor works, browsing works, or traffic is routed through Tor.**

## Status: Manual Opt-In Tor Launch Plan (No Launch Performed)

| Aspect | Finding |
|--------|---------|
| Document type | Manual opt-in Tor launch plan — **not public release** |
| Recording date | 2026-07-14 |
| Public release decision | **BLOCKED** — **NOT READY FOR PUBLIC RELEASE** |
| Local first-window run | **LIMITED CONFIRMED** — this developer machine only (see [private-alpha-local-first-window-confirmation-summary.md](private-alpha-local-first-window-confirmation-summary.md)) |
| Tor launch | **NOT ATTEMPTED** on this branch |
| Tor bootstrap | **NOT CONFIRMED** |
| CEF proxy apply | **NOT PERFORMED** |
| External browsing | **GATED** / fail-closed |
| Manual opt-in launch | **future branch only** — see [Follow-Up Branch](#follow-up-branch) |

**Tor launch remains NOT ATTEMPTED. Manual opt-in launch is a future branch only. Public release remains BLOCKED.**

## Prior Context

The [private-alpha-tor-launch-readiness-review.md](private-alpha-tor-launch-readiness-review.md) concluded:

- Tor runtime scaffold is **READY FOR REVIEW**.
- Explicit opt-in launch planning is **READY FOR EXPLICIT OPT-IN PLANNING**.
- Live Tor spawn remains **BLOCKED** at the execution boundary (`execution_blocked: true`).
- Local first-window behavior is **LIMITED CONFIRMED** for this developer machine only.
- CEF proxy apply remains **NOT PERFORMED**; external browsing remains gated/fail-closed.

This plan defines what a future **explicit opt-in attempt** branch must do — without performing any launch on this branch.

## What This Branch Does Not Do

This branch does **not**:

- launch Tor or connect to Tor
- query the Tor control port or probe SOCKS
- apply CEF proxy settings live
- unlock external browsing
- run DNS/IP/WebRTC/leak tests or fetch resources
- add direct clearnet fallback or proxy bypass
- weaken default-deny CEF hardening
- read/write Keychain or store secrets/passwords/tokens
- add Tor/CEF downloads, installers, or bundling in git
- package, sign, notarize, publish, or release
- add any manual Tor launch command to CI

CI must remain network-free, Tor-free, and signing-free.

## 1. Required Local Environment Variables (Future Attempt)

A future manual opt-in attempt branch must require **all** of the following before any Tor process start:

| Variable | Required | Example / default | Purpose |
|----------|----------|-------------------|---------|
| `LTOR_RUN_TOR_RUNTIME_TESTS` | **yes** | `1` | Primary explicit opt-in gate (`tor_runtime_tests_enabled()`) |
| `LTOR_TOR_BINARY` | **yes** | `/Users/larborja/Developer/ltor-local-prereqs/tor/tor/tor` | Developer-supplied Tor binary path (not bundled) |
| `LTOR_TOR_DATA_DIR` | **yes** | `$(mktemp -d /tmp/ltor-tor-runtime-dev.XXXXXX)` | Approved temp data directory (must contain `ltor-tor-runtime` prefix) |
| `LTOR_TOR_SOCKS_HOST` | no | `127.0.0.1` | Loopback SOCKS host (documented default) |
| `LTOR_TOR_SOCKS_PORT` | no | `9050` | SOCKS port (documented default) |
| `LTOR_TOR_CONTROL_PORT` | **must remain unset** | — | Control port disabled unless separately reviewed; passive detection only in scaffold |

**Must NOT be set during Tor-only launch validation:**

| Variable | Why blocked |
|----------|-------------|
| `LTOR_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS` | CEF proxy apply is a separate gated step — remains **NOT PERFORMED** during Tor-only launch |
| Any external-browsing unlock env | External browsing remains **GATED** |

Example future preflight env block (planning only — **do not run on this branch**):

```sh
export LTOR_RUN_TOR_RUNTIME_TESTS=1
export LTOR_TOR_BINARY="/Users/larborja/Developer/ltor-local-prereqs/tor/tor/tor"
export LTOR_TOR_DATA_DIR="$(mktemp -d /tmp/ltor-tor-runtime-dev.XXXXXX)"
export LTOR_TOR_SOCKS_HOST="127.0.0.1"
export LTOR_TOR_SOCKS_PORT="9050"
# Do NOT set LTOR_TOR_CONTROL_PORT unless separately reviewed.
# Do NOT set LTOR_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS during Tor-only launch.
```

## 2. Required Preflight Checks (Future Attempt)

Before any future Tor launch attempt, a human must complete these checks in order:

### Binary and env

1. `LTOR_RUN_TOR_RUNTIME_TESTS=1` is explicitly set (human acknowledges manual validation).
2. `LTOR_TOR_BINARY` is set, exists, and is executable.
3. No Tor binary is bundled in git (developer-supplied only).
4. `LTOR_TOR_DATA_DIR` is under system temp with `ltor-tor-runtime` prefix (see [tor-runtime.md](tor-runtime.md)).

### Network posture (must remain locked)

5. SOCKS strategy documented: loopback `127.0.0.1:9050` only.
6. `LTOR_TOR_CONTROL_PORT` remains **unset** (disabled) unless separately reviewed.
7. External browsing remains **GATED** / fail-closed.
8. CEF proxy apply remains **NOT PERFORMED** / disabled.
9. No direct clearnet fallback (`direct_clearnet_fallback_allowed: false`).
10. No proxy bypass (`proxy_bypass_allowed: false`).

### CI-safe preflight (allowed now; no launch)

These may be run on any branch including this one — they do **not** launch Tor:

```sh
cd "/Users/larborja/Documents/LTOR/ltor-browser-code"

# Tor env wire-up doc-check + optional local binary presence only
./scripts/check-private-alpha-local-tor-env-wire-up.sh --local-diagnostics

# Tor runtime demo — planning/dry-run only (never spawns)
./scripts/run-local-tor-demo.sh --check-only
./scripts/run-local-tor-demo.sh --plan

# Readiness review + first-window summary checks
./scripts/check-private-alpha-tor-launch-readiness-review.sh
./scripts/check-private-alpha-local-first-window-confirmation-summary.sh
```

## 3. Expected Manual Launch Behavior (Future Attempt Branch Only)

Tor launch may be attempted **only** on a future explicit opt-in branch (not this one, not CI). Expected behavior:

1. Human sets all required env vars and completes preflight checks.
2. Human runs the sanctioned manual opt-in command documented on the attempt branch (must remain local-only, not in CI).
3. Tor process start evidence is recorded (PID or process status if applicable).
4. Bootstrap evidence is recorded **honestly** — do not assume bootstrap from partial logs.
5. Shutdown/cleanup is recorded (process exits; data dir cleanup if applicable).
6. **CEF proxy apply must NOT be performed** just because Tor launched.
7. **External browsing must NOT be unlocked** just because Tor launched.
8. Locked start page posture (`Browsing locked — Tor-first routing pending`) may remain until separate proxy/unlock branches.

The current scaffold's live execution boundary remains **BLOCKED** (`execution_blocked: true`). The attempt branch may need gate-hardening work before a real spawn is possible — see [Follow-Up Branch](#follow-up-branch).

## 4. Pass/Fail Criteria (Future Attempt)

### PASS (limited Tor launch only — not browsing confirmation)

Record PASS only if **all** of the following are true:

- Opt-in gates were explicit (`LTOR_RUN_TOR_RUNTIME_TESTS=1` + `LTOR_TOR_BINARY` set).
- Tor binary was present and executable.
- Tor process started (observed PID or equivalent process evidence).
- Bootstrap evidence recorded honestly (e.g. log line showing bootstrap progress or `Bootstrapped 100%` if available — inconclusive is FAIL).
- Shutdown/cleanup observed (process no longer running after manual stop).
- CEF proxy apply remained **NOT PERFORMED**.
- External browsing remained **GATED** / fail-closed.
- No Keychain prompt, password request, or unexpected network permission prompt.

PASS is **limited Tor process launch evidence only** — not browsing readiness, not leak safety, not anonymity, not production readiness.

### FAIL / BLOCKED

Record FAIL or BLOCKED if any of:

- Tor binary missing or not executable.
- Opt-in gate not set (`LTOR_RUN_TOR_RUNTIME_TESTS` unset).
- Launch fails or process exits immediately.
- Bootstrap inconclusive or not observed.
- Cleanup incomplete (orphan Tor process).
- macOS Keychain / Chromium Safe Storage prompt appears.
- Any password/secrets request.
- Unexpected network permission prompt.
- CEF proxy apply performed unexpectedly.
- External browsing unlocked unexpectedly.
- Any attempt to run in CI.

## 5. Evidence to Record (Future Attempt Branch)

The future attempt branch must honestly record:

| Evidence item | Required |
|---------------|----------|
| Exact env vars used | yes |
| Exact command used | yes |
| Tor binary path | yes |
| Data directory path | yes |
| SOCKS host/port | yes |
| Control port disabled or used | yes (must be disabled by default) |
| Process PID or process status | if applicable |
| Bootstrap status | honest — inconclusive if not observed |
| Shutdown/cleanup result | yes |
| Logs/output tail | yes |
| CEF proxy apply **NOT PERFORMED** | yes — must confirm |
| External browsing remained gated/fail-closed | yes — must confirm |
| Keychain prompt appeared | yes/no |
| Attended vs unattended | yes |

Do not fabricate bootstrap or cleanup evidence.

## 6. Stop Conditions

Stop immediately and record honestly if:

- Tor binary missing or not executable → **stop**
- `LTOR_RUN_TOR_RUNTIME_TESTS` not set → **stop** (no launch without explicit opt-in)
- Unexpected network permission prompt → **stop**
- macOS Keychain / Chromium Safe Storage prompt → **stop**; Deny it
- Any request for password/secrets → **stop**
- Tor launch attempted without explicit opt-in → **stop**
- CEF proxy apply or external browsing unlock happens unexpectedly → **stop**
- CI attempts to launch Tor → **stop**
- Claiming Tor works, browsing works, leak safety, anonymity, or public release readiness → **stop**

## 7. Future Branch Options

| Branch | When to use |
|--------|-------------|
| `feature/private-alpha-tor-launch-manual-opt-in-attempt` | If this plan is sufficient — perform the attended manual opt-in Tor launch attempt and record honest results |
| `feature/private-alpha-tor-launch-opt-in-gate-hardening` | If the live execution boundary or spawn wiring needs code work before a safe attempt is possible |

Neither branch may claim browsing readiness, leak safety, anonymity, production readiness, or public release readiness without separate evidence.

## What This Plan Does Not Confirm

| Topic | Status |
|-------|--------|
| Tor works | **NOT CONFIRMED** |
| Tor bootstrap | **NOT CONFIRMED** |
| Browsing readiness | **NOT CONFIRMED** |
| Traffic routed through Tor | **NOT CLAIMED** |
| CEF proxy application | **NOT PERFORMED** |
| External browsing | **GATED** |
| Leak safety | **NOT CONFIRMED** |
| Anonymity | **NOT CLAIMED** |
| Production readiness | **denied** — not production ready |
| Public release | **BLOCKED** |

Local first-window remains **LIMITED CONFIRMED** only (this developer machine).

## Follow-Up Branch

Recommended next branch: `feature/private-alpha-tor-launch-manual-opt-in-attempt`

That branch may perform the attended manual opt-in Tor launch attempt using this plan's env vars, preflight checks, and evidence template — if the live execution boundary permits. Use `feature/private-alpha-tor-launch-opt-in-gate-hardening` first if spawn wiring remains blocked.

**Downstream:** The attempt was recorded in [private-alpha-tor-launch-manual-opt-in-attempt.md](private-alpha-tor-launch-manual-opt-in-attempt.md) as **BLOCKED BY EXECUTION BOUNDARY** (Tor NOT ATTEMPTED; no live command in `run-local-tor-demo.sh`). Later branches added the gated harness and recorded one human-attended minimal `tor --version` SUCCESS; see [private-alpha-tor-launch-live-attempt-record.md](private-alpha-tor-launch-live-attempt-record.md) and [private-alpha-tor-launch-minimal-success-record.md](private-alpha-tor-launch-minimal-success-record.md). Tor bootstrap remains NOT CONFIRMED; public release remains BLOCKED.

## Public Release Remains Blocked

Public release remains **BLOCKED** / **NOT READY FOR PUBLIC RELEASE**. This plan does **not** change the public release decision.

Upstream records: [private-alpha-tor-launch-readiness-review.md](private-alpha-tor-launch-readiness-review.md), [private-alpha-local-first-window-confirmation-summary.md](private-alpha-local-first-window-confirmation-summary.md), [tor-runtime.md](tor-runtime.md), and [cef-enforcement-plan.md](cef-enforcement-plan.md).

## CI-Safe Doc Check

```sh
./scripts/ltor-prototype.sh private-alpha-tor-launch-manual-opt-in-plan-check
./scripts/ltor-prototype.sh private-alpha-tor-launch-readiness-review-check
```

Validated by `./scripts/check-private-alpha-tor-launch-manual-opt-in-plan.sh` (doc-check only; no Tor launch, connect, control port, SOCKS probe, CEF launch, app open, network, signing, notarization, packaging, publishing, downloading, or release actions).
