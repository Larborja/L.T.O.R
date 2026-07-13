# L.T.O.R Private-Alpha Distribution Blockers

L.T.O.R is an **experimental Tor-first privacy browser prototype** in **private alpha**. This document is a **private-alpha distribution blockers checklist only** — it clearly lists what still blocks wider distribution or public release after the [private-alpha release-readiness review](private-alpha-release-readiness-review.md).

**This is not a public release.** **Public release remains blocked / not ready.** The app remains **experimental**. **Manual validation required**. It does not guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

This branch adds **checklist documentation and doc-checking only**. It does not create a public release, add signing, add notarization, add GitHub release automation, bundle Tor binaries, bundle CEF SDK files, add third-party binary downloads, add automated network tests, or make public release claims.

## Status: Private Alpha Only

| Aspect | Blocker status |
|--------|----------------|
| Distribution scope | Private alpha only — **not public release** |
| Public release decision | **Blocked / not ready** |
| Runtime default | Inert; CI network-free and signing-free |
| Tor binary | Developer-supplied — **not bundled** |
| CEF SDK | External developer install — **not bundled** |
| Signing / notarization | **Not added** — blocks macOS trust for wide distribution |
| GitHub release automation | **Not added** |
| Third-party binary downloads | **Not added** |
| External browsing | Gated and fail-closed by default |
| Clearnet fallback | Denied |
| Proxy bypass | Denied |
| Anonymity | **Not guaranteed** |
| Production readiness | **Not production ready** |
| High-risk browsing | **Not intended** |

## Public Release Decision: Blocked / Not Ready

**Default decision: public release remains blocked / not ready.**

This checklist does not change that decision. Wider distribution should not be reconsidered until the conditions at the end of this document are explicitly satisfied and recorded.

Upstream review: [private-alpha-release-readiness-review.md](private-alpha-release-readiness-review.md) (must remain conservative).

## Distribution Blockers

- public release remains blocked / not ready
- project remains experimental private alpha only
- no proven anonymity, traffic unlinkability, or leak-free guarantees
- external browsing still gated/fail-closed by default
- live CEF/Tor runtime integration and enforcement remain incomplete
- manual validation required for every meaningful private-alpha use case
- no automated substitute for out-of-band leak manual validation
- conservative alpha threat model not satisfied for broad distribution
- passing doc/scaffold checks does not authorize distribution

## Packaging Blockers

- Tor binary is developer-supplied and **not bundled**
- CEF SDK is external and **not bundled**
- no third-party binary downloads added on this branch
- local unsigned macOS workflows exist but do not constitute a public release artifact
- signing and notarization **not added** — blocks trusted macOS distribution
- packaging execution is not performed by this checklist branch
- DMG, App Store, or wide unsigned handoff without manual validation remains inappropriate

See: [macos-packaging-scaffold.md](macos-packaging-scaffold.md), [local-macos-alpha-package.md](local-macos-alpha-package.md), [macos-private-alpha-tor-enabled-package.md](macos-private-alpha-tor-enabled-package.md).

## Security and Privacy Blockers

- does not guarantee anonymity
- does not prove traffic unlinkability or leak-free DNS/IP/WebRTC behavior
- not production ready
- not intended for high-risk browsing
- direct clearnet fallback denied — live enforcement still scaffolded
- proxy bypass denied — live enforcement still scaffolded
- CEF hardening remains default-deny — live runtime enforcement incomplete without local SDK validation
- automated network/DNS/IP/WebRTC/leak tests do not exist in CI or default runtime
- live Tor bootstrap readiness is diagnostic/opt-in only
- live shutdown cleanup remains placeholder/manual-only

See: [private-alpha-tor-runtime-safety-review.md](private-alpha-tor-runtime-safety-review.md), [private-alpha-network-leak-manual-validation.md](private-alpha-network-leak-manual-validation.md).

## Validation Blockers

The following must remain green/conservative; passing scaffold checks alone is insufficient:

| Gate | Document / check | Blocker if missing or not green |
|------|------------------|--------------------------------|
| Safety review | [private-alpha-tor-runtime-safety-review.md](private-alpha-tor-runtime-safety-review.md) | Upstream Tor chain not conservative |
| Package planning | [macos-private-alpha-tor-enabled-package.md](macos-private-alpha-tor-enabled-package.md) | Packaging readiness not documented |
| Local package manual validation | [private-alpha-local-package-manual-validation.md](private-alpha-local-package-manual-validation.md) | Local package validation not ready |
| Release-readiness review | [private-alpha-release-readiness-review.md](private-alpha-release-readiness-review.md) | Release readiness not reviewed |
| Usage docs reviewed | [private-alpha-usage.md](private-alpha-usage.md) | Testers lack usage guidance |
| Leak manual validation | [private-alpha-network-leak-manual-validation.md](private-alpha-network-leak-manual-validation.md) | Leak risk not reviewed out-of-band |
| Browsing smoke test | [private-alpha-tor-browsing-smoke-test.md](private-alpha-tor-browsing-smoke-test.md) | Browsing readiness manual-only |
| Local alpha runtime validation | [local-alpha-runtime-validation.md](local-alpha-runtime-validation.md) | No recorded local validation results |

CI-safe checks (no Tor, no CEF, no network):

```sh
./scripts/ltor-prototype.sh private-alpha-tor-runtime-safety-review-check
./scripts/ltor-prototype.sh macos-private-alpha-tor-enabled-package-check
./scripts/ltor-prototype.sh private-alpha-local-package-manual-validation-check
./scripts/ltor-prototype.sh private-alpha-usage-docs-check
./scripts/ltor-prototype.sh private-alpha-release-readiness-review-check
./scripts/ltor-prototype.sh private-alpha-distribution-blockers-check
./scripts/ltor-prototype.sh private-alpha-final-review-notes-check
```

## Documentation Blockers

- usage docs must be reviewed by each tester — existence alone is insufficient
- leak validation remains manual/out-of-band
- local validation results must be recorded manually
- release-prep docs describe manual private upload only — not public release automation
- this checklist does not itself authorize any release
- distribution blockers must be revisited after major runtime or packaging changes

## macOS Trust and Signing Blockers

- no code signing added on this branch
- no notarization added on this branch
- unsigned local `.app` workflows may trigger macOS warnings
- wide macOS distribution without signing/notarization research remains blocked
- Keychain integration not used; no signing identity handling in repo

## Third-Party Binary and Bundling Blockers

- Tor binary is **not bundled** — developer-supplied only
- CEF SDK is **not bundled** — external install only
- no third-party binary downloads added in CI or default runtime
- no vendored CEF SDK or Tor binaries in repository workflows
- standalone artifact staging remains opt-in and local-only where documented

## Manual Validation Requirements

Before any wider distribution consideration — still not public release:

1. Safety review must be green (`private-alpha-tor-runtime-safety-review-check`)
2. Release-readiness review must remain conservative (`private-alpha-release-readiness-review-check`)
3. Local package manual validation must be green (`private-alpha-local-package-manual-validation-check`)
4. Usage docs must be reviewed (`private-alpha-usage-docs-check` + human review)
5. Leak manual validation completed out-of-band and recorded
6. Local alpha runtime validation results recorded honestly
7. Developer-supplied Tor present where live Tor testing is attempted
8. External CEF SDK present where local CEF testing is attempted
9. No assumption of anonymity, leak-free behavior, or production readiness

## What Is Explicitly Not Included

This distribution blockers branch does **not**:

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
- traffic unlinkability
- leak-free routing
- fingerprint-proofing
- secure deletion
- signed or notarized distribution
- App Store readiness
- safe use for high-risk browsing
- correct Tor bootstrap on every machine
- correct CEF proxy enforcement in all local setups

## Conditions Before Reconsidering Wider Distribution

Wider distribution — still not public release — may be reconsidered only when:

- every manual validation gate above is explicitly satisfied and recorded
- release-readiness review remains conservative and blockers are re-evaluated
- future dedicated branches address signing, notarization, packaging execution, and release automation only if appropriate
- claim boundaries in [security-threat-model-alpha.md](security-threat-model-alpha.md) and [prototype-release-prep.md](prototype-release-prep.md) are revisited honestly
- no CEF hardening scaffold is weakened

Until then, **public release remains blocked / not ready**.

## Next Recommended Steps

Likely next branch: `feature/private-alpha-manual-run-results`

See also [private-alpha-final-review-notes.md](private-alpha-final-review-notes.md) for the final private-alpha checkpoint, [private-alpha-local-package-runbook.md](private-alpha-local-package-runbook.md) for the practical local package validation runbook, [private-alpha-local-package-validation-results.md](private-alpha-local-package-validation-results.md) for the validation-results scaffold, [private-alpha-local-package-first-run-notes.md](private-alpha-local-package-first-run-notes.md) for first-run notes, [private-alpha-local-app-confirmation.md](private-alpha-local-app-confirmation.md) for local app confirmation, and [private-alpha-manual-run-attempt.md](private-alpha-manual-run-attempt.md) for manual run attempt.

Recommended maintainer actions (still private alpha):

1. Keep all upstream private-alpha checks green
2. Complete and record out-of-band leak manual validation
3. Record local alpha runtime validation results
4. Revisit this checklist after major runtime or packaging changes
5. Do not treat passing doc checks as permission for public release

## CI-Safe Doc Check

```sh
./scripts/ltor-prototype.sh private-alpha-distribution-blockers-check
./scripts/ltor-prototype.sh private-alpha-final-review-notes-check
./scripts/ltor-prototype.sh private-alpha-local-package-runbook-check
./scripts/ltor-prototype.sh private-alpha-local-package-validation-results-check
./scripts/ltor-prototype.sh private-alpha-local-package-first-run-notes-check
./scripts/ltor-prototype.sh private-alpha-local-app-confirmation-check
./scripts/ltor-prototype.sh private-alpha-manual-run-attempt-check
```

Validated by `./scripts/check-private-alpha-distribution-blockers.sh` (doc-check only; no Tor, CEF, network, signing, notarization, packaging, publishing, or release actions).
