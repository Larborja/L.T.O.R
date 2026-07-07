# Tor Runtime Private-Alpha Local Execution Gate

L.T.O.R is an **experimental Tor-first privacy browser prototype** in **private alpha**. This document defines the **final explicit gate** before any future live local Tor execution.

This is an **experimental prototype** scaffold — **Manual validation required**. It does not guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

## What This Gate Does Not Do

- does not launch Tor
- does not execute Tor
- does not spawn a Tor process
- does not connect to Tor
- does not observe a live process or parse stdout/stderr
- does not query the control port or probe SOCKS
- does not apply live CEF proxy settings
- does not unlock external browsing

Normal CI remains **CEF-free, Tor-free, network-free, signing-free**.

## CI-Safe Check

```sh
./scripts/ltor-prototype.sh tor-runtime-private-alpha-local-execution-gate-check
```

```rust
ltor_tor::plan_tor_runtime_private_alpha_local_execution_gate()
BrowserSession::tor_runtime_private_alpha_local_execution_gate_diagnostics()
```

## Gate Requirements

| Requirement | Default |
|-------------|---------|
| Explicit private-alpha opt-in (`LTOR_RUN_TOR_RUNTIME_TESTS=1`) | required |
| Local execution design reviewed/documented | required |
| Local binary detection (label-only) | required |
| Launch command planning scaffold | required |
| Process supervision scaffold | required |
| Readiness-from-local-process | present, **not live** |
| Local execution allowed by default | `false` |
| Local execution performed | `false` |

## State Labels

`disabled`, `explicit_opt_in_required`, `design_review_required`, `prerequisites_required`, `manual_validation_required`, `execution_blocked_by_default`, `unknown`

Default state (no opt-in): `explicit_opt_in_required`

## Decision Labels

`deny`, `block`, `diagnostics_only`, `require_explicit_private_alpha_opt_in`, `allow_future_local_execution_only_after_manual_validation`

Default decision: `require_explicit_private_alpha_opt_in`

## Gate Summary

| Field | Default |
|-------|---------|
| `tor_private_alpha_local_execution_gate_enabled` | `true` |
| `tor_private_alpha_local_execution_gate_diagnostics_only` | `true` |
| `tor_private_alpha_local_execution_gate_enabled_by_default` | `false` |
| `tor_private_alpha_local_execution_gate_state` | `explicit_opt_in_required` (default) |
| `tor_private_alpha_local_execution_gate_decision` | `require_explicit_private_alpha_opt_in` |
| `tor_private_alpha_local_execution_gate_requires_explicit_opt_in` | `true` |
| `tor_private_alpha_local_execution_gate_requires_design_review` | `true` |
| `tor_private_alpha_local_execution_gate_requires_binary_detection` | `true` |
| `tor_private_alpha_local_execution_gate_requires_launch_command` | `true` |
| `tor_private_alpha_local_execution_gate_requires_process_supervision` | `true` |
| `tor_private_alpha_local_execution_allowed_by_default` | `false` |
| `tor_private_alpha_local_execution_performed` | `false` |
| `tor_binary_executed` | `false` |
| `tor_process_spawned` | `false` |
| `tor_process_id_assigned` | `false` |
| `tor_process_stdout_streamed` | `false` |
| `tor_process_stderr_streamed` | `false` |
| `tor_process_output_parsed` | `false` |
| `tor_bootstrap_progress_parsed` | `false` |
| `tor_readiness_derived_from_live_process` | `false` |
| `tor_control_port_used` | `false` |
| `tor_control_port_queried` | `false` |
| `tor_socks_port_probed` | `false` |
| `network_validation_performed` | `false` |
| `dns_leak_test_performed` | `false` |
| `cef_proxy_apply_performed` | `false` |
| `external_browsing_unlocked` | `false` |
| `direct_clearnet_fallback_allowed` | `false` |
| `proxy_bypass_allowed` | `false` |
| `dns_leak_warning_present` | `true` |

## What Remains Blocked

- Tor binary execution, spawn, PID assignment
- stdout/stderr streaming/parsing and bootstrap progress parsing
- Restart/shutdown signal paths
- Live process observation and readiness derivation
- Control port query and SOCKS probe
- Network/DNS/leak tests in CI
- Live CEF proxy apply and external browsing unlock

## Manual Validation Checklist

- [ ] `./scripts/ltor-prototype.sh tor-runtime-private-alpha-local-execution-gate-check` passes
- [ ] `tor_private_alpha_local_execution_gate_state: explicit_opt_in_required` (default)
- [ ] `tor_private_alpha_local_execution_performed: false`
- [ ] `tor_local_execution_design_reviewed: true`
- [ ] CEF proxy apply remains locked
- [ ] External browsing remains locked
- [ ] DNS leak warning acknowledged

**Likely next branch:** `feature/tor-runtime-private-alpha-local-spawn-dry-run`

See also: [tor-runtime-private-alpha-local-execution-design.md](tor-runtime-private-alpha-local-execution-design.md), [tor-runtime-opt-in-launch-execution-gate.md](tor-runtime-opt-in-launch-execution-gate.md), [cef-enforcement-plan.md](cef-enforcement-plan.md).
