# Tor Runtime Private-Alpha Local Spawn Final Manual Review

L.T.O.R is an **experimental Tor-first privacy browser prototype** in **private alpha**. This document defines the **final manual review** checkpoint consolidating live-guard review and all upstream prerequisites before any later explicitly gated manual local Tor spawn path — **without** performing live spawn in default runtime or CI.

This is an **experimental prototype** scaffold — **Manual validation required**. It does not guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

**This checkpoint does not authorize live spawn by itself.**

## What Final Manual Review Does Not Do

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
./scripts/ltor-prototype.sh tor-runtime-private-alpha-local-spawn-final-manual-review-check
```

```rust
ltor_tor::plan_tor_runtime_private_alpha_local_spawn_final_manual_review()
BrowserSession::tor_runtime_private_alpha_local_spawn_final_manual_review_diagnostics()
```

## Upstream Prerequisites Checked

| Prerequisite | Checked |
|--------------|---------|
| Live-guard review | yes |
| Preflight checks | yes |
| Manual command review | yes |
| Manual command scaffold | yes |
| Opt-in implementation boundary | yes |
| Local spawn dry-run | yes |
| Local execution gate | yes |
| Local execution design | yes |
| Local binary detection | yes |
| Launch command planning | yes |
| Process supervision | yes |
| Readiness-from-local-process remains not live | yes |
| Explicit private-alpha opt-in required for live path | yes |
| Live guard blocks spawn by default | yes |
| Command blocked by default | yes |
| Live capability reachable by default | no |

## State Labels

`final_manual_review_only`, `manual_validation_required`, `spawn_blocked_by_live_guard`, `inert_in_ci`, `not_ready_for_live_spawn`, `future_spawn_branch_requires_explicit_review`, `unknown`

Default state: `final_manual_review_only`

## Decision Labels

`deny`, `block`, `final_manual_review_only`, `manual_validation_required`, `not_ready_for_live_spawn`, `future_spawn_branch_requires_explicit_review`

Default decision: `not_ready_for_live_spawn`

## Future Branch Recommendation

Default: `manual_validation_required`

When all upstream prerequisites pass with explicit opt-in but spawn remains blocked, recommendation may advance to `future_spawn_branch_requires_explicit_review` — still **not** authorization for live spawn.

Likely next branch: `feature/tor-runtime-private-alpha-local-spawn-actual-opt-in-scaffold`

## Scaffold Summary

| Field | Default |
|-------|---------|
| `tor_private_alpha_local_spawn_final_manual_review_enabled` | `true` |
| `tor_private_alpha_local_spawn_final_manual_review_diagnostics_only` | `true` |
| `tor_private_alpha_local_spawn_final_manual_review_enabled_by_default` | `false` |
| `tor_private_alpha_local_spawn_final_manual_review_state` | `final_manual_review_only` |
| `tor_private_alpha_local_spawn_final_manual_review_decision` | `not_ready_for_live_spawn` |
| `tor_private_alpha_local_spawn_final_manual_review_requires_manual_validation` | `true` |
| `tor_private_alpha_local_spawn_final_manual_review_requires_explicit_opt_in` | `true` |
| `tor_private_alpha_local_spawn_final_manual_review_live_guard_checked` | `true` |
| `tor_private_alpha_local_spawn_final_manual_review_preflight_checked` | `true` |
| `tor_private_alpha_local_spawn_final_manual_review_manual_command_review_checked` | `true` |
| `tor_private_alpha_local_spawn_final_manual_review_manual_command_checked` | `true` |
| `tor_private_alpha_local_spawn_final_manual_review_opt_in_implementation_checked` | `true` |
| `tor_private_alpha_local_spawn_final_manual_review_dry_run_checked` | `true` |
| `tor_private_alpha_local_spawn_final_manual_review_execution_gate_checked` | `true` |
| `tor_private_alpha_local_spawn_final_manual_review_design_checked` | `true` |
| `tor_private_alpha_local_spawn_final_manual_review_binary_detection_checked` | `true` |
| `tor_private_alpha_local_spawn_final_manual_review_launch_command_checked` | `true` |
| `tor_private_alpha_local_spawn_final_manual_review_process_supervision_checked` | `true` |
| `tor_private_alpha_local_spawn_final_manual_review_readiness_remains_not_live` | `true` |
| `tor_private_alpha_local_spawn_final_manual_review_inert_in_ci` | `true` |
| `tor_private_alpha_local_spawn_final_manual_review_inert_by_default` | `true` |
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

- Review final manual review diagnostics on a trusted local machine only.
- Confirm this checkpoint does not authorize live spawn by itself.
- Confirm `tor_private_alpha_local_spawn_live_guard_blocks_spawn_by_default: true`.
- Confirm `tor_private_alpha_local_spawn_manual_command_blocked_by_default: true`.
- Confirm `tor_process_spawned: false` and `tor_binary_executed: false`.
- Confirm no raw private paths appear in diagnostics output.
- Future live spawn requires a separate explicitly reviewed branch with actual opt-in scaffold.
