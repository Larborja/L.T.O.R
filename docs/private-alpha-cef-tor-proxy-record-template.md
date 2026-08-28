# Lethe Browser Private-Alpha CEF Tor-Proxy Record — Template

Lethe Browser: Cross the river of forgetfulness. Leave no digital tracks behind.

Lethe Browser is an **experimental Tor-first privacy browser prototype** in **private alpha** (formerly L.T.O.R). This document is a **template** for a later human-attended CEF proxy readiness record after `pass_socks_ready`. It is **docs/check-only** until a human-attended run on branch `feature/private-alpha-cef-tor-proxy-readiness-record` performs a gated CEF proxy configuration.

**This is not a public release.** **Public release remains not ready.** The app remains **experimental**. **Manual validation required**. It does not guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

**Passing this document's check does not mean CEF proxy is applied, browsing works, or traffic is routed through Tor. Repo remains private.**

## Status: CEF Proxy Record TEMPLATE — NOT YET RUN; CEF Proxy NOT PERFORMED

| Aspect | Finding |
|--------|---------|
| Document type | CEF proxy record — **template only** — **not public release** |
| Branch | `feature/private-alpha-cef-tor-proxy-readiness-record` (future) |
| Template branch | `feature/cef-tor-proxy-gated-readiness-batch` |
| Commit SHA | `TBD` (to be filled when record branch executes) |
| Change type | **docs/check-only** — template; no CEF launch, no proxy apply |
| Bootstrap precondition | `pass_limited_bootstrap_observed` required |
| SOCKS precondition | `pass_socks_ready` required — see [private-alpha-tor-socks-readiness-record.md](private-alpha-tor-socks-readiness-record.md) |
| Previous CEF batch | [private-alpha-cef-tor-proxy-gated-readiness-batch.md](private-alpha-cef-tor-proxy-gated-readiness-batch.md) — planned, no apply |
| Live CEF proxy apply on this template branch | **NOT PERFORMED** — **no live CEF proxy apply was performed on this branch** |
| CEF proxy readiness | **NOT PERFORMED** — **CEF proxy remains NOT PERFORMED until the next human-attended record branch** |
| CEF app launch | **NOT LAUNCHED** |
| Browsing / leak tests | **NOT RUN** |
| External browsing | **GATED** / fail-closed |
| Direct clearnet fallback | **DISABLED** |
| Proxy bypass | **DISABLED** |
| Control port | **NOT USED** |
| Public release | **BLOCKED** |
| Repo visibility | **private** — repo remains **private** |

**No live CEF proxy apply was performed on this template branch. CEF proxy remains NOT PERFORMED until the next human-attended record branch. CEF app remains NOT LAUNCHED. Browsing/leak remain NOT RUN. Direct clearnet fallback remains disabled. Proxy bypass remains disabled. Control port remains NOT USED. Public release remains BLOCKED. Repo remains private.**

## Commands To Be Used (When Record Branch Runs)

Plan (CI-safe dry-run; perform first):

```sh
./scripts/run-local-tor-demo.sh --manual-bootstrap-plan
./scripts/ltor-prototype.sh private-alpha-cef-tor-proxy-gated-readiness-batch-check
```

Execute (one human-attended gated CEF proxy readiness attempt after plan):

```sh
# Future wrapper will set LTOR_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS=1 and invoke CEF proxy apply scaffold
# Example: LTOR_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS=1 ./scripts/run-local-cef-proxy-demo.sh --apply
```

Fixed Tor daemon shape still (for context):

```sh
$LTOR_TOR_BINARY --DataDirectory "$LTOR_TOR_DATA_DIR" --SocksPort "127.0.0.1:9050"
```

CEF proxy must be local-only `127.0.0.1:9050`, bounded, no DNS/HTTP/WebRTC, no external browsing.

## Gates To Be Used (All Must Be Satisfied)

| Gate | Required state |
|------|----------------|
| `LTOR_RUN_TOR_RUNTIME_TESTS` | `1` |
| `LTOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTE` | `1` |
| `LTOR_PRIVATE_ALPHA_MANUAL_VALIDATION_ACKNOWLEDGED` | `1` |
| `LTOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_ATTEMPT` | `1` |
| `LTOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_ENABLE` | `1` |
| `bootstrap_limited_observed` | `true` (`pass_limited_bootstrap_observed`) |
| `socks_ready` | `true` (`pass_socks_ready`) |
| `LTOR_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS` | `1` |
| `LTOR_TOR_BINARY` | developer path; executable; non-bundled |
| `LTOR_TOR_DATA_DIR` | approved temp containing `ltor-tor-runtime` |
| `LTOR_TOR_SOCKS_HOST` | `127.0.0.1` |
| `LTOR_TOR_SOCKS_PORT` | `9050` |
| `LTOR_TOR_CONTROL_PORT` | **unset** |
| `CI` | **unset** |
| CEF app context | **manual/local run only** (not CI) |
| External browsing | **locked / fail-closed** |

## Evidence Fields To Record (Fill When Record Branch Executes)

| Field | Value To Record (TBD) | Allowed Values |
|-------|------------------------|----------------|
| `command_used` | `TBD` | `cef-tor-proxy-gated-readiness` wrapper |
| `gates_used` | `TBD` | all gates + `127.0.0.1:9050` + `LTOR_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS=1` |
| `bootstrap_precondition` | `TBD` | `pass_limited_bootstrap_observed` (must be `true`) |
| `socks_precondition` | `TBD` | `pass_socks_ready` (must be `true`) |
| `cef_proxy_apply_attempted` | `TBD` | `true` / `false` |
| `cef_proxy_configuration_applied` | `TBD` | `true` / `false` — whether CEF proxy configuration was accepted/planned/applied |
| `cef_app_launched` | `TBD` | `false` (must be `false` on this template; future record may be `true` gated) |
| `browsing_remained_blocked` | `TBD` | `true` (must be `true`) |
| `external_browsing_remained_gated` | `TBD` | `true` (must be `true`) |
| `direct_clearnet_fallback_remained_disabled` | `TBD` | `true` (must be `true`) |
| `proxy_bypass_remained_disabled` | `TBD` | `true` (must be `true`) |
| `control_port_remained_unused` | `TBD` | `true` (must be `true`) |
| `socks_remained_local_only` | `TBD` | `true` (must be `true`; `127.0.0.1:9050` only) |
| `shutdown_cleanup_result` | `TBD` | `shutdown_ok` / `fail_shutdown` / `TBD` |
| `final_category` | `TBD` | `pass_cef_proxy_ready` / `fail_cef_proxy_not_applied` / `fail_blocked` / `fail_safety` / `inconclusive` |

**Do not fill in fake live results on the template branch.** Leave as `TBD` until human-attended record executes.

## Strict Safety (Template Must Preserve)

- Do not launch live Tor in CI/tests/default runtime.
- Do not connect to SOCKS in CI/tests/default runtime.
- Do not launch CEF in CI/tests/default runtime.
- Do not apply CEF proxy in CI/tests/default runtime.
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

## Next-Run Checklist

Before the human-attended CEF proxy record run, confirm:

```sh
./scripts/check-private-alpha-cef-tor-proxy-gated-readiness-batch.sh
./scripts/check-private-alpha-cef-tor-proxy-record-template.sh
./scripts/check-private-alpha-tor-socks-readiness-record.sh
./scripts/check-private-alpha-tor-socks-readiness-batch.sh
./scripts/run-local-tor-demo.sh --manual-bootstrap-plan
```

All must be `OK`/`CI-safe` and SOCKS `pass_socks_ready` must be verified. Do **not** apply CEF proxy on the template branch.

## Follow-Up Branch

- `feature/private-alpha-cef-tor-proxy-readiness-record` — perform one human-attended gated CEF proxy readiness record after verifying `pass_socks_ready`.

After CEF proxy readiness is `pass_cef_proxy_ready`, continue toward:

- `feature/private-alpha-local-app-tor-proxy-smoke-batch`
- `feature/private-alpha-standalone-packaging-warning-batch`

The goal is a downloadable private-alpha Lethe Browser app with clear warnings, then later make the repo open source.

## Public Release Remains Blocked

Public release remains **BLOCKED** / **NOT READY FOR PUBLIC RELEASE**. Downloadable app/release remains blocked until CEF proxy readiness, app smoke test, and packaging warnings are validated later.

Upstream: [private-alpha-cef-tor-proxy-gated-readiness-batch.md](private-alpha-cef-tor-proxy-gated-readiness-batch.md), [private-alpha-tor-socks-readiness-record.md](private-alpha-tor-socks-readiness-record.md), and [tor-runtime.md](tor-runtime.md).

## CI-Safe Doc Check

```sh
./scripts/ltor-prototype.sh private-alpha-cef-tor-proxy-record-template-check
./scripts/check-private-alpha-cef-tor-proxy-record-template.sh
```

Validated by `./scripts/check-private-alpha-cef-tor-proxy-record-template.sh` (doc/check only; no CEF, no proxy apply).
