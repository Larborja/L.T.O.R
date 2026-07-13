# Private-Alpha Local Package Manual Validation

L.T.O.R is an **experimental Tor-first privacy browser prototype** in **private alpha**. This document defines **private-alpha local package manual validation** — a diagnostics/check-only scaffold for manual validation of a local macOS private-alpha Tor-enabled package after package planning exists.

This is **private-alpha local package manual validation only**. This is **not a public release branch**. **Manual validation required**. It does not guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

**Local package manual validation is diagnostics/check-only. The planner summarizes upstream safety and packaging boundaries without signing, notarization, GitHub release automation, third-party binary downloads, network requests, resource fetches, Tor launch, CEF runtime launch, proxy apply, or browsing unlock. No live Tor launch, proxy apply, browsing unlock, or leak validation runs from the planner, session, prototype, CI, or default runtime.**

## What This Layer Does Not Do

- does not sign macOS apps
- does not notarize macOS apps
- does not create GitHub releases or release automation
- does not bundle Tor binaries
- does not bundle CEF SDK files
- does not fetch or download third-party binaries
- does not make network requests in default runtime or CI
- does not fetch resources in default runtime or CI
- does not launch Tor in default runtime or CI
- does not launch CEF runtime in default runtime or CI
- does not apply live CEF proxy settings
- does not call CEF proxy mutation APIs from planner, session, prototype, CI, or default runtime
- does not unlock external browsing
- does not add direct clearnet fallback
- does not add proxy bypass rules
- does not run automated DNS/IP/WebRTC/leak tests
- does not prove anonymity
- does not claim production readiness or high-risk browsing suitability

Normal CI remains **CEF-free, Tor-free, network-free, signing-free**. CI remains network-free.

## Planner

**Planner — `plan_private_alpha_local_package_manual_validation()`**: diagnostics/check-only. Summarizes manual validation readiness after macOS package planning and confirms local package validation remains private-alpha only, manual, fail-closed, and not ready for public release. Used by session diagnostics, prototype checks, and CI.

## Upstream Prerequisites

The planner chains `plan_macos_private_alpha_tor_enabled_package()` and requires:

| Prerequisite | Validation finding |
|--------------|-------------------|
| macOS package planning | required and must remain present/conservative |
| Safety review | required and must remain green |
| Leak manual validation | required; remains manual/out-of-band |
| Tor binary | not bundled; developer-supplied Tor remains required |
| CEF SDK | not bundled; external developer install remains required |
| Signing/notarization | not added on this branch |
| GitHub release automation | not added |
| CI/default runtime | inert and network-free |
| External browsing | gated and fail-closed |
| Clearnet fallback | denied |
| Proxy bypass | denied |
| CEF hardening | default-deny preserved |
| Public release | not ready |

## Relationship to Existing macOS Packaging Scaffolds

This manual-validation checkpoint builds on:

- [macos-private-alpha-tor-enabled-package.md](macos-private-alpha-tor-enabled-package.md) — upstream package planning checkpoint
- [private-alpha-tor-runtime-safety-review.md](private-alpha-tor-runtime-safety-review.md) — upstream safety review
- [private-alpha-network-leak-manual-validation.md](private-alpha-network-leak-manual-validation.md) — leak checklist (manual/out-of-band)
- [local-macos-alpha-package.md](local-macos-alpha-package.md) — local unsigned `.app` workflow
- [macos-packaging-scaffold.md](macos-packaging-scaffold.md) — unsigned scaffold documentation

This branch adds **manual-validation/checkpoint labels only**. It does not perform local package builds or automated validation.

## CI-Safe Check

```sh
./scripts/ltor-prototype.sh private-alpha-local-package-manual-validation-check
```

```rust
ltor_tor::plan_private_alpha_local_package_manual_validation()
BrowserSession::private_alpha_local_package_manual_validation_diagnostics()
```

## Validation States

`private_alpha_local_package_manual_validation_scaffold_only`, `continue_local_package_manual_validation`, `manual_validation_review_required`, `ready_for_private_alpha_usage_docs`, `blocked_missing_package_planning`, `blocked_missing_safety_review`, `blocked_public_release_not_ready`, `unknown`

Default state: `private_alpha_local_package_manual_validation_scaffold_only`

## Decision Labels

`deny`, `block`, `private_alpha_local_package_manual_validation_scaffold_only`, `manual_validation_review_required`

Default decision: `private_alpha_local_package_manual_validation_scaffold_only`

## Next-Step Recommendations

`continue_local_package_manual_validation`, `manual_validation_review_required`, `ready_for_private_alpha_usage_docs`, `blocked_missing_package_planning`, `blocked_missing_safety_review`, `blocked_public_release_not_ready`, `unknown`

Default recommendation: `manual_validation_review_required`

Likely next branch: `feature/private-alpha-manual-run-results`

## Manual Validation Plan (Private Alpha)

1. Confirm upstream macOS package planning is green via `./scripts/ltor-prototype.sh macos-private-alpha-tor-enabled-package-check`
2. Confirm upstream safety review is green via `./scripts/ltor-prototype.sh private-alpha-tor-runtime-safety-review-check`
3. Confirm planner state `private_alpha_local_package_manual_validation_scaffold_only` and `macos_package_planning_present: true`
4. Confirm `manual_private_alpha_only: true`, `public_release_ready: false`, `manual_validation_required: true`
5. Confirm `signing_added: false`, `notarization_added: false`, `github_release_automation_added: false`
6. Confirm `tor_binary_bundled: false`, `cef_sdk_bundled: false`, `third_party_binary_download_added: false`
7. Confirm `ci_network_free: true`, `ci_signing_free: true`
8. Confirm `external_browsing_blocked_by_default: true`, `direct_clearnet_fallback_allowed: false`, `proxy_bypass_allowed: false`
9. Complete out-of-band leak manual validation per [private-alpha-network-leak-manual-validation.md](private-alpha-network-leak-manual-validation.md)
10. If building a local package, follow [local-macos-alpha-package.md](local-macos-alpha-package.md) — still unsigned, experimental, developer-supplied Tor and external CEF required
11. Review consolidated usage guidance in [private-alpha-usage.md](private-alpha-usage.md)
12. Review release-readiness blockers in [private-alpha-release-readiness-review.md](private-alpha-release-readiness-review.md)
13. Review distribution blockers in [private-alpha-distribution-blockers.md](private-alpha-distribution-blockers.md)
14. Review final private-alpha state in [private-alpha-final-review-notes.md](private-alpha-final-review-notes.md)
15. Follow local package runbook in [private-alpha-local-package-runbook.md](private-alpha-local-package-runbook.md)
16. Record results in [private-alpha-local-package-validation-results.md](private-alpha-local-package-validation-results.md)
17. Record first-run notes in [private-alpha-local-package-first-run-notes.md](private-alpha-local-package-first-run-notes.md)
18. Review local app confirmation in [private-alpha-local-app-confirmation.md](private-alpha-local-app-confirmation.md)
19. Follow manual run attempt checklist in [private-alpha-manual-run-attempt.md](private-alpha-manual-run-attempt.md)
20. Record pass/fail/not-run — does not prove anonymity or leak-free behavior

## Default Diagnostics Summary

| Field | Default |
|-------|---------|
| `private_alpha_local_package_manual_validation_enabled` | `true` |
| `private_alpha_local_package_manual_validation_diagnostics_only` | `true` |
| `private_alpha_local_package_manual_validation_enabled_by_default` | `false` |
| `private_alpha_local_package_manual_validation_state` | `private_alpha_local_package_manual_validation_scaffold_only` |
| `private_alpha_local_package_manual_validation_decision` | `private_alpha_local_package_manual_validation_scaffold_only` |
| `manual_private_alpha_only` | `true` |
| `public_release_ready` | `false` |
| `manual_validation_required` | `true` |
| `macos_package_planning_required` | `true` |
| `macos_package_planning_present` | `true` (when upstream planning is conservative) |
| `safety_review_required` | `true` |
| `safety_review_green` | `true` (when upstream review is conservative) |
| `network_leak_manual_validation_required` | `true` |
| `signing_added` | `false` |
| `notarization_added` | `false` |
| `github_release_automation_added` | `false` |
| `tor_binary_bundled` | `false` |
| `cef_sdk_bundled` | `false` |
| `third_party_binary_download_added` | `false` |
| `network_request_performed` | `false` |
| `resource_fetch_performed` | `false` |
| `tor_process_spawned_in_ci_or_default` | `false` |
| `tor_binary_executed_in_ci_or_default` | `false` |
| `cef_runtime_launched_in_ci_or_default` | `false` |
| `cef_proxy_apply_performed_by_default` | `false` |
| `external_browsing_unlocked_by_default` | `false` |
| `direct_clearnet_fallback_allowed` | `false` |
| `proxy_bypass_allowed` | `false` |
| `ci_network_free` | `true` |
| `ci_signing_free` | `true` |
| `external_browsing_blocked_by_default` | `true` |
| `cef_hardening_default_deny_preserved` | `true` |
| `does_not_prove_anonymity` | `true` |
| `not_production_ready` | `true` |
| `not_for_high_risk_browsing` | `true` |
| `next_step_recommendation` | `manual_validation_review_required` |

## Claim Boundaries

- experimental prototype
- private alpha
- private-alpha local package manual validation only
- not a public release
- manual validation required
- does not guarantee anonymity
- not production ready
- not intended for high-risk browsing
- developer-supplied Tor remains required
- external CEF SDK remains required
- public release remains not ready
