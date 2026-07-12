# Open-Source CI Safety Audit

L.T.O.R is an **experimental Tor-first privacy browser prototype** in **private alpha**. This document records a **conservative CI safety audit checkpoint** before eventual public/open-source visibility. It does **not** make the repository public, does **not** change GitHub visibility, and does **not** authorize a public downloadable release.

**Manual validation required.** This audit does not guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

## Purpose

Audit and document that **normal CI** (`.github/workflows/ci.yml`) remains safe and offline-scoped:

- CEF-free, Tor-free, network-free (beyond standard toolchain setup), signing-free, release-free
- no live Tor launch/spawn/execute/connect
- no Tor control-port query or SOCKS probing
- no network/DNS/leak tests
- no live CEF proxy apply or external browsing unlock
- no secrets/tokens required for normal CI jobs

Validated by `./scripts/check-open-source-ci-safety-audit.sh` (CI-safe).

Prototype command: `./scripts/ltor-prototype.sh open-source-ci-safety-audit-check`

## This Checkpoint Does Not

- make the repository public or change GitHub visibility
- add release, signing, or notarization automation
- change Tor runtime, CEF proxy, or external browsing behavior
- add live runtime actions to CI
- weaken existing default-deny Tor/CEF scaffolds

## Normal CI Scope (Current)

GitHub Actions workflow [`.github/workflows/ci.yml`](../.github/workflows/ci.yml) runs three Ubuntu jobs:

| Job | Script | Purpose |
|-----|--------|---------|
| UI build | `scripts/check-ui.sh` | Node/npm UI validation |
| Rust fmt and tests | `scripts/check-rust.sh` | `cargo fmt --check` and `cargo test --workspace` |
| Native placeholder build | `scripts/check-native-placeholder.sh` | CMake/C++ placeholder build smoke test |

**Allowed in normal CI:** checkout, pinned Node/Rust toolchains, `npm`/`cargo` caches, `apt-get` for build-essential/cmake on Ubuntu.

**Not run in normal CI:** CEF SDK builds, Tor spawn/connect, live network/DNS/leak tests, signing/notarization, GitHub release publish, Keychain/macOS GUI automation.

## CI Safety Checklist

| Check | Expected |
|-------|----------|
| CI does not require CEF SDK | yes |
| CI does not run CEF runtime demos | yes |
| CI does not bundle CEF SDK or Tor | yes |
| CI does not launch/spawn/execute Tor | yes |
| CI does not query Tor control port | yes |
| CI does not probe SOCKS | yes |
| CI does not run network/DNS/leak tests | yes |
| CI does not apply live CEF proxy settings | yes |
| CI does not unlock external browsing | yes |
| CI does not add direct clearnet fallback | yes |
| CI does not add proxy bypass rules | yes |
| CI does not perform signing/notarization | yes |
| CI does not publish releases | yes |
| CI does not require repository secrets/tokens | yes |
| CI does not use Keychain/AppleScript/GUI automation/lldb | yes |
| Open-source readiness checks available | yes |
| Public downloadable release ready | **no** |

## Related Readiness Checks (CI-Safe, Optional Locally)

- `./scripts/check-open-source-governance.sh`
- `./scripts/check-open-source-readiness-security-review.sh`
- `./scripts/check-open-source-readiness-docs-cleanup.sh`
- `./scripts/check-open-source-license-and-disclaimer.sh`
- `./scripts/check-open-source-ci-safety-audit.sh` (this audit)
- `./scripts/check-cef-runtime-scaffold.sh` (validates CEF remains off in CI; does not run CEF)

## Public Release Status

| Item | Status |
|------|--------|
| Repository visibility | **private** — not changed by this branch |
| Normal CI safety audit | **documented** |
| Public GitHub release automation | **not added** |
| Signed/notarized public download | **not ready** |

## Manual Notes Before Making the Repository Public

1. Run `./scripts/check-open-source-ci-safety-audit.sh` and all prior open-source readiness checks.
2. Re-review `.github/workflows/` after any CI changes before visibility change.
3. Confirm no new workflow jobs require secrets, CEF, Tor, signing, or live network tests.
4. Maintainer secret scan and legal/disclaimer review as needed.
5. Only then perform a deliberate manual visibility change.

Likely next branch: `feature/tor-runtime-private-alpha-live-spawn-planning`
