# L.T.O.R Private-Alpha Release-Readiness Review

L.T.O.R is an **experimental Tor-first privacy browser prototype** in **private alpha**. This document provides a **private-alpha release-readiness review only** — a conservative checkpoint asking whether the project is ready for any broader distribution after the current private-alpha documentation and validation chain.

**This is not a public release.** **Public release remains not ready** by default. The app remains **experimental**. **Manual validation required**. It does not guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

This branch adds **review documentation and doc-checking only**. It does not create a public release, add signing, add notarization, add GitHub release automation, bundle Tor binaries, bundle CEF SDK files, add third-party binary downloads, add automated network tests, or make public release claims.

## Status: Private-Alpha Review Only

| Aspect | Review finding |
|--------|----------------|
| Review type | Private-alpha release-readiness review — **not public release** |
| Public release decision | **Not ready** (default; remains unless every required manual gate is explicitly satisfied) |
| Runtime default | Inert; CI network-free and signing-free |
| Tor binary | Developer-supplied — **not bundled** |
| CEF SDK | External developer install — **not bundled** |
| Signing / notarization | **Not added** on this branch |
| GitHub release automation | **Not added** on this branch |
| Third-party binary downloads | **Not added** |
| External browsing | Gated and fail-closed by default |
| Clearnet fallback | Denied |
| Proxy bypass | Denied |
| Anonymity | **Not guaranteed** |
| Production readiness | **Not production ready** |
| High-risk browsing | **Not intended** |

## Current Completed Private-Alpha Chain

The following private-alpha scaffolds and documentation exist and should remain green/conservative before any broader release consideration:

| Layer | Document / check | Role |
|-------|------------------|------|
| Tor runtime safety review | [private-alpha-tor-runtime-safety-review.md](private-alpha-tor-runtime-safety-review.md) | Diagnostics/check-only upstream safety chain review |
| macOS package planning | [macos-private-alpha-tor-enabled-package.md](macos-private-alpha-tor-enabled-package.md) | Diagnostics/check-only packaging readiness |
| Local package manual validation | [private-alpha-local-package-manual-validation.md](private-alpha-local-package-manual-validation.md) | Diagnostics/check-only local package validation readiness |
| Usage documentation | [private-alpha-usage.md](private-alpha-usage.md) | Developer/tester usage guidance |
| Network leak manual validation | [private-alpha-network-leak-manual-validation.md](private-alpha-network-leak-manual-validation.md) | Manual/out-of-band leak checklist |
| Tor browsing smoke test | [private-alpha-tor-browsing-smoke-test.md](private-alpha-tor-browsing-smoke-test.md) | Manual label-only browsing readiness |
| Local alpha runtime validation | [local-alpha-runtime-validation.md](local-alpha-runtime-validation.md) | Structured local manual validation workflow |
| Local macOS alpha package | [local-macos-alpha-package.md](local-macos-alpha-package.md) | Local unsigned `.app` workflow |
| macOS packaging scaffold | [macos-packaging-scaffold.md](macos-packaging-scaffold.md) | Unsigned scaffold documentation |

CI-safe review checks (no Tor, no CEF, no network):

```sh
./scripts/ltor-prototype.sh private-alpha-tor-runtime-safety-review-check
./scripts/ltor-prototype.sh macos-private-alpha-tor-enabled-package-check
./scripts/ltor-prototype.sh private-alpha-local-package-manual-validation-check
./scripts/ltor-prototype.sh private-alpha-usage-docs-check
./scripts/ltor-prototype.sh private-alpha-release-readiness-review-check
./scripts/ltor-prototype.sh private-alpha-distribution-blockers-check
```

Passing scaffold/doc checks means the **documentation and diagnostics chain is present and conservative**. It does **not** mean the project is ready for public release.

## Required Manual Validation Before Any Wider Distribution

Before any broader distribution — still not public release — a maintainer must explicitly satisfy:

1. **Safety review green** — upstream Tor runtime chain remains manual, fail-closed, and conservative
2. **Package planning green** — macOS private-alpha Tor-enabled package planning remains conservative
3. **Local package manual validation green** — local package validation scaffold remains conservative
4. **Usage docs reviewed** — [private-alpha-usage.md](private-alpha-usage.md) read and understood by testers
5. **Leak manual validation completed out-of-band** — [private-alpha-network-leak-manual-validation.md](private-alpha-network-leak-manual-validation.md); no automated DNS/IP/WebRTC/leak tests substitute for this
6. **Local alpha runtime validation recorded** — results template completed honestly with pass/fail/not-run
7. **Developer-supplied Tor present** where live Tor testing is attempted — Tor is not bundled
8. **External CEF SDK present** where local CEF testing is attempted — CEF SDK is not bundled
9. **No assumption of anonymity, leak-free behavior, or production readiness**

Until all of the above are explicitly satisfied and recorded, **public release remains not ready**.

## Release Blockers

Public and broader release remain blocked by default:

- incomplete live CEF/Tor runtime integration and enforcement
- external browsing still gated/fail-closed by default
- no proven anonymity or leak-free guarantees
- manual-only validation for leak risk, browsing smoke tests, and local package use
- no signing/notarization workflow on this branch
- no GitHub release automation on this branch
- conservative alpha threat model and claim boundaries not satisfied for broad distribution
- real navigation, proxy enforcement, and storage cleanup remain incomplete or best-effort only

## Packaging Blockers

- Tor binary is developer-supplied and **not bundled**
- CEF SDK is external and **not bundled**
- no third-party binary downloads added on this branch
- local unsigned macOS workflows exist but do not constitute a public release artifact
- signing, notarization, DMG/public App Store packaging not added
- packaging execution is not performed by this review branch

## Security and Privacy Blockers

- does not guarantee anonymity
- does not prove untraceability or leak-free DNS/IP/WebRTC behavior
- not production ready
- not intended for high-risk browsing
- direct clearnet fallback denied — but live enforcement remains scaffolded
- proxy bypass denied — but live enforcement remains scaffolded
- CEF hardening remains default-deny — live runtime enforcement still incomplete without local SDK validation
- automated network/DNS/IP/WebRTC/leak tests do not exist in CI or default runtime

## Documentation Blockers

- usage docs exist but must be reviewed by each tester
- leak validation remains manual/out-of-band
- local validation results must be recorded manually
- release-prep docs ([private-alpha-release-prep.md](private-alpha-release-prep.md)) describe manual private upload only — not public release automation
- this review does not itself authorize any release

## What Is Explicitly Not Included

This release-readiness review branch does **not**:

- create a public release
- add signing or notarization
- add GitHub release automation
- bundle Tor binaries
- bundle CEF SDK files
- add third-party binary downloads
- add automated network/DNS/IP/WebRTC/leak tests
- launch Tor in CI/default runtime
- launch CEF runtime in CI/default runtime
- apply live CEF proxy settings by default
- unlock external browsing by default
- add direct clearnet fallback
- add proxy bypass rules
- weaken existing CEF hardening scaffolds
- claim production readiness or high-risk browsing safety

## Non-Goals and Non-Guarantees

- anonymity
- untraceability
- leak-free routing
- fingerprint-proofing
- secure deletion
- signed or notarized distribution
- App Store readiness
- safe use for high-risk browsing
- correct Tor bootstrap on every machine
- correct CEF proxy enforcement in all local setups

## Public Release Decision: Not Ready

**Default decision: public release remains not ready.**

A broader release should not be considered until:

- every required manual validation gate above is explicitly satisfied and recorded
- future dedicated branches address signing, notarization, packaging execution, and release automation only if appropriate
- claim boundaries in [security-threat-model-alpha.md](security-threat-model-alpha.md) and [prototype-release-prep.md](prototype-release-prep.md) are revisited honestly

This review branch does **not** change the default decision to ready.

## Next Recommended Steps

Likely next branch: `feature/private-alpha-manual-run-results`

Recommended maintainer actions (still private alpha):

1. Keep all upstream private-alpha checks green
2. Follow [private-alpha-local-package-runbook.md](private-alpha-local-package-runbook.md) for first local package validation
3. Record results in [private-alpha-local-package-validation-results.md](private-alpha-local-package-validation-results.md)
4. Record first-run notes in [private-alpha-local-package-first-run-notes.md](private-alpha-local-package-first-run-notes.md)
5. Review local app confirmation in [private-alpha-local-app-confirmation.md](private-alpha-local-app-confirmation.md)
6. Follow manual run attempt checklist in [private-alpha-manual-run-attempt.md](private-alpha-manual-run-attempt.md)
7. Complete and record out-of-band leak manual validation
8. Record local alpha runtime validation results
9. Review final private-alpha state in [private-alpha-final-review-notes.md](private-alpha-final-review-notes.md)
10. Do not treat passing doc checks as permission for public release

## CI-Safe Doc Check

```sh
./scripts/ltor-prototype.sh private-alpha-release-readiness-review-check
./scripts/ltor-prototype.sh private-alpha-distribution-blockers-check
./scripts/ltor-prototype.sh private-alpha-final-review-notes-check
./scripts/ltor-prototype.sh private-alpha-local-package-runbook-check
./scripts/ltor-prototype.sh private-alpha-local-package-validation-results-check
./scripts/ltor-prototype.sh private-alpha-local-package-first-run-notes-check
./scripts/ltor-prototype.sh private-alpha-local-app-confirmation-check
./scripts/ltor-prototype.sh private-alpha-manual-run-attempt-check
```

Validated by `./scripts/check-private-alpha-release-readiness-review.sh` (doc-check only; no Tor, CEF, network, signing, notarization, packaging, publishing, or release actions).

Downstream checklist: [private-alpha-distribution-blockers.md](private-alpha-distribution-blockers.md).

Final notes: [private-alpha-final-review-notes.md](private-alpha-final-review-notes.md).

Local runbook: [private-alpha-local-package-runbook.md](private-alpha-local-package-runbook.md).

Validation results: [private-alpha-local-package-validation-results.md](private-alpha-local-package-validation-results.md).

First-run notes: [private-alpha-local-package-first-run-notes.md](private-alpha-local-package-first-run-notes.md).

Local app confirmation: [private-alpha-local-app-confirmation.md](private-alpha-local-app-confirmation.md).

Manual run attempt: [private-alpha-manual-run-attempt.md](private-alpha-manual-run-attempt.md).
