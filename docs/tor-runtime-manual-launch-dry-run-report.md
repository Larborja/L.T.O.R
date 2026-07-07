# Tor Runtime Manual Launch Dry-Run Report

L.T.O.R is an **experimental Tor-first privacy browser prototype** in **private alpha**. This document describes the **Tor manual launch dry-run report** that consolidates existing Tor launch planning labels into one reviewable report for future manual validation.

This is an **experimental prototype** planning scaffold — **Manual validation required** before any live Tor launch claims. It does **not** guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

## What This Dry-Run Report Does Not Do

Tor manual launch dry-run report **does not**:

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
./scripts/ltor-prototype.sh tor-runtime-manual-launch-dry-run-report-check
# or
./scripts/check-tor-runtime-manual-launch-dry-run-report.sh
```

Rust diagnostics:

```rust
ltor_tor::plan_tor_runtime_manual_launch_dry_run_report()
BrowserSession::tor_runtime_manual_launch_dry_run_report_diagnostics()
```

## Prerequisites Summarized (Planning Only)

The dry-run report consolidates labels from:

1. **Local binary detection** — `tor_binary_path_label`, `tor_local_binary_detection_status`
2. **Launch command planning** — `tor_launch_command_planning_status`
3. **Opt-in process supervision** — `tor_process_supervision_planning_status`
4. **Launch execution gate** — `tor_launch_execution_gate_status`
5. **Readiness-from-local-process** — `tor_readiness_from_local_process_status`
6. **Explicit private-alpha opt-in** — `LTOR_RUN_TOR_RUNTIME_TESTS=1` (not used to execute Tor here)
7. **Manual validation** — documented checklist only

## Dry-Run Report Summary

| Field | Default | Meaning |
|-------|---------|---------|
| `tor_manual_launch_dry_run_report_enabled` | `true` | Dry-run report scaffold present |
| `tor_manual_launch_dry_run_report_enabled_by_default` | `false` | Disabled in default runtime |
| `tor_manual_launch_dry_run_report_diagnostics_only` | `true` | Labels only; no live execution |
| `tor_manual_launch_dry_run_report_state` | `dry_run_only` | Report lifecycle state |
| `tor_manual_launch_dry_run_report_decision` | `dry_run_report_only` | Planning decision label |
| `tor_manual_launch_requires_explicit_opt_in` | `true` | Explicit opt-in required later |
| `tor_manual_launch_requires_binary_detection` | `true` | Binary detection prerequisite |
| `tor_manual_launch_requires_launch_command` | `true` | Launch command prerequisite |
| `tor_manual_launch_requires_process_supervision` | `true` | Supervision prerequisite |
| `tor_manual_launch_requires_execution_gate` | `true` | Execution gate prerequisite |
| `tor_manual_launch_requires_manual_validation` | `true` | Manual validation prerequisite |
| `tor_manual_launch_allowed_by_default` | `false` | Launch blocked by default |
| `tor_manual_launch_dry_run_completed` | `true` | Dry-run labels generated (no execution) |
| `tor_manual_launch_execution_performed` | `false` | No live execution performed |
| `tor_binary_path_label` | label only | Safe binary path label (no raw path) |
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
| `manual_validation_required` | `true` | Manual validation required later |

Reserved state labels: `disabled`, `dry_run_only`, `explicit_opt_in_required`, `prerequisites_incomplete`, `manual_validation_required`, `execution_blocked_by_default`, `unknown`.

Reserved decision labels: `deny`, `block`, `dry_run_report_only`, `require_explicit_private_alpha_opt_in`, `allow_future_manual_launch_only_after_all_gates`.

## Related Scaffolds

Inspect together (no side effects):

- `BrowserSession::tor_runtime_manual_launch_dry_run_report_diagnostics()`
- `BrowserSession::tor_runtime_local_binary_detection_diagnostics()`
- `BrowserSession::tor_opt_in_launch_command_diagnostics()`
- `BrowserSession::tor_runtime_opt_in_process_supervision_diagnostics()`
- `BrowserSession::tor_runtime_opt_in_launch_execution_gate_diagnostics()`
- `BrowserSession::tor_runtime_readiness_from_local_process_diagnostics()`
- `BrowserSession::cef_proxy_apply_dry_run_report_diagnostics()`

## Private-Alpha Validation Notes

Record in [templates/local-alpha-runtime-validation-results.md](templates/local-alpha-runtime-validation-results.md):

1. Output of `./scripts/ltor-prototype.sh tor-runtime-manual-launch-dry-run-report-check`
2. Confirm `tor_manual_launch_dry_run_report_enabled_by_default: false` and `tor_manual_launch_execution_performed: false`
3. Confirm consolidated status labels for binary detection, launch command, supervision, execution gate, and readiness
4. Confirm `cef_proxy_apply_locked_until_tor_ready: true` and `external_browsing_locked_until_tor_ready: true`
5. Confirm `dns_leak_warning_present: true` and no network/DNS/leak tests performed
6. Statement: **does not guarantee anonymity; not production ready**

See also: [cef-enforcement-plan.md](cef-enforcement-plan.md), [tor-runtime-opt-in-launch-execution-gate.md](tor-runtime-opt-in-launch-execution-gate.md), [tor-runtime-readiness-from-local-process.md](tor-runtime-readiness-from-local-process.md), [tor-runtime.md](tor-runtime.md).
