# L.T.O.R Private Alpha Release Notes (Template)

**Release type:** private alpha  
**Target audience:** trusted testers only — **private testing only**

Copy and customize for a **private GitHub Release** in a **private repository**.  
**Do not** use public-release wording. **Do not** claim production readiness.

---

## Title

L.T.O.R Private Alpha — macOS Unsigned Test Build (YYYY-MM-DD)

## Release summary

L.T.O.R is an **experimental Tor-first privacy browser prototype**. This **private alpha** ships a **local unsigned macOS test artifact** for **trusted testers only**.

**Manual validation required.** This build **does not guarantee anonymity**. It **does not claim leak-free behavior**. It **does not claim fingerprint-proofing**. Storage cleanup is **best-effort cleanup** only — **does not provide secure deletion**. This is **not production ready** and is **not intended for high-risk browsing**.

The app is **not signed** and **not notarized**. macOS may warn on first open — use **right-click → Open**.

## Artifacts

Artifact list for this private alpha release:

| File | Description |
|------|-------------|
| `LTOR-macOS-private-alpha-unsigned.zip` | Local unsigned macOS `.app` bundle (private alpha) |
| `LTOR-macOS-private-alpha-unsigned.sha256.txt` | Optional local checksum (if generated offline) |

CEF SDK and Tor are **not bundled**. Install separately for runtime testing.

## Validation summary

Maintainer validation before upload (record pass/fail/not-run):

- `./scripts/ltor-prototype.sh check` — 
- `./scripts/check-local-macos-alpha-package.sh` — 
- `./scripts/check-local-alpha-runtime-validation.sh` — 
- `./scripts/build-local-macos-alpha-package.sh --zip` — 
- `cargo test --workspace` — 
- Local CEF SDK: detected / not detected / not-run
- Local Tor: detected / not detected / not-run
- Local runtime validation: pass / fail / not-run

## Installation and opening (macOS)

1. Download from **private GitHub Release** (repository access required)
2. Unzip `LTOR-macOS-private-alpha-unsigned.zip`
3. Open `L.T.O.R.app` — if macOS blocks launch, **right-click → Open**
4. Read `Contents/Resources/README-LOCAL-ALPHA.txt`
5. Install CEF and Tor locally for deeper runtime tests (not included)

## Known limitations

- Unsigned local test package — **not signed**, **not notarized**, **not App Store ready**
- Shell launcher placeholder unless separately linked to CEF runtime
- No bundled Tor or CEF SDK
- CEF enforcement scaffolded — live behavior requires manual validation
- **Private alpha** — not a public release
- Reduces traceability intent only — **does not guarantee anonymity**

## Tester feedback requested

Please report (privately):

- macOS open/warning behavior
- Launcher and start page behavior
- Tor/CEF setup notes if tested
- pass/fail/not-run per category in `docs/templates/local-alpha-runtime-validation-results.md`
- Crashes, leaks observed, or policy bypasses (responsible disclosure)

## Claim boundary reminder

- **Private alpha** / **experimental prototype** / **local unsigned macOS test artifact**
- **Manual validation required**
- **Does not guarantee anonymity**
- **Does not claim leak-free behavior** or fingerprint-proofing
- **Best-effort cleanup** — not secure deletion
- **Not production ready** — **not intended for high-risk browsing**

## No-overclaim warning

Do **not** describe this build as: untraceable, guaranteed anonymous, leak-free, fingerprint-proof, production ready, battle-tested, military-grade, audited, formally verified, signed release, notarized release, or App Store ready.

---

Git commit: `________`  
Maintainer: `________`  
Repository visibility confirmed private: yes / no
