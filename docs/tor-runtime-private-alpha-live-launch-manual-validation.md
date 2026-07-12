# Tor Runtime Private-Alpha Live Launch Manual Validation

L.T.O.R is an **experimental Tor-first privacy browser prototype** in **private alpha**. This document defines the **live launch manual validation checkpoint** — consolidating the live-spawn scaffold chain and documenting what must be manually verified before any future branch may spawn Tor locally.

This is an **experimental prototype** checkpoint — **Manual validation required**. It does not guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

**This checkpoint is diagnostics/check-only. It must not be used as proof of anonymity. It does not authorize live spawn, readiness, browsing, or CEF proxy apply.**

## What This Checkpoint Does Not Do

- does not launch Tor
- does not execute Tor
- does not spawn a Tor process in default runtime or CI
- does not connect to Tor
- does not create a real process handle
- does not assign a process ID
- does not stream stdout or stderr
- does not parse live Tor output
- does not parse bootstrap progress from live output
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

## Manual Validation Checkpoint Only

- checkpoint exists but remains disabled by default
- diagnostics/check-only — no live launch behavior
- consolidates upstream scaffolds without spawning
- local Tor binary must be developer supplied — not bundled
- future live spawn branch still required

## CI-Safe Check

```sh
./scripts/ltor-prototype.sh tor-runtime-private-alpha-live-launch-manual-validation-check
```

```rust
ltor_tor::plan_tor_runtime_private_alpha_live_launch_manual_validation()
BrowserSession::tor_runtime_private_alpha_live_launch_manual_validation_diagnostics()
```

## Upstream Gates Required

| Gate | Required |
|------|----------|
| Explicit private-alpha opt-in | yes |
| Shutdown cleanup scaffold | yes |
| Readiness from bootstrap | yes |
| Bootstrap progress parser | yes |
| Stdout/stderr capture | yes |
| Process handle lifecycle | yes |
| Local process spawn opt-in | yes |
| Implementation gate | yes |
| Live spawn planning | yes |
| Future live spawn branch | yes |
| Bundled Tor binary | no |
| Authorizes live spawn | no |
| Authorizes readiness | no |
| Authorizes browsing | no |
| Authorizes CEF proxy apply | no |

## Checkpoint States

`live_launch_manual_validation_checkpoint_only`, `manual_validation_required_before_live_spawn`, `future_live_spawn_branch_required`, `explicit_opt_in_required`, `not_ready_for_live_spawn`, `not_ready_for_browsing`, `inert_in_ci`, `unknown`

Default state: `live_launch_manual_validation_checkpoint_only`

## Decision Labels

`deny`, `block`, `live_launch_manual_validation_checkpoint_only`, `manual_validation_required_before_live_spawn`, `future_live_spawn_branch_required`, `not_ready_for_live_spawn`, `not_ready_for_browsing`

Default decision: `live_launch_manual_validation_checkpoint_only`

Likely next branch: `feature/tor-runtime-private-alpha-live-spawn-execution-implementation` (complete on branch `feature/tor-runtime-private-alpha-live-spawn-execution-opt-in`)

## Manual Validation Plan (Private Alpha)

1. Run `./scripts/check-tor-runtime-private-alpha-live-launch-manual-validation.sh`
2. Confirm diagnostics show `live_launch_manual_validation_checkpoint_only`
3. Confirm all upstream scaffold prerequisites are marked required
4. Confirm spawn/execute/connect/readiness/proxy/browsing flags are false
5. Confirm local Tor binary must be developer supplied and bundled binary is not allowed
6. Only on a future explicit branch: manual live spawn validation with developer Tor binary
7. Do not claim anonymity or production readiness

## Scaffold Summary

| Field | Default |
|-------|---------|
| `tor_private_alpha_live_launch_manual_validation_enabled` | `true` |
| `tor_private_alpha_live_launch_manual_validation_enabled_by_default` | `false` |
| `tor_private_alpha_live_launch_manual_validation_diagnostics_only` | `true` |
| `tor_private_alpha_live_launch_manual_validation_state` | `live_launch_manual_validation_checkpoint_only` |
| `tor_private_alpha_live_launch_manual_validation_decision` | `live_launch_manual_validation_checkpoint_only` |
| `tor_private_alpha_live_launch_manual_validation_requires_explicit_opt_in` | `true` |
| `tor_private_alpha_live_launch_manual_validation_requires_shutdown_cleanup` | `true` |
| `tor_private_alpha_live_launch_manual_validation_requires_readiness_from_bootstrap` | `true` |
| `tor_private_alpha_live_launch_manual_validation_requires_bootstrap_progress_parser` | `true` |
| `tor_private_alpha_live_launch_manual_validation_requires_stdout_stderr_capture` | `true` |
| `tor_private_alpha_live_launch_manual_validation_requires_process_handle_lifecycle` | `true` |
| `tor_private_alpha_live_launch_manual_validation_requires_local_process_spawn_opt_in` | `true` |
| `tor_private_alpha_live_launch_manual_validation_requires_implementation_gate` | `true` |
| `tor_private_alpha_live_launch_manual_validation_requires_live_spawn_planning` | `true` |
| `tor_private_alpha_live_launch_manual_validation_requires_future_live_spawn_branch` | `true` |
| `tor_private_alpha_live_launch_manual_validation_manual_validation_required_before_live_spawn` | `true` |
| `tor_private_alpha_live_launch_manual_validation_local_tor_binary_must_be_developer_supplied` | `true` |
| `tor_private_alpha_live_launch_manual_validation_bundled_tor_binary_allowed` | `false` |
| `tor_private_alpha_live_launch_manual_validation_authorizes_live_spawn` | `false` |
| `tor_private_alpha_live_launch_manual_validation_authorizes_readiness` | `false` |
| `tor_private_alpha_live_launch_manual_validation_authorizes_browsing` | `false` |
| `tor_private_alpha_live_launch_manual_validation_authorizes_cef_proxy_apply` | `false` |
| `tor_private_alpha_live_launch_manual_validation_public_release_ready` | `false` |
| `tor_private_alpha_live_launch_manual_validation_future_branch_recommendation` | `manual_validation_required` |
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
