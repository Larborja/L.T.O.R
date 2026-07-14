# L.T.O.R Private-Alpha Tor Bootstrap Attempt Harness Scaffold

L.T.O.R is an **experimental Tor-first privacy browser prototype** in **private alpha**. This document describes the **Tor bootstrap attempt harness scaffold** — an inert composition of the daemon lifecycle, output-capture, and shutdown/cleanup planning scaffolds into one future bootstrap-attempt plan/evaluation. It does **not** launch Tor, start a Tor network daemon, capture live output, shut down a live process, delete directories, query the control port, probe SOCKS, apply CEF proxy settings, launch the CEF app, or unlock browsing.

**This is not a public release.** **Public release remains not ready.** The app remains **experimental**. **Manual validation required**. It does not guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

**Passing this document's check does not mean Tor bootstrap works, the harness can run live, browsing works, or traffic is routed through Tor.**

## Status: Bootstrap Harness SCAFFOLDED / LIVE BLOCKED

| Aspect | Finding |
|--------|---------|
| Document type | Bootstrap attempt harness scaffold — **not public release** |
| Recording date | 2026-07-14 |
| Change type | **Rust/runtime scaffold + docs/check** — planning composition only |
| Minimal `tor --version` spawn | remains **LIMITED CONFIRMED** (upstream) |
| Daemon lifecycle | remains **SCAFFOLDED / NOT LIVE CONFIRMED** |
| Output capture | remains **SCAFFOLDED / NOT LIVE ACTIVE** |
| Shutdown / cleanup | remains **SCAFFOLDED / NOT LIVE ACTIVE** |
| Bootstrap harness | **SCAFFOLDED / LIVE BLOCKED** |
| Bootstrap manual attempt | remains **PLANNED / NOT PERFORMED** |
| Tor bootstrap | **NOT CONFIRMED** |
| SOCKS readiness | **NOT CONFIRMED** |
| Control port | **NOT USED** |
| CEF app | **NOT LAUNCHED** |
| CEF proxy apply | **NOT PERFORMED** |
| External browsing | **GATED** / fail-closed |
| Public release | **BLOCKED** |

**Even with all planning gates satisfied, live bootstrap remains blocked on this branch. Tor bootstrap remains NOT CONFIRMED. Public release remains BLOCKED.**

## Why This Scaffold Exists

Upstream planning pieces exist separately:

1. [private-alpha-tor-daemon-lifecycle-scaffold.md](private-alpha-tor-daemon-lifecycle-scaffold.md)
2. [private-alpha-tor-bootstrap-output-capture-scaffold.md](private-alpha-tor-bootstrap-output-capture-scaffold.md)
3. [private-alpha-tor-daemon-shutdown-cleanup-scaffold.md](private-alpha-tor-daemon-shutdown-cleanup-scaffold.md)

A future human-attended bootstrap attempt needs one harness that composes those plans without authorizing live execution. This branch adds that inert composition.

## Harness States / Types

| State | Meaning on this branch |
|-------|-------------------------|
| `bootstrap_harness_not_configured` | Component plans incomplete |
| `bootstrap_harness_gated_blocked` | Explicit opt-in / bootstrap / manual / live-execute / control / CEF-proxy gates fail |
| `bootstrap_harness_planned` | All three component plans compose; live attempt still blocked |
| `daemon_lifecycle_composed` | Lifecycle plan is included in a successful harness plan |
| `output_capture_composed` | Output-capture plan is included in a successful harness plan |
| `shutdown_cleanup_composed` | Shutdown/cleanup plan is included in a successful harness plan |
| `live_bootstrap_attempt_not_started` | Default diagnostics stage |
| `live_bootstrap_attempt_blocked` | Live attempt remains unreachable |
| `bootstrap_not_confirmed` | Tor bootstrap remains unconfirmed |

Even when all planning gates pass, the harness returns `bootstrap_harness_planned_live_blocked` and sets `live_bootstrap_attempted: false`.

## Composed Scaffolds

| Scaffold | Role in harness |
|----------|-----------------|
| Daemon lifecycle | Plans fixed daemon argv (`--DataDirectory`, `--SocksPort 127.0.0.1:9050`); start remains blocked |
| Output capture | Plans bounded sanitized observation; live capture remains inactive |
| Shutdown / cleanup | Plans owned-child shutdown + approved-temp cleanup; live actions remain inactive |

The harness never calls `Command::spawn`, never attaches to live output, never kills processes, and never deletes files.

## Env Gates Considered (Future Live Use)

| Gate | Role |
|------|------|
| `LTOR_RUN_TOR_RUNTIME_TESTS=1` | Primary explicit opt-in |
| `LTOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTE=1` | Live execute gate |
| `LTOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_ATTEMPT=1` | Dedicated bootstrap attempt gate |
| `LTOR_PRIVATE_ALPHA_MANUAL_VALIDATION_ACKNOWLEDGED=1` | Human-attended acknowledgement |
| `LTOR_TOR_BINARY` / developer binary configured | Required for lifecycle composition |
| `LTOR_TOR_DATA_DIR` approved temp with `ltor-tor-runtime` | Required for lifecycle/cleanup composition |
| `LTOR_TOR_SOCKS_HOST=127.0.0.1` / `LTOR_TOR_SOCKS_PORT=9050` | Required for lifecycle composition |
| `LTOR_TOR_CONTROL_PORT` | Must remain **unset** |
| `LTOR_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS` | Must remain **unset** |
| `CI` | Must remain **unset** for any future live path |

Default and CI remain no-spawn / no-live-capture / no-live-cleanup.

## Rust Surface

- Module: `crates/ltor-tor/src/private_alpha_tor_bootstrap_attempt_harness_scaffold.rs`
- Plan: `plan_tor_runtime_private_alpha_tor_bootstrap_attempt_harness_scaffold()`
- Evaluate: `evaluate_private_alpha_tor_bootstrap_attempt_harness_plan(...)`
- Session: `BrowserSession::tor_runtime_private_alpha_tor_bootstrap_attempt_harness_scaffold_diagnostics()`
- Tests use `ClearedTorRuntimeTestEnv` and synthetic requests only — they do **not** spawn Tor or touch real processes/files/network

## What Remains Blocked / Not Confirmed

| Topic | Status |
|-------|--------|
| Live bootstrap attempt | **LIVE BLOCKED** |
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

Recommended next branch: `feature/private-alpha-tor-bootstrap-harness-manual-run-plan`

**Downstream:** The harness manual run plan was added (docs/check-only) in [private-alpha-tor-bootstrap-harness-manual-run-plan.md](private-alpha-tor-bootstrap-harness-manual-run-plan.md). Run remains PLANNED / NOT PERFORMED by default; Tor bootstrap remains NOT CONFIRMED. The live-enable scaffold is in [private-alpha-tor-bootstrap-live-enable-scaffold.md](private-alpha-tor-bootstrap-live-enable-scaffold.md) (SCAFFOLDED / NOT EXECUTED by default). The manual run record is in [private-alpha-tor-bootstrap-manual-run-record.md](private-alpha-tor-bootstrap-manual-run-record.md) (**FAIL BLOCKED** historically — missing live bootstrap run command). The live-run command scaffold is in [private-alpha-tor-bootstrap-live-run-command-scaffold.md](private-alpha-tor-bootstrap-live-run-command-scaffold.md). The gated execution scaffold is in [private-alpha-tor-bootstrap-live-run-execution-scaffold.md](private-alpha-tor-bootstrap-live-run-execution-scaffold.md). Next recommended: `feature/private-alpha-tor-bootstrap-manual-run-record-2`.

Alternatives:

- `feature/private-alpha-tor-bootstrap-attempt-harness-hardening` if more hardening is needed first
- `feature/private-alpha-tor-bootstrap-manual-run-record` if a live attempt is planned next (must stay gated)

Do **not** jump from this scaffold to browsing, proxy apply, SOCKS probe, or leak validation.

## Public Release Remains Blocked

Public release remains **BLOCKED** / **NOT READY FOR PUBLIC RELEASE**. This document does **not** change the public release decision.

Upstream: [private-alpha-tor-daemon-shutdown-cleanup-scaffold.md](private-alpha-tor-daemon-shutdown-cleanup-scaffold.md), [private-alpha-tor-bootstrap-output-capture-scaffold.md](private-alpha-tor-bootstrap-output-capture-scaffold.md), [private-alpha-tor-daemon-lifecycle-scaffold.md](private-alpha-tor-daemon-lifecycle-scaffold.md), [private-alpha-tor-bootstrap-manual-attempt-plan.md](private-alpha-tor-bootstrap-manual-attempt-plan.md), [tor-runtime.md](tor-runtime.md).

## CI-Safe Doc Check

```sh
./scripts/ltor-prototype.sh private-alpha-tor-bootstrap-attempt-harness-scaffold-check
```

Validated by `./scripts/check-private-alpha-tor-bootstrap-attempt-harness-scaffold.sh` (scaffold/check only; no Tor launch, connect, control port, SOCKS probe, CEF launch, app open, network, signing, notarization, packaging, publishing, downloading, or release actions).
