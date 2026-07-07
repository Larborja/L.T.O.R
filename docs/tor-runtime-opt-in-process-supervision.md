# Tor Runtime Opt-In Process Supervision

L.T.O.R is an **experimental Tor-first privacy browser prototype** in **private alpha**. This document describes the **opt-in Tor process supervision scaffold** that models the future supervised Tor process lifecycle for manual validation.

This is an **experimental prototype** planning scaffold — **Manual validation required** before any live Tor supervision claims. It does **not** guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

## What This Supervision Scaffold Does Not Do

Opt-in Tor process supervision **does not**:

- does not spawn Tor
- does not execute Tor
- does not assign a process ID
- does not stream stdout/stderr
- does not activate restart or shutdown policies
- does not derive readiness from a live process
- does not connect to Tor
- does not use Tor control port
- does not make DNS/network/leak tests
- does not apply live CEF proxy settings
- does not unlock external browsing
- bundle Tor or require a Tor binary path by default

Normal CI remains **CEF-free, Tor-free, network-free, signing-free**.

## CI-Safe Check Command

```sh
./scripts/ltor-prototype.sh tor-runtime-opt-in-process-supervision-check
# or
./scripts/check-tor-runtime-opt-in-process-supervision.sh
```

Rust diagnostics:

```rust
ltor_tor::plan_tor_runtime_opt_in_process_supervision()
BrowserSession::tor_runtime_opt_in_process_supervision_diagnostics()
```

## Prerequisites (Planning Only)

Future supervised Tor process management is expected to require, in order:

1. **Local binary detection** — `BrowserSession::tor_runtime_local_binary_detection_diagnostics()`
2. **Launch command planning** — `BrowserSession::tor_opt_in_launch_command_diagnostics()`
3. **Explicit private-alpha opt-in** — `LTOR_RUN_TOR_RUNTIME_TESTS=1` (not used to spawn Tor here)

This scaffold labels prerequisites only; it does not enforce or perform them.

## Supervision Summary

| Field | Default | Meaning |
|-------|---------|---------|
| `tor_opt_in_process_supervision_enabled` | `true` | Supervision scaffold present |
| `tor_opt_in_process_supervision_enabled_by_default` | `false` | Disabled in default runtime |
| `tor_opt_in_process_supervision_diagnostics_only` | `true` | Labels only; no live supervision |
| `tor_opt_in_process_supervision_state` | `explicit_opt_in_required` | Supervision lifecycle state |
| `tor_opt_in_process_supervision_decision` | `require_explicit_private_alpha_opt_in` | Planning decision label |
| `tor_opt_in_process_supervision_requires_explicit_opt_in` | `true` | Explicit opt-in required later |
| `tor_opt_in_process_supervision_requires_binary_detection` | `true` | Binary detection prerequisite |
| `tor_opt_in_process_supervision_requires_launch_command` | `true` | Launch command prerequisite |
| `tor_process_spawned` | `false` | No Tor process spawned |
| `tor_process_id_assigned` | `false` | No PID assigned |
| `tor_process_stdout_streamed` | `false` | No stdout streaming |
| `tor_process_stderr_streamed` | `false` | No stderr streaming |
| `tor_process_restart_policy_active` | `false` | No restart policy active |
| `tor_process_shutdown_signal_sent` | `false` | No shutdown signal sent |
| `tor_readiness_derived_from_live_process` | `false` | Readiness not from live process |
| `tor_control_port_used` | `false` | Control port not used |
| `tor_connect_attempted` | `false` | No connection attempt |
| `network_validation_performed` | `false` | No network validation in CI |
| `cef_proxy_apply_performed` | `false` | No CEF proxy apply |
| `external_browsing_unlocked` | `false` | External browsing not unlocked |
| `manual_validation_required` | `true` | Manual validation required later |

Reserved state labels: `disabled`, `explicit_opt_in_required`, `binary_detection_required`, `launch_command_required`, `supervision_planned`, `manual_validation_required`, `unknown`.

Reserved decision labels: `deny`, `block`, `plan_only`, `require_explicit_private_alpha_opt_in`, `allow_future_supervision_only_with_explicit_opt_in`.

## Related Scaffolds

Inspect together (no side effects):

- `BrowserSession::tor_runtime_opt_in_process_supervision_diagnostics()`
- `BrowserSession::tor_runtime_local_binary_detection_diagnostics()`
- `BrowserSession::tor_opt_in_local_launch_diagnostics()`
- `BrowserSession::tor_opt_in_launch_command_diagnostics()`
- `BrowserSession::tor_runtime_readiness_status_diagnostics()`
- `BrowserSession::tor_supervision_diagnostics()`

## Private-Alpha Validation Notes

Record in [templates/local-alpha-runtime-validation-results.md](templates/local-alpha-runtime-validation-results.md):

1. Output of `./scripts/ltor-prototype.sh tor-runtime-opt-in-process-supervision-check`
2. Confirm `tor_opt_in_process_supervision_enabled_by_default: false` and `tor_process_spawned: false`
3. Confirm `tor_opt_in_process_supervision_requires_binary_detection: true` and `tor_opt_in_process_supervision_requires_launch_command: true`
4. Confirm `tor_readiness_derived_from_live_process: false` and no PID assigned
5. Confirm external browsing remained blocked and Tor was not spawned
6. Statement: **does not guarantee anonymity; not production ready**

See also: [cef-enforcement-plan.md](cef-enforcement-plan.md), [tor-runtime-local-binary-detection.md](tor-runtime-local-binary-detection.md), [tor-runtime.md](tor-runtime.md), [tor-runtime-supervision-plan.md](tor-runtime-supervision-plan.md).
