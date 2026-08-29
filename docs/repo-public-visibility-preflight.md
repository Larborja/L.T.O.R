# Lethe Browser Repo-Public Visibility Preflight

Lethe Browser: Cross the river of forgetfulness. Leave no digital tracks behind.

Lethe Browser is an **experimental Tor-first privacy browser prototype** in **private alpha** (formerly L.T.O.R). This document is a **repo-public visibility preflight checklist only**. It does **not** make the repository public, create a GitHub release, upload artifacts, sign, notarize, or publish anything.

**This branch does not make the repo public.** **This branch does not create a GitHub release.** **This branch does not upload artifacts.** **This branch does not publish anything.** **Manual validation required.**

Any future visibility change requires **explicit human approval**. Public release and downloadable app/release remain **blocked** until separate explicit human action.

It does not guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

**Passing this document's check does not mean the browser is safe, browsing works, traffic is routed through Tor, or leak safety is confirmed. Repo remains private. No visibility change occurred on this branch.**

## Status: Repo-Public Visibility Preflight PREPARED — No Visibility Change; BLOCKED

| Aspect | Finding |
|--------|---------|
| Document type | Repo-public visibility preflight — **checklist only** |
| Recording date | 2026-08-29 |
| Branch | `feature/repo-public-visibility-preflight` |
| Commit SHA (at recording) | `8bbab45` (from latest `main` — GitHub release draft checklist merged) |
| Repo visibility change | **NO** — repo remains **private** |
| GitHub release | **NO** — not created |
| Upload/publish | **NO** — not performed |
| Local RC artifact | **generated/ignored/not committed** — `local_rc_build_created_blocked` |
| App status | **private-alpha only** — unsigned; unnotarized |
| External browsing/leak tests | **NOT RUN** |
| Public release | **BLOCKED** |
| Downloadable app/release | **BLOCKED** until explicit human action |

**Tor bootstrap (`pass_limited_bootstrap_observed`), SOCKS readiness (`pass_socks_ready`), CEF proxy readiness (`pass_cef_proxy_ready`), and local app smoke (`pass_local_app_tor_proxy_smoke`) have been staged/recorded, but that is not an anonymity guarantee. External browsing/leak tests have not been run. No anonymity guarantee. Not leak-proof. Not production ready. Not for high-risk browsing.**

## This Branch Does Not

- make the repository public or run `gh repo edit --visibility public`
- create a GitHub release or upload the local RC artifact
- sign, notarize, or publish any artifact
- run external browsing, leak tests, Tor, or CEF launch
- integrate CyberHealthScore or LetheSec UI
- claim anonymity, leak-proof behavior, production readiness, or high-risk browsing safety

## Visibility Preflight Checklist

| # | Check | Status | Reference |
|---|-------|--------|-----------|
| 1 | README warnings present | **pass** | `README.md` |
| 2 | License present | **pass** | `LICENSE` (MIT) |
| 3 | Release notes warnings | **pass** | [private-alpha-release-notes-template.md](private-alpha-release-notes-template.md) |
| 4 | GitHub release draft checklist | **pass** | [private-alpha-github-release-draft-checklist.md](private-alpha-github-release-draft-checklist.md) |
| 5 | Human approval gates | **pass** | [private-alpha-human-release-approval-gates.md](private-alpha-human-release-approval-gates.md) |
| 6 | Source/artifact safety checklist | **pass** | [repo-public-source-artifact-safety-checklist.md](repo-public-source-artifact-safety-checklist.md) |
| 7 | No committed generated artifacts | **pass** | artifact boundary checks |
| 8 | No committed Tor binary | **pass** | git-tracked scan |
| 9 | No committed CEF SDK | **pass** | git-tracked scan + `.gitignore` |
| 10 | No secrets/keys/certificates tracked | **pass** | preflight check scan |
| 11 | No signing/notarization automation | **pass** | no active `codesign`/`notarytool` |
| 12 | No GitHub release automation | **pass** | no active `gh release create` |
| 13 | No repo visibility command | **pass** | no active `gh repo edit` |
| 14 | No unsafe claims | **pass** | negative warnings only in key docs |
| 15 | No LetheSec UI | **pass** | excluded |
| 16 | No CyberHealthScore integration | **pass** | excluded |
| 17 | No telemetry/analytics/commercial links | **pass** | not added |
| 18 | Open-source/public readiness | **pass** | [open-source-public-release-readiness-final-pass.md](open-source-public-release-readiness-final-pass.md) |
| 19 | Explicit human approval for visibility | **required** | default: **do not change visibility** |

Internal `ltor` / `L.T.O.R` identifiers remain allowed as historical/internal during private alpha. User-facing identity remains **Lethe Browser**.

## License / README / Warning Review

| Item | Finding |
|------|---------|
| `LICENSE` | **MIT License present** — public visibility still requires explicit human approval and separate review |
| README | Conservative private-alpha wording; does not guarantee anonymity; public release blocked |
| Release notes template | Private-alpha warnings preserved |
| Release draft body | Draft template only; no overclaims |
| Human approval gates | Making repo public requires explicit approval (gate #3) |

**Do not make the repo public based on this preflight alone.**

## Human Approval Handoff (Task 5)

**Default recommendation: continue private testing.** Repo remains **private**. No GitHub release. No upload.

Morning readiness review: **PREPARED** — see [private-alpha-morning-release-readiness-review.md](private-alpha-morning-release-readiness-review.md) (default continue private testing; no release; no upload).

If a maintainer **explicitly approves** public visibility later (separate decision):

- Use branch `feature/repo-public-visibility-human-approved-action` — **not created on this branch**
- Complete all gates in [private-alpha-human-release-approval-gates.md](private-alpha-human-release-approval-gates.md)
- Re-run `./scripts/check-repo-public-visibility-preflight.sh` and artifact boundary checks

If a maintainer explicitly approves release publication later:

- Use branch `feature/private-alpha-github-release-draft-preflight` — **not created on this branch**

## Validation

```sh
./scripts/check-repo-public-visibility-preflight.sh
./scripts/ltor-prototype.sh repo-public-visibility-preflight-check
```

Validated by `./scripts/check-repo-public-visibility-preflight.sh` (doc/check only; no visibility change).
