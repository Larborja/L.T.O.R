# Tor Runtime Manual Validation Plan

L.T.O.R is an **experimental Tor-first privacy browser prototype** in **private alpha**. This is an **experimental prototype** — manual validation is required before any Tor launch or browsing unlock claims. This document describes the **local-only manual validation path** for Tor launch, readiness, and CEF proxy planning **later** — when a developer or private-alpha tester explicitly opts in on their own machine.

This branch is **docs/diagnostics/check-only**. It does **not** perform live validation, spawn Tor, connect to Tor, apply CEF proxy settings, unlock external browsing, or run DNS/network/leak tests.

**Manual validation required.** This plan does **not** guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

See also:

- [tor-runtime.md](tor-runtime.md) — runtime env gates and launch planning scaffold
- [local-alpha-runtime-validation.md](local-alpha-runtime-validation.md) — broader private-alpha validation workflow
- [tor-proxy-settings.md](tor-proxy-settings.md) — planned CEF Tor SOCKS settings
- [runtime-leak-validation.md](runtime-leak-validation.md) — DNS/leak manual validation (deferred)
- [tor-runtime-supervision-plan.md](tor-runtime-supervision-plan.md) — future supervision wiring

## What This Branch Does Not Do

This branch and its CI-safe check command **do not**:

- does not bundle Tor
- does not launch Tor
- does not connect to Tor
- does not use Tor control port
- does not make DNS/network/leak tests
- does not apply CEF proxy settings
- does not unlock external browsing
- add direct clearnet fallback
- add proxy bypass rules for external traffic
- add signing/notarization/release automation

Normal CI remains **CEF-free, Tor-free, network-free, signing-free**.

## CI-Safe Check Command

Validate plan documentation and diagnostics labels only (no Tor, no network):

```sh
./scripts/ltor-prototype.sh tor-runtime-manual-validation-plan-check
# or
./scripts/check-tor-runtime-manual-validation-plan.sh
```

Rust diagnostics (labels only):

```rust
ltor_tor::plan_tor_runtime_manual_validation()
BrowserSession::tor_runtime_manual_validation_plan_diagnostics()
```

## Prerequisites

Local manual validation **later** (not in normal CI) may require:

1. **Developer-installed Tor binary** on the local machine — L.T.O.R does **not** bundle Tor
2. **Developer-installed CEF SDK** for optional local CEF window validation — L.T.O.R does **not** bundle CEF SDK in CI
3. **Private-alpha validation results template**: [templates/local-alpha-runtime-validation-results.md](templates/local-alpha-runtime-validation-results.md)
4. Understanding that all current scaffolds are **locked/default-deny** until future branches explicitly wire live behavior

Record machine, OS, L.T.O.R version, Tor version (if used), and date in validation notes.

## Explicit Env Gates

Documented opt-in env gates (not required by default; not enabled in CI):

| Variable | Purpose | Default |
|----------|---------|---------|
| `LTOR_RUN_TOR_RUNTIME_TESTS=1` | Explicit opt-in for runtime launch **planning** tests | unset |
| `LTOR_TOR_BINARY=/path/to/tor` | Explicit Tor binary path for local planning/detection labels | unset |
| `LTOR_TOR_SOCKS_HOST` | Optional SOCKS host override (local validation only) | `127.0.0.1` |
| `LTOR_TOR_SOCKS_PORT` | Optional SOCKS port override (local validation only) | `9050` |
| `LTOR_TOR_CONTROL_PORT` | Passive config label only — **control port not used** by default | unset |
| `LTOR_TOR_DATA_DIR` | Approved temp/local dev data dir prefix (`ltor-tor-runtime`) | unset |

Separate opt-in paths (documented elsewhere; not part of this plan's live execution):

- `LTOR_RUN_TOR_CONNECTIVITY_TESTS=1` — optional SOCKS reachability probe (local only)
- `LTOR_TOR_READINESS_FROM_STATUS=1` — local readiness wiring from status JSON (no spawn)

Setting env labels locally may change **planning labels** to `env_labels_present_planning_only`. It does **not** authorize Tor spawn, connect, CEF proxy apply, or external browsing unlock in this scaffold.

## Expected Diagnostics Before Opt-In

With no Tor env vars set (default CI and default runtime), expect:

| Diagnostic | Expected value | Meaning |
|------------|----------------|---------|
| `tor_manual_validation_plan_enabled` | `true` | Plan scaffold present |
| `tor_manual_validation_plan_phase` | `documented_only` | Docs/labels only |
| `tor_manual_validation_required` | `true` | Manual pass required later |
| `tor_binary_bundled` | `false` | No bundled Tor |
| `tor_binary_path_label` | `not_configured` | No binary path required |
| `tor_runtime_tests_opt_in_enabled` | `false` | No runtime test opt-in |
| `tor_spawn_in_default_runtime` | `false` | No Tor spawn |
| `tor_connect_attempted` | `false` | No connection attempted |
| `tor_control_port_used` | `false` | Control port not used |
| `network_validation_performed` | `false` | No network tests in CI |
| `dns_leak_validation_deferred` | `true` | DNS/leak checks deferred |
| `tor_readiness_gate_enabled` | `true` | Readiness gate active as diagnostics |
| `tor_readiness_current_state` | `not_ready` | Tor not ready by default |
| `cef_proxy_live_apply_enabled` | `false` | CEF proxy not live-applied |
| `cef_proxy_apply_blocked_until_tor_ready` | `true` | Proxy apply blocked |
| `external_navigation_blocked_until_tor_ready` | `true` | External browsing blocked |
| `external_browsing_unlocked` | `false` | Browsing remains locked |
| `direct_clearnet_fallback_allowed` | `false` | No clearnet fallback |
| `proxy_bypass_allowed` | `false` | No proxy bypass rules |
| `tor_local_launch_enabled_by_default` | `false` | Opt-in local launch disabled |
| `tor_local_launch_state` | `launch_blocked_by_default` | Launch blocked |
| `tor_opt_in_launch_command_enabled_by_default` | `false` | Launch command disabled |
| `tor_opt_in_launch_command_state` | `launch_blocked_by_default` | Command blocked |

Session APIs to inspect (no side effects):

- `BrowserSession::tor_runtime_manual_validation_plan_diagnostics()`
- `BrowserSession::tor_detection_diagnostics()`
- `BrowserSession::tor_readiness_gated_runtime_diagnostics()`
- `BrowserSession::cef_tor_proxy_settings_policy_diagnostics()`
- `BrowserSession::cef_tor_readiness_gate_diagnostics()`
- `BrowserSession::cef_tor_opt_in_launch_diagnostics()`
- `BrowserSession::cef_tor_opt_in_launch_command_diagnostics()`

## Expected Diagnostics With Env Labels Present

When a developer sets env labels locally (still **no spawn/connect** from this scaffold):

```sh
export LTOR_TOR_BINARY=/path/to/local/tor
export LTOR_RUN_TOR_RUNTIME_TESTS=1
```

Expect planning label changes only:

| Diagnostic | Expected shift |
|------------|----------------|
| `tor_manual_validation_plan_phase` | `env_labels_present_planning_only` |
| `tor_runtime_tests_opt_in_enabled` | `true` |
| `tor_binary_path_label` | `configured_missing` or `detected` (passive file check only) |
| `tor_opt_in_launch_command_state` | may become `command_planned` when both gates set |

Still expect all blocked fields to remain blocked:

- `tor_spawn_in_default_runtime: false`
- `tor_connect_attempted: false`
- `tor_control_port_used: false`
- `network_validation_performed: false`
- `cef_proxy_live_apply_enabled: false`
- `external_browsing_unlocked: false`
- `direct_clearnet_fallback_allowed: false`
- `proxy_bypass_allowed: false`

## Expected CEF Summary Fields

When running local CEF demo diagnostics (optional; requires local SDK), confirm locked scaffold fields in runtime summary:

**Tor proxy settings (planned, not applied):**

- `cef_tor_proxy_live_apply_enabled: false`
- `cef_tor_proxy_settings_planned: true`
- `cef_tor_proxy_no_clearnet_fallback: true`
- `cef_tor_proxy_bypass_list_empty: true`
- `cef_tor_proxy_dns_leak_warning_present: true`

**Tor readiness gate:**

- `tor_readiness_gate_enabled: true`
- `cef_proxy_apply_blocked_until_tor_ready: true`
- `external_navigation_blocked_until_tor_ready: true`
- `direct_clearnet_fallback_allowed: false`
- `proxy_bypass_allowed: false`
- `manual_validation_required: true`

**Opt-in launch scaffolds:**

- `tor_local_launch_enabled_by_default: false`
- `tor_spawn_attempted: false`
- `tor_opt_in_launch_command_enabled_by_default: false`
- `tor_opt_in_launch_spawn_attempted: false`

Local CEF checks (CI-safe dry-runs where noted):

```sh
./scripts/run-local-cef-demo.sh --proxy-check      # CI-safe Tor proxy settings dry-run
./scripts/run-local-cef-demo.sh --check-only       # CI-safe scaffold check
```

## What Must Remain Blocked

During private-alpha manual validation, record that the following **remained blocked** unless a **future branch** explicitly documents otherwise:

| Behavior | Must remain blocked in this phase |
|----------|-----------------------------------|
| Tor auto-launch | yes |
| Tor spawn in CI/default runtime | yes |
| Connection to Tor | yes |
| Tor control port use | yes |
| Live CEF proxy apply | yes |
| External browsing unlock | yes |
| Direct clearnet fallback | yes |
| Proxy bypass for external traffic | yes |
| DNS/network/leak automated tests in CI | yes |
| Request/resource external loads | yes (existing default-deny) |
| Navigation to external origins | yes (packaged start page only) |
| Cookie/storage/service-worker/extension persistence | yes (existing default-deny) |

## DNS Leak Risk / Manual Validation Checklist

DNS and resolver leak validation is **documented for later** — not automated in this branch.

When performing a **future local manual pass** (outside CI), record observation-only items aligned with [runtime-leak-validation.md](runtime-leak-validation.md):

- [ ] Confirm `cef_tor_proxy_dns_leak_warning_present: true` in diagnostics
- [ ] Confirm `dns_leak_validation_deferred: true` in manual validation plan diagnostics
- [ ] Manually observe whether host resolver / DNS paths behave as expected when CEF runs locally
- [ ] Record pass/fail/not-run — **does not prove leak-free behavior**
- [ ] Note limitations and deferrals explicitly in validation results template

## Private-Alpha Validation Notes

Record in [templates/local-alpha-runtime-validation-results.md](templates/local-alpha-runtime-validation-results.md):

1. Date, tester, L.T.O.R version/tag, OS
2. Whether validation was local-only (not CI)
3. Env gates used (if any) — list explicitly
4. Snapshot of `tor_runtime_manual_validation_plan_diagnostics()` key fields
5. CEF runtime summary fields observed (if local CEF run performed)
6. Confirmation that external browsing remained locked
7. Confirmation that CEF proxy was not live-applied
8. DNS/leak section: not-run / observation-only / limitations noted
9. Statement: **does not guarantee anonymity; not production ready**

Safe wording only. Do not claim public release readiness, audited anonymity, or high-risk browsing suitability.

## Deferred to Later Branches

Explicitly **not** in scope for this branch:

- Live Tor process spawn and supervision
- Tor control-port bootstrap parsing
- Live CEF `--proxy-server` application
- External browsing unlock gated on verified Tor-only routing
- Automated DNS/leak test harness in CI
- Bundled Tor binary or CEF SDK in artifacts
- Signing, notarization, GitHub release automation

Future branches must preserve default-deny scaffolds until each unlock is deliberately implemented and manually validated.

## Related Commands

| Command | Purpose |
|---------|---------|
| `./scripts/ltor-prototype.sh tor-runtime-manual-validation-plan-check` | This plan (CI-safe) |
| `./scripts/ltor-prototype.sh tor-runtime-opt-in-local-launch-check` | Opt-in local launch scaffold |
| `./scripts/ltor-prototype.sh tor-runtime-opt-in-launch-command-check` | Opt-in launch command scaffold |
| `./scripts/ltor-prototype.sh tor-readiness-gated-runtime-check` | Readiness gate scaffold |
| `./scripts/ltor-prototype.sh cef-tor-proxy-settings-check` | CEF Tor proxy settings scaffold |
| `./scripts/check-tor-runtime.sh` | Runtime planning (opt-in spawn tests only with explicit env) |
