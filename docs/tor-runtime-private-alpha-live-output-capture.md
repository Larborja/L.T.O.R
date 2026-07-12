# Tor Runtime Private-Alpha Live Output Capture

L.T.O.R is an **experimental Tor-first privacy browser prototype** in **private alpha**. This document defines **live output capture** — safe modeling of sanitized bounded stdout/stderr summaries from a captured Tor process handle after explicit gated live spawn.

This is an **experimental prototype**. **Manual validation required**. It does not guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

**The planner is diagnostics/check-only and never spawns, captures, streams, parses, or derives readiness. A gated capture function exists but is compiled out of test builds and blocked in CI/default runtime. It does not authorize readiness, CEF proxy apply, or browsing.**

## What This Layer Does Not Do

- does not spawn or execute Tor in default runtime or CI
- does not perform live capture in default runtime or CI
- does not expose raw output, raw private paths, secrets, or environment in diagnostics
- does not parse bootstrap progress or derive readiness from live output
- does not wait for process exit, kill, or terminate the process
- does not connect to Tor
- does not query the control port
- does not probe SOCKS
- does not perform network, DNS, or leak tests
- does not apply live CEF proxy settings
- does not unlock external browsing

Normal CI remains **CEF-free, Tor-free, network-free, signing-free**.

## Planner vs. Explicit Capture

1. **Planner — `plan_tor_runtime_private_alpha_live_output_capture()`**: diagnostics/check-only. Never spawns, captures, streams, or parses. Used by session diagnostics, prototype checks, and CI.
2. **Explicit capture — `attempt_private_alpha_live_output_capture(...)`**: may sanitize bounded manual-harness stdout/stderr lines only after gated live spawn and handle capture succeed. Never invoked from default runtime, session diagnostics, prototype checks, normal validation scripts, or CI. Compiled out of test builds.

## Capture Gates (all required)

| Gate | Blocked reason if missing |
|------|---------------------------|
| Explicit private-alpha opt-in (arg + `LTOR_RUN_TOR_RUNTIME_TESTS`) | `explicit_opt_in_required` |
| Manual validation checkpoint acknowledged | `manual_validation_required` |
| Upstream prerequisites (spawn implementation, handle capture, stdout/stderr scaffold) | `prerequisites_not_met` |
| Live spawn execution succeeded | `live_spawn_required_before_capture` |
| Live process handle capture succeeded (`handle_captured`) | `captured_handle_required` |
| Dedicated manual output capture env var `LTOR_PRIVATE_ALPHA_LIVE_OUTPUT_CAPTURE=1` | `manual_output_capture_env_var_required` |

## Sanitized Bounded Summaries

- max lines: `DEFAULT_TOR_PRIVATE_ALPHA_LIVE_OUTPUT_CAPTURE_MAX_LINES` (16)
- max line length: `DEFAULT_TOR_PRIVATE_ALPHA_LIVE_OUTPUT_CAPTURE_MAX_LINE_LENGTH` (200)
- redacts private paths (`/Users/`, `/home/`) and secret-like tokens
- no raw output in planner diagnostics
- bootstrap readiness parsing belongs to a future branch

## CI-Safe Check

```sh
./scripts/ltor-prototype.sh tor-runtime-private-alpha-live-output-capture-check
```

```rust
ltor_tor::plan_tor_runtime_private_alpha_live_output_capture()
BrowserSession::tor_runtime_private_alpha_live_output_capture_diagnostics()
```

## Gate States

`live_output_capture_scaffold_only`, `explicit_opt_in_required`, `captured_handle_required`, `manual_private_alpha_only`, `output_capture_blocked_without_handle`, `not_ready_for_readiness`, `not_ready_for_browsing`, `inert_in_ci`, `unknown`

Default state: `live_output_capture_scaffold_only`

## Decision Labels

`deny`, `block`, `live_output_capture_scaffold_only`, `explicit_opt_in_required`, `captured_handle_required`, `manual_private_alpha_only`, `not_ready_for_readiness`, `not_ready_for_browsing`

Default decision: `live_output_capture_scaffold_only`

Likely next branch: `feature/tor-runtime-private-alpha-live-bootstrap-readiness`

## Manual Validation Plan (Private Alpha)

1. Run `./scripts/check-tor-runtime-private-alpha-live-output-capture.sh`
2. Confirm planner diagnostics show `live_output_capture_scaffold_only` and all `*_in_ci_or_default` flags false
3. Confirm capture function is added but not called by default or in CI
4. Confirm capture blocks without captured handle
5. Manual output capture (developer only, outside CI, non-test build):
   ```sh
   export LTOR_RUN_TOR_RUNTIME_TESTS=1
   export LTOR_TOR_BINARY=/absolute/path/to/your/local/tor
   export LTOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTE=1
   export LTOR_PRIVATE_ALPHA_LIVE_PROCESS_HANDLE_CAPTURE=1
   export LTOR_PRIVATE_ALPHA_LIVE_OUTPUT_CAPTURE=1
   # 1. attempt_private_alpha_live_spawn_execution_implementation(...) — must succeed
   # 2. attempt_private_alpha_live_process_handle_capture(...) — must succeed
   # 3. attempt_private_alpha_live_output_capture(...) with bounded manual-harness lines
   ```
6. Do not parse bootstrap readiness, connect, query control port, probe SOCKS, apply CEF proxy, or unlock browsing
7. Do not claim anonymity or production readiness

## Scaffold Summary

| Field | Default |
|-------|---------|
| `tor_private_alpha_live_output_capture_enabled` | `true` |
| `tor_private_alpha_live_output_capture_enabled_by_default` | `false` |
| `tor_private_alpha_live_output_capture_planner_diagnostics_only` | `true` |
| `tor_private_alpha_live_output_capture_state` | `live_output_capture_scaffold_only` |
| `tor_private_alpha_live_output_capture_decision` | `live_output_capture_scaffold_only` |
| `tor_private_alpha_live_output_capture_requires_explicit_opt_in` | `true` |
| `tor_private_alpha_live_output_capture_requires_live_process_handle_capture` | `true` |
| `tor_private_alpha_live_output_capture_requires_live_spawn_execution_implementation` | `true` |
| `tor_private_alpha_live_output_capture_requires_stdout_stderr_capture_scaffold` | `true` |
| `tor_private_alpha_live_output_capture_local_tor_binary_must_be_developer_supplied` | `true` |
| `tor_private_alpha_live_output_capture_bundled_tor_binary_allowed` | `false` |
| `tor_private_alpha_live_output_capture_function_added` | `true` |
| `tor_private_alpha_live_output_capture_function_called_by_default` | `false` |
| `tor_private_alpha_live_output_capture_function_called_in_ci` | `false` |
| `tor_private_alpha_live_output_capture_blocked_without_captured_handle` | `true` |
| `tor_private_alpha_live_output_capture_blocked_without_manual_env` | `true` |
| `tor_private_alpha_live_output_capture_live_capture_performed_in_ci_or_default` | `false` |
| `tor_private_alpha_live_output_capture_stdout_summary_available_in_ci_or_default` | `false` |
| `tor_private_alpha_live_output_capture_stderr_summary_available_in_ci_or_default` | `false` |
| `tor_private_alpha_live_output_capture_raw_output_exposed` | `false` |
| `tor_private_alpha_live_output_capture_private_paths_exposed` | `false` |
| `tor_private_alpha_live_output_capture_secrets_exposed` | `false` |
| `tor_private_alpha_live_output_capture_sanitized_summary_only` | `true` |
| `tor_private_alpha_live_output_capture_bounded_lines` | `true` |
| `tor_private_alpha_live_output_capture_bounded_line_length` | `true` |
| `tor_private_alpha_live_output_capture_authorizes_readiness` | `false` |
| `tor_private_alpha_live_output_capture_authorizes_cef_proxy_apply` | `false` |
| `tor_private_alpha_live_output_capture_authorizes_browsing` | `false` |
| `tor_private_alpha_live_output_capture_public_release_ready` | `false` |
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
