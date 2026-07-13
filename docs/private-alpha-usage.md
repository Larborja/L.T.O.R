# L.T.O.R Private-Alpha Usage Guide

L.T.O.R is an **experimental Tor-first privacy browser prototype** in **private alpha**. This document provides **private-alpha usage guidance only** for developers and private-alpha testers who want to understand and use the current local/manual Tor-enabled prototype state safely.

**This is not a public release.** The app remains **experimental**. **Manual validation required**. It does not guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**. **Public release remains not ready.**

This branch adds **documentation and doc-checking only**. It does not add signing, notarization, GitHub release automation, bundled Tor binaries, bundled CEF SDK files, automated network tests, automated leak tests, or public release claims.

## Status: Private Alpha Only

| Aspect | Current state |
|--------|---------------|
| Release status | Private alpha only — **not a public release** |
| Runtime default | Inert; CI network-free and signing-free |
| Tor binary | Developer-supplied — **not bundled** |
| CEF SDK | External developer install — **not bundled** |
| Signing / notarization | **Not added** on this branch |
| GitHub release automation | **Not added** on this branch |
| External browsing | Gated and fail-closed by default |
| Clearnet fallback | Denied |
| Proxy bypass | Denied |
| Anonymity | **Not guaranteed** |
| Production readiness | **Not production ready** |
| High-risk browsing | **Not intended** |

Upstream checkpoints that must remain green before meaningful private-alpha use:

- [private-alpha-tor-runtime-safety-review.md](private-alpha-tor-runtime-safety-review.md)
- [macos-private-alpha-tor-enabled-package.md](macos-private-alpha-tor-enabled-package.md)
- [private-alpha-local-package-manual-validation.md](private-alpha-local-package-manual-validation.md)

## Prerequisites

Before attempting private-alpha usage on a developer machine:

| Requirement | Notes |
|-------------|-------|
| **Local repo checkout** | This repository cloned locally |
| **macOS developer machine** | Recommended for local `.app` workflows |
| **Developer-supplied Tor** | On `PATH` or via `LTOR_TOR_BINARY` — see [tor-runtime.md](tor-runtime.md) |
| **External CEF SDK** | Outside repo or via `LTOR_CEF_ROOT` — see `apps/desktop/cef/README.md` |
| **Manual validation mindset** | Record pass/fail/not-run; do not assume leak-free or anonymous behavior |
| **No bundled Tor** | Tor is never committed or bundled by repository workflows |
| **No bundled CEF SDK** | CEF SDK files are never committed; local install only |
| **No signing identity required** | Local unsigned workflows only on this branch |

Do **not** assume the prototype is safe for sensitive browsing, whistleblowing, evasion of state-level adversaries, or any high-risk activity.

## Local-Only Manual Validation Sequence

Run CI-safe checks first (no Tor, no CEF, no network):

```sh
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

Then follow the broader local alpha validation workflow:

```sh
./scripts/check-local-alpha-runtime-validation.sh
./scripts/run-local-alpha-runtime-validation.sh --manual-plan
```

See [local-alpha-runtime-validation.md](local-alpha-runtime-validation.md) for the full manual validation flow.

If building a local unsigned macOS package:

```sh
./scripts/check-local-macos-alpha-package.sh
./scripts/build-local-macos-alpha-package.sh --plan
# Opt-in local build only when prerequisites are understood:
# ./scripts/build-local-macos-alpha-package.sh --build-app
```

See [local-macos-alpha-package.md](local-macos-alpha-package.md).

Record results using [templates/local-alpha-runtime-validation-results.md](templates/local-alpha-runtime-validation-results.md).

## Developer-Supplied Tor Requirement

- Tor is **developer-supplied** and **not bundled** by the repository.
- Configure via `LTOR_TOR_BINARY` or ensure `tor` is on `PATH`.
- Live Tor spawn exists only behind strict manual private-alpha gates and explicit opt-in.
- CI and default runtime do **not** spawn or execute Tor.
- No SOCKS probing or control-port queries exist in CI/default runtime.
- Passing diagnostics checks does **not** prove Tor is running correctly on your machine.

Local Tor planning demos (do not spawn Tor by default):

```sh
./scripts/run-local-tor-demo.sh --check-only
./scripts/run-local-tor-demo.sh --plan
```

## External CEF SDK Requirement

- CEF SDK is **external** and **not bundled** by the repository.
- Configure via `LTOR_CEF_ROOT` or follow `apps/desktop/cef/README.md`.
- CI and default runtime do **not** launch CEF.
- Local CEF demos require an explicit local SDK install and opt-in commands.
- Passing doc checks does **not** prove CEF is installed or working on your machine.

Local CEF demos (developer machine only):

```sh
./scripts/run-local-cef-demo.sh --check-only
./scripts/run-local-cef-demo.sh --plan
```

## Running Existing Check Commands

Useful CI-safe prototype checks for private-alpha testers:

| Command | Purpose |
|---------|---------|
| `./scripts/ltor-prototype.sh private-alpha-usage-docs-check` | Validate this usage guide |
| `./scripts/ltor-prototype.sh private-alpha-release-readiness-review-check` | Release-readiness review checkpoint |
| `./scripts/ltor-prototype.sh private-alpha-distribution-blockers-check` | Distribution blockers checklist |
| `./scripts/ltor-prototype.sh private-alpha-final-review-notes-check` | Final private-alpha review notes |
| `./scripts/ltor-prototype.sh private-alpha-local-package-runbook-check` | Local private-alpha package runbook |
| `./scripts/ltor-prototype.sh private-alpha-local-package-validation-results-check` | Local package validation-results scaffold |
| `./scripts/ltor-prototype.sh private-alpha-local-package-first-run-notes-check` | Local package first-run notes scaffold |
| `./scripts/ltor-prototype.sh private-alpha-local-app-confirmation-check` | Local app confirmation checkpoint |
| `./scripts/ltor-prototype.sh private-alpha-manual-run-attempt-check` | Manual run attempt checkpoint |
| `./scripts/ltor-prototype.sh private-alpha-tor-runtime-safety-review-check` | Upstream safety review |
| `./scripts/ltor-prototype.sh macos-private-alpha-tor-enabled-package-check` | Package planning checkpoint |
| `./scripts/ltor-prototype.sh private-alpha-local-package-manual-validation-check` | Local package manual validation |
| `./scripts/ltor-prototype.sh private-alpha-network-leak-manual-validation-check` | Leak checklist scaffold |
| `./scripts/ltor-prototype.sh private-alpha-tor-browsing-smoke-test-check` | Browsing smoke-test readiness |
| `./scripts/ltor-prototype.sh cef-external-browsing-tor-gated-unlock-check` | External browsing unlock gate |
| `./scripts/check-cef-runtime-scaffold.sh` | CEF scaffold structure |
| `./scripts/check-local-alpha-runtime-validation.sh` | Local alpha validation docs |

These checks are **diagnostics/doc-check only**. They do not launch Tor, run CEF, make network requests, sign, notarize, package, or create releases.

## Manual Browsing Smoke-Test Notes

See [private-alpha-tor-browsing-smoke-test.md](private-alpha-tor-browsing-smoke-test.md).

- Smoke-test readiness is **manual/label-only** — not automated browsing validation.
- External browsing remains **gated and fail-closed** by default.
- Live browsing unlock requires upstream Tor readiness, CEF proxy-apply gate, and explicit private-alpha opt-in.
- Manual smoke testing does **not** prove anonymity, leak-free routing, or production readiness.
- Do not treat a passing smoke-test scaffold check as permission to browse sensitive sites.

## Manual Leak-Review Notes

See [private-alpha-network-leak-manual-validation.md](private-alpha-network-leak-manual-validation.md).

- Leak validation is **manual/out-of-band** — no automated DNS/IP/WebRTC/leak tests in CI or default runtime.
- DNS, proxy failure, and WebRTC warnings remain documented and must be reviewed manually.
- Record observations only; passing checklist scaffolds does **not** prove leak-free behavior.
- Manual leak review is required before treating any local package as meaningfully tested.

## Known Limitations

- Real CEF initialization and Chromium browser window creation remain incomplete unless validated locally with an external SDK.
- Real Tor process startup, bootstrap monitoring, and control-port integration remain gated/manual.
- Chromium proxy enforcement and no-clearnet-fallback enforcement remain scaffolded.
- Storage cleanup remains best-effort planning only.
- Fingerprint policy reduces some risk but does **not** guarantee anonymity.
- Local unsigned macOS packages may trigger macOS warnings — right-click → Open if needed.
- Passing any repository check or building a local package does **not** make the app production ready.

## Safety Boundaries

Private-alpha testers **may** manually:

- Run CI-safe check commands and read diagnostics output
- Review conservative documentation and record validation results
- Build local unsigned packages on their own machine when prerequisites are understood
- Run local CEF/Tor demos with explicit opt-in on a developer machine
- Observe gate behavior, proxy planning labels, and session diagnostics

Private-alpha testers **must not** assume:

- Anonymity, untraceability, or leak-free behavior
- Production readiness or high-risk browsing safety
- That external browsing is unlocked by default
- That clearnet fallback or proxy bypass is available
- That CI or default runtime validates live Tor/CEF/network behavior
- That bundled Tor or CEF SDK is provided by the repository
- That signing, notarization, or public release automation exists on this branch

## What Is Explicitly Not Guaranteed

- anonymity
- untraceability
- leak-free DNS, IP, or WebRTC behavior
- fingerprint-proofing
- secure deletion
- signed or notarized distribution
- App Store readiness
- safe use for high-risk browsing
- correct Tor bootstrap on every machine
- correct CEF proxy enforcement in all local setups

## What Is Not Included in This Branch

This usage-docs branch does **not** add:

- signing or notarization
- GitHub release automation
- bundled Tor binaries
- bundled CEF SDK files
- third-party binary downloads
- automated network/DNS/IP/WebRTC/leak tests
- live Tor launch in CI/default runtime
- live CEF runtime launch in CI/default runtime
- live CEF proxy apply by default
- external browsing unlock by default
- direct clearnet fallback
- proxy bypass rules
- public release claims

## Public Release Blockers

Public release remains **not ready**. Blockers include, but are not limited to:

- incomplete live CEF/Tor runtime integration and enforcement
- manual-only validation for leak risk, browsing smoke tests, and local package use
- no signing/notarization workflow on this branch
- no proven anonymity or leak-free guarantees
- external browsing still gated/fail-closed by default
- conservative alpha threat model and claim boundaries not yet satisfied for broad distribution

See also [private-alpha-release-prep.md](private-alpha-release-prep.md) for release-prep boundaries (still not a public release claim).

## Next Steps

Likely next branch: `feature/private-alpha-manual-run-results`

Before broader release consideration (still not public release):

1. Keep safety review, package planning, and local package manual validation green
2. Follow [private-alpha-local-package-runbook.md](private-alpha-local-package-runbook.md) for first local package validation
3. Record results in [private-alpha-local-package-validation-results.md](private-alpha-local-package-validation-results.md)
4. Record first-run notes in [private-alpha-local-package-first-run-notes.md](private-alpha-local-package-first-run-notes.md)
5. Review local app confirmation in [private-alpha-local-app-confirmation.md](private-alpha-local-app-confirmation.md)
6. Follow manual run attempt checklist in [private-alpha-manual-run-attempt.md](private-alpha-manual-run-attempt.md)
7. Complete and record out-of-band leak manual validation
8. Record local alpha runtime validation results
9. Review release-readiness blockers in [private-alpha-release-readiness-review.md](private-alpha-release-readiness-review.md)
10. Review distribution blockers in [private-alpha-distribution-blockers.md](private-alpha-distribution-blockers.md)
11. Review final private-alpha state in [private-alpha-final-review-notes.md](private-alpha-final-review-notes.md)
12. Revisit signing/notarization, release automation, and bundling only on future dedicated branches
13. Do not weaken CEF hardening scaffolds or default-deny behavior

## CI-Safe Doc Check

```sh
./scripts/ltor-prototype.sh private-alpha-usage-docs-check
```

Validated by `./scripts/check-private-alpha-usage-docs.sh` (doc-check only; no Tor, CEF, network, signing, notarization, packaging, or release actions).
