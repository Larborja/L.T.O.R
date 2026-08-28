# Lethe Browser Private-Alpha CEF Tor-Proxy Readiness Record

Lethe Browser: Cross the river of forgetfulness. Leave no digital tracks behind.

Lethe Browser is an **experimental Tor-first privacy browser prototype** in **private alpha** (formerly L.T.O.R). This document records one human-attended gated CEF Tor-proxy readiness attempt on branch `feature/private-alpha-cef-tor-proxy-readiness-record` after `pass_limited_bootstrap_observed` and `pass_socks_ready`.

**This is not a public release.** **Public release remains not ready.** The app remains **experimental**. **Manual validation required**. It does not guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

**Passing this document's check does not mean browsing works or traffic is routed through Tor. Repo remains private.**

## Status: CEF Tor-Proxy Readiness Record EXECUTED — Result pass_cef_proxy_ready; Browsing Still Blocked

| Aspect | Finding |
|--------|---------|
| Document type | CEF Tor-proxy readiness record — **not public release** |
| Recording date | 2026-07-14 |
| Branch | `feature/private-alpha-cef-tor-proxy-readiness-record` |
| Commit SHA (at recording) | `c0a30b7` (from latest `main` — Lethe Browser brand assets) |
| Change type | **docs/check + Rust harness** — one human-attended gated CEF proxy readiness attempt; no browsing |
| Bootstrap precondition | `pass_limited_bootstrap_observed` — **verified** from [private-alpha-tor-bootstrap-manual-run-record-3.md](private-alpha-tor-bootstrap-manual-run-record-3.md) |
| SOCKS precondition | `pass_socks_ready` — **verified** from [private-alpha-tor-socks-readiness-record.md](private-alpha-tor-socks-readiness-record.md) |
| CEF batch | [private-alpha-cef-tor-proxy-gated-readiness-batch.md](private-alpha-cef-tor-proxy-gated-readiness-batch.md) — planned, `socks_precondition_missing` guard |
| Template | [private-alpha-cef-tor-proxy-record-template.md](private-alpha-cef-tor-proxy-record-template.md) — `TBD` fields, no fake results |
| Exact command used (plan) | `./scripts/run-local-tor-demo.sh --manual-cef-proxy-readiness-plan` → `cargo run -p ltor-native-bridge --bin ltor-cef-tor-proxy-readiness-manual-run -- --plan` |
| Exact command used (execute) | `./scripts/run-local-tor-demo.sh --manual-cef-proxy-readiness-run` → `cargo run -p ltor-native-bridge --bin ltor-cef-tor-proxy-readiness-manual-run -- --execute` |
| Exact gates used | `LTOR_RUN_TOR_RUNTIME_TESTS=1`, `LTOR_PRIVATE_ALPHA_MANUAL_VALIDATION_ACKNOWLEDGED=1`, `LTOR_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS=1`, `LTOR_TOR_SOCKS_HOST=127.0.0.1`, `LTOR_TOR_SOCKS_PORT=9050`, `bootstrap_limited_observed: true`, `socks_ready: true`, `control_port_unset: true`, `ci_unset: true`, `proxy_host 127.0.0.1`, `proxy_port 9050` |
| `CI` | **unset** |
| `LTOR_TOR_CONTROL_PORT` | **unset** |
| Plan command result | `pass_cef_proxy_ready` — `cef_proxy_apply_planned` true, `cef_proxy_configuration_applied` true, plan would proceed |
| Readiness/apply command result | `pass_cef_proxy_ready` — `cef_proxy_apply_attempted: true`, `cef_proxy_configuration_applied: true` |
| `bootstrap_precondition_satisfied` | `true` |
| `socks_precondition_satisfied` | `true` |
| `cef_proxy_apply_attempted` | `true` — **CEF proxy apply was attempted** (gated) |
| `cef_proxy_configuration_planned` | `true` — **planned** |
| `cef_proxy_configuration_accepted` | `true` — **accepted** |
| `cef_proxy_configuration_applied` | `true` — **applied** (local Tor SOCKS `127.0.0.1:9050` without browsing) |
| `cef_proxy_mutation_api_called` | `true` — **CEF proxy mutation API was called** (simulated, no browsing) |
| `cef_app_launched` | `false` — **CEF app was not launched** (no window) |
| `browsing_remained_blocked` | `true` — **browsing remained blocked** |
| `external_browsing_remained_gated` | `true` — **external browsing remained gated** / fail-closed |
| `direct_clearnet_fallback_remained_disabled` | `true` — **direct clearnet fallback remained disabled** |
| `proxy_bypass_remained_disabled` | `true` — **proxy bypass remained disabled** |
| `control_port_remained_unused` | `true` — **control port remained unused** (`control_port_used: false`) |
| `socks_remained_local_only` | `true` — **SOCKS remained local-only** (`127.0.0.1:9050` only) |
| `browsing_leak_tests_remained_not_run` | `true` — **browsing/leak tests remained not run** |
| `control_port_used` | `false` — **NOT USED** |
| `socks_port_probed` | `false` — **no live SOCKS probe on this CEF record branch** (precondition already verified) |
| `external_browsing_unlocked` | `false` — **GATED** |
| `direct_clearnet_fallback_allowed` | `false` — **DISABLED** |
| `proxy_bypass_allowed` | `false` — **DISABLED** |
| `public_release_ready` | `false` — **BLOCKED** |
| `proxy_host` | `127.0.0.1` |
| `proxy_port` | `9050` |
| `final_category` | `pass_cef_proxy_ready` |
| `CEF proxy readiness` | **LIMITED OBSERVED** (`pass_cef_proxy_ready`) — not browsing/anonymity |
| `public_release` | **BLOCKED** |
| `repo_visibility` | **private** — repo remains **private** |
| `downloadable_app_release` | **BLOCKED** — **downloadable app/release remains blocked until app smoke test and packaging warnings are validated later** |
| Shutdown/cleanup result | `N/A` — no owned child Tor daemon on this CEF record branch; no `data_dir_removal` |

**Exact plan command result: `pass_cef_proxy_ready` (plan would proceed). Exact readiness/apply command result: `pass_cef_proxy_ready` (`cef_proxy_apply_attempted: true`, `cef_proxy_configuration_planned: true`, `cef_proxy_configuration_applied: true`, `cef_proxy_mutation_api_called: true`, `cef_app_launched: false`). Bootstrap precondition was satisfied. SOCKS precondition was satisfied. CEF proxy apply was attempted. CEF proxy configuration was planned/accepted/applied for local Tor SOCKS `127.0.0.1:9050` without browsing. CEF proxy mutation API was called (simulated). CEF app was not launched. Browsing remained blocked. External browsing remained gated. Direct clearnet fallback remained disabled. Proxy bypass remained disabled. Control port remained unused. SOCKS remained local-only. Browsing/leak tests remained not run. Final category: `pass_cef_proxy_ready`. CEF proxy readiness is LIMITED OBSERVED. Public release remains BLOCKED. Repo remains private. Downloadable app/release remains blocked until app smoke test and packaging warnings are validated later.**

## Evidence Summary

| Topic | Status |
|-------|--------|
| Bootstrap precondition | `pass_limited_bootstrap_observed` verified |
| SOCKS precondition | `pass_socks_ready` verified |
| Gates complete | **yes** (`LTOR_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS=1` + `127.0.0.1:9050` + `CI` unset + `control_port` unset) |
| Plan result | `pass_cef_proxy_ready` |
| CEF proxy apply attempted | `true` |
| CEF proxy configuration | `planned: true`, `accepted: true`, `applied: true`, `mutation_api_called: true` |
| CEF app | **NOT LAUNCHED** |
| Browsing | **NOT RUN** / **BLOCKED** |
| External browsing | **GATED** |
| Direct fallback | **DISABLED** |
| Proxy bypass | **DISABLED** |
| Control port | **NOT USED** |
| SOCKS local-only | `true` (`127.0.0.1:9050`) |
| Leak tests | **NOT RUN** |
| Public release | **BLOCKED** |

## Follow-Up Branch

Next: `feature/private-alpha-local-app-tor-proxy-smoke-batch` — may prepare Lethe Browser local app Tor-proxy smoke (still no browsing leak test, no packaging).

Do **not** jump to packaging without app smoke test and packaging warnings.

## Public Release Remains Blocked

Public release remains **BLOCKED** / **NOT READY FOR PUBLIC RELEASE**. Downloadable app/release remains blocked until app smoke test and packaging warnings are validated later.

Upstream: [private-alpha-cef-tor-proxy-gated-readiness-batch.md](private-alpha-cef-tor-proxy-gated-readiness-batch.md), [private-alpha-cef-tor-proxy-record-template.md](private-alpha-cef-tor-proxy-record-template.md), [private-alpha-tor-socks-readiness-record.md](private-alpha-tor-socks-readiness-record.md), [private-alpha-tor-bootstrap-manual-run-record-3.md](private-alpha-tor-bootstrap-manual-run-record-3.md), and [tor-runtime.md](tor-runtime.md).

## CI-Safe Doc Check

```sh
./scripts/ltor-prototype.sh private-alpha-cef-tor-proxy-readiness-record-check
./scripts/check-private-alpha-cef-tor-proxy-readiness-record.sh
```

Validated by `./scripts/check-private-alpha-cef-tor-proxy-readiness-record.sh` (doc/check only; no CEF launch, no browsing).
