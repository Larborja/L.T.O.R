# L.T.O.R Private-Alpha Tor Launch Gated Live Attempt (Harness)

L.T.O.R is an **experimental Tor-first privacy browser prototype** in **private alpha**. This document records the **local-only, human-attended developer harness** for the gated live Tor spawn attempt. The harness reaches only the existing gated spawn implementation and does **not** launch the CEF app, apply CEF proxy settings, connect to Tor, probe SOCKS, query the control port, unlock external browsing, or run DNS/IP/WebRTC/leak tests.

**This is not a public release.** **Public release remains not ready.** The app remains **experimental**. **Manual validation required**. It does not guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

**Passing this document's check does not mean Tor works, browsing works, or traffic is routed through Tor.**

## Status: Harness Added; Live Attempt NOT PERFORMED On This Branch

| Aspect | Finding |
|--------|---------|
| Document type | Gated live Tor spawn harness record — **not public release** |
| Recording date | 2026-07-14 |
| Change type | **harness scaffolding + tests** (Rust bin + local-only script mode) |
| Live Tor launch performed | **no** — Tor launch **NOT ATTEMPTED** on this branch |
| Reason not performed | not a human-attended interactive developer run; no developer-supplied Tor binary; sandboxed automation |
| Default live spawn behavior | **BLOCKED** — unchanged |
| CI behavior | **no-spawn** — harness refuses in CI and is not part of `check-all.sh` |
| Tests spawn real Tor | **no** — spawn body is `#[cfg(not(test))]`; harness tests never call the attempt fn |
| Tor bootstrap | **NOT CONFIRMED** |
| CEF app | **NOT LAUNCHED** |
| CEF proxy apply | **NOT PERFORMED** |
| External browsing | **GATED** / fail-closed |
| Public release | **BLOCKED** |

**Default behavior remains blocked. CI remains no-spawn. Public release remains BLOCKED.**

## What The Harness Is

Two surfaces were added:

1. **Rust bin `ltor-tor-manual-live-spawn`** (`crates/ltor-native-bridge/src/bin/tor_manual_live_spawn.rs`). It is the smallest explicit local-only entrypoint that reaches `ltor_tor::attempt_private_alpha_live_spawn_execution_implementation(...)` — the existing, already-gated, `#[cfg(not(test))]` spawn path. The bin never calls `Command::spawn` directly; it only builds a request and delegates.
   - **Default mode `--plan`**: CI-safe dry-run. Prints the explicit gate preflight and never calls the attempt function.
   - **`--execute`**: refuses unless **every** explicit gate is satisfied; only then calls the gated implementation (fixed `tor --version`, null stdio).
2. **Local-only script modes** in `scripts/run-local-tor-demo.sh`:
   - `./scripts/run-local-tor-demo.sh --manual-live-spawn-plan` → runs the bin `--plan` (dry-run).
   - `./scripts/run-local-tor-demo.sh --manual-live-spawn` → runs the bin `--execute`; **refuses to run in CI** (`CI` env), prints warnings, and is not part of `check-all.sh`.

## Exact Command Available

```sh
# Dry-run (CI-safe; no attempt):
./scripts/run-local-tor-demo.sh --manual-live-spawn-plan
# or directly:
cargo run -q -p ltor-native-bridge --bin ltor-tor-manual-live-spawn -- --plan

# Human-attended local-only attempt (refuses unless ALL gates set; never in CI):
./scripts/run-local-tor-demo.sh --manual-live-spawn
# or directly:
cargo run -q -p ltor-native-bridge --bin ltor-tor-manual-live-spawn -- --execute
```

## Exact Env Gates Required (for `--execute`)

| Gate | Required state |
|------|----------------|
| `LTOR_RUN_TOR_RUNTIME_TESTS` | `1` |
| `LTOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTE` | `1` |
| `LTOR_PRIVATE_ALPHA_MANUAL_VALIDATION_ACKNOWLEDGED` | `1` (human-attended acknowledgement) |
| `LTOR_TOR_BINARY` | set, existing, executable, developer-supplied (not bundled) |
| `LTOR_TOR_DATA_DIR` | approved temp path containing `ltor-tor-runtime` |
| `LTOR_TOR_SOCKS_HOST` | `127.0.0.1` |
| `LTOR_TOR_SOCKS_PORT` | `9050` |
| `LTOR_TOR_CONTROL_PORT` | **unset** |
| `LTOR_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS` | **unset** |

Plus code-enforced gates inside the implementation: explicit opt-in argument, manual validation acknowledged, upstream prerequisites met, developer-supplied non-bundled binary that exists, non-test build, and the dedicated `LTOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTE=1` env var.

## What The Harness Does Not Do

- does not spawn Tor directly (delegates to the existing gated implementation only)
- does not start the Tor network daemon (fixed `tor --version` only, if executed)
- does not connect to Tor, query the control port, or probe SOCKS
- does not stream or parse process output
- does not perform network, DNS, or leak tests
- does not launch the CEF app
- does not apply live CEF proxy settings
- does not unlock external browsing
- does not allow direct clearnet fallback or proxy bypass
- does not expose raw private paths (paths are redacted to basename in diagnostics)
- does not run in CI (`--manual-live-spawn` refuses when `CI` is set; not part of `check-all.sh`)

Normal CI remains **CEF-free, Tor-free, network-free, signing-free**.

## Tests (Deterministic; No Real Tor Spawn)

Unit tests in `crates/ltor-native-bridge/src/bin/tor_manual_live_spawn.rs` prove:

- default env is blocked (all explicit gates missing),
- all-gates-present evaluates ready,
- missing manual-validation acknowledgement is rejected,
- `LTOR_TOR_CONTROL_PORT` set is rejected,
- `LTOR_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS` set is rejected,
- non-executable / unset binary is rejected,
- data dir without `ltor-tor-runtime` marker is rejected,
- wrong SOCKS host is rejected,
- paths are redacted to basename.

These tests operate on an in-memory env snapshot and never call the attempt function, so no Tor is spawned. The existing `ltor-tor` tests continue to prove the implementation's default blocked state and `spawn_disabled_in_test_build`.

```sh
cargo test -p ltor-native-bridge --bin ltor-tor-manual-live-spawn
```

## Live Attempt Record

- **Live Tor launch performed:** no — **NOT ATTEMPTED** on this branch.
- **Why not:** this branch was produced by automated tooling, not a human-attended interactive developer shell; no developer-supplied Tor binary is present; execution occurs in a restricted sandbox. Per the safer-outcome guidance, the harness was scaffolded and the live attempt was deliberately not performed here.
- **Process status / output / cleanup:** not applicable — no process was spawned.
- **Tor bootstrap:** **NOT CONFIRMED** (no bootstrap evidence exists).

A future human-attended run on a developer machine may perform the attempt using the command and gates above; results should be recorded in the follow-up branch.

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
- Making the harness apply CEF proxy live or unlock external browsing → **stop**
- Launching the CEF app during a Tor-only attempt → **stop**
- Claiming Tor works, bootstrap, browsing, leak safety, anonymity, or public release readiness → **stop**

## Follow-Up Branch

Recommended next branch: `feature/private-alpha-tor-launch-live-attempt-record`

The harness exists but no live attempt was performed here; that branch can record one human-attended live attempt's honest result. If a minimal `tor --version`/process check is attempted and succeeds, use `feature/private-alpha-tor-launch-minimal-success-record`. If further boundary code is needed first, use `feature/private-alpha-tor-launch-spawn-boundary-implementation`.

**Downstream:** One human-attended gated live attempt was recorded in [private-alpha-tor-launch-live-attempt-record.md](private-alpha-tor-launch-live-attempt-record.md) as minimal `tor --version` SUCCESS with Tor bootstrap remaining NOT CONFIRMED and public release remaining BLOCKED. That result was summarized as LIMITED CONFIRMED in [private-alpha-tor-launch-minimal-success-record.md](private-alpha-tor-launch-minimal-success-record.md); next gated step is Tor bootstrap readiness planning.

## Public Release Remains Blocked

Public release remains **BLOCKED** / **NOT READY FOR PUBLIC RELEASE**. This document does **not** change the public release decision.

Upstream records: [private-alpha-tor-launch-opt-in-gate-hardening.md](private-alpha-tor-launch-opt-in-gate-hardening.md), [private-alpha-tor-launch-manual-opt-in-attempt.md](private-alpha-tor-launch-manual-opt-in-attempt.md), [private-alpha-tor-launch-manual-opt-in-plan.md](private-alpha-tor-launch-manual-opt-in-plan.md), [private-alpha-tor-launch-readiness-review.md](private-alpha-tor-launch-readiness-review.md), [tor-runtime-private-alpha-live-spawn-execution-implementation.md](tor-runtime-private-alpha-live-spawn-execution-implementation.md), and [tor-runtime.md](tor-runtime.md).

## CI-Safe Check

```sh
./scripts/ltor-prototype.sh private-alpha-tor-launch-gated-live-attempt-check
```

Validated by `./scripts/check-private-alpha-tor-launch-gated-live-attempt.sh` (doc + harness invariant check only; no Tor launch, connect, control port, SOCKS probe, CEF launch, app open, network, signing, notarization, packaging, publishing, downloading, or release actions).
