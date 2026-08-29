# Lethe Browser Private-Alpha Local Release-Candidate Build Record

Lethe Browser: Cross the river of forgetfulness. Leave no digital tracks behind.

Lethe Browser is an **experimental Tor-first privacy browser prototype** in **private alpha** (formerly L.T.O.R). This document records one maintainer-local unsigned/unnotarized private-alpha RC build on branch `feature/private-alpha-local-release-candidate-build-record` after all readiness preconditions and release safety audit preparation.

**This is not a public release.** **Public release remains not ready.** The app remains **experimental**. **Manual validation required**. It does not guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

**Passing this document's check does not mean the RC artifact is safe, browsing works, traffic is routed through Tor, or leak safety is confirmed. Repo remains private. Downloadable app/release remains blocked until final release readiness checks.**

## Status: Local RC Build Record EXECUTED — Result local_rc_build_created_blocked; Artifact Created Locally; BLOCKED

| Aspect | Finding |
|--------|---------|
| Document type | Local RC build record — **not public release** |
| Recording date | 2026-08-28 |
| Branch | `feature/private-alpha-local-release-candidate-build-record` |
| Commit SHA (at recording) | `288fc05` (from latest `main` — release safety audit batch merged) |
| RC build batch | [private-alpha-local-release-candidate-build-batch.md](private-alpha-local-release-candidate-build-batch.md) — **PREPARED** |
| Release safety audit | [private-alpha-release-safety-audit-batch.md](private-alpha-release-safety-audit-batch.md) — **PREPARED** / passed checks |
| Bootstrap precondition | `pass_limited_bootstrap_observed` — **verified** |
| SOCKS precondition | `pass_socks_ready` — **verified** |
| CEF proxy precondition | `pass_cef_proxy_ready` — **verified** |
| Local app smoke precondition | `pass_local_app_tor_proxy_smoke` — **verified** |
| Packaging warnings | **PREPARED** — [private-alpha-standalone-packaging-warning-batch.md](private-alpha-standalone-packaging-warning-batch.md) |
| `check_command` | `./scripts/build-private-alpha-local-rc.sh --check-only` — **pass** |
| `plan_command` | `./scripts/build-private-alpha-local-rc.sh --plan` — **pass** |
| `command_used` | `./scripts/build-private-alpha-local-rc.sh --build` — **pass** (once) |
| `LTOR_INCLUDE_LOCAL_CEF_BUNDLE` | `0` — default repo-local CEF launcher package (CEF not bundled) |
| `LTOR_CEF_ROOT` | **unset** — not required for default launcher package |
| `artifact_path` | `build/private-alpha-release-candidate/Lethe-Browser-private-alpha-rc-unsigned.zip` |
| `artifact_type` | local unsigned zip (contains unsigned `L.T.O.R.app` launcher package — **internal/historical bundle name**; user-facing product identity is **Lethe Browser**) |
| `artifact_size_bytes` | `9984` |
| `artifact_sha256` | `2615c32480896cd48aa80281896c0ff57d2b496c16f4c68140177b1cc04ab2ec` |
| `manifest_path` | `build/private-alpha-release-candidate/RC-BUILD-MANIFEST.txt` |
| `unsigned` | **true** — artifact is **unsigned** |
| `unnotarized` | **true** — artifact is **unnotarized** |
| `not_uploaded` | **true** — artifact was **not uploaded** |
| `not_github_release` | **true** — artifact is **not a GitHub release** |
| `not_public` | **true** — artifact is **not public** |
| `not_committed` | **true** — artifact was **not committed** to git |
| `repo_private` | **true** — repo remains **private** |
| `public_release_blocked` | **true** — **public release remains BLOCKED** |
| `downloadable_app_release_blocked` | **true** — **downloadable app/release remains blocked until final release readiness checks** |
| `release_safety_audit_status` | **PREPARED** — safety audit batch checks pass |
| `release_branding_final_pass` | **PREPARED** — see [lethe-browser-release-branding-final-pass.md](lethe-browser-release-branding-final-pass.md) |
| `open_source_public_release_readiness` | **PREPARED** — see [open-source-public-release-readiness-final-pass.md](open-source-public-release-readiness-final-pass.md) |
| `github_release_draft_checklist` | **PREPARED** — see [private-alpha-github-release-draft-checklist.md](private-alpha-github-release-draft-checklist.md) |
| `external_browsing_leak_tests_not_run` | **true** — **external browsing/leak tests were not run** |
| `no_anonymity_guarantee` | **true** — does **not guarantee anonymity** |
| `no_leak_proof_claim` | **true** — **not leak-proof** |
| `no_high_risk_browsing_claim` | **true** — **not intended for high-risk browsing** |
| `control_port_remained_unused` | **true** |
| `direct_clearnet_fallback_disabled` | **true** |
| `proxy_bypass_disabled` | **true** |
| `live_tor_during_build` | **false** — build did not require live Tor |
| `final_category` | `local_rc_build_created_blocked` |

**Local unsigned RC artifact was created under gitignored output. Artifact is unsigned, unnotarized, local-only, not uploaded, not a GitHub release, not public, and not committed. Release safety audit is PREPARED. External browsing/leak tests remained not run. No anonymity guarantee. Not leak-proof. Not production ready. Public release remains BLOCKED. Downloadable app/release remains blocked until final release branding and release checks. Repo remains private.**

## Evidence Summary

| Topic | Status |
|-------|--------|
| Preconditions | all verified (`pass_limited_bootstrap_observed`, `pass_socks_ready`, `pass_cef_proxy_ready`, `pass_local_app_tor_proxy_smoke`, packaging warnings PREPARED) |
| `--check-only` | **pass** |
| `--plan` | **pass** |
| `--build` | **pass** — artifact created locally |
| Artifact created | **yes** — `Lethe-Browser-private-alpha-rc-unsigned.zip` |
| Artifact committed | **no** |
| Artifact gitignored | **yes** — `build/private-alpha-release-candidate/` |
| Signing/notarization | **not added** |
| GitHub release | **not created** |
| Upload/publish | **not performed** |
| Live Tor during build | **not required** |
| External browsing | **NOT RUN** |
| Leak tests | **NOT RUN** |
| Control port | **NOT USED** |
| Public release | **BLOCKED** |
| Downloadable app/release | **BLOCKED until final release branding and release checks** |
| Repo visibility | **private** |

## Next Required Validation

1. Final Lethe Browser release branding pass (`feature/lethe-browser-release-branding-final-pass`) — app name/icon/logo consistency, release notes wording, private-alpha warnings, no overclaims.
2. Maintainer manual validation of local RC artifact on a developer machine (outside CI).
3. Final release checks before any downloadable private-alpha distribution (still blocked; no public release).

Do **not** treat this RC artifact as production-ready, leak-proof, or safe for high-risk browsing.

## Internal Bundle Name Note

The local RC zip contains an unsigned **`L.T.O.R.app`** bundle from the internal macOS packaging pipeline (`build-local-macos-alpha-package.sh`). User-facing product identity is **Lethe Browser**. Internal `ltor` / `L.T.O.R` crate/script/env/bundle identifiers remain during private alpha to avoid packaging churn. Release branding final pass documents this as internal/historical — not a public marketing name.

## Follow-Up Branch

Next: **no automatic next step** — see [open-source-public-release-readiness-final-pass.md](open-source-public-release-readiness-final-pass.md) for human decision options (private testing default; optional future branches for private release draft or repo-public preflight).

## Public Release Remains Blocked

Public release remains **BLOCKED** / **NOT READY FOR PUBLIC RELEASE**. Downloadable app/release remains blocked until final release readiness checks. Repo remains private.

Upstream: [private-alpha-local-release-candidate-build-batch.md](private-alpha-local-release-candidate-build-batch.md), [private-alpha-local-release-candidate-build-record-template.md](private-alpha-local-release-candidate-build-record-template.md), [private-alpha-release-safety-audit-batch.md](private-alpha-release-safety-audit-batch.md), and [tor-runtime.md](tor-runtime.md).

## CI-Safe Doc Check

```sh
./scripts/ltor-prototype.sh private-alpha-local-release-candidate-build-record-check
./scripts/check-private-alpha-local-release-candidate-build-record.sh
```

Validated by `./scripts/check-private-alpha-local-release-candidate-build-record.sh` (doc/check only; no build on CI).
