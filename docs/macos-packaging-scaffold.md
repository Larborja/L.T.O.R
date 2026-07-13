# L.T.O.R macOS Packaging Scaffold

L.T.O.R is a **Tor-first experimental privacy browser prototype**. This document describes a **macOS packaging scaffold only** — it prepares the shape of future `.app` bundle and DMG work without producing release artifacts.

**Claim boundaries:** This branch provides a packaging scaffold only. There is **no signed app**, **no notarized app**, **no DMG release**, and **no App Store-ready artifact**. There is **no bundled CEF SDK**, **no bundled Tor binary**, **no production readiness claim**, and **no anonymity guarantee**. Output is an **unsigned local scaffold** for manual validation only.

## Purpose

The macOS packaging scaffold:

- Documents the **target** `.app` bundle layout for future packaging work.
- Provides a **CI-safe checker** (`./scripts/check-macos-packaging-scaffold.sh`) that validates documentation and claim boundaries without requiring macOS, Xcode, CEF, or Tor.
- Provides a **local-only generator** (`./scripts/package-macos-scaffold.sh`) that creates placeholder files under `build/macos-scaffold/` — not a runnable or release-ready application.
- Links packaging expectations to the alpha threat model, release prep checklist, runtime leak validation plan, [macos-private-alpha-tor-enabled-package.md](macos-private-alpha-tor-enabled-package.md) (private-alpha Tor-enabled package planning checkpoint), [private-alpha-local-package-manual-validation.md](private-alpha-local-package-manual-validation.md) (private-alpha local package manual validation checkpoint), [private-alpha-usage.md](private-alpha-usage.md) (private-alpha usage guidance), and [private-alpha-release-readiness-review.md](private-alpha-release-readiness-review.md) (release-readiness review checkpoint), and [private-alpha-distribution-blockers.md](private-alpha-distribution-blockers.md) (distribution blockers checklist), and [private-alpha-final-review-notes.md](private-alpha-final-review-notes.md) (final private-alpha review notes), and [private-alpha-local-package-runbook.md](private-alpha-local-package-runbook.md) (local private-alpha package runbook), and [private-alpha-local-package-validation-results.md](private-alpha-local-package-validation-results.md) (local package validation-results scaffold), and [private-alpha-local-package-first-run-notes.md](private-alpha-local-package-first-run-notes.md) (local package first-run notes scaffold), and [private-alpha-local-app-confirmation.md](private-alpha-local-app-confirmation.md) (local app confirmation checkpoint), and [private-alpha-manual-run-attempt.md](private-alpha-manual-run-attempt.md) (manual run attempt checkpoint).

This scaffold does **not** replace manual runtime validation, signing research, or notarization work on a future packaging branch.

## Non-Goals

This scaffold explicitly does **not**:

- Produce a signed release or signed app bundle.
- Notarize any artifact (no notarized release).
- Create a DMG, `.pkg`, or GitHub Release upload.
- Ship an App Store-ready or production-ready application.
- Vendor or bundle the CEF SDK.
- Vendor or bundle Tor binaries.
- Claim untraceable, guaranteed anonymous, leak-free, fingerprint-proof, or secure deletion behavior.
- Claim production ready, battle-tested, or military-grade protection.
- Guarantee anonymity or prove leak-free routing.

## Packaging Boundaries

| Boundary | Status |
|----------|--------|
| CEF SDK vendored in repo | No — local developer install only |
| Tor binary vendored in repo | No — local developer install only |
| Secrets / signing identities in repo | No |
| Normal CI requires macOS / Xcode | No |
| Normal CI requires CEF / Tor | No |
| Live network calls in scaffold scripts | No |
| Real release artifacts in this branch | No |
| Generated scaffold under `build/` | Yes — gitignored, placeholder only |

Future packaging work belongs on a separate branch with signing/notarization research — not in this scaffold.

## Proposed App Bundle Layout

The following is a **target layout** for a future unsigned local build. It is **not** a shipped release artifact and is **not** created by normal CI.

```text
L.T.O.R.app/
  Contents/
    Info.plist                 # app metadata (future; unsigned)
    MacOS/
      ltor                       # main launcher binary (future; not in scaffold)
    Resources/
      start.html                 # Tor-gated start page (placeholder in scaffold)
      README-SCAFFOLD.txt        # visible placeholder notice
      cef/                       # (future) CEF Resources — not vendored here
        PLACEHOLDER-CEF.txt      # note: CEF SDK copied locally at build time
      tor/                       # (future) Tor integration notes — not bundled here
        PLACEHOLDER-TOR.txt      # note: Tor installed separately by user
```

Placeholder notes:

- **CEF resources** — when local CEF builds exist, `Contents/Resources/cef/` would reference externally installed SDK artifacts. The repository does not vendor CEF.
- **Tor integration** — Tor remains a separate local dependency; the app would connect via SOCKS. No Tor binary is bundled in this scaffold.

The local generator creates a subset of this tree with explicit placeholder text only.

## Local Prerequisites

For **documentation review** (CI-safe):

- No macOS, Xcode, CEF, or Tor required.

For **local scaffold generation** (`./scripts/package-macos-scaffold.sh`):

- POSIX shell and standard Unix utilities (`mkdir`, `cat`).
- Writable `build/macos-scaffold/` directory (created automatically).
- **Does not require** CEF SDK, Tor runtime, code signing identities, or notarization credentials by default.

For **future real packaging** (out of scope here):

- macOS build host, Xcode or clang toolchain, local CEF SDK, local Tor, signing/notarization research, manual validation per `docs/runtime-leak-validation.md`.

## Scaffold Commands

| Command | Purpose | CI-safe |
|---------|---------|---------|
| `./scripts/check-macos-packaging-scaffold.sh` | Validate doc, headings, references, safe wording | Yes |
| `./scripts/ltor-prototype.sh macos-packaging` | Same as checker (launcher alias) | Yes |
| `./scripts/package-macos-scaffold.sh` | Generate placeholder `build/macos-scaffold/L.T.O.R.app` | Local only |
| `./scripts/ltor-prototype.sh package-macos-scaffold` | Same as generator (launcher alias) | Local only |

The generator is **not** run as part of `./scripts/ltor-prototype.sh check`.

## Validation Expectations

Before treating any future macOS build as alpha-ready:

1. Review `docs/security-threat-model-alpha.md` — claim boundaries and mitigation map.
2. Review `docs/prototype-release-prep.md` — release artifact boundaries and safe release wording.
3. Review `docs/runtime-leak-validation.md` — manual runtime leak checks (Tor SOCKS, DNS, WebRTC, storage, permissions).
4. Review `docs/local-demo.md` — prototype launcher and dry-run expectations.
5. Review `apps/desktop/cef/README.md` — local CEF optional requirements.

Normal CI validates the **packaging scaffold documentation** only. Live routing, CEF enforcement, and Tor behavior require **manual validation required** on a local macOS host with separately installed CEF and Tor. Manual validation **does not guarantee anonymity** and **does not prove** leak-free behavior.

## Security and Privacy Wording

### Approved phrases

- experimental prototype
- packaging scaffold only
- unsigned local scaffold
- placeholder
- manual validation required
- does not guarantee anonymity
- does not claim leak-free behavior
- does not claim fingerprint-proofing
- does not provide secure deletion
- not production ready
- not signed
- not notarized
- not App Store ready
- local-only packaging placeholder

### Rejected standalone claims (listed as boundaries only)

Do not use as positive product claims:

- untraceable
- guaranteed anonymous
- leak-free
- fingerprint-proof
- secure deletion
- production ready
- battle-tested
- military-grade
- signed release
- notarized (as a positive claim)
- App Store ready

Example boundary: *“This output is not signed and not notarized.”*

## Known Limitations

- **Scaffold output is not executable** — placeholder files only; no real `ltor` binary is produced.
- **CEF runtime enforcement is incomplete** — see `docs/runtime-integration.md`.
- **Tor routing requires local validation** — proxy scaffold does not prove live SOCKS routing.
- **No DMG or installer** — future packaging branch only.
- **No signing or notarization** — no release credentials in the repository.
- **Platform variance** — local macOS versions and developer setups may differ.
- **Not intended for high-risk browsing** — experimental prototype only.

## Future Packaging Work

Planned on separate branches (not this scaffold):

- `feature/open-source-governance-docs` — contributing guide, disclosure process, issue templates.
- `feature/alpha-hardening-checklist` — ties packaging, signing research, and manual validation.
- Real `.app` build with compiled launcher and linked CEF (local SDK, not vendored).
- DMG creation and optional signing/notarization research (no credentials in repo).
- Reproducible macOS build instructions and release checklist updates.
- Automated packaging checks where safe — never requiring CEF/Tor in normal CI.

## Related Documents

- `docs/prototype-release-prep.md` — alpha release-readiness and artifact boundaries
- `docs/security-threat-model-alpha.md` — threat model and claim boundaries
- `docs/runtime-leak-validation.md` — manual runtime validation plan
- `docs/local-demo.md` — prototype launcher
- `apps/desktop/cef/README.md` — local CEF optional setup
- `docs/open-source-governance.md` — contribution and vendoring boundaries
- `docs/alpha-hardening-checklist.md` — final serious-alpha docs/scaffold checklist
- `docs/local-alpha-runtime-validation.md` — local alpha runtime validation workflow
- `docs/local-macos-alpha-package.md` — local unsigned macOS alpha package workflow
- `docs/private-alpha-release-prep.md` — private alpha GitHub Release prep

## Checker

CI-safe validation: `./scripts/check-macos-packaging-scaffold.sh`
