# Tor Runtime Private-Alpha Local Spawn Manual Command Review

L.T.O.R is an **experimental Tor-first privacy browser prototype** in **private alpha**. This document defines a **manual command review checkpoint** for the local spawn planning layer and upstream prerequisites — **without** performing live spawn in default runtime or CI.

This is an **experimental prototype** scaffold — **Manual validation required**. It does not guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

## What This Review Does Not Do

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
./scripts/ltor-prototype.sh tor-runtime-private-alpha-local-spawn-manual-command-review-check
```

```rust
ltor_tor::plan_tor_runtime_private_alpha_local_spawn_manual_command_review()
BrowserSession::tor_runtime_private_alpha_local_spawn_manual_command_review_diagnostics()
```

## Upstream Prerequisites Reviewed

| Prerequisite | Reviewed |
|--------------|----------|
| Manual command scaffold | yes |
| Opt-in implementation boundary | yes |
| Local spawn dry-run | yes |
| Local execution gate | yes |
| Local execution design | yes |
| Local binary detection | yes |
| Launch command planning | yes |
| Process supervision | yes |
| Readiness-from-local-process remains not live | yes |
| Command blocked by default | yes |
| Live capability reachable by default | no |

## State Labels

`manual_command_review_only`, `manual_validation_required`, `command_blocked_by_default`, `inert_in_ci`, `not_ready_for_live_spawn`, `unknown`

Default state: `manual_command_review_only`

## Decision Labels

`deny`, `block`, `manual_command_review_only`, `manual_validation_required`, `not_ready_for_live_spawn`, `allow_future_manual_spawn_branch_only_after_review`

Default decision: `not_ready_for_live_spawn`

## Scaffold Summary

| Field | Default |
|-------|---------|
| `tor_private_alpha_local_spawn_manual_command_review_enabled` | `true` |
| `tor_private_alpha_local_spawn_manual_command_review_diagnostics_only` | `true` |
| `tor_private_alpha_local_spawn_manual_command_review_enabled_by_default` | `false` |
| `tor_private_alpha_local_spawn_manual_command_review_state` | `manual_command_review_only` |
| `tor_private_alpha_local_spawn_manual_command_review_decision` | `not_ready_for_live_spawn` |
| `tor_private_alpha_local_spawn_manual_command_review_requires_manual_validation` | `true` |
| `tor_private_alpha_local_spawn_manual_command_review_scaffold_reviewed` | `true` |
| `tor_private_alpha_local_spawn_manual_command_review_opt_in_implementation_reviewed` | `true` |
| `tor_private_alpha_local_spawn_manual_command_review_dry_run_reviewed` | `true` |
| `tor_private_alpha_local_spawn_manual_command_review_execution_gate_reviewed` | `true` |
| `tor_private_alpha_local_spawn_manual_command_review_binary_detection_reviewed` | `true` |
| `tor_private_alpha_local_spawn_manual_command_review_launch_command_reviewed` | `true` |
| `tor_private_alpha_local_spawn_manual_command_review_process_supervision_reviewed` | `true` |
| `tor_private_alpha_local_spawn_manual_command_review_readiness_remains_not_live` | `true` |
| `tor_private_alpha_local_spawn_manual_command_review_inert_in_ci` | `true` |
| `tor_private_alpha_local_spawn_manual_command_review_inert_by_default` | `true` |
| `tor_private_alpha_local_spawn_manual_command_blocked_by_default` | `true` |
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

## Manual Validation Notes

1. Run the CI-safe review check and confirm decision remains `not_ready_for_live_spawn`.
2. Confirm all upstream `*_reviewed` fields are `true` while live flags remain `false`.
3. Even with `LTOR_RUN_TOR_RUNTIME_TESTS=1`, this review must not spawn or execute Tor.
4. Do not treat review completion as authorization for live spawn; a future carefully gated branch is still required after preflight work.
5. Experimental prototype; private alpha; does not guarantee anonymity; not production ready; not intended for high-risk browsing.

## Related

- [tor-runtime-private-alpha-local-spawn-manual-command.md](tor-runtime-private-alpha-local-spawn-manual-command.md)
- [tor-runtime-private-alpha-local-spawn-opt-in-implementation.md](tor-runtime-private-alpha-local-spawn-opt-in-implementation.md)
- [tor-runtime-private-alpha-local-spawn-dry-run.md](tor-runtime-private-alpha-local-spawn-dry-run.md)
- [tor-runtime.md](tor-runtime.md)
