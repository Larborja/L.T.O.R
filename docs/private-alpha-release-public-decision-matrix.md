# Lethe Browser Private-Alpha Release / Public Decision Matrix

Lethe Browser: Cross the river of forgetfulness. Leave no digital tracks behind.

Lethe Browser is an **experimental Tor-first privacy browser prototype** in **private alpha** (formerly L.T.O.R). This matrix presents **explicit human decision options** after the morning readiness review. **No option is automatic.**

**Default recommendation: Option A — continue private testing.**

Public release and downloadable app/release remain **BLOCKED** until explicit maintainer action. Repo remains **private**. External browsing/leak tests remain **NOT RUN**.

## Current Baseline

| Item | Status |
|------|--------|
| Readiness chain | All stages staged/PREPARED on `main` |
| Morning readiness review | **PREPARED** |
| Local RC artifact | `local_rc_build_created_blocked` — gitignored/not committed |
| GitHub release | **NOT CREATED** |
| Upload | **NOT PERFORMED** |
| Repo visibility | **PRIVATE** |
| Signing/notarization | **Absent** |

## Options

### Option A — Continue private testing (default recommended)

| Aspect | Detail |
|--------|--------|
| Branch | — (no new branch required) |
| Repo visibility | Remains **private** |
| GitHub release | **No** |
| Upload | **No** |
| External browsing/leak tests | **NOT RUN** |
| Plan | [private-alpha-private-testing-plan.md](private-alpha-private-testing-plan.md) |

**Recommended when:** Maintainers want more local validation, bugfixes, or docs hardening before any release or visibility discussion.

### Option B — Private-alpha GitHub release draft preflight

| Aspect | Detail |
|--------|--------|
| Branch | `feature/private-alpha-github-release-draft-preflight` |
| Creates release automatically | **No** |
| Uploads artifact automatically | **No** |
| Purpose | Verify artifact, draft notes, warnings, checksum, and approval gates before any human release decision |

**Requires:** Explicit maintainer approval to **start** this branch. Still no automatic release.

### Option C — Repo-public visibility human-approved action

| Aspect | Detail |
|--------|--------|
| Branch | `feature/repo-public-visibility-human-approved-action` |
| Makes repo public automatically | **No** — human executes visibility change |
| Uploads artifacts | **No** — unless separately approved |
| Purpose | Execute repo visibility change after [repo-public-visibility-preflight.md](repo-public-visibility-preflight.md) and legal/name review |

**Requires:** Explicit maintainer approval. Artifact upload remains a separate gate.

### Option D — Controlled leak-test planning

| Aspect | Detail |
|--------|--------|
| Branch | `feature/private-alpha-controlled-leak-test-plan` |
| Runs leak tests on this branch | **No** — planning only at first |
| Purpose | Stage a conservative plan for future IP/DNS/WebRTC validation — must not overclaim results |

**Requires:** Explicit maintainer approval. **Do not create on morning review branch.**

### Option E — Continue development before release

| Aspect | Detail |
|--------|--------|
| Branch | Various (bugfix, packaging, rename, docs, UX) |
| Examples | App-bundle rename (`L.T.O.R.app` → Lethe Browser), Keychain avoidance hardening, CEF scaffold completion |
| Release/public action | **None** unless separately approved |

**Recommended when:** Technical debt or prototype gaps should be addressed before any release preflight.

## Decision Rules

1. **Default is Option A** unless maintainer explicitly chooses B, C, D, or E.
2. Options B and C require written approval per [private-alpha-human-release-approval-gates.md](private-alpha-human-release-approval-gates.md).
3. No option authorizes anonymity, leak-proof, or production-ready claims.
4. External browsing/leak tests remain **NOT RUN** until Option D (or successor) is explicitly approved and staged.

## Strict Safety

This matrix does not make the repo public, create a GitHub release, upload artifacts, sign, notarize, or run leak tests.

Validated by `./scripts/check-private-alpha-morning-release-readiness-review.sh` (matrix doc only; no action).
