# Tor Runtime Private-Alpha Live Shutdown Cleanup

L.T.O.R is an **experimental Tor-first privacy browser prototype** in **private alpha**. This document defines **live shutdown cleanup** — the first gated private-alpha shutdown/cleanup layer after live spawn, process handle capture, sanitized output capture, and diagnostic bootstrap readiness.

This is an **experimental prototype**. **Manual validation required**. It does not guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

**The planner is diagnostics/check-only and never sends shutdown signals, kills or waits on processes, deletes directories, inspects live processes, spawns, connects, or applies proxy. A gated cleanup function exists but is compiled out of test builds and blocked in CI/default runtime. Placeholder cleanup does not authorize CEF proxy apply or browsing.**

## What This Layer Does Not Do

- does not spawn or execute Tor in default runtime or CI
- does not perform live shutdown cleanup in default runtime or CI
- does not send shutdown signals, kill processes, wait on processes, or delete runtime directories/files on this branch
- does not inspect live processes from the planner
- does not accept arbitrary PID shutdown — captured handle from handle capture layer is required
- does not expose raw PID, binary path, private paths, raw output, environment variables, process internals, or secrets in diagnostics
- does not prove anonymity
- does not connect to Tor
- does not query the control port
- does not probe SOCKS
- does not perform network, DNS, or leak tests
- does not apply live CEF proxy settings
- does not unlock external browsing

Normal CI remains **CEF-free, Tor-free, network-free, signing-free**.

## Planner vs. Explicit Cleanup

1. **Planner — `plan_tor_runtime_private_alpha_live_shutdown_cleanup()`**: diagnostics/check-only. Never sends signals, kills, waits, or deletes. Used by session diagnostics, prototype checks, and CI.
2. **Explicit cleanup — `attempt_private_alpha_live_shutdown_cleanup(...)`**: may model placeholder cleanup labels only after a captured process handle is supplied. Never invoked from default runtime, session diagnostics, prototype checks, normal validation scripts, or CI. Compiled out of test builds. No live shutdown is performed on this branch.

## Cleanup Gates (all required)

| Gate | Blocked reason if missing |
|------|---------------------------|
| Explicit private-alpha opt-in (arg + `LTOR_RUN_TOR_RUNTIME_TESTS`) | `explicit_opt_in_required` |
| Manual validation checkpoint acknowledged | `manual_validation_required` |
| Upstream prerequisites (spawn, handle capture, output capture, bootstrap readiness, shutdown cleanup scaffolds) | `prerequisites_not_met` |
| Live process handle capture succeeded | `captured_process_handle_required` |
| Valid `PrivateAlphaLiveCapturedProcessHandle` supplied (not arbitrary PID) | `captured_process_handle_invalid` |
| Dedicated manual env var `LTOR_PRIVATE_ALPHA_LIVE_SHUTDOWN_CLEANUP=1` | `manual_shutdown_cleanup_env_var_required` |

Placeholder cleanup models labels only — `cleanup_performed` remains `false` on this branch.

## CI-Safe Check

```sh
./scripts/ltor-prototype.sh tor-runtime-private-alpha-live-shutdown-cleanup-check
```

```rust
ltor_tor::plan_tor_runtime_private_alpha_live_shutdown_cleanup()
BrowserSession::tor_runtime_private_alpha_live_shutdown_cleanup_diagnostics()
```

## Gate States

`live_shutdown_cleanup_scaffold_only`, `explicit_opt_in_required`, `captured_process_handle_required`, `manual_private_alpha_only`, `cleanup_blocked_without_captured_handle`, `cleanup_placeholder_only`, `not_ready_for_cef_proxy_apply`, `not_ready_for_browsing`, `inert_in_ci`, `unknown`

Default state: `live_shutdown_cleanup_scaffold_only`

## Decision Labels

`deny`, `block`, `live_shutdown_cleanup_scaffold_only`, `explicit_opt_in_required`, `captured_process_handle_required`, `manual_private_alpha_only`, `cleanup_placeholder_only`, `not_ready_for_browsing`

Default decision: `live_shutdown_cleanup_scaffold_only`

## Next-Step Recommendations

`continue_shutdown_cleanup_design`, `manual_validation_review_required`, `ready_for_private_alpha_proxy_apply_design`, `blocked_missing_process_handle_gate`, `unknown`

Default recommendation: `manual_validation_review_required`

Likely next branch: `feature/cef-tor-proxy-apply-gated-live-readiness`

## Manual Validation Plan (Private Alpha)

1. Run `./scripts/check-tor-runtime-private-alpha-live-shutdown-cleanup.sh`
2. Confirm planner diagnostics show `live_shutdown_cleanup_scaffold_only` and all destructive `*_attempted` / `*_sent` flags false
3. Confirm cleanup function is added but not called by default or in CI
4. Confirm cleanup blocks without captured process handle
5. Manual shutdown cleanup placeholder (developer only, outside CI, non-test build):
   ```sh
   export LTOR_RUN_TOR_RUNTIME_TESTS=1
   export LTOR_TOR_BINARY=/absolute/path/to/your/local/tor
   export LTOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTE=1
   export LTOR_PRIVATE_ALPHA_LIVE_PROCESS_HANDLE_CAPTURE=1
   export LTOR_PRIVATE_ALPHA_LIVE_OUTPUT_CAPTURE=1
   export LTOR_PRIVATE_ALPHA_LIVE_BOOTSTRAP_READINESS=1
   export LTOR_PRIVATE_ALPHA_LIVE_SHUTDOWN_CLEANUP=1
   # 1–4: spawn, handle capture, output capture, bootstrap readiness
   # 5. attempt_private_alpha_live_shutdown_cleanup(request, captured_handle)
   ```
6. Do not apply CEF proxy, probe SOCKS, query control port, or unlock browsing
7. Do not claim anonymity or production readiness

## Scaffold Summary

| Field | Default |
|-------|---------|
| `tor_private_alpha_live_shutdown_cleanup_scaffold_enabled` | `true` |
| `tor_private_alpha_live_shutdown_cleanup_diagnostics_only` | `true` |
| `tor_private_alpha_live_shutdown_cleanup_enabled_by_default` | `false` |
| `tor_private_alpha_live_shutdown_cleanup_state` | `live_shutdown_cleanup_scaffold_only` |
| `tor_private_alpha_live_shutdown_cleanup_decision` | `live_shutdown_cleanup_scaffold_only` |
| `tor_private_alpha_live_shutdown_cleanup_opt_in_required` | `true` |
| `tor_private_alpha_live_shutdown_cleanup_performed` | `false` |
| `tor_private_alpha_live_shutdown_cleanup_called_in_ci_or_default` | `false` |
| `tor_private_alpha_captured_process_handle_required` | `true` |
| `tor_private_alpha_arbitrary_pid_shutdown_allowed` | `false` |
| `tor_private_alpha_shutdown_signal_sent` | `false` |
| `tor_private_alpha_process_kill_attempted` | `false` |
| `tor_private_alpha_process_wait_attempted` | `false` |
| `tor_private_alpha_runtime_directory_delete_attempted` | `false` |
| `tor_private_alpha_raw_process_internals_exposed` | `false` |
| `tor_private_alpha_raw_process_id_exposed` | `false` |
| `tor_private_alpha_raw_binary_path_exposed` | `false` |
| `tor_private_alpha_raw_output_exposed` | `false` |
| `tor_private_alpha_env_exposed` | `false` |
| `tor_private_alpha_private_paths_exposed` | `false` |
| `tor_private_alpha_secret_like_values_exposed` | `false` |
| `tor_process_spawned` | `false` |
| `tor_binary_executed` | `false` |
| `tor_process_id_assigned` | `false` |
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
| `tor_private_alpha_next_step_recommendation` | `manual_validation_review_required` |

Public release remains **not ready**.
