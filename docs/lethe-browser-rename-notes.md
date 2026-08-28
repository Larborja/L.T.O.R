# Lethe Browser Rename Notes — Public Identity from L.T.O.R

Lethe Browser: Cross the river of forgetfulness. Leave no digital tracks behind.

Lethe Browser is an **experimental Tor-first privacy browser prototype** in **private alpha** (formerly L.T.O.R). Internal crate/module/script/env identifiers may still use `ltor` during private alpha to avoid unnecessary churn and build breakage.

**This is not a public release.** **Public release remains not ready.** The app remains **experimental**. **Manual validation required**. It does not guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

## Public-Facing Identity

- **Product/display name:** `Lethe Browser` — used in README title, intro, warnings, status sections, user-visible prototype messages, app/window/start-page strings, and public-facing docs titles.
- **Tagline:** `Lethe Browser: Cross the river of forgetfulness. Leave no digital tracks behind.` — used in README header/intro and `docs/lethe-browser-rename-notes.md`; optionally in local locked start page subtitle if safe; not overused in technical files.
- **Slug:** `lethe-browser` — for slug-style references where appropriate (e.g., future docs/URLs). Local repo folder and GitHub repo name remain `ltor-browser-code` / `L.T.O.R` in this branch.

## What Was Renamed in This Batch

Public-facing copy updated to `Lethe Browser` where safe:

- `README.md` — title `# Lethe Browser`, tagline, intro `Lethe Browser is an experimental...` (formerly L.T.O.R), `Formerly known as L.T.O.R` note, `Lethe Browser.app` artifact note, storage/security policy descriptions
- `docs/alpha-hardening-checklist.md` — title and intro to Lethe Browser + tagline, formerly L.T.O.R note
- `docs/tor-runtime.md` — intro `Lethe Browser (formerly L.T.O.R) models...`
- `apps/desktop/native/src/app_config.cpp` — `AppConfig` default `app_name` from `"L.T.O.R"` to `"Lethe Browser"`
- `apps/desktop/native/src/cef_hook_interfaces.cpp`, `download_gate.cpp`, `navigation_gate.cpp`, `permission_gate.cpp`, `protocol_gate.cpp` — user_safe_message `L.T.O.R policy placeholders` → `Lethe Browser policy placeholders`
- `apps/desktop/ui/src/App.tsx` — `aria-label`, `<h1>`, tagline, description to Lethe Browser
- `apps/desktop/ui/src/policySummary.ts` — `app_name` and `privacy_disclaimer` to Lethe Browser
- `apps/desktop/ui/src/startPage.ts` — `user_facing_message`/`warning_disclaimer` to Lethe Browser
- `crates/ltor-native-bridge/src/lib.rs` — `APP_NAME` and `privacy_claim_disclaimer` to Lethe Browser
- `crates/ltor-native-bridge/src/start_page.rs` — shutdown title and traceability message to Lethe Browser

## What Was Intentionally Kept as `ltor` / `L.T.O.R` for Now

Internal identifiers remain `ltor` to avoid churn and breakage:

- **Rust crates/modules:** `ltor-core`, `ltor-tor`, `ltor-network-policy`, `ltor-storage-policy`, `ltor-fingerprint-policy`, `ltor-tracker-policy`, `ltor-isolation-policy`, `ltor-security-policy`, `ltor-native-bridge`, `ltor-session`, `ltor-policy-tests`, namespace `ltor_desktop`
- **Scripts/CI/env/binary names:** `scripts/ltor-prototype.sh`, `scripts/check-*.sh`, `LTOR_TOR_BINARY`, `LTOR_RUN_TOR_RUNTIME_TESTS`, `ltor-tor-bootstrap-manual-run`, `ltor-cef-runtime`, etc.
- **File/path names:** `apps/desktop/native/generated/ltor-*.json`, `ltor-start-page`, `configs/browser/default-policy.json`, historical docs file names
- **Historical branch/record names:** `feature/private-alpha-tor-bootstrap-manual-run-record-2`, `docs/private-alpha-tor-bootstrap-manual-run-record-2.md`, etc., remain as historical references
- **GitHub repo/local folder:** `ltor-browser-code`, `github.com/Larborja/L.T.O.R` remain unchanged in this branch (do not rename repo/folder here)
- **Technical docs precise references:** Some architecture/CEF/policy docs still mention `L.T.O.R` in historical context; acceptable to keep until broader doc pass

Future rename candidates (not in this batch): full crate rename to `lethe`, binary rename, repo/folder rename, asset brand rename — deferred until after private-alpha downloadable and open-source readiness.

## Why This Approach

- **Low-risk:** Public-facing copy is safe to rename; internal identifiers would require coordinated build/CI/script changes and risk breakage.
- **Conservative:** Preserves safety gates, warnings, and staged technical path (Tor bootstrap LIMITED OBSERVED, SOCKS NOT PROBED, CEF NOT LAUNCHED, proxy NOT PERFORMED, browsing NOT RUN, public release BLOCKED).
- **Historical clarity:** Old branch names/file names remain searchable; new docs use Lethe Browser.

## Validation

```sh
./scripts/check-lethe-browser-public-identity.sh
./scripts/ltor-prototype.sh lethe-browser-public-identity-check
```

Check verifies README contains `Lethe Browser` and tagline, warnings remain, public release remains blocked, repo remains private, no anonymity/leak claims introduced, and `ltor` identifiers are allowed where necessary.

Upstream: [../README.md](../README.md), [alpha-hardening-checklist.md](alpha-hardening-checklist.md), [tor-runtime.md](tor-runtime.md).

## CI-Safe Doc Check

```sh
./scripts/ltor-prototype.sh lethe-browser-public-identity-check
./scripts/check-lethe-browser-public-identity.sh
```

Validated by `./scripts/check-lethe-browser-public-identity.sh` (doc/check only; no Tor, no SOCKS, no CEF, no network).
