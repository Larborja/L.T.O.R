# L.T.O.R Prototype Release Prep

L.T.O.R is a **Tor-first experimental privacy browser prototype**. It is designed to reduce common traceability and fingerprinting risks through policy scaffolds, local dry-run checks, and planned runtime controls.

**Claim boundaries:** L.T.O.R does not guarantee anonymity. It does not claim leak-free behavior. It does not claim fingerprint-proofing. It does not provide secure deletion. It is not production ready. It is not intended for high-risk browsing.

This document defines alpha release-readiness criteria, artifact boundaries, validation expectations, and safe release wording **before** packaging work begins. It does not create release binaries, tags, or published artifacts.

## Alpha Release Readiness Criteria

An alpha documentation/release-prep milestone is ready when:

- **CI-safe checks pass** — `cargo fmt`, `cargo test --workspace`, and repository check scripts complete without requiring CEF, Tor, or live network access.
- **README and docs clearly mark prototype/experimental status** — no production-readiness language.
- **Threat model is reviewed** — `docs/security-threat-model-alpha.md` is current and passes `./scripts/check-security-threat-model.sh`.
- **Runtime leak validation plan is reviewed** — `docs/runtime-leak-validation.md` and `./scripts/run-runtime-leak-validation.sh --check-only` are current.
- **CEF/Tor local runtime requirements are disclosed** — developers understand CEF SDK and Tor are installed separately, not vendored.
- **No prohibited privacy/security claims are present** — release notes and docs avoid untraceable, guaranteed anonymous, leak-free, fingerprint-proof, secure deletion, production ready, battle-tested, and military-grade standalone claims.
- **Manual runtime validation remains separate from normal CI** — live leak checks are documented manual/future work only.
- **Known limitations and residual risks are listed** — incomplete CEF enforcement, best-effort cleanup, platform variance.
- **Release notes use safe wording** — experimental prototype language with explicit non-goals.

Meeting these criteria prepares the repository for a future packaging branch. It does **not** mean the browser is ready for public high-risk use.

## Release Artifact Boundaries

This prototype release-prep branch explicitly excludes:

- **No vendored CEF SDK** — Chromium Embedded Framework must be obtained separately by developers.
- **No vendored Tor binaries** — Tor must be installed separately by the user or developer.
- **No secrets or tokens** — no API keys, credentials, or signing material in the repository.
- **No live external calls in normal CI** — automated checks remain offline/static.
- **No packaged binaries in this branch** — no `.dmg`, `.app`, installer, or GitHub Release artifacts here.
- **No production readiness claims** — documentation must state *not production ready*.
- **No claim that release artifacts are audited** — there is no audited alpha release yet.
- **No claim that runtime leak validation proves anonymity** — manual validation improves visibility only.

Future packaging work belongs on a separate branch with its own checklist and signing/notarization research.

## Pre-Release Checklist

Before tagging or publishing any future alpha artifact:

- [ ] Branch is clean before tag/release (no accidental secrets or debug artifacts).
- [ ] `cargo fmt --all --check` passes.
- [ ] `cargo test --workspace` passes.
- [ ] `./scripts/check-rust.sh` and related script checks pass.
- [ ] `./scripts/ltor-prototype.sh check` passes (CI-safe dry-runs).
- [ ] `./scripts/check-security-threat-model.sh` passes.
- [ ] `./scripts/check-prototype-release-prep.sh` passes.
- [ ] Threat model reviewed (`docs/security-threat-model-alpha.md`).
- [ ] Runtime leak validation plan reviewed (`docs/runtime-leak-validation.md`).
- [ ] README links are current (demos, docs, claim boundaries).
- [ ] Known local dependency gaps listed (CEF SDK path, Tor binary, platform notes).
- [ ] Local CEF/Tor requirement notes updated in `docs/dev-environment.md` and CEF README.
- [ ] Release notes contain safe wording (see below).
- [ ] No prohibited standalone claims in release copy.

## Validation Expectations

Normal CI and `./scripts/ltor-prototype.sh check` remain **static and offline-safe**. They validate policy scaffolds, integration reports, claim boundaries, and documentation — not live browser routing.

Reference documents for release review:

| Area | Document |
|------|----------|
| Threat model and claim boundaries | `docs/security-threat-model-alpha.md` |
| Leak validation checklist | `docs/runtime-leak-validation.md` |
| Cross-component integration | `docs/runtime-integration.md` |
| Tor SOCKS proxy scaffold | `docs/tor-proxy-settings.md` |
| Fingerprint preferences | `docs/fingerprint-runtime-preferences.md` |
| Storage isolation | `docs/storage-isolation.md` |

Expectations:

- **Normal CI** exercises Rust tests and CI-safe shell checks only.
- **Live runtime leak checks** are manual or future opt-in work — not part of default CI.
- **CEF SDK and Tor** are local developer dependencies, not vendored in the repository.
- **Manual validation does not prove anonymity** — it documents behavior visibility for developers with local installs.

## Known Limitations

Alpha prototype limitations that must appear in release communication:

- **CEF runtime enforcement is incomplete** — navigation, download, permission, and protocol gates are scaffolded; live CEF callbacks are not fully wired.
- **Tor routing requires local validation** — SOCKS proxy planning does not prove live routing.
- **No packaged app yet** — this branch prepares documentation only.
- **No audited alpha release yet** — no third-party security audit is claimed.
- **Storage cleanup is best-effort only** — not secure deletion.
- **Fingerprint reduction is not complete protection** — preferences reduce fingerprinting surface only.
- **Local platform behavior may vary** — macOS, Linux, and Windows dev setups differ.
- **Not ready for high-risk browsing** — journalists, activists, and other high-risk users should not rely on this prototype.

## Safe Release Wording

### Approved phrases

Use these in README, release notes, and public copy:

- experimental prototype
- Tor-first routing scaffold
- manual validation required
- does not guarantee anonymity
- does not claim leak-free behavior
- does not claim fingerprint-proofing
- does not provide secure deletion
- best-effort cleanup
- not production ready
- not intended for high-risk browsing

### Prohibited standalone claims

Do **not** use these as positive product claims (listing them here as rejected examples is allowed):

- untraceable
- guaranteed anonymous
- leak-free
- fingerprint-proof
- secure deletion
- production ready
- battle-tested
- military-grade

Example of acceptable boundary wording: *“L.T.O.R is not production ready and does not guarantee anonymity.”*

Example of unacceptable wording: *“L.T.O.R is a leak-free browser.”*

## Sample Alpha Release Notes

Below is a safe sample release note for a future alpha tag. Adjust version numbers when packaging work exists.

```markdown
# L.T.O.R Alpha (experimental prototype)

This release is an **experimental prototype** of a Tor-first privacy browser scaffold.
It includes policy modules, CI-safe local demo checks, and runtime planning documentation.

## What is included

- Rust policy crates and native bridge scaffolds
- CI-safe prototype launcher (`./scripts/ltor-prototype.sh`)
- Runtime integration, storage isolation, fingerprint preference, and leak validation plans
- Alpha security threat model and release-prep checklist

## What is not included

- CEF SDK (not vendored)
- Tor binaries (not vendored)
- Packaged application binaries
- Guaranteed anonymity or leak-free behavior claims

## Requirements for local runtime work

- CEF SDK installed separately (optional, local-only)
- Tor installed separately (optional, local-only)
- **Manual validation required** before treating any local build as alpha-ready

## Privacy boundaries

L.T.O.R **does not guarantee anonymity**, **does not claim leak-free behavior**,
**does not claim fingerprint-proofing**, and **does not provide secure deletion**.
It is **not production ready** and is **not intended for high-risk browsing**.

## Known limitations

See `docs/prototype-release-prep.md`, `docs/security-threat-model-alpha.md`,
and `docs/runtime-leak-validation.md` for residual risks and validation expectations.
```

## Future Release Hardening

Planned work after this documentation milestone:

- **Packaging branch** — separate from prototype release prep; produces platform artifacts.
- **macOS packaging scaffold** — `.app` / `.dmg` research without overclaiming readiness.
- **Release artifact signing and notarization research** — later; no keys in repository.
- **Open-source governance docs** — contributing guide, code of conduct, issue templates.
- **Security disclosure process** — coordinated vulnerability reporting.
- **Automated runtime leak validation where safe** — explicit opt-in only; never in normal CI.
- **Alpha hardening checklist** — final serious-alpha docs/scaffold consolidation (`docs/alpha-hardening-checklist.md`).

## Related Documents

- `docs/security-threat-model-alpha.md` — alpha threat model and mitigation map
- `docs/runtime-leak-validation.md` — CI-safe leak validation and manual plan
- `docs/runtime-integration.md` — cross-component integration summary
- `docs/prototype-roadmap.md` — milestone tracking
- `docs/local-demo.md` — prototype launcher and dry-runs
- `docs/dev-environment.md` — developer setup and script index
- `docs/macos-packaging-scaffold.md` — unsigned macOS packaging placeholder (future `.app` / DMG work)
- `docs/open-source-governance.md` — contribution, conduct, and security disclosure governance
- `docs/alpha-hardening-checklist.md` — final serious-alpha docs/scaffold consolidation checklist
- `docs/local-alpha-runtime-validation.md` — local alpha runtime validation workflow
- `docs/local-macos-alpha-package.md` — local unsigned macOS alpha package
- `docs/private-alpha-release-prep.md` — private alpha GitHub Release prep

## Checker

CI-safe validation: `./scripts/check-prototype-release-prep.sh`
