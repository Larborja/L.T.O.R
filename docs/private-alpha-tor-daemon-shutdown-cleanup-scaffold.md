# L.T.O.R Private-Alpha Tor Daemon Shutdown / Cleanup Scaffold

L.T.O.R is an **experimental Tor-first privacy browser prototype** in **private alpha**. This document describes the **Tor daemon shutdown/cleanup scaffold** — planning only for a future repo-owned child Tor process and an approved temp `LTOR_TOR_DATA_DIR`. It does **not** launch Tor, send signals, kill processes, delete directories, connect to Tor, query the control port, probe SOCKS, apply CEF proxy settings, launch the CEF app, or unlock browsing.

**This is not a public release.** **Public release remains not ready.** The app remains **experimental**. **Manual validation required**. It does not guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

**Passing this document's check does not mean Tor daemon shutdown works, cleanup works, Tor bootstrap works, or browsing works.**

## Status: Shutdown / Cleanup SCAFFOLDED / NOT LIVE ACTIVE

| Aspect | Finding |
|--------|---------|
| Document type | Shutdown/cleanup scaffold — **not public release** |
| Recording date | 2026-07-14 |
| Change type | **Rust/runtime scaffold + docs/check** — planning + synthetic path policy only |
| Minimal `tor --version` spawn | remains **LIMITED CONFIRMED** (upstream) |
| Daemon lifecycle | remains **SCAFFOLDED / NOT LIVE CONFIRMED** |
| Output capture | remains **SCAFFOLDED / NOT LIVE ACTIVE** |
| Shutdown / cleanup | **SCAFFOLDED / NOT LIVE ACTIVE** |
| Bootstrap manual attempt | remains **PLANNED / NOT PERFORMED** |
| Tor bootstrap | **NOT CONFIRMED** |
| SOCKS readiness | **NOT CONFIRMED** |
| Control port | **NOT USED** |
| CEF app | **NOT LAUNCHED** |
| CEF proxy apply | **NOT PERFORMED** |
| External browsing | **GATED** / fail-closed |
| Public release | **BLOCKED** |

**Live shutdown and cleanup remain inactive by default and in CI. Tor bootstrap remains NOT CONFIRMED. Public release remains BLOCKED.**

## Why This Scaffold Exists

[private-alpha-tor-bootstrap-manual-attempt-plan.md](private-alpha-tor-bootstrap-manual-attempt-plan.md) and [private-alpha-tor-bootstrap-output-capture-scaffold.md](private-alpha-tor-bootstrap-output-capture-scaffold.md) require honest shutdown and data-dir cleanup before a PASS LIMITED bootstrap record. This branch adds:

1. Shutdown classification states for a future repo-owned child handle only
2. Cleanup classification states for an approved temp data dir only
3. String-only data-dir policy checks (synthetic paths in tests)
4. Env-gated planning that never activates live shutdown or removal

It does **not** perform a live bootstrap attempt and does **not** call `Command::spawn`, kill, or `rm`.

## Shutdown States / Types

| State | Meaning on this branch |
|-------|-------------------------|
| `shutdown_not_configured` | Owned child handle / planning inputs missing |
| `shutdown_gated_blocked` | Explicit opt-in / bootstrap / manual / live-execute / control / CEF-proxy gates fail |
| `shutdown_planned` | Future child-process shutdown sequence planned; live signals blocked |
| `shutdown_not_requested` | Default diagnostics stage; no shutdown requested |
| `bounded_wait_planned` | Future wait for exit must be bounded |
| `terminate_if_needed_planned` | Future terminate may apply only to the owned child handle |
| `process_exit_not_confirmed` | Exit confirmation is planned, not performed |

## Cleanup States / Types

| State | Meaning on this branch |
|-------|-------------------------|
| `cleanup_not_configured` | Approved temp data dir missing or rejected |
| `cleanup_planned` | Future approved-temp cleanup planned; live removal blocked |
| `data_dir_inspection_planned` | Future shallow inspect only (max depth 2, max 32 listed entries) |
| `data_dir_removal_planned` | Future removal only of that approved temp dir |
| `cleanup_not_attempted` | Default diagnostics stage; no cleanup attempted |

Even when all planning gates pass, the scaffold returns `shutdown_cleanup_planned_live_blocked` and sets `live_shutdown_active: false` / `live_cleanup_active: false`.

## Allowed Future Cleanup Scope

- only the approved `LTOR_TOR_DATA_DIR`
- path must contain `ltor-tor-runtime`
- path must look like a temporary directory (`/tmp`, `/var/folders/`, etc.)
- shallow inspection only (max depth **2**)
- bounded file listing (max **32** entries)
- remove only that approved temp dir
- confirm removal honestly after a future live attempt branch

## Forbidden Cleanup Behavior

- do not remove arbitrary paths
- do not remove user home / project / repo paths
- do not remove the Tor binary
- do not remove CEF / SDK paths
- do not use broad glob deletes
- do not kill unrelated / system Tor processes
- do not kill arbitrary PIDs
- do not use Keychain
- do not shut down via control-port SIGNAL

## Env Gates Considered (Future Live Use)

| Gate | Role |
|------|------|
| `LTOR_RUN_TOR_RUNTIME_TESTS=1` | Primary explicit opt-in |
| `LTOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTE=1` | Live execute gate (planning field) |
| `LTOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_ATTEMPT=1` | Dedicated bootstrap attempt gate |
| `LTOR_PRIVATE_ALPHA_MANUAL_VALIDATION_ACKNOWLEDGED=1` | Human-attended acknowledgement |
| `LTOR_TOR_DATA_DIR` | Approved temp path containing `ltor-tor-runtime` |
| `LTOR_TOR_CONTROL_PORT` | Must remain **unset** |
| `LTOR_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS` | Must remain **unset** |
| `CI` | Must remain **unset** for any future live path |

Default and CI remain no-spawn / no-live-shutdown / no-live-cleanup. This scaffold never calls `Command::spawn`, never sends signals, and never deletes directories.

## Rust Surface

- Module: `crates/ltor-tor/src/private_alpha_tor_daemon_shutdown_cleanup_scaffold.rs`
- Plan: `plan_tor_runtime_private_alpha_tor_daemon_shutdown_cleanup_scaffold()`
- Evaluate: `evaluate_private_alpha_tor_daemon_shutdown_cleanup_plan(...)`
- Data-dir policy: `evaluate_private_alpha_tor_daemon_cleanup_data_dir_policy(...)` (string checks only)
- Session: `BrowserSession::tor_runtime_private_alpha_tor_daemon_shutdown_cleanup_scaffold_diagnostics()`
- Tests use `ClearedTorRuntimeTestEnv` and **synthetic states/paths only** — they do **not** spawn Tor or touch real process handles

## What Remains Blocked / Not Confirmed

| Topic | Status |
|-------|--------|
| Live shutdown / cleanup | **NOT LIVE ACTIVE** / blocked |
| Live Tor daemon start | **SCAFFOLDED / NOT LIVE CONFIRMED** |
| Output capture | **SCAFFOLDED / NOT LIVE ACTIVE** |
| Tor bootstrap | **NOT CONFIRMED** |
| SOCKS readiness | **NOT CONFIRMED** |
| Control port use | **NOT USED** |
| CEF app | **NOT LAUNCHED** |
| CEF proxy apply | **NOT PERFORMED** |
| External browsing | **GATED** |
| Public release | **BLOCKED** |

## Follow-Up Branch

Recommended next branch: `feature/private-alpha-tor-bootstrap-attempt-harness-scaffold`

**Downstream:** The bootstrap attempt harness scaffold was added in [private-alpha-tor-bootstrap-attempt-harness-scaffold.md](private-alpha-tor-bootstrap-attempt-harness-scaffold.md) (SCAFFOLDED / LIVE BLOCKED). Next recommended: `feature/private-alpha-tor-bootstrap-harness-manual-run-plan`.

**Further downstream:** The harness manual run plan is documented in [private-alpha-tor-bootstrap-harness-manual-run-plan.md](private-alpha-tor-bootstrap-harness-manual-run-plan.md) (PLANNED / NOT PERFORMED). The live-enable scaffold is in [private-alpha-tor-bootstrap-live-enable-scaffold.md](private-alpha-tor-bootstrap-live-enable-scaffold.md) (SCAFFOLDED / NOT EXECUTED). Next: `feature/private-alpha-tor-bootstrap-manual-run-record`.

Alternatives:

- `feature/private-alpha-tor-daemon-shutdown-policy-hardening` if shutdown policy needs hardening first
- `feature/private-alpha-tor-data-dir-cleanup-policy-hardening` if cleanup path checks need hardening first

Do **not** jump from this scaffold to browsing, proxy apply, SOCKS probe, or leak validation.

## Public Release Remains Blocked

Public release remains **BLOCKED** / **NOT READY FOR PUBLIC RELEASE**. This document does **not** change the public release decision.

Upstream: [private-alpha-tor-bootstrap-output-capture-scaffold.md](private-alpha-tor-bootstrap-output-capture-scaffold.md), [private-alpha-tor-bootstrap-manual-attempt-plan.md](private-alpha-tor-bootstrap-manual-attempt-plan.md), [private-alpha-tor-daemon-lifecycle-scaffold.md](private-alpha-tor-daemon-lifecycle-scaffold.md), [tor-runtime.md](tor-runtime.md).

## CI-Safe Doc Check

```sh
./scripts/ltor-prototype.sh private-alpha-tor-daemon-shutdown-cleanup-scaffold-check
```

Validated by `./scripts/check-private-alpha-tor-daemon-shutdown-cleanup-scaffold.sh` (scaffold/check only; no Tor launch, connect, control port, SOCKS probe, CEF launch, app open, network, signing, notarization, packaging, publishing, downloading, or release actions).
