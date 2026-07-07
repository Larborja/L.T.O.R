# CEF Proxy-Apply Dry-Run Report

L.T.O.R is an **experimental Tor-first privacy browser prototype** in **private alpha**. This document describes the **CEF proxy-apply dry-run report scaffold** that shows exactly what CEF Tor proxy settings **would** be applied later if Tor readiness were satisfied — **without** applying them.

This is an **experimental prototype** diagnostics report — **Manual validation required** before any live CEF proxy apply claims. It does **not** guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

## What This Dry-Run Report Does Not Do

The proxy-apply dry-run report **does not**:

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
./scripts/ltor-prototype.sh cef-proxy-apply-dry-run-report-check
# or
./scripts/check-cef-proxy-apply-dry-run-report.sh
```

Rust diagnostics:

```rust
ltor_tor::plan_cef_proxy_apply_dry_run_report()
BrowserSession::cef_proxy_apply_dry_run_report_diagnostics()
```

C++ diagnostics:

```cpp
ltor_cef::build_cef_proxy_apply_dry_run_report_summary()
```

## Dry-Run Report Summary

| Field | Default | Meaning |
|-------|---------|---------|
| `cef_proxy_apply_dry_run_report_enabled` | `true` | Dry-run report scaffold present |
| `cef_proxy_apply_dry_run_only` | `true` | Report only; no live apply |
| `cef_proxy_apply_planned` | `true` | Proxy apply planned (not performed) |
| `cef_proxy_apply_performed` | `false` | No proxy apply performed |
| `cef_proxy_apply_requires_tor_readiness` | `true` | Tor readiness required before apply |
| `cef_proxy_apply_current_state` | `dry_run_only` | Dry-run report state |
| `cef_proxy_apply_future_mode` | `localhost_socks5_planned` | Future proxy mode label |
| `cef_proxy_apply_future_socks_host` | `127.0.0.1` | Future SOCKS host label |
| `cef_proxy_apply_future_socks_port` | `9050` | Future SOCKS port label |
| `cef_proxy_apply_future_scheme` | `socks5` | Future proxy scheme label |
| `cef_proxy_apply_future_bypass_list_empty` | `true` | Bypass list empty |
| `cef_proxy_apply_direct_clearnet_fallback_allowed` | `false` | No clearnet fallback |
| `cef_proxy_apply_unlocks_external_browsing` | `false` | Dry-run does not unlock browsing |
| `cef_proxy_apply_network_validation_performed` | `false` | No network validation in CI |
| `cef_proxy_apply_dns_leak_warning_present` | `true` | DNS leak warning documented |
| `cef_proxy_apply_manual_validation_required` | `true` | Manual validation required later |
| `intended_proxy_server_flag` | `--proxy-server=socks5://127.0.0.1:9050` | Planned Chromium flag (not applied) |
| `intended_host_resolver_rules` | `MAP * ~NOTFOUND , EXCLUDE localhost` | Planned resolver rules (not applied) |
| `tor_readiness_planned_state` | `not_ready` | Tor not ready by default |

Reserved state labels: `not_requested`, `dry_run_only`, `blocked_until_tor_ready`, `ready_label_only`, `manual_validation_required`, `unknown`.

Reserved decision labels: `deny`, `block`, `report_only`, `allow_apply_only_when_tor_ready`, inactive `allow_private_alpha_manual_override`.

## Related Scaffolds

Inspect together (no side effects):

- `BrowserSession::cef_proxy_apply_dry_run_report_diagnostics()`
- `BrowserSession::cef_proxy_apply_readiness_guard_diagnostics()`
- `BrowserSession::cef_tor_proxy_settings_policy_diagnostics()`
- `BrowserSession::cef_tor_readiness_gate_diagnostics()`
- `BrowserSession::tor_readiness_gated_runtime_diagnostics()`
- `BrowserSession::tor_runtime_readiness_status_diagnostics()`

## Private-Alpha Validation Notes

Record in [templates/local-alpha-runtime-validation-results.md](templates/local-alpha-runtime-validation-results.md):

1. Output of `./scripts/ltor-prototype.sh cef-proxy-apply-dry-run-report-check`
2. Confirm `cef_proxy_apply_dry_run_only: true` and `cef_proxy_apply_performed: false`
3. Confirm `cef_proxy_apply_current_state: dry_run_only` and `tor_readiness_planned_state: not_ready`
4. Confirm planned `intended_proxy_server_flag` and empty bypass list are reported only
5. Confirm external browsing remained blocked and CEF proxy was not live-applied
6. Statement: **does not guarantee anonymity; not production ready**

See also: [cef-enforcement-plan.md](cef-enforcement-plan.md), [cef-proxy-apply-readiness-guard.md](cef-proxy-apply-readiness-guard.md), [tor-proxy-settings.md](tor-proxy-settings.md).
