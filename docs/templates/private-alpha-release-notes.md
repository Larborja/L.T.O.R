# L.T.O.R Private Alpha Release Notes (Template)

**Release name:** `v0.1.1-private-alpha`  
**Release title:** `L.T.O.R v0.1.1 Private Alpha`  
**Release type:** private alpha  
**Target audience:** trusted testers only — **private testing only**

Copy and customize for a **manual private GitHub pre-release upload** in a **private repository**.  
**Do not** use public-release wording. **Do not** claim production readiness. Repo scripts **do not** create tags, releases, or uploads automatically.

---

## Title

L.T.O.R v0.1.1 Private Alpha

## Release summary

L.T.O.R is an **experimental Tor-first privacy browser prototype**. This **private alpha** ships a **local unsigned macOS test artifact** for **trusted testers only**.

**Manual validation required.** This build **does not guarantee anonymity**. It **does not claim leak-free behavior**. It **does not claim fingerprint-proofing**. Storage cleanup is **best-effort cleanup** only — **does not provide secure deletion**. This is **not production ready** and is **not intended for high-risk browsing**.

The app is **not signed** and **not notarized**. macOS may warn on first open — use **right-click → Open**.

### v0.1.1 private alpha highlights

- **Standalone bundled CEF `L.T.O.R.app`** when built with `LTOR_INCLUDE_LOCAL_CEF_BUNDLE=1` — unsigned local package for private testing only
- **Bundled CEF framework and helper app validation** — maintainer verifies `Chromium Embedded Framework.framework`, `ltor-cef-runtime`, and helper app bundles inside the generated `.app`
- **Clean shutdown diagnostics** — lifecycle fields such as `cef_shutdown_called`, `shutdown_clean`, and `close_requested` in local stdout (manual observation; not a production guarantee)
- **Ephemeral CEF profile/cache/root-cache paths** — default ignored paths under `build/`; diagnostics include `cef_profile_path_label`, `cef_cache_path_label`, `cef_root_cache_path`, and `ephemeral_profile_enabled`
- **`keychain_integration_used_by_ltor: false`** — L.T.O.R does not integrate Keychain in this path
- **Chromium Safe Storage prompt guidance:** if macOS shows a Chromium Safe Storage or Keychain prompt during local CEF testing, **choose Deny**
- **Manual private-alpha validation report** — copy `docs/templates/private-alpha-validation-report.md`, fill locally, **do not commit** completed reports
- **External browsing disabled/deferred** — no Safari/default-browser fallback; local CEF launcher path only
- **Tor not launched** — Tor is not bundled and is not started by this artifact workflow

## Artifacts

Artifact list for this private alpha release (upload manually via GitHub UI):

| File | Description |
|------|-------------|
| `LTOR-macOS-private-alpha-unsigned.zip` | Local unsigned macOS `.app` bundle (standalone bundled CEF when built with `LTOR_INCLUDE_LOCAL_CEF_BUNDLE=1`) |
| `BUILD-MANIFEST.txt` | Local build manifest with bundled CEF requested/included diagnostics and helper app count |
| `CHECKSUMS.txt` | Local offline checksum output from artifact builder (`shasum -a 256`) |
| `ARTIFACT-CHECKLIST.md` | Completed maintainer checklist copy (from template) |
| `RELEASE-NOTES.md` | This release notes copy (from template) |
| Private-alpha validation report (optional, local only) | Completed `docs/templates/private-alpha-validation-report.md` — store locally; **do not commit** |

Default CI/docs validation does not bundle CEF runtime files. Standalone private-alpha artifacts may include CEF runtime framework/helper files copied into the generated unsigned `.app` under `build/` only. The CEF SDK tree and Tor are **not bundled**; Tor must be installed separately for optional deeper runtime testing.

**Generated outputs** under `build/private-alpha-release/` remain **gitignored** — upload manually after local review.

## Validation summary

Maintainer validation before upload (record pass/fail/not-run):

- `./scripts/ltor-prototype.sh check` — 
- `./scripts/check-local-macos-alpha-package.sh` — 
- `./scripts/check-local-alpha-runtime-validation.sh` — 
- `./scripts/check-private-alpha-artifact.sh` — 
- `./scripts/build-local-macos-alpha-package.sh --build-standalone-cef` — pass / fail / not-run
- `LTOR_INCLUDE_LOCAL_CEF_BUNDLE=1 ./scripts/build-private-alpha-artifact.sh --build` — pass / fail / not-run
- `./scripts/check-private-alpha-artifact.sh` after artifact build — pass / fail / not-run
- `cargo fmt --all --check` — 
- `cargo test --workspace` — 
- Local CEF SDK: detected / not detected / not-run
- Bundled CEF requested/included: yes / no / not-run
- CEF helper app count verified: yes / no / not-run
- Checksum verified against `CHECKSUMS.txt`: yes / no / not-run
- Local Tor: detected / not detected / not-run (Tor **not launched** by this release)
- Manual private-alpha validation report completed: yes / no / not-run
- Local runtime validation: pass / fail / not-run

## Installation and opening (macOS)

1. Download from **private GitHub pre-release** (repository access required; **manual upload only**)
2. Unzip `LTOR-macOS-private-alpha-unsigned.zip`
3. Optionally verify checksum locally: `shasum -a 256 -c CHECKSUMS.txt` (from artifact directory)
4. Open `L.T.O.R.app` — if macOS blocks launch, **right-click → Open**
5. Read `Contents/Resources/README-LOCAL-ALPHA.txt`
6. If macOS prompts for **Chromium Safe Storage** or Keychain access during local CEF testing, **choose Deny** for this private alpha.
7. Install Tor locally only for optional deeper runtime tests. Install the CEF SDK only if rebuilding or using the default repo-local CEF path.

Optional manual launch from Terminal (local maintainer machine only):

```sh
build/local-macos-alpha-package/L.T.O.R.app/Contents/MacOS/ltor
```

## Known limitations

- **Unsigned local test package** — **not signed**, **not notarized**, **not App Store ready**
- Standalone artifact may include bundled CEF runtime framework/helper files; default package uses repo-local CEF launcher path
- No bundled Tor or CEF SDK tree; **Tor not launched** by this release workflow
- **External browsing disabled/deferred** — no live external network browsing in normal validation
- CEF enforcement scaffolded — live behavior requires **manual validation**
- **Private alpha** — not a public release
- Reduces traceability intent only — **does not guarantee anonymity**
- Clean shutdown and ephemeral storage behavior are **diagnostic only** — not production guarantees

## Tester feedback requested

Please report (privately):

- macOS open/warning behavior
- Launcher and start page behavior
- Chromium Safe Storage prompt behavior (deny expected)
- Clean shutdown diagnostics if observed
- Tor/CEF setup notes if tested (Tor not required for basic private-alpha pass)
- pass/fail/not-run per category in `docs/templates/private-alpha-validation-report.md`
- Crashes, leaks observed, or policy bypasses (responsible disclosure)

## Claim boundary reminder

- **Private alpha** / **experimental prototype** / **local unsigned macOS test artifact**
- **Manual validation required**
- **Does not guarantee anonymity**
- **Does not claim leak-free behavior** or fingerprint-proofing
- **Best-effort cleanup** — not secure deletion
- **Not production ready** — **not intended for high-risk browsing**
- **Not signed** — **not notarized**

## No-overclaim warning

Do **not** describe this build as: untraceable, guaranteed anonymous, leak-free, fingerprint-proof, production ready, battle-tested, military-grade, audited, formally verified, signed release, notarized release, or App Store ready.

---

**Release name:** `v0.1.1-private-alpha`  
**Release title:** `L.T.O.R v0.1.1 Private Alpha`  
Git commit: `________`  
Maintainer: `________`  
Repository visibility confirmed private: yes / no
