# L.T.O.R Private-Alpha Tor Launch Manual Opt-In Attempt

L.T.O.R is an **experimental Tor-first privacy browser prototype** in **private alpha**. This document records the result of a **manual opt-in Tor launch attempt** branch that followed [private-alpha-tor-launch-manual-opt-in-plan.md](private-alpha-tor-launch-manual-opt-in-plan.md). **No Tor process was launched.**

**This is not a public release.** **Public release remains not ready.** The app remains **experimental**. **Manual validation required**. It does not guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

**Passing this record's doc check does not mean Tor works, browsing works, or traffic is routed through Tor.**

## Status: BLOCKED BY EXECUTION BOUNDARY (Tor Launch NOT ATTEMPTED)

| Aspect | Finding |
|--------|---------|
| Document type | Manual opt-in Tor launch attempt record — **not public release** |
| Recording date | 2026-07-14 |
| Public release decision | **BLOCKED** — **NOT READY FOR PUBLIC RELEASE** |
| Local first-window run | **LIMITED CONFIRMED** — this developer machine only (see [private-alpha-local-first-window-confirmation-summary.md](private-alpha-local-first-window-confirmation-summary.md)) |
| Tor launch | **NOT ATTEMPTED** — **BLOCKED BY EXECUTION BOUNDARY** |
| Tor bootstrap | **NOT CONFIRMED** |
| CEF app launched | **NOT LAUNCHED** |
| CEF proxy apply | **NOT PERFORMED** |
| External browsing | **GATED** / fail-closed |
| Network/leak/browser tests | **NOT RUN** |

**Tor launch was not attempted because no safe live manual command exists and the execution boundary remains blocked.**

## Environment Used (Preflight Only)

| Variable | Value |
|----------|-------|
| `LTOR_RUN_TOR_RUNTIME_TESTS` | `1` |
| `LTOR_TOR_BINARY` | `/Users/larborja/Developer/ltor-local-prereqs/tor/tor/tor` (executable) |
| `LTOR_TOR_DATA_DIR` | approved temp path with `ltor-tor-runtime` prefix (created for preflight; removed after) |
| `LTOR_TOR_SOCKS_HOST` | `127.0.0.1` |
| `LTOR_TOR_SOCKS_PORT` | `9050` |
| `LTOR_TOR_CONTROL_PORT` | **unset** (disabled) |
| `LTOR_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS` | **unset** (not used during Tor-only validation) |

Example preflight data dir path used: `/var/folders/.../T//ltor-tor-runtime.PsoSK2` (removed after preflight).

## Preflight Checks (All Passed)

Before assessing live launch availability:

- `./scripts/check-private-alpha-tor-launch-manual-opt-in-plan.sh` — OK
- `./scripts/check-private-alpha-tor-launch-readiness-review.sh` — OK
- `./scripts/check-private-alpha-local-tor-env-wire-up.sh --local-diagnostics` — OK (`LTOR_TOR_BINARY is executable`)
- `./scripts/run-local-tor-demo.sh --check-only` — OK (`tor_spawn_enabled: false`)
- `./scripts/run-local-tor-demo.sh --plan` — OK (`tor_spawn_enabled: false`)
- `./scripts/run-local-tor-demo.sh --with-binary` — OK (`tor_spawn_enabled: false`; `Tor was not spawned. Process supervision is future work.`)
- `./scripts/ltor-prototype.sh tor-runtime-private-alpha-live-spawn-execution-opt-in-check` — OK (CI-safe; no Tor execution)

## Live Command Assessment

`./scripts/run-local-tor-demo.sh --help` documents only these modes:

- `--check-only` — CI-safe planning report (no spawn)
- `--plan` — regenerate `tor_runtime_summary.json` (no spawn)
- `--with-binary` — binary-aware planning report (no spawn)
- `--readiness` — opt-in status file wiring demo (no spawn)

Help text explicitly states: **"Tor is never spawned by this scaffold."**

No `--launch`, `--live`, `--spawn`, or equivalent live manual command exists in the repo runbook. Running the Tor binary directly is **not** sanctioned by the manual opt-in plan when no repo-supported live command exists.

## Why Launch Was BLOCKED (Not Attempted)

1. **No live manual command:** `run-local-tor-demo.sh` has no mode that spawns Tor.
2. **`tor_spawn_enabled()` hardwired false:** `crates/ltor-tor/src/runtime.rs` — spawn disabled in scaffold.
3. **Execution boundary blocked:** `attempt_private_alpha_live_spawn_execution_opt_in_boundary()` in `crates/ltor-tor/src/private_alpha_live_spawn_execution_opt_in.rs` always returns `execution_blocked: true`, `execution_allowed: false`, `process_spawned: false`, `binary_executed: false` even with explicit opt-in.
4. **Gates were not weakened:** this branch did not bypass `execution_blocked`, hack around the boundary, or edit code to force live launch.

Per plan stop conditions and branch instructions: when live launch is blocked, record honestly and recommend gate-hardening — do not invent flags or run Tor directly.

## Exact Command Attempted

**None.** No live Tor launch command was run. Only CI-safe preflight/planning commands were executed.

## Process / Bootstrap / Shutdown Evidence

| Item | Result |
|------|--------|
| Tor process started | **no** — not attempted |
| PID / process status | N/A |
| Bootstrap evidence | N/A — **NOT CONFIRMED** |
| Shutdown/cleanup | N/A (no process started) |
| Data dir after preflight | removed after preflight (`rm -rf` on approved temp dir) |

## Safety Confirmations

| Item | Status |
|------|--------|
| CEF app launched | **NOT LAUNCHED** |
| CEF proxy apply | **NOT PERFORMED** |
| External browsing | **GATED** / fail-closed |
| Network/leak/browser tests | **NOT RUN** |
| Keychain read/write | **not performed** |
| Direct clearnet fallback | **not added** |
| Proxy bypass | **not added** |
| Public release | **BLOCKED** |

## What This Record Does Not Confirm

| Topic | Status |
|-------|--------|
| Tor works | **NOT CONFIRMED** |
| Tor bootstrap | **NOT CONFIRMED** |
| Traffic routed through Tor | **NOT CLAIMED** |
| Browsing readiness | **NOT CONFIRMED** |
| Leak safety | **NOT CONFIRMED** |
| Anonymity | **NOT CLAIMED** |
| Production readiness | **denied** — not production ready |
| Public release | **BLOCKED** |

## Stop / Fail-Closed Conditions (Observed)

The attempt branch correctly stopped before launch because:

- No repo-supported live manual command exists.
- Execution boundary remains `execution_blocked: true`.
- Weakening gates or running Tor directly would violate branch safety rules.

## Follow-Up Branch

Recommended next branch: `feature/private-alpha-tor-launch-opt-in-gate-hardening`

That branch should implement or document the minimal safe path to unblock the live spawn execution boundary (without enabling CEF proxy apply, external browsing unlock, network/leak tests, or public release). Only after a clearly supported live manual command exists should `feature/private-alpha-tor-launch-manual-opt-in-attempt` be re-run or superseded by `feature/private-alpha-tor-launch-attempt-result-record` / `feature/private-alpha-tor-launch-success-record`.

**Downstream:** The gate contract was hardened (docs/check-only) in [private-alpha-tor-launch-opt-in-gate-hardening.md](private-alpha-tor-launch-opt-in-gate-hardening.md); default live spawn remains BLOCKED and the remaining blocker (no sanctioned developer harness) is documented there.

## Public Release Remains Blocked

Public release remains **BLOCKED** / **NOT READY FOR PUBLIC RELEASE**. This record does **not** change the public release decision.

Upstream records: [private-alpha-tor-launch-manual-opt-in-plan.md](private-alpha-tor-launch-manual-opt-in-plan.md), [private-alpha-tor-launch-readiness-review.md](private-alpha-tor-launch-readiness-review.md), and [tor-runtime.md](tor-runtime.md).

## CI-Safe Doc Check

```sh
./scripts/ltor-prototype.sh private-alpha-tor-launch-manual-opt-in-attempt-check
./scripts/ltor-prototype.sh private-alpha-tor-launch-manual-opt-in-plan-check
```

Validated by `./scripts/check-private-alpha-tor-launch-manual-opt-in-attempt.sh` (doc-check only; no Tor launch, connect, control port, SOCKS probe, CEF launch, app open, network, signing, notarization, packaging, publishing, downloading, or release actions).
