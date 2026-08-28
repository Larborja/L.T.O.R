# Lethe Browser Private-Alpha CEF Tor-Proxy Gated Readiness Batch

Lethe Browser: Cross the river of forgetfulness. Leave no digital tracks behind.

Lethe Browser is an **experimental Tor-first privacy browser prototype** in **private alpha** (formerly L.T.O.R). This document describes a **conservative CEF Tor-proxy gated-readiness batch after SOCKS readiness**. Default runtime, CI, session diagnostics, and tests never apply live CEF proxy settings and never launch CEF.

**This is not a public release.** **Public release remains not ready.** The app remains **experimental**. **Manual validation required**. It does not guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

**Passing this document's check does not mean CEF proxy is applied, browsing works, or traffic is routed through Tor. Repo remains private. Downloadable app/release remains blocked until CEF proxy readiness, app smoke test, and packaging warnings are validated later.**

## Status: CEF Tor-Proxy Gated Readiness Batch COMPLETED — No CEF Launch, No Proxy Apply

| Aspect | Finding |
|--------|---------|
| Document type | CEF Tor-proxy gated readiness batch — **not public release** |
| Recording date | 2026-07-14 |
| Branch | `feature/cef-tor-proxy-gated-readiness-batch` |
| Commit SHA (at recording) | `7afaf3d` (from latest `main` — rename to Lethe Browser) |
| Change type | **Rust scaffold + docs/check** — CEF proxy readiness planning; no CEF launch, no proxy apply |
| Previous SOCKS record | `feature/private-alpha-tor-socks-readiness-record` — `pass_socks_ready` verified from [private-alpha-tor-socks-readiness-record.md](private-alpha-tor-socks-readiness-record.md) |
| Tor bootstrap previous | **LIMITED OBSERVED** — `pass_limited_bootstrap_observed` from [private-alpha-tor-bootstrap-manual-run-record-3.md](private-alpha-tor-bootstrap-manual-run-record-3.md) |
| SOCKS readiness previous | **`pass_socks_ready`** only if previous record supports it — **SOCKS readiness is `pass_socks_ready` only if the previous record supports it** |
| This branch CEF app launched | **NO** — **no CEF app was launched on this branch** |
| This branch live CEF proxy apply performed | **NO** — **no live CEF proxy apply was performed on this branch** |
| This branch prepares CEF Tor-proxy readiness only | **YES** — **this branch prepares CEF Tor-proxy readiness only** |
| CEF proxy readiness | **NOT PERFORMED** — **CEF proxy remains NOT PERFORMED until the next human-attended record branch** |
| Control port | **NOT USED** |
| Direct clearnet fallback | **DISABLED** |
| Proxy bypass | **DISABLED** |
| Browsing / leak tests | **NOT RUN** |
| External browsing | **GATED** / fail-closed |
| Public release | **BLOCKED** |
| Repo visibility | **private** — repo remains **private** |
| Downloadable app/release | **BLOCKED** — **downloadable app/release remains blocked until CEF proxy readiness, app smoke test, and packaging warnings are validated later** |

**Tor bootstrap is LIMITED OBSERVED. SOCKS readiness is `pass_socks_ready` only if the previous record supports it. This branch prepares CEF Tor-proxy readiness only. No CEF app was launched on this branch. No live CEF proxy apply was performed on this branch. CEF proxy remains NOT PERFORMED until the next human-attended record branch. Browsing/leak tests remain NOT RUN. External browsing remains gated/fail-closed. Direct clearnet fallback remains disabled. Proxy bypass remains disabled. Control port remains NOT USED. Public release remains BLOCKED. Repo remains private.**

## Preconditions and Status Guard (Task 1)

CEF Tor-proxy readiness is **only allowed after `pass_socks_ready`**.

- If the previous SOCKS readiness record does not prove `pass_socks_ready`, CEF proxy readiness checks must fail or clearly block.
- The scaffold `evaluate_private_alpha_cef_tor_proxy_gated_readiness` returns `socks_precondition_missing` with `socks_precondition_satisfied: false` when `socks_ready == false`, regardless of explicit opt-in.
- Also requires `bootstrap_limited_observed: true` (from `pass_limited_bootstrap_observed`), `LTOR_RUN_TOR_RUNTIME_TESTS=1`, `LTOR_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS` gate, `CI` unset, `LTOR_TOR_CONTROL_PORT` unset.
- `plan_tor_runtime_private_alpha_cef_tor_proxy_gated_readiness()` reports `socks_precondition_required: true` and `live_cef_proxy_applied: false` by default; `is_cef_proxy_gated_readiness_inert_by_default()` is `true` in CI/default.

## CEF Proxy Readiness Plan (Task 2)

**What “CEF proxy readiness” means:**

- Preparing Lethe Browser to apply a local Tor SOCKS proxy configuration (`127.0.0.1:9050`) to CEF/Chromium later, after explicit gates, without yet applying it.

**What it does NOT mean:**

- CEF proxy readiness is **not browsing** — no navigation, no page load.
- CEF proxy readiness is **not anonymity validation** — does not prove anonymity.
- CEF proxy readiness is **not leak testing** — no IP/DNS/WebRTC.
- CEF proxy readiness is **not public-release readiness** — does not make repo public.
- CEF proxy readiness is **not downloadable-app readiness** — packaging still blocked.

This stage only prepares Lethe Browser to apply a local Tor SOCKS proxy configuration later, after explicit gates (`bootstrap_limited_observed` + `socks_ready` + `cef_proxy_apply_gate` + `CI` unset + `control_port` unset). It does not call live CEF proxy mutation APIs, does not unlock external browsing, and does not add clearnet fallback or proxy bypass.

## CEF Proxy Apply Scaffold (Task 3)

- Inspect existing CEF proxy-related files: `apps/desktop/cef`, `apps/desktop/native`, `crates/ltor-tor/src/private_alpha_tor_socks_readiness_scaffold.rs`, `crates/ltor-tor/src/cef_tor_proxy_apply_gated_live_readiness.rs` (existing scaffold).
- Add/update inert/gated scaffold `crates/ltor-tor/src/private_alpha_cef_tor_proxy_gated_readiness_batch_scaffold.rs` for applying CEF proxy settings only after:
  - Tor bootstrap is LIMITED OBSERVED (`bootstrap_limited_observed: true`)
  - SOCKS readiness is `pass_socks_ready` (`socks_ready: true`)
  - explicit private-alpha proxy readiness gate is set (`cef_proxy_apply_gate: true` + `LTOR_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS=1`)
  - CI is unset (`CI` unset)
  - CEF is in an allowed manual/local run context (no `CI`, no `control_port`)
- Default/CI/test path must not apply live CEF proxy settings — `live_cef_proxy_applied: false`, `cef_proxy_apply_performed: false`, `does_not_apply_cef_proxy()` true.
- Do not call live CEF proxy mutation APIs from tests/default runtime — `cef_proxy_mutation_api_called: false`.
- Do not unlock external browsing — `external_browsing_unlocked: false`, `browsing_locked_until_tor_ready: true`.
- Do not add direct clearnet fallback — `direct_clearnet_fallback_allowed: false`.
- Do not add proxy bypass for external traffic — `proxy_bypass_allowed: false`.

Check: `is_cef_proxy_gated_readiness_inert_by_default()` and `does_not_apply_cef_proxy()` in scaffold tests and `check-private-alpha-cef-tor-proxy-gated-readiness-batch.sh` verifies no `CefProxy` mutation, no `TcpStream`, no `std::net`.

## Synthetic Tests Only (Task 4)

- Add/update tests using synthetic inputs only (`crates/ltor-tor/src/private_alpha_cef_tor_proxy_gated_readiness_batch_scaffold.rs:200-380`).
- Tests must not launch CEF — no `CefInitialize`, no `libcef`.
- Tests must not apply live CEF settings — `cef_proxy_apply_performed: false`.
- Tests must not spawn Tor — `ClearedTorRuntimeTestEnv` + synthetic `PrivateAlphaCefTorProxyGatedReadinessRequest`.
- Tests must not probe SOCKS — no `TcpStream::connect`.
- Tests must not open sockets — no `std::net`.
- Tests must not use network — `does_not_apply_cef_proxy()` asserts.
- Use env-lock/test guard patterns for env-sensitive tests (`socks_precondition_missing_blocks_proxy`, `missing_proxy_gate_blocks`, etc.).
- Add tests verifying:
  - missing SOCKS precondition blocks proxy readiness (`socks_precondition_missing`)
  - missing explicit proxy gate blocks proxy apply (`proxy_gate_required`)
  - CI/default runtime remains no-apply (`is_inert_by_default`)
  - control port remains unused (`control_port_used: false`)
  - direct clearnet fallback remains disabled (`direct_clearnet_fallback_allowed: false`)
  - proxy bypass remains disabled (`proxy_bypass_allowed: false`)
  - CEF app launch remains not performed (`cef_app_launched: false` via `cef_proxy_apply_performed: false`)
  - external browsing remains gated/fail-closed (`external_browsing_unlocked: false`)

Coverage:

- `cef_proxy_gated_readiness_remains_inert_by_default`
- `missing_opt_in_blocks_cef_proxy`
- `socks_precondition_missing_blocks_proxy`
- `bootstrap_precondition_missing_blocks_proxy`
- `proxy_gate_required_blocks_apply`
- `all_preconditions_satisfied_still_does_not_apply_on_batch_branch`
- `control_port_set_blocks_proxy`
- `cef_proxy_never_calls_mutation_api`
- `cef_proxy_never_unlocks_browsing`

## Future CEF Proxy Record Template (Task 5)

Added `docs/private-alpha-cef-tor-proxy-record-template.md` — template for a later human-attended CEF proxy readiness record.

It is ready to record:

- command used (`./scripts/run-local-tor-demo.sh --manual-bootstrap-run` + future CEF proxy wrapper)
- gates used (bootstrap + SOCKS + `LTOR_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS=1` + `127.0.0.1:9050` + `CI` unset)
- bootstrap precondition (`pass_limited_bootstrap_observed`)
- SOCKS precondition (`pass_socks_ready`)
- whether CEF proxy apply was attempted (`cef_proxy_apply_attempted`)
- whether CEF proxy configuration was accepted/planned/applied (`cef_proxy_configuration_applied`)
- whether CEF app was launched (`cef_app_launched`)
- whether browsing remained blocked (`browsing_remained_blocked`)
- whether external browsing remained gated (`external_browsing_remained_gated`)
- whether direct clearnet fallback remained disabled (`direct_clearnet_fallback_remained_disabled`)
- whether proxy bypass remained disabled (`proxy_bypass_remained_disabled`)
- whether control port remained unused (`control_port_remained_unused`)
- whether SOCKS remained local-only (`socks_remained_local_only`)
- shutdown/cleanup result (`shutdown_cleanup_result`)
- final category (`pass_cef_proxy_ready` / `fail_cef_proxy_not_applied` / `fail_blocked` / `fail_safety` / `inconclusive`)

Do not fill in fake live results. Template leaves `TBD` until human-attended record branch.

## Check Scripts and Prototype Commands (Task 6)

- Add check script(s) for the CEF Tor-proxy readiness batch: `scripts/check-private-alpha-cef-tor-proxy-gated-readiness-batch.sh` (CI-safe, no CEF, no proxy apply, no SOCKS probe)
- Add check script for the future CEF proxy readiness record template: `scripts/check-private-alpha-cef-tor-proxy-record-template.sh` (CI-safe, no CEF)
- Add prototype commands to `scripts/ltor-prototype.sh`:
  - `private-alpha-cef-tor-proxy-gated-readiness-batch-check` → `check-private-alpha-cef-tor-proxy-gated-readiness-batch.sh`
  - `private-alpha-cef-tor-proxy-record-template-check` → `check-private-alpha-cef-tor-proxy-record-template.sh`

These checks are CI-safe and must not launch CEF, apply proxy settings, probe SOCKS, or use network.

## Cross-Reference Docs (Task 7)

Update conservative cross-references where useful:

- `README.md` — adds CEF proxy batch + template bullets and prototype checks
- `docs/alpha-hardening-checklist.md` — adds rows for `feature/cef-tor-proxy-gated-readiness-batch` and `feature/private-alpha-cef-tor-proxy-record-template`
- `docs/tor-runtime.md` — adds CEF proxy batch paragraph + checks
- `docs/private-alpha-tor-socks-readiness-record.md` — adds downstream link to CEF batch
- `docs/private-alpha-tor-socks-readiness-batch.md` — adds downstream link to CEF batch
- `docs/lethe-browser-rename-notes.md` — notes Lethe Browser identity preserved, internal `ltor` kept, no CyberHealthScore
- CEF runtime/readiness docs — `apps/desktop/cef` etc. remain inert

## Follow-Up Path (Task 8)

Define the next branch as:

- `feature/private-alpha-cef-tor-proxy-readiness-record`

That next branch may perform one human-attended, gated CEF proxy readiness record if all safety gates pass (SOCKS `pass_socks_ready` verified, `LTOR_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS=1`, CI unset, control port unset, CEF manual context). It must verify `socks_precondition_satisfied: true` and `bootstrap_precondition_satisfied: true` before applying CEF proxy config, and must keep browsing NOT RUN, leak NOT RUN, control port NOT USED, direct fallback DISABLED, bypass DISABLED.

Do not perform that live CEF proxy attempt in this branch.

## What Remains NOT PERFORMED / Blocked

| Topic | Status |
|-------|--------|
| CEF proxy apply | **NOT PERFORMED** until next human-attended record |
| CEF app launch | **NOT LAUNCHED** |
| Browsing / leak tests | **NOT RUN** |
| External browsing | **GATED** / fail-closed |
| Direct clearnet fallback | **DISABLED** |
| Proxy bypass | **DISABLED** |
| Control port | **NOT USED** |
| Public release | **BLOCKED** |
| Repo visibility | **private** |
| Downloadable app/release | **BLOCKED** until CEF proxy readiness, app smoke test, and packaging warnings are validated later |

## Strict Safety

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
- Do not rename Lethe Browser.
- Do not rename internal `ltor` crates/modules/scripts/env vars/binaries.
- Do not add CyberHealthScore integration on this branch.

## CI-Safe Doc Checks

```sh
./scripts/ltor-prototype.sh private-alpha-cef-tor-proxy-gated-readiness-batch-check
./scripts/ltor-prototype.sh private-alpha-cef-tor-proxy-record-template-check
./scripts/check-private-alpha-cef-tor-proxy-gated-readiness-batch.sh
./scripts/check-private-alpha-cef-tor-proxy-record-template.sh
```

Validated by `./scripts/check-private-alpha-cef-tor-proxy-gated-readiness-batch.sh` (doc/check only; no CEF, no proxy apply, no network).

Upstream: [private-alpha-tor-socks-readiness-record.md](private-alpha-tor-socks-readiness-record.md), [private-alpha-tor-socks-readiness-batch.md](private-alpha-tor-socks-readiness-batch.md), [private-alpha-tor-bootstrap-manual-run-record-3.md](private-alpha-tor-bootstrap-manual-run-record-3.md), and [tor-runtime.md](tor-runtime.md).
