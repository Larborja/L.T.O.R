# macOS Public-Release Signing

**Lethe Browser** — cross the river of forgetfulness. Leave no digital tracks behind.

**Status:** scaffolding only (plan/dry-run). No Apple credentials in repo. No notarisation submit in Stage A. No upload.

Primary scripts:

| Script | Role |
|--------|------|
| `scripts/lib/macos-release-signing.sh` | Nested signing order, verify, notary plan, Gatekeeper honesty |
| `scripts/macos-public-release-pipeline.sh` | Top-level plan / verify / notary / checksum / provenance / state |
| `scripts/lib/macos-provenance-manifest.sh` | Provenance JSON/text writer |
| `scripts/lib/macos-release-state-helpers.sh` | `BUILT`…`VERIFIED` honesty helpers |
| `scripts/check-macos-public-release-signing.sh` | CI-safe validator |

See also: `docs/macos-release-readiness-audit.md` (points here for Path C signing work).

---

## Modes

| Mode | Identity | Behaviour |
|------|----------|-----------|
| `plan` / `dry-run` / `plan-public` / `developer-id` / `public` | **Required:** `LTOR_CODESIGN_IDENTITY` (alias `LTOR_SIGNING_IDENTITY`) | Print Developer ID + hardened-runtime commands. **Fail closed** if missing. **Never** fall back to ad-hoc. |
| `adhoc` / `development` / `plan-adhoc` | Explicit `-` | Print ad-hoc plan. **Never** claim public Gatekeeper PASS. |
| `verify-plan` | n/a | Print `codesign --verify --deep --strict --verbose=2`. |
| `notary-plan` | n/a | Print `notarytool submit` / `stapler` / `spctl` only (no submit). |
| `execute` | Required for public | Runs Apple signing only when explicitly requested **and** `LTOR_HUMAN_APPROVED_CODESIGN_EXECUTE=1` is set on the build Mac. Pipeline refuses `execute` by default. CI must not set the approval gate. |

```bash
# Fail-closed (must exit nonzero):
unset LTOR_CODESIGN_IDENTITY LTOR_SIGNING_IDENTITY
./scripts/macos-public-release-pipeline.sh plan-public

# Plan with a dummy identity (CI / dry-run):
LTOR_CODESIGN_IDENTITY='Developer ID Application: EXAMPLE (TEAMID)' \
  ./scripts/macos-public-release-pipeline.sh plan-public
```

---

## Nested signing order (inside-out)

Do **not** use `codesign --deep` for signing (deprecated / problematic with mixed entitlements). Use `--deep` only for **verify**.

Typical Path A order (paths relative to `Lethe Browser.app`):

1. CEF framework internal libraries / nested `Helpers/*.app` executables under `Contents/Frameworks`
2. `Contents/Frameworks/Chromium Embedded Framework.framework`
3. Helper apps under `Contents/Frameworks` (e.g. `* Helper*.app`)
4. `Contents/Resources/tor/tor` (+ any bundled dylibs beside it)
5. Main executables under `Contents/MacOS` (`lethe-browser`, `ltor-cef-runtime` if present)
6. Outer `Lethe Browser.app`

Developer ID example:

```bash
codesign --force --options runtime --timestamp --sign "$IDENTITY" --entitlements "$ENTITLEMENTS" "$TARGET"
```

Verify:

```bash
codesign --verify --deep --strict --verbose=2 "$APP"
```

---

## Notarisation (plan only in this repo task)

```bash
xcrun notarytool submit "$ZIP" --keychain-profile "$LTOR_NOTARY_KEYCHAIN_PROFILE" --wait
# OR: --apple-id --team-id --password via env vars documented by Apple — never commit secrets
xcrun stapler staple "$APP"
xcrun stapler validate "$APP"
spctl --assess --type execute -vv "$APP"
```

**ZIP cannot be stapled.** Staple the `.app`, then re-zip if a zip is the distribution unit.

---

## Entitlements

Filenames have **no spaces**.

### `entitlements/lethe-release.entitlements.plist` — main app

| Key | Value | Reason |
|-----|-------|--------|
| `com.apple.security.cs.allow-jit` | `true` | CEF/Chromium V8 requires JIT under Hardened Runtime |
| `com.apple.security.cs.allow-unsigned-executable-memory` | `true` | Commonly required together with JIT for Chromium |

`com.apple.security.cs.disable-library-validation` is **omitted**. If notarisation or CEF load fails with library-validation errors, Product Owner may add it after inspecting Apple failure logs — document the necessity before enabling.

### `entitlements/lethe-cef-helpers.entitlements.plist` — CEF helpers

Same JIT pair as the main app. Helpers that run renderer/GPU/plugin code need V8 exceptions. No `disable-library-validation` unless proven required.

### `entitlements/lethe-tor.entitlements.plist` — Tor

**Empty dict.** Tor is a plain binary. Do **not** attach Chromium JIT entitlements.

---

## Provenance

```bash
./scripts/lib/macos-provenance-manifest.sh --format json
LTOR_PROVENANCE_STRICT=1 LTOR_CEF_VERSION=… LTOR_CEF_CHECKSUM=… \
  LTOR_TOR_VERSION=… LTOR_TOR_CHECKSUM=… LTOR_ARCHIVE_CHECKSUM=… \
  ./scripts/lib/macos-provenance-manifest.sh --out /tmp/lethe-provenance.json
```

Required fields: `version`, `git_sha`, `timestamp_utc`, `arch`, `cef_version`, `cef_source_checksum`, `tor_version`, `tor_source_checksum`, `archive_checksum`.

With `LTOR_PROVENANCE_STRICT=1`, missing critical fields → exit nonzero.

---

## Release states (honesty)

Progression: `BUILT` → `CHECKSUMMED` → `SIGNED` → `NOTARISED` → `STAPLED` → `UPLOADED` → `VERIFIED`.

- Never invent `UPLOADED` / `VERIFIED`.
- Path A local artifact “not uploaded” vs historical post-upload “VERIFIED” wording → **`REVIEW_REQUIRED`** (see Doc Drift A9 in Path A docs).
- Gatekeeper helper reports `N/A` / `FAIL` / `UNKNOWN` — never a fake public PASS for unsigned/ad-hoc builds.

---

## Product Owner steps (Path C)

1. Enrol Apple Developer Program; create **Developer ID Application** certificate on the build Mac.
2. Export identity name into `LTOR_CODESIGN_IDENTITY` (do not commit).
3. Prepare notarisation credentials (`notarytool` keychain profile **or** app-specific password via env — never commit).
4. Build Path A `.app` with bundled CEF + Tor (ordinary users must not install CEF/Tor manually).
5. Run `./scripts/macos-public-release-pipeline.sh plan-public` and review the printed inside-out order.
6. When ready, on the build Mac only:
   `LTOR_HUMAN_APPROVED_CODESIGN_EXECUTE=1 LTOR_SIGNING_MODE=public ./scripts/lib/macos-release-signing.sh execute --app "$APP"`
   (never set the approval gate in CI).
7. Zip the signed app → `notarytool submit` → wait → `stapler staple` the `.app` → re-zip → `spctl --assess`.
8. Record provenance (CEF/Tor versions + checksums + archive SHA-256) before any GitHub Release upload.
9. Upload remains a separate human-gated step; do not claim `VERIFIED` without evidence.

---

## Builder prerequisites

- macOS build host with Xcode command-line tools (`codesign`, `xcrun notarytool`, `stapler`, `spctl`)
- `LTOR_CEF_ROOT` / Tor binary available to Path A packager at build time
- Developer ID identity in keychain for public mode
- No requirement for CI Linux agents to have `codesign` — CI runs plan + fail-closed checks only

---

## CI validation

```bash
./scripts/check-macos-public-release-signing.sh
# or
./scripts/ltor-prototype.sh macos-public-release-signing-check
```

Constraints enforced by the check: correct CLI strings, no hallucinated flags (`format dart`, `replicant`, `ticket-hint`), fail-closed public mode, entitlement policy, provenance STRICT behaviour, release-state honesty.
