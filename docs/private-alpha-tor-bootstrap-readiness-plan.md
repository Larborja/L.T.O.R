# L.T.O.R Private-Alpha Tor Bootstrap Readiness Plan

L.T.O.R is an **experimental Tor-first privacy browser prototype** in **private alpha**. This document is a **conservative readiness plan** for the next gated step after the minimal live Tor spawn success. It is **docs/check-only**. It does **not** launch Tor, start a Tor network daemon, connect to Tor, query the control port, probe SOCKS, apply CEF proxy settings, launch the CEF app, unlock browsing, or run DNS/IP/WebRTC/leak tests.

**This is not a public release.** **Public release remains not ready.** The app remains **experimental**. **Manual validation required**. It does not guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

**Passing this plan's check does not mean Tor bootstrap works, browsing works, or traffic is routed through Tor.**

## Status: Bootstrap Readiness PLAN Only; Bootstrap NOT CONFIRMED

| Aspect | Finding |
|--------|---------|
| Document type | Tor bootstrap readiness plan — **not public release** |
| Recording date | 2026-07-14 |
| Change type | **docs/check-only** — no Rust/runtime code changed; no live Tor |
| Minimal Tor spawn | **LIMITED CONFIRMED** (upstream `tor --version` only) |
| Tor bootstrap | **NOT CONFIRMED** |
| Tor daemon lifecycle | **NOT CONFIRMED** |
| Tor SOCKS readiness | **NOT CONFIRMED** |
| Tor control port | **NOT USED** |
| CEF app | **NOT LAUNCHED** |
| CEF proxy apply | **NOT PERFORMED** |
| External browsing | **GATED** / fail-closed |
| Public release | **BLOCKED** |

**Tor bootstrap remains NOT CONFIRMED. Public release remains BLOCKED. This branch does not attempt bootstrap.**

## Upstream Context (Already Confirmed Narrowly)

From [private-alpha-tor-launch-minimal-success-record.md](private-alpha-tor-launch-minimal-success-record.md) and [private-alpha-tor-launch-live-attempt-record.md](private-alpha-tor-launch-live-attempt-record.md):

- One human-attended gated `./scripts/run-local-tor-demo.sh --manual-live-spawn` succeeded.
- Success scope: fixed `tor --version` process spawn only (`process_spawned: true`, `process_id_assigned: true`).
- Child exited on its own; no Tor network daemon remained.
- Control port NOT USED; SOCKS NOT PROBED; CEF app NOT LAUNCHED; CEF proxy apply NOT PERFORMED; browsing GATED; data-dir cleanup succeeded.

The current gated spawn implementation (`attempt_private_alpha_live_spawn_execution_implementation`) deliberately uses only `Command::new(path).arg("--version")` with null stdio. That path **cannot** observe bootstrap.

## What “Bootstrap Readiness” Means (Private Alpha)

For private alpha, **bootstrap readiness** means all of the following, and nothing more:

1. An explicit, local-only, human-attended gated command starts a **developer-supplied Tor network process** (not merely `--version`).
2. The process remains running long enough to emit **sanitized** bootstrap progress evidence (for example a sanitized `Bootstrapped N%` summary derived from bounded process output).
3. Bootstrap evidence is recorded **honestly** (complete / incomplete / inconclusive), without equating it to browsing readiness.
4. A **repo-supported shutdown path** stops the process cleanly.
5. The approved temp data directory cleanup outcome is recorded.
6. CEF app stays **NOT LAUNCHED**; CEF proxy apply stays **NOT PERFORMED**; external browsing stays **GATED**; control port stays **NOT USED** unless a separate later review unblocks it; SOCKS is **NOT PROBED** in the first bootstrap attempt branch unless a later review explicitly adds a non-connect presence check.
7. Public release remains **BLOCKED**.

### What Bootstrap Readiness Explicitly Does Not Mean

- does not mean Tor browsing works
- does not mean traffic is routed through Tor for the browser
- does not mean SOCKS is verified usable for browsing
- does not mean CEF proxy may be applied
- does not mean external browsing may unlock
- does not mean leak safety, anonymity, production readiness, or public release readiness

## Safest Next Tor Runtime Step After Minimal Spawn

Recommended order:

1. **Daemon lifecycle scaffold (required first)** — because `--version` cannot bootstrap:
   - fixed, non-shell spawn of developer Tor with approved DataDirectory + loopback SocksPort only
   - null or bounded stdout/stderr capture (sanitized summaries; no raw secret/path exposure)
   - process handle retention for shutdown
   - explicit local-only shutdown/cleanup
   - control port **unset/disabled by default**
   - no SOCKS connect/probe in the scaffold itself
   - no CEF / proxy / browsing
2. **Manual attempt plan** — human-attended command sequence, evidence template, pass/fail/stop criteria using the lifecycle scaffold.
3. **One human-attended bootstrap attempt** — later, outside CI, only after the plan and lifecycle scaffold exist.

Existing diagnostics-only scaffolds (`docs/tor-runtime-private-alpha-live-bootstrap-readiness.md`, output capture / process-handle / shutdown-cleanup docs) inform the design but **do not** substitute for a safe daemon lifecycle harness after the minimal `--version` success.

## How Bootstrap Should Be Observed (Decision)

| Observation channel | Decision for first bootstrap attempt |
|---------------------|--------------------------------------|
| Tor process output only (sanitized bounded capture) | **PRIMARY** — preferred evidence source |
| Temporary approved data directory (`ltor-tor-runtime` marker) | **REQUIRED** for Tor DataDirectory; inspect for unexpected leftover state after cleanup |
| SOCKS listener presence after bootstrap | **DEFERRED** — not required for first bootstrap readiness claim; if ever added later, must be a non-connect local presence check under a separate review and must not imply browsing readiness |
| Control port | **DISABLED BY DEFAULT** (`LTOR_TOR_CONTROL_PORT` unset); any use requires a separate later control-port review branch |
| CEF / proxy / browsing | **OUT OF SCOPE** for bootstrap readiness |

## Future Bootstrap Attempt Gates (Proposed)

All required for a future human-attended bootstrap attempt:

| Gate | Required state |
|------|----------------|
| `LTOR_RUN_TOR_RUNTIME_TESTS` | `1` |
| `LTOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTE` | `1` |
| `LTOR_PRIVATE_ALPHA_MANUAL_VALIDATION_ACKNOWLEDGED` | `1` |
| `LTOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_ATTEMPT` | `1` (new explicit bootstrap gate; default unset/blocked) |
| `LTOR_TOR_BINARY` | set, existing, executable, developer-supplied, not bundled |
| `LTOR_TOR_DATA_DIR` | approved temp path containing `ltor-tor-runtime` |
| `LTOR_TOR_SOCKS_HOST` | `127.0.0.1` |
| `LTOR_TOR_SOCKS_PORT` | `9050` |
| `LTOR_TOR_CONTROL_PORT` | **unset** unless separately reviewed |
| `LTOR_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS` | **unset** |
| CEF app | **not launched** |
| External browsing | **locked / fail-closed** |
| CI | **must refuse**; never part of `check-all.sh` |
| Build | non-test build for any real spawn body (`#[cfg(not(test))]` preserved) |

## Future Success Evidence (Proposed)

A future bootstrap attempt record may claim **bootstrap readiness LIMITED CONFIRMED** only if all are true and recorded honestly:

- exact gated command used (local-only; printed warnings)
- Tor network process started (not merely `--version`) and remained running long enough for observation
- sanitized bootstrap progress/status observed (complete vs incomplete vs inconclusive)
- Tor shutdown requested through a safe repo-supported path
- process exits
- data directory cleanup outcome recorded (success or failure)
- control port remained unused (unless a separate reviewed path says otherwise)
- SOCKS not probed (for the first attempt branch)
- CEF app NOT LAUNCHED
- CEF proxy apply NOT PERFORMED
- external browsing remained GATED
- no network/leak/browser tests run
- public release remains BLOCKED

Incomplete bootstrap (process started, progress observed but not complete) must be recorded as **NOT CONFIRMED** or **INCONCLUSIVE**, never as success.

## Pass / Fail / Stop Criteria

### Pass (future attempt only)

- all gates set
- daemon start + sanitized bootstrap evidence recorded as complete
- clean shutdown + recorded cleanup
- no CEF/proxy/browsing/control-port/SOCKS-probe side effects

### Fail / Stop Immediately

- missing or non-executable Tor binary
- unexpected password, Keychain, or OS network-permission prompt
- control port required unexpectedly
- Tor starts but cannot be shut down cleanly
- data directory cleanup fails
- CEF proxy apply or browsing unlock occurs unexpectedly
- any request to browse, test IP, or check leaks
- any CI path attempts live Tor
- any overclaim appears in docs/logs (bootstrap claimed when evidence incomplete; anonymity/leak/production/public-release claims)

## Logs / Evidence Required In A Future Branch

- preflight gate dump (paths redacted to basename)
- exact command line(s) used by the harness (no secrets)
- process start timestamp / PID evidence
- sanitized bootstrap progress summaries only (no raw private paths/secrets)
- shutdown method used and exit observation
- data-dir inspect + cleanup result
- explicit negatives: `control_port_used`, `socks_port_probed`, `cef_app_launched`, `cef_proxy_apply_performed`, `external_browsing_unlocked`, `public_release`

## Cleanup / Shutdown Requirements

- prefer a repo-supported shutdown path over ad-hoc `kill`
- record whether shutdown succeeded
- remove the approved temp data directory when safe
- if shutdown or cleanup fails: stop, record failure, recommend a dedicated shutdown/cleanup fix branch; do not proceed to proxy/browsing

## What Must Remain Blocked

Even after a future bootstrap success record:

- default/CI Tor spawn remains blocked without explicit gates
- CEF app launch for Tor-only validation remains out of scope unless a later branch deliberately reviews it
- CEF proxy apply remains NOT PERFORMED until a separate gated readiness review
- external browsing remains GATED / fail-closed
- control port remains NOT USED by default
- network/DNS/IP/WebRTC/leak tests remain out of scope
- public release remains BLOCKED

## What This Plan Does Not Do

- does not launch Tor or start a Tor daemon
- does not connect to Tor, query the control port, or probe SOCKS
- does not apply CEF proxy settings or launch the CEF app
- does not unlock external browsing
- does not run DNS/IP/WebRTC/leak tests or fetch resources
- does not add live Tor bootstrap to CI
- does not claim anonymity, leak safety, browsing readiness, production readiness, or public release readiness

Normal CI remains **CEF-free, Tor-free, network-free, signing-free**.

## Follow-Up Branch

Recommended next branch: `feature/private-alpha-tor-daemon-lifecycle-scaffold`

Rationale: the current gated live path only performs `tor --version`. Bootstrap observation requires a daemon lifecycle harness (start with approved DataDirectory + loopback SocksPort, bounded sanitized output, handle retention, shutdown, cleanup) before a safe human-attended bootstrap attempt.

After the lifecycle scaffold exists, use `feature/private-alpha-tor-bootstrap-manual-attempt-plan` to turn this readiness plan into an attended attempt runbook, then a later attempt-record branch.

**Downstream:** The daemon lifecycle scaffold was added in [private-alpha-tor-daemon-lifecycle-scaffold.md](private-alpha-tor-daemon-lifecycle-scaffold.md) (planning-only; daemon start blocked). Next: `feature/private-alpha-tor-bootstrap-manual-attempt-plan`.

**Further downstream:** The bootstrap manual attempt plan is documented in [private-alpha-tor-bootstrap-manual-attempt-plan.md](private-alpha-tor-bootstrap-manual-attempt-plan.md) (PLANNED / NOT PERFORMED). The output-capture scaffold is in [private-alpha-tor-bootstrap-output-capture-scaffold.md](private-alpha-tor-bootstrap-output-capture-scaffold.md) (SCAFFOLDED / NOT LIVE ACTIVE). The shutdown/cleanup scaffold is in [private-alpha-tor-daemon-shutdown-cleanup-scaffold.md](private-alpha-tor-daemon-shutdown-cleanup-scaffold.md) (SCAFFOLDED / NOT LIVE ACTIVE). The bootstrap attempt harness scaffold is in [private-alpha-tor-bootstrap-attempt-harness-scaffold.md](private-alpha-tor-bootstrap-attempt-harness-scaffold.md) (SCAFFOLDED / LIVE BLOCKED). The harness manual run plan is in [private-alpha-tor-bootstrap-harness-manual-run-plan.md](private-alpha-tor-bootstrap-harness-manual-run-plan.md) (PLANNED / NOT PERFORMED). The live-enable scaffold is in [private-alpha-tor-bootstrap-live-enable-scaffold.md](private-alpha-tor-bootstrap-live-enable-scaffold.md) (SCAFFOLDED / NOT EXECUTED).

## Public Release Remains Blocked

Public release remains **BLOCKED** / **NOT READY FOR PUBLIC RELEASE**. This document does **not** change the public release decision.

Upstream records: [private-alpha-tor-launch-minimal-success-record.md](private-alpha-tor-launch-minimal-success-record.md), [private-alpha-tor-launch-live-attempt-record.md](private-alpha-tor-launch-live-attempt-record.md), [private-alpha-tor-launch-gated-live-attempt.md](private-alpha-tor-launch-gated-live-attempt.md), [tor-runtime-private-alpha-live-spawn-execution-implementation.md](tor-runtime-private-alpha-live-spawn-execution-implementation.md), [tor-runtime-private-alpha-live-bootstrap-readiness.md](tor-runtime-private-alpha-live-bootstrap-readiness.md), [tor-runtime.md](tor-runtime.md), and [cef-enforcement-plan.md](cef-enforcement-plan.md).

## CI-Safe Doc Check

```sh
./scripts/ltor-prototype.sh private-alpha-tor-bootstrap-readiness-plan-check
```

Validated by `./scripts/check-private-alpha-tor-bootstrap-readiness-plan.sh` (doc-check only; no Tor launch, connect, control port, SOCKS probe, CEF launch, app open, network, signing, notarization, packaging, publishing, downloading, or release actions).
