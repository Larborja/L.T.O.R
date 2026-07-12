# CEF Tor Proxy-Apply Gated Live Readiness

L.T.O.R is an **experimental Tor-first privacy browser prototype** in **private alpha**. This document defines **CEF Tor proxy-apply gated live readiness** — the gate that will eventually allow CEF proxy settings to be applied only after private-alpha live Tor diagnostic readiness is available.

This is an **experimental prototype**. **Manual validation required**. It does not guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

**The planner is diagnostics/check-only and never applies CEF proxy settings, calls CEF proxy mutation APIs, unlocks browsing, spawns Tor, connects, probes SOCKS, or queries the control port. A gated function exists but is compiled out of test builds and blocked in CI/default runtime. This branch does not unlock external browsing.**

## What This Layer Does Not Do

- does not apply live CEF proxy settings in default runtime or CI
- does not call CEF proxy mutation APIs from planner, session, prototype, CI, or default runtime
- does not unlock external browsing
- does not spawn or execute Tor in default runtime or CI
- does not connect to Tor
- does not query the control port
- does not probe SOCKS
- does not perform network, DNS, or leak tests
- does not add direct clearnet fallback
- does not add proxy bypass rules
- does not prove anonymity

Normal CI remains **CEF-free, Tor-free, network-free, signing-free**.

## Planner vs. Explicit Gate

1. **Planner — `plan_cef_tor_proxy_apply_gated_live_readiness()`**: diagnostics/check-only. Never applies proxy or unlocks browsing. Used by session diagnostics, prototype checks, and CI.
2. **Explicit gate — `attempt_cef_tor_proxy_apply_gated_live_readiness(...)`**: may model label-only proxy-apply eligibility after live bootstrap readiness input. Never invoked from default runtime, session diagnostics, prototype checks, normal validation scripts, or CI. Compiled out of test builds. No live CEF proxy apply on this branch.

## Gate Requirements (all required for explicit evaluation)

| Gate | Blocked reason if missing |
|------|---------------------------|
| Explicit private-alpha opt-in (arg + `LTOR_RUN_TOR_RUNTIME_TESTS`) | `explicit_opt_in_required` |
| Manual validation checkpoint acknowledged | `manual_validation_required` |
| Upstream prerequisites (bootstrap readiness, shutdown cleanup, proxy guard, opt-in path scaffolds) | `prerequisites_not_met` |
| Live bootstrap readiness succeeded with diagnostic `Bootstrapped 100%` | `live_tor_readiness_required` |
| Dedicated manual env var `LTOR_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS=1` | `manual_proxy_apply_gate_env_var_required` |

Label-only gate eligibility does not perform live CEF proxy apply and does not unlock browsing.

## CI-Safe Check

```sh
./scripts/ltor-prototype.sh cef-tor-proxy-apply-gated-live-readiness-check
```

```rust
ltor_tor::plan_cef_tor_proxy_apply_gated_live_readiness()
BrowserSession::cef_tor_proxy_apply_gated_live_readiness_diagnostics()
```

## Gate States

`cef_tor_proxy_apply_gated_live_readiness_scaffold_only`, `explicit_opt_in_required`, `live_tor_readiness_required`, `manual_private_alpha_only`, `proxy_apply_blocked_without_live_readiness`, `proxy_apply_gate_label_only`, `not_ready_for_browsing`, `inert_in_ci`, `unknown`

Default state: `cef_tor_proxy_apply_gated_live_readiness_scaffold_only`

## Decision Labels

`deny`, `block`, `cef_tor_proxy_apply_gated_live_readiness_scaffold_only`, `explicit_opt_in_required`, `live_tor_readiness_required`, `manual_private_alpha_only`, `proxy_apply_gate_label_only`, `not_ready_for_browsing`

Default decision: `cef_tor_proxy_apply_gated_live_readiness_scaffold_only`

## Next-Step Recommendations

`continue_proxy_apply_design`, `manual_validation_review_required`, `ready_for_external_browsing_tor_gated_unlock_design`, `blocked_missing_live_tor_readiness`, `unknown`

Default recommendation: `manual_validation_review_required`

Likely next branch: `feature/cef-external-browsing-tor-gated-unlock`

## Manual Validation Plan (Private Alpha)

1. Run `./scripts/check-cef-tor-proxy-apply-gated-live-readiness.sh`
2. Confirm planner state `cef_tor_proxy_apply_gated_live_readiness_scaffold_only` and `cef_proxy_apply_performed: false`
3. Confirm gate function is added but not called by default or in CI
4. Confirm proxy apply blocks without live Tor readiness
5. Manual gate evaluation (developer only, outside CI, non-test build):
   ```sh
   export LTOR_RUN_TOR_RUNTIME_TESTS=1
   export LTOR_TOR_BINARY=/absolute/path/to/your/local/tor
   export LTOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTE=1
   export LTOR_PRIVATE_ALPHA_LIVE_PROCESS_HANDLE_CAPTURE=1
   export LTOR_PRIVATE_ALPHA_LIVE_OUTPUT_CAPTURE=1
   export LTOR_PRIVATE_ALPHA_LIVE_BOOTSTRAP_READINESS=1
   export LTOR_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS=1
   # Complete upstream live chain through bootstrap readiness
   # attempt_cef_tor_proxy_apply_gated_live_readiness(request)
   ```
6. Do not apply live CEF proxy, probe SOCKS, query control port, or unlock browsing
7. Do not claim anonymity or production readiness

## Scaffold Summary

| Field | Default |
|-------|---------|
| `cef_tor_proxy_apply_gated_live_readiness_enabled` | `true` |
| `cef_tor_proxy_apply_gated_live_readiness_diagnostics_only` | `true` |
| `cef_tor_proxy_apply_gated_live_readiness_enabled_by_default` | `false` |
| `cef_tor_proxy_apply_gated_live_readiness_state` | `cef_tor_proxy_apply_gated_live_readiness_scaffold_only` |
| `cef_tor_proxy_apply_gated_live_readiness_decision` | `cef_tor_proxy_apply_gated_live_readiness_scaffold_only` |
| `private_alpha_live_tor_readiness_required` | `true` |
| `private_alpha_live_tor_readiness_present` | `false` |
| `cef_proxy_apply_opt_in_required` | `true` |
| `cef_proxy_apply_performed` | `false` |
| `cef_proxy_mutation_api_called` | `false` |
| `cef_proxy_apply_called_in_ci_or_default` | `false` |
| `external_browsing_unlocked` | `false` |
| `external_browsing_locked_until_proxy_ready` | `true` |
| `direct_clearnet_fallback_allowed` | `false` |
| `proxy_bypass_allowed` | `false` |
| `tor_process_spawned` | `false` |
| `tor_binary_executed` | `false` |
| `tor_control_port_used` | `false` |
| `tor_control_port_queried` | `false` |
| `tor_socks_port_probed` | `false` |
| `network_validation_performed` | `false` |
| `dns_leak_test_performed` | `false` |
| `dns_leak_warning_present` | `true` |
| `public_release_ready` | `false` |
| `next_step_recommendation` | `manual_validation_review_required` |

Public release remains **not ready**.
