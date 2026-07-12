# Private-Alpha Tor Browsing Smoke Test

L.T.O.R is an **experimental Tor-first privacy browser prototype** in **private alpha**. This document defines the **private-alpha Tor browsing smoke test** — a manual/private-alpha smoke validation readiness path for Tor-gated browsing after private-alpha live Tor readiness, CEF proxy-apply gated live readiness, and external browsing Tor-gated unlock eligibility.

This is an **experimental prototype**. **Manual validation required**. It does not guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

**Smoke testing is manual/private-alpha only. The planner is diagnostics/check-only and never makes network requests, fetches resources, launches Tor, queries the control port, probes SOCKS, runs DNS/leak tests, applies CEF proxy settings, calls CEF proxy mutation APIs, or unlocks browsing. A gated function exists but is compiled out of test builds and blocked in CI/default runtime. No live browsing smoke test runs from the planner, session, prototype, CI, or default runtime.**

## What This Layer Does Not Do

- does not make network requests in default runtime or CI
- does not fetch resources in default runtime or CI
- does not run DNS/leak tests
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

## Planner vs. Explicit Manual Function

1. **Planner — `plan_private_alpha_tor_browsing_smoke_test()`**: diagnostics/check-only. Never performs a smoke test, network request, resource fetch, DNS/leak test, SOCKS probe, control-port query, CEF proxy apply, or browsing unlock. Used by session diagnostics, prototype checks, and CI.
2. **Explicit manual function — `attempt_private_alpha_tor_browsing_smoke_test(...)`**: models manual smoke-test readiness eligibility only after upstream gates succeed. Never invoked from default runtime, session diagnostics, prototype checks, normal validation scripts, or CI. Compiled out of test builds. No live browsing smoke test runs on this branch.

## Smoke-Test Readiness Requirements (all required for explicit evaluation)

This gate **fails closed** if any prerequisite is missing.

| Prerequisite | Blocked reason if missing |
|--------------|---------------------------|
| Explicit private-alpha opt-in (arg + `LTOR_RUN_TOR_RUNTIME_TESTS`) | `explicit_opt_in_required` |
| Manual validation checkpoint acknowledged | `manual_validation_required` |
| Private-alpha live Tor readiness present | `blocked_missing_live_tor_readiness` |
| CEF proxy-apply gate success | `blocked_missing_proxy_gate` |
| External browsing Tor-gated unlock eligibility | `blocked_missing_external_browsing_gate` |
| Dedicated manual env var `LTOR_PRIVATE_ALPHA_TOR_BROWSING_SMOKE_TEST=1` | `manual_smoke_test_env_var_required` |

Label-only readiness (`manual_private_alpha_smoke_test_label_only`) does not perform a smoke test, network request, resource fetch, or DNS/leak test. The test-build stub always returns `smoke_test_disabled_in_test_build`.

## DNS Leak / Manual Validation Warning

A DNS leak warning remains documented (`dns_leak_warning_present: true`). Manual private-alpha validation must confirm no DNS/IP/WebRTC leaks out of band; this branch adds **no** automated DNS/leak testing.

## CI-Safe Check

```sh
./scripts/ltor-prototype.sh private-alpha-tor-browsing-smoke-test-check
```

```rust
ltor_tor::plan_private_alpha_tor_browsing_smoke_test()
BrowserSession::private_alpha_tor_browsing_smoke_test_diagnostics()
```

## Smoke-Test States

`private_alpha_tor_browsing_smoke_test_scaffold_only`, `explicit_opt_in_required`, `manual_validation_required`, `blocked_missing_live_tor_readiness`, `blocked_missing_proxy_gate`, `blocked_missing_external_browsing_gate`, `manual_smoke_test_env_var_required`, `manual_private_alpha_smoke_test_label_only`, `smoke_test_disabled_in_test_build`

Default state: `private_alpha_tor_browsing_smoke_test_scaffold_only`

## Decision Labels

`deny`, `block`, `private_alpha_tor_browsing_smoke_test_scaffold_only`, `manual_private_alpha_smoke_test_label_only`

Default decision: `private_alpha_tor_browsing_smoke_test_scaffold_only`

## Next-Step Recommendations

`continue_smoke_test_design`, `manual_validation_review_required`, `ready_for_private_alpha_network_leak_manual_validation`, `blocked_missing_live_tor_readiness`, `blocked_missing_proxy_gate`, `blocked_missing_external_browsing_gate`, `unknown`

Default recommendation: `manual_validation_review_required`

Likely next branch: `feature/private-alpha-network-leak-manual-validation`

## Manual Validation Plan (Private Alpha)

1. Run `./scripts/check-private-alpha-tor-browsing-smoke-test.sh`
2. Confirm planner state `private_alpha_tor_browsing_smoke_test_scaffold_only` and `smoke_test_performed: false`
3. Confirm the manual function is added but not called by default or in CI
4. Confirm smoke-test readiness blocks without live Tor readiness, the proxy gate, and the external browsing gate
5. Manual smoke-test readiness evaluation (developer only, outside CI, non-test build):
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
   # Complete the upstream live chain through external browsing unlock eligibility
   # attempt_private_alpha_tor_browsing_smoke_test(request)
   ```
6. Do not perform automated network requests, fetch resources, run DNS/leak tests, probe SOCKS, or query the control port
7. Manually confirm no DNS/IP/WebRTC leaks out of band
8. Do not claim anonymity or production readiness

## Scaffold Summary

| Field | Default |
|-------|---------|
| `private_alpha_tor_browsing_smoke_test_enabled` | `true` |
| `private_alpha_tor_browsing_smoke_test_diagnostics_only` | `true` |
| `private_alpha_tor_browsing_smoke_test_enabled_by_default` | `false` |
| `private_alpha_tor_browsing_smoke_test_state` | `private_alpha_tor_browsing_smoke_test_scaffold_only` |
| `private_alpha_tor_browsing_smoke_test_decision` | `private_alpha_tor_browsing_smoke_test_scaffold_only` |
| `manual_private_alpha_only` | `true` |
| `private_alpha_live_tor_readiness_required` | `true` |
| `private_alpha_live_tor_readiness_present` | `false` |
| `cef_proxy_apply_gate_required` | `true` |
| `cef_proxy_apply_gate_present` | `true` |
| `external_browsing_tor_gate_required` | `true` |
| `external_browsing_tor_gate_present` | `true` |
| `smoke_test_opt_in_required` | `true` |
| `smoke_test_performed` | `false` |
| `smoke_test_called_in_ci_or_default` | `false` |
| `network_request_performed` | `false` |
| `resource_fetch_performed` | `false` |
| `dns_leak_test_performed` | `false` |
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
| `public_release_ready` | `false` |
| `does_not_prove_anonymity` | `true` |
| `next_step_recommendation` | `manual_validation_review_required` |

Public release remains **not ready**.
