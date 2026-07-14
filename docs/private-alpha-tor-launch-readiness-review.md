# L.T.O.R Private-Alpha Tor Launch Readiness Review

L.T.O.R is an **experimental Tor-first privacy browser prototype** in **private alpha**. This document is a **readiness review only** — it assesses whether the existing Tor launch scaffold is sufficiently gated and documented to plan a future **explicit opt-in** manual Tor launch branch. It does **not** launch Tor, connect to Tor, query the control port, probe SOCKS, apply CEF proxy live, or enable external browsing.

**This is not a public release.** **Public release remains not ready.** The app remains **experimental**. **Manual validation required**. It does not guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

**Passing this review's doc check does not mean Tor works, browsing works, or traffic is routed through Tor.**

## Status: Tor Launch Readiness Review (No Launch Performed)

| Aspect | Finding |
|--------|---------|
| Document type | Tor launch readiness review — **not public release** |
| Recording date | 2026-07-14 |
| Public release decision | **BLOCKED** — **NOT READY FOR PUBLIC RELEASE** |
| Local first-window run | **LIMITED CONFIRMED** — this developer machine only (see [private-alpha-local-first-window-confirmation-summary.md](private-alpha-local-first-window-confirmation-summary.md)) |
| Tor launch | **NOT ATTEMPTED** on this branch |
| Tor bootstrap | **NOT CONFIRMED** |
| Tor binary local prerequisite | previously configured via `LTOR_TOR_BINARY` (developer-supplied; not bundled; not launched here) |
| CEF proxy apply | **NOT PERFORMED** |
| External browsing | **GATED** / fail-closed |
| Leak safety | **NOT CONFIRMED** |
| Anonymity | **NOT CLAIMED** |
| Tor launch scaffold | **READY FOR REVIEW** |
| Explicit opt-in launch planning | **READY FOR EXPLICIT OPT-IN PLANNING** (separate branch; no launch on this branch) |
| Live Tor spawn execution | **BLOCKED** at execution boundary |

**Tor launch is still NOT ATTEMPTED. Public release remains BLOCKED.**

## Prior Context

The latest completed branch recorded a successful **limited local first-window confirmation**:

- L.T.O.R CEF Dev opened; packaged local locked start page loaded.
- Page displayed: `Browsing locked — Tor-first routing pending`.
- No macOS Keychain / Chromium Safe Storage prompt appeared.
- User manually closed the app; `shutdown_clean: true`, `shutdown_outcome: user_closed_window`.
- Tor launch remained **NOT ATTEMPTED**; CEF proxy apply remained **NOT PERFORMED**; external browsing remained gated/fail-closed.

That confirmation does **not** authorize Tor launch without separate explicit opt-in gates.

## What This Review Answers

| Question | Answer |
|----------|--------|
| What is currently ready for Tor launch? | Env parsing, deterministic no-spawn launch plans, opt-in launch command scaffold, process-supervision planning, proxy apply guard/dry-run, browsing unlock gate, test env lock, extensive docs/checks — all **READY FOR REVIEW** |
| What remains blocked? | Live spawn (`tor_spawn_enabled()` always `false`; execution boundary `execution_blocked: true`), Tor bootstrap, CEF proxy live apply, external browsing unlock, bundled Tor binary, network/leak validation |
| What explicit opt-in gates must exist before launching Tor? | See [Explicit Opt-In Gates](#explicit-opt-in-gates-before-any-live-tor-launch) |
| What evidence is still missing? | Live Tor bootstrap observation, attended manual Tor launch record, CEF proxy apply after Tor readiness, no leak/DNS/WebRTC/SOCKS/control-port evidence |
| What validation is allowed without launching Tor? | CI-safe doc/check scripts, `--check-only` / `--plan` dry-run reports, env wire-up diagnostics (binary path presence only) |
| What must remain fail-closed? | Spawn by default, proxy apply by default, external browsing, clearnet fallback, proxy bypass, control-port connection, network/leak tests in CI |

## Review Area 1: Tor Runtime Scaffold (`crates/ltor-tor`)

### Ready (scaffolded / documented)

| Item | Status | Notes |
|------|--------|-------|
| Env handling | **READY FOR REVIEW** | `LTOR_TOR_BINARY`, `LTOR_RUN_TOR_RUNTIME_TESTS`, `LTOR_TOR_SOCKS_HOST`/`PORT`, `LTOR_TOR_CONTROL_PORT` (passive only), `LTOR_TOR_DATA_DIR` |
| Binary path detection | **READY FOR REVIEW** | Passive `LTOR_TOR_BINARY` labeling; local prerequisite previously detected at `/Users/larborja/Developer/ltor-local-prereqs/tor/tor/tor` |
| Deterministic launch plan | **READY FOR REVIEW** | `build_launch_plan()` — no spawn; validates loopback SOCKS + approved temp data dir + binary when opted in |
| Opt-in launch command | **READY FOR REVIEW** | `plan_tor_opt_in_launch_command()` — disabled by default; `spawn_attempted: false`; `manual_validation_only: true` |
| Test env lock | **READY FOR REVIEW** | `test_env_lock.rs` — `ClearedTorRuntimeTestEnv` isolates opt-in env in unit tests |
| Process supervision planning | **READY FOR REVIEW** | `TorProcessManager::start()` returns not-implemented; no fake success |
| Live-spawn gate ladder | **READY FOR REVIEW** | Full private-alpha chain from launch plan review through execution boundary, bootstrap readiness, shutdown cleanup |
| Documentation | **READY FOR REVIEW** | [tor-runtime.md](tor-runtime.md), [tor-proxy-settings.md](tor-proxy-settings.md), [private-alpha-local-tor-env-wire-up.md](private-alpha-local-tor-env-wire-up.md) |

### Blocked / gated

| Item | Status | Notes |
|------|--------|-------|
| `tor_spawn_enabled()` | **BLOCKED** | Always returns `false` (`crates/ltor-tor/src/runtime.rs`) |
| Live spawn execution boundary | **BLOCKED** | `attempt_private_alpha_live_spawn_execution_opt_in_boundary()` returns `execution_blocked: true` even with explicit opt-in |
| Tor process spawn | **NOT ATTEMPTED** | No `Command::spawn` wiring behind boundary |
| Tor bootstrap | **NOT CONFIRMED** | Bootstrap check mode scaffold-only |
| Bundled Tor binary | **BLOCKED** | Developer-supplied only; not in git |

## Review Area 2: CEF Tor Proxy Scaffolds

### Ready (scaffolded / documented)

| Item | Status | Notes |
|------|--------|-------|
| Tor readiness gate | **READY FOR REVIEW** | `plan_tor_readiness_gated_runtime` — default `not_ready` |
| Proxy apply guard | **READY FOR REVIEW** | `plan_cef_proxy_apply_readiness_guard()` — guarded and inert by default |
| Proxy dry-run report | **READY FOR REVIEW** | `proxy_apply_dry_run_report.rs` — planned settings only |
| Opt-in manual proxy path | **READY FOR REVIEW** | `proxy_apply_opt_in_manual_path.rs` — multiply gated |
| Gated live readiness | **READY FOR REVIEW** | `attempt_cef_tor_proxy_apply_gated_live_readiness()` — `#[cfg(not(test))]`; label-only even when all gates pass |
| External browsing unlock gate | **READY FOR REVIEW** | `cef_external_browsing_tor_gated_unlock.rs` — fails closed without live Tor + proxy apply |
| No clearnet fallback | **GATED** | `direct_clearnet_fallback_allowed: false` invariant across guard/unlock modules |
| No proxy bypass | **GATED** | `proxy_bypass_allowed: false` invariant across guard/unlock modules |

### Blocked / gated

| Item | Status | Notes |
|------|--------|-------|
| CEF proxy apply live | **NOT PERFORMED** | `cef_proxy_apply_performed: false`; `cef_proxy_mutation_api_called: false` |
| External browsing | **GATED** / fail-closed | `cef_policy_allows_external_browsing: false` per [cef-enforcement-plan.md](cef-enforcement-plan.md) |
| CEF proxy before browsing unlock | **GATED** | Proxy apply remains disabled until Tor readiness separately verified |

## Review Area 3: Key Documentation Cross-Check

| Document | Tor-relevant finding |
|----------|---------------------|
| [tor-runtime.md](tor-runtime.md) | Scaffold does not spawn Tor; opt-in via `LTOR_RUN_TOR_RUNTIME_TESTS=1` + `LTOR_TOR_BINARY`; approved temp data dir strategy documented |
| [cef-enforcement-plan.md](cef-enforcement-plan.md) | Tor must reach bootstrap_complete before navigation unlock; `tor_bootstrap_check_mode: scaffold_only`; `cef_proxy_applied_to_command_line: false`; no clearnet fallback; no proxy bypass |
| [local-alpha-runtime-validation.md](local-alpha-runtime-validation.md) | CI is static/dry-run only; `tor_spawn_attempted: false`; `cef_proxy_apply_performed: false` |
| [private-alpha-local-first-window-confirmation-summary.md](private-alpha-local-first-window-confirmation-summary.md) | LIMITED CONFIRMED first window; Tor **NOT ATTEMPTED**; browsing locked page observed |
| [private-alpha-local-app-confirmation.md](private-alpha-local-app-confirmation.md) | Full app **NOT CONFIRMED**; public release **BLOCKED** |

## Review Area 4: Manual Prerequisite State

| Prerequisite | Status |
|--------------|--------|
| `LTOR_TOR_BINARY` | previously configured: `/Users/larborja/Developer/ltor-local-prereqs/tor/tor/tor` (executable; local developer only) |
| `LTOR_CEF_ROOT` | previously configured (local developer only; not launched on this branch) |
| Tor binary bundled in git | **BLOCKED** — not bundled |
| Public release Tor/CEF packaging | **NOT READY FOR PUBLIC RELEASE** — end users should not need separate downloads long-term, but that is out of scope here |

This branch does **not** launch or execute the Tor binary. Prerequisite presence is historical/local only.

## Explicit Opt-In Gates Before Any Live Tor Launch

A future live Tor launch branch must require **all** of the following before any spawn attempt:

1. **Explicit opt-in env gate:** `LTOR_RUN_TOR_RUNTIME_TESTS=1` (`tor_runtime_tests_enabled()`).
2. **Tor binary path:** `LTOR_TOR_BINARY` set to an existing, executable, developer-supplied binary (not bundled).
3. **Manual validation acknowledged:** human-attended checkpoints completed and recorded.
4. **Data directory strategy:** `LTOR_TOR_DATA_DIR` under approved temp path with `ltor-tor-runtime` prefix (documented in [tor-runtime.md](tor-runtime.md)).
5. **SOCKS port strategy:** loopback-only (`127.0.0.1:9050` default); documented and validated.
6. **Control port:** remains disabled unless deliberately required and separately reviewed (passive detection only today).
7. **Process lifecycle/shutdown cleanup:** documented and gated before live spawn.
8. **No external browsing unlock** during launch-only validation.
9. **CEF proxy apply remains disabled** until Tor readiness is separately verified.
10. **No network/leak/DNS/WebRTC/SOCKS/control-port validation by default.**
11. **CI remains Tor-free** — manual launch commands must not be added to CI.
12. **Public release remains blocked.**

Even when all gates pass in scaffold code today, the live execution boundary remains **BLOCKED** and proxy apply remains label-only.

## Missing Evidence (Still Required Before Tor Works Claims)

- Live Tor process spawn never attempted or observed.
- Tor bootstrap (`Bootstrapped 100%` or equivalent) never confirmed.
- SOCKS reachability never probed (and must not be probed on this branch).
- CEF proxy settings never applied live to a browser instance.
- External browsing never unlocked.
- No leak/DNS/WebRTC validation evidence.
- No attended manual Tor launch result record.

## What Must Remain Fail-Closed

- Tor spawn by default (`tor_spawn_enabled(): false`).
- CEF proxy apply by default (`cef_proxy_apply_performed: false`).
- External browsing locked until Tor readiness + proxy apply separately verified.
- No direct clearnet fallback (`direct_clearnet_fallback_allowed: false`).
- No proxy bypass (`proxy_bypass_allowed: false`).
- No control-port connection in normal validation.
- No network/leak tests in CI.
- No Keychain read/write.
- No anonymity, browsing, leak-safety, or production-readiness claims.

## Validation Allowed Without Launching Tor

CI-safe and permitted on this branch:

- `./scripts/check-private-alpha-local-tor-env-wire-up.sh` (doc-check; optional `--local-diagnostics` for binary presence only)
- `./scripts/run-local-tor-demo.sh --check-only` / `--plan` (dry-run planning only)
- `./scripts/check-cef-proxy-apply-dry-run-report.sh`
- `./scripts/check-cef-tor-proxy-apply-gated-live-readiness.sh`
- `./scripts/check-local-alpha-runtime-validation.sh`
- `cargo test` with `env -u LTOR_TOR_BINARY -u LTOR_CEF_ROOT` (test env lock prevents opt-in leakage)

Not permitted on this branch: live Tor launch, SOCKS probe, control-port query, CEF app launch for browsing, network/leak tests.

## Readiness Conclusion

| Area | Verdict |
|------|---------|
| Tor runtime scaffold completeness | **READY FOR REVIEW** — extensive gated scaffold present |
| Explicit opt-in launch planning | **READY FOR EXPLICIT OPT-IN PLANNING** — next branch may document the manual opt-in sequence |
| Live Tor launch | **BLOCKED** — execution boundary blocks spawn; not ready for unattended launch |
| Tor bootstrap | **NOT CONFIRMED** |
| CEF proxy apply | **NOT PERFORMED** |
| External browsing | **GATED** |
| Public release | **BLOCKED** / **NOT READY FOR PUBLIC RELEASE** |

The scaffold is sufficiently complete and consistently fail-closed to proceed to a **manual opt-in launch plan** branch. That branch must remain launch-planning/attempt only with explicit human opt-in — not a browsing or leak-validation branch.

## What This Review Does Not Do / Does Not Confirm

This review does **not**:

- launch Tor, connect to Tor, query the control port, or probe SOCKS
- apply CEF proxy settings live or enable external browsing
- run DNS/IP/WebRTC/leak tests or fetch resources
- claim Tor works, browsing works, traffic is routed through Tor, leak safety, anonymity, or production readiness
- unblock public release
- bundle Tor or CEF in git

## Stop / Fail-Closed Conditions

Stop and record honestly if:

- Launching Tor on this readiness-review branch → **stop**
- Claiming Tor bootstrap, browsing, leak safety, or anonymity → **stop**
- Applying CEF proxy live or unlocking external browsing → **stop**
- Adding Tor launch to CI → **stop**
- Weakening default-deny hardening, clearnet fallback, or proxy bypass → **stop**
- Claiming public release readiness → **stop**

## Follow-Up Branch

Recommended next branch: `feature/private-alpha-tor-launch-manual-opt-in-plan`

That branch should document the exact human-attended manual opt-in Tor launch sequence (env vars, expected diagnostics, honest pass/fail recording, shutdown cleanup) without claiming browsing readiness, leak safety, anonymity, production readiness, or public release readiness.

**Downstream:** Manual opt-in launch plan documented in [private-alpha-tor-launch-manual-opt-in-plan.md](private-alpha-tor-launch-manual-opt-in-plan.md). Attempt recorded as **BLOCKED BY EXECUTION BOUNDARY** in [private-alpha-tor-launch-manual-opt-in-attempt.md](private-alpha-tor-launch-manual-opt-in-attempt.md) (Tor NOT ATTEMPTED).

Use `feature/private-alpha-tor-launch-readiness-blockers` only if a follow-up review finds gate inconsistencies (e.g. a live path reachable in CI/default, or missing invariant enforcement).

## Public Release Remains Blocked

Public release remains **BLOCKED** / **NOT READY FOR PUBLIC RELEASE**. Distribution blockers still apply. This review does **not** change the public release decision.

Upstream records: [private-alpha-local-first-window-confirmation-summary.md](private-alpha-local-first-window-confirmation-summary.md), [tor-runtime.md](tor-runtime.md), [cef-enforcement-plan.md](cef-enforcement-plan.md), and [local-alpha-runtime-validation.md](local-alpha-runtime-validation.md).

## CI-Safe Doc Check

```sh
./scripts/ltor-prototype.sh private-alpha-tor-launch-readiness-review-check
./scripts/ltor-prototype.sh private-alpha-local-first-window-confirmation-summary-check
```

Validated by `./scripts/check-private-alpha-tor-launch-readiness-review.sh` (doc-check only; no Tor launch, connect, control port, SOCKS probe, CEF launch, app open, network, signing, notarization, packaging, publishing, downloading, or release actions).
