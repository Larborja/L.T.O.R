# L.T.O.R Private-Alpha Tor Launch Minimal Success Record

L.T.O.R is an **experimental Tor-first privacy browser prototype** in **private alpha**. This document is a **conservative success summary** of the one human-attended gated live Tor spawn attempt recorded upstream. It is **docs/check-only**. It does **not** launch Tor, launch the CEF app, apply CEF proxy settings, unlock browsing, probe SOCKS, query the control port, or run network/leak tests.

**This is not a public release.** **Public release remains not ready.** The app remains **experimental**. **Manual validation required**. It does not guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

**Passing this document's check does not mean Tor bootstrap works, browsing works, or traffic is routed through Tor.**

## Status: Minimal Gated Live Spawn LIMITED CONFIRMED; Bootstrap NOT CONFIRMED

| Aspect | Finding |
|--------|---------|
| Document type | Minimal success summary — **not public release** |
| Recording date | 2026-07-14 |
| Change type | **docs/check-only** — no Rust or runtime code changed; no second live launch |
| Minimal gated live spawn | **LIMITED CONFIRMED** (SUCCESS for fixed `tor --version` only) |
| What the success covers | Process spawn of developer-supplied Tor binary with fixed `--version` arg; short-lived child exited |
| Tor bootstrap | **NOT CONFIRMED** |
| Tor SOCKS readiness | **NOT CONFIRMED** |
| Tor control port | **NOT USED** |
| SOCKS probed | **NOT PROBED** |
| CEF app | **NOT LAUNCHED** |
| CEF proxy apply | **NOT PERFORMED** |
| External browsing | **GATED** / fail-closed |
| Network/leak/browser tests | **NOT RUN** |
| Default live spawn without gates | remains **BLOCKED** |
| CI | remains **no-spawn** |
| Public release | **BLOCKED** |

**Tor launch is LIMITED CONFIRMED only for the minimal gated `tor --version` spawn check. Tor bootstrap remains NOT CONFIRMED. Public release remains BLOCKED.**

## Upstream Evidence (Single Attempt)

Recorded in [private-alpha-tor-launch-live-attempt-record.md](private-alpha-tor-launch-live-attempt-record.md):

- Exact live command: `./scripts/run-local-tor-demo.sh --manual-live-spawn` (exactly once; exit `0`)
- Exact plan command first: `./scripts/run-local-tor-demo.sh --manual-live-spawn-plan` (all gates OK)
- Harness delegated only to `attempt_private_alpha_live_spawn_execution_implementation(...)`
- Fixed command shape: `tor --version` with null stdin/stdout/stderr
- Harness reported: `process_spawned: true`, `process_id_assigned: true`, `binary_executed: true`, `execution_allowed: true`, `execution_blocked: false`, `blocked_reason: manual_private_alpha_spawn_performed`
- Short-lived `…/tor --version` child observed then exited on its own
- No Tor network daemon remained
- Temp `LTOR_TOR_DATA_DIR` (approved `ltor-tor-runtime` marker path) removed after the attempt

This branch does **not** re-run that attempt.

## What Was Confirmed (Narrow)

| Claim | Status |
|-------|--------|
| Explicit env gates can unlock one local-only harness execute | confirmed by upstream attempt |
| Gated implementation can spawn developer-supplied Tor for fixed `--version` | **LIMITED CONFIRMED** |
| Process ID was assigned for that short-lived child | confirmed by harness (`process_id_assigned: true`) |
| Control port remained unused during the attempt | confirmed (`control_port_used: false`) |
| SOCKS was not probed during the attempt | confirmed (`socks_port_probed: false`) |
| CEF proxy apply was not performed | confirmed (`cef_proxy_apply_performed: false`) |
| External browsing stayed locked | confirmed (`external_browsing_unlocked: false`) |
| Data dir cleanup succeeded | confirmed upstream |

## What Remains Unconfirmed

| Topic | Status |
|-------|--------|
| Tor bootstrap / circuit readiness | **NOT CONFIRMED** |
| Tor SOCKS endpoint usable for browsing | **NOT CONFIRMED** |
| Tor network daemon start / supervise / shutdown lifecycle | **NOT CONFIRMED** |
| Traffic routed through Tor | **NOT CLAIMED** |
| Browsing readiness | **NOT CONFIRMED** |
| Leak safety | **NOT CONFIRMED** |
| Anonymity | **NOT CLAIMED** |
| Production readiness | **denied** — not production ready |
| Public release | **BLOCKED** |

## What This Branch Does Not Do

- does not launch Tor or re-run `--manual-live-spawn`
- does not launch the CEF app
- does not apply CEF proxy settings live
- does not unlock external browsing
- does not query the Tor control port
- does not probe SOCKS
- does not run DNS/IP/WebRTC/leak tests
- does not fetch resources or browse anywhere
- does not weaken default gates or add live Tor launch to CI
- does not claim bootstrap, browsing, leak safety, anonymity, production readiness, or public release readiness

Normal CI remains **CEF-free, Tor-free, network-free, signing-free**.

## Next Gated Step

The next work must be **Tor bootstrap readiness planning**, not browsing, proxy apply, or leak validation.

Recommended next branch: `feature/private-alpha-tor-bootstrap-readiness-plan`

That planning branch should:

- define what bootstrap evidence would mean (and what it would not mean),
- keep default/CI no-spawn behavior,
- require explicit local-only human-attended gates,
- refuse control-port use unless separately reviewed,
- refuse CEF proxy apply and external browsing unlock,
- keep public release **BLOCKED**.

Do **not** jump to browsing smoke tests, proxy apply, or network leak validation from this minimal success alone.

**Downstream:** The bootstrap readiness plan was added (docs/check-only) in [private-alpha-tor-bootstrap-readiness-plan.md](private-alpha-tor-bootstrap-readiness-plan.md). Tor bootstrap remains NOT CONFIRMED; next recommended implementation step is `feature/private-alpha-tor-daemon-lifecycle-scaffold` before a manual bootstrap attempt plan.

**Further downstream:** The daemon lifecycle scaffold is documented in [private-alpha-tor-daemon-lifecycle-scaffold.md](private-alpha-tor-daemon-lifecycle-scaffold.md) (planning-only; NOT LIVE CONFIRMED). The bootstrap manual attempt plan is in [private-alpha-tor-bootstrap-manual-attempt-plan.md](private-alpha-tor-bootstrap-manual-attempt-plan.md) (PLANNED / NOT PERFORMED).

## Public Release Remains Blocked

Public release remains **BLOCKED** / **NOT READY FOR PUBLIC RELEASE**. This document does **not** change the public release decision.

Upstream records: [private-alpha-tor-launch-live-attempt-record.md](private-alpha-tor-launch-live-attempt-record.md), [private-alpha-tor-launch-gated-live-attempt.md](private-alpha-tor-launch-gated-live-attempt.md), [private-alpha-tor-launch-opt-in-gate-hardening.md](private-alpha-tor-launch-opt-in-gate-hardening.md), [private-alpha-tor-launch-manual-opt-in-plan.md](private-alpha-tor-launch-manual-opt-in-plan.md), [private-alpha-tor-launch-readiness-review.md](private-alpha-tor-launch-readiness-review.md), [tor-runtime-private-alpha-live-spawn-execution-implementation.md](tor-runtime-private-alpha-live-spawn-execution-implementation.md), and [tor-runtime.md](tor-runtime.md).

## CI-Safe Doc Check

```sh
./scripts/ltor-prototype.sh private-alpha-tor-launch-minimal-success-record-check
```

Validated by `./scripts/check-private-alpha-tor-launch-minimal-success-record.sh` (doc-check only; no Tor launch, connect, control port, SOCKS probe, CEF launch, app open, network, signing, notarization, packaging, publishing, downloading, or release actions).
