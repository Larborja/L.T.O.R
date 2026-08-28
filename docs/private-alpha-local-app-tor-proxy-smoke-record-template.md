# Lethe Browser Private-Alpha Local App Tor-Proxy Smoke Record — Template

Lethe Browser: Cross the river of forgetfulness. Leave no digital tracks behind.

Lethe Browser is an **experimental Tor-first privacy browser prototype** in **private alpha** (formerly L.T.O.R). This document is a **template** for a later human-attended local app Tor-proxy smoke record after `pass_cef_proxy_ready`. It is **docs/check-only** until a human-attended run on branch `feature/private-alpha-local-app-tor-proxy-smoke-record` performs a gated local app smoke.

**This is not a public release.** **Public release remains not ready.** The app remains **experimental**. **Manual validation required**. It does not guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

**Passing this document's check does not mean browsing works, anonymity is validated, or leak safety is confirmed. Repo remains private.**

## Status: Local App Smoke Record TEMPLATE — NOT YET RUN; CEF NOT LAUNCHED

| Aspect | Finding |
|--------|---------|
| Document type | Local app smoke record — **template only** — **not public release** |
| Branch | `feature/private-alpha-local-app-tor-proxy-smoke-record` (future) |
| Template branch | `feature/private-alpha-local-app-tor-proxy-smoke-batch` |
| Commit SHA | `TBD` (to be filled when record branch executes) |
| Change type | **docs/check-only** — template; no CEF launch, no browsing |
| Bootstrap precondition | `pass_limited_bootstrap_observed` required |
| SOCKS precondition | `pass_socks_ready` required |
| CEF proxy precondition | `pass_cef_proxy_ready` required — see [private-alpha-cef-tor-proxy-readiness-record.md](private-alpha-cef-tor-proxy-readiness-record.md) |
| Previous smoke batch | [private-alpha-local-app-tor-proxy-smoke-batch.md](private-alpha-local-app-tor-proxy-smoke-batch.md) — planned, `smoke_gate_required` |
| Live smoke on this template branch | **NOT YET RUN** — **no CEF app was launched on this template branch** |
| CEF app launch | **NOT YET RUN** |
| Local start page loaded | **NOT YET RUN** |
| CEF proxy readiness applied | **NOT YET RUN** |
| External navigation | **NOT ATTEMPTED** |
| Browsing/leak tests | **NOT RUN** |
| External browsing | **GATED** / fail-closed |
| Direct clearnet fallback | **DISABLED** |
| Proxy bypass | **DISABLED** |
| Control port | **NOT USED** |
| Public release | **BLOCKED** |
| Repo visibility | **private** — repo remains **private** |

**No CEF app was launched on this template branch. Local start page not yet loaded. CEF proxy readiness not yet applied on this template. External navigation not attempted. Browsing/leak tests remain NOT RUN. Direct clearnet fallback remains DISABLED. Proxy bypass remains DISABLED. Control port remains NOT USED. Public release remains BLOCKED. Repo remains private.**

## Commands To Be Used (When Record Branch Runs)

Plan (CI-safe dry-run; perform first):

```sh
./scripts/run-local-cef-demo.sh --tor-proxy-smoke-plan
./scripts/ltor-prototype.sh private-alpha-local-app-tor-proxy-smoke-batch-check
```

Execute (one human-attended gated local app smoke attempt after plan):

```sh
./scripts/run-local-cef-demo.sh --tor-proxy-smoke-run
```

Requires:

- `LTOR_PRIVATE_ALPHA_LOCAL_APP_TOR_PROXY_SMOKE=1`
- `LTOR_CEF_ATTEMPT_FIRST_WINDOW=1` + `LTOR_CEF_ROOT` (CEF SDK)
- `bootstrap_limited_observed: true`, `socks_ready: true`, `cef_proxy_ready: true`
- `LTOR_TOR_SOCKS_HOST=127.0.0.1`, `LTOR_TOR_SOCKS_PORT=9050`
- `CI` unset, `LTOR_TOR_CONTROL_PORT` unset
- CEF manual/local run only (not CI)

Limited to local locked/start page (`ltor-start-page` or `about:blank` or generated `ltor-start-page.html`). Do not navigate externally. Do not run leak tests.

## Gates To Be Used (All Must Be Satisfied)

| Gate | Required state |
|------|----------------|
| `LTOR_RUN_TOR_RUNTIME_TESTS` | `1` |
| `LTOR_PRIVATE_ALPHA_MANUAL_VALIDATION_ACKNOWLEDGED` | `1` |
| `LTOR_PRIVATE_ALPHA_LOCAL_APP_TOR_PROXY_SMOKE` | `1` |
| `bootstrap_limited_observed` | `true` (`pass_limited_bootstrap_observed`) |
| `socks_ready` | `true` (`pass_socks_ready`) |
| `cef_proxy_ready` | `true` (`pass_cef_proxy_ready`) |
| `LTOR_CEF_ROOT` | developer CEF SDK path (for window) |
| `LTOR_TOR_SOCKS_HOST` | `127.0.0.1` |
| `LTOR_TOR_SOCKS_PORT` | `9050` |
| `LTOR_TOR_CONTROL_PORT` | **unset** |
| `CI` | **unset** |
| CEF app context | **manual/local run only** (not CI) |
| External browsing | **locked / fail-closed** |

## Evidence Fields To Record (Fill When Record Branch Executes)

| Field | Value To Record (TBD) | Allowed Values |
|-------|------------------------|----------------|
| `command_used` | `TBD` | `run-local-cef-demo.sh --tor-proxy-smoke-run` |
| `gates_used` | `TBD` | all gates + `127.0.0.1:9050` + `LTOR_PRIVATE_ALPHA_LOCAL_APP_TOR_PROXY_SMOKE=1` |
| `bootstrap_precondition` | `TBD` | `pass_limited_bootstrap_observed` (must be `true`) |
| `socks_precondition` | `TBD` | `pass_socks_ready` (must be `true`) |
| `cef_proxy_readiness_precondition` | `TBD` | `pass_cef_proxy_ready` (must be `true`) |
| `cef_app_launched` | `TBD` | `true` / `false` — whether CEF app launched |
| `local_start_page_loaded` | `TBD` | `true` / `false` — whether local start page loaded |
| `cef_proxy_readiness_applied` | `TBD` | `true` / `false` — whether CEF proxy readiness was applied/confirmed |
| `external_navigation_attempted` | `TBD` | `false` (must be `false`; do not navigate externally) |
| `browsing_remained_blocked` | `TBD` | `true` (must be `true`) |
| `browsing_leak_tests_remained_not_run` | `TBD` | `true` (must be `true`) |
| `leak_tests_not_run` | `TBD` | `true` (must be `true`) |
| `control_port_remained_unused` | `TBD` | `true` (must be `true`) |
| `fallback_bypass_remained_disabled` | `TBD` | `true` (must be `true`; fallback `DISABLED`, bypass `DISABLED`) |
| `direct_clearnet_fallback_remained_disabled` | `TBD` | `true` (must be `true`) |
| `proxy_bypass_remained_disabled` | `TBD` | `true` (must be `true`) |
| `shutdown_cleanup_result` | `TBD` | `shutdown_ok` / `fail_shutdown` / `TBD` |
| `final_category` | `TBD` | `pass_local_app_tor_proxy_smoke` / `inconclusive_app_not_launched` / `inconclusive_proxy_not_confirmed` / `fail_precondition` / `fail_plan` / `fail_launch` / `fail_safety` |

**Do not fill in fake live results on the template branch.** Leave as `TBD` until human-attended record executes.

## Strict Safety (Template Must Preserve)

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

## Next-Run Checklist

Before the human-attended smoke record run, confirm:

```sh
./scripts/check-private-alpha-local-app-tor-proxy-smoke-batch.sh
./scripts/check-private-alpha-local-app-tor-proxy-smoke-record-template.sh
./scripts/check-private-alpha-cef-tor-proxy-readiness-record.sh
./scripts/check-private-alpha-tor-socks-readiness-record.sh
./scripts/check-private-alpha-tor-bootstrap-manual-run-record-3.sh
./scripts/run-local-cef-demo.sh --tor-proxy-smoke-plan
```

All must be `OK`/`CI-safe` and preconditions `pass_limited_bootstrap_observed` + `pass_socks_ready` + `pass_cef_proxy_ready` must be verified. Do **not** launch CEF on the template branch.

## Follow-Up Branch

- `feature/private-alpha-local-app-tor-proxy-smoke-record` — perform one human-attended gated local app smoke record after verifying preconditions.

After smoke is `pass_local_app_tor_proxy_smoke`, continue toward:

- `feature/private-alpha-standalone-packaging-warning-batch`

The goal is a downloadable private-alpha Lethe Browser app with clear warnings, then later make the repo open source.

## Public Release Remains Blocked

Public release remains **BLOCKED** / **NOT READY FOR PUBLIC RELEASE**. Downloadable app/release remains blocked until packaging warnings are validated later.

Upstream: [private-alpha-local-app-tor-proxy-smoke-batch.md](private-alpha-local-app-tor-proxy-smoke-batch.md), [private-alpha-cef-tor-proxy-readiness-record.md](private-alpha-cef-tor-proxy-readiness-record.md), and [tor-runtime.md](tor-runtime.md).

## CI-Safe Doc Check

```sh
./scripts/ltor-prototype.sh private-alpha-local-app-tor-proxy-smoke-record-template-check
./scripts/check-private-alpha-local-app-tor-proxy-smoke-record-template.sh
```

Validated by `./scripts/check-private-alpha-local-app-tor-proxy-smoke-record-template.sh` (doc/check only; no CEF launch, no browsing).
