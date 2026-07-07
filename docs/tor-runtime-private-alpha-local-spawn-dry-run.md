# Tor Runtime Private-Alpha Local Spawn Dry-Run

L.T.O.R is an **experimental Tor-first privacy browser prototype** in **private alpha**. This document defines a **dry-run/report scaffold** that models exactly what a future local Tor process spawn would do — **without** executing or spawning Tor.

This is an **experimental prototype** scaffold — **Manual validation required**. It does not guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

## What This Dry-Run Does Not Do

- does not launch Tor
- does not execute Tor
- does not spawn a Tor process
- does not connect to Tor
- does not observe a live process or parse stdout/stderr
- does not query the control port or probe SOCKS
- does not apply live CEF proxy settings
- does not unlock external browsing
- does not expose raw private paths in diagnostics

Normal CI remains **CEF-free, Tor-free, network-free, signing-free**.

## CI-Safe Check

```sh
./scripts/ltor-prototype.sh tor-runtime-private-alpha-local-spawn-dry-run-check
```

```rust
ltor_tor::plan_tor_runtime_private_alpha_local_spawn_dry_run()
BrowserSession::tor_runtime_private_alpha_local_spawn_dry_run_diagnostics()
```

## Dry-Run Requirements

| Requirement | Default |
|-------------|---------|
| Explicit private-alpha opt-in (`LTOR_RUN_TOR_RUNTIME_TESTS=1`) | required |
| Local execution gate prerequisites | required |
| Local binary detection (label-only) | required |
| Launch command planning scaffold | required |
| Process supervision scaffold | required |
| Planned executable label | `not_planned` (no raw path) |
| Planned args label | `not_planned` (no raw path) |
| Raw path exposed | `false` |

## State Labels

`dry_run_only`, `explicit_opt_in_required`, `execution_gate_required`, `spawn_blocked_by_default`, `manual_validation_required`, `unknown`

Default state: `dry_run_only`

## Decision Labels

`deny`, `block`, `diagnostics_only`, `require_explicit_private_alpha_opt_in`, `allow_future_spawn_only_after_manual_validation`

Default decision: `diagnostics_only`

## Dry-Run Summary

| Field | Default |
|-------|---------|
| `tor_private_alpha_local_spawn_dry_run_enabled` | `true` |
| `tor_private_alpha_local_spawn_dry_run_diagnostics_only` | `true` |
| `tor_private_alpha_local_spawn_dry_run_enabled_by_default` | `false` |
| `tor_private_alpha_local_spawn_dry_run_state` | `dry_run_only` |
| `tor_private_alpha_local_spawn_dry_run_decision` | `diagnostics_only` |
| `tor_private_alpha_local_spawn_requires_explicit_opt_in` | `true` |
| `tor_private_alpha_local_spawn_requires_execution_gate` | `true` |
| `tor_private_alpha_local_spawn_requires_binary_detection` | `true` |
| `tor_private_alpha_local_spawn_requires_launch_command` | `true` |
| `tor_private_alpha_local_spawn_requires_process_supervision` | `true` |
| `tor_private_alpha_local_spawn_planned_executable_label` | `not_planned` |
| `tor_private_alpha_local_spawn_planned_args_label` | `not_planned` |
| `tor_private_alpha_local_spawn_raw_path_exposed` | `false` |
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

- [ ] `./scripts/ltor-prototype.sh tor-runtime-private-alpha-local-spawn-dry-run-check` passes
- [ ] `tor_private_alpha_local_spawn_dry_run_state: dry_run_only` (default)
- [ ] `tor_private_alpha_local_spawn_raw_path_exposed: false`
- [ ] Planned labels contain no raw paths
- [ ] `tor_process_spawned: false`
- [ ] DNS leak warning acknowledged

**Likely next branch:** `feature/tor-runtime-private-alpha-local-spawn-opt-in-implementation`

See also: [tor-runtime-private-alpha-local-execution-gate.md](tor-runtime-private-alpha-local-execution-gate.md), [tor-runtime-manual-launch-dry-run-report.md](tor-runtime-manual-launch-dry-run-report.md), [cef-enforcement-plan.md](cef-enforcement-plan.md).
