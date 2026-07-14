# L.T.O.R Private-Alpha Tor Bootstrap Live-Enable Scaffold

L.T.O.R is an **experimental Tor-first privacy browser prototype** in **private alpha**. This document describes the **Tor bootstrap live-enable scaffold** — a conservative gate evaluation for whether a future human-attended bootstrap harness run may be considered *ready for manual run*. It does **not** launch Tor, start a Tor network daemon, capture live output, shut down a live process, delete directories, query the control port, probe SOCKS, apply CEF proxy settings, launch the CEF app, or unlock browsing.

**This is not a public release.** **Public release remains not ready.** The app remains **experimental**. **Manual validation required**. It does not guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

**Passing this document's check does not mean Tor bootstrap works, a live run was performed, browsing works, or traffic is routed through Tor.**

## Status: Live-Enable SCAFFOLDED / NOT EXECUTED

| Aspect | Finding |
|--------|---------|
| Document type | Bootstrap live-enable scaffold — **not public release** |
| Recording date | 2026-07-14 |
| Change type | **Rust/runtime scaffold + docs/check** — gate evaluation only; no live Tor |
| Minimal `tor --version` spawn | remains **LIMITED CONFIRMED** (upstream) |
| Daemon lifecycle | remains **SCAFFOLDED / NOT LIVE CONFIRMED** |
| Output capture | remains **SCAFFOLDED / NOT LIVE ACTIVE** |
| Shutdown / cleanup | remains **SCAFFOLDED / NOT LIVE ACTIVE** |
| Bootstrap harness | remains **SCAFFOLDED** |
| Live-enable | **SCAFFOLDED / NOT EXECUTED** |
| Bootstrap harness manual run | remains **PLANNED / NOT PERFORMED** |
| Tor bootstrap | **NOT CONFIRMED** |
| SOCKS readiness | **NOT CONFIRMED** |
| Control port | **NOT USED** |
| CEF app | **NOT LAUNCHED** |
| CEF proxy apply | **NOT PERFORMED** |
| External browsing | **GATED** / fail-closed |
| Public release | **BLOCKED** |

**Even when all live-enable gates pass, this scaffold does not start Tor or run bootstrap. Tor bootstrap remains NOT CONFIRMED. Public release remains BLOCKED.**

## Why This Scaffold Exists

Upstream pieces exist:

1. [private-alpha-tor-bootstrap-attempt-harness-scaffold.md](private-alpha-tor-bootstrap-attempt-harness-scaffold.md) — composed lifecycle / output-capture / shutdown plans
2. [private-alpha-tor-bootstrap-harness-manual-run-plan.md](private-alpha-tor-bootstrap-harness-manual-run-plan.md) — human-attended run plan (PLANNED / NOT PERFORMED)

A future human-attended run still needs an explicit live-enable gate evaluation that stays separate from actual bootstrap execution. This branch adds that inert evaluation.

## Live-Enable States / Types

| State | Meaning on this branch |
|-------|-------------------------|
| `live_enable_not_configured` | Harness composition incomplete |
| `live_enable_gated_blocked` | Opt-in / spawn / bootstrap / manual / live-enable / control / CEF-proxy gates fail |
| `live_enable_planned` | Named planning progression state (stable label) |
| `live_enable_ready_for_manual_run` | All gates + harness composition pass; run still not executed |
| `live_enable_ci_blocked` | `CI` environment is set |
| `live_bootstrap_not_started` | Default diagnostics stage; bootstrap not started |

Even when evaluation returns `live_enable_ready_for_manual_run`, `live_enable_executed` and `live_bootstrap_started` remain **false**. Live-enable stays separate from run execution.

## Composed With Harness Scaffold

Live-enable evaluation calls `evaluate_private_alpha_tor_bootstrap_attempt_harness_plan(...)` and requires a successful composed harness plan (`harness_planned`) before reporting ready-for-manual-run.

The live-enable scaffold never calls `Command::spawn`, never attaches to live output, never kills processes, and never deletes files.

## Env Gates (Live-Enable Evaluation)

| Gate | Role |
|------|------|
| `LTOR_RUN_TOR_RUNTIME_TESTS=1` | Primary explicit opt-in |
| `LTOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTE=1` | Live execute gate |
| `LTOR_PRIVATE_ALPHA_MANUAL_VALIDATION_ACKNOWLEDGED=1` | Human-attended acknowledgement |
| `LTOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_ATTEMPT=1` | Dedicated bootstrap attempt gate |
| `LTOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_ENABLE=1` | **New** dedicated live-enable gate |
| `LTOR_TOR_BINARY` / developer binary configured | Required for harness/lifecycle composition |
| `LTOR_TOR_DATA_DIR` approved temp with `ltor-tor-runtime` | Required for harness/lifecycle/cleanup composition |
| `LTOR_TOR_SOCKS_HOST=127.0.0.1` / `LTOR_TOR_SOCKS_PORT=9050` | Required for harness/lifecycle composition |
| `LTOR_TOR_CONTROL_PORT` | Must remain **unset** |
| `LTOR_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS` | Must remain **unset** |
| `CI` | Must remain **unset** (CI blocks live-enable) |
| CEF app | **not launched** |
| External browsing | **locked / fail-closed** |

Default and CI remain no-spawn / no-live-capture / no-live-cleanup / no auto-run.

## Exact Future Command Shape (Still Not Executed Here)

```sh
"$LTOR_TOR_BINARY" --DataDirectory "$LTOR_TOR_DATA_DIR" --SocksPort "127.0.0.1:9050"
```

Must remain excluded: control-port arg, shell execution, CEF/browser invocation, CEF proxy application, browsing unlock, SOCKS probe, leak tests.

## Rust Surface

- Module: `crates/ltor-tor/src/private_alpha_tor_bootstrap_live_enable_scaffold.rs`
- Plan: `plan_tor_runtime_private_alpha_tor_bootstrap_live_enable_scaffold()`
- Evaluate: `evaluate_private_alpha_tor_bootstrap_live_enable_plan(...)`
- Session: `BrowserSession::tor_runtime_private_alpha_tor_bootstrap_live_enable_scaffold_diagnostics()`
- Tests use `ClearedTorRuntimeTestEnv` and synthetic requests only — they do **not** spawn Tor or touch real processes/files/network

## What Remains Blocked / Not Confirmed

| Topic | Status |
|-------|--------|
| Live-enable execution | **NOT EXECUTED** |
| Live bootstrap run | **NOT STARTED** / **NOT PERFORMED** |
| Live Tor daemon start | **SCAFFOLDED / NOT LIVE CONFIRMED** |
| Output capture | **SCAFFOLDED / NOT LIVE ACTIVE** |
| Shutdown / cleanup | **SCAFFOLDED / NOT LIVE ACTIVE** |
| Tor bootstrap | **NOT CONFIRMED** |
| SOCKS readiness | **NOT CONFIRMED** |
| Control port use | **NOT USED** |
| CEF app | **NOT LAUNCHED** |
| CEF proxy apply | **NOT PERFORMED** |
| External browsing | **GATED** |
| Public release | **BLOCKED** |

## Follow-Up Branch

Recommended next branch: `feature/private-alpha-tor-bootstrap-manual-run-record`

**Downstream:** The manual run record is in [private-alpha-tor-bootstrap-manual-run-record.md](private-alpha-tor-bootstrap-manual-run-record.md) (**FAIL BLOCKED** historically — missing live bootstrap run command; Tor bootstrap NOT CONFIRMED). The live-run command scaffold is in [private-alpha-tor-bootstrap-live-run-command-scaffold.md](private-alpha-tor-bootstrap-live-run-command-scaffold.md). The gated execution scaffold is in [private-alpha-tor-bootstrap-live-run-execution-scaffold.md](private-alpha-tor-bootstrap-live-run-execution-scaffold.md). Next recommended: `feature/private-alpha-tor-bootstrap-manual-run-record-2`.

Alternatives:

- `feature/private-alpha-tor-bootstrap-live-enable-hardening` if more hardening is needed first
- `feature/private-alpha-tor-bootstrap-runbook-record-template` if the next step should remain docs-only

Do **not** jump from this scaffold to browsing, proxy apply, SOCKS probe, or leak validation.

## Public Release Remains Blocked

Public release remains **BLOCKED** / **NOT READY FOR PUBLIC RELEASE**. This document does **not** change the public release decision.

Upstream: [private-alpha-tor-bootstrap-harness-manual-run-plan.md](private-alpha-tor-bootstrap-harness-manual-run-plan.md), [private-alpha-tor-bootstrap-attempt-harness-scaffold.md](private-alpha-tor-bootstrap-attempt-harness-scaffold.md), [private-alpha-tor-daemon-shutdown-cleanup-scaffold.md](private-alpha-tor-daemon-shutdown-cleanup-scaffold.md), [private-alpha-tor-bootstrap-output-capture-scaffold.md](private-alpha-tor-bootstrap-output-capture-scaffold.md), [private-alpha-tor-daemon-lifecycle-scaffold.md](private-alpha-tor-daemon-lifecycle-scaffold.md), [private-alpha-tor-bootstrap-manual-attempt-plan.md](private-alpha-tor-bootstrap-manual-attempt-plan.md), and [tor-runtime.md](tor-runtime.md).

## CI-Safe Doc Check

```sh
./scripts/ltor-prototype.sh private-alpha-tor-bootstrap-live-enable-scaffold-check
```

Validated by `./scripts/check-private-alpha-tor-bootstrap-live-enable-scaffold.sh` (scaffold + doc check; no Tor launch, connect, control port, SOCKS probe, CEF launch, app open, network, signing, notarization, packaging, publishing, downloading, or release actions).
