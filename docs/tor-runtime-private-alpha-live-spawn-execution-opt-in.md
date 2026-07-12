# Tor Runtime Private-Alpha Live Spawn Execution Opt-In

L.T.O.R is an **experimental Tor-first privacy browser prototype** in **private alpha**. This document defines the **live spawn execution opt-in gate** — the first explicitly opt-in live spawn execution boundary while keeping CI/default runtime inert.

This is an **experimental prototype** gate — **Manual validation required**. It does not guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

**This gate is diagnostics/check-only. The execution boundary is blocked by default. It does not authorize browsing or CEF proxy apply.**

## What This Gate Does Not Do

- does not launch Tor
- does not execute Tor
- does not spawn a Tor process in default runtime or CI
- does not connect to Tor
- does not create a real process handle
- does not assign a process ID
- does not stream stdout or stderr
- does not parse live Tor output
- does not derive readiness from a live process or live output
- does not send shutdown signals
- does not kill or wait on a process
- does not delete runtime directories or files
- does not query or use the Tor control port
- does not probe SOCKS
- does not perform network, DNS, or leak tests
- does not apply live CEF proxy settings
- does not unlock external browsing
- does not expose raw private paths in diagnostics

Normal CI remains **CEF-free, Tor-free, network-free, signing-free**.

## Execution Boundary Blocked By Default

- live spawn execution opt-in gate exists but remains disabled by default
- diagnostics/check-only planner — does not call execution boundary
- execution boundary added but not called from default runtime or CI
- local Tor binary must be developer supplied — not bundled
- future implementation branch still required

## CI-Safe Check

```sh
./scripts/ltor-prototype.sh tor-runtime-private-alpha-live-spawn-execution-opt-in-check
```

```rust
ltor_tor::plan_tor_runtime_private_alpha_live_spawn_execution_opt_in()
BrowserSession::tor_runtime_private_alpha_live_spawn_execution_opt_in_diagnostics()
```

## Upstream Gates Required

| Gate | Required |
|------|----------|
| Explicit private-alpha opt-in | yes |
| Manual validation checkpoint | yes |
| Local binary detection | yes |
| Launch command planning | yes |
| Process supervision | yes |
| Shutdown cleanup scaffold | yes |
| Implementation gate | yes |
| Bundled Tor binary | no |
| Boundary called by default | no |
| Boundary called in CI | no |
| Authorizes browsing | no |
| Authorizes CEF proxy apply | no |

## Gate States

`live_spawn_execution_opt_in_scaffold_only`, `execution_boundary_blocked_by_default`, `explicit_opt_in_required`, `manual_validation_required`, `developer_supplied_tor_binary_required`, `not_ready_for_browsing`, `inert_in_ci`, `unknown`

Default state: `live_spawn_execution_opt_in_scaffold_only`

## Decision Labels

`deny`, `block`, `live_spawn_execution_opt_in_scaffold_only`, `execution_boundary_blocked_by_default`, `explicit_opt_in_required`, `manual_validation_required`, `not_ready_for_browsing`

Default decision: `live_spawn_execution_opt_in_scaffold_only`

Likely next branch: `feature/tor-runtime-private-alpha-live-spawn-execution-implementation`

## Manual Validation Plan (Private Alpha)

1. Run `./scripts/check-tor-runtime-private-alpha-live-spawn-execution-opt-in.sh`
2. Confirm diagnostics show `live_spawn_execution_opt_in_scaffold_only`
3. Confirm execution boundary is added but not called by default or in CI
4. Confirm spawn/execute/connect/proxy/browsing flags are false
5. Confirm local Tor binary must be developer supplied and bundled binary is not allowed
6. Only on a future explicit branch: manual live spawn execution validation with developer Tor binary
7. Do not claim anonymity or production readiness

## Scaffold Summary

| Field | Default |
|-------|---------|
| `tor_private_alpha_live_spawn_execution_opt_in_enabled` | `true` |
| `tor_private_alpha_live_spawn_execution_opt_in_enabled_by_default` | `false` |
| `tor_private_alpha_live_spawn_execution_opt_in_diagnostics_only` | `true` |
| `tor_private_alpha_live_spawn_execution_opt_in_state` | `live_spawn_execution_opt_in_scaffold_only` |
| `tor_private_alpha_live_spawn_execution_opt_in_decision` | `live_spawn_execution_opt_in_scaffold_only` |
| `tor_private_alpha_live_spawn_execution_opt_in_requires_explicit_opt_in` | `true` |
| `tor_private_alpha_live_spawn_execution_opt_in_requires_manual_validation` | `true` |
| `tor_private_alpha_live_spawn_execution_opt_in_requires_local_binary_detection` | `true` |
| `tor_private_alpha_live_spawn_execution_opt_in_requires_launch_command` | `true` |
| `tor_private_alpha_live_spawn_execution_opt_in_requires_process_supervision` | `true` |
| `tor_private_alpha_live_spawn_execution_opt_in_requires_shutdown_cleanup` | `true` |
| `tor_private_alpha_live_spawn_execution_opt_in_requires_implementation_gate` | `true` |
| `tor_private_alpha_live_spawn_execution_opt_in_local_tor_binary_must_be_developer_supplied` | `true` |
| `tor_private_alpha_live_spawn_execution_opt_in_bundled_tor_binary_allowed` | `false` |
| `tor_private_alpha_live_spawn_execution_opt_in_boundary_added` | `true` |
| `tor_private_alpha_live_spawn_execution_opt_in_boundary_called_by_default` | `false` |
| `tor_private_alpha_live_spawn_execution_opt_in_boundary_called_in_ci` | `false` |
| `tor_private_alpha_live_spawn_execution_opt_in_blocked_by_default` | `true` |
| `tor_private_alpha_live_spawn_execution_opt_in_authorizes_cef_proxy_apply` | `false` |
| `tor_private_alpha_live_spawn_execution_opt_in_authorizes_browsing` | `false` |
| `tor_private_alpha_live_spawn_execution_opt_in_public_release_ready` | `false` |
| `tor_private_alpha_live_spawn_execution_opt_in_future_branch_recommendation` | `implementation_required` |
| `tor_binary_executed` | `false` |
| `tor_process_spawned` | `false` |
| `tor_process_id_assigned` | `false` |
| `tor_process_stdout_streamed` | `false` |
| `tor_process_stderr_streamed` | `false` |
| `tor_process_output_parsed` | `false` |
| `tor_bootstrap_progress_parsed_from_live_output` | `false` |
| `tor_readiness_derived_from_live_process` | `false` |
| `tor_readiness_derived_from_live_output` | `false` |
| `tor_shutdown_signal_sent` | `false` |
| `tor_kill_attempted` | `false` |
| `tor_wait_attempted` | `false` |
| `tor_runtime_directory_deleted` | `false` |
| `tor_control_port_used` | `false` |
| `tor_control_port_queried` | `false` |
| `tor_socks_port_probed` | `false` |
| `network_validation_performed` | `false` |
| `dns_leak_test_performed` | `false` |
| `dns_leak_warning_present` | `true` |
| `cef_proxy_apply_performed` | `false` |
| `external_browsing_unlocked` | `false` |
| `direct_clearnet_fallback_allowed` | `false` |
| `proxy_bypass_allowed` | `false` |
