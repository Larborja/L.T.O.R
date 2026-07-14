# L.T.O.R Private-Alpha Tor Bootstrap Manual Attempt Plan

L.T.O.R is an **experimental Tor-first privacy browser prototype** in **private alpha**. This document is a **conservative manual attempt plan** for the first human-attended gated Tor bootstrap attempt. It uses the daemon lifecycle scaffold’s planned command shape and gates. It is **docs/check-only**. It does **not** launch Tor, start a Tor network daemon, connect to Tor, query the control port, probe SOCKS, apply CEF proxy settings, launch the CEF app, unlock browsing, or run DNS/IP/WebRTC/leak tests.

**This is not a public release.** **Public release remains not ready.** The app remains **experimental**. **Manual validation required**. It does not guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

**Passing this plan's check does not mean Tor bootstrap works, browsing works, or traffic is routed through Tor.**

## Status: Bootstrap Manual Attempt PLANNED / NOT PERFORMED

| Aspect | Finding |
|--------|---------|
| Document type | Bootstrap manual attempt plan — **not public release** |
| Recording date | 2026-07-14 |
| Change type | **docs/check-only** — no Rust/runtime live code; no live Tor |
| Minimal `tor --version` spawn | remains **LIMITED CONFIRMED** (upstream) |
| Daemon lifecycle | remains **SCAFFOLDED / NOT LIVE CONFIRMED** |
| Bootstrap manual attempt | **PLANNED / NOT PERFORMED** |
| Tor bootstrap | **NOT CONFIRMED** |
| SOCKS readiness | **NOT CONFIRMED** |
| Control port | **NOT USED** |
| CEF app | **NOT LAUNCHED** |
| CEF proxy apply | **NOT PERFORMED** |
| External browsing | **GATED** / fail-closed |
| Public release | **BLOCKED** |

**This branch does not perform a bootstrap attempt. Tor bootstrap remains NOT CONFIRMED. Public release remains BLOCKED.**

## Upstream Context

- [private-alpha-tor-launch-minimal-success-record.md](private-alpha-tor-launch-minimal-success-record.md): gated `tor --version` spawn **LIMITED CONFIRMED**.
- [private-alpha-tor-bootstrap-readiness-plan.md](private-alpha-tor-bootstrap-readiness-plan.md): bootstrap readiness planning; control port disabled by default; SOCKS probe deferred.
- [private-alpha-tor-daemon-lifecycle-scaffold.md](private-alpha-tor-daemon-lifecycle-scaffold.md): planning-only lifecycle stages and fixed future daemon argv shape; even with planning gates, `command_planned_daemon_start_blocked`; never calls `Command::spawn`.

## Exact Manual Bootstrap Attempt Scope

In scope for a **future** human-attended local-only attempt (not this branch):

1. Set all required env gates in an interactive developer shell (`CI` unset).
2. Create a fresh approved temp `LTOR_TOR_DATA_DIR` containing `ltor-tor-runtime`.
3. Run repo-supported preflight / plan dry-run surfaces only until gates report ready.
4. Start developer-supplied Tor with the **planned fixed command shape** (no shell).
5. Observe **bounded, sanitized** process output for bootstrap progress only.
6. Shut down via repo-supported child-process lifecycle; confirm exit.
7. Inspect and remove the temp data dir; record cleanup honestly.
8. Record pass/fail/inconclusive without browsing, proxy, control-port, or SOCKS probe claims.

Out of scope (must remain blocked):

- CEF app launch
- CEF proxy apply
- external browsing unlock
- Tor control port
- SOCKS connect/probe (unless a later separate review)
- DNS/IP/WebRTC/leak tests
- resource fetching / clearnet browsing
- CI live Tor
- public release claims

## Exact Preflight Checklist (Future Attempt)

Before any future live attempt:

1. Confirm branch is from latest `main`; working tree clean for that attempt record.
2. Confirm Tor binary exists and is executable at the configured path.
3. Create fresh `LTOR_TOR_DATA_DIR` via `mktemp` path containing `ltor-tor-runtime`.
4. Confirm `LTOR_TOR_CONTROL_PORT` unset.
5. Confirm `LTOR_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS` unset.
6. Confirm `CI` unset.
7. Confirm CEF app will not be launched.
8. Confirm no Keychain/password/OS network-permission prompts are expected; stop if any appear.
9. Run CI-safe scaffold/plan checks first.
10. Run daemon lifecycle / harness plan dry-run only; do **not** proceed if plan reports unexpected blocked/unsafe state.
11. Only then consider one gated live daemon start on a later attempt branch.

## Exact Future Env Gates

| Gate | Required state |
|------|----------------|
| `LTOR_RUN_TOR_RUNTIME_TESTS` | `1` |
| `LTOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTE` | `1` |
| `LTOR_PRIVATE_ALPHA_MANUAL_VALIDATION_ACKNOWLEDGED` | `1` |
| `LTOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_ATTEMPT` | `1` |
| `LTOR_TOR_BINARY` | `/Users/larborja/Developer/ltor-local-prereqs/tor/tor/tor` (developer-supplied; executable; not bundled) |
| `LTOR_TOR_DATA_DIR` | fresh approved temp path containing `ltor-tor-runtime` |
| `LTOR_TOR_SOCKS_HOST` | `127.0.0.1` |
| `LTOR_TOR_SOCKS_PORT` | `9050` |
| `LTOR_TOR_CONTROL_PORT` | **unset** |
| `LTOR_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS` | **unset** |
| `CI` | **unset** |
| CEF app | **not launched** |
| External browsing | **locked / fail-closed** |

Suggested future setup sketch (not executed on this branch):

```sh
export LTOR_RUN_TOR_RUNTIME_TESTS=1
export LTOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTE=1
export LTOR_PRIVATE_ALPHA_MANUAL_VALIDATION_ACKNOWLEDGED=1
export LTOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_ATTEMPT=1
export LTOR_TOR_BINARY="/Users/larborja/Developer/ltor-local-prereqs/tor/tor/tor"
export LTOR_TOR_DATA_DIR="$(mktemp -d "${TMPDIR:-/tmp}/ltor-tor-runtime.XXXXXX")"
export LTOR_TOR_SOCKS_HOST="127.0.0.1"
export LTOR_TOR_SOCKS_PORT="9050"
unset LTOR_TOR_CONTROL_PORT
unset LTOR_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS
unset CI
```

## Exact Future Command Shape

Non-shell, fixed args only (aligns with daemon lifecycle scaffold):

- developer-supplied Tor binary (`LTOR_TOR_BINARY`)
- `--DataDirectory "${LTOR_TOR_DATA_DIR}"`
- `--SocksPort "127.0.0.1:9050"`
- **no** control-port argument
- **no** shell
- **no** browser or CEF invocation
- **no** proxy apply
- **no** browsing unlock

Live start must remain unreachable by default and must never be added to CI.

## Future Bounded Output Capture Expectations

- capture sanitized stdout/stderr only
- do not stream secrets
- do not store raw sensitive paths beyond the approved local data-dir path
- redact private paths to basename in diagnostics where possible
- record bootstrap lines/progress if emitted (for example sanitized `Bootstrapped N%` summaries)
- record timeout if bootstrap progress is not observed within a bounded window
- record process PID if available
- record whether the process remains running during observation
- do **not** query the control port
- do **not** probe SOCKS unless separately reviewed in a later branch
- do **not** browse

## Future Shutdown / Cleanup Expectations

- request shutdown using repo-supported child-process lifecycle only
- wait a bounded time for exit
- if needed, terminate using conservative local child-handle handling only (no arbitrary-PID kill of unrelated processes)
- confirm no Tor daemon remains (`ps` evidence for the attempted child only)
- inspect temp data dir at shallow depth (`find … -maxdepth 2`)
- remove temp data dir (`rm -rf` of the approved temp path only)
- confirm temp data dir removed
- record failures honestly (do not claim cleanup success if removal fails)

## Pass / Fail / Inconclusive Categories

| Category | Meaning |
|----------|---------|
| **PASS LIMITED** | Daemon starts; sanitized bootstrap progress observed; shutdown succeeds; cleanup succeeds; no CEF/proxy/browsing/control/SOCKS/leak tests |
| **FAIL BLOCKED** | Gates/env/binary/permission/macOS prompt prevents attempt |
| **FAIL START** | Daemon fails to start |
| **FAIL OBSERVE** | Daemon starts but no bootstrap evidence within bounded observation |
| **FAIL SHUTDOWN** | Daemon starts but shutdown/cleanup fails |
| **FAIL SAFETY** | Unexpected CEF/proxy/browsing/control/network/leak behavior appears |
| **INCONCLUSIVE** | Logs are insufficient or ambiguous |

Incomplete bootstrap evidence must never be recorded as SUCCESS or PASS LIMITED.

## Stop Conditions

Stop immediately and record honestly if:

- missing or non-executable Tor binary
- unexpected password prompt
- unexpected Keychain prompt
- unexpected macOS permission prompt
- control port becomes required unexpectedly
- CEF app launches unexpectedly
- CEF proxy apply occurs unexpectedly
- external browsing unlock occurs unexpectedly
- request to browse / check IP / check leaks
- network fetch outside Tor daemon bootstrap itself
- unbounded process/log capture
- data dir cleanup fails
- any CI path attempts live Tor
- any overclaim appears in docs/checks

## Evidence That Must Be Recorded (Future Attempt Branch)

- exact env gates (binary path may be noted; redact other private paths to basename in summaries)
- exact plan dry-run command and result
- exact live command used (if attempted)
- process start / PID evidence
- sanitized bootstrap progress (or timeout / incomplete)
- shutdown method and exit observation
- data-dir inspect + cleanup result
- explicit negatives: `control_port_used`, `socks_port_probed`, `cef_app_launched`, `cef_proxy_apply_performed`, `external_browsing_unlocked`, `public_release: BLOCKED`

## What Must Remain Blocked / Unconfirmed

| Topic | Status on this branch |
|-------|------------------------|
| Minimal `tor --version` spawn | **LIMITED CONFIRMED** (upstream only) |
| Daemon lifecycle live | **SCAFFOLDED / NOT LIVE CONFIRMED** |
| Bootstrap manual attempt | **PLANNED / NOT PERFORMED** |
| Tor bootstrap | **NOT CONFIRMED** |
| SOCKS readiness | **NOT CONFIRMED** |
| Control port | **NOT USED** |
| CEF app | **NOT LAUNCHED** |
| CEF proxy apply | **NOT PERFORMED** |
| External browsing | **GATED** / fail-closed |
| Public release | **BLOCKED** |

## What This Plan Does Not Do

- does not launch Tor or start a Tor daemon
- does not connect to Tor, query the control port, or probe SOCKS
- does not apply CEF proxy settings or launch the CEF app
- does not unlock external browsing
- does not run DNS/IP/WebRTC/leak tests or fetch resources
- does not add live Tor bootstrap to CI
- does not claim anonymity, leak safety, browsing readiness, production readiness, or public release readiness

Normal CI remains **CEF-free, Tor-free, network-free, signing-free**.

## Follow-Up Branch

Recommended next branch: `feature/private-alpha-tor-bootstrap-output-capture-scaffold`

**Downstream:** The output-capture scaffold was added in [private-alpha-tor-bootstrap-output-capture-scaffold.md](private-alpha-tor-bootstrap-output-capture-scaffold.md) (SCAFFOLDED / NOT LIVE ACTIVE). Next recommended: `feature/private-alpha-tor-daemon-shutdown-cleanup-scaffold`.

**Further downstream:** The shutdown/cleanup scaffold is documented in [private-alpha-tor-daemon-shutdown-cleanup-scaffold.md](private-alpha-tor-daemon-shutdown-cleanup-scaffold.md) (SCAFFOLDED / NOT LIVE ACTIVE). The bootstrap attempt harness scaffold is in [private-alpha-tor-bootstrap-attempt-harness-scaffold.md](private-alpha-tor-bootstrap-attempt-harness-scaffold.md) (SCAFFOLDED / LIVE BLOCKED). The harness manual run plan is in [private-alpha-tor-bootstrap-harness-manual-run-plan.md](private-alpha-tor-bootstrap-harness-manual-run-plan.md) (PLANNED / NOT PERFORMED). The live-enable scaffold is in [private-alpha-tor-bootstrap-live-enable-scaffold.md](private-alpha-tor-bootstrap-live-enable-scaffold.md) (SCAFFOLDED / NOT EXECUTED). Next: `feature/private-alpha-tor-bootstrap-manual-run-record`.

Bounded sanitized output capture was the main missing piece between the daemon lifecycle planning scaffold and a safe human-attended bootstrap harness. Alternatives if work is split differently:

- `feature/private-alpha-tor-daemon-shutdown-cleanup-scaffold` if shutdown should come first
- `feature/private-alpha-tor-bootstrap-attempt-harness-scaffold` if output capture and shutdown can be combined safely

Do **not** jump from this plan to browsing, proxy apply, SOCKS probe, or leak validation.

## Public Release Remains Blocked

Public release remains **BLOCKED** / **NOT READY FOR PUBLIC RELEASE**. This document does **not** change the public release decision.

Upstream records: [private-alpha-tor-daemon-lifecycle-scaffold.md](private-alpha-tor-daemon-lifecycle-scaffold.md), [private-alpha-tor-bootstrap-readiness-plan.md](private-alpha-tor-bootstrap-readiness-plan.md), [private-alpha-tor-launch-minimal-success-record.md](private-alpha-tor-launch-minimal-success-record.md), [private-alpha-tor-launch-live-attempt-record.md](private-alpha-tor-launch-live-attempt-record.md), and [tor-runtime.md](tor-runtime.md).

## CI-Safe Doc Check

```sh
./scripts/ltor-prototype.sh private-alpha-tor-bootstrap-manual-attempt-plan-check
```

Validated by `./scripts/check-private-alpha-tor-bootstrap-manual-attempt-plan.sh` (doc-check only; no Tor launch, connect, control port, SOCKS probe, CEF launch, app open, network, signing, notarization, packaging, publishing, downloading, or release actions).
