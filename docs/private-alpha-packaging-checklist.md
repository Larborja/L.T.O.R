# Lethe Browser Private-Alpha Packaging Checklist

Lethe Browser: Cross the river of forgetfulness. Leave no digital tracks behind.

Lethe Browser is an **experimental Tor-first privacy browser prototype** in **private alpha** (formerly L.T.O.R). This checklist is for **private-alpha packaging preparation only**. It does **not** package, sign, notarize, upload, or create a GitHub release. The repo remains **private**.

**This is not a public release.** **Public release remains not ready.**

## Required Preconditions

All must be `pass` before packaging:

- [x] `pass_limited_bootstrap_observed` — `docs/private-alpha-tor-bootstrap-manual-run-record-3.md`
- [x] `pass_socks_ready` — `docs/private-alpha-tor-socks-readiness-record.md`
- [x] `pass_cef_proxy_ready` — `docs/private-alpha-cef-tor-proxy-readiness-record.md`
- [x] `pass_local_app_tor_proxy_smoke` — `docs/private-alpha-local-app-tor-proxy-smoke-record.md`

If any is missing, **do not package**. Packaging remains **BLOCKED**.

## Branding and Warning Text

- [x] Lethe Browser branding assets present — `assets/brand/` (Direction A), `apps/desktop/ui` favicon/header via `check-brand-icon-assets.sh` / `check-lethe-browser-brand-assets.sh`
- [x] Warning text present — `docs/private-alpha-standalone-packaging-warning-batch.md` `## Private-Alpha Warning` (private-alpha prototype, local testing only, not production-ready, does not guarantee anonymity, not leak-proof, not for high-risk, external browsing/leak NOT RUN, public release BLOCKED, downloadable BLOCKED until RC + audit, repo private)
- [x] No external browsing claims — docs do not claim browsing works beyond local start page
- [x] No anonymity claims — `does not guarantee anonymity` preserved, no `guaranteed anonymous` / `untraceable`
- [x] No leak-safety claims — `not leak-proof`, no `leak-proof` / `leak safety guaranteed`
- [x] No production readiness claim — `not production ready`, no `production ready release`

## Safety Boundaries

- [x] No direct clearnet fallback — `direct_clearnet_fallback_allowed: false` in `private_alpha_local_app_tor_proxy_smoke_scaffold.rs` and `private_alpha_cef_tor_proxy_gated_readiness_batch_scaffold.rs`, `DISABLED` in docs
- [x] No proxy bypass — `proxy_bypass_allowed: false`, `DISABLED`
- [x] No Tor control-port dependency — `LTOR_TOR_CONTROL_PORT` must be unset, `control_port_used: false`, `control_port_remained_unused: true`
- [x] No Keychain dependency introduced by Lethe code — `keychain_integration_used_by_ltor: false`, `do not read/write Keychain`, no `Security.framework` Keychain calls in Lethe code
- [x] No bundled Tor binary unless a later explicit bundling policy branch approves it — repo has no `tor` binary in `third_party_local/tor/` committed, `.gitignore` excludes build artifacts
- [x] No bundled CEF SDK files beyond what the local app build process requires for private local validation — `third_party_local/cef/` remains local-only, not committed, `cef_binary_*` not in `git ls-files`
- [x] No signing/notarization yet — no `codesign`, `productsign`, `notarytool` in CI or `scripts/check-*.sh` as current action
- [x] No GitHub release yet — no `gh release create` / `gh release upload` as current action, `docs/private-alpha-release-prep.md` still `v0.1.1-private-alpha` manual pre-release only
- [x] No public repo visibility yet — `private`, `docs/lethe-browser-rename-notes.md` internal `ltor` kept

## Checks Before Packaging

```sh
./scripts/check-private-alpha-standalone-packaging-warning-batch.sh
./scripts/check-private-alpha-local-release-candidate-build-batch.sh
./scripts/check-private-alpha-local-release-candidate-build-record-template.sh
./scripts/check-lethe-browser-release-branding-final-pass.sh
./scripts/check-open-source-public-release-readiness-final-pass.sh
./scripts/check-private-alpha-github-release-draft-checklist.sh
./scripts/check-private-alpha-local-release-candidate-build-record.sh
./scripts/check-private-alpha-release-safety-audit-batch.sh
./scripts/check-private-alpha-release-artifact-boundaries.sh
./scripts/check-private-alpha-local-app-tor-proxy-smoke-record.sh
./scripts/check-private-alpha-cef-tor-proxy-readiness-record.sh
./scripts/check-private-alpha-tor-socks-readiness-record.sh
./scripts/check-private-alpha-tor-bootstrap-manual-run-record-3.sh
./scripts/check-lethe-browser-brand-assets.sh
./scripts/check-lethe-browser-public-identity.sh
./scripts/check-brand-icon-assets.sh
./scripts/check-cef-runtime-scaffold.sh
./scripts/check-local-alpha-runtime-validation.sh
./scripts/ltor-prototype.sh private-alpha-standalone-packaging-warning-batch-check
./scripts/ltor-prototype.sh private-alpha-local-release-candidate-build-batch-check
./scripts/ltor-prototype.sh private-alpha-local-release-candidate-build-record-template-check
./scripts/ltor-prototype.sh lethe-browser-release-branding-final-pass-check
./scripts/ltor-prototype.sh open-source-public-release-readiness-final-pass-check
./scripts/ltor-prototype.sh private-alpha-github-release-draft-checklist-check
./scripts/ltor-prototype.sh private-alpha-local-release-candidate-build-record-check
./scripts/ltor-prototype.sh private-alpha-release-safety-audit-batch-check
./scripts/ltor-prototype.sh private-alpha-release-artifact-boundaries-check
```

All must be `OK` and `BLOCKED`/`private` preserved.

## What Is Still Missing for Packaging

Packaging remains **not ready** until:

- GitHub release draft checklist PREPARED ([private-alpha-github-release-draft-checklist.md](private-alpha-github-release-draft-checklist.md)) — **PREPARED**; no release/upload
- Explicit human decision for any downloadable release or repo visibility change — **pending**
- Release branding final pass PREPARED ([lethe-browser-release-branding-final-pass.md](lethe-browser-release-branding-final-pass.md)) — **PREPARED**
- Local RC build record exists (`local_rc_build_created_blocked`) — **recorded**; artifact local-only/not committed
- Release safety audit PREPARED ([private-alpha-release-safety-audit-batch.md](private-alpha-release-safety-audit-batch.md)) — **PREPARED**
- No new `pass` claims without human-attended validation

Until then, **do not package/sign/notarize/upload/create GitHub release**.

Upstream: [private-alpha-standalone-packaging-warning-batch.md](private-alpha-standalone-packaging-warning-batch.md), [private-alpha-release-notes-template.md](private-alpha-release-notes-template.md), and [tor-runtime.md](tor-runtime.md).

## CI-Safe Doc Check

```sh
./scripts/ltor-prototype.sh private-alpha-standalone-packaging-warning-batch-check
./scripts/check-private-alpha-standalone-packaging-warning-batch.sh
```

Validated by `./scripts/check-private-alpha-standalone-packaging-warning-batch.sh` (doc/check only; no packaging).
