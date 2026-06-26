# CEF Proxy-Apply Readiness Guard

L.T.O.R is an **experimental Tor-first privacy browser prototype** in **private alpha**. This document describes the **CEF proxy-apply readiness guard scaffold** that models future live CEF Tor SOCKS proxy application **only after Tor readiness is satisfied**.

This is an **experimental prototype** guard — **Manual validation required** before any live CEF proxy apply claims. It does **not** guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

## What This Guard Does Not Do

The proxy-apply readiness guard **does not**:

- does not apply live CEF proxy settings
- does not call CefRequestContext proxy mutation APIs live
- does not spawn Tor
- does not connect to Tor
- does not use Tor control port
- does not make DNS/network/leak tests
- does not unlock external browsing
- bundle Tor or require a Tor binary path by default

Normal CI remains **CEF-free, Tor-free, network-free, signing-free**.

## CI-Safe Check Command

```sh
./scripts/ltor-prototype.sh cef-proxy-apply-readiness-guard-check
# or
./scripts/check-cef-proxy-apply-readiness-guard.sh
```

Rust diagnostics:

```rust
ltor_tor::plan_cef_proxy_apply_readiness_guard()
BrowserSession::cef_proxy_apply_readiness_guard_diagnostics()
```

C++ diagnostics:

```cpp
ltor_cef::build_cef_proxy_apply_readiness_guard_summary()
```

## Guard Summary

| Field | Default | Meaning |
|-------|---------|---------|
| `cef_proxy_apply_guard_enabled` | `true` | Guard scaffold present |
| `cef_proxy_apply_requested` | `true` | Proxy apply planned (not live) |
| `cef_proxy_apply_live_enabled_by_default` | `false` | No live apply in default runtime |
| `cef_proxy_apply_requires_tor_readiness` | `true` | Tor readiness required before apply |
| `cef_proxy_apply_current_state` | `blocked_until_tor_ready` | Apply blocked until Tor ready |
| `cef_proxy_apply_blocked_until_tor_ready` | `true` | Live apply blocked |
| `cef_proxy_apply_ready_label_only` | `false` | No ready label-only bypass |
| `cef_proxy_apply_performed` | `false` | No proxy apply performed |
| `cef_proxy_apply_network_validation_performed` | `false` | No network validation in CI |
| `cef_proxy_apply_unlocks_external_browsing` | `false` | Proxy apply does not unlock browsing |
| `cef_proxy_apply_direct_clearnet_fallback_allowed` | `false` | No clearnet fallback |
| `cef_proxy_apply_proxy_bypass_allowed` | `false` | No proxy bypass rules |
| `cef_proxy_apply_manual_validation_required` | `true` | Manual validation required later |
| `tor_readiness_planned_state` | `not_ready` | Tor not ready by default |

Reserved state labels: `not_requested`, `planned`, `blocked_until_tor_ready`, `ready_label_only`, `manual_validation_required`, `unknown`.

Reserved decision labels: `deny`, `block`, `allow_only_when_tor_ready`, inactive `allow_private_alpha_manual_override`.

## Related Scaffolds

Inspect together (no side effects):

- `BrowserSession::cef_proxy_apply_readiness_guard_diagnostics()`
- `BrowserSession::cef_tor_proxy_settings_policy_diagnostics()`
- `BrowserSession::cef_tor_readiness_gate_diagnostics()`
- `BrowserSession::tor_readiness_gated_runtime_diagnostics()`
- `BrowserSession::tor_runtime_readiness_status_diagnostics()`

## Private-Alpha Validation Notes

Record in [templates/local-alpha-runtime-validation-results.md](templates/local-alpha-runtime-validation-results.md):

1. Output of `./scripts/ltor-prototype.sh cef-proxy-apply-readiness-guard-check`
2. Confirm `cef_proxy_apply_live_enabled_by_default: false` and `cef_proxy_apply_performed: false`
3. Confirm `cef_proxy_apply_blocked_until_tor_ready: true` and `tor_readiness_planned_state: not_ready`
4. Confirm external browsing remained blocked and CEF proxy was not live-applied
5. Statement: **does not guarantee anonymity; not production ready**

See also: [cef-enforcement-plan.md](cef-enforcement-plan.md), [tor-proxy-settings.md](tor-proxy-settings.md), [tor-runtime-readiness-status.md](tor-runtime-readiness-status.md).
