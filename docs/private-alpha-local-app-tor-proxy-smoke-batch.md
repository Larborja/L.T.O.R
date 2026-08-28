# Lethe Browser Private-Alpha Local App Tor-Proxy Smoke Batch

Lethe Browser: Cross the river of forgetfulness. Leave no digital tracks behind.

Lethe Browser is an **experimental Tor-first privacy browser prototype** in **private alpha** (formerly L.T.O.R). This document describes the **first local app Tor-proxy smoke stage** after CEF proxy readiness `pass_cef_proxy_ready`. Default runtime, CI, session diagnostics, and tests never launch the CEF app and never unlock external browsing.

**This is not a public release.** **Public release remains not ready.** The app remains **experimental**. **Manual validation required**. It does not guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

**Passing this document's check does not mean browsing works, anonymity is validated, leak safety is confirmed, or traffic is routed through Tor. Repo remains private. Downloadable app/release remains blocked until packaging warnings are validated later.**

## Status: Local App Tor-Proxy Smoke Batch PREPARED — No Smoke Yet; CEF NOT LAUNCHED

| Aspect | Finding |
|--------|---------|
| Document type | Local app Tor-proxy smoke batch — **not public release** |
| Recording date | 2026-07-14 |
| Branch | `feature/private-alpha-local-app-tor-proxy-smoke-batch` |
| Commit SHA (at recording) | `fac9ff4` (from latest `main` — Lethe Browser brand assets + CEF readiness record) |
| Change type | **Rust scaffold + docs/check** — smoke planning; no CEF launch, no browsing, no leak test |
| Previous CEF record | `feature/private-alpha-cef-tor-proxy-readiness-record` — `pass_cef_proxy_ready` verified from [private-alpha-cef-tor-proxy-readiness-record.md](private-alpha-cef-tor-proxy-readiness-record.md) |
| Tor bootstrap previous | **LIMITED OBSERVED** — `pass_limited_bootstrap_observed` |
| SOCKS readiness previous | **`pass_socks_ready`** |
| CEF proxy readiness previous | **`pass_cef_proxy_ready`** |
| This branch local app smoke gate | `LTOR_PRIVATE_ALPHA_LOCAL_APP_TOR_PROXY_SMOKE=1` — **prepared**, default `unset` |
| This branch CEF app launched | **NO** — **no CEF app was launched on this batch branch** |
| This branch local start page loaded | **NO** — **not yet run** |
| This branch CEF proxy applied | **NO** — **not yet run** (planned only) |
| This branch prepares smoke only | **YES** — **this branch prepares local app Tor-proxy smoke only** |
| Local start page | **prepared** via `run-local-cef-demo.sh --prepare-start-page` (CI-safe) but **not yet loaded** in app |
| Browsing/leak tests | **NOT RUN** |
| External browsing | **GATED** / fail-closed |
| Direct clearnet fallback | **DISABLED** |
| Proxy bypass | **DISABLED** |
| Control port | **NOT USED** |
| Public release | **BLOCKED** |
| Repo visibility | **private** — repo remains **private** |
| Downloadable app/release | **BLOCKED** — **downloadable app/release remains blocked until packaging warnings are validated later** |

**Tor bootstrap: LIMITED OBSERVED. SOCKS readiness: `pass_socks_ready`. CEF proxy readiness: `pass_cef_proxy_ready`. Local app smoke: prepared (no CEF launch yet on this batch). Browsing/leak tests remain NOT RUN. Public release remains BLOCKED. Downloadable app/release remains BLOCKED. Repo remains private.**

## Local App Smoke Plan (Task 1)

**What this smoke test means:**

- A human-attended local app run (`run-local-cef-demo.sh --tor-proxy-smoke-run` or `--attempt-window` with smoke gate) where:
  - CEF app/window may launch only through supported gated local command (`LTOR_PRIVATE_ALPHA_LOCAL_APP_TOR_PROXY_SMOKE=1` + `LTOR_CEF_ATTEMPT_FIRST_WINDOW=1` + `LTOR_CEF_ROOT` + `bootstrap`/`socks`/`cef_proxy` preconditions + `CI` unset + `control_port` unset + `127.0.0.1:9050`)
  - Local start page (`ltor-start-page.html` generated, Tor-gated) may load (`local_start_page_loaded: true` if `ltor-start-page` URL)
  - CEF Tor proxy readiness must be applied/confirmed via gated path (`cef_proxy_applied: true` if `127.0.0.1:9050` planned)
  - External browsing remains blocked unless a later branch explicitly unlocks limited browsing (e.g., `about:blank` or `ltor:` only)

**What this smoke test does NOT mean:**

- **Not anonymity validation** — does not prove anonymity against adversaries.
- **Not leak testing** — no IP/DNS/WebRTC/DNS leak, no storage leak, no fingerprint leak checks.
- **Not production readiness** — still experimental, not audited, not verified.
- **Not public release readiness** — no packaging, no signing, no public download.
- **Not downloadable app readiness** — still `BLOCKED` until packaging warnings are validated.
- **Not general browsing approval** — only local start page, no external navigation.

This stage only confirms the local app can launch and show the Tor-gated start page with the CEF proxy readiness applied, without yet allowing external browsing.

## Gated App Smoke Harness (Task 2)

Inspected existing local CEF demo scripts and app launch scaffolds:

- `scripts/run-local-cef-demo.sh` — existing `--check-only`, `--prepare-start-page`, `--attempt-window`, `--attempt-window-manual-close`, `--proxy-check`, etc.
- `scripts/run-local-tor-demo.sh` — existing `--manual-bootstrap-plan`/`--run`, `--manual-cef-proxy-readiness-plan`/`--run`
- `apps/desktop/cef` — CEF runtime scaffold (`ltor-cef-runtime`), `cef_browser_runtime.cpp`, `cef_start_page.cpp`
- `apps/desktop/native` — `browser_shell.cpp`, `start_page_bridge.cpp`, `policy_bridge.cpp`
- `crates/ltor-native-bridge` — `start_page.rs`, `tor_runtime.rs`, `cef_tor_proxy.rs`
- Current CEF proxy readiness: `private_alpha_cef_tor_proxy_gated_readiness_batch_scaffold.rs` + `private_alpha_cef_tor_proxy_readiness_record_scaffold.rs` (`pass_cef_proxy_ready`)

**Repo-supported command for local app Tor-proxy smoke (added if needed):**

- Plan (CI-safe, no CEF launch):
  ```sh
  ./scripts/run-local-cef-demo.sh --tor-proxy-smoke-plan
  ```
  Checks gates (`bootstrap` + `socks` + `cef_proxy_ready` + `LTOR_PRIVATE_ALPHA_LOCAL_APP_TOR_PROXY_SMOKE=1` + `CI` unset + `control_port` unset + `127.0.0.1:9050`), reports `local_app_smoke_planned` without launching.

- Run (human-attended, local-only, gated):
  ```sh
  ./scripts/run-local-cef-demo.sh --tor-proxy-smoke-run
  ```
  May be human-attended and local-only, but only if:
  - bootstrap precondition is satisfied (`pass_limited_bootstrap_observed`)
  - SOCKS precondition is satisfied (`pass_socks_ready`)
  - CEF proxy readiness precondition is satisfied (`pass_cef_proxy_ready`)
  - explicit local smoke gate is set (`LTOR_PRIVATE_ALPHA_LOCAL_APP_TOR_PROXY_SMOKE=1`)
  - CI is unset
  - control port is unset (`LTOR_TOR_CONTROL_PORT` unset)
  - proxy host is `127.0.0.1`
  - proxy port is `9050`
  - CEF SDK is present (`LTOR_CEF_ROOT`) and `LTOR_CEF_LINK_LIBCEF=ON` (for window)

If the app/window is launched, it must remain limited to the local locked/start page (`ltor-start-page` or `about:blank` or generated `ltor-start-page.html`). Do not navigate externally. Do not run leak tests. The smoke does not unlock external browsing; a later branch must explicitly unlock limited browsing.

This batch implements the **plan** path as CI-safe and the **run** path as gated (human-attended only, not in CI). The run path is prepared but not executed on this batch branch in automated CI.

## Preconditions/Gates/Tests (Task 3)

Add scaffold `crates/ltor-tor/src/private_alpha_local_app_tor_proxy_smoke_scaffold.rs`:

- Tests use synthetic inputs only (`ClearedTorRuntimeTestEnv` + `PrivateAlphaLocalAppTorProxySmokeRequest`).
- Tests must not launch CEF, spawn Tor, probe SOCKS, open sockets, use network, browse, or run leak checks.
- Tests verify:
  - missing bootstrap precondition blocks (`bootstrap_precondition_missing`)
  - missing SOCKS precondition blocks (`socks_precondition_missing`)
  - missing CEF proxy readiness precondition blocks (`cef_proxy_precondition_missing`)
  - missing explicit local smoke gate blocks (`smoke_gate_required` for `LTOR_PRIVATE_ALPHA_LOCAL_APP_TOR_PROXY_SMOKE=1`)
  - CI/default runtime remains no-launch (`is_local_app_smoke_inert_by_default` true, `live_smoke_performed: false`, `cef_app_launched: false`)
  - control port remains unused (`control_port_used: false`)
  - external browsing remains gated (`external_browsing_unlocked: false`, `GATED`)
  - direct clearnet fallback remains disabled (`direct_clearnet_fallback_allowed: false`, `DISABLED`)
  - proxy bypass remains disabled (`proxy_bypass_allowed: false`, `DISABLED`)

If a new env gate is added, it is private-alpha only, documented, unset by default, and covered by env-lock tests: `LTOR_PRIVATE_ALPHA_LOCAL_APP_TOR_PROXY_SMOKE=1` (default `unset`, scaffold `scaffold_only`, `live_smoke_performed: false` in CI/default).

## Local App Smoke Record/Template/Checks (Task 4)

Add future/current record document and check script.

On this batch branch, **only prepared** (no human-attended app launch in CI), so create template:

- `docs/private-alpha-local-app-tor-proxy-smoke-record-template.md` — `TBD` for `command_used`/`gates_used`/`bootstrap_precondition`/`socks_precondition`/`cef_proxy_precondition`/`cef_app_launched`/`local_start_page_loaded`/`cef_proxy_applied`/`external_navigation_attempted`/`browsing_remained_blocked`/`leak_tests_not_run`/`control_port_remained_unused`/`fallback/bypass_disabled`/`final_category` (`pass_local_app_tor_proxy_smoke` etc.)

Add check scripts:

- `scripts/check-private-alpha-local-app-tor-proxy-smoke-batch.sh` — verifies batch doc, scaffold `does_not_launch_or_browse`, `127.0.0.1:9050`, `LTOR_PRIVATE_ALPHA_LOCAL_APP_TOR_PROXY_SMOKE`, `CI` unset, `control_port` unset, no `CefInitialize` in default path
- `scripts/check-private-alpha-local-app-tor-proxy-smoke-record-template.sh` — verifies template `TBD`, `GATED`/`DISABLED`/`BLOCKED`, `private`


Add prototype commands:

- `./scripts/ltor-prototype.sh private-alpha-local-app-tor-proxy-smoke-batch-check`
- `./scripts/ltor-prototype.sh private-alpha-local-app-tor-proxy-smoke-record-template-check`

If a human-attended smoke run is later performed on a record branch, create `docs/private-alpha-local-app-tor-proxy-smoke-record.md` with `pass_local_app_tor_proxy_smoke` and `check-private-alpha-local-app-tor-proxy-smoke-record.sh` + `private-alpha-local-app-tor-proxy-smoke-record-check`.

## Cross-Reference and Next Packaging Path (Task 5)

Update conservative docs:

- `README.md` — adds Lethe Browser local app smoke batch + template bullets and checks (CEF proxy `pass_cef_proxy_ready` + smoke `prepared`, browsing/leak `NOT RUN`, `BLOCKED`)
- `docs/alpha-hardening-checklist.md` — adds rows for `feature/private-alpha-local-app-tor-proxy-smoke-batch` and `feature/private-alpha-local-app-tor-proxy-smoke-record-template`
- `docs/tor-runtime.md` — adds smoke batch paragraph + checks, notes `LTOR_PRIVATE_ALPHA_LOCAL_APP_TOR_PROXY_SMOKE`
- CEF runtime docs — `apps/desktop/cef/README.md` etc. remain inert
- `docs/lethe-browser-rename-notes.md` — notes Lethe Browser identity preserved, internal `ltor` kept, no CyberHealthScore

Docs must clearly state:

- Tor bootstrap: **LIMITED OBSERVED** (`pass_limited_bootstrap_observed`)
- SOCKS readiness: **`pass_socks_ready`**
- CEF proxy readiness: **`pass_cef_proxy_ready`**
- Local app smoke: **prepared** (no CEF launch yet on this batch; `TBD` in template)
- Browsing/leak tests remain **NOT RUN**
- Public release remains **BLOCKED**
- Downloadable app/release remains **BLOCKED**
- Repo remains **private**

Define the next branch after this as:

- `feature/private-alpha-standalone-packaging-warning-batch`

But only if the result is `pass_local_app_tor_proxy_smoke` (on a future record branch). This batch prepares the smoke; packaging remains `BLOCKED`.

## What Remains NOT RUN / Blocked

| Topic | Status |
|-------|--------|
| CEF app launch | **NOT YET RUN** on this batch (prepared) |
| Local start page loaded | **NOT YET RUN** |
| Browsing | **NOT RUN** / **BLOCKED** |
| Leak tests | **NOT RUN** |
| External browsing | **GATED** / fail-closed |
| Direct clearnet fallback | **DISABLED** |
| Proxy bypass | **DISABLED** |
| Control port | **NOT USED** |
| Public release | **BLOCKED** |
| Repo visibility | **private** |
| Downloadable app/release | **BLOCKED** until packaging warnings are validated later |

## Strict Safety

- Do not use/read/write Keychain.
- Do not ask for macOS permissions.
- Do not use AppleScript, osascript, System Events, Accessibility automation, GUI automation, or lldb.
- Do not bypass Gatekeeper.
- Do not use Tor control port.
- Do not add direct clearnet fallback.
- Do not add proxy bypass.
- Do not weaken CEF default-deny policies.
- Do not add telemetry.
- Do not add analytics.
- Do not add outbound commercial links.
- Do not add LetheSec/CyberHealthScore UI.

## CI-Safe Doc Checks

```sh
./scripts/ltor-prototype.sh private-alpha-local-app-tor-proxy-smoke-batch-check
./scripts/ltor-prototype.sh private-alpha-local-app-tor-proxy-smoke-record-template-check
./scripts/check-private-alpha-local-app-tor-proxy-smoke-batch.sh
./scripts/check-private-alpha-local-app-tor-proxy-smoke-record-template.sh
```

Validated by `./scripts/check-private-alpha-local-app-tor-proxy-smoke-batch.sh` (doc/check only; no CEF launch, no browsing).

Upstream: [private-alpha-cef-tor-proxy-readiness-record.md](private-alpha-cef-tor-proxy-readiness-record.md), [private-alpha-cef-tor-proxy-gated-readiness-batch.md](private-alpha-cef-tor-proxy-gated-readiness-batch.md), [private-alpha-tor-socks-readiness-record.md](private-alpha-tor-socks-readiness-record.md), and [tor-runtime.md](tor-runtime.md).
