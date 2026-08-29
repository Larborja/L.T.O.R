# Lethe Browser Private-Alpha Private Testing Plan

Lethe Browser: Cross the river of forgetfulness. Leave no digital tracks behind.

Lethe Browser is an **experimental Tor-first privacy browser prototype** in **private alpha** (formerly L.T.O.R). This document is a **safe private-testing plan only**. It does **not** authorize public release, GitHub release, upload, repo visibility change, signing, notarization, external browsing, or leak tests.

**Manual validation required.** It does not guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

## Purpose

Provide a conservative checklist for maintainers and trusted testers to validate the private-alpha prototype locally without crossing release, visibility, or leak-test boundaries.

## What Has Already Been Staged

| Stage | Status |
|-------|--------|
| Tor bootstrap | `pass_limited_bootstrap_observed` |
| SOCKS readiness | `pass_socks_ready` |
| CEF Tor-proxy readiness | `pass_cef_proxy_ready` |
| Local app Tor-proxy smoke | `pass_local_app_tor_proxy_smoke` |
| Packaging warnings | **PREPARED** |
| Local RC build | `local_rc_build_created_blocked` |
| Release safety audit | **PREPARED** |
| Release branding final pass | **PREPARED** |
| Open-source/public-release readiness | **PREPARED** |
| GitHub release draft checklist | **PREPARED** |
| Repo-public visibility preflight | **PREPARED** |

Staged evidence is **not an anonymity guarantee**. External browsing/leak tests have **not** been run.

## What Can Be Tested Privately

Allowed on a maintainer/trusted tester machine:

- Local app launch check (gated scripts; local start page only when documented)
- Local locked/start page check
- Local warning wording check (README, release notes template, draft body)
- App icon/name check (Lethe Browser branding)
- Artifact extraction check (from gitignored RC zip — local only)
- Checksum verification against RC record SHA-256
- Docs/readme/release-note review
- `./scripts/check-*` validators and `cargo test` (CI-safe)

## What Must Not Be Tested Yet

**Not allowed under this plan:**

- External browsing or navigation to clearnet/onion sites for release claims
- IP/DNS/WebRTC leak tests
- Anonymity or leak-proof claims
- High-risk browsing scenarios
- Public release, GitHub release, or artifact upload
- Signing or notarization
- Making the repo public
- Tor control port usage
- Direct clearnet fallback or proxy bypass validation for release claims

External browsing/leak testing requires a **separate future staged branch** — not this review. Possible future branch: `feature/private-alpha-controlled-leak-test-plan` (**do not create now**).

## Manual Local Test Checklist

- [ ] Read [private-alpha-morning-release-readiness-review.md](private-alpha-morning-release-readiness-review.md)
- [ ] Confirm README and release-note warnings are visible
- [ ] Run `./scripts/check-private-alpha-morning-release-readiness-review.sh`
- [ ] Run `./scripts/check-private-alpha-release-artifact-boundaries.sh`
- [ ] If testing RC zip: verify SHA-256 matches RC record (`2615c32480896cd48aa80281896c0ff57d2b496c16f4c68140177b1cc04ab2ec`) or re-record if rebuilt
- [ ] If launching app: use documented gated commands only; local start page; no external navigation
- [ ] Confirm Lethe Browser name/icon; no LetheSec/CyberHealthScore UI
- [ ] Record bugs in private notes — do not claim anonymity or leak safety in reports

## Bug-Report Checklist

When filing private bug reports:

- Include command used, env gates, and machine context
- State what was **not** tested (external browsing, leak tests)
- Do **not** claim anonymity, leak-proof behavior, or production readiness
- Do **not** attach secrets, keys, or full Tor logs with identifiers
- Mark severity conservatively — prototype may fail expectedly

## Rollback / Stop Criteria

Stop testing and do not proceed toward release if:

- Unexpected external navigation occurs without explicit approval
- Control port is used or proxy bypass appears enabled
- Keychain prompts or secret handling appear outside documented paths
- Artifact appears tracked in git or staged for commit
- Wording drift introduces unsafe positive claims
- Tester intends high-risk browsing — **stop**; not supported

## Evidence to Collect

Safe evidence for private notes:

- Check script pass/fail output
- Local app launch log excerpts (sanitized)
- Screenshot of start page / warning text (no external site content)
- RC checksum verification result
- List of blockers found

Do **not** collect leak-test results or anonymity claims under this plan.

## What Still Blocks Public Release

| Blocker | Status |
|---------|--------|
| External browsing/leak tests | **NOT RUN** |
| Explicit maintainer release approval | **Required** — default BLOCKED |
| Repo visibility | **PRIVATE** |
| GitHub release / upload | **NOT PERFORMED** |
| Signing / notarization | **Absent** |
| Production readiness | **Not met** |

**Default:** continue private testing. See [private-alpha-release-public-decision-matrix.md](private-alpha-release-public-decision-matrix.md).

Validated by `./scripts/check-private-alpha-morning-release-readiness-review.sh` (plan doc only; no release action).
