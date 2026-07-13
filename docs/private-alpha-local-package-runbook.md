# L.T.O.R Private-Alpha Local Package Runbook

L.T.O.R is an **experimental Tor-first privacy browser prototype** in **private alpha**. This document provides a **private-alpha local package runbook only** — a practical, conservative checklist for a developer's first local private-alpha package validation attempt after the review/checkpoint documentation chain is complete.

**This is not a public release.** **Public release remains not ready.** The app remains **experimental**. **Manual validation required**. It does not guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

This branch adds **runbook documentation and doc-checking only**. It does not create a public release, add signing, add notarization, add GitHub release automation, bundle Tor binaries, bundle CEF SDK files, add third-party binary downloads, automate Tor launch, automate CEF launch, automate network browsing, automate leak checks, automate packaging distribution, or make public release claims.

## Status: Local Private-Alpha Runbook Only

| Aspect | Runbook finding |
|--------|-----------------|
| Runbook type | Local private-alpha package runbook — **not public release** |
| Public release decision | **Not ready** — remains blocked |
| Purpose | Bridge from review/checkpoint docs to first local package validation attempt |
| Runtime default | Inert; CI network-free and signing-free |
| Tor binary | Developer-supplied — **not bundled** |
| CEF SDK | External developer install — **not bundled** |
| Signing / notarization | **Not added** |
| GitHub release automation | **Not added** |
| Third-party binary downloads | **Not added** |
| External browsing | Gated and fail-closed by default |
| Clearnet fallback | Denied |
| Proxy bypass | Denied |
| Distribution blockers | Still apply — see [private-alpha-distribution-blockers.md](private-alpha-distribution-blockers.md) |

## Prerequisites

Before using this runbook on a developer machine:

| Requirement | Notes |
|-------------|-------|
| **Local repo checkout** | Clone at `/Users/larborja/Documents/LTOR/ltor-browser-code` or your own path |
| **macOS developer machine** | Recommended for local `.app` workflows |
| **Developer-supplied Tor** | On `PATH` or via `LTOR_TOR_BINARY` — see [tor-runtime.md](tor-runtime.md) |
| **External CEF SDK** | Outside repo or via `LTOR_CEF_ROOT` — see `apps/desktop/cef/README.md` |
| **Manual validation mindset** | Record pass/fail/not-run; do not assume leak-free or anonymous behavior |
| **No bundled Tor** | Tor is never committed or bundled by repository workflows |
| **No bundled CEF SDK** | CEF SDK files are never committed; local install only |
| **No signing identity required** | Local unsigned workflows only |

Do **not** assume the prototype is safe for sensitive browsing, whistleblowing, evasion of state-level adversaries, or any high-risk activity.

## Required Upstream Checks

Run CI-safe checks first (no Tor, no CEF, no network). All should pass before local package work:

```sh
cd "/Users/larborja/Documents/LTOR/ltor-browser-code"

./scripts/ltor-prototype.sh private-alpha-tor-runtime-safety-review-check
./scripts/ltor-prototype.sh macos-private-alpha-tor-enabled-package-check
./scripts/ltor-prototype.sh private-alpha-local-package-manual-validation-check
./scripts/ltor-prototype.sh private-alpha-usage-docs-check
./scripts/ltor-prototype.sh private-alpha-release-readiness-review-check
./scripts/ltor-prototype.sh private-alpha-distribution-blockers-check
./scripts/ltor-prototype.sh private-alpha-final-review-notes-check
./scripts/ltor-prototype.sh private-alpha-local-package-runbook-check
./scripts/ltor-prototype.sh private-alpha-local-package-validation-results-check
./scripts/ltor-prototype.sh private-alpha-local-package-first-run-notes-check
./scripts/ltor-prototype.sh private-alpha-local-app-confirmation-check
./scripts/ltor-prototype.sh private-alpha-manual-run-attempt-check
```

Passing these checks means the **documentation and diagnostics chain is present and conservative**. It does **not** mean the project is ready for public release.

## Required Local Inputs

| Input | How to confirm |
|-------|----------------|
| Developer-supplied Tor binary | `which tor` or set `LTOR_TOR_BINARY` to a local path (do not commit paths) |
| External CEF SDK | Configure `LTOR_CEF_ROOT` per `apps/desktop/cef/README.md` |
| Local alpha validation plan | `./scripts/run-local-alpha-runtime-validation.sh --manual-plan` |
| Distribution blockers understood | Review [private-alpha-distribution-blockers.md](private-alpha-distribution-blockers.md) |
| Final review notes understood | Review [private-alpha-final-review-notes.md](private-alpha-final-review-notes.md) |
| Leak checklist available | Review [private-alpha-network-leak-manual-validation.md](private-alpha-network-leak-manual-validation.md) |

Do **not** store secrets, Tor control passwords, or signing credentials in the repository.

## Developer-Supplied Tor Notes

- Tor is **developer-supplied** and **not bundled** by this repository.
- Normal CI and default runtime do **not** launch Tor, connect to Tor, query the Tor control port, or probe SOCKS.
- Live Tor testing is **manual and opt-in only** on a developer machine.
- See [tor-runtime.md](tor-runtime.md) for conservative Tor runtime documentation.
- Passing Tor planning diagnostics does **not** prove correct bootstrap on every machine.

## External CEF SDK Notes

- CEF SDK is **external** and **not bundled** by this repository.
- Normal CI and default runtime do **not** launch CEF or apply live CEF proxy settings.
- Local CEF testing requires a developer-installed SDK outside the repo.
- See `apps/desktop/cef/README.md` and `docs/cef-local-build.md`.
- Passing CEF scaffold checks does **not** prove live proxy enforcement in all local setups.

## Local Package Preparation Checklist

Before building or opening a local unsigned package:

1. Confirm all upstream CI-safe checks in **Required Upstream Checks** pass
2. Review [private-alpha-usage.md](private-alpha-usage.md)
3. Review [local-macos-alpha-package.md](local-macos-alpha-package.md)
4. Review [macos-packaging-scaffold.md](macos-packaging-scaffold.md)
5. Confirm `LTOR_TOR_BINARY` or `PATH` Tor is available if live Tor testing is planned
6. Confirm `LTOR_CEF_ROOT` is configured if local CEF testing is planned
7. Run `./scripts/check-local-macos-alpha-package.sh` (CI-safe)
8. Run `./scripts/check-local-alpha-runtime-validation.sh` (CI-safe)
9. Review build plan only first: `./scripts/build-local-macos-alpha-package.sh --plan`
10. Do **not** sign, notarize, upload, tag, or publish

## Local Validation Sequence

Recommended order for a first local private-alpha package validation attempt:

### Phase 1 — CI-safe documentation and scaffold checks

```sh
./scripts/ltor-prototype.sh check
./scripts/check-local-alpha-runtime-validation.sh
./scripts/check-local-macos-alpha-package.sh
```

### Phase 2 — Manual validation planning (no live tests from these commands)

```sh
./scripts/run-local-alpha-runtime-validation.sh --check-only
./scripts/run-local-alpha-runtime-validation.sh --manual-plan
```

### Phase 3 — Local package planning (manual/opt-in build)

```sh
./scripts/build-local-macos-alpha-package.sh --check-only
./scripts/build-local-macos-alpha-package.sh --plan
# Opt-in local build only when prerequisites are understood:
# ./scripts/build-local-macos-alpha-package.sh --build-app
```

### Phase 4 — Manual runtime validation (developer machine only)

Follow [local-alpha-runtime-validation.md](local-alpha-runtime-validation.md). Record pass/fail/not-run honestly.

### Phase 5 — Manual Tor, CEF, browsing, and leak review

Complete the manual sections below before treating any local package attempt as meaningful.

## Manual Tor Runtime Validation Notes

- Tor runtime validation is **manual and opt-in only**.
- Use existing Tor demo/planning scripts with explicit opt-in flags only.
- Do **not** assume Tor bootstrap succeeds on every machine.
- Do **not** query Tor control port from CI/default runtime.
- Do **not** probe SOCKS from CI/default runtime.
- Record observations; passing planning labels does not prove anonymity.

See [tor-runtime.md](tor-runtime.md) and [private-alpha-tor-runtime-safety-review.md](private-alpha-tor-runtime-safety-review.md).

## Manual CEF / Private-Alpha Package Notes

- Local unsigned `.app` workflows are documented in [local-macos-alpha-package.md](local-macos-alpha-package.md).
- CEF remains **external**; the package does not bundle the CEF SDK.
- macOS may warn when opening unsigned local apps — use right-click → Open if needed.
- Live CEF proxy apply remains gated; do **not** assume proxy enforcement is live by default.
- External browsing remains **gated and fail-closed** by default.

See [macos-private-alpha-tor-enabled-package.md](macos-private-alpha-tor-enabled-package.md) and [private-alpha-local-package-manual-validation.md](private-alpha-local-package-manual-validation.md).

## Manual Browsing Smoke-Test Notes

- Tor browsing smoke-test readiness is **manual label-only**.
- External browsing Tor-gated unlock remains blocked by default.
- Do **not** treat smoke-test readiness labels as permission for high-risk browsing.
- Record pass/fail/not-run per [private-alpha-tor-browsing-smoke-test.md](private-alpha-tor-browsing-smoke-test.md).

## Manual Leak-Review Notes

- Leak validation remains **manual/out-of-band**.
- No automated network/DNS/IP/WebRTC/leak tests exist in CI/default runtime.
- Complete the checklist in [private-alpha-network-leak-manual-validation.md](private-alpha-network-leak-manual-validation.md).
- Record results separately; leak review does **not** prove anonymity.

## Result Recording Template

Copy and fill in honestly. Use `pass`, `fail`, or `not-run` for each row.

```markdown
# Private-Alpha Local Package Validation Results

- Date:
- Maintainer:
- Machine/OS:
- Repo path:
- Tor binary source: developer-supplied (not bundled)
- CEF SDK source: external (not bundled)
- Public release decision: not ready

## Upstream CI-safe checks

| Check | Result (pass/fail/not-run) | Notes |
|-------|---------------------------|-------|
| private-alpha-tor-runtime-safety-review-check | | |
| macos-private-alpha-tor-enabled-package-check | | |
| private-alpha-local-package-manual-validation-check | | |
| private-alpha-usage-docs-check | | |
| private-alpha-release-readiness-review-check | | |
| private-alpha-distribution-blockers-check | | |
| private-alpha-final-review-notes-check | | |
| private-alpha-local-package-runbook-check | | |

## Local package attempt

| Step | Result (pass/fail/not-run) | Notes |
|------|---------------------------|-------|
| local-alpha-runtime-validation manual plan reviewed | | |
| build-local-macos-alpha-package --plan reviewed | | |
| local unsigned .app built (opt-in) | | |
| local .app opened on macOS | | |
| CEF launcher path exercised (manual) | | |
| Tor runtime exercised (manual/opt-in) | | |
| browsing smoke-test (manual) | | |
| leak manual validation (out-of-band) | | |

## Safety boundaries confirmed

| Boundary | Confirmed (yes/no) | Notes |
|----------|-------------------|-------|
| No signing/notarization performed | | |
| No GitHub release automation used | | |
| No Tor binary bundled | | |
| No CEF SDK bundled | | |
| No third-party binary downloads added | | |
| External browsing remained gated/fail-closed unless explicit manual opt-in | | |
| No clearnet fallback added | | |
| No proxy bypass added | | |

## Overall assessment

- Ready for wider distribution: no
- Public release remains not ready: yes
- Anonymity guaranteed: no
- Production ready: no
- Intended for high-risk browsing: no
- Follow-up actions:
```

Also see `docs/templates/local-alpha-runtime-validation-results.md` for the broader local alpha validation template.

## Stop Conditions / Fail-Closed Conditions

**Stop immediately** and do not proceed to wider use if any of the following occur:

- Any upstream CI-safe check fails
- Developer-supplied Tor is missing when live Tor testing is required
- External CEF SDK is missing when local CEF testing is required
- Unexpected clearnet routing or proxy bypass is observed during manual review
- External browsing unlock occurs without explicit manual opt-in and documented prerequisites
- Leak manual validation is incomplete but browsing is being considered meaningful
- Any temptation to sign, notarize, publish, or claim public release readiness arises
- Any wording drifts toward anonymity guarantees, production readiness, or high-risk browsing safety

Default posture remains **fail-closed**: when uncertain, record `not-run` or `fail` and stop.

## What This Runbook Does Not Authorize

This runbook does **not** authorize:

- public release or wide distribution
- signing, notarization, or trusted macOS distribution
- GitHub release automation or publishing
- bundling Tor binaries or CEF SDK files
- third-party binary downloads in CI/default runtime
- automated Tor launch in CI/default runtime
- automated CEF launch in CI/default runtime
- live CEF proxy apply by default
- external browsing unlock by default
- direct clearnet fallback
- proxy bypass for external traffic
- automated network/DNS/IP/WebRTC/leak tests
- claims of anonymity, production readiness, or high-risk browsing safety
- weakening existing CEF hardening scaffolds

## Public Release Remains Blocked

Public release remains **not ready**. Distribution blockers still apply. See:

- [private-alpha-distribution-blockers.md](private-alpha-distribution-blockers.md)
- [private-alpha-release-readiness-review.md](private-alpha-release-readiness-review.md)
- [private-alpha-final-review-notes.md](private-alpha-final-review-notes.md)

Passing this runbook's doc check does **not** change the public release decision. Record results in [private-alpha-local-package-validation-results.md](private-alpha-local-package-validation-results.md), first-run notes in [private-alpha-local-package-first-run-notes.md](private-alpha-local-package-first-run-notes.md), app confirmation in [private-alpha-local-app-confirmation.md](private-alpha-local-app-confirmation.md), manual run attempt notes in [private-alpha-manual-run-attempt.md](private-alpha-manual-run-attempt.md), manual run results in [private-alpha-manual-run-results.md](private-alpha-manual-run-results.md), local environment setup in [private-alpha-local-env-setup-guide.md](private-alpha-local-env-setup-guide.md), local environment validation in [private-alpha-local-env-validation-results.md](private-alpha-local-env-validation-results.md), local CEF environment wire-up in [private-alpha-local-cef-env-wire-up.md](private-alpha-local-cef-env-wire-up.md), local Tor environment wire-up in [private-alpha-local-tor-env-wire-up.md](private-alpha-local-tor-env-wire-up.md), local environment recheck in [private-alpha-local-env-recheck.md](private-alpha-local-env-recheck.md), local environment blocker-resolution plan in [private-alpha-local-env-blocker-resolution-plan.md](private-alpha-local-env-blocker-resolution-plan.md), and local environment blocker follow-up in [private-alpha-local-env-blocker-follow-up.md](private-alpha-local-env-blocker-follow-up.md), and local prerequisite install notes in [private-alpha-local-prereq-install-notes.md](private-alpha-local-prereq-install-notes.md), and local prerequisite blocked record in [private-alpha-local-prereq-blocked-record.md](private-alpha-local-prereq-blocked-record.md), and local prerequisite local setup guide in [private-alpha-local-prereq-local-setup-guide.md](private-alpha-local-prereq-local-setup-guide.md), and local prerequisite setup status record in [private-alpha-local-prereq-setup-status-record.md](private-alpha-local-prereq-setup-status-record.md), and local prerequisite manual action checklist in [private-alpha-local-prereq-manual-action-checklist.md](private-alpha-local-prereq-manual-action-checklist.md), and local prerequisite action status record in [private-alpha-local-prereq-action-status-record.md](private-alpha-local-prereq-action-status-record.md), and local prerequisite final blocked summary in [private-alpha-local-prereq-final-blocked-summary.md](private-alpha-local-prereq-final-blocked-summary.md), and local prerequisite recheck in [private-alpha-local-prereq-recheck.md](private-alpha-local-prereq-recheck.md), and local app-run retry record in [private-alpha-local-app-run-retry.md](private-alpha-local-app-run-retry.md).

## Next Recommended Branch

Likely next branch: `feature/private-alpha-local-package-validation-results`

The next branch may document recorded validation results from following this runbook. It must remain private-alpha only and must not claim public release readiness.

## CI-Safe Doc Check

```sh
./scripts/ltor-prototype.sh private-alpha-local-package-runbook-check
```

Validated by `./scripts/check-private-alpha-local-package-runbook.sh` (doc-check only; no Tor, CEF, network, signing, notarization, packaging, publishing, or release actions).
