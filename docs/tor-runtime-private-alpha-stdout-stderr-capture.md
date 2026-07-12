# Tor Runtime Private-Alpha Stdout/Stderr Capture

L.T.O.R is an **experimental Tor-first privacy browser prototype** in **private alpha**. This document defines the **stdout/stderr capture scaffold** — modeling future local Tor process output capture and redaction without attaching to a real process.

This is an **experimental prototype** scaffold — **Manual validation required**. It does not guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

**Captured output must not be used as proof of anonymity. This scaffold does not authorize browsing or readiness from live output.**

## What This Scaffold Does Not Do

- does not launch Tor
- does not execute Tor
- does not spawn a Tor process in default runtime or CI
- does not connect to Tor
- does not attach to a real process handle
- does not stream real stdout/stderr
- does not parse real Tor bootstrap output
- does not derive readiness from live output
- does not query the control port or probe SOCKS
- does not apply live CEF proxy settings
- does not unlock external browsing
- does not expose raw private paths in diagnostics

Normal CI remains **CEF-free, Tor-free, network-free, signing-free**.

## Redaction and Safety Modeling

- captured output may contain local paths or environment-sensitive data
- diagnostics must not expose raw private paths
- future output capture should prefer sanitized summaries
- output must not include secrets/tokens
- static fake samples are clearly marked `[FAKE_NON_LIVE_SAMPLE]` and are not live Tor output

## CI-Safe Check

```sh
./scripts/ltor-prototype.sh tor-runtime-private-alpha-stdout-stderr-capture-check
```

```rust
ltor_tor::plan_tor_runtime_private_alpha_stdout_stderr_capture()
BrowserSession::tor_runtime_private_alpha_stdout_stderr_capture_diagnostics()
```

## Upstream Gates Required

| Gate | Required |
|------|----------|
| Explicit private-alpha opt-in | yes |
| Process handle lifecycle | yes |
| Local process spawn opt-in | yes |
| Implementation gate | yes |
| Future live spawn branch | yes |
| Stdout capture active by default | no |
| Stderr capture active by default | no |
| Authorizes readiness | no |
| Authorizes browsing | no |

## Capture States

`stdout_stderr_capture_scaffold_only`, `output_capture_inactive_by_default`, `explicit_opt_in_required`, `future_live_spawn_branch_required`, `inert_in_ci`, `not_ready_for_bootstrap_parsing`, `not_ready_for_browsing`, `unknown`

Default state: `stdout_stderr_capture_scaffold_only`

## Decision Labels

`deny`, `block`, `stdout_stderr_capture_scaffold_only`, `explicit_opt_in_required`, `future_live_spawn_branch_required`, `not_ready_for_bootstrap_parsing`, `not_ready_for_browsing`

Default decision: `stdout_stderr_capture_scaffold_only`

Likely next branch: `feature/tor-runtime-private-alpha-readiness-from-bootstrap` (complete on branch `feature/tor-runtime-private-alpha-bootstrap-progress-parser`)

## Manual Validation Plan (Private Alpha)

1. Run `./scripts/check-tor-runtime-private-alpha-stdout-stderr-capture.sh`
2. Confirm diagnostics show `stdout_stderr_capture_scaffold_only` and capture inactive
3. Confirm `tor_private_alpha_output_capture_raw_output_exposed: false`
4. Confirm redaction flags are true and sanitized summaries only
5. Only on a future explicit branch: manual output capture validation with developer Tor binary
6. Do not claim anonymity or production readiness

## Scaffold Summary

| Field | Default |
|-------|---------|
| `tor_private_alpha_stdout_stderr_capture_enabled` | `true` |
| `tor_private_alpha_stdout_stderr_capture_enabled_by_default` | `false` |
| `tor_private_alpha_stdout_stderr_capture_diagnostics_only` | `true` |
| `tor_private_alpha_stdout_stderr_capture_state` | `stdout_stderr_capture_scaffold_only` |
| `tor_private_alpha_stdout_stderr_capture_decision` | `stdout_stderr_capture_scaffold_only` |
| `tor_private_alpha_stdout_stderr_capture_requires_explicit_opt_in` | `true` |
| `tor_private_alpha_stdout_stderr_capture_requires_process_handle_lifecycle` | `true` |
| `tor_private_alpha_stdout_stderr_capture_requires_local_process_spawn_opt_in` | `true` |
| `tor_private_alpha_stdout_stderr_capture_requires_implementation_gate` | `true` |
| `tor_private_alpha_stdout_stderr_capture_requires_future_live_spawn_branch` | `true` |
| `tor_private_alpha_stdout_capture_active_by_default` | `false` |
| `tor_private_alpha_stderr_capture_active_by_default` | `false` |
| `tor_private_alpha_output_capture_live_stream_attached` | `false` |
| `tor_private_alpha_output_capture_raw_output_exposed` | `false` |
| `tor_private_alpha_output_capture_sanitized_summary_only` | `true` |
| `tor_private_alpha_output_capture_redacts_private_paths` | `true` |
| `tor_private_alpha_output_capture_redacts_secrets` | `true` |
| `tor_private_alpha_output_capture_authorizes_readiness` | `false` |
| `tor_private_alpha_output_capture_authorizes_browsing` | `false` |
| `tor_private_alpha_stdout_stderr_capture_future_branch_recommendation` | `manual_validation_required` |
| `tor_binary_executed` | `false` |
| `tor_process_spawned` | `false` |
| `tor_process_id_assigned` | `false` |
| `tor_process_stdout_streamed` | `false` |
| `tor_process_stderr_streamed` | `false` |
| `tor_process_output_parsed` | `false` |
| `tor_bootstrap_progress_parsed` | `false` |
| `tor_readiness_derived_from_live_process` | `false` |
| `tor_readiness_derived_from_live_output` | `false` |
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

**Diagnostics/check-only.** Models output capture and redaction only. No live streaming. Manual validation required. No Tor spawn in default runtime or CI.
