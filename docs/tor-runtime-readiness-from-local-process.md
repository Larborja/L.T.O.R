# Tor Runtime Readiness From Local Process

L.T.O.R is an **experimental Tor-first privacy browser prototype** in **private alpha**. This document describes the **Tor readiness-from-local-process scaffold** that models how readiness could later be derived from a future supervised local Tor process for manual validation.

This is an **experimental prototype** planning scaffold — **Manual validation required** before any live readiness claims. It does **not** guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

## What This Readiness Scaffold Does Not Do

Tor readiness-from-local-process **does not**:

- does not launch Tor
- does not execute Tor
- does not observe a live Tor process
- does not assign a process ID
- does not parse stdout/stderr
- does not parse bootstrap progress from process output
- does not query the Tor control port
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
./scripts/ltor-prototype.sh tor-runtime-readiness-from-local-process-check
# or
./scripts/check-tor-runtime-readiness-from-local-process.sh
```

Rust diagnostics:

```rust
ltor_tor::plan_tor_runtime_readiness_from_local_process()
BrowserSession::tor_runtime_readiness_from_local_process_diagnostics()
```

## Prerequisites (Planning Only)

Future readiness-from-local-process is expected to require, in order:

1. **Local binary detection** — `BrowserSession::tor_runtime_local_binary_detection_diagnostics()`
2. **Launch command planning** — `BrowserSession::tor_opt_in_launch_command_diagnostics()`
3. **Opt-in process supervision** — `BrowserSession::tor_runtime_opt_in_process_supervision_diagnostics()`
4. **Explicit private-alpha opt-in** — `LTOR_RUN_TOR_RUNTIME_TESTS=1` (not used to observe or spawn Tor here)

This scaffold labels prerequisites only; it does not enforce or perform them.

## Readiness Summary

| Field | Default | Meaning |
|-------|---------|---------|
| `tor_readiness_from_local_process_enabled` | `true` | Readiness scaffold present |
| `tor_readiness_from_local_process_enabled_by_default` | `false` | Disabled/not-live in default runtime |
| `tor_readiness_from_local_process_diagnostics_only` | `true` | Labels only; no live readiness |
| `tor_readiness_from_local_process_state` | `not_ready` | Readiness lifecycle state |
| `tor_readiness_from_local_process_decision` | `require_explicit_private_alpha_opt_in` | Planning decision label |
| `tor_readiness_from_local_process_requires_explicit_opt_in` | `true` | Explicit opt-in required later |
| `tor_readiness_from_local_process_requires_process_supervision` | `true` | Supervision prerequisite |
| `tor_readiness_from_local_process_requires_binary_detection` | `true` | Binary detection prerequisite |
| `tor_readiness_from_local_process_requires_launch_command` | `true` | Launch command prerequisite |
| `tor_live_process_observed` | `false` | No live Tor process observed |
| `tor_process_output_parsed` | `false` | No process output parsed |
| `tor_bootstrap_progress_parsed` | `false` | No bootstrap progress parsed |
| `tor_control_port_queried` | `false` | Control port not queried |
| `tor_socks_port_probed` | `false` | SOCKS port not probed |
| `tor_readiness_label` | `not_ready` | Readiness label (not live) |
| `tor_readiness_derived_from_live_process` | `false` | Readiness not from live process |
| `network_validation_performed` | `false` | No network validation in CI |
| `dns_leak_test_performed` | `false` | No DNS/leak tests |
| `cef_proxy_apply_unlocked_by_readiness` | `false` | CEF proxy apply not unlocked |
| `external_browsing_unlocked_by_readiness` | `false` | External browsing not unlocked |
| `manual_validation_required` | `true` | Manual validation required later |

Reserved state labels: `disabled`, `not_ready`, `supervision_required`, `live_process_required`, `manual_validation_required`, `ready_label_only`, `unknown`.

Reserved decision labels: `deny`, `block`, `label_only`, `require_explicit_private_alpha_opt_in`, `allow_future_readiness_only_with_supervised_process`.

## Related Scaffolds

Inspect together (no side effects):

- `BrowserSession::tor_runtime_readiness_from_local_process_diagnostics()`
- `BrowserSession::tor_runtime_opt_in_process_supervision_diagnostics()`
- `BrowserSession::tor_runtime_local_binary_detection_diagnostics()`
- `BrowserSession::tor_opt_in_launch_command_diagnostics()`
- `BrowserSession::tor_runtime_readiness_status_diagnostics()`
- `BrowserSession::cef_proxy_apply_readiness_guard_diagnostics()`

## Private-Alpha Validation Notes

Record in [templates/local-alpha-runtime-validation-results.md](templates/local-alpha-runtime-validation-results.md):

1. Output of `./scripts/ltor-prototype.sh tor-runtime-readiness-from-local-process-check`
2. Confirm `tor_readiness_from_local_process_enabled_by_default: false` and `tor_readiness_label: not_ready`
3. Confirm `tor_readiness_from_local_process_requires_binary_detection: true`, `tor_readiness_from_local_process_requires_launch_command: true`, and `tor_readiness_from_local_process_requires_process_supervision: true`
4. Confirm `tor_live_process_observed: false`, `tor_readiness_derived_from_live_process: false`, and no bootstrap parsing
5. Confirm `cef_proxy_apply_unlocked_by_readiness: false` and `external_browsing_unlocked_by_readiness: false`
6. Statement: **does not guarantee anonymity; not production ready**

See also: [cef-enforcement-plan.md](cef-enforcement-plan.md), [tor-runtime-opt-in-process-supervision.md](tor-runtime-opt-in-process-supervision.md), [tor-runtime-local-binary-detection.md](tor-runtime-local-binary-detection.md), [tor-runtime.md](tor-runtime.md).
