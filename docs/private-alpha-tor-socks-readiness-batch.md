# L.T.O.R Private-Alpha Tor SOCKS Readiness Batch

L.T.O.R is an **experimental Tor-first privacy browser prototype** in **private alpha**. This document describes a **conservative Tor SOCKS readiness batch after limited Tor bootstrap observation**. Default runtime, CI, session diagnostics, and tests never probe SOCKS and never perform live network calls. The live SOCKS probe path remains gated for a later human-attended record branch.

**This is not a public release.** **Public release remains not ready.** The app remains **experimental**. **Manual validation required**. It does not guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

**Passing this document's check does not mean SOCKS readiness is confirmed, browsing works, or traffic is routed through Tor. Repo remains private. Downloadable app/release remains blocked until SOCKS readiness, CEF proxy, app smoke test, and packaging warnings are validated later.**

## Status: SOCKS Readiness Batch COMPLETED — No Live Probe; SOCKS NOT PROBED

| Aspect | Finding |
|--------|---------|
| Document type | Tor SOCKS readiness batch — **not public release** |
| Recording date | 2026-07-14 |
| Branch | `feature/private-alpha-tor-socks-readiness-batch` |
| Commit SHA (at recording) | `20b7e0a` (from latest `main` — merge of observation-batch) |
| Change type | **Rust scaffold + docs/check** — SOCKS readiness planning; no live probe |
| Previous manual run branch | `feature/private-alpha-tor-bootstrap-manual-run-record-3` |
| Bootstrap precondition | `pass_limited_bootstrap_observed` required — see [private-alpha-tor-bootstrap-manual-run-record-3.md](private-alpha-tor-bootstrap-manual-run-record-3.md) (template) and [private-alpha-tor-bootstrap-observation-batch.md](private-alpha-tor-bootstrap-observation-batch.md) |
| Tor bootstrap previous | **LIMITED OBSERVED** only if manual-run-record-3 supports it — **Tor bootstrap was previously LIMITED OBSERVED only if manual-run-record-3 supports it** |
| This branch live SOCKS probe performed | **NO** — **no live SOCKS probe was performed on this branch** |
| This branch prepares SOCKS readiness only | **YES** — **this branch prepares SOCKS readiness only** |
| SOCKS readiness | **NOT PROBED** — **SOCKS readiness remains NOT PROBED until the next human-attended record branch** |
| Control port | **NOT USED** |
| CEF app | **NOT LAUNCHED** |
| CEF proxy apply | **NOT PERFORMED** |
| Browsing / leak tests | **NOT RUN** |
| External browsing | **GATED** / fail-closed |
| Public release | **BLOCKED** |
| Repo visibility | **private** — repo remains **private** |
| Downloadable app/release | **BLOCKED** — **downloadable app/release remains blocked until SOCKS readiness, CEF proxy, app smoke test, and packaging warnings are validated later** |

**Tor bootstrap was previously LIMITED OBSERVED only if manual-run-record-3 supports it. This branch prepares SOCKS readiness only. No live SOCKS probe was performed on this branch. SOCKS readiness remains NOT PROBED until the next human-attended record branch. Control port remains NOT USED. CEF app remains NOT LAUNCHED. CEF proxy remains NOT PERFORMED. Browsing/leak tests remain NOT RUN. External browsing remains gated/fail-closed. Public release remains BLOCKED. Repo remains private. Downloadable app/release remains blocked until SOCKS readiness, CEF proxy, app smoke test, and packaging warnings are validated later.**

## Preconditions and Status Guard (Task 1)

SOCKS readiness is **only allowed after `pass_limited_bootstrap_observed`**.

- If the previous manual-run record does not prove limited bootstrap observation (`pass_limited_bootstrap_observed`), SOCKS readiness checks must fail or clearly block.
- The scaffold `evaluate_private_alpha_socks_readiness_plan` returns `bootstrap_precondition_missing` with `bootstrap_precondition_satisfied: false` when `bootstrap_limited_observed == false`, regardless of explicit opt-in.
- `plan_tor_runtime_private_alpha_socks_readiness_scaffold()` reports `bootstrap_precondition_required: true` and `live_probe_performed: false` by default; `is_socks_readiness_scaffold_inert_by_default()` is `true` in CI/default.
- All conservative status wording is preserved: `NOT PROBED`, `NOT USED`, `NOT LAUNCHED`, `NOT PERFORMED`, `NOT RUN`, `GATED`, `BLOCKED`.

## SOCKS Readiness Plan (Task 2)

**What “SOCKS readiness” means:**

- Whether a repo-owned, gated Tor process can expose the expected local SOCKS endpoint (`127.0.0.1:9050`) after bootstrap, without yet proving browsing.

**What it does NOT mean:**

- SOCKS readiness is **not browsing**.
- SOCKS readiness is **not anonymity validation**.
- SOCKS readiness is **not leak testing** (no IP/DNS/WebRTC).
- SOCKS readiness is **not public-release readiness**.
- SOCKS readiness is **not downloadable-app readiness**.

SOCKS readiness only checks whether a repo-owned, gated Tor process can expose the expected local SOCKS endpoint after bootstrap. It does not open external network streams, does not validate anonymity, and does not unlock browsing. See `crates/ltor-tor/src/private_alpha_tor_socks_readiness_scaffold.rs:1-15` and `docs/private-alpha-tor-socks-readiness-record-template.md`.

**Why this batch is docs/scaffold only:** The live probe requires a human-attended gated Tor daemon (same gates as bootstrap: `LTOR_RUN_TOR_RUNTIME_TESTS=1`, `LTOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTE=1`, `LTOR_PRIVATE_ALPHA_MANUAL_VALIDATION_ACKNOWLEDGED=1`, `LTOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_ATTEMPT=1`, `LTOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_ENABLE=1`, `LTOR_TOR_BINARY`, approved `LTOR_TOR_DATA_DIR`, `127.0.0.1:9050`, control port unset, CEF proxy unset, CI unset). This batch prepares the plan without performing the probe.

## SOCKS Readiness Scaffold (Task 3)

- Add an inert or gated Rust scaffold for SOCKS readiness evaluation (`crates/ltor-tor/src/private_alpha_tor_socks_readiness_scaffold.rs`).
- The default/CI/test path must not connect to SOCKS — `socks_port_probed: false`, `tor_socks_port_probed: false`, no `TcpStream`/`UdpSocket`/`std::net`.
- It must not perform external network calls — `does_not_probe_or_use_network()` is true by default.
- It must not use DNS, HTTP, WebRTC, CEF, browser APIs, or public IP checks — no `reqwest`/`hyper`/`WebRTC`.
- It must not query Tor control port — `control_port_used: false`, `control_port_queried: false`.
- It must not unlock external browsing — `external_browsing_unlocked: false`, `browsing_locked_until_tor_ready` style.
- It must not add proxy bypass or clearnet fallback — `proxy_bypass_allowed: false`, `direct_clearnet_fallback_allowed: false`.
- It must remain opt-in and private-alpha only — requires `LTOR_RUN_TOR_RUNTIME_TESTS=1` + `bootstrap_limited_observed: true`; otherwise `explicit_opt_in_required` or `bootstrap_precondition_missing`.

Check: `does_not_probe_or_use_network()` is used in scaffold tests and `check-private-alpha-tor-socks-readiness-batch.sh` verifies no `TcpStream` in source.

## Synthetic Tests Only (Task 4)

- Add or update tests using synthetic inputs only (`crates/ltor-tor/src/private_alpha_tor_socks_readiness_scaffold.rs:200-380`).
- Tests must not spawn Tor — `ClearedTorRuntimeTestEnv` + `evaluate_private_alpha_socks_readiness_plan` with synthetic `PrivateAlphaSocksReadinessPlanRequest`.
- Tests must not connect to `127.0.0.1:9050` — no `TcpStream::connect`.
- Tests must not open sockets — no `std::net`.
- Tests must not use network — `does_not_probe_or_use_network()` asserts.
- Tests must not launch CEF — no CEF imports.
- Tests must not apply proxy settings — `cef_proxy_apply_performed: false`.
- Use existing env-lock/test guard patterns, especially `ClearedTorRuntimeTestEnv`, for env-sensitive tests (`bootstrap_precondition_missing_blocks_socks`, etc.).

Coverage:

- `socks_readiness_scaffold_remains_inert_by_default`
- `missing_opt_in_blocks_socks_plan`
- `bootstrap_precondition_missing_blocks_socks`
- `bootstrap_precondition_satisfied_allows_planned_but_not_probe`
- `live_probe_gate_still_does_not_perform_probe_on_batch_branch`
- `control_port_set_is_denied_even_when_bootstrap_satisfied`
- `socks_readiness_never_uses_network_apis`
- `socks_readiness_never_touches_cef_or_browsing`

## Future Human-Attended SOCKS Record Template (Task 5)

Added `docs/private-alpha-tor-socks-readiness-record-template.md` — template for a later human-attended SOCKS readiness record.

It is ready to record:

- command used (`./scripts/run-local-tor-demo.sh --manual-bootstrap-run` + future `--socks-readiness` wrapper or same binary with SOCKS gate)
- gates used (all 8 gates + `LTOR_TOR_SOCKS_HOST`/`PORT`)
- bootstrap precondition (`pass_limited_bootstrap_observed` true/false)
- whether SOCKS probe was attempted (`live_socks_probe_performed`)
- whether endpoint was reachable (`socks_port_probed` / `socks_endpoint_planned`)
- whether probe was local-only (`127.0.0.1:9050`, no external host)
- whether external network was avoided (`direct_clearnet_fallback_allowed: false`)
- whether control port remained unused (`control_port_used: false`)
- whether CEF remained unlaunched (`cef_proxy_apply_performed: false`)
- whether browsing/leak tests remained not run (`external_browsing_unlocked: false`)
- shutdown/cleanup result (`data_dir_removal_attempted`, `process_signal_sent`)
- final category (`pass_socks_ready` / `fail_socks_unreachable` / `fail_blocked` / `fail_safety` / `inconclusive_no_output` etc.)

Do not fill in fake live results. Template leaves `TBD` until human-attended record branch.

## Check Scripts and Prototype Commands (Task 6)

- Add check script(s) for the SOCKS readiness batch: `scripts/check-private-alpha-tor-socks-readiness-batch.sh` (CI-safe, no probe)
- Add check script for the future SOCKS record template: `scripts/check-private-alpha-tor-socks-readiness-record-template.sh` (CI-safe, no probe)
- Add prototype commands to `scripts/ltor-prototype.sh`:
  - `private-alpha-tor-socks-readiness-batch-check` → `check-private-alpha-tor-socks-readiness-batch.sh`
  - `private-alpha-tor-socks-readiness-record-template-check` → `check-private-alpha-tor-socks-readiness-record-template.sh`

These checks are CI-safe and must not probe SOCKS or network (`grep -q TcpStream` guard).

## Cross-Reference Docs (Task 7)

Update conservative cross-references where useful:

- `README.md` — adds SOCKS readiness batch + template bullets and prototype checks
- `docs/alpha-hardening-checklist.md` — adds rows for `feature/private-alpha-tor-socks-readiness-batch` and `feature/private-alpha-tor-socks-readiness-record-template`
- `docs/tor-runtime.md` — adds SOCKS batch paragraph + checks
- `docs/private-alpha-tor-bootstrap-manual-run-record-3.md` — not yet merged; template references `private-alpha-tor-bootstrap-manual-run-record-3-template.md` and this batch
- `docs/private-alpha-tor-bootstrap-observation-batch.md` — adds downstream link to SOCKS batch
- `docs/private-alpha-tor-bootstrap-live-run-execution-scaffold.md` — adds downstream link to SOCKS batch

## Follow-Up Path (Task 8)

Define the next branch as:

- `feature/private-alpha-tor-socks-readiness-record`

That next branch may perform one human-attended gated local-only SOCKS readiness attempt if all safety gates pass (plan command first, then execute with `pass_limited_bootstrap_observed` precondition verified at runtime). It must verify `bootstrap_precondition_satisfied: true` before probing `127.0.0.1:9050` local-only, and must keep control port NOT USED, CEF NOT LAUNCHED, browsing NOT RUN.

Do not perform that live SOCKS attempt in this branch.

## What Remains NOT PROBED / Blocked

| Topic | Status |
|-------|--------|
| SOCKS readiness | **NOT PROBED** until next human-attended record |
| Control port | **NOT USED** |
| CEF app | **NOT LAUNCHED** |
| CEF proxy apply | **NOT PERFORMED** |
| Browsing / leak tests | **NOT RUN** |
| External browsing | **GATED** / fail-closed |
| Public release | **BLOCKED** |
| Repo visibility | **private** |
| Downloadable app/release | **BLOCKED** until SOCKS readiness, CEF proxy, app smoke test, and packaging warnings are validated later |

## Strict Safety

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
- Do not rename L.T.O.R to Nox yet.
- Do not use AppleScript, osascript, System Events, Accessibility automation, GUI automation, Keychain automation, or lldb.
- Do not ask for macOS permissions.

## CI-Safe Doc Checks

```sh
./scripts/ltor-prototype.sh private-alpha-tor-socks-readiness-batch-check
./scripts/ltor-prototype.sh private-alpha-tor-socks-readiness-record-template-check
./scripts/check-private-alpha-tor-socks-readiness-batch.sh
./scripts/check-private-alpha-tor-socks-readiness-record-template.sh
```

Validated by `./scripts/check-private-alpha-tor-socks-readiness-batch.sh` (doc/check only; no Tor launch, no SOCKS probe, no network).

Upstream: [private-alpha-tor-bootstrap-manual-run-record-3-template.md](private-alpha-tor-bootstrap-manual-run-record-3-template.md), [private-alpha-tor-bootstrap-observation-batch.md](private-alpha-tor-bootstrap-observation-batch.md), [private-alpha-tor-bootstrap-manual-run-record-2.md](private-alpha-tor-bootstrap-manual-run-record-2.md), [private-alpha-tor-bootstrap-live-run-execution-scaffold.md](private-alpha-tor-bootstrap-live-run-execution-scaffold.md), and [tor-runtime.md](tor-runtime.md).
