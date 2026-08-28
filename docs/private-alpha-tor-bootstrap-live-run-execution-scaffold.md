# L.T.O.R Private-Alpha Tor Bootstrap Live-Run Execution Scaffold

L.T.O.R is an **experimental Tor-first privacy browser prototype** in **private alpha**. This document describes the **bounded Tor bootstrap live-run execution scaffold** behind the repo-supported bootstrap manual-run command. Default runtime, CI, session diagnostics, and tests never spawn Tor. The live spawn body is compiled out of test builds (`#[cfg(test)]`) and remains unreachable unless every explicit gate passes in a deliberate human-attended local run.

**This is not a public release.** **Public release remains not ready.** The app remains **experimental**. **Manual validation required**. It does not guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

**Passing this document's check does not mean Tor bootstrap works, a live run was performed, browsing works, or traffic is routed through Tor.**

## Status: Live-Run Execution SCAFFOLDED / LIVE RUN DEFERRED

| Aspect | Finding |
|--------|---------|
| Document type | Bootstrap live-run execution scaffold — **not public release** |
| Recording date | 2026-07-14 |
| Change type | **Rust/runtime scaffold + docs/check** — gated bounded execution path; no CI/default live run |
| Upstream command scaffold | [private-alpha-tor-bootstrap-live-run-command-scaffold.md](private-alpha-tor-bootstrap-live-run-command-scaffold.md) |
| Repo-supported command | **exists** (`ltor-tor-bootstrap-manual-run`, `--manual-bootstrap-plan` / `--manual-bootstrap-run`) |
| Execution scaffold | **IMPLEMENTED** (gated; human-attended only) |
| Live Tor in CI/tests/default | **NOT RUN** (compiled out of tests; gates refuse CI/default) |
| Human-attended live run on this branch | **DEFERRED** — prefer record branch after validation |
| Tor bootstrap | **NOT CONFIRMED** |
| SOCKS readiness | **NOT CONFIRMED** / **NOT PROBED** |
| Control port | **NOT USED** |
| CEF app | **NOT LAUNCHED** |
| CEF proxy apply | **NOT PERFORMED** |
| External browsing | **GATED** / fail-closed |
| Public release | **BLOCKED** |

**Repo-supported command exists. Execution scaffold added. Live Tor is not run in CI/tests/default runtime. Tor bootstrap remains NOT CONFIRMED until a human-attended run records evidence. Public release remains BLOCKED.**

## Why This Scaffold Exists

The live-run command scaffold planned the fixed daemon argv but previously returned `blocked_by_live_daemon_execution_not_implemented`. This branch replaces that hard stop with a gated, bounded execution path that:

1. is reachable only from the repo-supported bootstrap manual-run `--execute` / `--manual-bootstrap-run` path,
2. requires every listed gate,
3. uses only the fixed command shape,
4. observes sanitized stdout/stderr within hard bounds,
5. shuts down only the owned child handle and cleans up only an approved temp `LTOR_TOR_DATA_DIR`,
- tests compile the live daemon path out (`live_daemon_execution_compiled_out_of_test_builds`),
- never probes SOCKS, never uses control port, never launches CEF, never unlocks browsing.

## Repo-Supported Commands

| Surface | Mode | Behavior |
|---------|------|----------|
| `cargo run -p ltor-native-bridge --bin ltor-tor-bootstrap-manual-run -- --plan` | plan | CI-safe gate + command evaluation; **no Tor start** |
| `cargo run -p ltor-native-bridge --bin ltor-tor-bootstrap-manual-run -- --execute` | execute | Refuses CI / missing gates; when all gates pass in a non-test local build, runs gated bounded daemon execution |
| `./scripts/run-local-tor-demo.sh --manual-bootstrap-plan` | plan wrapper | Delegates to `--plan` (CI-safe) |
| `./scripts/run-local-tor-demo.sh --manual-bootstrap-run` | execute wrapper | Local-only; delegates to `--execute` (gated; do not run in CI) |

## Required Gates

| Gate | Required state |
|------|----------------|
| `LTOR_RUN_TOR_RUNTIME_TESTS` | `1` |
| `LTOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTE` | `1` |
| `LTOR_PRIVATE_ALPHA_MANUAL_VALIDATION_ACKNOWLEDGED` | `1` |
| `LTOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_ATTEMPT` | `1` |
| `LTOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_ENABLE` | `1` |
| `LTOR_TOR_BINARY` | developer path; executable; non-bundled |
| `LTOR_TOR_DATA_DIR` | fresh approved temp containing `ltor-tor-runtime` |
| `LTOR_TOR_SOCKS_HOST` | `127.0.0.1` |
| `LTOR_TOR_SOCKS_PORT` | `9050` |
| `LTOR_TOR_CONTROL_PORT` | **unset** |
| `LTOR_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS` | **unset** |
| `CI` | **unset** |
| CEF app | **not launched** |
| External browsing | **locked / fail-closed** |

## Fixed Daemon Command Shape

```sh
$LTOR_TOR_BINARY --DataDirectory "$LTOR_TOR_DATA_DIR" --SocksPort "127.0.0.1:9050"
```

Must remain excluded:

- shell execution
- arbitrary extra args
- control-port argument
- SOCKS probe
- CEF / browser invocation
- CEF proxy application
- browsing unlock
- leak / DNS / IP / WebRTC tests

## Observation Bounds

| Bound | Value |
|-------|-------|
| Maximum observation duration | 30 seconds |
| Maximum captured lines | 64 (shared with output-capture scaffold) |
| Maximum line length | 240 (sanitizer / output-capture scaffold) |
| Output handling | sanitized stdout/stderr only |
| Bootstrap detection | marker detection from sanitized output only |

## Output Sanitization Behavior

Uses the existing bootstrap output-capture sanitizer:

- strips / redacts path-like and credential-like fragments on synthetic and live lines,
- detects bootstrap progress markers only from sanitized text,
- does **not** store raw opaque dumps as proof of bootstrap,
- does **not** query control port or probe SOCKS.

## Shutdown / Cleanup Behavior

Bounded, repo-owned child only:

- wait a bounded shutdown window (5 seconds),
- terminate **only** the owned child handle if needed,
- do **not** kill unrelated Tor processes,
- do **not** delete arbitrary paths,
- cleanup only when `LTOR_TOR_DATA_DIR` passes the approved-temp `ltor-tor-runtime` policy.

## Result Categories

| Category | Meaning |
|----------|---------|
| `pass_limited_bootstrap_observed` | Sanitized bootstrap progress marker observed; SOCKS/control/CEF remain unused |
| `fail_blocked` | Gates / composition refused before spawn |
| `fail_start` | Daemon failed to start |
| `fail_observe` | Started but no bootstrap progress marker in time |
| `fail_shutdown` | Owned-child shutdown or approved cleanup failed |
| `fail_safety` | Safety policy denied (paths, SOCKS binding, control/CEF env) |
| `inconclusive` | Ran but insufficient sanitized evidence |

## Rust Surface

- Module: `crates/ltor-tor/src/private_alpha_tor_bootstrap_live_run_execution_scaffold.rs`
- Entry: `attempt_private_alpha_tor_bootstrap_live_run_execution(...)`
- Argv builder: `build_fixed_private_alpha_tor_daemon_argv(...)`
- Cleanup policy helper: `evaluate_live_run_execution_cleanup_path_policy(...)`
- Diagnostics: `plan_tor_runtime_private_alpha_tor_bootstrap_live_run_execution_scaffold()`
- Command wiring: `attempt_private_alpha_tor_bootstrap_live_run_command_execute(...)` delegates here
- Binary: `crates/ltor-native-bridge/src/bin/tor_bootstrap_manual_run.rs`
- Session: `BrowserSession::tor_runtime_private_alpha_tor_bootstrap_live_run_execution_scaffold_diagnostics()`
- Tests use `ClearedTorRuntimeTestEnv` and synthetic requests only — they **do not** spawn real Tor, **do not** delete real files, and **do not** touch network/SOCKS/control/CEF/proxy/browsing. Live spawn is compiled out of test builds.

## What Remains Blocked / Not Confirmed

| Topic | Status |
|-------|--------|
| Live Tor in CI/tests/default runtime | **NOT RUN** |
| Human-attended evidence record | **DEFERRED** |
| Tor bootstrap | **NOT CONFIRMED** |
| SOCKS readiness | **NOT CONFIRMED** / **NOT PROBED** |
| Control port use | **NOT USED** |
| CEF app | **NOT LAUNCHED** |
| CEF proxy apply | **NOT PERFORMED** |
| Browsing / leak tests | **NOT RUN** |
| External browsing | **GATED** |
| Public release | **BLOCKED** |

## Follow-Up Branch

Recommended next branch was: `feature/private-alpha-tor-bootstrap-manual-run-record-2`

**Downstream:** The human-attended run is recorded in [private-alpha-tor-bootstrap-manual-run-record-2.md](private-alpha-tor-bootstrap-manual-run-record-2.md). Outcome: **`inconclusive`** (`inconclusive_no_output`) — daemon start path reported, but no sanitized bootstrap markers within the observation bound. Tor bootstrap remains **NOT CONFIRMED**.

Next recommended after that record: `feature/private-alpha-tor-bootstrap-observe-failure-record` — **recorded** in [private-alpha-tor-bootstrap-observe-failure-record.md](private-alpha-tor-bootstrap-observe-failure-record.md) (diagnoses `inconclusive_no_output` — no PID/no sanitized lines/no markers; Tor bootstrap NOT CONFIRMED; control port NOT USED; SOCKS NOT PROBED; CEF NOT LAUNCHED; public release BLOCKED; repo private).

Batch improvements (observation): `Stdio::piped()` + `BufReader` before observation, PID/line/marker/percent/timeout surfaced sanitized/bounded; no explicit Log args added — see [private-alpha-tor-bootstrap-observation-batch.md](private-alpha-tor-bootstrap-observation-batch.md) (no live run; template [private-alpha-tor-bootstrap-manual-run-record-3-template.md](private-alpha-tor-bootstrap-manual-run-record-3-template.md) added; Tor bootstrap still NOT CONFIRMED). Manual run 3 recorded `pass_limited_bootstrap_observed` in [private-alpha-tor-bootstrap-manual-run-record-3.md](private-alpha-tor-bootstrap-manual-run-record-3.md). SOCKS readiness batch is in [private-alpha-tor-socks-readiness-batch.md](private-alpha-tor-socks-readiness-batch.md) (planned after `pass_limited_bootstrap_observed`, no probe).

Do **not** jump from this scaffold to browsing, proxy apply, SOCKS probe, or leak validation.

## Public Release Remains Blocked

Public release remains **BLOCKED** / **NOT READY FOR PUBLIC RELEASE**. This document does **not** change the public release decision.

Upstream: [private-alpha-tor-bootstrap-live-run-command-scaffold.md](private-alpha-tor-bootstrap-live-run-command-scaffold.md), [private-alpha-tor-bootstrap-manual-run-record.md](private-alpha-tor-bootstrap-manual-run-record.md), [private-alpha-tor-bootstrap-live-enable-scaffold.md](private-alpha-tor-bootstrap-live-enable-scaffold.md), [private-alpha-tor-bootstrap-harness-manual-run-plan.md](private-alpha-tor-bootstrap-harness-manual-run-plan.md), [private-alpha-tor-bootstrap-attempt-harness-scaffold.md](private-alpha-tor-bootstrap-attempt-harness-scaffold.md), and [tor-runtime.md](tor-runtime.md).

## CI-Safe Doc Check

```sh
./scripts/ltor-prototype.sh private-alpha-tor-bootstrap-live-run-execution-scaffold-check
./scripts/check-private-alpha-tor-bootstrap-live-run-execution-scaffold.sh
```
