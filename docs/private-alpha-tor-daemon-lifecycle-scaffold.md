# L.T.O.R Private-Alpha Tor Daemon Lifecycle Scaffold

L.T.O.R is an **experimental Tor-first privacy browser prototype** in **private alpha**. This document describes the **Tor daemon lifecycle scaffold** — planning-only labels and a fixed future daemon command shape needed before any bootstrap manual attempt. It is **diagnostics/scaffold only**. It does **not** launch Tor, start a Tor network daemon, capture live output, shut down a live process, clean up a live data directory, query the control port, probe SOCKS, apply CEF proxy settings, launch the CEF app, or unlock browsing.

**This is not a public release.** **Public release remains not ready.** The app remains **experimental**. **Manual validation required**. It does not guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

**Passing this document's check does not mean Tor daemon lifecycle works, Tor bootstrap works, or browsing works.**

## Status: Daemon Lifecycle SCAFFOLDED / NOT LIVE CONFIRMED

| Aspect | Finding |
|--------|---------|
| Document type | Daemon lifecycle scaffold — **not public release** |
| Recording date | 2026-07-14 |
| Change type | **Rust/runtime scaffold + docs/check** — planning only; no live daemon |
| Minimal `tor --version` spawn | remains **LIMITED CONFIRMED** (upstream) |
| Daemon lifecycle | **SCAFFOLDED / NOT LIVE CONFIRMED** |
| Tor bootstrap | **NOT CONFIRMED** |
| SOCKS readiness | **NOT CONFIRMED** |
| Control port | **NOT USED** |
| CEF app | **NOT LAUNCHED** |
| CEF proxy apply | **NOT PERFORMED** |
| External browsing | **GATED** / fail-closed |
| Public release | **BLOCKED** |

**Daemon start remains blocked by default and in CI. Public release remains BLOCKED.**

## Why This Scaffold Exists

[private-alpha-tor-bootstrap-readiness-plan.md](private-alpha-tor-bootstrap-readiness-plan.md) concluded that the current gated live path only proves minimal `tor --version` spawn. Bootstrap observation requires a daemon lifecycle harness: planned command shape, handle/output/shutdown/cleanup stages, and explicit no-CI behavior — before any human-attended bootstrap attempt.

This branch adds that planning scaffold. It does **not** perform a live daemon bootstrap attempt.

## Lifecycle Stages

| Stage | Meaning on this branch |
|-------|-------------------------|
| `not_configured` | Required binary/data-dir/SOCKS inputs missing |
| `gated_blocked` | Explicit opt-in / bootstrap / manual / control-port / CEF-proxy gates fail |
| `command_planned` | Fixed daemon argv shape available; live start still blocked |
| `daemon_start_not_attempted` | Default planner stage; no daemon started |
| `output_capture_not_active` | Live output capture not active |
| `shutdown_not_requested` | No shutdown requested |
| `cleanup_not_attempted` | No cleanup attempted |

## Future Daemon Command Shape (Planned; Never Executed Here)

Non-shell, fixed arg shape only:

- `--DataDirectory <approved_temp_dir_containing_ltor-tor-runtime>`
- `--SocksPort 127.0.0.1:9050`
- **no** control-port arg by default
- **no** shell invocation
- **no** CEF / browser involvement

Rust helper: `planned_private_alpha_tor_daemon_command_shape()` / `evaluate_private_alpha_tor_daemon_lifecycle_plan(...)`.

Even when all planning gates pass, the scaffold returns `command_planned_daemon_start_blocked` and sets `daemon_start_attempted: false`.

## Env Gates Considered

| Gate | Role |
|------|------|
| `LTOR_RUN_TOR_RUNTIME_TESTS=1` | Primary explicit opt-in |
| `LTOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_ATTEMPT=1` | Dedicated bootstrap/daemon planning gate (constant documented) |
| `LTOR_PRIVATE_ALPHA_MANUAL_VALIDATION_ACKNOWLEDGED=1` | Human-attended acknowledgement (plan request field) |
| `LTOR_TOR_BINARY` | Developer-supplied binary required for planning |
| `LTOR_TOR_DATA_DIR` | Approved temp path containing `ltor-tor-runtime` |
| `LTOR_TOR_SOCKS_HOST=127.0.0.1` | Loopback SOCKS host |
| `LTOR_TOR_SOCKS_PORT=9050` | SOCKS port |
| `LTOR_TOR_CONTROL_PORT` | Must remain **unset** |
| `LTOR_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS` | Must remain **unset** |

Default and CI remain no-spawn. The scaffold never calls `Command::spawn`.

## Rust Surface

- Module: `crates/ltor-tor/src/private_alpha_tor_daemon_lifecycle_scaffold.rs`
- Plan: `plan_tor_runtime_private_alpha_tor_daemon_lifecycle_scaffold()`
- Evaluate: `evaluate_private_alpha_tor_daemon_lifecycle_plan(...)`
- Session: `BrowserSession::tor_runtime_private_alpha_tor_daemon_lifecycle_scaffold_diagnostics()`
- Tests use `ClearedTorRuntimeTestEnv` and never spawn Tor

## What Remains Blocked / Not Confirmed

| Topic | Status |
|-------|--------|
| Live Tor daemon start | **NOT LIVE CONFIRMED** / blocked |
| Tor bootstrap | **NOT CONFIRMED** |
| SOCKS readiness | **NOT CONFIRMED** |
| Control port use | **NOT USED** |
| CEF app | **NOT LAUNCHED** |
| CEF proxy apply | **NOT PERFORMED** |
| External browsing | **GATED** |
| Public release | **BLOCKED** |

## Follow-Up Branch

Recommended next branch: `feature/private-alpha-tor-bootstrap-manual-attempt-plan`

**Downstream:** The bootstrap manual attempt plan was added (docs/check-only) in [private-alpha-tor-bootstrap-manual-attempt-plan.md](private-alpha-tor-bootstrap-manual-attempt-plan.md). Attempt remains PLANNED / NOT PERFORMED; Tor bootstrap remains NOT CONFIRMED. Next recommended: `feature/private-alpha-tor-bootstrap-output-capture-scaffold`.

**Further downstream:** The output-capture scaffold is documented in [private-alpha-tor-bootstrap-output-capture-scaffold.md](private-alpha-tor-bootstrap-output-capture-scaffold.md) (SCAFFOLDED / NOT LIVE ACTIVE). The shutdown/cleanup scaffold is in [private-alpha-tor-daemon-shutdown-cleanup-scaffold.md](private-alpha-tor-daemon-shutdown-cleanup-scaffold.md) (SCAFFOLDED / NOT LIVE ACTIVE). The bootstrap attempt harness scaffold is in [private-alpha-tor-bootstrap-attempt-harness-scaffold.md](private-alpha-tor-bootstrap-attempt-harness-scaffold.md) (SCAFFOLDED / LIVE BLOCKED). The harness manual run plan is in [private-alpha-tor-bootstrap-harness-manual-run-plan.md](private-alpha-tor-bootstrap-harness-manual-run-plan.md) (PLANNED / NOT PERFORMED). The live-enable scaffold is in [private-alpha-tor-bootstrap-live-enable-scaffold.md](private-alpha-tor-bootstrap-live-enable-scaffold.md) (SCAFFOLDED / NOT EXECUTED). Next: `feature/private-alpha-tor-bootstrap-manual-run-record`.

Optional if needed first:
- `feature/private-alpha-tor-bootstrap-output-sanitizer-hardening`
- `feature/private-alpha-tor-daemon-shutdown-policy-hardening`

## Public Release Remains Blocked

Public release remains **BLOCKED** / **NOT READY FOR PUBLIC RELEASE**. This document does **not** change the public release decision.

Upstream: [private-alpha-tor-bootstrap-readiness-plan.md](private-alpha-tor-bootstrap-readiness-plan.md), [private-alpha-tor-launch-minimal-success-record.md](private-alpha-tor-launch-minimal-success-record.md), [private-alpha-tor-launch-live-attempt-record.md](private-alpha-tor-launch-live-attempt-record.md), [tor-runtime.md](tor-runtime.md).

## CI-Safe Check

```sh
./scripts/ltor-prototype.sh private-alpha-tor-daemon-lifecycle-scaffold-check
```

Validated by `./scripts/check-private-alpha-tor-daemon-lifecycle-scaffold.sh` (scaffold/doc check only; no Tor/CEF launch, connect, control port, SOCKS probe, network, signing, or release).
