# Tor Runtime Manual Launch Opt-In Wire-Up

L.T.O.R is an **experimental Tor-first privacy browser prototype** in **private alpha**. This document describes the **Tor manual launch opt-in wire-up scaffold** that connects existing diagnostic gates into one opt-in launch planning path for future manual validation.

This is an **experimental prototype** structural wire-up — **Manual validation required** before any live Tor launch claims. It is **not** the live Tor launch branch. It does **not** guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

## What This Wire-Up Scaffold Does Not Do

Tor manual launch opt-in wire-up **does not**:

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
./scripts/ltor-prototype.sh tor-runtime-manual-launch-opt-in-wire-up-check
# or
./scripts/check-tor-runtime-manual-launch-opt-in-wire-up.sh
```

Rust diagnostics:

```rust
ltor_tor::plan_tor_runtime_manual_launch_opt_in_wire_up()
BrowserSession::tor_runtime_manual_launch_opt_in_wire_up_diagnostics()
```

## Connected Gates (Planning Labels Only)

The wire-up connects diagnostics from:

1. **Explicit private-alpha opt-in** — `tor_manual_launch_explicit_opt_in_required: true`
2. **Local binary detection** — `tor_manual_launch_binary_detection_connected: true`
3. **Launch command planning** — `tor_manual_launch_command_planning_connected: true`
4. **Opt-in process supervision** — `tor_manual_launch_process_supervision_connected: true`
5. **Readiness-from-local-process** — `tor_manual_launch_readiness_from_local_process_connected: true` (not live)
6. **Launch execution gate** — `tor_manual_launch_execution_gate_connected: true` (blocked by default)
7. **Manual launch dry-run report** — `tor_manual_launch_dry_run_report_connected: true`

## Wire-Up Summary

| Field | Default | Meaning |
|-------|---------|---------|
| `tor_manual_launch_opt_in_wire_up_enabled` | `true` | Wire-up scaffold present |
| `tor_manual_launch_opt_in_wire_up_enabled_by_default` | `false` | Disabled in default runtime |
| `tor_manual_launch_opt_in_wire_up_diagnostics_only` | `true` | Labels only; no live execution |
| `tor_manual_launch_opt_in_wire_up_state` | `explicit_opt_in_required` | Wire-up lifecycle state |
| `tor_manual_launch_opt_in_wire_up_decision` | `wire_up_only` | Planning decision label |
| `tor_manual_launch_explicit_opt_in_required` | `true` | Explicit opt-in required later |
| `tor_manual_launch_binary_detection_connected` | `true` | Binary detection wired as labels |
| `tor_manual_launch_command_planning_connected` | `true` | Launch command wired as labels |
| `tor_manual_launch_process_supervision_connected` | `true` | Supervision wired as labels |
| `tor_manual_launch_readiness_from_local_process_connected` | `true` | Readiness wired as labels (not live) |
| `tor_manual_launch_execution_gate_connected` | `true` | Execution gate wired as labels |
| `tor_manual_launch_dry_run_report_connected` | `true` | Dry-run report wired as labels |
| `tor_manual_launch_allowed_by_default` | `false` | Launch blocked by default |
| `tor_manual_launch_execution_performed` | `false` | No live execution performed |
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
| `dns_leak_warning_present` | `true` | DNS leak/manual validation warning |
| `cef_proxy_apply_performed` | `false` | No CEF proxy apply |
| `cef_proxy_apply_locked_until_tor_ready` | `true` | CEF proxy apply remains locked |
| `external_browsing_unlocked` | `false` | External browsing not unlocked |
| `external_browsing_locked_until_tor_ready` | `true` | External browsing remains locked |
| `direct_clearnet_fallback_allowed` | `false` | No direct clearnet fallback |
| `proxy_bypass_allowed` | `false` | No proxy bypass |

Reserved state labels: `disabled`, `explicit_opt_in_required`, `wire_up_planned`, `prerequisites_incomplete`, `manual_validation_required`, `execution_blocked_by_default`, `unknown`.

Reserved decision labels: `deny`, `block`, `wire_up_only`, `require_explicit_private_alpha_opt_in`, `allow_future_manual_launch_only_after_all_gates`.

## Related Scaffolds

Inspect together (no side effects):

- `BrowserSession::tor_runtime_manual_launch_opt_in_wire_up_diagnostics()`
- `BrowserSession::tor_runtime_manual_launch_dry_run_report_diagnostics()`
- `BrowserSession::tor_runtime_local_binary_detection_diagnostics()`
- `BrowserSession::tor_opt_in_launch_command_diagnostics()`
- `BrowserSession::tor_runtime_opt_in_process_supervision_diagnostics()`
- `BrowserSession::tor_runtime_readiness_from_local_process_diagnostics()`
- `BrowserSession::tor_runtime_opt_in_launch_execution_gate_diagnostics()`
- `BrowserSession::cef_proxy_apply_dry_run_report_diagnostics()`

## Private-Alpha Validation Notes

Record in [templates/local-alpha-runtime-validation-results.md](templates/local-alpha-runtime-validation-results.md):

1. Output of `./scripts/ltor-prototype.sh tor-runtime-manual-launch-opt-in-wire-up-check`
2. Confirm `tor_manual_launch_opt_in_wire_up_enabled_by_default: false` and all `*_connected: true` labels
3. Confirm `tor_manual_launch_execution_performed: false` and no Tor spawn
4. Confirm `cef_proxy_apply_locked_until_tor_ready: true` and `external_browsing_locked_until_tor_ready: true`
5. Confirm `dns_leak_warning_present: true` and no network/DNS/leak tests performed
6. Statement: **does not guarantee anonymity; not production ready**

See also: [cef-enforcement-plan.md](cef-enforcement-plan.md), [tor-runtime-manual-launch-dry-run-report.md](tor-runtime-manual-launch-dry-run-report.md), [tor-runtime-opt-in-launch-execution-gate.md](tor-runtime-opt-in-launch-execution-gate.md), [tor-runtime.md](tor-runtime.md).
