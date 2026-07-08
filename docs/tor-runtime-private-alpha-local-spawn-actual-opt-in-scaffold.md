# Tor Runtime Private-Alpha Local Spawn Actual Opt-In Scaffold

L.T.O.R is an **experimental Tor-first privacy browser prototype** in **private alpha**. This document defines the **actual opt-in scaffold** boundary for a future carefully gated manual local Tor spawn path — **without** performing live spawn in default runtime or CI.

This is an **experimental prototype** scaffold — **Manual validation required**. It does not guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

**This scaffold does not authorize live spawn by itself.**

## What Actual Opt-In Scaffold Does Not Do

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
./scripts/ltor-prototype.sh tor-runtime-private-alpha-local-spawn-actual-opt-in-scaffold-check
```

```rust
ltor_tor::plan_tor_runtime_private_alpha_local_spawn_actual_opt_in_scaffold()
BrowserSession::tor_runtime_private_alpha_local_spawn_actual_opt_in_scaffold_diagnostics()
```

## Upstream Prerequisites Required

| Prerequisite | Required |
|--------------|----------|
| Final manual review | yes |
| Live-guard review | yes |
| Preflight checks | yes |
| Manual command review | yes |
| Manual command scaffold | yes |
| Opt-in implementation boundary | yes |
| Local spawn dry-run | yes |
| Local execution gate | yes |
| Local binary detection | yes |
| Launch command planning | yes |
| Process supervision | yes |
| Explicit private-alpha opt-in | yes |
| Live guard blocks spawn by default | yes |
| Command blocked by default | yes |
| Live path reachable by default | no |
| Live path exercised in CI | no |

## State Labels

`actual_opt_in_scaffold_only`, `explicit_opt_in_required`, `spawn_blocked_by_default`, `inert_in_ci`, `not_ready_for_live_spawn`, `future_spawn_branch_requires_explicit_review`, `unknown`

Default state: `actual_opt_in_scaffold_only`

## Decision Labels

`deny`, `block`, `actual_opt_in_scaffold_only`, `explicit_opt_in_required`, `not_ready_for_live_spawn`, `future_spawn_branch_requires_explicit_review`

Default decision: `not_ready_for_live_spawn`

## Future Branch Recommendation

Default: `manual_validation_required`

Likely next branch: `feature/tor-runtime-private-alpha-local-spawn-live-code-review`

## Scaffold Summary

| Field | Default |
|-------|---------|
| `tor_private_alpha_local_spawn_actual_opt_in_scaffold_enabled` | `true` |
| `tor_private_alpha_local_spawn_actual_opt_in_scaffold_diagnostics_only_in_default` | `true` |
| `tor_private_alpha_local_spawn_actual_opt_in_scaffold_enabled_by_default` | `false` |
| `tor_private_alpha_local_spawn_actual_opt_in_scaffold_state` | `actual_opt_in_scaffold_only` |
| `tor_private_alpha_local_spawn_actual_opt_in_scaffold_decision` | `not_ready_for_live_spawn` |
| `tor_private_alpha_local_spawn_actual_opt_in_requires_explicit_opt_in` | `true` |
| `tor_private_alpha_local_spawn_actual_opt_in_requires_final_manual_review` | `true` |
| `tor_private_alpha_local_spawn_actual_opt_in_requires_live_guard_review` | `true` |
| `tor_private_alpha_local_spawn_actual_opt_in_requires_preflight_checks` | `true` |
| `tor_private_alpha_local_spawn_actual_opt_in_requires_manual_command_review` | `true` |
| `tor_private_alpha_local_spawn_actual_opt_in_requires_manual_command` | `true` |
| `tor_private_alpha_local_spawn_actual_opt_in_requires_opt_in_implementation` | `true` |
| `tor_private_alpha_local_spawn_actual_opt_in_requires_dry_run` | `true` |
| `tor_private_alpha_local_spawn_actual_opt_in_requires_execution_gate` | `true` |
| `tor_private_alpha_local_spawn_actual_opt_in_requires_binary_detection` | `true` |
| `tor_private_alpha_local_spawn_actual_opt_in_requires_launch_command` | `true` |
| `tor_private_alpha_local_spawn_actual_opt_in_requires_process_supervision` | `true` |
| `tor_private_alpha_local_spawn_actual_opt_in_inert_in_ci` | `true` |
| `tor_private_alpha_local_spawn_actual_opt_in_inert_by_default` | `true` |
| `tor_private_alpha_local_spawn_actual_opt_in_live_path_reachable_by_default` | `false` |
| `tor_private_alpha_local_spawn_actual_opt_in_live_path_exercised_in_ci` | `false` |
| `tor_private_alpha_local_spawn_live_guard_blocks_spawn_by_default` | `true` |
| `tor_private_alpha_local_spawn_manual_command_blocked_by_default` | `true` |
| `tor_private_alpha_local_spawn_raw_path_exposed` | `false` |
| `tor_private_alpha_local_spawn_live_capability_reachable_by_default` | `false` |
| `tor_private_alpha_local_spawn_future_branch_recommendation` | `manual_validation_required` |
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

## Manual Validation Notes (Private Alpha)

- Review actual opt-in scaffold diagnostics on a trusted local machine only.
- Confirm this scaffold does not authorize live spawn by itself.
- Confirm `tor_private_alpha_local_spawn_actual_opt_in_live_path_reachable_by_default: false`.
- Confirm `tor_private_alpha_local_spawn_actual_opt_in_live_path_exercised_in_ci: false`.
- Confirm `tor_process_spawned: false` and `tor_binary_executed: false`.
- Confirm no raw private paths appear in diagnostics output.
- Future live spawn requires a separate explicitly reviewed branch with live code review.
