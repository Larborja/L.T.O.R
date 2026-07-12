# Tor Runtime Private-Alpha Live Spawn Execution Implementation

L.T.O.R is an **experimental Tor-first privacy browser prototype** in **private alpha**. This document defines the **live spawn execution implementation** — the first narrowly gated local Tor process spawn path intended **only** for private-alpha developer validation.

This is an **experimental prototype**. **Manual validation required**. It does not guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

**The planner is diagnostics/check-only and never spawns. A gated `std::process::Command` spawn path exists, but it is compiled out of test builds and blocked in CI/default runtime. It does not authorize browsing or CEF proxy apply.**

## What This Implementation Does Not Do

- does not spawn or execute Tor in default runtime or CI
- does not assign a Tor process ID in default runtime or CI
- does not stream stdout or stderr
- does not parse live output
- does not derive readiness from a live process or live output
- does not send shutdown signals, kill, or wait in default runtime or CI
- does not delete runtime directories or files in default runtime or CI
- does not connect to Tor
- does not query the control port
- does not probe SOCKS
- does not perform network, DNS, or leak tests
- does not apply live CEF proxy settings
- does not call live CEF proxy mutation APIs
- does not unlock external browsing
- does not allow direct clearnet fallback
- does not add proxy bypass rules
- does not expose raw private paths in diagnostics

Normal CI remains **CEF-free, Tor-free, network-free, signing-free**.

## Planner vs. Explicit Execution

The module exposes two clearly separated surfaces:

1. **Planner — `plan_tor_runtime_private_alpha_live_spawn_execution_implementation()`**: diagnostics/check-only. It never calls the execution function and never spawns. It is what session diagnostics, prototype checks, and CI use.
2. **Explicit execution — `attempt_private_alpha_live_spawn_execution_implementation(...)`**: the only function permitted to call `std::process::Command::spawn` for Tor. It is never invoked from default runtime, session diagnostics, prototype checks, normal validation scripts, or CI. The spawn body is compiled out of test builds entirely (`#[cfg(not(test))]`), so the test suite can never spawn Tor even if every gate were satisfied.

## Spawn Gates (all required)

`attempt_private_alpha_live_spawn_execution_implementation(...)` blocks unless **every** gate passes:

| Gate | Blocked reason if missing |
|------|---------------------------|
| Explicit private-alpha opt-in (arg + `LTOR_RUN_TOR_RUNTIME_TESTS`) | `explicit_opt_in_required` |
| Manual validation checkpoint acknowledged | `manual_validation_required` |
| Upstream prerequisites (opt-in gate, manual validation, binary detection, launch command, execution gate, supervision, shutdown cleanup) | `prerequisites_not_met` |
| Developer-supplied Tor binary path provided | `developer_supplied_tor_binary_required` |
| Binary must not be bundled/vendored in repo | `bundled_tor_binary_not_allowed` |
| Binary exists on disk | `binary_detection_failed` |
| Dedicated manual execute env var `LTOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTE=1` | `manual_execute_env_var_required` |

Only when all gates pass — in a deliberate manual private-alpha developer run — is a fixed
`Command::new(path).arg("--version")` spawned with null stdin/stdout/stderr (no shell, no
user-controlled command string, no output capture, no wait, no connect).

## Safe Process Settings

- no shell invocation
- no user-controlled command string — fixed executable path + fixed args only
- null stdin/stdout/stderr — no streaming, no live output parsing
- does not expose raw private paths in diagnostics or logs
- no clearnet fallback

## CI-Safe Check

```sh
./scripts/ltor-prototype.sh tor-runtime-private-alpha-live-spawn-execution-implementation-check
```

```rust
ltor_tor::plan_tor_runtime_private_alpha_live_spawn_execution_implementation()
BrowserSession::tor_runtime_private_alpha_live_spawn_execution_implementation_diagnostics()
```

## Gate States

`live_spawn_execution_implementation_scaffold_only`, `explicit_opt_in_required`, `manual_private_alpha_only`, `spawn_blocked_without_opt_in`, `developer_supplied_tor_binary_required`, `not_ready_for_browsing`, `inert_in_ci`, `unknown`

Default state: `live_spawn_execution_implementation_scaffold_only`

## Decision Labels

`deny`, `block`, `live_spawn_execution_implementation_scaffold_only`, `explicit_opt_in_required`, `manual_private_alpha_only`, `spawn_blocked_without_opt_in`, `not_ready_for_browsing`

Default decision: `live_spawn_execution_implementation_scaffold_only`

Likely next branch: `feature/tor-runtime-private-alpha-live-process-handle-capture`

## Manual Validation Plan (Private Alpha)

1. Run `./scripts/check-tor-runtime-private-alpha-live-spawn-execution-implementation.sh`
2. Confirm planner diagnostics show `live_spawn_execution_implementation_scaffold_only` and CI/default inertness flags are all false
3. Confirm the spawn function is added but not called by default or in CI
4. Confirm `attempt_private_alpha_live_spawn_execution_implementation(...)` blocks without explicit opt-in and without the manual execute env var
5. Confirm local Tor binary must be developer supplied and bundled binary is not allowed
6. Manual live spawn (developer only, outside CI):
   ```sh
   # Deliberate, private-alpha developer validation only. Requires a developer-supplied Tor binary.
   export LTOR_RUN_TOR_RUNTIME_TESTS=1
   export LTOR_TOR_BINARY=/absolute/path/to/your/local/tor
   export LTOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTE=1
   # then call attempt_private_alpha_live_spawn_execution_implementation(...) from a developer harness
   ```
7. Do not connect, query control port, probe SOCKS, apply CEF proxy, or unlock browsing
8. Do not claim anonymity or production readiness

## Scaffold Summary

| Field | Default |
|-------|---------|
| `tor_private_alpha_live_spawn_execution_implementation_enabled` | `true` |
| `tor_private_alpha_live_spawn_execution_implementation_enabled_by_default` | `false` |
| `tor_private_alpha_live_spawn_execution_implementation_planner_diagnostics_only` | `true` |
| `tor_private_alpha_live_spawn_execution_implementation_state` | `live_spawn_execution_implementation_scaffold_only` |
| `tor_private_alpha_live_spawn_execution_implementation_decision` | `live_spawn_execution_implementation_scaffold_only` |
| `tor_private_alpha_live_spawn_execution_implementation_requires_explicit_opt_in` | `true` |
| `tor_private_alpha_live_spawn_execution_implementation_requires_manual_validation` | `true` |
| `tor_private_alpha_live_spawn_execution_implementation_requires_execution_opt_in_gate` | `true` |
| `tor_private_alpha_live_spawn_execution_implementation_requires_local_binary_detection` | `true` |
| `tor_private_alpha_live_spawn_execution_implementation_requires_launch_command` | `true` |
| `tor_private_alpha_live_spawn_execution_implementation_requires_launch_execution_gate` | `true` |
| `tor_private_alpha_live_spawn_execution_implementation_requires_process_supervision` | `true` |
| `tor_private_alpha_live_spawn_execution_implementation_requires_shutdown_cleanup` | `true` |
| `tor_private_alpha_live_spawn_execution_implementation_local_tor_binary_must_be_developer_supplied` | `true` |
| `tor_private_alpha_live_spawn_execution_implementation_bundled_tor_binary_allowed` | `false` |
| `tor_private_alpha_live_spawn_execution_implementation_spawn_function_added` | `true` |
| `tor_private_alpha_live_spawn_execution_implementation_spawn_function_called_by_default` | `false` |
| `tor_private_alpha_live_spawn_execution_implementation_spawn_function_called_in_ci` | `false` |
| `tor_private_alpha_live_spawn_execution_implementation_spawn_blocked_without_opt_in` | `true` |
| `tor_private_alpha_live_spawn_execution_implementation_authorizes_cef_proxy_apply` | `false` |
| `tor_private_alpha_live_spawn_execution_implementation_authorizes_browsing` | `false` |
| `tor_private_alpha_live_spawn_execution_implementation_public_release_ready` | `false` |
| `tor_binary_executed_in_ci_or_default` | `false` |
| `tor_process_spawned_in_ci_or_default` | `false` |
| `tor_process_id_assigned_in_ci_or_default` | `false` |
| `tor_process_stdout_streamed_in_ci_or_default` | `false` |
| `tor_process_stderr_streamed_in_ci_or_default` | `false` |
| `tor_process_output_parsed_in_ci_or_default` | `false` |
| `tor_bootstrap_progress_parsed_from_live_output_in_ci_or_default` | `false` |
| `tor_readiness_derived_from_live_process_in_ci_or_default` | `false` |
| `tor_readiness_derived_from_live_output_in_ci_or_default` | `false` |
| `tor_shutdown_signal_sent_in_ci_or_default` | `false` |
| `tor_kill_attempted_in_ci_or_default` | `false` |
| `tor_wait_attempted_in_ci_or_default` | `false` |
| `tor_runtime_directory_deleted_in_ci_or_default` | `false` |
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
