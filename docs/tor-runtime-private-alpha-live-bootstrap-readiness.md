# Tor Runtime Private-Alpha Live Bootstrap Readiness

L.T.O.R is an **experimental Tor-first privacy browser prototype** in **private alpha**. This document defines **live bootstrap readiness** — the first gated private-alpha bootstrap readiness signal derived from sanitized bounded live output capture summaries.

This is an **experimental prototype**. **Manual validation required**. It does not guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

**The planner is diagnostics/check-only and never spawns, captures, streams, parses live output, connects, or applies proxy. A gated readiness function exists but is compiled out of test builds and blocked in CI/default runtime. Diagnostic readiness does not authorize CEF proxy apply or browsing.**

## What This Layer Does Not Do

- does not spawn or execute Tor in default runtime or CI
- does not perform live readiness in default runtime or CI
- does not read raw process output directly — consumes sanitized capture summaries only
- does not expose raw output, private paths, or secrets in diagnostics
- does not prove anonymity
- does not connect to Tor
- does not query the control port
- does not probe SOCKS
- does not perform network, DNS, or leak tests
- does not apply live CEF proxy settings
- does not unlock external browsing

Normal CI remains **CEF-free, Tor-free, network-free, signing-free**.

## Planner vs. Explicit Readiness

1. **Planner — `plan_tor_runtime_private_alpha_live_bootstrap_readiness()`**: diagnostics/check-only. Never parses live output. Used by session diagnostics, prototype checks, and CI.
2. **Explicit readiness — `attempt_private_alpha_live_bootstrap_readiness(...)`**: may parse `Bootstrapped N%` from sanitized captured lines only after live spawn, handle capture, and output capture succeed. Never invoked from default runtime, session diagnostics, prototype checks, normal validation scripts, or CI. Compiled out of test builds.

## Readiness Gates (all required)

| Gate | Blocked reason if missing |
|------|---------------------------|
| Explicit private-alpha opt-in (arg + `LTOR_RUN_TOR_RUNTIME_TESTS`) | `explicit_opt_in_required` |
| Manual validation checkpoint acknowledged | `manual_validation_required` |
| Upstream prerequisites (spawn, handle capture, output capture scaffolds) | `prerequisites_not_met` |
| Live output capture succeeded with sanitized summary | `live_output_capture_required` |
| Dedicated manual env var `LTOR_PRIVATE_ALPHA_LIVE_BOOTSTRAP_READINESS=1` | `manual_bootstrap_readiness_env_var_required` |
| Valid `Bootstrapped N%` signal in sanitized lines | `readiness_blocked_without_sanitized_output` |

Diagnostic readiness requires `Bootstrapped 100%` in sanitized captured output. Progress below 100% returns `bootstrap_not_complete` (blocked for readiness purposes).

## Conservative Parsing Rules

- consumes sanitized lines from output capture summary only
- accepts `Bootstrapped N%` where N is 0–100
- rejects malformed lines
- rejects lines containing raw private paths (`/Users/`, `/home/`) or secret-like tokens
- diagnostic readiness only — does not authorize CEF proxy apply or browsing

## CI-Safe Check

```sh
./scripts/ltor-prototype.sh tor-runtime-private-alpha-live-bootstrap-readiness-check
```

```rust
ltor_tor::plan_tor_runtime_private_alpha_live_bootstrap_readiness()
BrowserSession::tor_runtime_private_alpha_live_bootstrap_readiness_diagnostics()
```

## Gate States

`live_bootstrap_readiness_scaffold_only`, `explicit_opt_in_required`, `live_output_capture_required`, `manual_private_alpha_only`, `readiness_blocked_without_sanitized_output`, `diagnostic_readiness_only`, `not_ready_for_cef_proxy_apply`, `not_ready_for_browsing`, `inert_in_ci`, `unknown`

Default state: `live_bootstrap_readiness_scaffold_only`

## Decision Labels

`deny`, `block`, `live_bootstrap_readiness_scaffold_only`, `explicit_opt_in_required`, `live_output_capture_required`, `manual_private_alpha_only`, `diagnostic_readiness_only`, `not_ready_for_browsing`

Default decision: `live_bootstrap_readiness_scaffold_only`

Likely next branch: `feature/tor-runtime-private-alpha-live-shutdown-cleanup`

## Manual Validation Plan (Private Alpha)

1. Run `./scripts/check-tor-runtime-private-alpha-live-bootstrap-readiness.sh`
2. Confirm planner diagnostics show `live_bootstrap_readiness_scaffold_only` and all `*_in_ci_or_default` flags false
3. Confirm readiness function is added but not called by default or in CI
4. Confirm readiness blocks without sanitized live output capture
5. Manual bootstrap readiness (developer only, outside CI, non-test build):
   ```sh
   export LTOR_RUN_TOR_RUNTIME_TESTS=1
   export LTOR_TOR_BINARY=/absolute/path/to/your/local/tor
   export LTOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTE=1
   export LTOR_PRIVATE_ALPHA_LIVE_PROCESS_HANDLE_CAPTURE=1
   export LTOR_PRIVATE_ALPHA_LIVE_OUTPUT_CAPTURE=1
   export LTOR_PRIVATE_ALPHA_LIVE_BOOTSTRAP_READINESS=1
   # 1–3: spawn, handle capture, output capture with sanitized lines including "Bootstrapped 100%"
   # 4. attempt_private_alpha_live_bootstrap_readiness(...)
   ```
6. Do not apply CEF proxy, probe SOCKS, query control port, or unlock browsing
7. Do not claim anonymity or production readiness

## Scaffold Summary

| Field | Default |
|-------|---------|
| `tor_private_alpha_live_bootstrap_readiness_enabled` | `true` |
| `tor_private_alpha_live_bootstrap_readiness_enabled_by_default` | `false` |
| `tor_private_alpha_live_bootstrap_readiness_planner_diagnostics_only` | `true` |
| `tor_private_alpha_live_bootstrap_readiness_state` | `live_bootstrap_readiness_scaffold_only` |
| `tor_private_alpha_live_bootstrap_readiness_decision` | `live_bootstrap_readiness_scaffold_only` |
| `tor_private_alpha_live_bootstrap_readiness_requires_explicit_opt_in` | `true` |
| `tor_private_alpha_live_bootstrap_readiness_requires_live_output_capture` | `true` |
| `tor_private_alpha_live_bootstrap_readiness_requires_live_process_handle_capture` | `true` |
| `tor_private_alpha_live_bootstrap_readiness_requires_live_spawn_execution_implementation` | `true` |
| `tor_private_alpha_live_bootstrap_readiness_local_tor_binary_must_be_developer_supplied` | `true` |
| `tor_private_alpha_live_bootstrap_readiness_bundled_tor_binary_allowed` | `false` |
| `tor_private_alpha_live_bootstrap_readiness_function_added` | `true` |
| `tor_private_alpha_live_bootstrap_readiness_function_called_by_default` | `false` |
| `tor_private_alpha_live_bootstrap_readiness_function_called_in_ci` | `false` |
| `tor_private_alpha_live_bootstrap_readiness_blocked_without_live_output_capture` | `true` |
| `tor_private_alpha_live_bootstrap_readiness_blocked_without_manual_env` | `true` |
| `tor_private_alpha_live_bootstrap_readiness_performed_in_ci_or_default` | `false` |
| `tor_private_alpha_live_bootstrap_readiness_from_sanitized_output_only` | `true` |
| `tor_private_alpha_live_bootstrap_readiness_raw_output_exposed` | `false` |
| `tor_private_alpha_live_bootstrap_readiness_private_paths_exposed` | `false` |
| `tor_private_alpha_live_bootstrap_readiness_secrets_exposed` | `false` |
| `tor_private_alpha_live_bootstrap_readiness_authorizes_cef_proxy_apply` | `false` |
| `tor_private_alpha_live_bootstrap_readiness_authorizes_browsing` | `false` |
| `tor_private_alpha_live_bootstrap_readiness_public_release_ready` | `false` |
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
