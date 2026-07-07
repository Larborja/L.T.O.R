# Tor Runtime Opt-In Launch Execution Gate

L.T.O.R is an **experimental Tor-first privacy browser prototype** in **private alpha**. This document describes the **opt-in Tor launch execution gate scaffold** that models the final explicit execution gate required before any future local/manual Tor launch can occur.

This is an **experimental prototype** planning scaffold — **Manual validation required** before any live Tor launch claims. It does **not** guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

## What This Execution Gate Scaffold Does Not Do

Opt-in Tor launch execution gate **does not**:

- does not launch Tor
- does not execute Tor
- does not spawn a Tor process
- does not assign a process ID
- does not stream or parse stdout/stderr
- does not parse bootstrap progress from process output
- does not use or query the Tor control port
- does not probe the SOCKS port
- does not derive readiness from a live process
- does not connect to Tor
- does not make DNS/network/leak tests
- does not apply live CEF proxy settings
- does not unlock external browsing
- bundle Tor or require a Tor binary path by default

Normal CI remains **CEF-free, Tor-free, network-free, signing-free**.

## CI-Safe Check Command

```sh
./scripts/ltor-prototype.sh tor-runtime-opt-in-launch-execution-gate-check
# or
./scripts/check-tor-runtime-opt-in-launch-execution-gate.sh
```

Rust diagnostics:

```rust
ltor_tor::plan_tor_runtime_opt_in_launch_execution_gate()
BrowserSession::tor_runtime_opt_in_launch_execution_gate_diagnostics()
```

## Prerequisites (Planning Only)

Future Tor launch execution is expected to require, in order:

1. **Local binary detection** — `BrowserSession::tor_runtime_local_binary_detection_diagnostics()`
2. **Launch command planning** — `BrowserSession::tor_opt_in_launch_command_diagnostics()`
3. **Opt-in process supervision** — `BrowserSession::tor_runtime_opt_in_process_supervision_diagnostics()`
4. **Readiness-from-local-process** (not live) — `BrowserSession::tor_runtime_readiness_from_local_process_diagnostics()`
5. **Explicit private-alpha opt-in** — `LTOR_RUN_TOR_RUNTIME_TESTS=1` (not used to execute Tor here)
6. **Manual validation** — documented checklist only

This scaffold labels prerequisites only; it does not enforce or perform them.

## Execution Gate Summary

| Field | Default | Meaning |
|-------|---------|---------|
| `tor_opt_in_launch_execution_gate_enabled` | `true` | Execution gate scaffold present |
| `tor_opt_in_launch_execution_gate_enabled_by_default` | `false` | Disabled in default runtime |
| `tor_opt_in_launch_execution_gate_diagnostics_only` | `true` | Labels only; no live execution |
| `tor_opt_in_launch_execution_gate_state` | `explicit_opt_in_required` | Gate lifecycle state |
| `tor_opt_in_launch_execution_gate_decision` | `require_explicit_private_alpha_opt_in` | Planning decision label |
| `tor_launch_execution_requires_explicit_opt_in` | `true` | Explicit opt-in required later |
| `tor_launch_execution_requires_binary_detection` | `true` | Binary detection prerequisite |
| `tor_launch_execution_requires_launch_command` | `true` | Launch command prerequisite |
| `tor_launch_execution_requires_process_supervision` | `true` | Supervision prerequisite |
| `tor_launch_execution_requires_manual_validation` | `true` | Manual validation prerequisite |
| `tor_launch_execution_allowed_by_default` | `false` | Execution blocked by default |
| `tor_binary_executed` | `false` | Tor binary not executed |
| `tor_process_spawned` | `false` | No Tor process spawned |
| `tor_process_id_assigned` | `false` | No PID assigned |
| `tor_process_stdout_streamed` | `false` | No stdout streaming |
| `tor_process_stderr_streamed` | `false` | No stderr streaming |
| `tor_process_output_parsed` | `false` | No process output parsed |
| `tor_bootstrap_progress_parsed` | `false` | No bootstrap progress parsed |
| `tor_readiness_derived_from_live_process` | `false` | Readiness not from live process |
| `tor_control_port_used` | `false` | Control port not used |
| `tor_control_port_queried` | `false` | Control port not queried |
| `tor_socks_port_probed` | `false` | SOCKS port not probed |
| `network_validation_performed` | `false` | No network validation in CI |
| `dns_leak_test_performed` | `false` | No DNS/leak tests |
| `cef_proxy_apply_performed` | `false` | No CEF proxy apply |
| `external_browsing_unlocked` | `false` | External browsing not unlocked |
| `manual_validation_required` | `true` | Manual validation required later |

Reserved state labels: `disabled`, `explicit_opt_in_required`, `binary_detection_required`, `launch_command_required`, `process_supervision_required`, `manual_validation_required`, `execution_blocked_by_default`, `unknown`.

Reserved decision labels: `deny`, `block`, `diagnostics_only`, `require_explicit_private_alpha_opt_in`, `allow_future_execution_only_after_all_manual_gates`.

## Related Scaffolds

Inspect together (no side effects):

- `BrowserSession::tor_runtime_opt_in_launch_execution_gate_diagnostics()`
- `BrowserSession::tor_runtime_local_binary_detection_diagnostics()`
- `BrowserSession::tor_opt_in_launch_command_diagnostics()`
- `BrowserSession::tor_runtime_opt_in_process_supervision_diagnostics()`
- `BrowserSession::tor_runtime_readiness_from_local_process_diagnostics()`
- `BrowserSession::tor_runtime_readiness_status_diagnostics()`
- `BrowserSession::cef_proxy_apply_readiness_guard_diagnostics()`

## Private-Alpha Validation Notes

Record in [templates/local-alpha-runtime-validation-results.md](templates/local-alpha-runtime-validation-results.md):

1. Output of `./scripts/ltor-prototype.sh tor-runtime-opt-in-launch-execution-gate-check`
2. Confirm `tor_opt_in_launch_execution_gate_enabled_by_default: false` and `tor_launch_execution_allowed_by_default: false`
3. Confirm `tor_launch_execution_requires_binary_detection: true`, `tor_launch_execution_requires_launch_command: true`, and `tor_launch_execution_requires_process_supervision: true`
4. Confirm `tor_binary_executed: false`, `tor_process_spawned: false`, and no PID assigned
5. Confirm `cef_proxy_apply_performed: false` and `external_browsing_unlocked: false`
6. Statement: **does not guarantee anonymity; not production ready**

See also: [cef-enforcement-plan.md](cef-enforcement-plan.md), [tor-runtime-opt-in-process-supervision.md](tor-runtime-opt-in-process-supervision.md), [tor-runtime-readiness-from-local-process.md](tor-runtime-readiness-from-local-process.md), [tor-runtime.md](tor-runtime.md).
