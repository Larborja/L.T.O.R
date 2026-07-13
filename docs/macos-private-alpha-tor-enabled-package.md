# macOS Private-Alpha Tor-Enabled Package Planning

L.T.O.R is an **experimental Tor-first privacy browser prototype** in **private alpha**. This document defines **macOS private-alpha Tor-enabled package planning** — a diagnostics/check-only packaging readiness checkpoint after the private-alpha Tor runtime safety review.

This is **private-alpha packaging planning only**. This is **not a public release branch**. **Manual validation required**. It does not guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

**Package planning is diagnostics/check-only. The planner summarizes upstream safety and packaging boundaries without signing, notarization, GitHub release automation, third-party binary downloads, network requests, resource fetches, Tor launch, CEF runtime launch, proxy apply, or browsing unlock. No live Tor launch, proxy apply, browsing unlock, or leak validation runs from the planner, session, prototype, CI, or default runtime.**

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

**Planner — `plan_macos_private_alpha_tor_enabled_package()`**: diagnostics/check-only. Summarizes packaging readiness after the Tor runtime safety review and confirms the package remains private-alpha only, manual, fail-closed, and not ready for public release. Used by session diagnostics, prototype checks, and CI.

## Upstream Safety Review Required

The planner chains `plan_private_alpha_tor_runtime_safety_review()` and requires:

| Prerequisite | Planning finding |
|--------------|------------------|
| Safety review | required and must remain green/conservative |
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

This planning checkpoint builds on:

- [macos-packaging-scaffold.md](macos-packaging-scaffold.md) — unsigned scaffold documentation only
- [local-macos-alpha-package.md](local-macos-alpha-package.md) — local unsigned `.app` workflow for developer testing
- [private-alpha-tor-runtime-safety-review.md](private-alpha-tor-runtime-safety-review.md) — upstream safety review
- [private-alpha-local-package-manual-validation.md](private-alpha-local-package-manual-validation.md) — downstream manual validation checkpoint
- [private-alpha-usage.md](private-alpha-usage.md) — private-alpha usage guidance for developers/testers
- [private-alpha-release-readiness-review.md](private-alpha-release-readiness-review.md) — release-readiness review checkpoint
- [private-alpha-distribution-blockers.md](private-alpha-distribution-blockers.md) — distribution blockers checklist
- [private-alpha-final-review-notes.md](private-alpha-final-review-notes.md) — final private-alpha review notes
- [private-alpha-local-package-runbook.md](private-alpha-local-package-runbook.md) — local private-alpha package runbook
- [private-alpha-local-package-validation-results.md](private-alpha-local-package-validation-results.md) — local package validation-results scaffold
- [private-alpha-local-package-first-run-notes.md](private-alpha-local-package-first-run-notes.md) — local package first-run notes scaffold
- [private-alpha-local-app-confirmation.md](private-alpha-local-app-confirmation.md) — local app confirmation checkpoint
- [private-alpha-manual-run-attempt.md](private-alpha-manual-run-attempt.md) — manual run attempt checkpoint
- [private-alpha-manual-run-results.md](private-alpha-manual-run-results.md) — honest manual run results
- [private-alpha-local-env-setup-guide.md](private-alpha-local-env-setup-guide.md) — local environment setup guide
- [private-alpha-local-env-validation-results.md](private-alpha-local-env-validation-results.md) — local environment validation results
- [private-alpha-local-cef-env-wire-up.md](private-alpha-local-cef-env-wire-up.md) — local CEF environment wire-up
- [private-alpha-local-tor-env-wire-up.md](private-alpha-local-tor-env-wire-up.md) — local Tor environment wire-up
- [private-alpha-local-env-recheck.md](private-alpha-local-env-recheck.md) — combined local environment recheck
- [private-alpha-local-env-blocker-resolution-plan.md](private-alpha-local-env-blocker-resolution-plan.md) — local environment blocker-resolution plan
- [private-alpha-local-env-blocker-follow-up.md](private-alpha-local-env-blocker-follow-up.md) — local environment blocker follow-up
- [private-alpha-local-prereq-install-notes.md](private-alpha-local-prereq-install-notes.md) — local prerequisite install notes
- [private-alpha-local-prereq-blocked-record.md](private-alpha-local-prereq-blocked-record.md) — prerequisite blocked record
- [private-alpha-local-prereq-local-setup-guide.md](private-alpha-local-prereq-local-setup-guide.md) — local prerequisite setup guide
- [private-alpha-local-prereq-setup-status-record.md](private-alpha-local-prereq-setup-status-record.md) — prerequisite setup status record
- [private-alpha-local-prereq-manual-action-checklist.md](private-alpha-local-prereq-manual-action-checklist.md) (doc-check only; manual Tor/CEF actions outside repo; public release not ready)
- [private-alpha-local-prereq-action-status-record.md](private-alpha-local-prereq-action-status-record.md) (2026-07-13 — prerequisites still BLOCKED; env NOT READY; app-run retry blocked)
- [private-alpha-local-prereq-final-blocked-summary.md](private-alpha-local-prereq-final-blocked-summary.md) (2026-07-13 — prerequisites still BLOCKED; pause app-run work)
- [private-alpha-local-prereq-recheck.md](private-alpha-local-prereq-recheck.md) (2026-07-13 — Tor/CEF PASS; app NOT CONFIRMED; public release not ready)

This branch adds **planning/checkpoint labels only**. It does not replace manual local package validation on a developer machine.

## CI-Safe Check

```sh
./scripts/ltor-prototype.sh macos-private-alpha-tor-enabled-package-check
```

```rust
ltor_tor::plan_macos_private_alpha_tor_enabled_package()
BrowserSession::macos_private_alpha_tor_enabled_package_diagnostics()
```

## Planning States

`macos_private_alpha_tor_enabled_package_scaffold_only`, `continue_private_alpha_packaging_planning`, `manual_validation_review_required`, `ready_for_private_alpha_local_package_manual_validation`, `blocked_missing_safety_review`, `blocked_public_release_not_ready`, `unknown`

Default state: `macos_private_alpha_tor_enabled_package_scaffold_only`

## Decision Labels

`deny`, `block`, `macos_private_alpha_tor_enabled_package_scaffold_only`, `manual_validation_review_required`

Default decision: `macos_private_alpha_tor_enabled_package_scaffold_only`

## Next-Step Recommendations

`continue_private_alpha_packaging_planning`, `manual_validation_review_required`, `ready_for_private_alpha_local_package_manual_validation`, `blocked_missing_safety_review`, `blocked_public_release_not_ready`, `unknown`

Default recommendation: `manual_validation_review_required`

Likely next branch: `feature/private-alpha-local-package-manual-validation`

## Manual Validation Plan (Private Alpha)

1. Confirm upstream safety review is green via `./scripts/ltor-prototype.sh private-alpha-tor-runtime-safety-review-check`
2. Confirm planner state `macos_private_alpha_tor_enabled_package_scaffold_only` and `safety_review_green: true`
3. Confirm `private_alpha_package_only: true`, `public_release_ready: false`, `manual_validation_required: true`
4. Confirm `signing_added: false`, `notarization_added: false`, `github_release_automation_added: false`
5. Confirm `tor_binary_bundled: false`, `cef_sdk_bundled: false`, `third_party_binary_download_added: false`
6. Confirm `ci_network_free: true`, `ci_signing_free: true`
7. Confirm `external_browsing_blocked_by_default: true`, `direct_clearnet_fallback_allowed: false`, `proxy_bypass_allowed: false`
8. Review existing local macOS package docs (`local-macos-alpha-package.md`) before any local package build attempt
9. Record pass/fail/not-run — does not prove anonymity or leak-free behavior

## Default Diagnostics Summary

| Field | Default |
|-------|---------|
| `macos_private_alpha_tor_enabled_package_enabled` | `true` |
| `macos_private_alpha_tor_enabled_package_diagnostics_only` | `true` |
| `macos_private_alpha_tor_enabled_package_enabled_by_default` | `false` |
| `macos_private_alpha_tor_enabled_package_state` | `macos_private_alpha_tor_enabled_package_scaffold_only` |
| `macos_private_alpha_tor_enabled_package_decision` | `macos_private_alpha_tor_enabled_package_scaffold_only` |
| `private_alpha_package_only` | `true` |
| `public_release_ready` | `false` |
| `manual_validation_required` | `true` |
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
- private-alpha packaging planning only
- not a public release
- manual validation required
- does not guarantee anonymity
- not production ready
- not intended for high-risk browsing
- developer-supplied Tor remains required
- external CEF SDK remains required
- public release remains not ready
