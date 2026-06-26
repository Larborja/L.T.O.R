# Private Alpha Manual Validation Report (Template)

**Private alpha** — **experimental prototype** — **unsigned local package** — **manual validation required**.

**Does not guarantee anonymity.** **Not production ready.** **Not intended for high-risk browsing.** **Not signed.** **Not notarized.**

Copy this template for each manual private-alpha bundled CEF validation pass. Store completed reports locally or in private issue notes — **do not commit** generated validation output.

## Session metadata

| Field | Value |
|-------|-------|
| **Release name** | `v0.1.1-private-alpha` |
| **Release title** | `L.T.O.R v0.1.1 Private Alpha` |
| **Branch** | e.g. `feature/v0.1.1-private-alpha-release-prep` |
| **Git commit SHA** | e.g. `abc1234` |
| **Date/time (local)** | YYYY-MM-DD HH:MM TZ |
| **macOS version** | e.g. `15.x` |
| **Architecture** | e.g. `arm64` / `x86_64` |
| **Validator** | name/handle (optional) |

## Artifact and app paths

| Field | Value |
|-------|-------|
| **Artifact path** | e.g. `build/private-alpha-release/LTOR-macOS-private-alpha-unsigned.zip` |
| **Checksum file path** | e.g. `build/private-alpha-release/CHECKSUMS.txt` |
| **App launch path** | e.g. `build/local-macos-alpha-package/L.T.O.R.app/Contents/MacOS/ltor` |
| **Bundled CEF included** | yes / no / not-run |
| **Helper app count** | e.g. `5` / not-run |
| **Generated local start page path** | e.g. `.../L.T.O.R.app/Contents/Resources/ltor-start-page.html` |

## Ephemeral CEF storage (local ignored paths)

| Field | Value |
|-------|-------|
| **cef_profile_path_label** | e.g. `build/local-macos-alpha-package/ephemeral/profile` |
| **cef_cache_path_label** | e.g. `build/local-macos-alpha-package/ephemeral/cache` |
| **cef_root_cache_path** | absolute path observed in stdout |
| **ephemeral_profile_enabled** | true / false / not observed |
| **keychain_integration_used_by_ltor** | false (expected) / other |

## Chromium Safe Storage / Keychain (manual observation)

| Field | Value |
|-------|-------|
| **Chromium Safe Storage prompt** | denied / not shown / other |
| **Keychain access granted** | no (expected) / yes (note why) |
| **AppleScript used** | no (required) |
| **System Events used** | no (required) |
| **Accessibility automation used** | no (required) |
| **Passwords asked/stored/logged** | no (required) |

If Chromium Safe Storage appears during private-alpha testing, **choose Deny**. L.T.O.R does not ask for, store, log, or handle passwords in this path. Private-alpha validation should not require Keychain access.

## Manual GUI launch and shutdown

| Step | Result |
|------|--------|
| **App launched manually from terminal** | pass / fail / not-run |
| **App window opened** | yes / no / not-run |
| **Generated local start page loaded** | yes / no / not-run |
| **App window closed manually** | yes / no / not-run |
| **close_requested observed** | true / false / not observed |
| **cef_shutdown_called observed** | true / false / not observed |
| **shutdown_clean observed** | true / false / not observed |
| **macOS crash dialog** | none / appeared (describe) |

Launch example (manual only — not CI):

```sh
build/local-macos-alpha-package/L.T.O.R.app/Contents/MacOS/ltor
```

## Runtime boundaries (expected)

| Check | Result |
|-------|--------|
| **External browsing disabled/deferred** | confirmed / not confirmed / not-run |
| **Tor launched** | no (expected) / yes (note) |
| **Signing/notarization used** | no (expected) |
| **Secrets/tokens/credentials involved** | no (expected) |
| **Generated outputs committed** | no (expected) |

## Build commands run (maintainer)

| Command | Result |
|---------|--------|
| `./scripts/build-local-macos-alpha-package.sh --build-standalone-cef` | pass / fail / not-run |
| `LTOR_INCLUDE_LOCAL_CEF_BUNDLE=1 ./scripts/build-private-alpha-artifact.sh --build` | pass / fail / not-run |
| `./scripts/check-private-alpha-artifact.sh` | pass / fail / not-run |

## CI-safe checks (no GUI required)

| Command | Result |
|---------|--------|
| `./scripts/check-local-alpha-runtime-validation.sh` | pass / fail |
| `./scripts/check-private-alpha-artifact.sh` | pass / fail |
| `./scripts/ltor-prototype.sh check` | pass / fail |

## Failures and follow-up

| Field | Value |
|-------|-------|
| **Failures observed** | |
| **Stdout/log snippets (redact secrets)** | |
| **Follow-up issues** | |

## Claim boundary reminder

- Experimental prototype — manual validation required
- Does not guarantee anonymity
- Does not claim leak-free behavior or fingerprint-proofing
- Best-effort cleanup only — not secure deletion
- Not production ready; not intended for high-risk browsing
- Not signed; not notarized; not a public release
- macOS/Chromium may still show Chromium Safe Storage prompts depending on local system state — deny for private-alpha testing
