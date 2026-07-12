# Tor Runtime Private-Alpha Readiness From Bootstrap

L.T.O.R is an **experimental Tor-first privacy browser prototype** in **private alpha**. This document defines the **readiness-from-bootstrap scaffold** — modeling future Tor readiness derivation from bootstrap progress using sanitized, fake, non-live parser output only.

This is an **experimental prototype** scaffold — **Manual validation required**. It does not guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

**Fake bootstrap readiness is informational only. It must not be used as proof of anonymity. This scaffold does not authorize browsing, live readiness, or CEF proxy apply.**

## What This Scaffold Does Not Do

- does not launch Tor
- does not execute Tor
- does not spawn a Tor process in default runtime or CI
- does not connect to Tor
- does not attach to a live process or stream real stdout/stderr
- does not parse live Tor output
- does not derive readiness from live process or live output
- does not query the control port or probe SOCKS
- does not apply live CEF proxy settings
- does not unlock external browsing
- does not expose raw private paths in diagnostics

Normal CI remains **CEF-free, Tor-free, network-free, signing-free**.

## Fake Non-Live Readiness Rules

- progress 0–99 from fake samples: **not ready**
- progress 100 from fake samples: `sample_ready_only` or `would_be_ready_if_live_validated` — informational only
- fake readiness does not authorize browsing
- fake readiness does not apply CEF proxy
- live readiness remains unavailable

Upstream bootstrap parser provides sanitized summaries and redacts private paths/secrets.

## CI-Safe Check

```sh
./scripts/ltor-prototype.sh tor-runtime-private-alpha-readiness-from-bootstrap-check
```

```rust
ltor_tor::plan_tor_runtime_private_alpha_readiness_from_bootstrap()
BrowserSession::tor_runtime_private_alpha_readiness_from_bootstrap_diagnostics()
```

## Upstream Gates Required

| Gate | Required |
|------|----------|
| Explicit private-alpha opt-in | yes |
| Bootstrap progress parser | yes |
| Stdout/stderr capture scaffold | yes |
| Process handle lifecycle | yes |
| Local process spawn opt-in | yes |
| Implementation gate | yes |
| Future live spawn branch | yes |
| Fake non-live samples only | yes |
| Authorizes browsing | no |
| Authorizes CEF proxy apply | no |
| Live readiness available | no |

## Readiness States

`readiness_from_bootstrap_scaffold_only`, `fake_non_live_readiness_only`, `explicit_opt_in_required`, `future_live_spawn_branch_required`, `not_live_ready`, `not_ready_for_browsing`, `inert_in_ci`, `unknown`

Default state: `readiness_from_bootstrap_scaffold_only`

## Decision Labels

`deny`, `block`, `readiness_from_bootstrap_scaffold_only`, `fake_non_live_readiness_only`, `explicit_opt_in_required`, `future_live_spawn_branch_required`, `not_live_ready`, `not_ready_for_browsing`

Default decision: `readiness_from_bootstrap_scaffold_only`

Likely next branch: `feature/tor-runtime-private-alpha-live-launch-manual-validation` (complete on branch `feature/tor-runtime-private-alpha-shutdown-cleanup`)

## Manual Validation Plan (Private Alpha)

1. Run `./scripts/check-tor-runtime-private-alpha-readiness-from-bootstrap.sh`
2. Confirm diagnostics show `readiness_from_bootstrap_scaffold_only` and fake samples only
3. Confirm `tor_private_alpha_readiness_from_bootstrap_live_readiness_available: false`
4. Confirm fake readiness does not authorize browsing or CEF proxy apply
5. Only on a future explicit branch: manual live readiness validation with developer Tor binary
6. Do not claim anonymity or production readiness

## Scaffold Summary

| Field | Default |
|-------|---------|
| `tor_private_alpha_readiness_from_bootstrap_enabled` | `true` |
| `tor_private_alpha_readiness_from_bootstrap_enabled_by_default` | `false` |
| `tor_private_alpha_readiness_from_bootstrap_diagnostics_only` | `true` |
| `tor_private_alpha_readiness_from_bootstrap_state` | `readiness_from_bootstrap_scaffold_only` |
| `tor_private_alpha_readiness_from_bootstrap_decision` | `readiness_from_bootstrap_scaffold_only` |
| `tor_private_alpha_readiness_from_bootstrap_requires_explicit_opt_in` | `true` |
| `tor_private_alpha_readiness_from_bootstrap_requires_bootstrap_progress_parser` | `true` |
| `tor_private_alpha_readiness_from_bootstrap_requires_stdout_stderr_capture` | `true` |
| `tor_private_alpha_readiness_from_bootstrap_requires_process_handle_lifecycle` | `true` |
| `tor_private_alpha_readiness_from_bootstrap_requires_local_process_spawn_opt_in` | `true` |
| `tor_private_alpha_readiness_from_bootstrap_requires_implementation_gate` | `true` |
| `tor_private_alpha_readiness_from_bootstrap_requires_future_live_spawn_branch` | `true` |
| `tor_private_alpha_readiness_from_bootstrap_uses_fake_non_live_samples_only` | `true` |
| `tor_private_alpha_readiness_from_bootstrap_live_output_stream_attached` | `false` |
| `tor_private_alpha_readiness_from_bootstrap_live_output_parsed` | `false` |
| `tor_private_alpha_readiness_from_bootstrap_live_process_used` | `false` |
| `tor_private_alpha_readiness_from_bootstrap_live_readiness_available` | `false` |
| `tor_private_alpha_readiness_from_bootstrap_fake_readiness_informational_only` | `true` |
| `tor_private_alpha_readiness_from_bootstrap_authorizes_browsing` | `false` |
| `tor_private_alpha_readiness_from_bootstrap_authorizes_cef_proxy_apply` | `false` |
| `tor_private_alpha_readiness_from_bootstrap_future_branch_recommendation` | `manual_validation_required` |
| `tor_binary_executed` | `false` |
| `tor_process_spawned` | `false` |
| `tor_process_id_assigned` | `false` |
| `tor_process_stdout_streamed` | `false` |
| `tor_process_stderr_streamed` | `false` |
| `tor_process_output_parsed` | `false` |
| `tor_bootstrap_progress_parsed_from_live_output` | `false` |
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

**Diagnostics/check-only.** Models fake bootstrap readiness only. No live readiness. Manual validation required. No Tor spawn in default runtime or CI.
