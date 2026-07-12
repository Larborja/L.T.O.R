# Open-Source Readiness Docs Cleanup

L.T.O.R is an **experimental Tor-first privacy browser prototype** in **private alpha**. This document records a **conservative docs cleanup checkpoint** so public-facing documentation stays accurate before eventual open-source visibility. It does **not** make the repository public, does **not** change GitHub visibility, and does **not** authorize a public downloadable release.

**Manual validation required.** This cleanup does not guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

## Purpose

Improve clarity and consistency across public-facing docs so future open-source visibility does not mislead users about:

- experimental/private-alpha status
- lack of production readiness or anonymity guarantees
- Tor not being launched by default in CI/default runtime
- external browsing remaining blocked/deferred
- live CEF proxy apply remaining inactive
- public downloadable release remaining not ready

Validated by `./scripts/check-open-source-readiness-docs-cleanup.sh` (CI-safe).

Prototype command: `./scripts/ltor-prototype.sh open-source-readiness-docs-cleanup-check`

## This Checkpoint Does Not

- make the repository public or change GitHub visibility
- add release, signing, or notarization automation
- change Tor runtime, CEF proxy, or external browsing behavior
- spawn or execute Tor in CI/default runtime
- apply live CEF proxy settings or unlock external browsing
- add license/disclaimer finalization (completed in `feature/open-source-license-and-disclaimer`)

## Public-Facing Docs Reviewed

| Document | Cleanup focus |
|----------|---------------|
| [README.md](../README.md) | Status, governance links, conservative boundaries |
| [SECURITY.md](../SECURITY.md) | Responsible disclosure; no anonymity proof |
| [CONTRIBUTING.md](../CONTRIBUTING.md) | Contribution boundaries; CI-safe validation |
| [CODE_OF_CONDUCT.md](../CODE_OF_CONDUCT.md) | Community conduct; no high-risk encouragement |
| [docs/open-source-governance.md](open-source-governance.md) | Safe wording and claim boundaries |
| [docs/open-source-readiness-security-review.md](open-source-readiness-security-review.md) | Security readiness checkpoint |
| [docs/security-threat-model-alpha.md](security-threat-model-alpha.md) | Alpha threat model |
| [docs/alpha-hardening-checklist.md](alpha-hardening-checklist.md) | Roadmap consolidation |
| [docs/local-alpha-runtime-validation.md](local-alpha-runtime-validation.md) | Manual local validation plan |
| [docs/tor-runtime.md](tor-runtime.md) | Tor scaffolds; no default launch |
| [docs/cef-enforcement-plan.md](cef-enforcement-plan.md) | CEF default-deny scaffolds |

## Docs Cleanup Checklist

| Check | Expected |
|-------|----------|
| Described as experimental/private-alpha | yes |
| No production-readiness claims | yes |
| No anonymity guarantees | yes |
| No untraceable or guaranteed-anonymous claims | yes |
| No military-grade marketing wording | yes |
| Tor not launched by default in CI/default runtime | yes |
| External browsing blocked/deferred | yes |
| Live CEF proxy apply not active | yes |
| Public downloadable release ready | **no** |
| Private alpha / manual validation wording clear | yes |
| No high-risk browsing reliance implied | yes |
| Tor/CEF binary instructions not misleading | yes (external/local only; not vendored in git) |
| Release/download not presented as public-ready | yes |
| Open-source visibility remains future/manual action | yes |

## Wording Policy

Approved framing:

- experimental prototype / private alpha
- Tor-first privacy browser prototype
- manual validation required
- does not guarantee anonymity
- not production ready
- not intended for high-risk browsing
- best-effort / scaffold / placeholder where appropriate

Rejected standalone claims (must appear only in negated or rejected-list context):

- untraceable
- guaranteed anonymous
- leak-free / fingerprint-proof / secure deletion (as guarantees)
- production ready / battle-tested / military-grade
- audited / formally verified (as product claims)
- signed/notarized/App Store ready (as current release status)

## Runtime Boundaries (Unchanged)

- Tor is **not** launched by default in CI or default runtime.
- External browsing remains **blocked** until explicit future gates pass.
- Live CEF proxy settings are **planned only** — not applied in normal CI/default runtime.
- No direct clearnet fallback or proxy bypass rules were added by this branch.

## Public Release Status

| Item | Status |
|------|--------|
| Repository visibility | **private** — not changed by this branch |
| Public GitHub release automation | **not added** |
| Signed/notarized public download | **not ready** |
| License/disclaimer finalization | **present** — see `LICENSE` and `docs/open-source-disclaimer.md` |

## Manual Notes Before Making the Repository Public

1. Run `./scripts/check-open-source-readiness-docs-cleanup.sh`, `./scripts/check-open-source-readiness-security-review.sh`, and `./scripts/check-open-source-governance.sh`.
2. Maintainer manual review of README, SECURITY.md, CONTRIBUTING.md, and templates for stale or overclaiming copy.
3. Confirm private-alpha release artifacts are described as manual/unsigned/not public-download ready.
4. Run `./scripts/check-open-source-license-and-disclaimer.sh` and confirm copyright holder on `LICENSE`.
5. Only then consider a deliberate, manual visibility change — not from automation in this repo.

Likely next branch: `feature/tor-runtime-private-alpha-live-spawn-planning`
