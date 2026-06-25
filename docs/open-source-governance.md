# L.T.O.R Open-Source Governance

L.T.O.R is a **Tor-first experimental privacy browser prototype**. This document describes how the project expects contributors, maintainers, and security reporters to collaborate responsibly while preserving strict claim boundaries.

**Claim boundaries:** L.T.O.R does not guarantee anonymity. It does not claim leak-free behavior. It does not claim fingerprint-proofing. It does not provide secure deletion. It does not claim to be untraceable. It is not production ready. It is not intended for high-risk browsing.

## Purpose

Open-source governance for L.T.O.R exists to:

- Make contribution expectations clear before packaging or wide public use.
- Enforce **responsible disclosure** for security reports without overpromising fixes.
- Keep CI **offline-safe** — no CEF SDK, Tor runtime, or live network calls in normal validation.
- Prevent overclaiming in docs, UI, scripts, and release notes.
- Link governance to the alpha threat model, leak validation plan, release prep, and packaging scaffold.

Governance docs are validated by `./scripts/check-open-source-governance.sh` (CI-safe).

## Project Status

| Aspect | Status |
|--------|--------|
| Maturity | Experimental prototype / pre-alpha scaffolding |
| Runtime enforcement | Incomplete — CEF/Tor hooks largely planned |
| CI | Static policy tests and doc/checker validation |
| Packaging | macOS scaffold only — no signed/notarized releases |
| Anonymity claims | Explicitly disclaimed |
| High-risk use | Not supported |

## Contribution Boundaries

All contributors must follow [CONTRIBUTING.md](../CONTRIBUTING.md) and [CODE_OF_CONDUCT.md](../CODE_OF_CONDUCT.md).

Required boundaries:

- **No CEF SDK vendoring** — SDK installed locally only; see `apps/desktop/cef/README.md`.
- **No Tor binary vendoring** — Tor installed separately by developers/users.
- **No secrets or tokens** in commits, issues, or PRs.
- **No signing or notarization credentials** in the repository.
- **No live external network calls** in normal CI scripts or default checks.
- **No custom cryptography** and **no custom Tor protocol** in this project.
- **No production readiness claims** or **high-risk-use claims**.
- **Manual validation required** for runtime privacy/leak behavior — documented in `docs/runtime-leak-validation.md`, separate from CI.

Update docs and checkers when changing user-visible safety or privacy behavior.

## Security Disclosure

Security reports follow [SECURITY.md](../SECURITY.md):

- Use **responsible disclosure** — private report first for sensitive issues.
- Do not publicly disclose before maintainer review when sensitivity warrants delay.
- Do not include secrets in reports; do not perform destructive or third-party live attacks.
- Reports may improve **best-effort** protections but **do not prove anonymity**.
- No bug bounty or SLA unless explicitly added later.

Cross-reference: `docs/security-threat-model-alpha.md` for in-scope threats and residual risks.

## Dependency and Vendoring Policy

| Item | Policy |
|------|--------|
| CEF SDK | Not vendored; optional local path documented |
| Tor binaries | Not vendored; system/local install only |
| Rust/npm deps | Declared in manifests; no new runtime deps without review |
| Signing keys / notarization | Never committed |
| Generated `build/` output | Gitignored; not committed |

Packaging boundaries: `docs/macos-packaging-scaffold.md` (unsigned local scaffold only).

## CI and Validation Policy

Normal CI and `./scripts/ltor-prototype.sh check` must remain:

- **CI-safe** — no CEF, Tor, macOS packaging tools, or network required.
- **Honest about placeholders** — distinguish policy/scaffold from live enforcement.

Key validation docs:

- `docs/runtime-leak-validation.md` — manual runtime leak plan
- `docs/runtime-integration.md` — integration summary fields
- `docs/prototype-release-prep.md` — alpha release-readiness boundaries

Live runtime leak checks are **manual** or future opt-in work — never default CI.

## Safe Wording Policy

### Approved phrases

Use in docs, UI, scripts, and release notes:

- experimental prototype
- Tor-first privacy browser prototype
- reduces traceability
- reduces accidental clearnet exposure
- reduces fingerprinting surface
- best-effort cleanup
- manual validation required
- CI-safe checks
- does not guarantee anonymity
- not production ready
- responsible disclosure

### Rejected standalone claims

Do **not** use these as positive product claims (listing as rejected examples is allowed):

- untraceable
- guaranteed anonymous
- leak-free
- fingerprint-proof
- secure deletion
- production ready
- battle-tested
- military-grade
- audited
- formally verified
- signed release
- notarized release
- App Store ready

Example boundary: *“L.T.O.R is not production ready and does not guarantee anonymity.”*

## Maintainer Review Checklist

Before merging PRs that touch privacy, security, or user-visible behavior:

- [ ] CI-safe checks pass (`./scripts/ltor-prototype.sh check`, `cargo test --workspace`).
- [ ] No secrets, vendored CEF/Tor, or signing material added.
- [ ] Docs and checkers updated for claim boundary changes.
- [ ] Safe wording preserved — no prohibited standalone claims.
- [ ] Threat model / leak validation / integration docs updated if behavior claims changed.
- [ ] High-risk-use disclaimers remain present where relevant.

## Known Governance Limitations

- No formal security audit or formal verification is claimed.
- Conduct reporting uses repository-appropriate placeholders until dedicated contacts exist.
- Governance does not replace manual CEF/Tor runtime validation on local machines.
- Packaging and signed releases remain future work (`feature/alpha-hardening-checklist`).
- Policy enforcement at runtime is still incomplete.

## Future Governance Work

Planned on separate milestones:

- `feature/alpha-hardening-checklist` — ties packaging, signing research, and manual validation
- Issue/PR templates aligned with safe wording checklist
- Dedicated security and conduct contact channels
- Contributor license or CLA decision (if needed)
- Expanded automated governance checks where CI-safe

## Related Documents

| Document | Role |
|----------|------|
| [CONTRIBUTING.md](../CONTRIBUTING.md) | Contribution workflow and boundaries |
| [CODE_OF_CONDUCT.md](../CODE_OF_CONDUCT.md) | Community conduct |
| [SECURITY.md](../SECURITY.md) | Responsible disclosure |
| [docs/security-threat-model-alpha.md](security-threat-model-alpha.md) | Alpha threat model |
| [docs/runtime-leak-validation.md](runtime-leak-validation.md) | Leak validation plan |
| [docs/prototype-release-prep.md](prototype-release-prep.md) | Release prep checklist |
| [docs/macos-packaging-scaffold.md](macos-packaging-scaffold.md) | macOS packaging scaffold |
| [docs/alpha-hardening-checklist.md](alpha-hardening-checklist.md) | Final serious-alpha docs/scaffold checklist |
| [docs/local-alpha-runtime-validation.md](local-alpha-runtime-validation.md) | Local alpha runtime validation workflow |
| [docs/local-macos-alpha-package.md](local-macos-alpha-package.md) | Local unsigned macOS alpha package |
| [docs/private-alpha-release-prep.md](private-alpha-release-prep.md) | Private alpha GitHub Release prep |

## Checker

CI-safe validation: `./scripts/check-open-source-governance.sh`
