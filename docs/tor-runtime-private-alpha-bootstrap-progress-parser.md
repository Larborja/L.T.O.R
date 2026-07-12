# Tor Runtime Private-Alpha Bootstrap Progress Parser

L.T.O.R is an **experimental Tor-first privacy browser prototype** in **private alpha**. This document defines the **bootstrap progress parser scaffold** — modeling future parsing of Tor bootstrap progress from sanitized, non-live sample output only.

This is an **experimental prototype** scaffold — **Manual validation required**. It does not guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

**Parsed bootstrap progress is informational only. It must not be used as proof of anonymity. This scaffold does not authorize browsing or readiness from live output.**

## What This Scaffold Does Not Do

- does not launch Tor
- does not execute Tor
- does not spawn a Tor process in default runtime or CI
- does not connect to Tor
- does not attach to a live process or stream real stdout/stderr
- does not parse live Tor output
- does not derive readiness from live output
- does not query the control port or probe SOCKS
- does not apply live CEF proxy settings
- does not unlock external browsing
- does not expose raw private paths in diagnostics

Normal CI remains **CEF-free, Tor-free, network-free, signing-free**.

## Fake Non-Live Samples Only

Static fake bootstrap lines are clearly marked `[FAKE_NON_LIVE_SAMPLE]` and are not live Tor output. The pure parser helper `parse_fake_non_live_tor_bootstrap_progress_line()` accepts only these marked samples.

Example fake sample:

```
[FAKE_NON_LIVE_SAMPLE] Bootstrapped 42% (scaffold_only; not live output)
```

## Redaction and Safety Modeling

- captured output may contain local paths or environment-sensitive data
- diagnostics must not expose raw private paths
- future parsing should prefer sanitized summaries
- output must not include secrets/tokens
- malformed lines, paths, and secrets are rejected by the fake-sample parser

## CI-Safe Check

```sh
./scripts/ltor-prototype.sh tor-runtime-private-alpha-bootstrap-progress-parser-check
```

```rust
ltor_tor::plan_tor_runtime_private_alpha_bootstrap_progress_parser()
BrowserSession::tor_runtime_private_alpha_bootstrap_progress_parser_diagnostics()
```

## Upstream Gates Required

| Gate | Required |
|------|----------|
| Explicit private-alpha opt-in | yes |
| Stdout/stderr capture scaffold | yes |
| Process handle lifecycle | yes |
| Local process spawn opt-in | yes |
| Implementation gate | yes |
| Future live spawn branch | yes |
| Fake non-live samples only | yes |
| Authorizes readiness | no |
| Authorizes browsing | no |

## Parser States

`bootstrap_progress_parser_scaffold_only`, `fake_non_live_samples_only`, `explicit_opt_in_required`, `future_live_spawn_branch_required`, `not_ready_for_live_readiness`, `not_ready_for_browsing`, `inert_in_ci`, `unknown`

Default state: `bootstrap_progress_parser_scaffold_only`

## Decision Labels

`deny`, `block`, `bootstrap_progress_parser_scaffold_only`, `fake_non_live_samples_only`, `explicit_opt_in_required`, `future_live_spawn_branch_required`, `not_ready_for_live_readiness`, `not_ready_for_browsing`

Default decision: `bootstrap_progress_parser_scaffold_only`

Likely next branch: `feature/tor-runtime-private-alpha-shutdown-cleanup` (complete on branch `feature/tor-runtime-private-alpha-readiness-from-bootstrap`)

## Manual Validation Plan (Private Alpha)

1. Run `./scripts/check-tor-runtime-private-alpha-bootstrap-progress-parser.sh`
2. Confirm diagnostics show `bootstrap_progress_parser_scaffold_only` and fake samples only
3. Confirm `tor_bootstrap_progress_parsed_from_live_output: false`
4. Confirm redaction flags are true and sanitized summaries only
5. Only on a future explicit branch: manual bootstrap parsing validation with developer Tor binary
6. Do not claim anonymity or production readiness

## Scaffold Summary

| Field | Default |
|-------|---------|
| `tor_private_alpha_bootstrap_progress_parser_enabled` | `true` |
| `tor_private_alpha_bootstrap_progress_parser_enabled_by_default` | `false` |
| `tor_private_alpha_bootstrap_progress_parser_diagnostics_only` | `true` |
| `tor_private_alpha_bootstrap_progress_parser_state` | `bootstrap_progress_parser_scaffold_only` |
| `tor_private_alpha_bootstrap_progress_parser_decision` | `bootstrap_progress_parser_scaffold_only` |
| `tor_private_alpha_bootstrap_progress_parser_requires_explicit_opt_in` | `true` |
| `tor_private_alpha_bootstrap_progress_parser_requires_stdout_stderr_capture` | `true` |
| `tor_private_alpha_bootstrap_progress_parser_requires_process_handle_lifecycle` | `true` |
| `tor_private_alpha_bootstrap_progress_parser_requires_local_process_spawn_opt_in` | `true` |
| `tor_private_alpha_bootstrap_progress_parser_requires_implementation_gate` | `true` |
| `tor_private_alpha_bootstrap_progress_parser_requires_future_live_spawn_branch` | `true` |
| `tor_private_alpha_bootstrap_progress_parser_uses_fake_non_live_samples_only` | `true` |
| `tor_private_alpha_bootstrap_progress_parser_live_output_stream_attached` | `false` |
| `tor_private_alpha_bootstrap_progress_parser_raw_output_exposed` | `false` |
| `tor_private_alpha_bootstrap_progress_parser_sanitized_summary_only` | `true` |
| `tor_private_alpha_bootstrap_progress_parser_redacts_private_paths` | `true` |
| `tor_private_alpha_bootstrap_progress_parser_redacts_secrets` | `true` |
| `tor_private_alpha_bootstrap_progress_parser_progress_informational_only` | `true` |
| `tor_private_alpha_bootstrap_progress_parser_authorizes_readiness` | `false` |
| `tor_private_alpha_bootstrap_progress_parser_authorizes_browsing` | `false` |
| `tor_private_alpha_bootstrap_progress_parser_future_branch_recommendation` | `manual_validation_required` |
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

**Diagnostics/check-only.** Models bootstrap progress parsing from fake samples only. No live parsing. Manual validation required. No Tor spawn in default runtime or CI.
