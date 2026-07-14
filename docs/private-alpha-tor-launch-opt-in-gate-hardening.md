# L.T.O.R Private-Alpha Tor Launch Opt-In Gate Hardening

L.T.O.R is an **experimental Tor-first privacy browser prototype** in **private alpha**. This document hardens and consolidates the **explicit opt-in gate contract** required before any future human-attended live Tor spawn attempt. It is **docs/check-only** — it does **not** launch Tor, connect to Tor, query the control port, probe SOCKS, apply CEF proxy settings live, enable external browsing, or change default runtime behavior.

**This is not a public release.** **Public release remains not ready.** The app remains **experimental**. **Manual validation required**. It does not guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

**Passing this document's doc check does not mean Tor works, browsing works, or traffic is routed through Tor.**

## Status: Opt-In Gate Hardening (Docs/Check-Only; Default Remains Blocked)

| Aspect | Finding |
|--------|---------|
| Document type | Tor launch opt-in gate hardening — **not public release** |
| Recording date | 2026-07-14 |
| Change type | **docs/check-only** — no Rust or runtime code changed |
| Public release decision | **BLOCKED** — **NOT READY FOR PUBLIC RELEASE** |
| Default live spawn behavior | **BLOCKED** — unchanged by this branch |
| Gated spawn implementation | already exists in code, `#[cfg(not(test))]`, fully gated (see below) |
| Future opt-in live spawn path | **SCAFFOLDED** — gates + gated spawn exist; a sanctioned developer harness is the remaining piece |
| Live Tor launch performed | **no** — Tor launch **NOT ATTEMPTED** |
| Tests spawn real Tor | **no** — spawn body compiled out of test builds |
| CEF app launched | **NOT LAUNCHED** |
| CEF proxy apply | **NOT PERFORMED** |
| External browsing | **GATED** / fail-closed |
| Local first-window run | **LIMITED CONFIRMED** — this developer machine only |

**Default behavior remains blocked. Tor launch remains NOT ATTEMPTED. Public release remains BLOCKED.**

## Prior Context

The [private-alpha-tor-launch-manual-opt-in-attempt.md](private-alpha-tor-launch-manual-opt-in-attempt.md) recorded the attempt as **BLOCKED BY EXECUTION BOUNDARY**: no repo-supported live command exists, `tor_spawn_enabled()` is `false`, and `attempt_private_alpha_live_spawn_execution_opt_in_boundary()` returns `execution_blocked: true`. This branch reviews the existing gate/spawn code and hardens the documented gate contract so a future branch can attempt one human-attended live launch safely — without changing default behavior.

## What This Branch Does Not Do

This branch does **not**:

- launch Tor, connect to Tor, query the control port, or probe SOCKS
- change `tor_spawn_enabled()` (remains `false` by default)
- weaken or bypass the live spawn execution boundary
- enable live spawn by default or in CI
- add a runnable Tor launch command to `run-local-tor-demo.sh` or CI
- apply CEF proxy settings live or unlock external browsing
- add direct clearnet fallback or proxy bypass
- run DNS/IP/WebRTC/leak tests or fetch resources
- read/write Keychain or store secrets/passwords/tokens
- bundle Tor or CEF in git, or add downloads/installers
- package, sign, notarize, publish, or release

Normal CI remains **CEF-free, Tor-free, network-free, signing-free**.

## Existing Gated Spawn Implementation (Reviewed, Not Changed)

Code review confirms the actual gated spawn path already exists and is safe by construction:

- **Planner (CI/default):** `plan_tor_runtime_private_alpha_live_spawn_execution_implementation()` is diagnostics/check-only and does not spawn Tor.
- **Explicit execution:** `attempt_private_alpha_live_spawn_execution_implementation(...)` in `crates/ltor-tor/src/private_alpha_live_spawn_execution_implementation.rs` is the only function permitted to call `std::process::Command::spawn`.
  - The spawn body is `#[cfg(not(test))]` — compiled out of test builds entirely, so the test suite can never spawn Tor even if every gate were satisfied.
  - When compiled in tests, a `#[cfg(test)]` stub reports `spawn_disabled_in_test_build`.
  - When it does run (deliberate developer build only), it spawns a fixed `Command::new(path).arg("--version")` with null stdin/stdout/stderr — no shell, no user-controlled command string, no output capture, no wait, no connect, no control port, no SOCKS probe.
- **Earlier opt-in boundary:** `attempt_private_alpha_live_spawn_execution_opt_in_boundary(...)` returns `execution_blocked: true`, `execution_allowed: false`, `process_spawned: false` by default.

This branch does not modify any of the above.

## Hardened Explicit Gate Contract (All Required Before Any Live Attempt)

A future live attempt must satisfy **all** of these, in a deliberate human-attended, local-only, non-CI developer run:

### Explicit env gates (both required)

| # | Env gate | Required value | Purpose |
|---|----------|----------------|---------|
| 1 | `LTOR_RUN_TOR_RUNTIME_TESTS` | `1` | Primary opt-in (`tor_runtime_tests_enabled()`) |
| 2 | `LTOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTE` | `1` | Dedicated manual live-spawn execute gate (`manual_execute_env_var_required`) |

### Binary / data / network env

| # | Env gate | Required value | Purpose |
|---|----------|----------------|---------|
| 3 | `LTOR_TOR_BINARY` | existing, executable, developer-supplied path | Tor binary (not bundled) |
| 4 | `LTOR_TOR_DATA_DIR` | approved temp path containing `ltor-tor-runtime` | Data directory strategy |
| 5 | `LTOR_TOR_SOCKS_HOST` | `127.0.0.1` | Loopback SOCKS host |
| 6 | `LTOR_TOR_SOCKS_PORT` | `9050` | SOCKS port |

### Must remain unset / disabled

| # | Env gate | Required state | Purpose |
|---|----------|----------------|---------|
| 7 | `LTOR_TOR_CONTROL_PORT` | **unset** | Control port disabled unless separately reviewed |
| 8 | `LTOR_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS` | **unset** | CEF proxy apply must remain NOT PERFORMED during Tor-only launch |

### Non-env prerequisites (enforced in code)

- Explicit opt-in argument passed to the execution function.
- Manual validation checkpoint acknowledged.
- Upstream prerequisites present (opt-in gate, manual validation, binary detection, launch command, execution gate, supervision, shutdown cleanup).
- Developer-supplied Tor binary exists on disk and is **not** bundled/vendored in the repo.
- Non-test build (`#[cfg(not(test))]`).

### Invariants that must remain true even when all gates pass

- CEF app is **NOT LAUNCHED** during Tor-only launch.
- CEF proxy apply remains **NOT PERFORMED** (`cef_proxy_apply_performed: false`).
- External browsing remains **GATED** / fail-closed (`external_browsing_unlocked: false`).
- No direct clearnet fallback (`direct_clearnet_fallback_allowed: false`).
- No proxy bypass (`proxy_bypass_allowed: false`).
- No control-port use/query, no SOCKS probe, no network/leak validation.

## Exact Remaining Code Blocker Before a Live Attempt

The gate contract and the gated spawn implementation both exist. The remaining blocker is intentional and small:

1. **No sanctioned invocation path.** No script, runbook command, or developer harness invokes `attempt_private_alpha_live_spawn_execution_implementation(...)`. `run-local-tor-demo.sh` deliberately has no live mode ("Tor is never spawned by this scaffold").
2. **Opt-in boundary stays blocked.** `attempt_private_alpha_live_spawn_execution_opt_in_boundary(...)` returns `execution_blocked: true` by default; unblocking it is a deliberate future step, not done here.

A future live-attempt branch must add a **minimal, explicit, local-only, human-attended developer harness** (never in CI) that:

- refuses to run unless gates 1–8 above are satisfied,
- prints all warnings and the required gate list,
- invokes only `attempt_private_alpha_live_spawn_execution_implementation(...)`,
- records honest results (process start, `tor --version` output presence, exit, cleanup),
- never applies CEF proxy, never unlocks browsing, never launches the CEF app.

## Tests / Default Blocked Behavior

- Existing tests prove the default blocked state and that the spawn body is compiled out of test builds (`spawn_disabled_in_test_build`). This branch adds no code and therefore spawns no real Tor.
- `./scripts/ltor-prototype.sh tor-runtime-private-alpha-live-spawn-execution-implementation-check` validates the code invariants (gated spawn present, `#[cfg(not(test))]`, env-var gate, no clearnet/bypass).
- The workspace test suite (run with the Tor env vars unset) continues to pass with no Tor spawned.

## What This Document Does Not Confirm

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

## Stop / Fail-Closed Conditions

Stop and record honestly if:

- Enabling live spawn by default or in CI → **stop**
- Weakening/bypassing the execution boundary to force a spawn → **stop**
- Adding a runnable Tor launch command to CI → **stop**
- Applying CEF proxy live or unlocking external browsing → **stop**
- Claiming Tor works, bootstrap, browsing, leak safety, anonymity, or public release readiness → **stop**

## Follow-Up Branch

Recommended next branch: `feature/private-alpha-tor-launch-gated-live-attempt`

The gate contract and gated spawn implementation are scaffolded; that branch may add the minimal explicit human-attended developer harness (never in CI) and perform one gated live launch attempt, recording honest results. If further boundary code is required first, use `feature/private-alpha-tor-launch-spawn-boundary-implementation`.

**Downstream:** The harness was added (docs/check + local-only `ltor-tor-manual-live-spawn` bin) in [private-alpha-tor-launch-gated-live-attempt.md](private-alpha-tor-launch-gated-live-attempt.md); the live attempt remains NOT PERFORMED and default live spawn remains BLOCKED.

## Public Release Remains Blocked

Public release remains **BLOCKED** / **NOT READY FOR PUBLIC RELEASE**. This document does **not** change the public release decision.

Upstream records: [private-alpha-tor-launch-manual-opt-in-attempt.md](private-alpha-tor-launch-manual-opt-in-attempt.md), [private-alpha-tor-launch-manual-opt-in-plan.md](private-alpha-tor-launch-manual-opt-in-plan.md), [private-alpha-tor-launch-readiness-review.md](private-alpha-tor-launch-readiness-review.md), [tor-runtime-private-alpha-live-spawn-execution-implementation.md](tor-runtime-private-alpha-live-spawn-execution-implementation.md), and [tor-runtime.md](tor-runtime.md).

## CI-Safe Doc Check

```sh
./scripts/ltor-prototype.sh private-alpha-tor-launch-opt-in-gate-hardening-check
./scripts/ltor-prototype.sh private-alpha-tor-launch-manual-opt-in-attempt-check
```

Validated by `./scripts/check-private-alpha-tor-launch-opt-in-gate-hardening.sh` (doc-check only; no Tor launch, connect, control port, SOCKS probe, CEF launch, app open, network, signing, notarization, packaging, publishing, downloading, or release actions).
