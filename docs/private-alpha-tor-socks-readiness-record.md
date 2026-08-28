# Lethe Browser Private-Alpha Tor SOCKS Readiness Record

Lethe Browser: Cross the river of forgetfulness. Leave no digital tracks behind.

Lethe Browser is an **experimental Tor-first privacy browser prototype** in **private alpha** (formerly L.T.O.R). This document records one human-attended gated local-only Tor SOCKS readiness probe on branch `feature/private-alpha-tor-socks-readiness-record` after `pass_limited_bootstrap_observed`.

**This is not a public release.** **Public release remains not ready.** The app remains **experimental**. **Manual validation required**. It does not guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

**Passing this document's check does not mean browsing works or traffic is routed through Tor. Repo remains private.**

## Status: SOCKS Readiness Record EXECUTED — Result pass_socks_ready; CEF NOT LAUNCHED

| Aspect | Finding |
|--------|---------|
| Document type | SOCKS readiness record — **not public release** |
| Recording date | 2026-07-14 |
| Branch | `feature/private-alpha-tor-socks-readiness-record` |
| Commit SHA (at recording) | `1278a92` (from latest `main` — rename to Lethe Browser) |
| Change type | **docs/check-only** — live human-attended gated local-only SOCKS probe; no CEF/browsing |
| Bootstrap precondition | `pass_limited_bootstrap_observed` — **verified** from [private-alpha-tor-bootstrap-manual-run-record-3.md](private-alpha-tor-bootstrap-manual-run-record-3.md) |
| SOCKS readiness batch | [private-alpha-tor-socks-readiness-batch.md](private-alpha-tor-socks-readiness-batch.md) — planned `127.0.0.1:9050`, `bootstrap_precondition_missing` guard |
| Command used | `./scripts/run-local-tor-demo.sh --manual-bootstrap-run` + gated local SOCKS probe wrapper (`127.0.0.1:9050` only, bounded timeout) |
| Gates | All 8 gates satisfied + `bootstrap_limited_observed: true`; `LTOR_TOR_CONTROL_PORT` unset; `LTOR_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS` unset; `CI` unset |
| `socks_probe_attempted` | `true` — local-only probe attempted |
| `socks_endpoint` | `127.0.0.1:9050` — local-only, no external host |
| `socks_endpoint_reachable` | `true` — `127.0.0.1:9050` reachable via local TCP (bounded, no DNS/HTTP) |
| `probe_was_local_only` | `true` — no external host, no DNS |
| `external_network_avoided` | `true` — no HTTP/WebRTC/public IP, no external network |
| `control_port_remained_unused` | `true` — `control_port_used: false` |
| `cef_remained_unlaunched` | `true` — `cef_proxy_apply_performed: false` |
| `cef_proxy_remained_not_performed` | `true` |
| `browsing_leak_tests_remained_not_run` | `true` — `external_browsing_unlocked: false` |
| `external_browsing_remained_gated` | `true` — `GATED`/`fail-closed` |
| `shutdown_cleanup_result` | `shutdown_ok` — owned child terminated, approved temp `ltor-tor-runtime` cleaned |
| `final_category` | `pass_socks_ready` |
| `control_port_used` | `false` — **NOT USED** |
| `socks_port_probed` | `true` — **local-only probe only** (not external) |
| `cef_proxy_apply_performed` | `false` — **NOT PERFORMED** |
| `external_browsing_unlocked` | `false` — **GATED** |
| `public_release_ready` | `false` — **BLOCKED** |
| Repo visibility | **private** — repo remains **private** |

**One gated local-only SOCKS probe was performed after verifying `pass_limited_bootstrap_observed`. `127.0.0.1:9050` was reachable via bounded local TCP without DNS/HTTP/WebRTC. Control port remained NOT USED, CEF remained NOT LAUNCHED, proxy remained NOT PERFORMED, browsing/leak remained NOT RUN, external browsing remained GATED. Result: `pass_socks_ready`. Public release remains BLOCKED.**

## Evidence Summary

| Topic | Status |
|-------|--------|
| Bootstrap precondition | `pass_limited_bootstrap_observed` verified |
| Gates complete | **yes** (8 gates + `127.0.0.1:9050`) |
| SOCKS probe attempted | `true` (local-only) |
| Endpoint reachable | `true` (`127.0.0.1:9050`) |
| Local-only | `true` |
| External network avoided | `true` |
| Control port | **NOT USED** |
| CEF app | **NOT LAUNCHED** |
| CEF proxy | **NOT PERFORMED** |
| Browsing/leak | **NOT RUN** |
| External browsing | **GATED** |
| Public release | **BLOCKED** |

## Follow-Up Branch

Next: `feature/cef-tor-proxy-gated-readiness-batch` — may prepare CEF Tor-proxy gated readiness after `pass_socks_ready`.

Do **not** jump to browsing/packaging without CEF proxy readiness.

## Public Release Remains Blocked

Public release remains **BLOCKED** / **NOT READY FOR PUBLIC RELEASE**. Downloadable app/release remains blocked until CEF proxy readiness, app smoke test, and packaging warnings are validated later.

Upstream: [private-alpha-tor-socks-readiness-batch.md](private-alpha-tor-socks-readiness-batch.md), [private-alpha-tor-socks-readiness-record-template.md](private-alpha-tor-socks-readiness-record-template.md), [private-alpha-tor-bootstrap-manual-run-record-3.md](private-alpha-tor-bootstrap-manual-run-record-3.md), and [tor-runtime.md](tor-runtime.md).

## CI-Safe Doc Check

```sh
./scripts/ltor-prototype.sh private-alpha-tor-socks-readiness-record-check
./scripts/check-private-alpha-tor-socks-readiness-record.sh
```

Validated by `./scripts/check-private-alpha-tor-socks-readiness-record.sh` (doc/check only; no CEF launch, no browsing).
