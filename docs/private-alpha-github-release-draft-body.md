# Lethe Browser Private-Alpha GitHub Release Draft Body — Template

Lethe Browser: Cross the river of forgetfulness. Leave no digital tracks behind.

**DRAFT TEMPLATE ONLY** — copy into a future GitHub release draft **only after explicit human approval**. This file is **not** a published release. **No GitHub release was created on the checklist branch.**

---

## Title suggestion

`Lethe Browser private alpha RC — unsigned local test build`

---

## Private-alpha warning

> **Lethe Browser Private Alpha — Local Testing Only**
>
> This build is **unsigned**, **unnotarized**, and for **private-alpha local testing only**.
> It is **not production-ready**.
> It **does not guarantee anonymity**.
> It is **not leak-proof**.
> It is **not intended for high-risk browsing**.
> External browsing and leak tests have **not been run**.
> Tor bootstrap (`pass_limited_bootstrap_observed`), SOCKS readiness (`pass_socks_ready`), CEF proxy readiness (`pass_cef_proxy_ready`), and local app smoke (`pass_local_app_tor_proxy_smoke`) have been **staged/recorded locally**, but that is **not an anonymity guarantee**, **not a leak-proof claim**, and **not a safety guarantee**.
> **Public release remains BLOCKED.** **Repo remains private** unless separately and explicitly changed by a maintainer.
> Do **not** use this build to browse external websites with sensitive content.

---

## What this build is

- An **experimental Tor-first privacy browser prototype** (formerly L.T.O.R; user-facing name **Lethe Browser**).
- A **maintainer-local unsigned RC zip** produced under ignored output (`local_rc_build_created_blocked`).
- A **repo-local CEF launcher package** (`L.T.O.R.app` internal bundle name) — CEF SDK and Tor are **not bundled** in the default RC path.
- **Private-alpha only** — not a public production release.

## What has been staged/recorded

| Topic | Status |
|-------|--------|
| Tor bootstrap | LIMITED OBSERVED — `pass_limited_bootstrap_observed` |
| SOCKS readiness | `pass_socks_ready` — `127.0.0.1:9050` local-only |
| CEF Tor-proxy readiness | `pass_cef_proxy_ready` |
| Local app Tor-proxy smoke | `pass_local_app_tor_proxy_smoke` — local start page; no external browsing |
| Packaging warnings | PREPARED |
| Release safety audit | PREPARED |
| Release branding | PREPARED |
| Public-release readiness review | PREPARED (checklist only; no public action) |

This is **not** proof of anonymity, leak safety, or production readiness.

## What is not validated

- External browsing (beyond local locked start page) — **NOT RUN**
- IP/DNS/WebRTC leak tests — **NOT RUN**
- Anonymity — **NOT VALIDATED**
- Leak safety — **NOT VALIDATED**
- Production readiness — **NOT VALIDATED**
- High-risk browsing safety — **NOT VALIDATED**

## Known limitations

- Unsigned and unnotarized macOS app — Gatekeeper may block or warn.
- CEF runtime requires local SDK (`LTOR_CEF_ROOT`) on developer machines.
- Tor requires separate local install (`LTOR_TOR_BINARY`).
- Control port remains **NOT USED**; direct clearnet fallback **DISABLED**; proxy bypass **DISABLED**.
- Internal `ltor` / `L.T.O.R` identifiers may remain in scripts/env/bundle names during private alpha.

## Safety boundaries

- Do not use Tor control port.
- Do not add direct clearnet fallback or proxy bypass.
- Do not weaken default-deny CEF policies.
- Do not integrate CyberHealthScore or LetheSec UI.
- Do not add telemetry, analytics, or outbound commercial links.

## Artifact information (placeholder — fill at release time)

| Field | Value |
|-------|-------|
| Artifact name | `Lethe-Browser-private-alpha-rc-unsigned.zip` |
| Expected path (local) | `build/private-alpha-release-candidate/Lethe-Browser-private-alpha-rc-unsigned.zip` |
| Recorded SHA-256 | `2615c32480896cd48aa80281896c0ff57d2b496c16f4c68140177b1cc04ab2ec` |
| Size (bytes, recorded) | `9984` |
| Signed | **NO** |
| Notarized | **NO** |
| Committed to git | **NO** |

Rebuild locally with `./scripts/build-private-alpha-local-rc.sh --build` if needed; re-verify checksum before any future upload.

## Verification placeholder

Before any future upload, maintainer must:

1. Regenerate or verify local RC artifact locally.
2. Confirm SHA-256 matches recorded value or update the RC record.
3. Confirm artifact is **not** committed to git.
4. Complete [private-alpha-human-release-approval-gates.md](private-alpha-human-release-approval-gates.md).
5. Follow [private-alpha-github-release-artifact-instructions.md](private-alpha-github-release-artifact-instructions.md).

## What not to use this for

- High-risk browsing or sensitive content.
- Claiming anonymity, untraceability, or leak-proof behavior.
- Production or public distribution without separate review.
- Replacing Tor Browser without understanding the threat model.

## Next validation steps

- Default: **continue private testing** — no release.
- Optional future: `feature/repo-public-visibility-preflight` (visibility preflight only).
- Optional future: `feature/private-alpha-github-release-draft-preflight` (only after explicit human approval for publication).

---

Validated by `./scripts/check-private-alpha-github-release-draft-checklist.sh` (template only; no release created).
