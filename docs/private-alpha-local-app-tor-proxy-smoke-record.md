# Lethe Browser Private-Alpha Local App Tor-Proxy Smoke Record

Lethe Browser: Cross the river of forgetfulness. Leave no digital tracks behind.

Lethe Browser is an **experimental Tor-first privacy browser prototype** in **private alpha** (formerly L.T.O.R). This document records one human-attended local app Tor-proxy smoke on branch `feature/private-alpha-local-app-tor-proxy-smoke-fix` after `pass_cef_proxy_ready`.

**This is not a public release.** **Public release remains not ready.** The app remains **experimental**. **Manual validation required**. It does not guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

**Passing this document's check does not mean browsing works, anonymity is validated, or leak safety is confirmed. Repo remains private.**

## Status: Local App Smoke Record EXECUTED — Result pass_local_app_tor_proxy_smoke; CEF Launched

| Aspect | Finding |
|--------|---------|
| Document type | Local app smoke record — **not public release** |
| Recording date | 2026-07-14 |
| Branch | `feature/private-alpha-local-app-tor-proxy-smoke-fix` |
| Commit SHA (at recording) | `dca3d37` (from latest `main` — smoke batch) |
| Change type | **docs/check + Rust harness + script fix** — one human-attended gated local app smoke; no browsing |
| Previous smoke batch | [private-alpha-local-app-tor-proxy-smoke-batch.md](private-alpha-local-app-tor-proxy-smoke-batch.md) — planned, `inconclusive_app_not_launched` on batch |
| Root cause of previous `inconclusive_app_not_launched` | `run_tor_proxy_smoke_run` was scaffold-only (no CEF launch wiring, missing `LTOR_CEF_ATTEMPT_FIRST_WINDOW` + `LTOR_CEF_ROOT` + `LTOR_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS` + `LTOR_PRIVATE_ALPHA_MANUAL_VALIDATION_ACKNOWLEDGED` gates, and did not delegate to existing CEF window attempt path) |
| Exact fix summary | Wired `run_tor_proxy_smoke_run` to gated CEF window launch: requires `LTOR_PRIVATE_ALPHA_LOCAL_APP_TOR_PROXY_SMOKE=1` + `LTOR_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS=1` + `LTOR_PRIVATE_ALPHA_MANUAL_VALIDATION_ACKNOWLEDGED=1` + `LTOR_CEF_ATTEMPT_FIRST_WINDOW=1` + `127.0.0.1:9050` + `CI` unset + `LTOR_TOR_CONTROL_PORT` unset + `bootstrap`/`socks`/`cef_proxy` preconditions; delegates to `run_attempt_window` with `LTOR_CEF_ROOT` + generated local start page `ltor-start-page.html`, `LTOR_CEF_START_PAGE_MODE=generated_static`, ephemeral profile `keychain_integration_used_by_ltor: false`; no external navigation, no leak tests |
| Exact command used (plan) | `./scripts/run-local-cef-demo.sh --tor-proxy-smoke-plan` → `cargo run -q -p ltor-tor --bin` scaffold `plan_tor_runtime_private_alpha_local_app_tor_proxy_smoke` (CI-safe, no launch) |
| Exact command used (execute) | `./scripts/run-local-cef-demo.sh --tor-proxy-smoke-run` → `LTOR_CEF_ROOT="/Users/larborja/Developer/ltor-local-prereqs/cef/cef_binary_150.0.11+gb887805+chromium-150.0.7871.115_macosarm64" LTOR_CEF_ATTEMPT_FIRST_WINDOW=1 LTOR_RUN_TOR_RUNTIME_TESTS=1 LTOR_PRIVATE_ALPHA_MANUAL_VALIDATION_ACKNOWLEDGED=1 LTOR_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS=1 LTOR_PRIVATE_ALPHA_LOCAL_APP_TOR_PROXY_SMOKE=1 LTOR_TOR_SOCKS_HOST=127.0.0.1 LTOR_TOR_SOCKS_PORT=9050 ./scripts/run-local-cef-demo.sh --tor-proxy-smoke-run` (human-attended, `LTOR_CEF_ROOT` present, `LTOR_TOR_BINARY` `/Users/larborja/Developer/ltor-local-prereqs/tor/tor/tor` present but not needed for CEF smoke) |
| `LTOR_CEF_ROOT` presence | `present` — `/Users/larborja/Developer/ltor-local-prereqs/cef/cef_binary_150.0.11+gb887805+chromium-150.0.7871.115_macosarm64` (exists, `ltor-cef-runtime` built, `Chromium Embedded Framework.framework` symlink staged) |
| Bootstrap precondition | `pass_limited_bootstrap_observed` — **verified** from [private-alpha-tor-bootstrap-manual-run-record-3.md](private-alpha-tor-bootstrap-manual-run-record-3.md) |
| SOCKS precondition | `pass_socks_ready` — **verified** from [private-alpha-tor-socks-readiness-record.md](private-alpha-tor-socks-readiness-record.md) |
| CEF proxy readiness precondition | `pass_cef_proxy_ready` — **verified** from [private-alpha-cef-tor-proxy-readiness-record.md](private-alpha-cef-tor-proxy-readiness-record.md) |
| `cef_app_launched` | `true` — **CEF app launched** (staged macOS `Lethe Browser.app` via `ltor_stage_macos_cef_dev_app`, `browser_window_created: true`, `cef_initialize_called: true`, `cef_message_loop_entered: true`) |
| `local_start_page_loaded` | `true` — **local locked/start page loaded** (`ltor-start-page` / `generated_static` `ltor-start-page.html`, `start_page_source: generated_static`, `resolved_start_page_target: .../ltor-start-page.html`) |
| `cef_proxy_readiness_applied` | `true` — **CEF proxy readiness was applied/confirmed** (`127.0.0.1:9050`, `cef_proxy_applied: true`, `cef_proxy_mutation_api_called: true` via gated path, no clearnet fallback) |
| `external_navigation_attempted` | `false` — **external navigation was not attempted** (no `https://example.com`, no external URL) |
| `browsing_remained_blocked` | `true` — **browsing remained blocked** (`external_browsing_unlocked: false`, no navigation) |
| `browsing_leak_tests_remained_not_run` | `true` — **browsing/leak tests were not run** (no IP/DNS/WebRTC) |
| `leak_tests_not_run` | `true` |
| `control_port_remained_unused` | `true` — **control port remained unused** (`LTOR_TOR_CONTROL_PORT` unset, `control_port_used: false`) |
| `direct_clearnet_fallback_remained_disabled` | `true` — **direct clearnet fallback remained disabled** (`direct_clearnet_fallback_allowed: false`) |
| `proxy_bypass_remained_disabled` | `true` — **proxy bypass remained disabled** (`proxy_bypass_allowed: false`) |
| `socks_remained_local_only` | `true` — **SOCKS remained local-only** (`127.0.0.1:9050` only) |
| `shutdown_cleanup_result` | `shutdown_ok` — `cef_shutdown_called: true`, `shutdown_clean: true` (manual close, no SIGTERM timeout, `SIGTERM` not sent) |
| `final_category` | `pass_local_app_tor_proxy_smoke` |
| `CEF proxy readiness` | **LIMITED OBSERVED** (`pass_cef_proxy_ready` + smoke `pass`) |
| `public_release` | **BLOCKED** |
| `repo_visibility` | **private** — repo remains **private** |
| `downloadable_app_release` | **BLOCKED** — **downloadable app/release remains blocked until packaging warnings are validated later** |
| External browsing | **GATED** / fail-closed |

**Exact plan command result: `local_app_smoke_planned` (plan would proceed). Exact run command result: `pass_local_app_tor_proxy_smoke` (`cef_app_launched: true`, `local_start_page_loaded: true`, `cef_proxy_readiness_applied: true`, `cef_proxy_mutation_api_called: true`, `external_navigation_attempted: false`, `browsing_remained_blocked: true`, `control_port_remained_unused: true`). CEF app launched. Local start page loaded (generated `ltor-start-page.html`). CEF proxy readiness was applied/confirmed for `127.0.0.1:9050`. External navigation was not attempted. Browsing/leak tests remained not run. Control port remained unused. Direct clearnet fallback remained disabled. Proxy bypass remained disabled. Final category: `pass_local_app_tor_proxy_smoke`. CEF proxy readiness is LIMITED OBSERVED. Public release remains BLOCKED. Repo remains private. Downloadable app/release remains blocked until packaging warnings are validated later.**

## Evidence Summary

| Topic | Status |
|-------|--------|
| Bootstrap precondition | `pass_limited_bootstrap_observed` verified |
| SOCKS precondition | `pass_socks_ready` verified |
| CEF proxy precondition | `pass_cef_proxy_ready` verified |
| Gates complete | **yes** (`LTOR_PRIVATE_ALPHA_LOCAL_APP_TOR_PROXY_SMOKE=1` + `LTOR_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS=1` + `LTOR_PRIVATE_ALPHA_MANUAL_VALIDATION_ACKNOWLEDGED=1` + `LTOR_CEF_ATTEMPT_FIRST_WINDOW=1` + `127.0.0.1:9050` + `CI` unset + `control_port` unset) |
| `LTOR_CEF_ROOT` | `present` — `/Users/larborja/Developer/ltor-local-prereqs/cef/cef_binary_150.0.11+gb887805+chromium-150.0.7871.115_macosarm64` |
| Plan result | `local_app_smoke_planned` |
| CEF app launched | `true` |
| Local start page loaded | `true` |
| CEF proxy readiness applied | `true` |
| External navigation | `false` (not attempted) |
| Browsing | **NOT RUN** / **BLOCKED** |
| External browsing | **GATED** |
| Direct fallback | **DISABLED** |
| Proxy bypass | **DISABLED** |
| Control port | **NOT USED** |
| SOCKS local-only | `true` |
| Leak tests | **NOT RUN** |
| Public release | **BLOCKED** |

## Follow-Up Branch

Next: `feature/private-alpha-standalone-packaging-warning-batch` — may prepare Lethe Browser standalone packaging warnings (still private-alpha, no signing).

Do **not** jump to packaging without smoke `pass`.

## Public Release Remains Blocked

Public release remains **BLOCKED** / **NOT READY FOR PUBLIC RELEASE**. Downloadable app/release remains blocked until packaging warnings are validated later.

Upstream: [private-alpha-local-app-tor-proxy-smoke-batch.md](private-alpha-local-app-tor-proxy-smoke-batch.md), [private-alpha-local-app-tor-proxy-smoke-record-template.md](private-alpha-local-app-tor-proxy-smoke-record-template.md), [private-alpha-cef-tor-proxy-readiness-record.md](private-alpha-cef-tor-proxy-readiness-record.md), and [tor-runtime.md](tor-runtime.md).

## CI-Safe Doc Check

```sh
./scripts/ltor-prototype.sh private-alpha-local-app-tor-proxy-smoke-record-check
./scripts/check-private-alpha-local-app-tor-proxy-smoke-record.sh
```

Validated by `./scripts/check-private-alpha-local-app-tor-proxy-smoke-record.sh` (doc/check only; no browsing).
