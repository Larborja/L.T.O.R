# Private-Alpha Tor Runtime Safety Review

L.T.O.R is an **experimental Tor-first privacy browser prototype** in **private alpha**. This document defines the **private-alpha Tor runtime safety review** — a diagnostics/check-only safety checkpoint that reviews the full private-alpha Tor runtime chain before any packaging or usable-app treatment.

This is an **experimental prototype**. **Manual validation required**. It does not guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

**Safety review is diagnostics/check-only. The planner reviews and summarizes upstream safety state without making network requests, fetching resources, launching Tor, querying the control port, probing SOCKS, running automated DNS/IP/WebRTC/leak tests, applying CEF proxy settings, calling CEF proxy mutation APIs, unlocking browsing, or adding release/signing automation. No live Tor launch, proxy apply, browsing unlock, or leak validation runs from the planner, session, prototype, CI, or default runtime.**

## What This Layer Does Not Do

- does not make network requests in default runtime or CI
- does not fetch resources in default runtime or CI
- does not launch Tor in default runtime or CI
- does not run automated DNS/IP/WebRTC/leak tests
- does not probe SOCKS
- does not query the control port
- does not apply live CEF proxy settings
- does not call CEF proxy mutation APIs from planner, session, prototype, CI, or default runtime
- does not unlock external browsing
- does not add direct clearnet fallback
- does not add proxy bypass rules
- does not add signing/notarization/release automation
- does not bundle Tor binaries or CEF SDK files
- does not prove anonymity
- does not claim production readiness or high-risk browsing suitability

Normal CI remains **CEF-free, Tor-free, network-free, signing-free**. CI remains network-free.

## Planner

**Planner — `plan_private_alpha_tor_runtime_safety_review()`**: diagnostics/check-only. Reviews upstream safety state and summarizes whether the private-alpha Tor runtime chain remains manual, fail-closed, conservative, and not ready for public release. Used by session diagnostics, prototype checks, and CI.

## Upstream Safety Chain Reviewed

The planner summarizes that:

| Surface | Review finding |
|---------|----------------|
| Tor spawn | manual/private-alpha only |
| Process handle capture | manual/private-alpha only |
| Output capture | bounded and sanitized; manual-only |
| Bootstrap readiness | diagnostic/manual-only |
| Shutdown cleanup | placeholder/manual-only |
| CEF proxy-apply gate | manual/label-only; not live by default |
| External browsing unlock | blocked by default |
| Tor browsing smoke test | manual/label-only |
| Network leak validation | manual/checklist-only |
| CI/default runtime | inert and network-free |
| Clearnet fallback | denied |
| Proxy bypass | denied |
| SOCKS/control-port/network/DNS/IP/WebRTC automation | none |
| Tor binary bundling | not bundled |
| CEF SDK bundling | not bundled |
| Signing/notarization/release automation | not added |
| CEF hardening | default-deny preserved |
| Public release | not ready |

## DNS / Proxy / WebRTC / Failure-State Warnings

The following warnings remain documented and emphasized:

- `dns_leak_warning_present: true` — manual private-alpha validation must confirm no DNS leaks out of band
- `proxy_failure_warning_present: true` — proxy failure or misconfiguration may expose clearnet traffic; manual review required
- `webrtc_warning_present: true` — WebRTC may expose local IP addresses; manual review required

This branch adds **no** automated DNS/IP/WebRTC/leak testing.

## CI-Safe Check

```sh
./scripts/ltor-prototype.sh private-alpha-tor-runtime-safety-review-check
```

```rust
ltor_tor::plan_private_alpha_tor_runtime_safety_review()
BrowserSession::private_alpha_tor_runtime_safety_review_diagnostics()
```

## Review States

`private_alpha_tor_runtime_safety_review_scaffold_only`, `continue_safety_review`, `manual_validation_review_required`, `blocked_missing_manual_validation`, `blocked_public_release_not_ready`

Default state: `private_alpha_tor_runtime_safety_review_scaffold_only`

## Decision Labels

`deny`, `block`, `private_alpha_tor_runtime_safety_review_scaffold_only`, `manual_validation_review_required`

Default decision: `private_alpha_tor_runtime_safety_review_scaffold_only`

## Next-Step Recommendations

`continue_safety_review`, `manual_validation_review_required`, `ready_for_macos_private_alpha_tor_enabled_package_planning`, `blocked_missing_manual_validation`, `blocked_public_release_not_ready`, `unknown`

Default recommendation: `manual_validation_review_required`

Likely next branch: `feature/macos-private-alpha-tor-enabled-package`

## Manual Validation Plan (Private Alpha)

1. Run `./scripts/check-private-alpha-tor-runtime-safety-review.sh`
2. Confirm planner state `private_alpha_tor_runtime_safety_review_scaffold_only` and `ci_default_runtime_inert: true`
3. Confirm all live-capable surfaces remain manual/private-alpha gated
4. Confirm external browsing remains blocked by default
5. Confirm no signing/notarization/release automation and no bundled Tor or CEF SDK
6. Manually review DNS/proxy/WebRTC leak risks out of band before any packaging consideration
7. Do not claim anonymity, production readiness, or high-risk browsing suitability

## Scaffold Summary

| Field | Default |
|-------|---------|
| `private_alpha_tor_runtime_safety_review_enabled` | `true` |
| `private_alpha_tor_runtime_safety_review_diagnostics_only` | `true` |
| `private_alpha_tor_runtime_safety_review_enabled_by_default` | `false` |
| `private_alpha_tor_runtime_safety_review_state` | `private_alpha_tor_runtime_safety_review_scaffold_only` |
| `private_alpha_tor_runtime_safety_review_decision` | `private_alpha_tor_runtime_safety_review_scaffold_only` |
| `manual_private_alpha_only` | `true` |
| `tor_spawn_manual_only` | `true` |
| `tor_handle_capture_manual_only` | `true` |
| `tor_output_capture_bounded` | `true` |
| `tor_output_capture_sanitized` | `true` |
| `tor_bootstrap_readiness_diagnostic_only` | `true` |
| `tor_shutdown_cleanup_placeholder_only` | `true` |
| `cef_proxy_apply_gate_label_only` | `true` |
| `external_browsing_blocked_by_default` | `true` |
| `smoke_test_manual_only` | `true` |
| `network_leak_validation_manual_only` | `true` |
| `ci_default_runtime_inert` | `true` |
| `ci_network_free` | `true` |
| `network_request_performed` | `false` |
| `resource_fetch_performed` | `false` |
| `dns_leak_test_performed` | `false` |
| `ip_leak_test_performed` | `false` |
| `webrtc_leak_test_performed` | `false` |
| `automated_network_validation_performed` | `false` |
| `tor_process_spawned_in_ci_or_default` | `false` |
| `tor_binary_executed_in_ci_or_default` | `false` |
| `tor_control_port_used` | `false` |
| `tor_control_port_queried` | `false` |
| `tor_socks_port_probed` | `false` |
| `cef_proxy_apply_performed_by_default` | `false` |
| `cef_proxy_mutation_api_called_in_ci_or_default` | `false` |
| `external_browsing_unlocked_by_default` | `false` |
| `direct_clearnet_fallback_allowed` | `false` |
| `proxy_bypass_allowed` | `false` |
| `dns_leak_warning_present` | `true` |
| `proxy_failure_warning_present` | `true` |
| `webrtc_warning_present` | `true` |
| `public_release_ready` | `false` |
| `signing_or_notarization_added` | `false` |
| `release_automation_added` | `false` |
| `tor_binary_bundled` | `false` |
| `cef_sdk_bundled` | `false` |
| `does_not_prove_anonymity` | `true` |
| `not_production_ready` | `true` |
| `not_for_high_risk_browsing` | `true` |
| `next_step_recommendation` | `manual_validation_review_required` |

Public release remains **not ready**.
