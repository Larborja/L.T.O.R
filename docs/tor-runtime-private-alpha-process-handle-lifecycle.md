# Tor Runtime Private-Alpha Process Handle Lifecycle

L.T.O.R is an **experimental Tor-first privacy browser prototype** in **private alpha**. This document defines the **process handle lifecycle scaffold** — modeling future local Tor process ownership and cleanup without creating a real handle.

This is an **experimental prototype** scaffold — **Manual validation required**. It does not guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

**This scaffold does not create a real process handle and does not authorize browsing.**

## What This Scaffold Does Not Do

- does not launch Tor
- does not execute Tor
- does not spawn a Tor process in default runtime or CI
- does not create a real OS child process handle
- does not connect to Tor
- does not capture or parse stdout/stderr
- does not restart, shutdown, or kill a live process
- does not query the control port or probe SOCKS
- does not apply live CEF proxy settings
- does not unlock external browsing
- does not expose raw private paths in diagnostics

Normal CI remains **CEF-free, Tor-free, network-free, signing-free**.

## CI-Safe Check

```sh
./scripts/ltor-prototype.sh tor-runtime-private-alpha-process-handle-lifecycle-check
```

```rust
ltor_tor::plan_tor_runtime_private_alpha_process_handle_lifecycle()
BrowserSession::tor_runtime_private_alpha_process_handle_lifecycle_diagnostics()
```

## Upstream Gates Required

| Gate | Required |
|------|----------|
| Explicit private-alpha opt-in | yes |
| Local process spawn opt-in | yes |
| Implementation gate | yes |
| Process supervision | yes |
| Future live spawn branch | yes |
| Process ownership blocked by default | yes |
| Real handle created | no |
| Authorizes browsing | no |

## Lifecycle States (Planned Labels Only)

`process_handle_lifecycle_scaffold_only`, `process_ownership_blocked_by_default`, `explicit_opt_in_required`, `future_live_spawn_branch_required`, `inert_in_ci`, `not_ready_for_browsing`, `unknown`

Default state: `process_handle_lifecycle_scaffold_only`

## Decision Labels

`deny`, `block`, `process_handle_lifecycle_scaffold_only`, `explicit_opt_in_required`, `future_live_spawn_branch_required`, `not_ready_for_browsing`

Default decision: `process_handle_lifecycle_scaffold_only`

Likely next branch: `feature/tor-runtime-private-alpha-bootstrap-progress-parser` (complete on branch `feature/tor-runtime-private-alpha-stdout-stderr-capture`)

## Manual Validation Plan (Private Alpha)

1. Run `./scripts/check-tor-runtime-private-alpha-process-handle-lifecycle.sh`
2. Confirm diagnostics show `process_handle_lifecycle_scaffold_only` and `real_handle_created: false`
3. Confirm restart/shutdown/kill paths are inactive
4. Only on a future explicit branch: manual lifecycle validation with developer Tor binary
5. Do not claim anonymity or production readiness

## Scaffold Summary

| Field | Default |
|-------|---------|
| `tor_private_alpha_process_handle_lifecycle_enabled` | `true` |
| `tor_private_alpha_process_handle_lifecycle_enabled_by_default` | `false` |
| `tor_private_alpha_process_handle_lifecycle_diagnostics_only` | `true` |
| `tor_private_alpha_process_handle_lifecycle_state` | `process_handle_lifecycle_scaffold_only` |
| `tor_private_alpha_process_handle_lifecycle_decision` | `process_handle_lifecycle_scaffold_only` |
| `tor_private_alpha_process_handle_lifecycle_requires_explicit_opt_in` | `true` |
| `tor_private_alpha_process_handle_lifecycle_requires_local_process_spawn_opt_in` | `true` |
| `tor_private_alpha_process_handle_lifecycle_requires_implementation_gate` | `true` |
| `tor_private_alpha_process_handle_lifecycle_requires_process_supervision` | `true` |
| `tor_private_alpha_process_handle_lifecycle_requires_future_live_spawn_branch` | `true` |
| `tor_private_alpha_process_handle_lifecycle_blocks_process_ownership_by_default` | `true` |
| `tor_private_alpha_process_handle_lifecycle_real_handle_created` | `false` |
| `tor_private_alpha_process_handle_lifecycle_real_handle_exposed` | `false` |
| `tor_private_alpha_process_handle_lifecycle_restart_path_active` | `false` |
| `tor_private_alpha_process_handle_lifecycle_shutdown_path_active` | `false` |
| `tor_private_alpha_process_handle_lifecycle_kill_path_active` | `false` |
| `tor_private_alpha_process_handle_lifecycle_authorizes_browsing` | `false` |
| `tor_private_alpha_process_handle_lifecycle_future_branch_recommendation` | `manual_validation_required` |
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

**Diagnostics/check-only.** Models lifecycle only. No real handle. Manual validation required. No Tor spawn in default runtime or CI.
