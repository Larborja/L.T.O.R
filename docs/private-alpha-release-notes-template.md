# Lethe Browser Private-Alpha Release Notes — Template

Lethe Browser: Cross the river of forgetfulness. Leave no digital tracks behind.

Lethe Browser is an **experimental Tor-first privacy browser prototype** in **private alpha** (formerly L.T.O.R). This template is for **private-alpha release notes only** — not a public release. It does **not** guarantee anonymity. The repo remains **private**.

**This is not a public release.** **Public release remains not ready.**

## Private-Alpha Warning

> **Lethe Browser Private Alpha — Local Testing Only**
>
> Lethe Browser is a **private-alpha prototype** for **local testing only**.
> It is **not production-ready**.
> It **does not guarantee anonymity**.
> It is **not leak-proof**.
> It is **not intended for high-risk browsing**.
> External browsing and leak tests have **not been run**.
> Tor bootstrap (`pass_limited_bootstrap_observed`), SOCKS readiness (`pass_socks_ready`), CEF proxy readiness (`pass_cef_proxy_ready`), and local app smoke (`pass_local_app_tor_proxy_smoke`) have been **staged/recorded locally**, but that is **not an anonymity guarantee**, **not a leak-proof claim**, and **not a safety guarantee**.
> **Public release is BLOCKED.** **Downloadable app/release is BLOCKED until final release branding and release checks pass.** **Repo remains private.**
> Do **not** use this build to browse external websites with sensitive content.

## What Works

- Lethe Browser local app launches via gated `run-local-cef-demo.sh --tor-proxy-smoke-run` with `LTOR_PRIVATE_ALPHA_LOCAL_APP_TOR_PROXY_SMOKE=1` + `LTOR_CEF_ATTEMPT_FIRST_WINDOW=1` + `LTOR_CEF_ROOT` + `127.0.0.1:9050` (when `pass_cef_proxy_ready`).
- Local locked/start page loads (`ltor-start-page.html`, `generated_static`, `ltor-start-page`).
- CEF Tor proxy readiness applies local Tor SOCKS `127.0.0.1:9050` as gated proxy (no clearnet fallback, no proxy bypass).
- Tor bootstrap, SOCKS readiness, CEF proxy readiness, and local app smoke have been **staged/recorded** (`pass_*` in `docs/private-alpha-*-record.md`), but that is **not** an anonymity proof.

## What Is Not Validated

- External browsing (beyond `about:blank`/`ltor:`/generated `ltor-start-page.html`) is **NOT RUN**.
- IP/DNS/WebRTC leak tests are **NOT RUN**.
- Anonymity is **NOT VALIDATED**.
- Leak safety is **NOT VALIDATED**.
- Production readiness is **NOT VALIDATED**.

## Known Limitations

- CEF runtime enforcement is scaffolded/incomplete unless validated on a developer machine with a local CEF SDK (`LTOR_CEF_ROOT`).
- Tor runtime is not bundled; developers install Tor separately (`LTOR_TOR_BINARY`).
- `LTOR_TOR_CONTROL_PORT` must remain unset; control port remains **NOT USED**.
- Direct clearnet fallback remains **DISABLED**; proxy bypass remains **DISABLED**.
- External browsing remains **GATED** / fail-closed.
- No signing, notarization, or GitHub release yet.

## Safety Boundaries

- Do not use Tor control port.
- Do not add direct clearnet fallback or proxy bypass.
- Do not weaken CEF default-deny policies.
- Do not read/write Keychain; no secrets/passwords/tokens handling.
- Do not add custom crypto, telemetry, analytics, or outbound commercial links.
- Do not integrate CyberHealthScore/LetheSec UI on this private-alpha.

## How to Run Locally

```sh
# Prerequisites: local CEF SDK at LTOR_CEF_ROOT, tor binary at LTOR_TOR_BINARY (both outside repo, not bundled)
export LTOR_CEF_ROOT="/Users/larborja/Developer/ltor-local-prereqs/cef/cef_binary_150.0.11+gb887805+chromium-150.0.7871.115_macosarm64"
export LTOR_TOR_BINARY="/Users/larborja/Developer/ltor-local-prereqs/tor/tor/tor"
export LTOR_RUN_TOR_RUNTIME_TESTS=1
export LTOR_PRIVATE_ALPHA_MANUAL_VALIDATION_ACKNOWLEDGED=1
export LTOR_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS=1
export LTOR_PRIVATE_ALPHA_LOCAL_APP_TOR_PROXY_SMOKE=1
export LTOR_CEF_ATTEMPT_FIRST_WINDOW=1
export LTOR_TOR_SOCKS_HOST=127.0.0.1
export LTOR_TOR_SOCKS_PORT=9050
unset CI
unset LTOR_TOR_CONTROL_PORT

./scripts/run-local-cef-demo.sh --tor-proxy-smoke-plan
./scripts/run-local-cef-demo.sh --tor-proxy-smoke-run
# Close the CEF window manually; do not browse externally.
```

No Keychain automation, no AppleScript, no `osascript` is used or required; if a Keychain prompt appears, **Deny**.

## What Not to Use It For

- Do not use for high-risk browsing.
- Do not use to hide from global passive adversaries.
- Do not use as a replacement for Tor Browser without understanding the threat model in `docs/threat-model.md` and `docs/privacy-claims.md`.

## Current Status

- Product identity: **Lethe Browser** (tagline: `Cross the river of forgetfulness. Leave no digital tracks behind.`).
- Tor bootstrap: **LIMITED OBSERVED** (`pass_limited_bootstrap_observed`).
- SOCKS readiness: **`pass_socks_ready`** (`127.0.0.1:9050` local-only).
- CEF Tor-proxy readiness: **`pass_cef_proxy_ready`** (`LTOR_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS=1`, `127.0.0.1:9050`).
- Local app Tor-proxy smoke: **`pass_local_app_tor_proxy_smoke`** (`LTOR_PRIVATE_ALPHA_LOCAL_APP_TOR_PROXY_SMOKE=1`, CEF window + local start page, no external browsing).
- Packaging-warning batch: **PREPARED** (`docs/private-alpha-standalone-packaging-warning-batch.md`).
- Local RC build batch: **PREPARED** (`docs/private-alpha-local-release-candidate-build-batch.md`).
- Local RC build record: **`local_rc_build_created_blocked`** (`docs/private-alpha-local-release-candidate-build-record.md`; unsigned/unnotarized artifact local-only; not committed/not uploaded/not GitHub release).
- Release safety audit: **PREPARED** (`docs/private-alpha-release-safety-audit-batch.md`).
- Final release branding: **PREPARED** (`docs/lethe-browser-release-branding-final-pass.md`).
- Open-source/public-release readiness: **PREPARED** (`docs/open-source-public-release-readiness-final-pass.md`).
- GitHub release draft checklist: **PREPARED** (`docs/private-alpha-github-release-draft-checklist.md`; no GitHub release created; no upload).
- Repo-public visibility preflight: **PREPARED** (`docs/repo-public-visibility-preflight.md`; no visibility change; no GitHub release; no upload).
- Morning release readiness review: **PREPARED** (`docs/private-alpha-morning-release-readiness-review.md`; default continue private testing; no GitHub release; no upload).
- External browsing/leak tests: **NOT RUN**.
- Public release: **BLOCKED** until explicit human decision.
- Downloadable app/release: **BLOCKED** until explicit human decision.
- GitHub release: **NO** — not created.
- Upload/publish: **NO** — not performed.
- Repo visibility: **PRIVATE**.

## Next Validation Steps

- Run: `./scripts/check-private-alpha-github-release-draft-checklist.sh`
- Then: `./scripts/ltor-prototype.sh private-alpha-github-release-draft-checklist-check`
- Run: `./scripts/check-repo-public-visibility-preflight.sh`
- Then: `./scripts/ltor-prototype.sh repo-public-visibility-preflight-check`
- Run: `./scripts/check-private-alpha-morning-release-readiness-review.sh`
- Then: `./scripts/ltor-prototype.sh private-alpha-morning-release-readiness-review-check`
- **Default:** continue private testing — no GitHub release, no upload, no visibility change, repo remains private.

Upstream: [private-alpha-standalone-packaging-warning-batch.md](private-alpha-standalone-packaging-warning-batch.md), [private-alpha-packaging-checklist.md](private-alpha-packaging-checklist.md), and [tor-runtime.md](tor-runtime.md).

## CI-Safe Doc Check

```sh
./scripts/ltor-prototype.sh private-alpha-standalone-packaging-warning-batch-check
./scripts/check-private-alpha-standalone-packaging-warning-batch.sh
```

Validated by `./scripts/check-private-alpha-standalone-packaging-warning-batch.sh` (doc/check only; no packaging).
