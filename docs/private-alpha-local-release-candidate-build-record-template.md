# Lethe Browser Private-Alpha Local Release-Candidate Build Record — Template

Lethe Browser: Cross the river of forgetfulness. Leave no digital tracks behind.

Lethe Browser is an **experimental Tor-first privacy browser prototype** in **private alpha** (formerly L.T.O.R). This document is a **template** for a later human-attended local RC build record after packaging warnings are **PREPARED** and RC build batch checks pass. It is **docs/check-only** until a maintainer runs `./scripts/build-private-alpha-local-rc.sh --build` on a record branch and fills evidence fields.

**This is not a public release.** **Public release remains not ready.** **Manual validation required**. It does not guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

## Status: Local RC Build Record TEMPLATE — NOT YET BUILT; BLOCKED

| Aspect | Value |
|--------|-------|
| Document type | Local RC build record template — **template only** |
| Branch | `TBD` (future record branch, e.g. `feature/private-alpha-local-release-candidate-build-record`) |
| Commit SHA (at recording) | `TBD` |
| RC build batch doc | [private-alpha-local-release-candidate-build-batch.md](private-alpha-local-release-candidate-build-batch.md) |
| Bootstrap precondition | `pass_limited_bootstrap_observed` required |
| SOCKS precondition | `pass_socks_ready` required |
| CEF proxy precondition | `pass_cef_proxy_ready` required |
| Local app smoke precondition | `pass_local_app_tor_proxy_smoke` required |
| Packaging warnings | **PREPARED** required |
| RC artifact built | **TBD** — `false` until local `--build` |
| Artifact committed | **TBD** — must remain **false** |
| Signing/notarization | **TBD** — must remain **false** |
| GitHub release | **TBD** — must remain **false** |
| Upload/publish | **TBD** — must remain **false** |
| Public release | **BLOCKED** |
| Downloadable app/release | **BLOCKED until release safety audit pass** |
| Repo visibility | **private** |
| External browsing/leak tests | **NOT RUN** |

**Do not fill in fake live results.** Use `TBD` until a human-attended local RC build is performed.

## Commands To Be Used (When Record Branch Runs)

| Field | Value |
|-------|-------|
| `command_used` | `TBD` — e.g. `./scripts/build-private-alpha-local-rc.sh --build` |
| `plan_command` | `TBD` — e.g. `./scripts/build-private-alpha-local-rc.sh --plan` |
| `check_command` | `TBD` — e.g. `./scripts/build-private-alpha-local-rc.sh --check-only` |
| `gates_used` | `TBD` — all RC batch checks + packaging checks |

## Gates To Be Used (All Must Be Satisfied)

| Gate | Required |
|------|----------|
| `pass_limited_bootstrap_observed` | `true` |
| `pass_socks_ready` | `true` |
| `pass_cef_proxy_ready` | `true` |
| `pass_local_app_tor_proxy_smoke` | `true` |
| `packaging_warnings_prepared` | `true` |
| `lethe_browser_branding_present` | `true` |
| `release_notes_template_present` | `true` |
| `packaging_checklist_present` | `true` |
| `public_release_blocked` | `true` |
| `repo_private` | `true` |
| `LTOR_CEF_ROOT` (if bundled CEF) | `TBD` — required only when `LTOR_INCLUDE_LOCAL_CEF_BUNDLE=1` |

## Evidence Fields To Record (Fill When Record Branch Executes)

| Field | Template | Notes |
|-------|----------|-------|
| `artifact_path` | `TBD` | e.g. `build/private-alpha-release-candidate/Lethe-Browser-private-alpha-rc-unsigned.zip` |
| `artifact_type` | `TBD` | e.g. `local unsigned zip` + optional `.app` |
| `artifact_size_bytes` | `TBD` | local only |
| `unsigned` | `TBD` | must be `true` |
| `unnotarized` | `TBD` | must be `true` |
| `not_uploaded` | `TBD` | must be `true` |
| `not_github_release` | `TBD` | must be `true` |
| `not_public` | `TBD` | must be `true` |
| `not_committed` | `TBD` | must be `true` |
| `repo_private` | `TBD` | must be `true` |
| `public_release_blocked` | `TBD` | must be `true` |
| `release_safety_audit_required` | `TBD` | must be `true` |
| `external_browsing_leak_tests_not_run` | `TBD` | must be `true` |
| `no_anonymity_guarantee` | `TBD` | must be `true` |
| `control_port_remained_unused` | `TBD` | must be `true` |
| `direct_clearnet_fallback_disabled` | `TBD` | must be `true` |
| `proxy_bypass_disabled` | `TBD` | must be `true` |
| `final_category` | `TBD` | see categories below |

### Final Category Options

| Category | Meaning |
|----------|---------|
| `local_rc_build_created_blocked` | Local unsigned RC artifact created; still blocked for distribution until safety audit |
| `inconclusive_rc_not_built` | Preconditions met but RC not built (maintainer choice or missing local SDK) |
| `fail_precondition` | Required readiness record or doc missing |
| `fail_build` | Local build command failed |
| `fail_safety` | Safety boundary violated (signing, upload, commit artifact, etc.) |

## Strict Safety (Template Must Preserve)

- No external browsing or leak tests
- No anonymity, leak-proof, or production-ready claims
- No signing, notarization, GitHub release, or upload
- No repo visibility change
- No committed artifacts
- No Tor/CEF download or bundling policy introduced by record branch
- No `osascript`, AppleScript, System Events, Accessibility automation, Keychain automation, or `lldb`
- No CyberHealthScore/LetheSec integration
- Internal `ltor` identifiers may remain

## Next-Run Checklist

Before filling this template on a record branch:

1. Verify all readiness records on `main` or record branch base
2. Run `./scripts/build-private-alpha-local-rc.sh --check-only`
3. Run `./scripts/build-private-alpha-local-rc.sh --plan`
4. Optionally run `./scripts/build-private-alpha-local-rc.sh --build` locally (ignored output only)
5. Record artifact path/type and `local_rc_build_created_blocked` if build succeeded
6. Confirm artifact was **not** committed
7. Continue to `feature/private-alpha-release-safety-audit-batch` only after checks pass

```sh
./scripts/check-private-alpha-local-release-candidate-build-record-template.sh
./scripts/ltor-prototype.sh private-alpha-local-release-candidate-build-record-template-check
```

Validated by `./scripts/check-private-alpha-local-release-candidate-build-record-template.sh` (template only; no RC build on template branch).
