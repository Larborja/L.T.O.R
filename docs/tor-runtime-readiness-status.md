# Tor Runtime Readiness Status

L.T.O.R is an **experimental Tor-first privacy browser prototype** in **private alpha**. This document describes the **diagnostics-only readiness status command** that reports planned Tor readiness, gating, opt-in launch, and CEF lock labels.

This is an **experimental prototype** readiness report — **Manual validation required** before any live Tor readiness or browsing unlock claims. It does **not** guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

## What This Command Does Not Do

The readiness status command **does not**:

- does not spawn Tor
- does not connect to Tor
- does not use Tor control port
- does not make DNS/network/leak tests
- does not apply CEF proxy settings
- does not unlock external browsing
- bundle Tor or require a Tor binary path by default

Normal CI remains **CEF-free, Tor-free, network-free, signing-free**.

## CI-Safe Check Command

```sh
./scripts/ltor-prototype.sh tor-runtime-readiness-status-check
# or
./scripts/check-tor-runtime-readiness-status.sh
```

Rust diagnostics (labels only):

```rust
ltor_tor::plan_tor_runtime_readiness_status()
BrowserSession::tor_runtime_readiness_status_diagnostics()
```

## Readiness Status Summary

The status command aggregates existing scaffolds without side effects:

| Field | Default | Meaning |
|-------|---------|---------|
| `tor_readiness_status_command_enabled` | `true` | Status command scaffold present |
| `tor_readiness_status_command_diagnostics_only` | `true` | Report only; no live readiness claim |
| `tor_readiness_status_current_state` | `manual_validation_required` or `blocked_until_ready` | Planned status label |
| `tor_readiness_gate_enabled` | `true` | Readiness gate active as diagnostics |
| `tor_readiness_planned_state` | `not_ready` | Planned readiness from gate scaffold |
| `tor_readiness_required_for_cef_proxy` | `true` | CEF proxy requires Tor readiness |
| `tor_readiness_required_for_external_browsing` | `true` | External browsing requires Tor readiness |
| `cef_proxy_apply_blocked_until_tor_ready` | `true` | CEF proxy apply blocked |
| `external_browsing_blocked_until_tor_ready` | `true` | External browsing blocked |
| `tor_opt_in_launch_disabled_by_default` | `true` | Opt-in local launch disabled |
| `tor_opt_in_launch_command_disabled_by_default` | `true` | Launch command disabled |
| `tor_manual_validation_plan_available` | `true` | Manual validation plan present |
| `tor_manual_validation_plan_phase` | `documented_only` | Manual plan phase label |
| `tor_spawn_attempted` | `false` | No Tor spawn |
| `tor_connect_attempted` | `false` | No connection attempted |
| `tor_control_port_used` | `false` | Control port not used |
| `network_validation_performed` | `false` | No network validation in CI |
| `dns_leak_test_performed` | `false` | No DNS/leak tests |
| `direct_clearnet_fallback_allowed` | `false` | No clearnet fallback |
| `proxy_bypass_allowed` | `false` | No proxy bypass rules |
| `manual_validation_required` | `true` | Manual validation required later |

Reserved status state labels: `unknown`, `not_ready`, `ready_label_only`, `blocked_until_ready`, `manual_validation_required`, `diagnostics_only`.

## Session and Related Diagnostics

Inspect together for a full private-alpha snapshot (no side effects):

- `BrowserSession::tor_runtime_readiness_status_diagnostics()`
- `BrowserSession::tor_readiness_gated_runtime_diagnostics()`
- `BrowserSession::cef_tor_readiness_gate_diagnostics()`
- `BrowserSession::cef_tor_proxy_settings_policy_diagnostics()`
- `BrowserSession::tor_opt_in_local_launch_diagnostics()`
- `BrowserSession::tor_opt_in_launch_command_diagnostics()`
- `BrowserSession::tor_runtime_manual_validation_plan_diagnostics()`

## Expected CEF Lock Fields

When optional local CEF demo diagnostics are run, confirm these remain locked:

- `cef_proxy_apply_blocked_until_tor_ready: true`
- `external_navigation_blocked_until_tor_ready: true`
- `cef_tor_proxy_live_apply_enabled: false`
- `direct_clearnet_fallback_allowed: false`
- `proxy_bypass_allowed: false`

## Private-Alpha Validation Notes

Record in [templates/local-alpha-runtime-validation-results.md](templates/local-alpha-runtime-validation-results.md):

1. Output of `./scripts/ltor-prototype.sh tor-runtime-readiness-status-check`
2. Key fields from `tor_runtime_readiness_status_diagnostics()`
3. Confirmation that `tor_spawn_attempted`, `tor_connect_attempted`, and `tor_control_port_used` remained `false`
4. Confirmation that `network_validation_performed` and `dns_leak_test_performed` remained `false`
5. Confirmation that CEF proxy was not live-applied and external browsing remained blocked
6. Statement: **does not guarantee anonymity; not production ready**

## Related Commands

| Command | Purpose |
|---------|---------|
| `./scripts/ltor-prototype.sh tor-runtime-readiness-status-check` | This status report (CI-safe) |
| `./scripts/ltor-prototype.sh tor-readiness-gated-runtime-check` | Readiness gate scaffold |
| `./scripts/ltor-prototype.sh tor-runtime-manual-validation-plan-check` | Manual validation plan |
| `./scripts/ltor-prototype.sh cef-tor-proxy-settings-check` | CEF Tor proxy settings scaffold |

See also: [tor-runtime-manual-validation-plan.md](tor-runtime-manual-validation-plan.md), [tor-runtime.md](tor-runtime.md).
