# L.T.O.R Private Alpha Artifact Build

L.T.O.R is a **Tor-first experimental privacy browser prototype**. This document describes the **local private alpha release artifact workflow** — staging files under `build/private-alpha-release/` for a human maintainer to **manually upload** to a **private GitHub Release**.

**Private alpha** — **private testing only** — **local unsigned package**. This workflow **does not guarantee anonymity**. It is **not production ready**. Artifacts are **not signed** and **not notarized**.

Validated by `./scripts/check-private-alpha-artifact.sh` (CI-safe). Built locally via `./scripts/build-private-alpha-artifact.sh` (default: `--check-only`).

## Purpose

After local alpha runtime validation, macOS package build, and private alpha release prep (`docs/private-alpha-release-prep.md`), maintainers need a **single staging directory** with:

- Renamed macOS zip artifact
- Local checksum file
- Release notes copy from template
- Artifact checklist copy from template
- Optional build manifest
- Optional standalone bundled CEF `L.T.O.R.app` contents when explicitly requested

This supports **manual private GitHub pre-release upload** — not automated release creation.

## v0.1.1 Private Alpha Release Identity

| Field | Value |
|-------|-------|
| **Release name (tag)** | `v0.1.1-private-alpha` |
| **Release title** | `L.T.O.R v0.1.1 Private Alpha` |
| **Upload** | manual GitHub pre-release UI only — no repo tag/release automation |

**Generated outputs** under `build/private-alpha-release/` remain **gitignored**. Maintain clean shutdown diagnostics, ephemeral CEF paths, and `keychain_integration_used_by_ltor: false` in local manual validation only — not production guarantees.

## What This Workflow Is and Is Not

| Is | Is not |
|----|--------|
| Local artifact staging for private alpha | Public release or open distribution |
| Checksum + release notes + checklist generation | Automatic GitHub Release or tag creation |
| Reuses local macOS package builder | Signed, notarized, or App Store-ready product |
| Manual upload instructions for maintainers | GitHub API calls, `gh release create`, or upload scripts |
| CI-safe documentation validation | Vendored CEF SDK tree or Tor binaries |
| Opt-in standalone CEF runtime bundle in generated `build/` artifact | Signing, notarization, or production release packaging |

**Manual validation required** before any upload. **Private testing only.**

## Prerequisites

Before `--build` on a maintainer machine:

1. Complete local alpha runtime validation where possible — see `docs/local-alpha-runtime-validation.md`
2. Confirm brand assets exist — `./scripts/check-brand-icon-assets.sh`
3. Confirm private alpha release prep — `./scripts/check-private-alpha-release-prep.sh`
4. Run CI-safe checks — `./scripts/ltor-prototype.sh check`
5. macOS maintainer machine for `--build` (package zip step uses local zip tooling)

**CEF SDK and Tor are external** for normal checks and default package builds. Use `LTOR_INCLUDE_LOCAL_CEF_BUNDLE=1` to stage a standalone CEF runtime bundle into the zip at build time (local SDK required; output stays under `build/` only).

```sh
LTOR_INCLUDE_LOCAL_CEF_BUNDLE=1 ./scripts/build-private-alpha-artifact.sh --build
```

When `LTOR_INCLUDE_LOCAL_CEF_BUNDLE=1`, the artifact zip must contain `L.T.O.R.app` with `Contents/MacOS/ltor-cef-runtime`, `Contents/Frameworks/Chromium Embedded Framework.framework`, CEF helper app bundles, and the generated start page at `Contents/Resources/ltor-start-page.html`. Tor is still **not** bundled. The artifact remains **unsigned** and **not notarized**. Bundled CEF launch uses local ephemeral profile/cache paths under ignored `build/` or temp directories (`keychain_integration_used_by_ltor: false`). If macOS prompts for Chromium Safe Storage or Keychain access, private-alpha testers should **deny** it. L.T.O.R does not implement Keychain access or password handling in this path.

Missing CEF/Tor is **not** a CI failure.

## Generated Files

When `./scripts/build-private-alpha-artifact.sh --build` succeeds:

```text
build/private-alpha-release/
  LTOR-macOS-private-alpha-unsigned.zip   # primary private alpha artifact
  CHECKSUMS.txt                           # shasum -a 256 (local generation)
  RELEASE-NOTES.md                        # from docs/templates/private-alpha-release-notes.md
  ARTIFACT-CHECKLIST.md                   # from docs/templates/private-alpha-artifact-checklist.md
  BUILD-MANIFEST.txt                      # optional local build metadata (no secrets)
```

Output is **gitignored**. **Do not commit** generated outputs or release staging files.

### Standalone bundled CEF zip contents

When `LTOR_INCLUDE_LOCAL_CEF_BUNDLE=1` and `LTOR_CEF_ROOT` points to a local macOS CEF SDK, the private alpha zip is expected to include:

```text
LTOR-macOS-private-alpha-unsigned.zip
  L.T.O.R.app/
    Contents/
      MacOS/
        ltor
        ltor-cef-runtime
      Frameworks/
        Chromium Embedded Framework.framework/
        ltor-cef-runtime Helper.app/
        ltor-cef-runtime Helper (Alerts).app/
        ltor-cef-runtime Helper (GPU).app/
        ltor-cef-runtime Helper (Plugin).app/
        ltor-cef-runtime Helper (Renderer).app/
      Resources/
        ltor-start-page.html
        ltor-local-cef-launcher.sh
  BUILD-NOTES.txt
```

The CEF SDK source tree under `third_party_local/cef/` remains local and ignored by Git. The artifact contains only the staged app runtime files needed for this unsigned private-alpha package.

The builder and checker print diagnostics for:

- whether bundled CEF was requested
- whether bundled CEF was included
- whether the CEF framework was detected
- CEF helper app count
- generated start page path
- artifact zip path
- build manifest path
- checksum path

## Artifact Naming Convention

| File | Name |
|------|------|
| Primary zip | `LTOR-macOS-private-alpha-unsigned.zip` |
| Checksums | `CHECKSUMS.txt` |
| Release notes | `RELEASE-NOTES.md` |
| Checklist | `ARTIFACT-CHECKLIST.md` |

The name includes **private alpha** and **unsigned** to avoid confusion with signed or public releases.

## Checksum Behavior

- Generated locally with `shasum -a 256` when available
- Written to `CHECKSUMS.txt` alongside the zip in `build/private-alpha-release/`
- **No network calls** — offline checksum for maintainer verification only
- Testers may verify after manual download from private GitHub Release

## Release Notes Behavior

- Copied from `docs/templates/private-alpha-release-notes.md`
- Written to `build/private-alpha-release/RELEASE-NOTES.md`
- Includes generation comment with git commit (short hash only)
- **Maintainer must customize** before upload (dates, validation results, commit)

## Artifact Checklist Behavior

- Copied from `docs/templates/private-alpha-artifact-checklist.md`
- Written to `build/private-alpha-release/ARTIFACT-CHECKLIST.md`
- Maintainer completes before manual upload

## Manual Private Alpha Validation Report

For bundled CEF private-alpha testing, maintainers copy `docs/templates/private-alpha-validation-report.md` and record:

- branch / commit SHA, date/time, macOS version, architecture
- artifact path, checksum file path, app launch path
- bundled CEF included, helper app count, generated start page path
- ephemeral CEF profile/cache/root-cache path labels
- `ephemeral_profile_enabled: true`, `keychain_integration_used_by_ltor: false`
- Chromium Safe Storage prompt result: **denied** / not shown
- manual window open/close and **clean shutdown diagnostics** (`close_requested`, `cef_shutdown_called`, `shutdown_clean`)
- external browsing disabled/deferred; Tor not launched
- no AppleScript/System Events/Accessibility automation; no signing/notarization; no secrets

**Manual GUI launch is not required in CI.** Normal checks validate docs/template presence and conservative wording only.

### Manual test sequence (summary)

1. `./scripts/build-local-macos-alpha-package.sh --build-standalone-cef`
2. `LTOR_INCLUDE_LOCAL_CEF_BUNDLE=1 ./scripts/build-private-alpha-artifact.sh --build`
3. `./scripts/check-private-alpha-artifact.sh`
4. Launch manually: `build/local-macos-alpha-package/L.T.O.R.app/Contents/MacOS/ltor`
5. Deny Chromium Safe Storage if prompted; close window manually; capture stdout
6. Do not commit `build/` outputs or completed reports

Print template: `./scripts/ltor-prototype.sh private-alpha-validation-report`

See `docs/local-alpha-runtime-validation.md` (Manual Private Alpha Bundled CEF Validation Pass).

## Manual GitHub Release Upload Instructions

**Repo scripts do not create tags, releases, or uploads.**

Maintainer steps (GitHub UI only):

1. Run `./scripts/build-private-alpha-artifact.sh --build`
2. Review and customize `RELEASE-NOTES.md` and `ARTIFACT-CHECKLIST.md`
3. Confirm repository is **private** and validation checklist is complete
4. In GitHub: **Releases → Draft a new release** (private repository)
5. Create tag/name manually in UI if desired (not via repo scripts)
6. Upload `LTOR-macOS-private-alpha-unsigned.zip`
7. Optionally attach `CHECKSUMS.txt`
8. Paste customized release notes body
9. Publish **private** release to trusted testers only

**Do not** use `gh release create`, GitHub API tokens in scripts, or repo automation for upload.

## Private Repository Assumption

- Repository is expected to remain **private** during private alpha testing
- Release access follows repository permissions — not a separate security boundary
- **Do not include secrets/tokens** in artifacts, checksums, or release notes
- Making the repo public is a **separate decision** — see `docs/open-source-governance.md`

## macOS Unsigned Warning

- Artifact contains **unsigned**, **not notarized** `L.T.O.R.app`
- macOS may show unidentified-developer warning — testers use **right-click → Open**
- **Not App Store ready**. **Not production ready**.

## CEF/Tor Dependency Warning

- Default `--build-app` artifacts do **not** bundle CEF runtime files
- `LTOR_INCLUDE_LOCAL_CEF_BUNDLE=1` copies local CEF runtime framework/helper files into the generated unsigned `build/` artifact only
- The CEF SDK source tree stays local and ignored; do **not** upload or commit `third_party_local/cef/`
- Tor is **NOT bundled** in any private alpha artifact
- Testers install Tor separately for runtime validation
- See `docs/local-macos-alpha-package.md`, `apps/desktop/cef/README.md`, `docs/tor-runtime.md`

## Validation Commands

CI-safe (no build, no upload):

```sh
./scripts/check-private-alpha-artifact.sh
./scripts/build-private-alpha-artifact.sh --check-only
./scripts/ltor-prototype.sh private-alpha-artifact-check
./scripts/ltor-prototype.sh check
```

Local maintainer build (opt-in):

```sh
./scripts/build-private-alpha-artifact.sh --plan
./scripts/build-private-alpha-artifact.sh --build
LTOR_INCLUDE_LOCAL_CEF_BUNDLE=1 ./scripts/build-private-alpha-artifact.sh --build
./scripts/ltor-prototype.sh build-private-alpha-artifact
./scripts/build-private-alpha-artifact.sh --clean
```

## Failure Handling

| Issue | Action |
|-------|--------|
| Package zip build fails | Run `./scripts/build-local-macos-alpha-package.sh --build-app` and `--zip` separately; read BUILD-NOTES |
| `shasum` missing | Install/use macOS shasum or generate checksum manually offline |
| CEF/Tor missing locally | Expected for CI-safe checks and default package shell — document as not-run; not a CI failure |
| `LTOR_INCLUDE_LOCAL_CEF_BUNDLE=1` fails | Confirm `LTOR_CEF_ROOT`, macOS CEF framework layout, CMake, and Cargo; do not fake success |
| Upload attempted via script | **Out of scope** — use GitHub UI only |
| Unsafe wording in notes | Re-read templates and claim boundaries below |

Run `./scripts/build-private-alpha-artifact.sh --clean` and rebuild if staging directory is corrupted.

## Claim Boundaries

- **Private alpha** / **experimental prototype** / **local unsigned package**
- **Manual validation required**
- **Does not guarantee anonymity**
- **Does not claim leak-free behavior** or fingerprint-proofing
- **Best-effort cleanup** — does not provide secure deletion
- **Not production ready** — **not intended for high-risk browsing**
- **Not signed**. **Not notarized**. **Not App Store ready**.
- Brand icons are **brand assets only** — see `assets/brand/README.md`

Do **not** describe artifacts as: untraceable, guaranteed anonymous, leak-free, fingerprint-proof, production ready, battle-tested, military-grade, audited, formally verified, signed release, notarized release, or App Store ready.

## Recommended Next Phase

After private alpha artifact handoff to trusted testers:

- `feature/v0.1.1-private-alpha-release-prep` — v0.1.1 release docs/templates/checks (`v0.1.1-private-alpha` / `L.T.O.R v0.1.1 Private Alpha`; manual GitHub pre-release upload only)
- `feature/linux-alpha-package-scaffold` — Linux package research (future)
- `feature/windows-alpha-package-scaffold` — Windows portable package research (future)
- Deeper CEF runtime linking and Tor supervision (separate branches)
- Optional local DMG research — **not signed/notarized** in this phase

## Related Documents

- `docs/private-alpha-release-prep.md` — private alpha release prep overview
- `docs/templates/private-alpha-release-notes.md` — release notes template
- `docs/templates/private-alpha-artifact-checklist.md` — artifact checklist template
- `docs/local-alpha-runtime-validation.md` — local runtime validation workflow
- `docs/local-macos-alpha-package.md` — local unsigned macOS package builder
- `assets/brand/README.md` — brand icon assets
- `docs/prototype-roadmap.md` — milestone tracking (`feature/private-alpha-release-artifact`, `feature/private-alpha-standalone-artifact`)

## Commands

| Command | Role |
|---------|------|
| `./scripts/check-private-alpha-artifact.sh` | CI-safe workflow validator |
| `./scripts/build-private-alpha-artifact.sh --check-only` | Default CI-safe check |
| `./scripts/build-private-alpha-artifact.sh --plan` | Print artifact build plan |
| `./scripts/build-private-alpha-artifact.sh --build` | Stage private alpha artifacts locally |
| `./scripts/build-private-alpha-artifact.sh --clean` | Remove `build/private-alpha-release/` |
| `./scripts/ltor-prototype.sh private-alpha-artifact-check` | Launcher wrapper for checker |
| `./scripts/ltor-prototype.sh private-alpha-artifact-plan` | Launcher wrapper for plan |
| `./scripts/ltor-prototype.sh build-private-alpha-artifact` | Launcher wrapper for build |
