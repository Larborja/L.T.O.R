# Tor Runtime Private-Alpha Local Spawn Manual Command

L.T.O.R is an **experimental Tor-first privacy browser prototype** in **private alpha**. This document defines a **manual command/planning scaffold** for a future local Tor spawn path — **without** performing live spawn in default runtime or CI.

This is an **experimental prototype** scaffold — **Manual validation required**. It does not guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

## What This Scaffold Does Not Do

- does not launch Tor
- does not execute Tor
- does not spawn a Tor process in default runtime or CI
- does not connect to Tor
- does not observe a live process or parse stdout/stderr
- does not query the control port or probe SOCKS
- does not apply live CEF proxy settings
- does not unlock external browsing
- does not expose raw private paths in diagnostics

Normal CI remains **CEF-free, Tor-free, network-free, signing-free**.

## CI-Safe Check

```sh
./scripts/ltor-prototype.sh tor-runtime-private-alpha-local-spawn-manual-command-check
```

```rust
ltor_tor::plan_tor_runtime_private_alpha_local_spawn_manual_command()
BrowserSession::tor_runtime_private_alpha_local_spawn_manual_command_diagnostics()
```

## Manual Command Requirements

| Requirement | Default |
|-------------|---------|
| Explicit private-alpha opt-in (`LTOR_RUN_TOR_RUNTIME_TESTS=1`) | required |
| Opt-in implementation boundary | required |
| Spawn dry-run reviewed | required |
| Local execution gate prerequisites | required |
| Local binary detection (label-only) | required |
| Launch command planning scaffold | required |
| Process supervision scaffold | required |
| Inert in CI | `true` |
| Inert by default | `true` |
| Blocked by default | `true` |
| Live capability reachable by default | `false` |

## State Labels

`manual_command_scaffold_only`, `explicit_opt_in_required`, `manual_command_blocked_by_default`, `manual_validation_required`, `inert_in_ci`, `unknown`

Default state: `manual_command_scaffold_only`

## Decision Labels

`deny`, `block`, `manual_command_scaffold_only`, `require_explicit_private_alpha_opt_in`, `allow_future_manual_command_only_after_manual_validation`

Default decision: `manual_command_scaffold_only`

## Scaffold Summary

| Field | Default |
|-------|---------|
| `tor_private_alpha_local_spawn_manual_command_enabled` | `true` |
| `tor_private_alpha_local_spawn_manual_command_diagnostics_only` | `true` |
| `tor_private_alpha_local_spawn_manual_command_enabled_by_default` | `false` |
| `tor_private_alpha_local_spawn_manual_command_state` | `manual_command_scaffold_only` |
| `tor_private_alpha_local_spawn_manual_command_decision` | `manual_command_scaffold_only` |
| `tor_private_alpha_local_spawn_manual_command_requires_explicit_opt_in` | `true` |
| `tor_private_alpha_local_spawn_manual_command_requires_opt_in_implementation` | `true` |
| `tor_private_alpha_local_spawn_manual_command_requires_dry_run` | `true` |
| `tor_private_alpha_local_spawn_manual_command_requires_execution_gate` | `true` |
| `tor_private_alpha_local_spawn_manual_command_requires_binary_detection` | `true` |
| `tor_private_alpha_local_spawn_manual_command_requires_launch_command` | `true` |
| `tor_private_alpha_local_spawn_manual_command_requires_process_supervision` | `true` |
| `tor_private_alpha_local_spawn_manual_command_inert_in_ci` | `true` |
| `tor_private_alpha_local_spawn_manual_command_inert_by_default` | `true` |
| `tor_private_alpha_local_spawn_manual_command_blocked_by_default` | `true` |
| `tor_private_alpha_local_spawn_manual_command_label` | `not_planned` |
| `tor_private_alpha_local_spawn_planned_executable_label` | `not_planned` |
| `tor_private_alpha_local_spawn_planned_args_label` | `not_planned` |
| `tor_private_alpha_local_spawn_raw_path_exposed` | `false` |
| `tor_private_alpha_local_spawn_live_capability_reachable_by_default` | `false` |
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

- Tor binary execution and process spawn in default/CI
- Live capability remains unreachable by default
- stdout/stderr streaming/parsing and bootstrap progress parsing
- Live process observation and readiness derivation
- Control port query and SOCKS probe
- Network/DNS/leak tests in CI
- Live CEF proxy apply and external browsing unlock

## Manual Validation Checklist

- [ ] `./scripts/ltor-prototype.sh tor-runtime-private-alpha-local-spawn-manual-command-check` passes
- [ ] `tor_private_alpha_local_spawn_manual_command_state: manual_command_scaffold_only`
- [ ] `tor_private_alpha_local_spawn_manual_command_blocked_by_default: true`
- [ ] `tor_private_alpha_local_spawn_live_capability_reachable_by_default: false`
- [ ] `tor_process_spawned: false`
- [ ] DNS leak warning acknowledged

**Likely next branch:** `feature/tor-runtime-private-alpha-local-spawn-manual-command-review`

See also: [tor-runtime-private-alpha-local-spawn-opt-in-implementation.md](tor-runtime-private-alpha-local-spawn-opt-in-implementation.md), [tor-runtime-private-alpha-local-spawn-dry-run.md](tor-runtime-private-alpha-local-spawn-dry-run.md), [cef-enforcement-plan.md](cef-enforcement-plan.md).
