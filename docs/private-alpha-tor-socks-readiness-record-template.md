# L.T.O.R Private-Alpha Tor SOCKS Readiness Record — Template

L.T.O.R is an **experimental Tor-first privacy browser prototype** in **private alpha**. This document is a **template** for a later human-attended SOCKS readiness record after limited bootstrap observation. It is **docs/check-only** until a human-attended run on branch `feature/private-alpha-tor-socks-readiness-record` performs a gated local-only SOCKS probe.

**This is not a public release.** **Public release remains not ready.** The app remains **experimental**. **Manual validation required**. It does not guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

**Passing this document's check does not mean SOCKS readiness is confirmed, browsing works, or traffic is routed through Tor. Repo remains private.**

## Status: SOCKS Readiness Record TEMPLATE — NOT YET RUN; SOCKS NOT PROBED

| Aspect | Finding |
|--------|---------|
| Document type | SOCKS readiness record — **template only** — **not public release** |
| Branch | `feature/private-alpha-tor-socks-readiness-record` (future) |
| Template branch | `feature/private-alpha-tor-socks-readiness-batch` |
| Commit SHA | `TBD` (to be filled when record branch executes) |
| Change type | **docs/check-only** — template; no live probe |
| Bootstrap precondition | `pass_limited_bootstrap_observed` required — see [private-alpha-tor-bootstrap-manual-run-record-3-template.md](private-alpha-tor-bootstrap-manual-run-record-3-template.md) and [private-alpha-tor-socks-readiness-batch.md](private-alpha-tor-socks-readiness-batch.md) |
| Previous SOCKS batch | [private-alpha-tor-socks-readiness-batch.md](private-alpha-tor-socks-readiness-batch.md) — planned `127.0.0.1:9050`, no probe |
| Live SOCKS probe on this template branch | **NOT PROBED** — **no live SOCKS probe was performed on this branch** |
| SOCKS readiness | **NOT PROBED** — **SOCKS readiness remains NOT PROBED until the next human-attended record branch** |
| Control port | **NOT USED** |
| CEF app | **NOT LAUNCHED** |
| CEF proxy apply | **NOT PERFORMED** |
| Browsing / leak tests | **NOT RUN** |
| External browsing | **GATED** / fail-closed |
| Public release | **BLOCKED** |
| Repo visibility | **private** — repo remains **private** |
| Downloadable app/release | **BLOCKED** — downloadable app/release remains blocked until SOCKS readiness, CEF proxy, app smoke test, and packaging warnings are validated later |

**No live SOCKS probe was performed on this template branch. SOCKS readiness remains NOT PROBED until the next human-attended record branch. Control port remains NOT USED. CEF app remains NOT LAUNCHED. CEF proxy remains NOT PERFORMED. Browsing/leak tests remain NOT RUN. External browsing remains gated/fail-closed. Public release remains BLOCKED. Repo remains private.**

## Commands To Be Used (When Record Branch Runs)

Plan (CI-safe dry-run; perform first):

```sh
./scripts/run-local-tor-demo.sh --manual-bootstrap-plan
./scripts/ltor-prototype.sh private-alpha-tor-socks-readiness-batch-check
```

Execute (one human-attended gated local-only SOCKS readiness attempt after plan):

```sh
./scripts/run-local-tor-demo.sh --manual-bootstrap-run
# plus gated SOCKS probe via future wrapper (local-only, 127.0.0.1:9050 only, no external network)
```

Fixed Tor daemon shape still:

```sh
$LTOR_TOR_BINARY --DataDirectory "$LTOR_TOR_DATA_DIR" --SocksPort "127.0.0.1:9050"
```

No control-port arg, no shell, no arbitrary args. Future SOCKS probe must be local-only (`127.0.0.1:9050`), bounded timeout, no DNS/HTTP/WebRTC, no external browsing.

## Gates To Be Used (All Must Be Satisfied)

| Gate | Required state |
|------|----------------|
| `LTOR_RUN_TOR_RUNTIME_TESTS` | `1` |
| `LTOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTE` | `1` |
| `LTOR_PRIVATE_ALPHA_MANUAL_VALIDATION_ACKNOWLEDGED` | `1` |
| `LTOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_ATTEMPT` | `1` |
| `LTOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_ENABLE` | `1` |
| `bootstrap_limited_observed` | `true` (`pass_limited_bootstrap_observed` from manual-run-record-3) |
| `LTOR_TOR_BINARY` | developer path; executable; non-bundled |
| `LTOR_TOR_DATA_DIR` | approved temp containing `ltor-tor-runtime` |
| `LTOR_TOR_SOCKS_HOST` | `127.0.0.1` |
| `LTOR_TOR_SOCKS_PORT` | `9050` |
| `LTOR_TOR_CONTROL_PORT` | **unset** |
| `LTOR_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS` | **unset** |
| `CI` | **unset** |
| CEF app | **not launched** |
| External browsing | **locked / fail-closed** |

## Evidence Fields To Record (Fill When Record Branch Executes)

| Field | Value To Record (TBD) | Allowed Values |
|-------|------------------------|----------------|
| UTC window | `TBD` | `2026-07-14T…` |
| `command_used` | `TBD` | `run-local-tor-demo.sh --manual-bootstrap-run` |
| `gates_used` | `TBD` | all 8 gates + `127.0.0.1:9050` |
| `bootstrap_precondition` | `TBD` | `pass_limited_bootstrap_observed` (must be `true` to proceed) |
| `socks_probe_attempted` | `TBD` | `true` / `false` — whether local SOCKS probe was attempted |
| `socks_endpoint_reachable` | `TBD` | `true` / `false` |
| `socks_endpoint` | `TBD` | `127.0.0.1:9050` only |
| `probe_was_local_only` | `TBD` | `true` (must be `true`; no external host) |
| `external_network_avoided` | `TBD` | `true` (must be `true`; no DNS/HTTP/WebRTC) |
| `control_port_remained_unused` | `TBD` | `true` (must be `true`) |
| `cef_remained_unlaunched` | `TBD` | `true` (must be `true`) |
| `cef_proxy_remained_not_performed` | `TBD` | `true` (must be `true`) |
| `browsing_leak_tests_remained_not_run` | `TBD` | `true` (must be `true`) |
| `external_browsing_remained_gated` | `TBD` | `true` (must be `true`) |
| `shutdown_cleanup_result` | `TBD` | `shutdown_ok` / `fail_shutdown` / `TBD` |
| `final_category` | `TBD` | `pass_socks_ready` / `fail_socks_unreachable` / `fail_blocked` / `fail_safety` / `inconclusive_no_output` |

**Do not fill in fake live results on the template branch.** Leave as `TBD` until human-attended record executes.

## Strict Safety (Template Must Preserve)

- Do not launch live Tor in CI/tests/default runtime.
- Do not connect to SOCKS in CI/tests/default runtime.
- Do not enable external browsing.
- Do not add direct clearnet fallback.
- Do not add proxy bypass.
- Do not weaken CEF default-deny policies.
- Do not use/read/write Keychain.
- Do not store secrets/passwords/tokens.
- Do not add custom crypto.
- Do not bundle Tor or CEF.
- Do not add Tor/CEF downloads/installers.
- Do not package, sign, notarize, publish, release, or change GitHub visibility.
- Keep public release blocked.
- Keep repo private.
- Do not query Tor control port.
- Do not probe SOCKS on this template branch.
- Do not open sockets on this template branch.

## Next-Run Checklist

Before the human-attended SOCKS record run, confirm:

```sh
./scripts/check-private-alpha-tor-socks-readiness-batch.sh
./scripts/check-private-alpha-tor-socks-readiness-record-template.sh
./scripts/check-private-alpha-tor-bootstrap-manual-run-record-3.sh
./scripts/check-private-alpha-tor-bootstrap-manual-run-record-3-template.sh
./scripts/run-local-tor-demo.sh --manual-bootstrap-plan
```

All must be `OK`/`CI-safe` and bootstrap precondition `pass_limited_bootstrap_observed` must be verified. Do **not** probe SOCKS on the template branch.

## Follow-Up Branch

- `feature/private-alpha-tor-socks-readiness-record` — perform one human-attended gated local-only SOCKS readiness record after verifying bootstrap precondition.

After SOCKS readiness is `pass_socks_ready`, continue toward:

- `feature/cef-tor-proxy-gated-readiness-batch`
- `feature/private-alpha-local-app-tor-proxy-smoke-batch`
- `feature/private-alpha-standalone-packaging-warning-batch`

The goal is a downloadable private-alpha browser with clear warnings, then open source.

## Public Release Remains Blocked

Public release remains **BLOCKED** / **NOT READY FOR PUBLIC RELEASE**. Downloadable app/release remains blocked until SOCKS readiness, CEF proxy, app smoke test, and packaging warnings are validated later.

Upstream: [private-alpha-tor-socks-readiness-batch.md](private-alpha-tor-socks-readiness-batch.md), [private-alpha-tor-bootstrap-manual-run-record-3-template.md](private-alpha-tor-bootstrap-manual-run-record-3-template.md), [private-alpha-tor-bootstrap-observation-batch.md](private-alpha-tor-bootstrap-observation-batch.md), and [tor-runtime.md](tor-runtime.md).

## CI-Safe Doc Check

```sh
./scripts/ltor-prototype.sh private-alpha-tor-socks-readiness-record-template-check
./scripts/check-private-alpha-tor-socks-readiness-record-template.sh
```

Validated by `./scripts/check-private-alpha-tor-socks-readiness-record-template.sh` (doc/check only; no SOCKS probe, no network).
