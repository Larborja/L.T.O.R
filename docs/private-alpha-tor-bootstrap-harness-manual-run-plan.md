# L.T.O.R Private-Alpha Tor Bootstrap Harness Manual Run Plan

L.T.O.R is an **experimental Tor-first privacy browser prototype** in **private alpha**. This document is a **conservative manual run plan** for the first human-attended gated Tor bootstrap run that would use the composed bootstrap attempt harness scaffold. It is **docs/check-only**. It does **not** launch Tor, start a Tor network daemon, connect to Tor, query the control port, probe SOCKS, apply CEF proxy settings, launch the CEF app, unlock browsing, or run DNS/IP/WebRTC/leak tests.

**This is not a public release.** **Public release remains not ready.** The app remains **experimental**. **Manual validation required**. It does not guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

**Passing this plan's check does not mean Tor bootstrap works, the harness can run live, browsing works, or traffic is routed through Tor.**

## Status: Bootstrap Harness Manual Run PLANNED / NOT PERFORMED

| Aspect | Finding |
|--------|---------|
| Document type | Bootstrap harness manual run plan — **not public release** |
| Recording date | 2026-07-14 |
| Change type | **docs/check-only** — no Rust/runtime live code; no live Tor |
| Minimal `tor --version` spawn | remains **LIMITED CONFIRMED** (upstream) |
| Daemon lifecycle | remains **SCAFFOLDED / NOT LIVE CONFIRMED** |
| Output capture | remains **SCAFFOLDED / NOT LIVE ACTIVE** |
| Shutdown / cleanup | remains **SCAFFOLDED / NOT LIVE ACTIVE** |
| Bootstrap harness | remains **SCAFFOLDED / LIVE BLOCKED** |
| Bootstrap harness manual run | **PLANNED / NOT PERFORMED** |
| Bootstrap manual attempt | remains **PLANNED / NOT PERFORMED** |
| Tor bootstrap | **NOT CONFIRMED** |
| SOCKS readiness | **NOT CONFIRMED** |
| Control port | **NOT USED** |
| CEF app | **NOT LAUNCHED** |
| CEF proxy apply | **NOT PERFORMED** |
| External browsing | **GATED** / fail-closed |
| Public release | **BLOCKED** |

**This branch does not perform a harness manual run. Tor bootstrap remains NOT CONFIRMED. Public release remains BLOCKED.**

## Upstream Context

- [private-alpha-tor-bootstrap-attempt-harness-scaffold.md](private-alpha-tor-bootstrap-attempt-harness-scaffold.md): inert composition of lifecycle, output-capture, and shutdown/cleanup plans; even with planning gates, `bootstrap_harness_planned_live_blocked`.
- [private-alpha-tor-daemon-lifecycle-scaffold.md](private-alpha-tor-daemon-lifecycle-scaffold.md): fixed future daemon argv shape; daemon start blocked.
- [private-alpha-tor-bootstrap-output-capture-scaffold.md](private-alpha-tor-bootstrap-output-capture-scaffold.md): bounded sanitized capture planning; live capture inactive.
- [private-alpha-tor-daemon-shutdown-cleanup-scaffold.md](private-alpha-tor-daemon-shutdown-cleanup-scaffold.md): owned-child shutdown + approved-temp cleanup planning; live actions inactive.
- [private-alpha-tor-bootstrap-manual-attempt-plan.md](private-alpha-tor-bootstrap-manual-attempt-plan.md): earlier attempt runbook; still PLANNED / NOT PERFORMED.
- [private-alpha-tor-launch-minimal-success-record.md](private-alpha-tor-launch-minimal-success-record.md): gated `tor --version` spawn **LIMITED CONFIRMED**.

## Exact Manual Run Scope

In scope for a **future** human-attended local-only harness run (not this branch):

1. Set all required env gates in an interactive developer shell (`CI` unset).
2. Create a fresh approved temp `LTOR_TOR_DATA_DIR` containing `ltor-tor-runtime`.
3. Confirm Tor binary exists and is executable.
4. Run CI-safe harness / component scaffold checks.
5. Evaluate harness plan dry-run only until composed plans report ready and live-blocked.
6. On a **later** live-enable implementation branch only: start developer-supplied Tor with the planned fixed command shape (no shell).
7. Observe **bounded, sanitized** process output for bootstrap progress only.
8. Shut down via repo-supported child-process lifecycle; confirm exit.
9. Inspect and remove the approved temp data dir; record cleanup honestly.
10. Record pass/fail/inconclusive without browsing, proxy, control-port, or SOCKS probe claims.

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

## Exact Operator Preflight Checklist (Future Run)

Before any future live run:

1. Confirm branch is from latest `main`; working tree clean for that run record.
2. Confirm Tor binary exists and is executable at the configured path.
3. Create fresh `LTOR_TOR_DATA_DIR` via `mktemp` path containing `ltor-tor-runtime`.
4. Confirm `LTOR_TOR_CONTROL_PORT` unset.
5. Confirm `LTOR_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS` unset.
6. Confirm `CI` unset.
7. Confirm CEF app will not be launched.
8. Confirm external browsing remains locked / fail-closed.
9. Confirm no Keychain/password/OS network-permission prompts are expected; stop if any appear.
10. Run CI-safe harness and component scaffold checks first.
11. Evaluate harness plan dry-run only; do **not** proceed if any component reports unexpected blocked/unsafe state.
12. Confirm live-enable scaffold exists and evaluates ready-for-manual-run without auto-running ([private-alpha-tor-bootstrap-live-enable-scaffold.md](private-alpha-tor-bootstrap-live-enable-scaffold.md)).
13. Only after a later manual-run-record / execution branch with explicit human attendance, consider one gated live daemon start under the gates below.

## Exact Future Env Gates

| Gate | Required state |
|------|----------------|
| `LTOR_RUN_TOR_RUNTIME_TESTS` | `1` |
| `LTOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTE` | `1` |
| `LTOR_PRIVATE_ALPHA_MANUAL_VALIDATION_ACKNOWLEDGED` | `1` |
| `LTOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_ATTEMPT` | `1` |
| `LTOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_ENABLE` | `1` (live-enable scaffold gate; does not auto-run) |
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
export LTOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_ENABLE=1
export LTOR_TOR_BINARY="/Users/larborja/Developer/ltor-local-prereqs/tor/tor/tor"
export LTOR_TOR_DATA_DIR="$(mktemp -d "${TMPDIR:-/tmp}/ltor-tor-runtime.XXXXXX")"
export LTOR_TOR_SOCKS_HOST="127.0.0.1"
export LTOR_TOR_SOCKS_PORT="9050"
unset LTOR_TOR_CONTROL_PORT
unset LTOR_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS
unset CI
```

## Exact Future Command Shape

Non-shell, fixed args only (aligns with daemon lifecycle + harness scaffolds):

```sh
"$LTOR_TOR_BINARY" --DataDirectory "$LTOR_TOR_DATA_DIR" --SocksPort "127.0.0.1:9050"
```

Must remain excluded:

- control-port argument
- shell execution
- CEF / browser invocation
- CEF proxy application
- browsing unlock
- SOCKS probe
- leak / DNS / IP / WebRTC tests

Live start must remain unreachable by default and must never be added to CI.

## Expected Harness Pre-Run State

Before any future live enablement, the composed harness plan should report:

| Expectation | Required |
|-------------|----------|
| Lifecycle composed | yes (`daemon_lifecycle_composed` / command planned) |
| Output capture composed | yes (`output_capture_composed` / capture planned) |
| Shutdown/cleanup composed | yes (`shutdown_cleanup_composed`) |
| Live bootstrap attempt | still **blocked** until a later explicit live-enable **execution** / manual-run-record branch (live-enable scaffold may report ready-for-manual-run without starting Tor) |
| Tor bootstrap | **NOT CONFIRMED** |
| Control port used | false |
| SOCKS probed | false |
| CEF proxy applied | false |
| External browsing unlocked | false |

On the current scaffolds, successful planning still yields `bootstrap_harness_planned_live_blocked`. That is correct for this manual-run plan branch.

## Evidence That Must Be Recorded (Future Run Branch)

A future run record should include:

- branch name
- commit SHA
- exact env values, with local paths sanitized where appropriate (basename or approved markers only)
- exact command / harness mode
- plan result before live run
- whether live enablement existed
- whether daemon start was attempted
- whether PID assigned
- sanitized bootstrap output lines, if any
- timeout result, if any
- shutdown result
- cleanup result
- confirmation control port was not used
- confirmation SOCKS was not probed
- confirmation CEF app was not launched
- confirmation CEF proxy was not applied
- confirmation external browsing stayed locked
- confirmation no browser/leak tests were run
- final outcome category

## Future Bounded Observation Expectations

- capture sanitized stdout/stderr only
- do not stream secrets
- do not store raw sensitive paths beyond approved local data-dir labels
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
- macOS Gatekeeper, password, Keychain, or unexpected permission prompt
- any request to bypass macOS protections without a separate reviewed branch
- control port becomes required unexpectedly
- SOCKS probe requested
- CEF app launches unexpectedly
- CEF proxy apply occurs unexpectedly
- external browsing unlock occurs unexpectedly
- browse / check IP / check leaks request
- network fetch outside Tor daemon bootstrap itself
- unbounded process/log capture
- cleanup path not approved
- data dir cleanup fails
- any CI path attempts live Tor
- any overclaim appears in docs/checks

## What Must Remain Blocked / Unconfirmed

| Topic | Status on this branch |
|-------|------------------------|
| Minimal `tor --version` spawn | **LIMITED CONFIRMED** (upstream only) |
| Daemon lifecycle live | **SCAFFOLDED / NOT LIVE CONFIRMED** |
| Output capture | **SCAFFOLDED / NOT LIVE ACTIVE** |
| Shutdown / cleanup | **SCAFFOLDED / NOT LIVE ACTIVE** |
| Bootstrap harness | **SCAFFOLDED / LIVE BLOCKED** |
| Bootstrap harness manual run | **PLANNED / NOT PERFORMED** |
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

Recommended next branch: `feature/private-alpha-tor-bootstrap-live-enable-scaffold`

**Downstream:** The live-enable scaffold was added in [private-alpha-tor-bootstrap-live-enable-scaffold.md](private-alpha-tor-bootstrap-live-enable-scaffold.md) (SCAFFOLDED / NOT EXECUTED). The manual run record is in [private-alpha-tor-bootstrap-manual-run-record.md](private-alpha-tor-bootstrap-manual-run-record.md) (**FAIL BLOCKED** historically — missing live bootstrap run command). The live-run command scaffold is in [private-alpha-tor-bootstrap-live-run-command-scaffold.md](private-alpha-tor-bootstrap-live-run-command-scaffold.md). The gated execution scaffold is in [private-alpha-tor-bootstrap-live-run-execution-scaffold.md](private-alpha-tor-bootstrap-live-run-execution-scaffold.md). Next recommended: `feature/private-alpha-tor-bootstrap-manual-run-record-2`.

Alternatives if work is split differently:

- `feature/private-alpha-tor-bootstrap-attempt-harness-hardening` if more harness hardening is needed first
- `feature/private-alpha-tor-bootstrap-runbook-record-template` if the next step should remain docs-only

Do **not** jump from this plan to browsing, proxy apply, SOCKS probe, or leak validation.

## Public Release Remains Blocked

Public release remains **BLOCKED** / **NOT READY FOR PUBLIC RELEASE**. This document does **not** change the public release decision.

Upstream records: [private-alpha-tor-bootstrap-attempt-harness-scaffold.md](private-alpha-tor-bootstrap-attempt-harness-scaffold.md), [private-alpha-tor-daemon-shutdown-cleanup-scaffold.md](private-alpha-tor-daemon-shutdown-cleanup-scaffold.md), [private-alpha-tor-bootstrap-output-capture-scaffold.md](private-alpha-tor-bootstrap-output-capture-scaffold.md), [private-alpha-tor-daemon-lifecycle-scaffold.md](private-alpha-tor-daemon-lifecycle-scaffold.md), [private-alpha-tor-bootstrap-manual-attempt-plan.md](private-alpha-tor-bootstrap-manual-attempt-plan.md), and [tor-runtime.md](tor-runtime.md).

## CI-Safe Doc Check

```sh
./scripts/ltor-prototype.sh private-alpha-tor-bootstrap-harness-manual-run-plan-check
```

Validated by `./scripts/check-private-alpha-tor-bootstrap-harness-manual-run-plan.sh` (doc-check only; no Tor launch, connect, control port, SOCKS probe, CEF launch, app open, network, signing, notarization, packaging, publishing, downloading, or release actions).
