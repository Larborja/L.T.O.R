# Tor Runtime Private-Alpha Live Spawn Implementation Gate

L.T.O.R is an **experimental Tor-first privacy browser prototype** in **private alpha**. This document defines the **live spawn implementation gate** — the final diagnostics/check-only checkpoint before any later branch introduces real local Tor process spawning.

This is an **experimental prototype** scaffold — **Manual validation required**. It does not guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

**This checkpoint gates future live spawn implementation only. It does not authorize live spawn and does not add live spawn code.**

## What the Implementation Gate Does Not Do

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
./scripts/ltor-prototype.sh tor-runtime-private-alpha-live-spawn-implementation-gate-check
```

```rust
ltor_tor::plan_tor_runtime_private_alpha_live_spawn_implementation_gate()
BrowserSession::tor_runtime_private_alpha_live_spawn_implementation_gate_diagnostics()
```

## Upstream Prerequisites Required

| Prerequisite | Required |
|--------------|----------|
| Live spawn planning | yes |
| Live code review | yes |
| Actual opt-in scaffold | yes |
| Final manual review | yes |
| Live-guard review | yes |
| Preflight checks | yes |
| Manual command scaffold | yes |
| Opt-in implementation boundary | yes |
| Local spawn dry-run | yes |
| Local execution gate | yes |
| Local binary detection | yes |
| Launch command planning | yes |
| Process supervision | yes |
| Readiness-from-local-process remains not live | yes |
| Authorizes live spawn | no |
| Live code added | no |
| Blocks spawn by default | yes |

## State Labels

`implementation_gate_only`, `manual_validation_required`, `future_live_spawn_requires_explicit_branch`, `spawn_blocked_by_implementation_gate`, `inert_in_ci`, `not_ready_for_live_spawn`, `unknown`

Default state: `implementation_gate_only`

## Decision Labels

`deny`, `block`, `implementation_gate_only`, `manual_validation_required`, `future_live_spawn_requires_explicit_branch`, `not_ready_for_live_spawn`

Default decision: `implementation_gate_only`

## Future Branch Recommendation

Default: `manual_validation_required`

When upstream prerequisites pass with explicit opt-in but spawn remains blocked, recommendation may advance to `future_live_spawn_requires_explicit_branch` — still **not** authorization for live spawn.

Likely next branch: `feature/tor-runtime-private-alpha-process-handle-lifecycle` (complete on branch `feature/tor-runtime-private-alpha-local-process-spawn-opt-in`)

## Manual Validation Plan (Private Alpha)

1. Run `./scripts/check-tor-runtime-private-alpha-live-spawn-implementation-gate.sh`
2. Confirm diagnostics show `implementation_gate_only` and `tor_private_alpha_live_spawn_implementation_gate_authorizes_live_spawn: false`
3. Confirm `tor_private_alpha_live_spawn_implementation_gate_blocks_spawn_by_default: true`
4. Only on a future explicit implementation branch: local manual spawn validation with developer Tor binary
5. Do not claim anonymity or production readiness

## Scaffold Summary

| Field | Default |
|-------|---------|
| `tor_private_alpha_live_spawn_implementation_gate_enabled` | `true` |
| `tor_private_alpha_live_spawn_implementation_gate_diagnostics_only` | `true` |
| `tor_private_alpha_live_spawn_implementation_gate_enabled_by_default` | `false` |
| `tor_private_alpha_live_spawn_implementation_gate_state` | `implementation_gate_only` |
| `tor_private_alpha_live_spawn_implementation_gate_decision` | `implementation_gate_only` |
| `tor_private_alpha_live_spawn_implementation_gate_requires_manual_validation` | `true` |
| `tor_private_alpha_live_spawn_implementation_gate_requires_explicit_opt_in` | `true` |
| `tor_private_alpha_live_spawn_implementation_gate_requires_live_spawn_planning` | `true` |
| `tor_private_alpha_live_spawn_implementation_gate_requires_live_code_review` | `true` |
| `tor_private_alpha_live_spawn_implementation_gate_requires_actual_opt_in_scaffold` | `true` |
| `tor_private_alpha_live_spawn_implementation_gate_requires_final_manual_review` | `true` |
| `tor_private_alpha_live_spawn_implementation_gate_requires_live_guard_review` | `true` |
| `tor_private_alpha_live_spawn_implementation_gate_requires_preflight_checks` | `true` |
| `tor_private_alpha_live_spawn_implementation_gate_requires_manual_command` | `true` |
| `tor_private_alpha_live_spawn_implementation_gate_requires_dry_run` | `true` |
| `tor_private_alpha_live_spawn_implementation_gate_requires_execution_gate` | `true` |
| `tor_private_alpha_live_spawn_implementation_gate_requires_binary_detection` | `true` |
| `tor_private_alpha_live_spawn_implementation_gate_requires_launch_command` | `true` |
| `tor_private_alpha_live_spawn_implementation_gate_requires_process_supervision` | `true` |
| `tor_private_alpha_live_spawn_implementation_gate_readiness_remains_not_live` | `true` |
| `tor_private_alpha_live_spawn_implementation_gate_authorizes_live_spawn` | `false` |
| `tor_private_alpha_live_spawn_implementation_gate_blocks_spawn_by_default` | `true` |
| `tor_private_alpha_live_spawn_implementation_gate_live_code_added` | `false` |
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

**Diagnostics/check-only.** Gates future live spawn implementation only. Does not authorize live spawn. Does not add live spawn code. Manual validation required. No Tor spawn in default runtime or CI.
