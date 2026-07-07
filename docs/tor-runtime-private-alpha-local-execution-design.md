# Tor Runtime Private-Alpha Local Execution Design

L.T.O.R is an **experimental Tor-first privacy browser prototype** in **private alpha**. This document defines the **exact design** for the first carefully gated local Tor execution branch — **before** any live execution code is written.

This is an **experimental prototype** design checkpoint — **Manual validation required**. **No live Tor launch** exists on this branch. It does not guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

## What This Design Branch Does Not Do

- does not launch Tor
- does not execute Tor
- does not spawn a Tor process
- does not connect to Tor
- does not observe a live process or parse stdout/stderr
- does not query the control port or probe SOCKS
- does not apply live CEF proxy settings
- does not unlock external browsing

Normal CI remains **CEF-free, Tor-free, network-free, signing-free**.

## CI-Safe Check

```sh
./scripts/ltor-prototype.sh tor-runtime-private-alpha-local-execution-design-check
```

```rust
ltor_tor::plan_tor_runtime_private_alpha_local_execution_design()
BrowserSession::tor_runtime_private_alpha_local_execution_design_diagnostics()
```

## Prerequisites Before Live Local Execution

All must pass via existing diagnostics (labels only until execution branch):

1. Launch plan review — `tor_private_alpha_all_launch_gates_present: true`
2. Local binary detection — label-only `tor_binary_path_label` (no raw path)
3. Launch command planning scaffold enabled
4. Opt-in process supervision scaffold enabled
5. Readiness-from-local-process present but **not live**
6. Launch execution gate present and **blocked**
7. Manual launch dry-run report completed (labels only)
8. Opt-in wire-up connected
9. Manual validation plan documented

## Required Env Gates (Future Execution Branch Only)

| Env | Purpose |
|-----|---------|
| `LTOR_RUN_TOR_RUNTIME_TESTS=1` | Explicit private-alpha opt-in |
| `LTOR_TOR_BINARY` | Optional local Tor binary path (label-only in diagnostics) |

No env gate enables execution on this design branch.

## Process Supervision Design (Future)

- Single supervised Tor child process per manual session
- PID assigned only after explicit gated spawn (future branch)
- stdout/stderr: optional line-buffered logging for bootstrap labels only — **not parsed for readiness on first branch**
- No restart policy on first execution branch
- Shutdown: SIGTERM with timeout, then SIGKILL; ephemeral data dir cleanup per `WipePlan`

## Failure Modes (Documented)

| Failure | Response |
|---------|----------|
| Binary missing/mislabeled | Deny spawn; remain locked |
| Spawn fails | No retry loop; report diagnostics |
| Early exit | Mark not ready; no CEF proxy apply |
| Bootstrap timeout | Manual validation required; no clearnet fallback |
| Shutdown hang | Escalate signal; wipe ephemeral profile |

## Rollback Plan

1. Stop supervised Tor process (future branch)
2. Clear ephemeral Tor data directory
3. Reset readiness labels to `not_ready`
4. Keep CEF proxy apply blocked and external browsing locked
5. Record failure in manual validation results template

## Validation Checklist (Manual, Private Alpha)

- [ ] `./scripts/ltor-prototype.sh tor-runtime-private-alpha-local-execution-design-check` passes
- [ ] All launch gates present in diagnostics
- [ ] `next_step_recommendation: manual_validation_review_required`
- [ ] `tor_private_alpha_live_execution_performed: false`
- [ ] CEF proxy apply remains locked
- [ ] External browsing remains locked
- [ ] DNS leak warning acknowledged

## What Remains Blocked (This Branch)

- Tor binary execution, spawn, PID assignment
- Live process observation and readiness derivation
- Control port query and SOCKS probe
- Network/DNS/leak tests in CI
- Live CEF proxy apply and external browsing unlock
- Direct clearnet fallback and proxy bypass

## CEF Proxy Apply — Separate Gate

CEF proxy apply requires Tor readiness **and** explicit proxy-apply opt-in/manual path. Local Tor execution design does not imply proxy apply.

## External Browsing — Separate Gate

External browsing unlock requires Tor readiness gate plus separate manual validation. Local execution design does not unlock browsing.

## Design Summary

| Field | Default |
|-------|---------|
| `tor_private_alpha_local_execution_design_enabled` | `true` |
| `tor_private_alpha_local_execution_design_enabled_by_default` | `false` |
| `tor_private_alpha_local_execution_design_diagnostics_only` | `true` |
| `tor_private_alpha_local_execution_design_state` | `design_documented` |
| `tor_private_alpha_local_execution_design_decision` | `design_only` |
| `tor_private_alpha_local_execution_design_prerequisites_documented` | `true` |
| `tor_private_alpha_local_execution_design_env_gates_documented` | `true` |
| `tor_private_alpha_local_execution_design_process_supervision_documented` | `true` |
| `tor_private_alpha_local_execution_design_shutdown_plan_documented` | `true` |
| `tor_private_alpha_local_execution_design_failure_modes_documented` | `true` |
| `tor_private_alpha_local_execution_design_rollback_plan_documented` | `true` |
| `tor_private_alpha_local_execution_design_validation_checklist_documented` | `true` |
| `tor_private_alpha_live_execution_performed` | `false` |
| `tor_binary_executed` | `false` |
| `tor_process_spawned` | `false` |
| `tor_process_id_assigned` | `false` |
| `tor_process_output_parsed` | `false` |
| `tor_readiness_derived_from_live_process` | `false` |
| `tor_control_port_used` | `false` |
| `tor_control_port_queried` | `false` |
| `tor_socks_port_probed` | `false` |
| `network_validation_performed` | `false` |
| `dns_leak_test_performed` | `false` |
| `cef_proxy_apply_performed` | `false` |
| `external_browsing_unlocked` | `false` |
| `direct_clearnet_fallback_allowed` | `false` |
| `proxy_bypass_allowed` | `false` |
| `dns_leak_warning_present` | `true` |
| `next_step_recommendation` | `manual_validation_review_required` |

Reserved next-step labels: `continue_design_review`, `manual_validation_review_required`, `ready_for_carefully_gated_local_execution_branch`, `blocked_missing_design_requirements`, `unknown`.

**Likely next branch:** `feature/tor-runtime-private-alpha-local-execution-gate`

See also: [tor-runtime-private-alpha-launch-plan-review.md](tor-runtime-private-alpha-launch-plan-review.md), [tor-runtime-manual-launch-opt-in-wire-up.md](tor-runtime-manual-launch-opt-in-wire-up.md), [cef-enforcement-plan.md](cef-enforcement-plan.md).
