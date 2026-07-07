# Tor Runtime Private-Alpha Launch Plan Review

L.T.O.R is an **experimental Tor-first privacy browser prototype** in **private alpha**. This document describes the **private-alpha Tor launch plan review checkpoint** that verifies existing Tor launch gates, diagnostics, docs, and safety boundaries are consistent before any live local Tor launch work.

This is an **experimental prototype** review/checkpoint branch — **Manual validation required** before any live Tor launch claims. **No live Tor launch** is added here. It does **not** guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

## What This Review Checkpoint Does Not Do

Private-alpha launch plan review **does not**:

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
./scripts/ltor-prototype.sh tor-runtime-private-alpha-launch-plan-review-check
# or
./scripts/check-tor-runtime-private-alpha-launch-plan-review.sh
```

Rust diagnostics:

```rust
ltor_tor::plan_tor_runtime_private_alpha_launch_plan_review()
BrowserSession::tor_runtime_private_alpha_launch_plan_review_diagnostics()
```

## Gates Reviewed (Planning Labels Only)

The review checkpoint verifies presence of:

1. **Opt-in local launch** scaffold
2. **Local binary detection** (label-only)
3. **Launch command planning**
4. **Opt-in process supervision**
5. **Readiness-from-local-process** (not live)
6. **Launch execution gate** (blocked by default)
7. **Manual launch dry-run report**
8. **Manual launch opt-in wire-up**
9. **Manual validation plan**

## Review Summary

| Field | Default | Meaning |
|-------|---------|---------|
| `tor_private_alpha_launch_plan_review_enabled` | `true` | Review checkpoint present |
| `tor_private_alpha_launch_plan_review_enabled_by_default` | `false` | Disabled in default runtime |
| `tor_private_alpha_launch_plan_review_diagnostics_only` | `true` | Labels only; no live execution |
| `tor_private_alpha_launch_plan_review_state` | `gates_reviewed` | Review lifecycle state |
| `tor_private_alpha_launch_plan_review_decision` | `review_only` | Planning decision label |
| `tor_private_alpha_all_launch_gates_present` | `true` | All manual launch gates present |
| `tor_private_alpha_binary_detection_present` | `true` | Binary detection scaffold present |
| `tor_private_alpha_binary_detection_label_only` | `true` | Binary path label-only |
| `tor_private_alpha_launch_command_planning_present` | `true` | Launch command planning present |
| `tor_private_alpha_process_supervision_present` | `true` | Process supervision present |
| `tor_private_alpha_readiness_from_local_process_present` | `true` | Readiness scaffold present |
| `tor_private_alpha_readiness_from_local_process_live` | `false` | Readiness not from live process |
| `tor_private_alpha_execution_gate_present` | `true` | Execution gate present |
| `tor_private_alpha_execution_gate_blocked` | `true` | Execution gate blocked |
| `tor_private_alpha_manual_launch_dry_run_present` | `true` | Dry-run report present |
| `tor_private_alpha_manual_launch_opt_in_wire_up_present` | `true` | Opt-in wire-up present |
| `tor_private_alpha_manual_validation_plan_present` | `true` | Manual validation plan present |
| `tor_private_alpha_ready_for_live_execution_by_default` | `false` | Not ready for live execution |
| `tor_private_alpha_live_execution_performed` | `false` | No live execution performed |
| `tor_binary_executed` | `false` | Tor binary not executed |
| `tor_process_spawned` | `false` | No Tor process spawned |
| `tor_process_id_assigned` | `false` | No PID assigned |
| `tor_process_output_parsed` | `false` | No process output parsed |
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
| `tor_private_alpha_next_step_recommendation` | `manual_validation_review_required` | Conservative next-step label |

Reserved next-step labels: `continue_dry_run_review`, `manual_validation_review_required`, `ready_for_private_alpha_local_execution_branch`, `blocked_missing_gates`, `unknown`.

**Default recommendation:** `manual_validation_review_required` — does not auto-recommend live execution or public release.

## What Must Remain Blocked

Until explicit private-alpha manual validation passes:

- Tor binary execution
- Tor process spawn
- Live process observation and readiness derivation
- Control port use/query and SOCKS probes
- Network/DNS/leak validation in CI
- Live CEF proxy apply
- External browsing unlock
- Direct clearnet fallback and proxy bypass

## Related Scaffolds

Inspect together (no side effects):

- `BrowserSession::tor_runtime_private_alpha_launch_plan_review_diagnostics()`
- `BrowserSession::tor_runtime_manual_launch_opt_in_wire_up_diagnostics()`
- `BrowserSession::tor_runtime_manual_launch_dry_run_report_diagnostics()`
- `BrowserSession::tor_runtime_manual_validation_plan_diagnostics()`
- `BrowserSession::cef_proxy_apply_readiness_guard_diagnostics()`

## Private-Alpha Validation Notes

Record in [templates/local-alpha-runtime-validation-results.md](templates/local-alpha-runtime-validation-results.md):

1. Output of `./scripts/ltor-prototype.sh tor-runtime-private-alpha-launch-plan-review-check`
2. Confirm `tor_private_alpha_all_launch_gates_present: true` and `tor_private_alpha_next_step_recommendation: manual_validation_review_required`
3. Confirm `tor_private_alpha_live_execution_performed: false` and no Tor spawn
4. Confirm lock flags remain true/false as documented
5. Statement: **does not guarantee anonymity; not production ready; no live Tor launch on this branch**

See also: [cef-enforcement-plan.md](cef-enforcement-plan.md), [tor-runtime-manual-launch-opt-in-wire-up.md](tor-runtime-manual-launch-opt-in-wire-up.md), [tor-runtime-manual-launch-dry-run-report.md](tor-runtime-manual-launch-dry-run-report.md), [tor-runtime.md](tor-runtime.md).
