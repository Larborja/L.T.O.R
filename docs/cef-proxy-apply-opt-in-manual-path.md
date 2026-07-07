# CEF Proxy-Apply Opt-In/Manual Path

L.T.O.R is an **experimental Tor-first privacy browser prototype** in **private alpha**. This document describes the **CEF proxy-apply opt-in/manual path scaffold** that models how CEF Tor proxy settings **could** be applied later only after explicit private-alpha opt-in and Tor readiness.

This is an **experimental prototype** planning scaffold — **Manual validation required** before any live CEF proxy apply claims. It does **not** guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

## What This Opt-In/Manual Path Does Not Do

The proxy-apply opt-in/manual path **does not**:

- does not apply live CEF proxy settings
- does not call live CEF proxy mutation APIs
- does not spawn Tor
- does not connect to Tor
- does not use Tor control port
- does not make DNS/network/leak tests
- does not unlock external browsing
- bundle Tor or require a Tor binary path by default

Normal CI remains **CEF-free, Tor-free, network-free, signing-free**.

## CI-Safe Check Command

```sh
./scripts/ltor-prototype.sh cef-proxy-apply-opt-in-manual-path-check
# or
./scripts/check-cef-proxy-apply-opt-in-manual-path.sh
```

Rust diagnostics:

```rust
ltor_tor::plan_cef_proxy_apply_opt_in_manual_path()
BrowserSession::cef_proxy_apply_opt_in_manual_path_diagnostics()
```

C++ diagnostics:

```cpp
ltor_cef::build_cef_proxy_apply_opt_in_manual_path_summary()
```

## Opt-In/Manual Path Summary

| Field | Default | Meaning |
|-------|---------|---------|
| `cef_proxy_apply_opt_in_manual_path_enabled` | `true` | Opt-in/manual path scaffold present |
| `cef_proxy_apply_opt_in_manual_path_enabled_by_default` | `false` | Disabled in default runtime |
| `cef_proxy_apply_opt_in_required` | `true` | Explicit private-alpha opt-in required |
| `cef_proxy_apply_manual_validation_required` | `true` | Manual validation required later |
| `cef_proxy_apply_requires_tor_readiness` | `true` | Tor readiness required before apply |
| `cef_proxy_apply_requires_dry_run_report` | `true` | Dry-run report must be reviewed first |
| `cef_proxy_apply_current_state` | `explicit_opt_in_required` | Opt-in/manual path state |
| `cef_proxy_apply_performed` | `false` | No proxy apply performed |
| `cef_proxy_apply_live_mutation_api_called` | `false` | No live CEF proxy mutation APIs called |
| `cef_proxy_apply_unlocks_external_browsing` | `false` | Path does not unlock browsing |
| `cef_proxy_apply_direct_clearnet_fallback_allowed` | `false` | No clearnet fallback |
| `cef_proxy_apply_proxy_bypass_allowed` | `false` | No proxy bypass rules |
| `cef_proxy_apply_network_validation_performed` | `false` | No network validation in CI |
| `cef_proxy_apply_dns_leak_warning_present` | `true` | DNS leak warning documented |
| `tor_readiness_planned_state` | `not_ready` | Tor not ready by default |

Reserved state labels: `disabled`, `not_requested`, `explicit_opt_in_required`, `blocked_until_tor_ready`, `dry_run_required`, `manual_validation_required`, `unknown`.

Reserved decision labels: `deny`, `block`, `require_explicit_private_alpha_opt_in`, `allow_only_when_opted_in_and_tor_ready`, inactive `allow_private_alpha_manual_override`.

## Related Scaffolds

Inspect together (no side effects):

- `BrowserSession::cef_proxy_apply_opt_in_manual_path_diagnostics()`
- `BrowserSession::cef_proxy_apply_dry_run_report_diagnostics()`
- `BrowserSession::cef_proxy_apply_readiness_guard_diagnostics()`
- `BrowserSession::cef_tor_proxy_settings_policy_diagnostics()`
- `BrowserSession::cef_tor_readiness_gate_diagnostics()`
- `BrowserSession::tor_readiness_gated_runtime_diagnostics()`

## Private-Alpha Validation Notes

Record in [templates/local-alpha-runtime-validation-results.md](templates/local-alpha-runtime-validation-results.md):

1. Output of `./scripts/ltor-prototype.sh cef-proxy-apply-opt-in-manual-path-check`
2. Confirm `cef_proxy_apply_opt_in_manual_path_enabled_by_default: false` and `cef_proxy_apply_performed: false`
3. Confirm `cef_proxy_apply_opt_in_required: true` and `cef_proxy_apply_requires_dry_run_report: true`
4. Confirm `cef_proxy_apply_current_state: explicit_opt_in_required` and `tor_readiness_planned_state: not_ready`
5. Confirm external browsing remained blocked and CEF proxy was not live-applied
6. Statement: **does not guarantee anonymity; not production ready**

See also: [cef-enforcement-plan.md](cef-enforcement-plan.md), [cef-proxy-apply-dry-run-report.md](cef-proxy-apply-dry-run-report.md), [cef-proxy-apply-readiness-guard.md](cef-proxy-apply-readiness-guard.md).
