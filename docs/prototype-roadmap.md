# Prototype Roadmap

Honest checklist for L.T.O.R v0.1 scaffolding. This is planning documentation — not a promise of delivery dates or protection guarantees.

## Done

- Repository structure (native shell, React UI, Rust policy crates, docs, CI)
- JSON policy config loader and privacy baseline validation
- Rust policy enforcement harness (`ltor-policy-tests`) in CI
- Native policy / Tor status / enforcement / action-gate bridge summaries
- Native shell runtime scaffold with startup sequencing
- CEF policy enforcement **plan** and hook interface stubs (not active)
- CEF runtime scaffold behind local-only CMake flags (not built in CI)
- Optional Tor connectivity and runtime launch scaffolds (opt-in only)
- Tor-gated start page scaffold (`start_page_summary.json`)
- **Prototype status dashboards** in native shell and React UI
- Local demo runner (`scripts/run-local-demo.sh`) and documentation
- Unified prototype app launcher (`scripts/ltor-prototype.sh`)
- Local runtime integration report (`scripts/run-local-runtime-integration.sh`)
- Local-only CEF runtime demo path (`scripts/run-local-cef-demo.sh`, `ltor-cef-runtime` scaffold)
- Local-only Tor runtime demo path (`scripts/run-local-tor-demo.sh`, launch planning scaffold)

## Current visible prototype

What you can run and inspect today:

| Surface | Command | Shows |
|---------|---------|-------|
| Prototype status | `./scripts/ltor-prototype.sh status` | Capability summary and safe defaults |
| Prototype check | `./scripts/ltor-prototype.sh check` | CI-safe dry-runs (demo + CEF + Tor + integration) |
| Integration report | `./scripts/ltor-prototype.sh integration` | Cross-component runtime summary |
| Native dashboard | `./scripts/ltor-prototype.sh native` | Tor lifecycle, runtime planning, browsing lock, CEF inactive, action gate samples |
| React dashboard | `./scripts/ltor-prototype.sh ui` | Same categories as static UI panels |
| CEF runtime demo (SDK) | `./scripts/run-local-cef-demo.sh --run` | CEF config summary, SDK layout validation, action gate before start page |
| CEF navigation gate (CI-safe) | `./scripts/run-local-cef-demo.sh --navigation-check` | OnBeforeBrowse placeholder decisions via `CefNavigationGateAdapter` |
| CEF download gate (CI-safe) | `./scripts/run-local-cef-demo.sh --download-check` | OnBeforeDownload placeholder decisions via `CefDownloadGateAdapter` |
| CEF permission gate (CI-safe) | `./scripts/run-local-cef-demo.sh --permission-check` | Permission/popup placeholder decisions via `CefPermissionGateAdapter` |
| CEF protocol gate (CI-safe) | `./scripts/run-local-cef-demo.sh --protocol-check` | External protocol placeholder decisions via `CefProtocolGateAdapter` |
| CEF Tor proxy settings (CI-safe) | `./scripts/run-local-cef-demo.sh --proxy-check` | Intended SOCKS proxy settings via `CefTorProxyAdapter` |
| Storage isolation (CI-safe) | `./scripts/run-local-storage-demo.sh --check-only` | Ephemeral profile/cache paths via `StorageIsolationAdapter` |
| Fingerprint preferences (CI-safe) | `./scripts/run-local-fingerprint-demo.sh --check-only` | Planned CEF fingerprint settings via `FingerprintRuntimePreferencesAdapter` |
| Runtime leak validation (CI-safe) | `./scripts/run-runtime-leak-validation.sh --check-only` | Manual/runtime leak checklist via `RuntimeLeakValidationAdapter` |
| Alpha security threat model (CI-safe) | `./scripts/check-security-threat-model.sh` | Claim boundaries and mitigation map in `docs/security-threat-model-alpha.md` |
| Prototype release prep (CI-safe) | `./scripts/check-prototype-release-prep.sh` | Alpha release-readiness checklist in `docs/prototype-release-prep.md` |
| macOS packaging scaffold (CI-safe) | `./scripts/check-macos-packaging-scaffold.sh` | Unsigned local packaging placeholder in `docs/macos-packaging-scaffold.md` |
| Open-source governance (CI-safe) | `./scripts/check-open-source-governance.sh` | Contribution, conduct, security, and safe wording policy |
| Alpha hardening checklist (CI-safe) | `./scripts/check-alpha-hardening-checklist.sh` | Final serious-alpha docs/scaffold consolidation |
| Local alpha runtime validation (CI-safe) | `./scripts/run-local-alpha-runtime-validation.sh --check-only` | Local manual validation workflow and results template |
| Local macOS alpha package (CI-safe) | `./scripts/build-local-macos-alpha-package.sh --check-only` | Local unsigned `.app`; `--build-standalone-cef` bundles CEF into `build/` (opt-in, local SDK) |
| Local CEF app launcher package (CI-safe) | `./scripts/check-local-cef-app-launcher-package.sh` | Validates launcher targets CEF path not Safari |
| Brand icon assets (CI-safe) | `./scripts/check-brand-icon-assets.sh` | PNG brand icons for README/docs/local macOS package |
| Private alpha release artifact (CI-safe) | `./scripts/check-private-alpha-artifact.sh` | Local artifact staging for manual private GitHub Release; validates local standalone CEF zip structure when present |
| Manual private-alpha bundled CEF validation (docs/template) | `./scripts/check-local-alpha-runtime-validation.sh` | Repeatable manual validation report template; no GUI in CI |
| Private alpha release prep (CI-safe) | `./scripts/check-private-alpha-release-prep.sh` | Private GitHub Release prep templates and checklist |
| CEF start page (CI-safe) | `./scripts/run-local-cef-demo.sh --prepare-start-page` | Generates Tor-gated static HTML under `build/local-cef-demo/generated/` |
| CEF start page + demo | `./scripts/run-local-cef-demo.sh --start-page` | Prepare HTML + run scaffold with `generated_static` target (requires SDK for run) |
| Tor runtime demo | `./scripts/run-local-tor-demo.sh --check-only` | SOCKS defaults, binary labels, launch planning, no spawn |
| Validation | `./scripts/check-all.sh` | UI build, Rust tests, native placeholder smoke |

Limitations:

- No real Chromium view or navigation
- No Tor process spawn in normal builds
- Static UI snapshots — no live bridge to native runtime yet
- No packaged installer

See `docs/local-demo.md` for run instructions.

## Needed before local browser window

- [x] SDK layout validation (`include/`, `Resources/`, `Release/`)
- [x] Tor-gated local start page HTML generation (`ltor-prepare-cef-start-page`, `generated_static` mode)
- [x] Action gate before local start page load (external URLs still deferred)
- [ ] Copy `Resources/` + `Release/` artifacts next to executables (platform helpers)
- [ ] Dedicated CEF subprocess binary (`ltor-cef-subprocess`)
- [x] Connect CEF OnBeforeBrowse placeholder to navigation gate / action gate decisions (CI-safe dry-run)
- [x] Connect CEF OnBeforeDownload placeholder to download gate / action gate decisions (CI-safe dry-run)
- [x] Connect CEF permission/popup and external protocol placeholders to blocking gates (CI-safe dry-run)
- [x] CEF Tor SOCKS proxy settings scaffold with no-clearnet-fallback defaults (CI-safe dry-run)
- [x] Storage isolation runtime scaffold with ephemeral session paths and best-effort New Identity cleanup planning (CI-safe dry-run)
- [x] Fingerprint runtime preferences scaffold with planned CEF/Chromium privacy settings (CI-safe dry-run)
- [x] Runtime leak validation plan with CI-safe static checklist and manual CEF/Tor steps (no live leak tests in CI)
- [x] Alpha security threat model with claim boundaries and CI-safe checker (`docs/security-threat-model-alpha.md`)
- [x] Prototype release prep checklist with safe release wording (`docs/prototype-release-prep.md`)
- [x] macOS packaging scaffold with CI-safe checker and local placeholder generator (`docs/macos-packaging-scaffold.md`)
- [x] Open-source governance docs with CI-safe checker (`CONTRIBUTING.md`, `CODE_OF_CONDUCT.md`, `SECURITY.md`, `docs/open-source-governance.md`)
- [x] Alpha hardening checklist — final serious-alpha docs/scaffold milestone (`docs/alpha-hardening-checklist.md`)
- [ ] Connect live CEF callbacks at runtime to `NativeActionGateAdapter` decisions
- [x] Local CEF runtime demo scaffold with config summary (`ltor-cef-runtime`)
- [ ] Live Tor status updates from process manager to native shell and UI
- [ ] Tor process spawn/supervision behind explicit opt-in (not CI default)
- [x] Local Tor runtime demo with safe binary/SOCKS reporting (`run-local-tor-demo.sh`)
- [x] Wire local Tor readiness from explicit status files into summaries and action-gate decisions (no spawn by default)
- [ ] Wire live Tor readiness from supervision into `tor_status.json` and the action gate
- [ ] Replace static UI snapshots with runtime bridge (incremental)

## Needed before friend-shareable build

- [ ] Usable local browser window with Tor-gated start page UX
- [ ] Clear onboarding that explains experimental limits
- [ ] Basic Linux desktop packaging (AppImage, .deb, or similar — TBD)
- [ ] Documented local Tor setup path (system Tor or app-managed)
- [ ] Smoke tests a non-developer can run without reading Rust/CMake docs

## Needed before alpha release

- [x] Prototype release prep checklist and safe release wording (`docs/prototype-release-prep.md`)
- [ ] Enforced navigation through CEF hooks (not JSON samples only)
- [ ] Storage wipe and New Identity with real CEF storage clearing
- [ ] Tor bootstrap monitoring and browsing unlock when ready (`feature/tor-runtime-supervision-plan` — see `docs/tor-runtime-supervision-plan.md`)
- [ ] Runtime leak validation (DNS, WebRTC, proxy, storage categories)
- [ ] Security-level runtime switching with coordinated enforcement
- [ ] Reproducible build instructions and threat model review

## Needed before open-source release

- [x] Documented threat model aligned with implemented enforcement (`docs/security-threat-model-alpha.md`)
- [ ] CI that stays honest about placeholder vs active protection
- [ ] Contributor guide and code-of-conduct-appropriate issue templates
- [ ] Reproducible release builds and signed GitHub Release artifacts
- [ ] No overclaiming language in UI, docs, or marketing copy

## Safe language

Use:

- experimental prototype
- Tor-first routing pending
- browsing locked until Tor is ready
- reduces common privacy and tracking risks
- does not guarantee anonymity

Avoid:

- untraceable
- guaranteed anonymous
- military-grade / unbreakable claims

## Future roadmap branches

- [x] `feature/open-source-governance-docs` — contributing guide, conduct, security disclosure, governance checker
- [x] `feature/alpha-hardening-checklist` — final serious-alpha docs/scaffold checklist and CI-safe checker
- [x] `feature/local-alpha-runtime-validation` — local CEF/Tor runtime validation workflow (manual validation required)
- [x] `feature/local-macos-alpha-package` — local unsigned macOS alpha package for developer testing
- [x] `feature/local-cef-app-launcher-package` — macOS package launcher targets local CEF runtime path (not Safari/default browser)
- [x] `feature/brand-icon-assets` — L.T.O.R brand/logo PNG variants and local macOS package icon resources
- [x] `feature/private-alpha-release-artifact` — local private alpha artifact staging (zip, checksum, release notes)
- [x] `feature/private-alpha-standalone-artifact` — opt-in private alpha zip with standalone bundled CEF app validation
- [x] `feature/private-alpha-release-prep` — private alpha GitHub Release prep (manual upload; no automation)
- [x] `feature/manual-private-alpha-test-pass` — documented manual bundled CEF private-alpha validation report and checks
- [x] `feature/v0.1.1-private-alpha-release-prep` — v0.1.1 private alpha release docs/templates/checks (manual GitHub pre-release upload only)
- [ ] `feature/tor-runtime-supervision-plan` — Tor runtime supervision states, browsing gates, scaffold diagnostics (Tor not launched in CI)
- [ ] `feature/tor-binary-detection-scaffold` — passive Tor binary/config detection (no spawn, no network, no browsing unlock)
- [ ] `feature/tor-bootstrap-readiness-scaffold` — Tor bootstrap readiness labels (no control port, no network, browsing remains locked)
- [x] `feature/cef-tor-proxy-settings-scaffold` — CEF Tor SOCKS proxy planning and locked policy scaffold (no command-line apply, no browsing unlock; Tor not launched)
- [x] `feature/tor-readiness-gated-runtime-scaffold` — Tor-readiness gated runtime bridge (CEF proxy apply and external browsing blocked until Tor ready; no network validation)
- [x] `feature/tor-runtime-opt-in-local-launch-scaffold` — Opt-in local Tor launch scaffold (blocked by default; no bundled Tor binary; no spawn in CI)
- [ ] `feature/cef-navigation-policy-hooks` — CEF navigation/policy hook scaffolding (locked; external browsing disabled)
- [ ] `feature/cef-download-permission-policy` — CEF download permission policy scaffolding (default-deny; no active download flow)
- [ ] `feature/cef-popup-window-policy` — CEF popup/new-window policy scaffolding (default-deny; no secondary windows)
- [ ] `feature/cef-javascript-dialog-policy` — CEF JavaScript dialog policy scaffolding (default auto-dismiss; no native modal UI)
- [ ] `feature/cef-context-menu-policy` — CEF context menu policy scaffolding (default suppress; no native context menus)
- [ ] `feature/cef-devtools-policy` — CEF DevTools/inspection policy scaffolding (default deny; no remote debugging ports)
- [ ] `feature/cef-clipboard-policy` — CEF clipboard policy scaffolding (default deny; no native clipboard prompts)
- [ ] `feature/cef-file-dialog-policy` — CEF file dialog policy scaffolding (default deny; no native file chooser/save/upload prompts)
- [ ] `feature/cef-permission-request-policy` — CEF general permission request policy scaffolding (default deny; no native permission prompts)
- [ ] `feature/cef-media-device-policy` — CEF media device policy scaffolding (default deny; no camera/mic/screen prompts; no macOS privacy permissions)
- [ ] `feature/cef-printing-policy` — CEF printing policy scaffolding (default deny; no print dialog/preview/print-to-PDF; no system printer access)
- [ ] `feature/cef-ssl-certificate-policy-scaffold` — CEF SSL/certificate policy scaffolding (default fail-closed; no certificate bypass; no Keychain/trust-store automation)
- [ ] `feature/cef-request-resource-policy-scaffold` — CEF request/resource policy scaffolding (default deny; no external resource loading; no resource fetching)
- [ ] `feature/cef-cookie-policy-scaffold` — CEF cookie policy scaffolding (default deny; no cookie reads/writes/persistence; no cookie manager access)
- [ ] `feature/cef-cache-storage-policy-scaffold` — CEF cache/storage policy scaffolding (default deny; no persistent disk cache/localStorage/IndexedDB; no storage persistence)
- [ ] `feature/cef-service-worker-policy-scaffold` — CEF service-worker policy scaffolding (default deny; no service-worker registration/fetch interception/background sync/push notifications)
- [x] `feature/cef-extension-policy-scaffold` — CEF extension policy scaffolding (default deny; no extension loading/install/permissions/content scripts/native messaging)
- `feature/linux-alpha-package-scaffold` — Linux package research (future)
- `feature/windows-alpha-package-scaffold` — Windows portable package research (future)
- Real macOS `.app` / DMG packaging with signing and notarization research (separate branch; not this scaffold)

## Related docs

- `docs/local-demo.md` — how to run the current prototype
- `docs/visible-prototype.md` — dashboard panels
- `docs/releases.md` — future GitHub Releases plan
- `docs/macos-packaging-scaffold.md` — unsigned macOS packaging placeholder
- `docs/open-source-governance.md` — open-source governance overview
- `docs/alpha-hardening-checklist.md` — final serious-alpha docs/scaffold checklist
- `docs/local-alpha-runtime-validation.md` — local alpha runtime validation workflow
- `docs/local-macos-alpha-package.md` — local unsigned macOS alpha package (local CEF launcher path)
- `assets/brand/README.md` — brand icon assets (experimental prototype)
- `docs/private-alpha-release-prep.md` — private alpha GitHub Release prep
- `docs/private-alpha-artifact-build.md` — local private alpha artifact staging
- `docs/cef-enforcement-plan.md` — CEF hook mapping
- `docs/tor-runtime.md` — Tor runtime scaffold
- `docs/tor-runtime-supervision-plan.md` — Tor supervision lifecycle and browsing gate plan
