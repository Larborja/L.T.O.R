# Tor Runtime Private-Alpha Local Process Spawn Opt-In

L.T.O.R is an **experimental Tor-first privacy browser prototype** in **private alpha**. This document defines the **local process spawn opt-in scaffold** — the first guarded structural boundary for future local Tor process spawning.

This is an **experimental prototype** scaffold — **Manual validation required**. It does not guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

**This scaffold does not authorize browsing and does not perform live spawn in default runtime or CI.**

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
./scripts/ltor-prototype.sh tor-runtime-private-alpha-local-process-spawn-opt-in-check
```

```rust
ltor_tor::plan_tor_runtime_private_alpha_local_process_spawn_opt_in()
BrowserSession::tor_runtime_private_alpha_local_process_spawn_opt_in_diagnostics()
```

## Structural Spawn Boundary

`attempt_tor_private_alpha_local_process_spawn_opt_in()` exists as a guarded boundary but:

- is never called by default runtime, CI, or validation scripts
- is never called by `plan_*` diagnostics
- always denies without spawning Tor on this branch
- requires explicit private-alpha opt-in and manual acknowledgement

## Upstream Gates Required

| Gate | Required |
|------|----------|
| Explicit private-alpha opt-in | yes |
| Implementation gate | yes |
| Live spawn planning | yes |
| Binary detection | yes |
| Launch command planning | yes |
| Process supervision | yes |
| Spawn blocked by default | yes |
| Authorizes browsing | no |

## State Labels

`local_process_spawn_opt_in_scaffold_only`, `explicit_opt_in_required`, `spawn_blocked_by_default`, `implementation_gate_required`, `inert_in_ci`, `not_ready_for_browsing`, `unknown`

Default state: `local_process_spawn_opt_in_scaffold_only`

## Decision Labels

`deny`, `block`, `local_process_spawn_opt_in_scaffold_only`, `explicit_opt_in_required`, `implementation_gate_required`, `not_ready_for_browsing`

Default decision: `local_process_spawn_opt_in_scaffold_only`

Likely next branch: `feature/tor-runtime-private-alpha-stdout-stderr-capture` (complete on branch `feature/tor-runtime-private-alpha-process-handle-lifecycle`)

## Manual Validation Plan (Private Alpha)

1. Run `./scripts/check-tor-runtime-private-alpha-local-process-spawn-opt-in.sh`
2. Confirm diagnostics show `local_process_spawn_opt_in_scaffold_only` and `authorizes_browsing: false`
3. Confirm `spawn_function_called_in_default: false` and `spawn_function_called_in_ci: false`
4. Only on a future explicit branch: manual local spawn validation with developer Tor binary
5. Do not claim anonymity or production readiness

## Scaffold Summary

| Field | Default |
|-------|---------|
| `tor_private_alpha_local_process_spawn_opt_in_enabled` | `true` |
| `tor_private_alpha_local_process_spawn_opt_in_enabled_by_default` | `false` |
| `tor_private_alpha_local_process_spawn_opt_in_state` | `local_process_spawn_opt_in_scaffold_only` |
| `tor_private_alpha_local_process_spawn_opt_in_decision` | `local_process_spawn_opt_in_scaffold_only` |
| `tor_private_alpha_local_process_spawn_opt_in_requires_explicit_opt_in` | `true` |
| `tor_private_alpha_local_process_spawn_opt_in_requires_implementation_gate` | `true` |
| `tor_private_alpha_local_process_spawn_opt_in_requires_live_spawn_planning` | `true` |
| `tor_private_alpha_local_process_spawn_opt_in_requires_binary_detection` | `true` |
| `tor_private_alpha_local_process_spawn_opt_in_requires_launch_command` | `true` |
| `tor_private_alpha_local_process_spawn_opt_in_requires_process_supervision` | `true` |
| `tor_private_alpha_local_process_spawn_opt_in_blocked_by_default` | `true` |
| `tor_private_alpha_local_process_spawn_opt_in_live_path_reachable_by_default` | `false` |
| `tor_private_alpha_local_process_spawn_opt_in_live_path_exercised_in_ci` | `false` |
| `tor_private_alpha_local_process_spawn_opt_in_spawn_function_added` | `true` |
| `tor_private_alpha_local_process_spawn_opt_in_spawn_function_called_in_default` | `false` |
| `tor_private_alpha_local_process_spawn_opt_in_spawn_function_called_in_ci` | `false` |
| `tor_private_alpha_local_process_spawn_opt_in_authorizes_browsing` | `false` |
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

**Diagnostics-first.** Reports blocked spawn path and required gates. Does not perform spawn. Manual validation required. No Tor spawn in default runtime or CI.
