# Open-Source License and Disclaimer Readiness

L.T.O.R is an **experimental Tor-first privacy browser prototype** in **private alpha**. This document records a **conservative license/disclaimer readiness checkpoint** before eventual public/open-source visibility. It does **not** make the repository public, does **not** change GitHub visibility, and does **not** authorize a public downloadable release.

**Manual validation required.** This checkpoint does not guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

## Purpose

Confirm clear licensing and disclaimer documentation so future open-source visibility does not mislead users about legal terms, experimental status, or security/privacy guarantees.

Validated by `./scripts/check-open-source-license-and-disclaimer.sh` (CI-safe).

Prototype command: `./scripts/ltor-prototype.sh open-source-license-and-disclaimer-check`

## This Checkpoint Does Not

- make the repository public or change GitHub visibility
- add release, signing, or notarization automation
- change Tor runtime, CEF proxy, or external browsing behavior
- spawn or execute Tor in CI/default runtime
- apply live CEF proxy settings or unlock external browsing
- replace maintainer legal review for your jurisdiction or use case

## License and Disclaimer Artifacts

| Artifact | Role |
|----------|------|
| [LICENSE](../LICENSE) | MIT License for project source (standard permissive license) |
| [docs/open-source-disclaimer.md](open-source-disclaimer.md) | Experimental status and no-guarantee disclaimer |
| [README.md](../README.md) | Links to license and disclaimer; conservative status |
| [SECURITY.md](../SECURITY.md) | Responsible disclosure; no anonymity proof |
| [docs/open-source-governance.md](open-source-governance.md) | Governance and safe wording policy |

## Readiness Checklist

| Check | Expected |
|-------|----------|
| `LICENSE` present (MIT) | yes |
| Disclaimer doc present | yes |
| README links to license and disclaimer | yes |
| Experimental/private-alpha wording | yes |
| No anonymity guarantees | yes |
| No production-readiness claims | yes |
| No untraceable / guaranteed-anonymous / military-grade standalone claims | yes |
| Public downloadable release ready | **no** |
| No release/signing/notarization automation added | yes |
| No tracked Tor/CEF binaries | yes |

## Public Release Status

| Item | Status |
|------|--------|
| Repository visibility | **private** — not changed by this branch |
| MIT `LICENSE` | **present** |
| Disclaimer documentation | **present** |
| Public GitHub release automation | **not added** |
| Signed/notarized public download | **not ready** |

## Manual Notes Before Making the Repository Public

1. Run `./scripts/check-open-source-license-and-disclaimer.sh` plus prior readiness checks (governance, security review, docs cleanup).
2. Maintainer confirms copyright holder name on `LICENSE` is correct for the publishing entity.
3. Maintainer confirms disclaimer wording with any required legal review.
4. Re-scan for secrets/tokens before visibility change.
5. Confirm CI remains CEF-free, Tor-free, network-free, signing-free.
6. Only then perform a deliberate manual visibility change — not from automation in this repo.

Likely next branch: `feature/tor-runtime-private-alpha-live-spawn-planning`
