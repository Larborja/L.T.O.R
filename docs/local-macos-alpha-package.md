# L.T.O.R Local macOS Alpha Package

L.T.O.R is a **Tor-first experimental privacy browser prototype**. This document describes how to build a **local unsigned macOS package** (`.app` bundle and optional `.zip`) for **private/developer testing** on your Mac.

**This is a local unsigned package workflow.** It is **not a public release**. It is **not signed**. It is **not notarized**. It is **not App Store ready**. It is **not production ready**. It **does not guarantee anonymity**. It **does not prove leak-free behavior**. It **does not prove fingerprint-proofing**. It **does not provide secure deletion**.

**Manual validation required.** Run local alpha runtime validation (`docs/local-alpha-runtime-validation.md`) before relying on this package for meaningful testing. macOS may warn when opening unsigned local apps — use right-click → Open if needed.

Validated by `./scripts/check-local-macos-alpha-package.sh` (CI-safe).  
Built locally via `./scripts/build-local-macos-alpha-package.sh` (default: `--check-only`).

## Purpose

After local alpha runtime validation, developers may want a **local unsigned `.app`** that is more useful than the earlier macOS packaging scaffold placeholder, while still staying safe:

- Local-only output under `build/local-macos-alpha-package/` (gitignored)
- Repo-owned launcher scripts and safety/readme resources
- Optional local `.zip` for private handoff to another folder on the same machine
- No signing, notarization, DMG public release, tags, uploads, or network calls

This workflow builds on `docs/macos-packaging-scaffold.md` and `docs/local-alpha-runtime-validation.md`.

## What This Package Is and Is Not

| Is | Is not |
|----|--------|
| Local unsigned `.app` for developer testing | Signed or notarized release |
| Private/local test output only | Public GitHub Release or App Store artifact |
| Shell launcher + bundled safety/readme resources | Production-ready browser binary |
| Optional local `.zip` archive | DMG installer for wide distribution |
| Documents CEF/Tor as external dependencies | Bundled CEF SDK or Tor binaries |

Passing the package build **does not guarantee anonymity** or leak-free behavior. Storage cleanup in the prototype remains **best-effort cleanup** only.

## Local Prerequisites

| Requirement | Notes |
|-------------|-------|
| **macOS developer machine** | Recommended for running the `.app`; bundle layout can be generated on other Unix systems for testing |
| **Shell tools** | `sh`, `mkdir`, `cat`, `chmod`; `zip` optional for `--zip` |
| **Local repo checkout** | This repository cloned locally |
| **Optional local CEF SDK** | Outside repo or via `LTOR_CEF_ROOT` — see `apps/desktop/cef/README.md` |
| **Optional local Tor** | On `PATH` or via `LTOR_TOR_BINARY` — see `docs/tor-runtime.md` |
| **No vendored CEF SDK** | CEF is never committed or bundled by this workflow |
| **No vendored Tor binaries** | Tor is never committed or bundled by this workflow |
| **No secrets/tokens/signing credentials** | Do not add signing or notarization credentials to the repo |

## CI-Safe Checks

Normal CI and doc validation:

- `./scripts/check-local-macos-alpha-package.sh`
- `./scripts/ltor-prototype.sh local-macos-package-check`
- `./scripts/ltor-prototype.sh check`

Default builder mode: `./scripts/build-local-macos-alpha-package.sh --check-only`

## Local Package Build Flow

On a macOS developer machine after recording local runtime validation:

1. **Run local alpha runtime validation checks** — `./scripts/run-local-alpha-runtime-validation.sh --check-only` (CI-safe) and manual plan as needed
2. **Review build plan** — `./scripts/build-local-macos-alpha-package.sh --plan`
3. **Build local unsigned `.app`** — `./scripts/build-local-macos-alpha-package.sh --build-app`
4. **Optional local `.zip`** — `./scripts/build-local-macos-alpha-package.sh --zip`
5. **Test locally** — open `build/local-macos-alpha-package/L.T.O.R.app` (expect unsigned-app warning)
6. **Record results** — update `docs/templates/local-alpha-runtime-validation-results.md` copy if packaging affects testing
7. **Clean when done** — `./scripts/build-local-macos-alpha-package.sh --clean` (normal file removal only; not secure deletion)

Do **not** sign, notarize, upload, tag, or call the network. **Do not upload** release artifacts.

## App Bundle Layout

Expected output under `build/local-macos-alpha-package/`:

- `L.T.O.R.app` with `Contents/Info.plist`, `Contents/MacOS/ltor`, and `Contents/Resources/`

```text
build/local-macos-alpha-package/
  L.T.O.R.app/
    Contents/
      Info.plist
      MacOS/
        ltor                    # local unsigned shell launcher
      Resources/
        README-LOCAL-ALPHA.txt  # safety and boundary notice
        start.html              # local alpha start page (generated or bundled)
        cef/DEPENDENCY-NOTES.txt
        tor/DEPENDENCY-NOTES.txt
  LTOR-local-macos-alpha.zip    # optional; --zip only
  BUILD-NOTES.txt
```

**CEF and Tor are not vendored** by this branch. Resource notes explain external installation only.

## Optional Local Archive

When `--zip` is explicitly passed:

- Creates `build/local-macos-alpha-package/LTOR-local-macos-alpha.zip`
- Requires or builds the local `.app` first
- **Local/private test output only** — not a public release
- No network calls, no upload, no release readiness claim

## Runtime Dependency Boundaries

| Dependency | Policy |
|------------|--------|
| CEF SDK | Not bundled; install locally for future linked runtime builds |
| Tor | Not bundled; install locally for runtime validation |
| Signing keys | Never used in this workflow |
| Notarization | Not performed |

See `docs/runtime-leak-validation.md` and `docs/security-threat-model-alpha.md` for claim boundaries.

## Validation Before Packaging

Recommended before `--build-app`:

- `./scripts/run-local-alpha-runtime-validation.sh --detect`
- `./scripts/run-local-alpha-runtime-validation.sh --manual-plan`
- Record pass/fail/not-run in the results template
- `./scripts/ltor-prototype.sh check` (CI-safe)

Packaging does not replace manual runtime validation.

## Running the Local Package

```sh
open build/local-macos-alpha-package/L.T.O.R.app
# or
./build/local-macos-alpha-package/L.T.O.R.app/Contents/MacOS/ltor
```

**Expected behavior for unsigned local test output:**

- macOS may show an unidentified-developer or security warning
- Use **right-click → Open** the first time if Gatekeeper blocks launch
- Launcher prints safety notice and prototype status — not a full CEF browser yet unless separately built and linked
- **Local testing only.** **Not production ready.** **Does not guarantee anonymity.**

## Known Limitations

- Launcher is a shell script placeholder unless a future branch links a real binary
- CEF SDK and Tor are not included in the `.app`
- No code signing or notarization — macOS warnings are expected
- No DMG in this workflow (unsigned local `.zip` only if requested)
- **Manual validation required** for privacy/leak behavior
- **Best-effort cleanup** in prototype policy — not secure deletion
- Fingerprint protections **reduce fingerprinting surface** — not fingerprint-proof
- **Not intended for high-risk browsing**
- Generated output under `build/` is gitignored — do not commit

## Security and Privacy Claim Boundaries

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
- local unsigned package for private/developer testing only

## Failure Handling

If build or local run fails:

1. Read `build/local-macos-alpha-package/BUILD-NOTES.txt` if present
2. Re-run `--plan` and confirm prerequisites
3. Run `./scripts/build-local-macos-alpha-package.sh --clean` and rebuild
4. File issues with build log — do not claim packaging success without local verification
5. Missing CEF/Tor is **not** a CI failure — document as `not-run` in validation results

## Recommended Next Phase

**Next branch:** `feature/private-alpha-release-prep` (see `docs/private-alpha-release-prep.md`)

After local unsigned package testing is documented on at least one macOS machine, use private alpha release prep for **manual private GitHub Release** upload — no repo automation.

Future research branches (not complete today):

- `feature/linux-alpha-package-scaffold`
- `feature/windows-alpha-package-scaffold`

Private alpha release prep must retain explicit warnings — no public signed/notarized release in this phase.

## Related Documents

- `docs/local-alpha-runtime-validation.md` — local runtime validation before packaging
- `docs/macos-packaging-scaffold.md` — earlier packaging scaffold
- `docs/alpha-hardening-checklist.md` — docs/scaffold roadmap completion
- `docs/prototype-release-prep.md` — release artifact boundaries
- `docs/private-alpha-release-prep.md` — private alpha GitHub Release prep
- `docs/prototype-roadmap.md` — milestone tracking

## Commands

| Command | Role |
|---------|------|
| `./scripts/check-local-macos-alpha-package.sh` | CI-safe doc/build-script validator |
| `./scripts/build-local-macos-alpha-package.sh --check-only` | Default CI-safe check |
| `./scripts/build-local-macos-alpha-package.sh --plan` | Print local build plan |
| `./scripts/build-local-macos-alpha-package.sh --build-app` | Build unsigned `.app` |
| `./scripts/build-local-macos-alpha-package.sh --zip` | Create local `.zip` |
| `./scripts/build-local-macos-alpha-package.sh --clean` | Remove `build/local-macos-alpha-package/` |
