# L.T.O.R Private-Alpha Tor Bootstrap Live-Run Command Scaffold

L.T.O.R is an **experimental Tor-first privacy browser prototype** in **private alpha**. This document describes the **repo-supported bootstrap live-run command scaffold** for a future human-attended Tor **network daemon** bootstrap run. It does **not** launch Tor, start a daemon, capture live output, shut down a live process, delete directories, query the control port, probe SOCKS, apply CEF proxy settings, launch the CEF app, or unlock browsing.

**This is not a public release.** **Public release remains not ready.** The app remains **experimental**. **Manual validation required**. It does not guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

**Passing this document's check does not mean Tor bootstrap works, a live run was performed, browsing works, or traffic is routed through Tor.**

## Status: Live-Run Command SCAFFOLDED / EXECUTION BLOCKED

| Aspect | Finding |
|--------|---------|
| Document type | Bootstrap live-run command scaffold — **not public release** |
| Recording date | 2026-07-14 |
| Change type | **Rust/runtime scaffold + docs/check** — command planning only; no live daemon start |
| Upstream manual run record | **FAIL BLOCKED** — missing live bootstrap run implementation ([private-alpha-tor-bootstrap-manual-run-record.md](private-alpha-tor-bootstrap-manual-run-record.md)) |
| Repo-supported command added | **yes** (this branch) |
| Live daemon execution | **BLOCKED** — `blocked_by_live_daemon_execution_not_implemented` |
| Minimal `tor --version` spawn | remains **LIMITED CONFIRMED** (upstream; separate path) |
| Daemon lifecycle | remains **SCAFFOLDED / NOT LIVE CONFIRMED** |
| Output capture | remains **SCAFFOLDED / NOT LIVE ACTIVE** |
| Shutdown / cleanup | remains **SCAFFOLDED / NOT LIVE ACTIVE** |
| Bootstrap harness | remains **SCAFFOLDED** |
| Live-enable | remains **SCAFFOLDED / NOT EXECUTED** (evaluate-only) |
| Tor bootstrap | **NOT CONFIRMED** |
| SOCKS readiness | **NOT CONFIRMED** |
| Control port | **NOT USED** |
| CEF app | **NOT LAUNCHED** |
| CEF proxy apply | **NOT PERFORMED** |
| External browsing | **GATED** / fail-closed |
| Public release | **BLOCKED** |

**This branch adds a repo-supported command scaffold. Live daemon execution remains intentionally blocked. Tor bootstrap remains NOT CONFIRMED. Public release remains BLOCKED.**

## Why This Scaffold Exists

The manual run record ([private-alpha-tor-bootstrap-manual-run-record.md](private-alpha-tor-bootstrap-manual-run-record.md)) was **FAIL BLOCKED** because only the minimal `tor --version` live spawn path existed. That path is **not** a bootstrap daemon run command.

This branch adds an explicit repo-supported command/mode that:

1. composes the live-enable scaffold (which composes the harness scaffold),
2. plans the fixed daemon argv shape,
3. exposes safe `--plan` dry-run and gated `--execute` modes,
4. keeps actual daemon execution blocked until a later reviewed branch.

## Repo-Supported Commands

| Surface | Mode | Behavior |
|---------|------|----------|
| `cargo run -p ltor-native-bridge --bin ltor-tor-bootstrap-manual-run -- --plan` | plan | CI-safe gate + command evaluation; **no Tor start** |
| `cargo run -p ltor-native-bridge --bin ltor-tor-bootstrap-manual-run -- --execute` | execute | Refuses CI / missing gates; when all gates pass returns `blocked_by_live_daemon_execution_not_implemented` |
| `./scripts/run-local-tor-demo.sh --manual-bootstrap-plan` | plan wrapper | Delegates to `--plan` (CI-safe) |
| `./scripts/run-local-tor-demo.sh --manual-bootstrap-run` | execute wrapper | Local-only; delegates to `--execute` (still blocked) |

**Not a bootstrap command (unchanged):**

- `./scripts/run-local-tor-demo.sh --manual-live-spawn` → fixed `tor --version` only
- `ltor-tor-manual-live-spawn --execute` → fixed `tor --version` only

## Plan / Dry-Run Behavior

`--plan` (and `--manual-bootstrap-plan`):

- prints explicit gate preflight (paths redacted to basename),
- calls `evaluate_private_alpha_tor_bootstrap_live_run_command_plan(...)`,
- reports `live_run_command_planned` when all gates + live-enable composition pass,
- **never** calls `Command::spawn`, **never** starts a daemon,
- safe for CI validation of scaffold structure (the binary itself is not invoked by CI checks).

## Execute Behavior

`--execute` (and `--manual-bootstrap-run`):

- refuses when `CI` is set,
- refuses when any required gate is missing,
- when all gates pass, calls `attempt_private_alpha_tor_bootstrap_live_run_command_execute(...)`,
- returns **`blocked_by_live_daemon_execution_not_implemented`** on this branch,
- **does not** start Tor, **does not** probe SOCKS, **does not** use control port.

## Fixed Daemon Command Shape (Planned Only)

```sh
$LTOR_TOR_BINARY --DataDirectory "$LTOR_TOR_DATA_DIR" --SocksPort "127.0.0.1:9050"
```

Must remain excluded:

- control-port argument
- shell execution
- arbitrary extra args
- CEF / browser invocation
- CEF proxy application
- browsing unlock
- SOCKS probe
- leak / DNS / IP / WebRTC tests

## Required Gates (Future Execute)

| Gate | Required state |
|------|----------------|
| `LTOR_RUN_TOR_RUNTIME_TESTS` | `1` |
| `LTOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTE` | `1` |
| `LTOR_PRIVATE_ALPHA_MANUAL_VALIDATION_ACKNOWLEDGED` | `1` |
| `LTOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_ATTEMPT` | `1` |
| `LTOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_ENABLE` | `1` |
| `LTOR_TOR_BINARY` | developer path; executable; non-bundled |
| `LTOR_TOR_DATA_DIR` | approved temp containing `ltor-tor-runtime` |
| `LTOR_TOR_SOCKS_HOST` | `127.0.0.1` |
| `LTOR_TOR_SOCKS_PORT` | `9050` |
| `LTOR_TOR_CONTROL_PORT` | **unset** |
| `LTOR_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS` | **unset** |
| `CI` | **unset** |
| CEF app | **not launched** |
| External browsing | **locked / fail-closed** |

## Command States / Types

| State | Meaning on this branch |
|-------|-------------------------|
| `live_run_command_not_configured` | Live-enable / harness composition incomplete |
| `live_run_command_gated_blocked` | Opt-in / spawn / bootstrap / manual / live-enable / control / CEF-proxy gates fail |
| `live_run_command_ci_blocked` | `CI` environment is set |
| `live_run_command_planned` | All gates pass; fixed daemon argv planned |
| `live_run_execute_blocked_not_implemented` | Execute reached; daemon execution intentionally deferred |
| `live_bootstrap_not_started` | Default diagnostics stage |

## Composed Scaffolds

Live-run command evaluation composes:

1. [private-alpha-tor-bootstrap-live-enable-scaffold.md](private-alpha-tor-bootstrap-live-enable-scaffold.md) (which composes harness + lifecycle/output/shutdown plans)
2. [private-alpha-tor-daemon-lifecycle-scaffold.md](private-alpha-tor-daemon-lifecycle-scaffold.md) (fixed daemon argv)
3. Upstream harness/output/shutdown scaffolds via live-enable composition

## Rust Surface

- Module: `crates/ltor-tor/src/private_alpha_tor_bootstrap_live_run_command_scaffold.rs`
- Plan: `evaluate_private_alpha_tor_bootstrap_live_run_command_plan(...)`
- Execute (blocked): `attempt_private_alpha_tor_bootstrap_live_run_command_execute(...)`
- Diagnostics: `plan_tor_runtime_private_alpha_tor_bootstrap_live_run_command_scaffold()`
- Binary: `crates/ltor-native-bridge/src/bin/tor_bootstrap_manual_run.rs`
- Session: `BrowserSession::tor_runtime_private_alpha_tor_bootstrap_live_run_command_scaffold_diagnostics()`
- Tests use `ClearedTorRuntimeTestEnv` and synthetic requests only — they do **not** spawn Tor

## What Remains Blocked / Not Confirmed

| Topic | Status |
|-------|--------|
| Live daemon bootstrap execution | **BLOCKED** — `blocked_by_live_daemon_execution_not_implemented` |
| Tor bootstrap | **NOT CONFIRMED** |
| SOCKS readiness | **NOT CONFIRMED** |
| Control port use | **NOT USED** |
| CEF app | **NOT LAUNCHED** |
| CEF proxy apply | **NOT PERFORMED** |
| External browsing | **GATED** |
| Public release | **BLOCKED** |

## Follow-Up Branch

Recommended next branch: `feature/private-alpha-tor-bootstrap-live-run-execution-scaffold`

That branch should wire bounded daemon start, output capture, shutdown, and cleanup behind the same gates — without browsing, proxy, SOCKS probe, or control port.

Alternatives:

- `feature/private-alpha-tor-bootstrap-live-run-command-hardening` if more command hardening is needed first
- `feature/private-alpha-tor-bootstrap-manual-run-record-2` after execution exists

Do **not** jump from this scaffold to browsing, proxy apply, SOCKS probe, or leak validation.

## Public Release Remains Blocked

Public release remains **BLOCKED** / **NOT READY FOR PUBLIC RELEASE**. This document does **not** change the public release decision.

Upstream: [private-alpha-tor-bootstrap-manual-run-record.md](private-alpha-tor-bootstrap-manual-run-record.md), [private-alpha-tor-bootstrap-live-enable-scaffold.md](private-alpha-tor-bootstrap-live-enable-scaffold.md), [private-alpha-tor-bootstrap-harness-manual-run-plan.md](private-alpha-tor-bootstrap-harness-manual-run-plan.md), [private-alpha-tor-bootstrap-attempt-harness-scaffold.md](private-alpha-tor-bootstrap-attempt-harness-scaffold.md), and [tor-runtime.md](tor-runtime.md).

## CI-Safe Doc Check

```sh
./scripts/ltor-prototype.sh private-alpha-tor-bootstrap-live-run-command-scaffold-check
```

Validated by `./scripts/check-private-alpha-tor-bootstrap-live-run-command-scaffold.sh` (scaffold + doc check; no Tor launch, connect, control port, SOCKS probe, CEF launch, app open, network, signing, notarization, packaging, publishing, downloading, or release actions).
