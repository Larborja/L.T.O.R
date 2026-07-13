# L.T.O.R Local macOS Alpha Package

L.T.O.R is a **Tor-first experimental privacy browser prototype**. This document describes how to build a **local unsigned macOS package** (`.app` bundle and optional `.zip`) for **private/developer testing** on your Mac.

**This is a local unsigned package workflow.** It is **not a public release**. It is **not signed**. It is **not notarized**. It is **not App Store ready**. It is **not production ready**. It **does not guarantee anonymity**. It **does not prove leak-free behavior**. It **does not prove fingerprint-proofing**. It **does not provide secure deletion**.

**Manual validation required.** Run local alpha runtime validation (`docs/local-alpha-runtime-validation.md`) before relying on this package for meaningful testing. macOS may warn when opening unsigned local apps — use right-click → Open if needed.

Validated by `./scripts/check-local-macos-alpha-package.sh` and `./scripts/check-local-cef-app-launcher-package.sh` (CI-safe).  
Built locally via `./scripts/build-local-macos-alpha-package.sh` (default: `--check-only`).

## Local CEF launcher path

**Previous behavior:** early package shells could open `start.html` in Safari or the default browser via `open start.html`.

**Current behavior (`feature/local-cef-app-launcher-package`):** `Contents/MacOS/ltor` execs `Contents/Resources/ltor-local-cef-launcher.sh`, which:

1. Locates the repository checkout (or uses `LTOR_REPO_ROOT` / bundled hint)
2. Detects local CEF SDK prerequisites (external — **CEF SDK is still external** and must be configured separately)
3. Attempts **`scripts/run-local-cef-demo.sh --start-page`** (existing local CEF demo/start-page path)
4. Falls back to **`--run`** only if `--start-page` fails
5. **Does not open Safari/default browser** as the primary launch path
6. **Fails with clear instructions** if CEF is missing — no fake successful launch

Tor is still external and must be installed/configured separately. **Manual validation required.**

## Purpose

After local alpha runtime validation, developers may want a **local unsigned `.app`** that is more useful than the earlier macOS packaging scaffold placeholder, while still staying safe:

- Local-only output under `build/local-macos-alpha-package/` (gitignored)
- Repo-owned launcher scripts and safety/readme resources
- Optional local `.zip` for private handoff to another folder on the same machine
- No signing, notarization, DMG public release, tags, uploads, or network calls

This workflow builds on `docs/macos-packaging-scaffold.md`, `docs/local-alpha-runtime-validation.md`, [macos-private-alpha-tor-enabled-package.md](macos-private-alpha-tor-enabled-package.md) (private-alpha Tor-enabled package planning checkpoint; diagnostics/check-only; not a public release), [private-alpha-local-package-manual-validation.md](private-alpha-local-package-manual-validation.md) (private-alpha local package manual validation checkpoint; diagnostics/check-only; not a public release), [private-alpha-usage.md](private-alpha-usage.md) (private-alpha usage guidance; doc-check only; not a public release), and [private-alpha-release-readiness-review.md](private-alpha-release-readiness-review.md) (release-readiness review; doc-check only; public release not ready by default), and [private-alpha-distribution-blockers.md](private-alpha-distribution-blockers.md) (distribution blockers checklist; doc-check only; public release blocked), and [private-alpha-final-review-notes.md](private-alpha-final-review-notes.md) (final private-alpha review notes; doc-check only; ready for local runbook planning; public release not ready), and [private-alpha-local-package-runbook.md](private-alpha-local-package-runbook.md) (local private-alpha package runbook; doc-check only; manual validation required; public release not ready), and [private-alpha-local-package-validation-results.md](private-alpha-local-package-validation-results.md) (local package validation-results scaffold; doc-check only; results default NOT RUN; public release not ready), and [private-alpha-local-package-first-run-notes.md](private-alpha-local-package-first-run-notes.md) (local package first-run notes scaffold; doc-check only; first run default NOT RUN; public release not ready), and [private-alpha-local-app-confirmation.md](private-alpha-local-app-confirmation.md) (local app confirmation checkpoint; doc-check only; default NOT CONFIRMED; public release not ready), and [private-alpha-manual-run-attempt.md](private-alpha-manual-run-attempt.md) (manual run attempt checkpoint; doc-check only; run default NOT RUN; public release not ready).

## What This Package Is and Is Not

| Is | Is not |
|----|--------|
| Local unsigned `.app` for developer testing | Signed or notarized release |
| Private/local test output only | Public GitHub Release or App Store artifact |
| Shell launcher targeting **local CEF runtime path** | Production-ready browser binary |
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
| **No vendored CEF SDK** | CEF SDK files are never committed; standalone mode copies runtime files into `build/` only |
| **No vendored Tor binaries** | Tor is never committed or bundled by this workflow |
| **No secrets/tokens/signing credentials** | Do not add signing or notarization credentials to the repo |

## CI-Safe Checks

Normal CI and doc validation:

- `./scripts/check-local-macos-alpha-package.sh`
- `./scripts/check-local-cef-app-launcher-package.sh`
- `./scripts/check-brand-icon-assets.sh`
- `./scripts/ltor-prototype.sh local-macos-package-check`
- `./scripts/ltor-prototype.sh local-cef-app-launcher-check`
- `./scripts/ltor-prototype.sh check`

Default builder mode: `./scripts/build-local-macos-alpha-package.sh --check-only`

## Local Package Build Flow

On a macOS developer machine after recording local runtime validation:

1. **Run local alpha runtime validation checks** — `./scripts/run-local-alpha-runtime-validation.sh --check-only` (CI-safe) and manual plan as needed
2. **Review build plan** — `./scripts/build-local-macos-alpha-package.sh --plan`
3. **Build local unsigned `.app`** — `./scripts/build-local-macos-alpha-package.sh --build-app`
   - Or **standalone CEF bundle:** `./scripts/build-local-macos-alpha-package.sh --build-standalone-cef` (local SDK required)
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
        ltor                    # exec Resources/ltor-local-cef-launcher.sh
      Resources/
        ltor-local-cef-launcher.sh  # local CEF runtime path launcher
        LTOR_REPO_ROOT_hint.txt     # build-time repo path hint
        README-LOCAL-ALPHA.txt
        start.html              # local alpha start page (generated or bundled)
        ltor-icon-1024.png      # brand icon (from assets/brand/; brand asset only)
        favicon.png               # favicon placeholder (from assets/brand/)
        ltor-icon.icns            # optional macOS app icon (if generated locally)
        cef/DEPENDENCY-NOTES.txt
        tor/DEPENDENCY-NOTES.txt
  LTOR-local-macos-alpha.zip    # optional; --zip only
  BUILD-NOTES.txt
```

### Standalone CEF bundle layout (`--build-standalone-cef`)

When built with a local CEF SDK present, the same `L.T.O.R.app` may include bundled CEF runtime files under `build/` only (never committed):

```text
build/local-macos-alpha-package/
  L.T.O.R.app/
    Contents/
      MacOS/
        ltor
        ltor-cef-runtime              # linked CEF runtime (bundled)
      Frameworks/
        Chromium Embedded Framework.framework
        ltor-cef-runtime Helper.app
        ltor-cef-runtime Helper (Alerts).app
        ltor-cef-runtime Helper (GPU).app
        ltor-cef-runtime Helper (Plugin).app
        ltor-cef-runtime Helper (Renderer).app
      Resources/
        ltor-start-page.html          # generated Tor-gated local start page
        ltor-local-cef-launcher.sh
        ...
```

Build command (local developer machine, macOS, requires `LTOR_CEF_ROOT` or `third_party_local/cef/`):

```sh
./scripts/build-local-macos-alpha-package.sh --build-standalone-cef
```

The launcher prefers bundled CEF when complete; otherwise falls back to repo-local `run-local-cef-demo.sh --start-page`.

**Default `--build-app` mode:** CEF SDK is still external. Tor is **not** bundled.

**Standalone mode:** CEF framework and helpers are **copied into `build/` only** — not committed to git. Tor is still **not** bundled.

**Clean shutdown (local validation):** When the bundled CEF window opens, close it manually or use Cmd+Q. Expect `cef_shutdown_called: true` and `shutdown_clean: true` in stdout. No AppleScript, System Events, Accessibility, or Keychain automation is used. If macOS prompts for **Chromium Safe Storage** or Keychain access, **deny it** for private-alpha testing. Ephemeral CEF profile/cache paths are under ignored `build/local-macos-alpha-package/ephemeral/` when launched from a repo checkout, or under `$TMPDIR/ltor-cef-ephemeral/` for copied standalone apps. This reduces reliance on persistent Chromium storage but does not guarantee Keychain prompts will never appear. L.T.O.R does not ask for, store, log, or handle passwords. Do not run bare `ltor-cef-runtime` on macOS outside the bundled `.app`.

### Manual private-alpha validation pass

Record results using `docs/templates/private-alpha-validation-report.md`. Sequence:

1. `./scripts/build-local-macos-alpha-package.sh --build-standalone-cef`
2. `LTOR_INCLUDE_LOCAL_CEF_BUNDLE=1 ./scripts/build-private-alpha-artifact.sh --build`
3. `./scripts/check-private-alpha-artifact.sh`
4. `build/local-macos-alpha-package/L.T.O.R.app/Contents/MacOS/ltor` (manual terminal launch)
5. Deny Chromium Safe Storage if prompted; close window manually; capture shutdown and ephemeral-storage diagnostics from stdout

Manual GUI launch is **not** required in CI. See `docs/local-alpha-runtime-validation.md`.

## Brand icon resources

When `assets/brand/` contains generated icons, `--build-app` copies:

- `ltor-icon-1024.png` and `favicon.png` into `Contents/Resources/`
- optional `ltor-icon.icns` — if present locally, sets `CFBundleIconFile` in `Info.plist`

Icons are **brand assets only** for this experimental prototype — not production ready, not a security guarantee, and does not guarantee anonymity. Regenerate locally with `./scripts/generate-brand-icon-assets.sh`. See `assets/brand/README.md`.

`.icns` generation is optional and uses macOS `iconutil` — **not required for normal CI**.

## Optional Local Archive

When `--zip` is explicitly passed:

- Creates `build/local-macos-alpha-package/LTOR-local-macos-alpha.zip`
- Requires or builds the local `.app` first
- **Local/private test output only** — not a public release
- No network calls, no upload, no release readiness claim

## Runtime Dependency Boundaries

| Dependency | Policy |
|------------|--------|
| CEF SDK | Still external; SDK tree is not committed or uploaded |
| CEF runtime framework/helpers | Not bundled in `--build-app`; copied into `build/` for `--build-standalone-cef` only |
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

Optional quarantine cleanup for local unsigned developer testing:

```sh
xattr -dr com.apple.quarantine build/local-macos-alpha-package/L.T.O.R.app
```

**Expected behavior for unsigned local test output:**

- macOS may show an unidentified-developer or security warning
- Use **right-click → Open** the first time if Gatekeeper blocks launch
- Launcher attempts the **local CEF runtime path**
- **Standalone bundle:** uses bundled `ltor-cef-runtime` inside the app (no `LTOR_CEF_ROOT` at runtime)
- **Repo-local bundle:** uses `run-local-cef-demo.sh --start-page` from a checkout
- **Safari/default browser opening is not the target behavior** — treat as a bug if it occurs
- If CEF SDK is missing, expect a **clear failure message** with setup instructions (not a browser window)
- **Local testing only.** **Not production ready.** **Does not guarantee anonymity.**

## Troubleshooting

| Issue | What to check |
|-------|----------------|
| **App opens but CEF missing** | Install CEF SDK; set `LTOR_CEF_ROOT`; run `./scripts/run-local-alpha-runtime-validation.sh --detect` |
| **App fails to find repo root** | Open `.app` from `build/local-macos-alpha-package/` inside clone; or set `LTOR_REPO_ROOT` |
| **App launcher is not executable** | Re-run `./scripts/build-local-macos-alpha-package.sh --build-app`; `chmod +x` on MacOS/ltor and Resources/ltor-local-cef-launcher.sh |
| **macOS blocks unsigned app** | Right-click → Open; System Settings → Privacy & Security |
| **Tor not detected** | Install Tor on PATH; optional for launcher start — required for full runtime validation |
| **Package opens Safari/default browser** | **Bug** — rebuild with current builder; launcher must use CEF path only |
| **CEF start-page fails** | Try `LTOR_CEF_LINK_LIBCEF=ON ./scripts/run-local-cef-demo.sh --attempt-window` from repo root |

See also: `apps/desktop/cef/README.md`, `docs/cef-local-build.md`, `docs/runtime-integration.md`

## Known Limitations

- Default `--build-app` launcher delegates to repo CEF demo scripts; standalone mode uses bundled `Contents/MacOS/ltor-cef-runtime`
- **CEF SDK is still external** — must be installed and configured separately; the SDK tree is not bundled or committed
- Standalone CEF mode copies runtime framework/helper files into generated `build/` output only
- Tor is still external — must be installed separately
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

**Next:** `feature/v0.1.1-private-alpha-release-prep` (see `docs/private-alpha-release-prep.md`) — prepare `v0.1.1-private-alpha` / `L.T.O.R v0.1.1 Private Alpha` docs/templates/checks for manual GitHub **pre-release** upload.

Prior artifact staging: `feature/private-alpha-release-artifact` / `feature/private-alpha-standalone-artifact` (see `docs/private-alpha-artifact-build.md`) — stage `LTOR-macOS-private-alpha-unsigned.zip` with checksum, release notes, and optional standalone bundled CEF app contents under `build/private-alpha-release/`.

Use `docs/private-alpha-release-prep.md` for the exact manual release sequence — no repo automation.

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
- `docs/private-alpha-artifact-build.md` — local private alpha artifact staging
- `docs/prototype-roadmap.md` — milestone tracking
- [private-alpha-manual-run-results.md](private-alpha-manual-run-results.md) — honest manual run results (app NOT CONFIRMED; public release not ready)
- [private-alpha-local-env-setup-guide.md](private-alpha-local-env-setup-guide.md) — local environment setup guide (doc-check only; setup default NOT RUN/PENDING; public release not ready)
- [private-alpha-local-env-validation-results.md](private-alpha-local-env-validation-results.md) — local environment validation results (honest recording; Tor/CEF BLOCKED; public release not ready)
- [private-alpha-local-cef-env-wire-up.md](private-alpha-local-cef-env-wire-up.md) — local CEF environment wire-up (doc-check only; `LTOR_CEF_ROOT` default BLOCKED; public release not ready)
- [private-alpha-local-tor-env-wire-up.md](private-alpha-local-tor-env-wire-up.md) — local Tor environment wire-up (doc-check only; `tor`/`LTOR_TOR_BINARY` default BLOCKED; public release not ready)
- [private-alpha-local-env-recheck.md](private-alpha-local-env-recheck.md) — combined local environment recheck (honest recording; Tor/CEF BLOCKED; env NOT READY; app NOT CONFIRMED; public release not ready)
- [private-alpha-local-env-blocker-resolution-plan.md](private-alpha-local-env-blocker-resolution-plan.md) — local environment blocker-resolution plan (ordered CEF/Tor prerequisite resolution; public release not ready)
- [private-alpha-local-env-blocker-follow-up.md](private-alpha-local-env-blocker-follow-up.md) — local environment blocker follow-up (no blockers resolved; app-run retry blocked; public release not ready)
- [private-alpha-local-prereq-install-notes.md](private-alpha-local-prereq-install-notes.md) — local prerequisite install notes (developer-supplied Tor/CEF setup outside repo; public release not ready)
- [private-alpha-local-prereq-blocked-record.md](private-alpha-local-prereq-blocked-record.md) — prerequisite blocked record (prerequisites still BLOCKED; app-run retry blocked)
- [private-alpha-local-prereq-local-setup-guide.md](private-alpha-local-prereq-local-setup-guide.md) — local prerequisite setup guide
- [private-alpha-local-prereq-setup-status-record.md](private-alpha-local-prereq-setup-status-record.md) — prerequisite setup status record (manual Tor/CEF configuration outside repo)
- [private-alpha-local-prereq-manual-action-checklist.md](private-alpha-local-prereq-manual-action-checklist.md) (doc-check only; manual Tor/CEF actions outside repo; public release not ready)
- [private-alpha-local-prereq-action-status-record.md](private-alpha-local-prereq-action-status-record.md) (2026-07-13 — prerequisites still BLOCKED; env NOT READY; app-run retry blocked)
- [private-alpha-local-prereq-final-blocked-summary.md](private-alpha-local-prereq-final-blocked-summary.md) (2026-07-13 — prerequisites still BLOCKED; pause app-run work)
- [private-alpha-local-prereq-recheck.md](private-alpha-local-prereq-recheck.md) (2026-07-13 — Tor/CEF PASS; app NOT CONFIRMED; public release not ready)

## Commands

| Command | Role |
|---------|------|
| `./scripts/check-local-macos-alpha-package.sh` | CI-safe doc/build-script validator |
| `./scripts/check-local-cef-app-launcher-package.sh` | CI-safe CEF launcher behavior validator |
| `./scripts/check-brand-icon-assets.sh` | CI-safe brand icon assets validator |
| `./scripts/build-local-macos-alpha-package.sh --check-only` | Default CI-safe check |
| `./scripts/build-local-macos-alpha-package.sh --plan` | Print local build plan |
| `./scripts/build-local-macos-alpha-package.sh --build-app` | Build unsigned `.app` (repo-local CEF launcher) |
| `./scripts/build-local-macos-alpha-package.sh --build-standalone-cef` | Build unsigned `.app` with bundled CEF (local SDK) |
| `./scripts/build-local-macos-alpha-package.sh --zip` | Create local `.zip` |
| `./scripts/build-local-macos-alpha-package.sh --clean` | Remove `build/local-macos-alpha-package/` |
