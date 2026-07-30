# Open-Source Readiness Security Review

L.T.O.R is an **experimental Tor-first privacy browser prototype** in **private alpha**. This document is a **conservative security/readiness review checkpoint** for eventual public/open-source visibility. It does **not** make the repository public, does **not** change GitHub visibility, and does **not** authorize a public downloadable release.

**Manual validation required.** This review does not guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

## Purpose

Prepare maintainers to assess whether the repository is **safe to make public later** by documenting and checking:

- Security and governance docs are present
- Claim boundaries remain conservative
- No secrets, tokens, or signing credentials should be committed
- No bundled Tor binaries or CEF SDK files in the repository
- No signing/notarization or GitHub release automation newly added by this checkpoint
- Normal CI remains **CEF-free, Tor-free, network-free, signing-free**
- Tor/CEF runtime remains default-deny in CI and default runtime
- License/disclaimer and public-download readiness are noted for later branches

Validated by `./scripts/check-open-source-readiness-security-review.sh` (CI-safe).

Prototype command: `./scripts/ltor-prototype.sh open-source-readiness-security-review-check`

## This Checkpoint Does Not

- make the repository public
- change GitHub repository visibility
- add public release or download automation
- add signing or notarization automation
- bundle Tor binaries or CEF SDK files
- enable external browsing
- spawn or execute Tor in CI/default runtime
- connect to Tor, query the control port, or probe SOCKS
- apply live CEF proxy settings
- add direct clearnet fallback or proxy bypass rules
- guarantee anonymity or production readiness

## Required Governance and Security Docs

| Document | Role |
|----------|------|
| [README.md](../README.md) | Project overview and conservative status |
| [SECURITY.md](../SECURITY.md) | Responsible disclosure; no anonymity guarantees |
| [CONTRIBUTING.md](../CONTRIBUTING.md) | Contribution boundaries; no secrets/vendoring |
| [CODE_OF_CONDUCT.md](../CODE_OF_CONDUCT.md) | Community conduct |
| [docs/open-source-governance.md](open-source-governance.md) | Governance and CI-safe policy |
| [docs/security-threat-model-alpha.md](security-threat-model-alpha.md) | Alpha threat model |
| [docs/alpha-hardening-checklist.md](alpha-hardening-checklist.md) | Alpha hardening consolidation |
| [docs/tor-runtime.md](tor-runtime.md) | Tor runtime scaffolds; no live spawn in CI |
| [docs/cef-enforcement-plan.md](cef-enforcement-plan.md) | CEF default-deny scaffolds |
| [docs/local-alpha-runtime-validation.md](local-alpha-runtime-validation.md) | Manual local validation plan |

## Security Readiness Checklist

| Check | Expected |
|-------|----------|
| No secrets or tokens in repository | yes |
| No Keychain automation | yes |
| No AppleScript/System Events/Accessibility/lldb automation | yes |
| Checker guard strings referencing forbidden automation (absence guards only) | allowed — not executable invocations |
| No bundled Tor binaries | yes |
| No bundled CEF SDK files in tracked/git paths | yes (local `third_party_local/cef/` unpack is gitignored) |
| No signing/notarization automation in normal CI | yes |
| No GitHub release publish automation added by this branch | yes |
| No production anonymity guarantees | yes |
| No untraceable or guaranteed-anonymous claims | yes |
| Experimental/private-alpha wording present | yes |
| No live Tor launch in default runtime/CI | yes |
| No Tor execution/spawn in CI/default runtime | yes |
| No Tor control-port query in CI/default runtime | yes |
| No SOCKS probe in CI/default runtime | yes |
| No live CEF proxy apply | yes |
| No external browsing unlock | yes |
| No direct clearnet fallback | yes |
| No proxy bypass rules for external traffic | yes |
| CEF hardening scaffolds remain default-deny | yes |
| CI remains CEF-free, Tor-free, network-free, signing-free | yes |
| Public downloadable release ready | **no** |
| License/disclaimer finalization | **present** — see `LICENSE` and `docs/open-source-disclaimer.md` |

## Tor Runtime Private-Alpha Chain Reviewed

The following diagnostics-only Tor spawn review chain exists and remains inert in CI/default runtime:

- Actual opt-in scaffold (`docs/tor-runtime-private-alpha-local-spawn-actual-opt-in-scaffold.md`)
- Final manual review
- Live-guard review
- Preflight checks and upstream scaffolds

None of these authorize live spawn in CI or default runtime.

## CI Policy

Normal CI (`.github/workflows/ci.yml`) runs UI, Rust fmt/tests, and native placeholder validation only. It does **not** require CEF SDK, Tor binaries, macOS signing tools, notarization, or live network access.

## Public Release Status

| Item | Status |
|------|--------|
| Repository visibility | **private** — not changed by this branch |
| Public GitHub release automation | **not added** |
| Signed/notarized public download | **not ready** |
| License/disclaimer polish | **present** — CI audit deferred to `feature/open-source-ci-safety-audit` (complete) |

## Manual Notes Before Making the Repository Public

1. Run `./scripts/check-open-source-readiness-security-review.sh` and `./scripts/check-open-source-governance.sh`.
2. Re-scan for secrets/tokens and signing credentials (maintainer manual review).
3. Confirm no bundled Tor binaries or CEF SDK files in tracked paths.
4. Confirm README, SECURITY.md, and governance docs use conservative wording only.
5. Confirm CI workflows remain offline-safe.
6. Run `./scripts/check-open-source-license-and-disclaimer.sh` and confirm copyright holder on `LICENSE`.
7. Do **not** claim production readiness, anonymity guarantees, or public download readiness until explicitly reviewed.

Likely next branch: `feature/tor-runtime-private-alpha-live-spawn-planning` (runtime planning; open-source readiness chain complete)
