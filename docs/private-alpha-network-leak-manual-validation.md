# Private-Alpha Network Leak Manual Validation

L.T.O.R is an **experimental Tor-first privacy browser prototype** in **private alpha**. This document defines **private-alpha network leak manual validation** — a manual/private-alpha leak-risk validation checklist readiness path after private-alpha Tor browsing smoke-test readiness.

This is an **experimental prototype**. **Manual validation required**. It does not guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

**Leak validation is manual/private-alpha only. The planner is diagnostics/check-only and never makes network requests, fetches resources, launches Tor, queries the control port, probes SOCKS, or runs automated DNS/IP/WebRTC/leak tests. A gated manual checklist function exists but is compiled out of test builds and blocked in CI/default runtime. No live leak validation runs from the planner, session, prototype, CI, or default runtime.**

## What This Layer Does Not Do

- does not make network requests in default runtime or CI
- does not fetch resources in default runtime or CI
- does not run automated DNS/leak tests
- does not run automated IP leak tests
- does not run automated WebRTC leak tests
- does not probe SOCKS
- does not query the control port
- does not launch Tor in default runtime or CI
- does not apply live CEF proxy settings
- does not call CEF proxy mutation APIs from planner, session, prototype, CI, or default runtime
- does not unlock external browsing
- does not add direct clearnet fallback
- does not add proxy bypass rules
- does not add automated network validation
- does not prove anonymity

Normal CI remains **CEF-free, Tor-free, network-free, signing-free**. CI remains network-free.

## Planner vs. Explicit Manual Checklist Function

1. **Planner — `plan_private_alpha_network_leak_manual_validation()`**: diagnostics/check-only. Never performs automated leak tests, network requests, resource fetches, SOCKS probes, control-port queries, CEF proxy apply, or browsing unlock. Used by session diagnostics, prototype checks, and CI.
2. **Explicit manual function — `attempt_private_alpha_network_leak_manual_validation(...)`**: models manual checklist readiness eligibility only after private-alpha Tor browsing smoke-test readiness succeeds. Never invoked from default runtime, session diagnostics, prototype checks, normal validation scripts, or CI. Compiled out of test builds. No automated leak validation runs on this branch.

## Manual Validation Requirements (all required for explicit evaluation)

This gate **fails closed** if smoke-test readiness is missing.

| Prerequisite | Blocked reason if missing |
|--------------|---------------------------|
| Explicit private-alpha opt-in (arg + `LTOR_RUN_TOR_RUNTIME_TESTS`) | `explicit_opt_in_required` |
| Manual validation checkpoint acknowledged | `manual_validation_required` |
| Private-alpha Tor browsing smoke-test readiness present | `blocked_missing_smoke_test_readiness` |
| Dedicated manual env var `LTOR_PRIVATE_ALPHA_NETWORK_LEAK_MANUAL_VALIDATION=1` | `manual_leak_validation_env_var_required` |

Label-only checklist readiness (`manual_private_alpha_leak_validation_label_only`) does not perform automated leak tests, network requests, resource fetches, DNS/IP/WebRTC checks, SOCKS probes, or control-port queries.

## DNS / Proxy / WebRTC / Failure-State Warnings

The following warnings remain documented and emphasized:

- `dns_leak_warning_present: true` — manual private-alpha validation must confirm no DNS leaks out of band
- `proxy_failure_warning_present: true` — proxy failure or misconfiguration may expose clearnet traffic; manual review required
- `webrtc_warning_present: true` — WebRTC may expose local IP addresses; manual review required even when WebRTC is disabled by default policy

This branch adds **no** automated DNS/IP/WebRTC/leak testing.

## CI-Safe Check

```sh
./scripts/ltor-prototype.sh private-alpha-network-leak-manual-validation-check
```

```rust
ltor_tor::plan_private_alpha_network_leak_manual_validation()
BrowserSession::private_alpha_network_leak_manual_validation_diagnostics()
```

## Validation States

`private_alpha_network_leak_manual_validation_scaffold_only`, `explicit_opt_in_required`, `manual_validation_required`, `blocked_missing_smoke_test_readiness`, `manual_leak_validation_env_var_required`, `manual_private_alpha_leak_validation_label_only`, `leak_validation_disabled_in_test_build`

Default state: `private_alpha_network_leak_manual_validation_scaffold_only`

## Decision Labels

`deny`, `block`, `private_alpha_network_leak_manual_validation_scaffold_only`, `manual_private_alpha_leak_validation_label_only`

Default decision: `private_alpha_network_leak_manual_validation_scaffold_only`

## Next-Step Recommendations

`continue_manual_leak_validation_design`, `manual_validation_review_required`, `ready_for_private_alpha_tor_runtime_safety_review`, `blocked_missing_smoke_test_readiness`, `unknown`

Default recommendation: `manual_validation_review_required`

Likely next branch: `feature/private-alpha-tor-runtime-safety-review`

## Manual Validation Plan (Private Alpha)

1. Run `./scripts/check-private-alpha-network-leak-manual-validation.sh`
2. Confirm planner state `private_alpha_network_leak_manual_validation_scaffold_only` and `manual_validation_performed: false`
3. Confirm the manual checklist function is added but not called by default or in CI
4. Confirm leak-validation readiness blocks without private-alpha Tor browsing smoke-test readiness
5. Manual checklist readiness evaluation (developer only, outside CI, non-test build):
   ```sh
   export LTOR_RUN_TOR_RUNTIME_TESTS=1
   export LTOR_TOR_BINARY=/absolute/path/to/your/local/tor
   export LTOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTE=1
   export LTOR_PRIVATE_ALPHA_LIVE_PROCESS_HANDLE_CAPTURE=1
   export LTOR_PRIVATE_ALPHA_LIVE_OUTPUT_CAPTURE=1
   export LTOR_PRIVATE_ALPHA_LIVE_BOOTSTRAP_READINESS=1
   export LTOR_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS=1
   export LTOR_CEF_EXTERNAL_BROWSING_TOR_GATED_UNLOCK=1
   export LTOR_PRIVATE_ALPHA_TOR_BROWSING_SMOKE_TEST=1
   export LTOR_PRIVATE_ALPHA_NETWORK_LEAK_MANUAL_VALIDATION=1
   # Complete upstream live chain through smoke-test readiness
   # attempt_private_alpha_network_leak_manual_validation(request)
   ```
6. Manually review DNS, proxy failure, and WebRTC leak risks out of band — no automated tests on this branch
7. Do not perform automated network requests, fetch resources, run DNS/IP/WebRTC/leak tests, probe SOCKS, or query the control port
8. Do not claim anonymity or production readiness

## Scaffold Summary

| Field | Default |
|-------|---------|
| `private_alpha_network_leak_manual_validation_enabled` | `true` |
| `private_alpha_network_leak_manual_validation_diagnostics_only` | `true` |
| `private_alpha_network_leak_manual_validation_enabled_by_default` | `false` |
| `private_alpha_network_leak_manual_validation_state` | `private_alpha_network_leak_manual_validation_scaffold_only` |
| `private_alpha_network_leak_manual_validation_decision` | `private_alpha_network_leak_manual_validation_scaffold_only` |
| `manual_private_alpha_only` | `true` |
| `private_alpha_tor_browsing_smoke_test_required` | `true` |
| `private_alpha_tor_browsing_smoke_test_present` | `true` |
| `manual_validation_opt_in_required` | `true` |
| `manual_validation_performed` | `false` |
| `manual_validation_called_in_ci_or_default` | `false` |
| `network_request_performed` | `false` |
| `resource_fetch_performed` | `false` |
| `dns_leak_test_performed` | `false` |
| `ip_leak_test_performed` | `false` |
| `webrtc_leak_test_performed` | `false` |
| `automated_network_validation_performed` | `false` |
| `tor_process_spawned` | `false` |
| `tor_binary_executed` | `false` |
| `tor_control_port_used` | `false` |
| `tor_control_port_queried` | `false` |
| `tor_socks_port_probed` | `false` |
| `cef_proxy_apply_performed` | `false` |
| `cef_proxy_mutation_api_called` | `false` |
| `external_browsing_unlocked_by_default` | `false` |
| `direct_clearnet_fallback_allowed` | `false` |
| `proxy_bypass_allowed` | `false` |
| `dns_leak_warning_present` | `true` |
| `proxy_failure_warning_present` | `true` |
| `webrtc_warning_present` | `true` |
| `public_release_ready` | `false` |
| `does_not_prove_anonymity` | `true` |
| `next_step_recommendation` | `manual_validation_review_required` |

Public release remains **not ready**.
