# L.T.O.R Private-Alpha Tor Launch Live Attempt Record

L.T.O.R is an **experimental Tor-first privacy browser prototype** in **private alpha**. This document honestly records **one human-attended, local-only gated live Tor spawn attempt** using the existing harness. It is **not** a browsing test, **not** a Tor bootstrap proof, **not** a proxy test, **not** a leak test, and **not** public release validation.

**This is not a public release.** **Public release remains not ready.** The app remains **experimental**. **Manual validation required**. It does not guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

**Passing this document's check does not mean Tor works, browsing works, or traffic is routed through Tor.**

## Status: Minimal Live Spawn SUCCESS; Tor Bootstrap NOT CONFIRMED

| Aspect | Finding |
|--------|---------|
| Document type | Live attempt record — **not public release** |
| Recording date | 2026-07-14 |
| Change type | **docs/check-only** record of one human-attended live attempt |
| Live Tor launch performed | **yes** — one gated harness `--manual-live-spawn` run |
| Minimal spawn / `tor --version` | **SUCCESS** |
| Tor bootstrap | **NOT CONFIRMED** |
| Browsing | **NOT CONFIRMED** |
| Control port used | **no** (`control_port_used: false`) |
| SOCKS probed | **no** (`socks_port_probed: false`) |
| CEF app | **NOT LAUNCHED** |
| CEF proxy apply | **NOT PERFORMED** |
| External browsing | **GATED** / fail-closed |
| Data dir cleanup | **yes** — temp dir removed |
| Network/leak/browser tests | **not run** |
| Default live spawn behavior | remains **BLOCKED** without explicit gates |
| CI | remains **no-spawn** |
| Public release | **BLOCKED** |

**Public release remains BLOCKED. Tor bootstrap remains NOT CONFIRMED. No browsing/leak/anonymity claims.**

## Exact Env Vars Used

| Env var | Value used |
|---------|------------|
| `LTOR_RUN_TOR_RUNTIME_TESTS` | `1` |
| `LTOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTE` | `1` |
| `LTOR_PRIVATE_ALPHA_MANUAL_VALIDATION_ACKNOWLEDGED` | `1` |
| `LTOR_TOR_BINARY` | `/Users/larborja/Developer/ltor-local-prereqs/tor/tor/tor` (developer-supplied; executable) |
| `LTOR_TOR_DATA_DIR` | fresh `mktemp -d …/ltor-tor-runtime.XXXXXX` (approved temp marker path; later removed) |
| `LTOR_TOR_SOCKS_HOST` | `127.0.0.1` |
| `LTOR_TOR_SOCKS_PORT` | `9050` |
| `LTOR_TOR_CONTROL_PORT` | **unset** |
| `LTOR_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS` | **unset** |
| `CI` | **unset** |

## Preflight / Plan Dry-Run

Exact plan command:

```sh
./scripts/run-local-tor-demo.sh --manual-live-spawn-plan
```

Plan result: all nine explicit gates reported **OK**. Plan exit `0`. No attempt was performed by the plan mode. Plan reported:

- `live_tor_launch_performed: false`
- `tor_bootstrap_confirmed: false`
- `cef_app_launched: false`
- `cef_proxy_apply_performed: false`
- `external_browsing_unlocked: false`
- `public_release: BLOCKED`

Supporting CI-safe checks also passed before the live run (`check-private-alpha-tor-launch-gated-live-attempt`, gate-hardening, manual-opt-in-attempt/plan, readiness-review, local-tor-env-wire-up `--local-diagnostics`).

## Exact Live Command Used

```sh
./scripts/run-local-tor-demo.sh --manual-live-spawn
```

Ran **exactly once**. Exit code `0`. No password, Keychain, network-permission, or unexpected prompt appeared. CEF was not launched. No browsing occurred.

## Live Attempt Result (Harness Output)

```text
attempted: true
execution_allowed: true
execution_blocked: false
blocked_reason: manual_private_alpha_spawn_performed
message: Private-alpha manual live spawn performed for developer validation only.
binary_executed: true
process_spawned: true
process_id_assigned: true
stdout_streamed: false
stderr_streamed: false
control_port_used: false
control_port_queried: false
socks_port_probed: false
cef_proxy_apply_performed: false
external_browsing_unlocked: false

tor_bootstrap_confirmed: false
cef_app_launched: false
public_release: BLOCKED
```

Interpretation (conservative):

- The harness reached the existing gated implementation only.
- That implementation performed a fixed `Command::new(path).arg("--version")` with null stdin/stdout/stderr.
- This is a **minimal live spawn / version check SUCCESS**.
- It does **not** start the Tor network daemon.
- It does **not** confirm bootstrap, circuit readiness, SOCKS usability, browsing, leak safety, anonymity, or public release readiness.

## Process / Output Evidence

- Harness reported `process_spawned: true` and `process_id_assigned: true`.
- Immediate post-attempt `ps` observed a short-lived child:
  `/Users/larborja/Developer/ltor-local-prereqs/tor/tor/tor --version`
  (PID observed during the attempt window; later absent — process exited on its own).
- Stdio was null by design; no version text was captured (`stdout_streamed: false`, `stderr_streamed: false`).
- No Tor daemon remained running after the attempt.
- No control-port use, SOCKS probe, CEF proxy apply, or browsing unlock was reported.

## Data Dir / Cleanup

- `LTOR_TOR_DATA_DIR` was a fresh temp directory containing the `ltor-tor-runtime` marker.
- Post-attempt inspect (maxdepth 2) showed only the empty temp directory (harness / `tor --version` does not write daemon state into the data dir).
- Cleanup: `rm -rf "${LTOR_TOR_DATA_DIR}"` succeeded.
- Confirmed: `LTOR_TOR_DATA_DIR removed` / path no longer exists.

## What Remains NOT CONFIRMED

| Topic | Status |
|-------|--------|
| Tor works (as a browser network path) | **NOT CONFIRMED** |
| Tor bootstrap | **NOT CONFIRMED** |
| Traffic routed through Tor | **NOT CLAIMED** |
| Browsing readiness | **NOT CONFIRMED** |
| Leak safety | **NOT CONFIRMED** |
| Anonymity | **NOT CLAIMED** |
| Production readiness | **denied** — not production ready |
| Public release | **BLOCKED** |

## What This Branch Did Not Do

- did not launch the CEF app
- did not apply CEF proxy settings live
- did not unlock external browsing
- did not query the Tor control port
- did not probe SOCKS
- did not run DNS/IP/WebRTC/leak tests
- did not fetch resources or connect browser traffic
- did not add live Tor launch to CI
- did not package, sign, notarize, publish, or release
- did not bundle Tor/CEF into git
- did not use Keychain or store secrets
- did not claim anonymity, leak safety, production readiness, or public release readiness

Normal CI remains **CEF-free, Tor-free, network-free, signing-free**. Default behavior without the explicit gates remains **BLOCKED**.

## Follow-Up Branch

Recommended next branch: `feature/private-alpha-tor-launch-minimal-success-record`

Optional subsequent planning branch once the minimal success is recorded: `feature/private-alpha-tor-bootstrap-readiness-plan`.

Do **not** treat this record as bootstrap success, browsing readiness, or public release readiness.

**Downstream:** The minimal success was summarized (docs/check-only) in [private-alpha-tor-launch-minimal-success-record.md](private-alpha-tor-launch-minimal-success-record.md) as LIMITED CONFIRMED for the gated `tor --version` spawn only; Tor bootstrap remains NOT CONFIRMED and public release remains BLOCKED. Next gated step: `feature/private-alpha-tor-bootstrap-readiness-plan`.

**Further downstream:** Bootstrap readiness planning is documented in [private-alpha-tor-bootstrap-readiness-plan.md](private-alpha-tor-bootstrap-readiness-plan.md); Tor bootstrap remains NOT CONFIRMED.

## Public Release Remains Blocked

Public release remains **BLOCKED** / **NOT READY FOR PUBLIC RELEASE**. This document does **not** change the public release decision.

Upstream records: [private-alpha-tor-launch-gated-live-attempt.md](private-alpha-tor-launch-gated-live-attempt.md), [private-alpha-tor-launch-opt-in-gate-hardening.md](private-alpha-tor-launch-opt-in-gate-hardening.md), [private-alpha-tor-launch-manual-opt-in-attempt.md](private-alpha-tor-launch-manual-opt-in-attempt.md), [private-alpha-tor-launch-manual-opt-in-plan.md](private-alpha-tor-launch-manual-opt-in-plan.md), [private-alpha-tor-launch-readiness-review.md](private-alpha-tor-launch-readiness-review.md), [tor-runtime-private-alpha-live-spawn-execution-implementation.md](tor-runtime-private-alpha-live-spawn-execution-implementation.md), and [tor-runtime.md](tor-runtime.md).

## CI-Safe Doc Check

```sh
./scripts/ltor-prototype.sh private-alpha-tor-launch-live-attempt-record-check
```

Validated by `./scripts/check-private-alpha-tor-launch-live-attempt-record.sh` (doc-check only; no Tor launch, connect, control port, SOCKS probe, CEF launch, app open, network, signing, notarization, packaging, publishing, downloading, or release actions).
