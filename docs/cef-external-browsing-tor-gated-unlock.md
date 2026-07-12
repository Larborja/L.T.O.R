# CEF External Browsing Tor-Gated Unlock

L.T.O.R is an **experimental Tor-first privacy browser prototype** in **private alpha**. This document defines **CEF external browsing Tor-gated unlock** — the gate that models eligibility to unlock external browsing only after both private-alpha live Tor readiness and CEF proxy-apply gated live readiness succeed.

This is an **experimental prototype**. **Manual validation required**. It does not guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

**The planner is diagnostics/check-only and never unlocks external browsing, applies CEF proxy settings, calls CEF proxy mutation APIs, spawns Tor, connects, probes SOCKS, or queries the control port. A gated function exists but is compiled out of test builds and blocked in CI/default runtime. This branch does not unlock external browsing.**

## What This Layer Does Not Do

- does not unlock external browsing by default or in CI
- does not apply live CEF proxy settings
- does not call CEF proxy mutation APIs from planner, session, prototype, CI, or default runtime
- does not add direct clearnet fallback
- does not add proxy bypass rules
- does not spawn or execute Tor in default runtime or CI
- does not connect to Tor
- does not query the control port
- does not probe SOCKS
- does not perform network, DNS, or leak tests
- does not prove anonymity

Normal CI remains **CEF-free, Tor-free, network-free, signing-free**.

## Planner vs. Explicit Gate

1. **Planner — `plan_cef_external_browsing_tor_gated_unlock()`**: diagnostics/check-only. Never unlocks browsing, applies proxy, or calls mutation APIs. Used by session diagnostics, prototype checks, and CI.
2. **Explicit gate — `attempt_cef_external_browsing_tor_gated_unlock(...)`**: may model label-only external browsing unlock eligibility after the upstream CEF proxy-apply gate and private-alpha live Tor readiness succeed. Never invoked from default runtime, session diagnostics, prototype checks, normal validation scripts, or CI. Compiled out of test builds. No external browsing unlock on this branch.

## Gate Requirements (all required for explicit evaluation)

This gate **fails closed** if any prerequisite is missing.

| Gate | Blocked reason if missing |
|------|---------------------------|
| Explicit private-alpha opt-in (arg + `LTOR_RUN_TOR_RUNTIME_TESTS`) | `explicit_opt_in_required` |
| Manual validation checkpoint acknowledged | `manual_validation_required` |
| CEF proxy-apply gated live readiness succeeded (which itself requires private-alpha live Tor readiness) | `proxy_apply_gate_required` |
| Dedicated manual env var `LTOR_CEF_EXTERNAL_BROWSING_TOR_GATED_UNLOCK=1` | `manual_unlock_env_var_required` |

Label-only gate eligibility (`manual_private_alpha_unlock_label_only`) does not unlock browsing, apply CEF proxy, or call mutation APIs.

## CI-Safe Check

```sh
./scripts/ltor-prototype.sh cef-external-browsing-tor-gated-unlock-check
```

```rust
ltor_tor::plan_cef_external_browsing_tor_gated_unlock()
BrowserSession::cef_external_browsing_tor_gated_unlock_diagnostics()
```

## Gate States

`cef_external_browsing_tor_gated_unlock_scaffold_only`, `explicit_opt_in_required`, `manual_validation_required`, `proxy_apply_gate_required`, `manual_unlock_env_var_required`, `manual_private_alpha_unlock_label_only`, `unlock_disabled_in_test_build`

Default state: `cef_external_browsing_tor_gated_unlock_scaffold_only`

## Decision Labels

`deny`, `block`, `cef_external_browsing_tor_gated_unlock_scaffold_only`, `manual_private_alpha_unlock_label_only`

Default decision: `cef_external_browsing_tor_gated_unlock_scaffold_only`

## Next-Step Recommendations

`manual_validation_review_required`, `ready_for_private_alpha_tor_browsing_smoke_test_design`, `blocked_missing_prerequisites`

Default recommendation: `manual_validation_review_required`

Likely next branch: `feature/private-alpha-tor-browsing-smoke-test`

## Manual Validation Plan (Private Alpha)

1. Run `./scripts/check-cef-external-browsing-tor-gated-unlock.sh`
2. Confirm planner state `cef_external_browsing_tor_gated_unlock_scaffold_only` and `external_browsing_unlocked_by_default: false`
3. Confirm gate function is added but not called by default or in CI
4. Confirm unlock blocks without the upstream CEF proxy-apply gate and live Tor readiness
5. Manual gate evaluation (developer only, outside CI, non-test build):
   ```sh
   export LTOR_RUN_TOR_RUNTIME_TESTS=1
   export LTOR_TOR_BINARY=/absolute/path/to/your/local/tor
   export LTOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTE=1
   export LTOR_PRIVATE_ALPHA_LIVE_PROCESS_HANDLE_CAPTURE=1
   export LTOR_PRIVATE_ALPHA_LIVE_OUTPUT_CAPTURE=1
   export LTOR_PRIVATE_ALPHA_LIVE_BOOTSTRAP_READINESS=1
   export LTOR_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS=1
   export LTOR_CEF_EXTERNAL_BROWSING_TOR_GATED_UNLOCK=1
   # Complete upstream live chain through the proxy-apply gate
   # attempt_cef_external_browsing_tor_gated_unlock(request)
   ```
6. Do not unlock browsing, apply live CEF proxy, probe SOCKS, query control port, or perform network/DNS/leak tests
7. Do not claim anonymity or production readiness

## Scaffold Summary

| Field | Default |
|-------|---------|
| `cef_external_browsing_tor_gated_unlock_enabled` | `true` |
| `cef_external_browsing_tor_gated_unlock_diagnostics_only` | `true` |
| `cef_external_browsing_tor_gated_unlock_enabled_by_default` | `false` |
| `cef_external_browsing_tor_gated_unlock_state` | `cef_external_browsing_tor_gated_unlock_scaffold_only` |
| `cef_external_browsing_tor_gated_unlock_decision` | `cef_external_browsing_tor_gated_unlock_scaffold_only` |
| `external_browsing_unlocked_by_default` | `false` |
| `external_browsing_unlock_performed_in_ci_or_default` | `false` |
| `cef_proxy_apply_performed` | `false` |
| `cef_proxy_mutation_api_called` | `false` |
| `direct_clearnet_fallback_allowed` | `false` |
| `proxy_bypass_allowed` | `false` |
| `public_release_ready` | `false` |
| `next_step_recommendation` | `manual_validation_review_required` |
| `tor_upstream_external_browsing_unlock_prerequisites_met` | `true` |

Public release remains **not ready**.
