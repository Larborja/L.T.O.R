# Tor Runtime Private-Alpha Live Spawn Planning

L.T.O.R is an **experimental Tor-first privacy browser prototype** in **private alpha**. This document defines the **live spawn planning** checkpoint before any later branch introduces real live Tor spawn code — **without** performing live spawn in default runtime or CI.

This is an **experimental prototype** scaffold — **Manual validation required**. It does not guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

**This checkpoint plans live spawn only. It does not authorize live spawn and does not add live spawn code.**

## What Live Spawn Planning Does Not Do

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
./scripts/ltor-prototype.sh tor-runtime-private-alpha-live-spawn-planning-check
```

```rust
ltor_tor::plan_tor_runtime_private_alpha_live_spawn_planning()
BrowserSession::tor_runtime_private_alpha_live_spawn_planning_diagnostics()
```

## Upstream Prerequisites Checked

| Prerequisite | Checked |
|--------------|---------|
| Live code review | yes |
| Actual opt-in scaffold | yes |
| Final manual review | yes |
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
| Live spawn requirements documented | yes |
| Failure handling documented | yes |
| Shutdown cleanup documented | yes |
| Rollback plan documented | yes |
| Manual validation plan documented | yes |
| Authorizes live spawn | no |
| Live code added | no |

## Planned Live Spawn Requirements (Documentation Only)

Future live spawn implementation must require:

- explicit private-alpha opt-in (`LTOR_RUN_TOR_RUNTIME_TESTS` and approved binary path)
- all upstream review checkpoints passing
- live guard and manual command still unblocked only on a future explicit implementation branch
- local developer-installed Tor binary (not bundled)
- approved data directory under local dev paths only
- no raw private paths in user-facing diagnostics

## Failure Handling (Planned)

- fail closed on missing prerequisites or blocked guards
- no partial unlock of CEF proxy or external browsing on spawn failure
- safe user-facing errors without leaking sensitive paths

## Shutdown and Cleanup (Planned)

- supervised process stop on session end
- no orphaned Tor processes from CI/default runtime (none spawned today)

## Rollback Plan (Planned)

- revert to diagnostics-only state
- clear opt-in env labels
- confirm external browsing and CEF proxy remain blocked

## Manual Validation Plan (Private Alpha)

1. Run `./scripts/check-tor-runtime-private-alpha-live-spawn-planning.sh`
2. Confirm diagnostics show `live_spawn_planning_only` and `authorizes_live_spawn: false`
3. Only on a future explicit implementation branch: local manual spawn validation with developer Tor binary
4. Do not claim anonymity or production readiness

## State Labels

`live_spawn_planning_only`, `manual_validation_required`, `future_live_spawn_requires_explicit_branch`, `spawn_blocked_by_live_guard`, `inert_in_ci`, `not_ready_for_live_spawn`, `unknown`

Default state: `live_spawn_planning_only`

## Decision Labels

`deny`, `block`, `live_spawn_planning_only`, `manual_validation_required`, `future_live_spawn_requires_explicit_branch`, `not_ready_for_live_spawn`

Default decision: `live_spawn_planning_only`

## Future Branch Recommendation

Default: `manual_validation_required`

When upstream prerequisites pass with explicit opt-in but spawn remains blocked, recommendation may advance to `future_live_spawn_requires_explicit_branch` — still **not** authorization for live spawn.

Likely next branch: `feature/tor-runtime-private-alpha-local-process-spawn-opt-in` (complete on branch `feature/tor-runtime-private-alpha-live-spawn-implementation-gate`)

## Scaffold Summary

| Field | Default |
|-------|---------|
| `tor_private_alpha_live_spawn_planning_enabled` | `true` |
| `tor_private_alpha_live_spawn_planning_diagnostics_only` | `true` |
| `tor_private_alpha_live_spawn_planning_enabled_by_default` | `false` |
| `tor_private_alpha_live_spawn_planning_state` | `live_spawn_planning_only` |
| `tor_private_alpha_live_spawn_planning_decision` | `live_spawn_planning_only` |
| `tor_private_alpha_live_spawn_planning_requires_manual_validation` | `true` |
| `tor_private_alpha_live_spawn_planning_requires_explicit_opt_in` | `true` |
| `tor_private_alpha_live_spawn_planning_requires_explicit_future_branch` | `true` |
| `tor_private_alpha_live_spawn_planning_live_code_review_checked` | `true` |
| `tor_private_alpha_live_spawn_planning_actual_opt_in_scaffold_checked` | `true` |
| `tor_private_alpha_live_spawn_planning_final_manual_review_checked` | `true` |
| `tor_private_alpha_live_spawn_planning_live_guard_checked` | `true` |
| `tor_private_alpha_live_spawn_planning_preflight_checked` | `true` |
| `tor_private_alpha_live_spawn_planning_manual_command_review_checked` | `true` |
| `tor_private_alpha_live_spawn_planning_manual_command_checked` | `true` |
| `tor_private_alpha_live_spawn_planning_opt_in_implementation_checked` | `true` |
| `tor_private_alpha_live_spawn_planning_dry_run_checked` | `true` |
| `tor_private_alpha_live_spawn_planning_execution_gate_checked` | `true` |
| `tor_private_alpha_live_spawn_planning_local_execution_design_checked` | `true` |
| `tor_private_alpha_live_spawn_planning_binary_detection_checked` | `true` |
| `tor_private_alpha_live_spawn_planning_launch_command_checked` | `true` |
| `tor_private_alpha_live_spawn_planning_process_supervision_checked` | `true` |
| `tor_private_alpha_live_spawn_planning_requirements_documented` | `true` |
| `tor_private_alpha_live_spawn_planning_failure_handling_documented` | `true` |
| `tor_private_alpha_live_spawn_planning_shutdown_cleanup_documented` | `true` |
| `tor_private_alpha_live_spawn_planning_rollback_documented` | `true` |
| `tor_private_alpha_live_spawn_planning_manual_validation_documented` | `true` |
| `tor_private_alpha_live_spawn_planning_authorizes_live_spawn` | `false` |
| `tor_private_alpha_live_spawn_planning_live_code_added` | `false` |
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
