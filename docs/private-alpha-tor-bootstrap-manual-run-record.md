# L.T.O.R Private-Alpha Tor Bootstrap Manual Run Record

L.T.O.R is an **experimental Tor-first privacy browser prototype** in **private alpha**. This document honestly records one human-attended private-alpha Tor **bootstrap** manual-run attempt path on branch `feature/private-alpha-tor-bootstrap-manual-run-record`. It is **docs/check-only**. It does **not** invent an unsafe command, run raw Tor, launch the CEF app, apply CEF proxy settings, unlock browsing, probe SOCKS, query the control port, or run network/leak tests.

**This is not a public release.** **Public release remains not ready.** The app remains **experimental**. **Manual validation required**. It does not guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

**Passing this document's check does not mean Tor bootstrap works, browsing works, or traffic is routed through Tor.**

## Status: Manual Run BLOCKED BY MISSING LIVE BOOTSTRAP RUN IMPLEMENTATION; Tor Bootstrap NOT CONFIRMED

| Aspect | Finding |
|--------|---------|
| Document type | Bootstrap manual run record — **not public release** |
| Recording date | 2026-07-14 |
| Branch | `feature/private-alpha-tor-bootstrap-manual-run-record` |
| Commit SHA (at recording) | `2082218` |
| Change type | **docs/check-only** — no Rust/runtime live bootstrap command added; no live bootstrap run performed |
| Outcome category | **`FAIL BLOCKED`** |
| Blocker | **BLOCKED BY MISSING LIVE BOOTSTRAP RUN IMPLEMENTATION** |
| Minimal `tor --version` spawn | remains **LIMITED CONFIRMED** (upstream; not re-run here) |
| Daemon lifecycle | remains **SCAFFOLDED / NOT LIVE CONFIRMED** |
| Output capture | remains **SCAFFOLDED / NOT LIVE ACTIVE** |
| Shutdown / cleanup | remains **SCAFFOLDED / NOT LIVE ACTIVE** |
| Bootstrap harness | remains **SCAFFOLDED** |
| Live-enable | remains **SCAFFOLDED / NOT EXECUTED** (evaluates readiness only) |
| Bootstrap harness manual run | was **PLANNED**; this branch **attempted operator preflight** and **did not perform** a live bootstrap daemon run |
| Tor bootstrap | **NOT CONFIRMED** |
| SOCKS readiness | **NOT CONFIRMED** / **NOT PROBED** |
| Control port | **NOT USED** |
| CEF app | **NOT LAUNCHED** |
| CEF proxy apply | **NOT PERFORMED** |
| External browsing | **GATED** / fail-closed |
| Network/leak/browser tests | **NOT RUN** |
| Raw Tor direct / ad-hoc daemon command | **NOT USED** (refused) |
| Public release | **BLOCKED** |

**At the time of this record, no repo-supported live bootstrap daemon run command existed. Raw Tor was not started. Tor bootstrap remains NOT CONFIRMED. Public release remains BLOCKED.**

## Operator Preflight (Performed)

Working tree was clean on branch from latest `main`. Env gates set as planned:

| Gate | Value used (paths sanitized) |
|------|-------------------------------|
| `LTOR_RUN_TOR_RUNTIME_TESTS` | `1` |
| `LTOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTE` | `1` |
| `LTOR_PRIVATE_ALPHA_MANUAL_VALIDATION_ACKNOWLEDGED` | `1` |
| `LTOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_ATTEMPT` | `1` |
| `LTOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_ENABLE` | `1` |
| `LTOR_TOR_BINARY` | developer path under `ltor-local-prereqs/tor/tor/tor` — **executable confirmed** |
| `LTOR_TOR_DATA_DIR` | approved temp basename `ltor-tor-runtime.24C1Tw` — **directory existed** |
| `LTOR_TOR_SOCKS_HOST` | `127.0.0.1` |
| `LTOR_TOR_SOCKS_PORT` | `9050` |
| `LTOR_TOR_CONTROL_PORT` | **unset** |
| `LTOR_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS` | **unset** |
| `CI` | **unset** |

Check-only scaffolding validation before any live consideration (all passed):

- `./scripts/check-private-alpha-tor-bootstrap-live-enable-scaffold.sh`
- `./scripts/check-private-alpha-tor-bootstrap-harness-manual-run-plan.sh`
- `./scripts/check-private-alpha-tor-bootstrap-attempt-harness-scaffold.sh`
- `./scripts/check-private-alpha-tor-daemon-shutdown-cleanup-scaffold.sh`
- `./scripts/check-private-alpha-tor-bootstrap-output-capture-scaffold.sh`
- `./scripts/check-private-alpha-tor-daemon-lifecycle-scaffold.sh`

## Command Inventory (Why Live Bootstrap Was Not Run)

Inspected available commands:

| Command surface | Finding |
|-----------------|---------|
| `./scripts/ltor-prototype.sh --help` | Bootstrap-related entries are **scaffold/check validators only**; no bootstrap live-run mode |
| `./scripts/run-local-tor-demo.sh --help` | Live modes: `--manual-live-spawn-plan` / `--manual-live-spawn` only |
| `cargo run -p ltor-native-bridge --bin ltor-tor-manual-live-spawn -- --help` | `--execute` is fixed **`tor --version`** with null stdio — **does not start the Tor daemon** |

Explicit help wording from `ltor-tor-manual-live-spawn`:

- `--execute` calls the existing gated spawn implementation (**fixed `tor --version`, null stdio**)

Explicit help wording from `run-local-tor-demo.sh`:

- “Tor is never spawned by this scaffold” for planning modes
- `--manual-live-spawn` is the gated short-lived version spawn path already recorded upstream as **LIMITED CONFIRMED** for `--version` only

Live-enable scaffold (`evaluate_private_alpha_tor_bootstrap_live_enable_plan` / diagnostics):

- evaluates gates and harness composition
- even when ready-for-manual-run would be reportable under synthetic evaluation, **`live_enable_executed` / `live_bootstrap_started` remain false**
- **never** calls `Command::spawn`

**Therefore:** there is **no** explicit repo-supported harness command/mode that starts Tor with the planned daemon shape (`--DataDirectory` + `--SocksPort 127.0.0.1:9050`), observes bootstrap output, and performs owned-child shutdown/cleanup.

Per branch discipline: **do not invent an unsafe command; do not run raw Tor directly.**

## Attempt Decision

| Decision | Result |
|----------|--------|
| Live bootstrap manual run attempted? | **No** |
| Outcome | **`FAIL BLOCKED`** |
| Exact reason | **BLOCKED BY MISSING LIVE BOOTSTRAP RUN IMPLEMENTATION** |
| Raw Tor / shell ad-hoc daemon | **avoided** |
| Re-use of `--manual-live-spawn` (`tor --version`) as bootstrap evidence? | **No** — that path is not a bootstrap daemon run |

## Evidence Fields (None From Live Bootstrap)

| Field | Result |
|-------|--------|
| Repo-supported bootstrap live command | **none available** |
| Plan result before live run | scaffold checks **passed**; live bootstrap run implementation **missing** |
| Whether live enablement existed as scaffold | **yes** (evaluate-only) |
| Whether daemon start was attempted | **no** |
| PID assigned | **n/a** |
| Sanitized bootstrap output | **n/a** |
| Bootstrap markers | **n/a** |
| Timeout | **n/a** |
| Shutdown result | **n/a** (no child started) |
| Cleanup result | approved temp `LTOR_TOR_DATA_DIR` (`ltor-tor-runtime.24C1Tw`) **removed** after preflight without starting Tor |
| Control port used | **false** / **NOT USED** |
| SOCKS probed | **false** / **NOT PROBED** |
| CEF app launched | **false** / **NOT LAUNCHED** |
| CEF proxy applied | **false** / **NOT PERFORMED** |
| External browsing unlocked | **false** / **GATED** |
| Browser/leak tests | **NOT RUN** |

## Post-Preflight Hygiene

- No bootstrap daemon start was attempted.
- Confirmed no developer-supplied Tor binary process under `ltor-local-prereqs/tor/tor/tor` remained running.
- Approved temp data directory containing `ltor-tor-runtime` was removed after preflight.
- No claim of Tor bootstrap, SOCKS readiness, browsing, leak safety, anonymity, production readiness, or public release readiness.

## What Remains Unconfirmed / Blocked

| Topic | Status |
|-------|--------|
| Live bootstrap daemon start via harness | **MISSING IMPLEMENTATION** |
| Tor bootstrap | **NOT CONFIRMED** |
| SOCKS readiness | **NOT CONFIRMED** |
| Control port | **NOT USED** |
| CEF app | **NOT LAUNCHED** |
| CEF proxy apply | **NOT PERFORMED** |
| External browsing | **GATED** |
| Public release | **BLOCKED** |

## Follow-Up Branch

Recommended next branch: `feature/private-alpha-tor-bootstrap-live-run-command-scaffold`

**Downstream:** The live-run command scaffold is in [private-alpha-tor-bootstrap-live-run-command-scaffold.md](private-alpha-tor-bootstrap-live-run-command-scaffold.md). The gated live-run execution scaffold is in [private-alpha-tor-bootstrap-live-run-execution-scaffold.md](private-alpha-tor-bootstrap-live-run-execution-scaffold.md). Human-attended execute record 2 is in [private-alpha-tor-bootstrap-manual-run-record-2.md](private-alpha-tor-bootstrap-manual-run-record-2.md) (**inconclusive**; Tor bootstrap NOT CONFIRMED).

Next recommended after execution scaffold / record 2: `feature/private-alpha-tor-bootstrap-observe-failure-record`

Do **not** jump from this blocked record to browsing, proxy apply, SOCKS probe, or leak validation.

## Public Release Remains Blocked

Public release remains **BLOCKED** / **NOT READY FOR PUBLIC RELEASE**. This document does **not** change the public release decision.

Upstream/downstream: [private-alpha-tor-bootstrap-live-enable-scaffold.md](private-alpha-tor-bootstrap-live-enable-scaffold.md), [private-alpha-tor-bootstrap-harness-manual-run-plan.md](private-alpha-tor-bootstrap-harness-manual-run-plan.md), [private-alpha-tor-bootstrap-attempt-harness-scaffold.md](private-alpha-tor-bootstrap-attempt-harness-scaffold.md), [private-alpha-tor-launch-minimal-success-record.md](private-alpha-tor-launch-minimal-success-record.md), [private-alpha-tor-bootstrap-live-run-command-scaffold.md](private-alpha-tor-bootstrap-live-run-command-scaffold.md), [private-alpha-tor-bootstrap-live-run-execution-scaffold.md](private-alpha-tor-bootstrap-live-run-execution-scaffold.md), and [tor-runtime.md](tor-runtime.md).

## CI-Safe Doc Check

```sh
./scripts/ltor-prototype.sh private-alpha-tor-bootstrap-manual-run-record-check
```

Validated by `./scripts/check-private-alpha-tor-bootstrap-manual-run-record.sh` (doc/check only; no Tor launch, connect, control port, SOCKS probe, CEF launch, app open, network, signing, notarization, packaging, publishing, downloading, or release actions).
