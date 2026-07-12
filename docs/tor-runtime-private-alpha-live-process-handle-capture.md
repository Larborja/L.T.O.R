# Tor Runtime Private-Alpha Live Process Handle Capture

L.T.O.R is an **experimental Tor-first privacy browser prototype** in **private alpha**. This document defines **live process handle capture** — safe modeling of the process handle returned by the explicitly gated live Tor spawn implementation.

This is an **experimental prototype**. **Manual validation required**. It does not guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

**The planner is diagnostics/check-only and never spawns or captures. A gated capture function exists but is compiled out of test builds and blocked in CI/default runtime. It does not authorize browsing or CEF proxy apply.**

## What This Layer Does Not Do

- does not spawn or execute Tor in default runtime or CI
- does not capture a real handle in default runtime or CI
- does not assign a Tor PID in default runtime or CI
- does not expose raw PID or raw binary paths in diagnostics
- does not stream stdout or stderr
- does not parse live output
- does not derive readiness from a live process or live output
- does not wait, kill, terminate, or restart the process
- does not send shutdown signals or delete runtime directories
- does not connect to Tor
- does not query the control port
- does not probe SOCKS
- does not perform network, DNS, or leak tests
- does not apply live CEF proxy settings
- does not call live CEF proxy mutation APIs
- does not unlock external browsing
- does not allow direct clearnet fallback
- does not add proxy bypass rules

Normal CI remains **CEF-free, Tor-free, network-free, signing-free**.

## Planner vs. Explicit Capture

1. **Planner — `plan_tor_runtime_private_alpha_live_process_handle_capture()`**: diagnostics/check-only. Never spawns or captures. Used by session diagnostics, prototype checks, and CI.
2. **Explicit capture — `attempt_private_alpha_live_process_handle_capture(...)`**: may take ownership of a `std::process::Child` only after the gated live spawn implementation succeeds. Never invoked from default runtime, session diagnostics, prototype checks, normal validation scripts, or CI. Compiled out of test builds (`#[cfg(test)]` stub always blocks).

## Capture Gates (all required)

| Gate | Blocked reason if missing |
|------|---------------------------|
| Explicit private-alpha opt-in (arg + `LTOR_RUN_TOR_RUNTIME_TESTS`) | `explicit_opt_in_required` |
| Manual validation checkpoint acknowledged | `manual_validation_required` |
| Upstream prerequisites (spawn implementation, process handle lifecycle, shutdown cleanup) | `prerequisites_not_met` |
| Live spawn execution succeeded (`process_spawned`, `process_id_assigned`) | `live_spawn_required_before_capture` |
| Dedicated manual capture env var `LTOR_PRIVATE_ALPHA_LIVE_PROCESS_HANDLE_CAPTURE=1` | `manual_capture_env_var_required` |

## Sanitized Ownership Metadata

When capture succeeds under a deliberate manual private-alpha developer run, only sanitized metadata is recorded:

- `capture_available`, `handle_captured`, `pid_exists` (boolean only — no raw PID)
- `raw_pid_exposed: false`, `raw_binary_path_exposed: false`
- `stdout_handle_attached: false`, `stderr_handle_attached: false` (spawn uses null stdio)
- `eligible_for_future_cleanup: true`

The owned `PrivateAlphaLiveCapturedProcessHandle` holds the `Child` for future lifecycle integration but does not expose raw PID or paths in diagnostics.

## CI-Safe Check

```sh
./scripts/ltor-prototype.sh tor-runtime-private-alpha-live-process-handle-capture-check
```

```rust
ltor_tor::plan_tor_runtime_private_alpha_live_process_handle_capture()
BrowserSession::tor_runtime_private_alpha_live_process_handle_capture_diagnostics()
```

## Gate States

`live_process_handle_capture_scaffold_only`, `explicit_opt_in_required`, `live_spawn_required_before_capture`, `manual_private_alpha_only`, `handle_capture_blocked_without_spawn`, `not_ready_for_browsing`, `inert_in_ci`, `unknown`

Default state: `live_process_handle_capture_scaffold_only`

## Decision Labels

`deny`, `block`, `live_process_handle_capture_scaffold_only`, `explicit_opt_in_required`, `live_spawn_required_before_capture`, `manual_private_alpha_only`, `not_ready_for_browsing`

Default decision: `live_process_handle_capture_scaffold_only`

Likely next branch: `feature/tor-runtime-private-alpha-live-output-capture`

## Manual Validation Plan (Private Alpha)

1. Run `./scripts/check-tor-runtime-private-alpha-live-process-handle-capture.sh`
2. Confirm planner diagnostics show `live_process_handle_capture_scaffold_only` and all `*_in_ci_or_default` flags false
3. Confirm capture function is added but not called by default or in CI
4. Confirm capture blocks without successful live spawn
5. Manual handle capture (developer only, outside CI, non-test build):
   ```sh
   export LTOR_RUN_TOR_RUNTIME_TESTS=1
   export LTOR_TOR_BINARY=/absolute/path/to/your/local/tor
   export LTOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTE=1
   export LTOR_PRIVATE_ALPHA_LIVE_PROCESS_HANDLE_CAPTURE=1
   # 1. attempt_private_alpha_live_spawn_execution_implementation(...) — must succeed
   # 2. pass resulting Child to attempt_private_alpha_live_process_handle_capture(...)
   ```
6. Do not wait/kill/stream/parse/connect/query/probe/apply-proxy/unlock browsing
7. Do not claim anonymity or production readiness

## Scaffold Summary

| Field | Default |
|-------|---------|
| `tor_private_alpha_live_process_handle_capture_enabled` | `true` |
| `tor_private_alpha_live_process_handle_capture_enabled_by_default` | `false` |
| `tor_private_alpha_live_process_handle_capture_planner_diagnostics_only` | `true` |
| `tor_private_alpha_live_process_handle_capture_state` | `live_process_handle_capture_scaffold_only` |
| `tor_private_alpha_live_process_handle_capture_decision` | `live_process_handle_capture_scaffold_only` |
| `tor_private_alpha_live_process_handle_capture_requires_explicit_opt_in` | `true` |
| `tor_private_alpha_live_process_handle_capture_requires_live_spawn_execution_implementation` | `true` |
| `tor_private_alpha_live_process_handle_capture_requires_process_handle_lifecycle` | `true` |
| `tor_private_alpha_live_process_handle_capture_requires_shutdown_cleanup` | `true` |
| `tor_private_alpha_live_process_handle_capture_local_tor_binary_must_be_developer_supplied` | `true` |
| `tor_private_alpha_live_process_handle_capture_bundled_tor_binary_allowed` | `false` |
| `tor_private_alpha_live_process_handle_capture_function_added` | `true` |
| `tor_private_alpha_live_process_handle_capture_function_called_by_default` | `false` |
| `tor_private_alpha_live_process_handle_capture_function_called_in_ci` | `false` |
| `tor_private_alpha_live_process_handle_capture_blocked_without_live_spawn` | `true` |
| `tor_private_alpha_live_process_handle_capture_real_handle_captured_in_ci_or_default` | `false` |
| `tor_private_alpha_live_process_handle_capture_pid_assigned_in_ci_or_default` | `false` |
| `tor_private_alpha_live_process_handle_capture_raw_pid_exposed` | `false` |
| `tor_private_alpha_live_process_handle_capture_raw_binary_path_exposed` | `false` |
| `tor_private_alpha_live_process_handle_capture_stdout_handle_attached_in_ci_or_default` | `false` |
| `tor_private_alpha_live_process_handle_capture_stderr_handle_attached_in_ci_or_default` | `false` |
| `tor_private_alpha_live_process_handle_capture_eligible_for_future_cleanup` | `true` |
| `tor_private_alpha_live_process_handle_capture_authorizes_cef_proxy_apply` | `false` |
| `tor_private_alpha_live_process_handle_capture_authorizes_browsing` | `false` |
| `tor_private_alpha_live_process_handle_capture_public_release_ready` | `false` |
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
