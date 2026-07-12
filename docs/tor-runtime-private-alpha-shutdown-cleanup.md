# Tor Runtime Private-Alpha Shutdown Cleanup

L.T.O.R is an **experimental Tor-first privacy browser prototype** in **private alpha**. This document defines the **shutdown cleanup scaffold** — modeling future local Tor process shutdown and cleanup without creating, owning, killing, or signaling a real process.

This is an **experimental prototype** scaffold — **Manual validation required**. It does not guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

**Shutdown cleanup is planned only. It must not be used as proof of anonymity. This scaffold does not authorize browsing, live readiness, or CEF proxy apply.**

## What This Scaffold Does Not Do

- does not launch Tor
- does not execute Tor
- does not spawn a Tor process in default runtime or CI
- does not connect to Tor
- does not create a real process handle
- does not send shutdown signals
- does not kill or terminate a process
- does not wait on a process
- does not query the control port for shutdown commands
- does not delete runtime directories or files
- does not perform cache or profile cleanup
- does not apply live CEF proxy settings
- does not unlock external browsing
- does not expose raw private paths in diagnostics

Normal CI remains **CEF-free, Tor-free, network-free, signing-free**.

## Planned Cleanup Only

- shutdown cleanup scaffold exists but paths remain inactive by default
- cleanup is **planned only** — no live shutdown or file deletion
- shutdown/kill/restart paths inactive
- future live spawn branch still required

## CI-Safe Check

```sh
./scripts/ltor-prototype.sh tor-runtime-private-alpha-shutdown-cleanup-check
```

```rust
ltor_tor::plan_tor_runtime_private_alpha_shutdown_cleanup()
BrowserSession::tor_runtime_private_alpha_shutdown_cleanup_diagnostics()
```

## Upstream Gates Required

| Gate | Required |
|------|----------|
| Explicit private-alpha opt-in | yes |
| Readiness from bootstrap | yes |
| Process handle lifecycle | yes |
| Local process spawn opt-in | yes |
| Implementation gate | yes |
| Future live spawn branch | yes |
| Shutdown path active by default | no |
| Kill path active by default | no |
| Authorizes browsing | no |
| Authorizes CEF proxy apply | no |

## Cleanup States

`shutdown_cleanup_scaffold_only`, `cleanup_planned_only`, `explicit_opt_in_required`, `future_live_spawn_branch_required`, `shutdown_paths_inactive`, `not_ready_for_browsing`, `inert_in_ci`, `unknown`

Default state: `shutdown_cleanup_scaffold_only`

## Decision Labels

`deny`, `block`, `shutdown_cleanup_scaffold_only`, `cleanup_planned_only`, `explicit_opt_in_required`, `future_live_spawn_branch_required`, `not_ready_for_browsing`

Default decision: `shutdown_cleanup_scaffold_only`

Likely next branch: `feature/tor-runtime-private-alpha-live-spawn-execution-opt-in` (complete on branch `feature/tor-runtime-private-alpha-live-launch-manual-validation`)

## Manual Validation Plan (Private Alpha)

1. Run `./scripts/check-tor-runtime-private-alpha-shutdown-cleanup.sh`
2. Confirm diagnostics show `shutdown_cleanup_scaffold_only` and `cleanup_planned_only: true`
3. Confirm shutdown/kill/wait/signal flags are false
4. Confirm no runtime directory or cache/profile cleanup performed
5. Only on a future explicit branch: manual shutdown validation with developer Tor binary
6. Do not claim anonymity or production readiness

## Scaffold Summary

| Field | Default |
|-------|---------|
| `tor_private_alpha_shutdown_cleanup_enabled` | `true` |
| `tor_private_alpha_shutdown_cleanup_enabled_by_default` | `false` |
| `tor_private_alpha_shutdown_cleanup_diagnostics_only` | `true` |
| `tor_private_alpha_shutdown_cleanup_state` | `shutdown_cleanup_scaffold_only` |
| `tor_private_alpha_shutdown_cleanup_decision` | `shutdown_cleanup_scaffold_only` |
| `tor_private_alpha_shutdown_cleanup_requires_explicit_opt_in` | `true` |
| `tor_private_alpha_shutdown_cleanup_requires_readiness_from_bootstrap` | `true` |
| `tor_private_alpha_shutdown_cleanup_requires_process_handle_lifecycle` | `true` |
| `tor_private_alpha_shutdown_cleanup_requires_local_process_spawn_opt_in` | `true` |
| `tor_private_alpha_shutdown_cleanup_requires_implementation_gate` | `true` |
| `tor_private_alpha_shutdown_cleanup_requires_future_live_spawn_branch` | `true` |
| `tor_private_alpha_shutdown_cleanup_real_handle_created` | `false` |
| `tor_private_alpha_shutdown_cleanup_real_handle_exposed` | `false` |
| `tor_private_alpha_shutdown_cleanup_shutdown_path_active_by_default` | `false` |
| `tor_private_alpha_shutdown_cleanup_kill_path_active_by_default` | `false` |
| `tor_private_alpha_shutdown_cleanup_restart_path_active_by_default` | `false` |
| `tor_private_alpha_shutdown_cleanup_signal_sent` | `false` |
| `tor_private_alpha_shutdown_cleanup_kill_attempted` | `false` |
| `tor_private_alpha_shutdown_cleanup_wait_attempted` | `false` |
| `tor_private_alpha_shutdown_cleanup_control_port_shutdown_attempted` | `false` |
| `tor_private_alpha_shutdown_cleanup_runtime_directory_deleted` | `false` |
| `tor_private_alpha_shutdown_cleanup_cache_cleanup_performed` | `false` |
| `tor_private_alpha_shutdown_cleanup_profile_cleanup_performed` | `false` |
| `tor_private_alpha_shutdown_cleanup_planned_only` | `true` |
| `tor_private_alpha_shutdown_cleanup_authorizes_readiness` | `false` |
| `tor_private_alpha_shutdown_cleanup_authorizes_browsing` | `false` |
| `tor_private_alpha_shutdown_cleanup_authorizes_cef_proxy_apply` | `false` |
| `tor_private_alpha_shutdown_cleanup_future_branch_recommendation` | `manual_validation_required` |
| `tor_binary_executed` | `false` |
| `tor_process_spawned` | `false` |
| `tor_process_id_assigned` | `false` |
| `tor_process_stdout_streamed` | `false` |
| `tor_process_stderr_streamed` | `false` |
| `tor_process_output_parsed` | `false` |
| `tor_bootstrap_progress_parsed_from_live_output` | `false` |
| `tor_readiness_derived_from_live_process` | `false` |
| `tor_readiness_derived_from_live_output` | `false` |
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

**Diagnostics/check-only.** Models shutdown cleanup planning only. No live shutdown. Manual validation required. No Tor spawn in default runtime or CI.
