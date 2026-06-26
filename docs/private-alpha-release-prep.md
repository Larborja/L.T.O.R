# L.T.O.R Private Alpha Release Prep

L.T.O.R is a **Tor-first experimental privacy browser prototype**. This document prepares maintainers for a **private alpha GitHub Release** in a **private repository** — using a **local unsigned macOS test artifact** built by the local macOS package workflow.

**This is private alpha release prep only.** It does **not** make the project public or open-source. It does **not** create a public release. It does **not** upload artifacts automatically. It does **not** create tags automatically. It does **not** call GitHub APIs or `gh release create`.

**Package boundaries:** This prep does **not** create a signed app, notarized app, or App Store-ready product. It does **not** make the browser production ready. It **does not guarantee anonymity**. It **does not prove leak-free behavior**. It **does not prove fingerprint-proofing**. It **does not provide secure deletion**.

**Testers** must understand the app is **unsigned**, for **private testing only**, and may require **right-click → Open** on macOS.

Validated by `./scripts/check-private-alpha-release-prep.sh` (CI-safe; no network, GitHub, or signing required).

## v0.1.1 Private Alpha Release Identity

| Field | Value |
|-------|-------|
| **Release name (tag)** | `v0.1.1-private-alpha` |
| **Release title** | `L.T.O.R v0.1.1 Private Alpha` |
| **Upload method** | manual private GitHub **pre-release** upload only |
| **Automation** | none — repo scripts do not create tags, releases, or uploads |

## Purpose

After local alpha runtime validation and local unsigned macOS packaging (`docs/local-macos-alpha-package.md`), maintainers may want to share a **private alpha** build with **trusted testers** through a **private GitHub Release**.

This milestone provides:

- Safe release wording and claim boundaries
- Release notes and artifact checklist templates
- A manual upload checklist (human-performed only)
- CI-safe documentation validation

It does **not** perform uploads, tagging, or release creation.

## What This Release Prep Is and Is Not

| Is | Is not |
|----|--------|
| Private alpha release preparation docs | Public GitHub Release or open distribution |
| Templates for release notes and artifact review | Automatic upload or tag creation |
| Checklist for trusted tester handoff | Signed, notarized, or production-ready release |
| Guidance to rename local zip for private alpha | Vendored CEF SDK or Tor binaries in artifacts |
| CI-safe checker for docs/templates | Does not claim leak-free behavior |

**Manual validation required** before any private upload. **Private testing only.**

## Private Repository Assumption

- The repository is currently **private**.
- **Private GitHub Release** access follows repository access controls — not a separate security boundary.
- **Do not include secrets/tokens** in release notes, artifacts, or checksum sidecars.
- **Do not upload generated logs** containing private local paths unless intentionally reviewed and redacted.
- **Do not upload CEF SDK or Tor binaries** outside the approved generated private-alpha artifact path. The standalone artifact may include staged CEF runtime framework/helper files; this is not permission to upload the SDK tree or any Tor binary.
- A private release does **not** replace responsible disclosure, threat modeling, or manual runtime validation.
- Making the repo public later is a **separate decision** — this prep does not imply open-source publication.

## CI-Safe Checks

Normal CI and documentation validation (no upload, tags, GitHub API, or signing):

- `./scripts/check-private-alpha-release-prep.sh`
- `./scripts/ltor-prototype.sh private-alpha-release-check`
- `./scripts/ltor-prototype.sh check`

Default validation: `./scripts/check-private-alpha-release-prep.sh`

## Manual Release Preparation Sequence (v0.1.1)

Exact maintainer sequence for **`v0.1.1-private-alpha`** / **`L.T.O.R v0.1.1 Private Alpha`**. All steps are human-performed unless noted as a local script. **Do not commit** generated artifacts, checksums, or completed validation reports.

1. **Switch to clean `main`** — sync local `main` with the intended release base; confirm no unreviewed local changes in generated `build/` output.
2. **Create release prep branch** — e.g. `feature/v0.1.1-private-alpha-release-prep` (docs/scripts/templates only on this branch).
3. **Build standalone CEF package** (local maintainer machine; requires local `LTOR_CEF_ROOT`):

   ```sh
   ./scripts/build-local-macos-alpha-package.sh --build-standalone-cef
   ```

4. **Build private-alpha artifact with bundled CEF**:

   ```sh
   LTOR_INCLUDE_LOCAL_CEF_BUNDLE=1 ./scripts/build-private-alpha-artifact.sh --build
   ```

   Output: `build/private-alpha-release/` (`LTOR-macOS-private-alpha-unsigned.zip`, `BUILD-MANIFEST.txt`, `CHECKSUMS.txt`, `RELEASE-NOTES.md`, `ARTIFACT-CHECKLIST.md`).

5. **Run artifact and check scripts**:

   ```sh
   ./scripts/check-private-alpha-artifact.sh
   ./scripts/check-local-alpha-runtime-validation.sh
   ./scripts/check-local-macos-alpha-package.sh
   ./scripts/check-cef-local.sh
   ./scripts/check-cef-runtime-scaffold.sh
   ./scripts/check-local-cef-app-launcher-package.sh
   ```

6. **Run prototype and Rust validation**:

   ```sh
   ./scripts/ltor-prototype.sh check
   cargo fmt --all --check
   cargo test --workspace
   ```

7. **Optionally perform manual app launch from Terminal** (local only; not required for CI):

   ```sh
   build/local-macos-alpha-package/L.T.O.R.app/Contents/MacOS/ltor
   ```

   Observe ephemeral CEF paths, `keychain_integration_used_by_ltor: false`, clean shutdown diagnostics, and deny Chromium Safe Storage if prompted. **Do not** use AppleScript, System Events, Accessibility, Keychain automation, or lldb.

8. **Fill validation report locally** — copy `docs/templates/private-alpha-validation-report.md`, complete for this pass, store outside git or in private notes. **Do not commit** completed reports.

9. **Commit only docs/scripts/templates** on the release prep branch — never commit `build/private-alpha-release/`, CEF SDK trees, zips, checksums, or completed validation reports.

10. **After merge to `main`**, create the GitHub **pre-release manually** in the GitHub UI:
    - Tag/name: `v0.1.1-private-alpha`
    - Title: `L.T.O.R v0.1.1 Private Alpha`
    - Attach artifacts from `build/private-alpha-release/` after local review
    - Paste/customize release notes from `docs/templates/private-alpha-release-notes.md`
    - **Do not** use `gh release create`, GitHub API scripts, or tag-push automation from this repo

**Generated outputs remain gitignored** under `build/private-alpha-release/`.

## Release Artifact Expectations

Acceptable **private alpha** artifacts (created **locally**, then uploaded **manually** by a maintainer):

| Artifact | Notes |
|----------|-------|
| `LTOR-macOS-private-alpha-unsigned.zip` | Primary artifact — rename from local builder output if needed |
| `LTOR-macOS-private-alpha-unsigned.dmg` | Optional **future** — only if a separate local DMG script exists |
| `LTOR-macOS-private-alpha-unsigned.sha256.txt` | Optional checksum file generated **locally without network** |
| Release notes markdown | From `docs/templates/private-alpha-release-notes.md` |

**This branch does not create the artifact itself.** Use the private alpha artifact staging workflow:

```sh
./scripts/build-private-alpha-artifact.sh --plan
./scripts/build-private-alpha-artifact.sh --build
# Output: build/private-alpha-release/LTOR-macOS-private-alpha-unsigned.zip
```

Or build the macOS package directly:

```sh
./scripts/build-local-macos-alpha-package.sh --build-app
./scripts/build-local-macos-alpha-package.sh --zip
# Rename for private release, e.g.:
# cp build/local-macos-alpha-package/LTOR-local-macos-alpha.zip \
#    build/private-alpha-release/LTOR-macOS-private-alpha-unsigned.zip
```

See `docs/private-alpha-artifact-build.md` for checksum, release notes, and checklist staging.

Contents: local unsigned `.app` from repo-owned scripts — **not signed**, **not notarized**. Default artifacts do not bundle CEF runtime files and target the **local CEF runtime path** via `run-local-cef-demo.sh --start-page` — not Safari/default browser. With `LTOR_INCLUDE_LOCAL_CEF_BUNDLE=1`, the generated private-alpha zip may include the standalone bundled CEF `L.T.O.R.app` with `ltor-cef-runtime`, `Chromium Embedded Framework.framework`, helper app bundles, and the generated start page. Tor is **not bundled**. Brand icons (`ltor-icon-1024.png`, `favicon.png`, optional `ltor-icon.icns`) copy from `assets/brand/` when present — **brand asset only**, not a security guarantee.

## Required Validation Before Upload

Run before preparing a private GitHub Release (CEF/Tor live checks may be **not-run** if dependencies are missing):

- `./scripts/ltor-prototype.sh check`
- `./scripts/check-local-macos-alpha-package.sh`
- `./scripts/check-local-cef-app-launcher-package.sh`
- `./scripts/check-brand-icon-assets.sh`
- `./scripts/check-private-alpha-artifact.sh`
- `./scripts/build-private-alpha-artifact.sh --check-only`
- `./scripts/ltor-prototype.sh private-alpha-artifact-check`
- `./scripts/check-local-alpha-runtime-validation.sh`
- `./scripts/run-local-alpha-runtime-validation.sh --manual-plan`
- `docs/templates/private-alpha-validation-report.md` — manual bundled CEF private-alpha validation report (copy and fill; do not commit)
- `./scripts/build-local-macos-alpha-package.sh --zip` (local macOS maintainer machine)
- `cargo fmt --all --check`
- `cargo test --workspace`

Record results in `docs/templates/private-alpha-artifact-checklist.md`. Missing CEF or Tor is **not** a CI failure — document as not-run where appropriate.

## Private GitHub Release Checklist

Manual maintainer checklist (no automation in this repo):

- [ ] Confirm repository is **private**
- [ ] Confirm target branch and **git commit** for release notes
- [ ] Confirm artifact generated **locally** on maintainer machine
- [ ] Confirm artifact filename includes **private alpha** and **unsigned** (e.g. `LTOR-macOS-private-alpha-unsigned.zip`)
- [ ] Confirm **no secrets/tokens** in artifact or release notes
- [ ] Confirm **no vendored CEF SDK tree or Tor binaries**; standalone CEF runtime files may appear only inside the generated unsigned private-alpha artifact
- [ ] Confirm release notes use **safe wording** (see template)
- [ ] Confirm app is **unsigned** and **not notarized**
- [ ] Confirm tester instructions mention **macOS warning** / **right-click → Open**
- [ ] Confirm **known limitations** are listed
- [ ] Confirm **no public-release wording** (no “production ready,” “signed release,” etc.)
- [ ] Confirm **no anonymity/security overclaims**
- [ ] Complete artifact checklist template before upload
- [ ] Upload via GitHub UI manually — **do not** use repo scripts to call GitHub API

## Release Notes Requirements

Use `docs/templates/private-alpha-release-notes.md`. Must include:

- Release type: **private alpha**
- Target audience: **trusted testers only**
- Artifact list with unsigned macOS zip
- Validation summary (commands run; not-run items noted)
- Installation/opening notes for unsigned macOS app
- Known limitations and claim boundary reminder
- Tester feedback request
- **No-overclaim warning**

Print template: `./scripts/ltor-prototype.sh private-alpha-release-notes`

## Artifact Naming Convention

Recommended private alpha names:

- **Zip:** `LTOR-macOS-private-alpha-unsigned.zip`
- **Checksum (optional):** `LTOR-macOS-private-alpha-unsigned.sha256.txt`
- **DMG (future only):** `LTOR-macOS-private-alpha-unsigned.dmg`

Include version or commit in release title/notes, not necessarily in filename. Never use names implying signed, notarized, or public production release.

## macOS Unsigned App Warning

Testers should expect:

- macOS **Gatekeeper** may block unsigned local apps
- First launch: **right-click → Open**, or System Settings → Privacy & Security → Open Anyway
- Launcher is a **local unsigned shell** unless a future build links real binaries
- **Private testing only** — **not production ready** — **does not guarantee anonymity**

## Tester Instructions

Share with trusted testers only:

1. Download artifact from **private GitHub Release** (repository access required)
2. Verify checksum if provided (optional local `shasum -a 256`)
3. Unzip and open `L.T.O.R.app` using **right-click → Open** if macOS warns
4. Read `Contents/Resources/README-LOCAL-ALPHA.txt` inside the app
5. Install **Tor** separately for runtime testing. Install **CEF SDK** only for developer rebuilds or default repo-local CEF testing; standalone private-alpha artifacts may already include CEF runtime files.
6. Run manual validation per `docs/local-alpha-runtime-validation.md` and `docs/templates/private-alpha-validation-report.md`; report pass/fail/not-run
7. Do **not** use for high-risk browsing — **not intended for high-risk browsing**
8. Report issues privately — do not publicly disclose sensitive findings before maintainer review

## Security and Privacy Claim Boundaries

Release notes and tester comms must preserve:

- does not guarantee anonymity
- does not claim leak-free behavior
- does not claim fingerprint-proofing
- does not provide secure deletion
- does not claim to be untraceable
- not production ready
- not intended for high-risk browsing
- not signed
- not notarized
- not App Store ready
- not audited
- not formally verified
- **private alpha** / **private testing only**

Approved phrases: experimental prototype, local unsigned macOS test artifact, manual validation required, best-effort cleanup, reduces traceability, responsible disclosure.

## Known Limitations

- No automated release/upload/tag scripts in this repository
- Artifact is local unsigned package — not a signed release
- CEF enforcement remains scaffolded unless proven locally
- Tor and the CEF SDK tree are not bundled; standalone artifacts may include copied CEF runtime framework/helper files under the unsigned `.app`
- Private repo access is not a strong anonymity boundary
- **Manual validation required** for runtime privacy behavior
- Storage cleanup is **best-effort cleanup** only
- Fingerprint protections **reduce fingerprinting surface** — not fingerprint-proof
- Checksum generation is optional and local-only — no network required

## Failure Handling

If private release prep fails or is blocked:

1. Do **not** upload until checklist is complete
2. Regenerate artifact locally after fixes
3. Update release notes with honest limitations
4. Record failures in artifact checklist template
5. Do not rewrite blocked validation as success
6. A private alpha pass does **not** guarantee anonymity

## Recommended Next Phase

After v0.1.1 private alpha release prep:

- `feature/tor-runtime-supervision-plan` — Tor supervision lifecycle, browsing gates, scaffold diagnostics (`docs/tor-runtime-supervision-plan.md`; Tor not launched in normal CI)
- `feature/linux-alpha-package-scaffold` — Linux package research (future)
- `feature/windows-alpha-package-scaffold` — Windows portable package research (future)

Signing/notarization research remains a **separate future branch** — not signed; not notarized today.

## Related Documents

- `docs/local-macos-alpha-package.md` — build local unsigned `.app` / `.zip` (local CEF launcher path; brand icons)
- `assets/brand/README.md` — brand icon assets for README/docs/package
- `docs/private-alpha-artifact-build.md` — local private alpha artifact staging workflow
- `docs/local-alpha-runtime-validation.md` — validation before packaging
- `docs/tor-runtime-supervision-plan.md` — Tor supervision lifecycle and browsing gate plan
- `docs/prototype-release-prep.md` — general release prep boundaries
- `docs/templates/private-alpha-release-notes.md` — release notes template
- `docs/templates/private-alpha-artifact-checklist.md` — artifact checklist template

## Checker

CI-safe validation: `./scripts/check-private-alpha-release-prep.sh`
