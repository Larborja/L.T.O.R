# Lethe Browser Private-Alpha Human Release Approval Gates

Lethe Browser: Cross the river of forgetfulness. Leave no digital tracks behind.

Lethe Browser is an **experimental Tor-first privacy browser prototype** in **private alpha**. This document defines **explicit maintainer approval gates** before any future release, upload, visibility, or security claim action.

**Default action remains: keep repo private, do not release, continue internal/private testing.**

## Status: Human Release Approval Gates PREPARED — Default BLOCKED

| Default | Status |
|---------|--------|
| Repo visibility | **PRIVATE** — unchanged |
| GitHub release | **NOT CREATED** |
| Artifact upload | **NOT PERFORMED** |
| Public release | **BLOCKED** |
| Downloadable app/release | **BLOCKED** until explicit human action |

## Actions Requiring Explicit Maintainer Approval

Each action below requires a **written maintainer decision** (issue, checklist sign-off, or release review note). **No automation bypasses these gates.**

| # | Action | Default | Approval required |
|---|--------|---------|-------------------|
| 1 | Upload any RC artifact to GitHub | **blocked** | **yes** |
| 2 | Create any GitHub release (draft or published) | **blocked** | **yes** |
| 3 | Make the repository public | **blocked** | **yes** |
| 4 | Sign or notarize the app | **blocked** | **yes** |
| 5 | Change release wording to reduce warnings | **blocked** | **yes** |
| 6 | Run external browsing tests for release claims | **blocked** | **yes** |
| 7 | Run leak tests (IP/DNS/WebRTC) for release claims | **blocked** | **yes** |
| 8 | Claim any security/anonymity/leak-proof property | **blocked** | **yes** |
| 9 | Integrate CyberHealthScore | **blocked** | **yes** |
| 10 | Integrate LetheSec UI | **blocked** | **yes** |
| 11 | Move from private-alpha to public-alpha/beta | **blocked** | **yes** |

## Pre-Approval Checklist (If Considering Any Action Above)

- [ ] All readiness records verified (bootstrap, SOCKS, CEF, smoke, RC, safety audit, branding, public-readiness review).
- [ ] [private-alpha-github-release-draft-checklist.md](private-alpha-github-release-draft-checklist.md) complete.
- [ ] [repo-public-visibility-preflight.md](repo-public-visibility-preflight.md) complete (if considering repo visibility change).
- [ ] Artifact checksum verified or RC record updated.
- [ ] Release body reviewed — no overclaims ([private-alpha-github-release-draft-body.md](private-alpha-github-release-draft-body.md)).
- [ ] Artifact boundaries check passes.
- [ ] Legal/name/trademark/domain review complete (if repo public or wide distribution).
- [ ] External browsing/leak tests **not run** unless explicitly approved as a separate validation branch.

## Default Recommendation

**Continue private testing.** Do not upload, do not create a GitHub release, do not change repo visibility, do not sign/notarize, do not claim anonymity or leak safety.

## Future Branch Options (Human Choice Only)

| Option | Branch | Purpose |
|--------|--------|---------|
| A (default) | — | Continue private testing; no release |
| B (completed) | `feature/repo-public-visibility-preflight` | Visibility preflight checklist — **PREPARED**; no visibility change |
| C (completed) | `feature/private-alpha-morning-release-readiness-review` | Morning readiness review — **PREPARED**; default continue private testing |
| D | `feature/repo-public-visibility-human-approved-action` | Make repo public — **only after explicit maintainer approval** |
| E | `feature/private-alpha-github-release-draft-preflight` | Publication preflight only — after explicit upload/release approval |
| F | `feature/private-alpha-controlled-leak-test-plan` | Controlled leak-test planning only — after explicit approval |

**Do not create Option D, E, or F automatically.** Maintainer must choose explicitly.

Validated by `./scripts/check-private-alpha-github-release-draft-checklist.sh` (gates doc only; no release).

## Path A Validated Artifact Note

- Validated artifact SHA: `a7067bdb83c15c8d0c6e04f4be453f1cb2fe32c85023e97ef4db0f7041736690`
- App/zip are generated/ignored, not committed
- CEF/Tor binaries are not committed
- No upload yet
- Release-upload preflight `PREPARED` (`docs/v0.1.1-path-a-release-upload-preflight.md`)
- Final human approval still required; repo remains private
