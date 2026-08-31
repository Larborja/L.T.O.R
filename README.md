# Lethe Browser

Lethe Browser: Cross the river of forgetfulness. Leave no digital tracks behind.

<p align="center">
  <img src="assets/brand/lethe-browser-icon-128.png" alt="Lethe Browser brand icon — experimental prototype; does not guarantee anonymity" width="128" height="128">
</p>

![CI](https://github.com/Larborja/L.T.O.R/actions/workflows/ci.yml/badge.svg)

Lethe Browser is an experimental Tor-first privacy browser project in **private alpha** for cybersecurity research. The v0.1 direction is a Linux desktop browser shell that uses CEF / Chromium Embedded Framework for rendering, C++ for native integration, Rust for policy modules, and TypeScript + React for browser chrome.

Formerly known as **L.T.O.R**. Internal crate/module/script/env identifiers may still use `ltor` during private alpha to avoid churn.

**Manual validation required.** This prototype is **not production ready** and is **not intended for high-risk browsing**. It does **not** guarantee anonymity. **Public downloadable release is not ready.**

The logo above is a **brand asset only** for this experimental prototype — not production ready, not a security guarantee, and does not guarantee anonymity. SVG lockups live under `assets/brand/lethe-browser-logo.svg`. LetheSec and CyberHealthScore assets are intentionally excluded from this browser repo.

Lethe Browser is designed to route browsing through Tor by default and avoid storing personal browsing data locally. It is not a replacement for Tor Browser, and it does not guarantee total anonymity against all adversaries.

## License and disclaimer

- [LICENSE](LICENSE) — MIT License (source code; no anonymity or security guarantees)
- [docs/open-source-disclaimer.md](docs/open-source-disclaimer.md) — experimental prototype disclaimer
- [docs/open-source-license-and-disclaimer.md](docs/open-source-license-and-disclaimer.md) — license/disclaimer readiness checkpoint (does not make repo public)

## Governance

- [CONTRIBUTING.md](CONTRIBUTING.md) — contribution workflow and repository boundaries
- [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) — community conduct expectations
- [SECURITY.md](SECURITY.md) — responsible disclosure policy
- [docs/open-source-governance.md](docs/open-source-governance.md) — governance overview, safe wording, and CI policy
- [docs/open-source-readiness-security-review.md](docs/open-source-readiness-security-review.md) — open-source readiness security review checkpoint (does not make repo public)
- [docs/open-source-readiness-docs-cleanup.md](docs/open-source-readiness-docs-cleanup.md) — open-source readiness docs cleanup checkpoint (does not make repo public)
- [docs/open-source-license-and-disclaimer.md](docs/open-source-license-and-disclaimer.md) — open-source license and disclaimer readiness (does not make repo public)
- [docs/open-source-ci-safety-audit.md](docs/open-source-ci-safety-audit.md) — open-source CI safety audit checkpoint (does not make repo public)
- [docs/open-source-public-repo-final-review.md](docs/open-source-public-repo-final-review.md) — **final** open-source public repo readiness review (does not make repo public)
- [docs/alpha-hardening-checklist.md](docs/alpha-hardening-checklist.md) — final serious-alpha docs/scaffold checklist
- [docs/local-alpha-runtime-validation.md](docs/local-alpha-runtime-validation.md) — local alpha runtime validation workflow
- [docs/local-macos-alpha-package.md](docs/local-macos-alpha-package.md) — local unsigned macOS alpha package (targets local CEF launcher path, not Safari)
- [docs/macos-private-alpha-tor-enabled-package.md](docs/macos-private-alpha-tor-enabled-package.md) — macOS private-alpha Tor-enabled package planning (diagnostics/check-only; not a public release)
- [docs/private-alpha-local-package-manual-validation.md](docs/private-alpha-local-package-manual-validation.md) — private-alpha local package manual validation (diagnostics/check-only; not a public release)
- [docs/private-alpha-usage.md](docs/private-alpha-usage.md) — private-alpha usage guide for developers/testers (doc-check only; not a public release)
- [docs/private-alpha-release-readiness-review.md](docs/private-alpha-release-readiness-review.md) — private-alpha release-readiness review (doc-check only; public release not ready by default)
- [docs/private-alpha-distribution-blockers.md](docs/private-alpha-distribution-blockers.md) — private-alpha distribution blockers checklist (doc-check only; public release blocked)
- [docs/private-alpha-final-review-notes.md](docs/private-alpha-final-review-notes.md) — final private-alpha review notes (doc-check only; ready for local runbook planning; public release not ready)
- [docs/private-alpha-local-package-runbook.md](docs/private-alpha-local-package-runbook.md) — private-alpha local package runbook (doc-check only; manual local validation; public release not ready)
- [docs/private-alpha-local-package-validation-results.md](docs/private-alpha-local-package-validation-results.md) — private-alpha local package validation-results scaffold (doc-check only; results default NOT RUN; public release not ready)
- [docs/private-alpha-local-package-first-run-notes.md](docs/private-alpha-local-package-first-run-notes.md) — private-alpha local package first-run notes scaffold (doc-check only; first run default NOT RUN; public release not ready)
- [docs/private-alpha-local-app-confirmation.md](docs/private-alpha-local-app-confirmation.md) — private-alpha local app confirmation checkpoint (doc-check only; default NOT CONFIRMED; public release not ready)
- [docs/private-alpha-manual-run-attempt.md](docs/private-alpha-manual-run-attempt.md) — private-alpha manual run attempt checkpoint (doc-check only; run default NOT RUN; public release not ready)
- [docs/private-alpha-manual-run-results.md](docs/private-alpha-manual-run-results.md) — private-alpha manual run results (honest recording; app NOT CONFIRMED; public release not ready)
- [docs/private-alpha-local-env-setup-guide.md](docs/private-alpha-local-env-setup-guide.md) — private-alpha local environment setup guide (doc-check only; setup default NOT RUN/PENDING; public release not ready)
- [docs/private-alpha-local-env-validation-results.md](docs/private-alpha-local-env-validation-results.md) — private-alpha local environment validation results (honest recording; Tor/CEF BLOCKED; public release not ready)
- [docs/private-alpha-local-cef-env-wire-up.md](docs/private-alpha-local-cef-env-wire-up.md) — private-alpha local CEF environment wire-up (doc-check only; `LTOR_CEF_ROOT` default BLOCKED; public release not ready)
- [docs/private-alpha-local-tor-env-wire-up.md](docs/private-alpha-local-tor-env-wire-up.md) — private-alpha local Tor environment wire-up (doc-check only; `tor`/`LTOR_TOR_BINARY` default BLOCKED; public release not ready)
- [docs/private-alpha-local-env-recheck.md](docs/private-alpha-local-env-recheck.md) — private-alpha local environment recheck (honest combined Tor/CEF/env recording; env NOT READY; app NOT CONFIRMED; public release not ready)
- [docs/private-alpha-local-env-blocker-resolution-plan.md](docs/private-alpha-local-env-blocker-resolution-plan.md) — private-alpha local environment blocker-resolution plan (ordered CEF/Tor prerequisite resolution; public release not ready)
- [docs/private-alpha-local-env-blocker-follow-up.md](docs/private-alpha-local-env-blocker-follow-up.md) — private-alpha local environment blocker follow-up (no blockers resolved; app-run retry blocked; public release not ready)
- [docs/private-alpha-local-prereq-install-notes.md](docs/private-alpha-local-prereq-install-notes.md) — private-alpha local prerequisite install notes (developer-supplied Tor/CEF setup outside repo; public release not ready)
- [docs/private-alpha-local-prereq-blocked-record.md](docs/private-alpha-local-prereq-blocked-record.md) — private-alpha local prerequisite blocked record (prerequisites still BLOCKED; app-run retry blocked; public release not ready)
- [docs/private-alpha-local-prereq-local-setup-guide.md](docs/private-alpha-local-prereq-local-setup-guide.md) — private-alpha local prerequisite local setup guide (manual Tor/CEF config outside repo; public release not ready)
- [docs/private-alpha-local-prereq-setup-status-record.md](docs/private-alpha-local-prereq-setup-status-record.md) — private-alpha local prerequisite setup status record (prerequisites still BLOCKED; app-run retry blocked; public release not ready)
- [docs/private-alpha-local-prereq-manual-action-checklist.md](docs/private-alpha-local-prereq-manual-action-checklist.md) — private-alpha local prerequisite manual action checklist (manual Tor/CEF actions outside repo; app-run retry blocked; public release not ready)
- [docs/private-alpha-local-prereq-action-status-record.md](docs/private-alpha-local-prereq-action-status-record.md) — private-alpha local prerequisite action status record (prerequisites still BLOCKED; app-run retry blocked; public release not ready)
- [docs/private-alpha-local-prereq-final-blocked-summary.md](docs/private-alpha-local-prereq-final-blocked-summary.md) — private-alpha local prerequisite final blocked summary (pause app-run work; prerequisites still BLOCKED; public release not ready)
- [docs/private-alpha-local-prereq-recheck.md](docs/private-alpha-local-prereq-recheck.md) — private-alpha local prerequisite recheck (Tor/CEF PASS; env READY for retry planning; app NOT CONFIRMED; public release not ready)
- [docs/private-alpha-local-app-run-retry.md](docs/private-alpha-local-app-run-retry.md) — private-alpha local app-run retry record (app run ATTEMPTED; Keychain prompt DENIED; app closed on its own; app NOT CONFIRMED; public release not ready)
- [docs/private-alpha-app-run-retry-keychain-failure-record.md](docs/private-alpha-app-run-retry-keychain-failure-record.md) — private-alpha app-run retry keychain failure record (Keychain/Safe Storage prompt DENIED; `userCanceledErr (-128)`; app closed on its own; docs/check-only; fix deferred to `feature/cef-keychain-safe-storage-avoidance`; app NOT CONFIRMED; public release BLOCKED)
- [docs/cef-keychain-safe-storage-avoidance.md](docs/cef-keychain-safe-storage-avoidance.md) — CEF Keychain / Chromium Safe Storage avoidance scaffold (conservative `--password-store=basic` / `--use-mock-keychain` switches applied via `OnBeforeCommandLineProcessing`; no Keychain access requested; no secrets stored; default-deny hardening intact; app NOT CONFIRMED pending manual retry; public release BLOCKED)
- [docs/private-alpha-app-run-retry-after-keychain-avoidance.md](docs/private-alpha-app-run-retry-after-keychain-avoidance.md) — private-alpha app-run retry after keychain avoidance (single sanctioned local retry; Keychain/Safe Storage prompt did not appear per log evidence; window created + message loop entered; app stayed open for the attempt window; limited local first-window run only; app NOT CONFIRMED; public release BLOCKED)
- [docs/private-alpha-local-first-window-confirmation.md](docs/private-alpha-local-first-window-confirmation.md) — private-alpha local first-window confirmation status (attended clean-close confirmation PENDING; not performed in automated session; unattended path exits via SIGTERM timeout; app NOT CONFIRMED; public release BLOCKED)
- [docs/private-alpha-manual-close-path-plan.md](docs/private-alpha-manual-close-path-plan.md) — private-alpha manual-close path plan + local-only opt-in `--attempt-window-manual-close` mode (waits for a manual window close so an attended run can record `shutdown_clean: true`; no GUI automation; not in CI; app NOT CONFIRMED; public release BLOCKED)
- [docs/private-alpha-attended-manual-close-run.md](docs/private-alpha-attended-manual-close-run.md) — private-alpha attended manual-close run status (attended run PENDING in automated session; superseded by summary when developer run completes; sanctioned `--attempt-window-manual-close` runbook; no GUI automation; public release BLOCKED)
- [docs/private-alpha-local-first-window-confirmation-summary.md](docs/private-alpha-local-first-window-confirmation-summary.md) — private-alpha local first-window confirmation summary (LIMITED CONFIRMED for this developer machine: locked start page + clean manual close; Keychain prompt NOT OBSERVED; browsing/Tor/proxy/leak NOT CONFIRMED; not production ready; public release BLOCKED)
- [docs/private-alpha-tor-launch-readiness-review.md](docs/private-alpha-tor-launch-readiness-review.md) — private-alpha Tor launch readiness review (scaffold READY FOR REVIEW / READY FOR EXPLICIT OPT-IN PLANNING; live spawn BLOCKED; Tor NOT ATTEMPTED; no browsing/leak/anonymity claims; public release BLOCKED)
- [docs/private-alpha-tor-launch-manual-opt-in-plan.md](docs/private-alpha-tor-launch-manual-opt-in-plan.md) — private-alpha Tor launch manual opt-in plan (future attended launch sequence, preflight, pass/fail, evidence template; does not launch Tor; Tor NOT ATTEMPTED; public release BLOCKED)
- [docs/private-alpha-tor-launch-manual-opt-in-attempt.md](docs/private-alpha-tor-launch-manual-opt-in-attempt.md) — private-alpha Tor launch manual opt-in attempt record (BLOCKED BY EXECUTION BOUNDARY; no live command; Tor NOT ATTEMPTED; public release BLOCKED)
- [docs/private-alpha-tor-launch-opt-in-gate-hardening.md](docs/private-alpha-tor-launch-opt-in-gate-hardening.md) — private-alpha Tor launch opt-in gate hardening (docs/check-only; consolidates the explicit env gate contract; gated `#[cfg(not(test))]` spawn exists but default remains BLOCKED; Tor NOT ATTEMPTED; public release BLOCKED)
- [docs/private-alpha-tor-launch-gated-live-attempt.md](docs/private-alpha-tor-launch-gated-live-attempt.md) — private-alpha Tor launch gated live attempt harness (local-only `ltor-tor-manual-live-spawn` bin + `run-local-tor-demo.sh --manual-live-spawn`; delegates only to the existing gated spawn; live attempt NOT PERFORMED; default BLOCKED; CI no-spawn; public release BLOCKED)
- [docs/private-alpha-tor-launch-live-attempt-record.md](docs/private-alpha-tor-launch-live-attempt-record.md) — private-alpha Tor launch live attempt record (one human-attended gated `--manual-live-spawn`; minimal `tor --version` SUCCESS; Tor bootstrap NOT CONFIRMED; CEF app NOT LAUNCHED; CEF proxy apply NOT PERFORMED; public release BLOCKED)
- [docs/private-alpha-tor-launch-minimal-success-record.md](docs/private-alpha-tor-launch-minimal-success-record.md) — private-alpha Tor launch minimal success record (LIMITED CONFIRMED for gated `tor --version` spawn only; Tor bootstrap NOT CONFIRMED; SOCKS readiness NOT CONFIRMED; CEF app NOT LAUNCHED; CEF proxy apply NOT PERFORMED; public release BLOCKED)
- [docs/private-alpha-tor-bootstrap-readiness-plan.md](docs/private-alpha-tor-bootstrap-readiness-plan.md) — private-alpha Tor bootstrap readiness plan (docs/check-only; defines bootstrap evidence, gates, stop conditions; recommends daemon lifecycle scaffold next; Tor bootstrap NOT CONFIRMED; public release BLOCKED)
- [docs/private-alpha-tor-daemon-lifecycle-scaffold.md](docs/private-alpha-tor-daemon-lifecycle-scaffold.md) — private-alpha Tor daemon lifecycle scaffold (Rust planning-only; fixed `--DataDirectory`/`--SocksPort` shape; daemon start blocked; Tor bootstrap NOT CONFIRMED; public release BLOCKED)
- [docs/private-alpha-tor-bootstrap-manual-attempt-plan.md](docs/private-alpha-tor-bootstrap-manual-attempt-plan.md) — private-alpha Tor bootstrap manual attempt plan (docs/check-only; gates, command shape, output/shutdown/evidence/stop criteria; attempt PLANNED / NOT PERFORMED; Tor bootstrap NOT CONFIRMED; public release BLOCKED)
- [docs/private-alpha-tor-bootstrap-output-capture-scaffold.md](docs/private-alpha-tor-bootstrap-output-capture-scaffold.md) — private-alpha Tor bootstrap bounded sanitized output-capture scaffold (Rust planning + synthetic sanitizer; live capture inactive; Tor bootstrap NOT CONFIRMED; public release BLOCKED)
- [docs/private-alpha-tor-daemon-shutdown-cleanup-scaffold.md](docs/private-alpha-tor-daemon-shutdown-cleanup-scaffold.md) — private-alpha Tor daemon shutdown/cleanup scaffold (Rust planning + synthetic path policy; live shutdown/cleanup inactive; Tor bootstrap NOT CONFIRMED; public release BLOCKED)
- [docs/private-alpha-tor-bootstrap-attempt-harness-scaffold.md](docs/private-alpha-tor-bootstrap-attempt-harness-scaffold.md) — private-alpha Tor bootstrap attempt harness scaffold (composes lifecycle/output/shutdown plans; live attempt blocked; Tor bootstrap NOT CONFIRMED; public release BLOCKED)
- [docs/private-alpha-tor-bootstrap-harness-manual-run-plan.md](docs/private-alpha-tor-bootstrap-harness-manual-run-plan.md) — private-alpha Tor bootstrap harness manual run plan (docs/check-only; gates/command/evidence/pass-fail/stop criteria; run PLANNED / NOT PERFORMED; Tor bootstrap NOT CONFIRMED; public release BLOCKED)
- [docs/private-alpha-tor-bootstrap-live-enable-scaffold.md](docs/private-alpha-tor-bootstrap-live-enable-scaffold.md) — private-alpha Tor bootstrap live-enable scaffold (gate evaluation for future manual run; live-enable NOT EXECUTED; Tor bootstrap NOT CONFIRMED; public release BLOCKED)
- [docs/private-alpha-tor-bootstrap-manual-run-record.md](docs/private-alpha-tor-bootstrap-manual-run-record.md) — private-alpha Tor bootstrap manual run record (docs/check-only; FAIL BLOCKED — missing live bootstrap run command; Tor bootstrap NOT CONFIRMED; public release BLOCKED)
- [docs/private-alpha-tor-bootstrap-manual-run-record-2.md](docs/private-alpha-tor-bootstrap-manual-run-record-2.md) — private-alpha Tor bootstrap manual run record 2 (docs/check-only; one gated execute via repo-supported command; result **inconclusive** / no sanitized output; Tor bootstrap NOT CONFIRMED; public release BLOCKED)
- [docs/private-alpha-tor-bootstrap-live-run-command-scaffold.md](docs/private-alpha-tor-bootstrap-live-run-command-scaffold.md) — private-alpha Tor bootstrap live-run command scaffold (`ltor-tor-bootstrap-manual-run`, `--manual-bootstrap-plan`, `--manual-bootstrap-run`; fixed daemon argv; execute delegates to gated execution scaffold; Tor bootstrap NOT CONFIRMED; public release BLOCKED)
- [docs/private-alpha-tor-bootstrap-live-run-execution-scaffold.md](docs/private-alpha-tor-bootstrap-live-run-execution-scaffold.md) — private-alpha Tor bootstrap live-run execution scaffold (gated bounded daemon path; CI/tests/default no-live; Tor bootstrap NOT CONFIRMED; public release BLOCKED)
- [assets/brand/README.md](assets/brand/README.md) — brand icon assets (experimental prototype; brand asset only)
- [docs/lethe-browser-brand-assets.md](docs/lethe-browser-brand-assets.md) — Lethe Browser Figma brand assets (LetheSec/CyberHealthScore excluded)
- [docs/private-alpha-release-prep.md](docs/private-alpha-release-prep.md) — private alpha GitHub Release prep (`v0.1.1-private-alpha` / `L.T.O.R v0.1.1 Private Alpha`; manual pre-release upload only)
- [docs/private-alpha-artifact-build.md](docs/private-alpha-artifact-build.md) — local private alpha artifact staging workflow
- [docs/templates/local-alpha-runtime-validation-results.md](docs/templates/local-alpha-runtime-validation-results.md) — manual validation results template
- [docs/templates/private-alpha-release-notes.md](docs/templates/private-alpha-release-notes.md) — private alpha release notes template
- [docs/templates/private-alpha-artifact-checklist.md](docs/templates/private-alpha-artifact-checklist.md) — private alpha artifact checklist template
- [docs/templates/private-alpha-validation-report.md](docs/templates/private-alpha-validation-report.md) — manual bundled CEF private-alpha validation report template
- [docs/tor-runtime-supervision-plan.md](docs/tor-runtime-supervision-plan.md) — Tor supervision lifecycle, browsing gates, scaffold diagnostics (Tor not launched in normal CI)
- Passive Tor detection: `ltor_tor::detect_passive_tor_configuration()` — env/filesystem only; see `docs/tor-runtime-supervision-plan.md`
- Bootstrap readiness: `ltor_tor::resolve_passive_bootstrap_readiness()` — planning labels only; no control-port connection in normal CI
- CEF proxy planning: `ltor_tor::plan_cef_tor_proxy_settings()` — planned SOCKS5 flags only; not applied to CEF command line in normal CI
- CEF navigation policy: `BrowserSession::cef_navigation_policy_diagnostics()` — locked scaffold; external browsing disabled in normal CI
- CEF download permission policy: `BrowserSession::cef_download_permission_diagnostics()` — default-deny; downloads blocked in normal CI
- CEF popup/new-window policy: `BrowserSession::cef_popup_window_policy_diagnostics()` — default-deny; popups blocked in normal CI
- CEF JavaScript dialog policy: `BrowserSession::cef_javascript_dialog_policy_diagnostics()` — default auto-dismiss; dialogs blocked in normal CI
- CEF context menu policy: `BrowserSession::cef_context_menu_policy_diagnostics()` — default suppress; context menus blocked in normal CI
- CEF DevTools/inspection policy: `BrowserSession::cef_devtools_policy_diagnostics()` — default deny; DevTools/inspect/remote debugging blocked in normal CI
- CEF clipboard policy: `BrowserSession::cef_clipboard_policy_diagnostics()` — default deny; clipboard read/write/copy/cut/paste blocked in normal CI
- CEF file dialog policy: `BrowserSession::cef_file_dialog_policy_diagnostics()` — default deny; open/save/upload/directory dialogs blocked in normal CI
- CEF permission request policy: `BrowserSession::cef_permission_request_policy_diagnostics()` — default deny; geolocation/media/device/notification permissions blocked in normal CI
- CEF media device policy: `BrowserSession::cef_media_device_policy_diagnostics()` — default deny; camera/microphone/capture/enumeration/getUserMedia blocked in normal CI
- CEF printing policy: `BrowserSession::cef_printing_policy_diagnostics()` — default deny; print dialog/preview/print-to-PDF/system printer blocked in normal CI
- CEF SSL/certificate policy: `BrowserSession::cef_ssl_certificate_policy_diagnostics()` — default fail-closed; certificate bypass/exceptions/TLS fallback blocked in normal CI
- CEF request/resource policy: `BrowserSession::cef_request_resource_policy_diagnostics()` — default deny; external/clearnet/WebSocket/WebRTC/subresource requests blocked in normal CI
- CEF cookie policy: `BrowserSession::cef_cookie_policy_diagnostics()` — default deny; cookie reads/writes/persistence/third-party/manager access blocked in normal CI
- CEF cache/storage policy: `BrowserSession::cef_cache_storage_policy_diagnostics()` — default deny; persistent disk cache/localStorage/IndexedDB/Cache Storage API/third-party storage blocked in normal CI
- CEF service-worker policy: `BrowserSession::cef_service_worker_policy_diagnostics()` — default deny; service-worker registration/fetch interception/background sync/push notifications blocked in normal CI
- CEF extension policy: `BrowserSession::cef_extension_policy_diagnostics()` — default deny; extension loading/install/permissions/content scripts/native messaging blocked in normal CI
- CEF Tor proxy settings policy: `BrowserSession::cef_tor_proxy_settings_policy_diagnostics()` — planned but not live-applied; Tor not launched; external browsing blocked until Tor ready in normal CI
- Tor-readiness gated runtime: `BrowserSession::cef_tor_readiness_gate_diagnostics()` — CEF proxy apply and external browsing blocked until Tor readiness; no network validation in normal CI
- Opt-in local Tor launch: `BrowserSession::cef_tor_opt_in_launch_diagnostics()` — local Tor launch blocked by default; no bundled Tor binary; explicit opt-in required for future manual validation

Validate governance docs: `./scripts/check-open-source-governance.sh`  
Validate open-source readiness security review: `./scripts/check-open-source-readiness-security-review.sh`  
Validate open-source readiness docs cleanup: `./scripts/check-open-source-readiness-docs-cleanup.sh`  
Validate open-source license and disclaimer: `./scripts/check-open-source-license-and-disclaimer.sh`  
Validate open-source CI safety audit: `./scripts/check-open-source-ci-safety-audit.sh`  
Validate final open-source public repo readiness: `./scripts/check-open-source-public-repo-final-review.sh`  
Validate alpha hardening checklist: `./scripts/check-alpha-hardening-checklist.sh`  
Validate local alpha runtime validation: `./scripts/check-local-alpha-runtime-validation.sh`  
Validate local macOS alpha package: `./scripts/check-local-macos-alpha-package.sh`  
Validate local CEF app launcher package: `./scripts/check-local-cef-app-launcher-package.sh`  
Validate brand icon assets: `./scripts/check-brand-icon-assets.sh`  
Validate Lethe Browser Figma brand assets: `./scripts/check-lethe-browser-brand-assets.sh`
Local unsigned macOS `.app` targets the **local CEF runtime path** via `run-local-cef-demo.sh --start-page` — **not** Safari/default browser. Still **unsigned**, **not notarized**. CEF and Tor remain **external** dependencies. Brand icons copy into package resources when present (`assets/brand/`).
Validate private alpha release prep: `./scripts/check-private-alpha-release-prep.sh`  
Validate private alpha artifact workflow: `./scripts/check-private-alpha-artifact.sh`  
Validate Tor runtime supervision plan: `./scripts/check-tor-runtime-supervision-plan.sh`  
Stage private alpha release artifacts locally: `./scripts/build-private-alpha-artifact.sh --build` → `build/private-alpha-release/LTOR-macOS-private-alpha-unsigned.zip` (**manual private GitHub pre-release upload only** for `v0.1.1-private-alpha` — unsigned, not notarized, private testing).
Stage opt-in standalone CEF private alpha artifact locally: `LTOR_INCLUDE_LOCAL_CEF_BUNDLE=1 ./scripts/build-private-alpha-artifact.sh --build` (requires local `LTOR_CEF_ROOT`; CEF runtime files are copied into generated `build/` output only; Tor is not bundled).

Path A validated private-alpha app (v0.1.1):
- **Validated artifact:** `build/v0.1.1-path-a/Lethe-Browser-v0.1.1-private-alpha-macos-unsigned.zip` (`9d73902d801759568e60c9ae02e0104915854543b86bfda17f4bde5dc7c746fd`, `path_a_v0_1_1_tor_proxy_ready_browsing_enabled_private_alpha`)
- **No upload / no GitHub Release yet** — see `docs/v0.1.1-path-a-release-upload-preflight.md` (`PREPARED`, human approval required)
- **Unsigned/unnotarized private-alpha**, not production ready, no anonymity guarantee, external leak tests **NOT RUN**
- Validate: `./scripts/check-v0.1.1-path-a-release-upload-preflight.sh` / `./scripts/ltor-prototype.sh v0.1.1-path-a-release-upload-preflight-check`
- **Path B controlled leak/release validation required before upload decision** — see `docs/v0.1.1-path-b-controlled-leak-and-release-validation.md` (`PREPARED`, `path_b_v0_1_1_controlled_leak_tests_not_run`)
- **Path C signing/notarization is optional later** if Apple Developer account is available — see `docs/v0.1.1-path-c-apple-developer-signing-notarization-plan.md`
- Release remains blocked until human review

v0.1.2 private-alpha readiness batch (planning only, no upload/release/visibility/signing):
- `docs/v0.1.2-private-alpha-readiness-batch.md` (`PREPARED`, v0.1.1 `9d739...` uploaded and verified, no new release in this branch)
- `docs/v0.1.2-lethe-home-internal-url-plan.md` (Lethe home `file://` known limitation → `lethe://home`, no network, fail-closed preserved)
- `docs/v0.1.2-fail-closed-manual-validation-plan.md` (safe manual fail-closed, `PASS`/`FAIL`/`INCONCLUSIVE`/`BLOCKER`)
- `docs/v0.1.2-private-alpha-tester-handoff.md` (private repo, SHA `9d739...`, unsigned, right-click Open, no Gatekeeper disable, no VPN/ad-blocking)
- `docs/v0.1.2-apple-developer-signing-readiness.md` (planning only, no Apple ID/certs/keys, local/manual flow, new SHA if signed)
- Current v0.1.1 release artifact SHA remains `9d73902d801759568e60c9ae02e0104915854543b86bfda17f4bde5dc7c746fd` — v0.1.1 remains private alpha, no new release in this branch

## Current Status

Implemented now:

- Standalone repository structure for the Lethe Browser.
- Native C++ desktop shell placeholder with an application entry point, config object, and browser shell lifecycle abstraction.
- CMake support for building without CEF and for accepting a user-provided CEF SDK path.
- React/Vite browser chrome placeholder with title, tab strip, address bar, navigation buttons, New Identity button, Tor status, and Security Level status.
- Rust policy crates for core config, Tor process state, network policy, ephemeral storage policy, fingerprint policy, tracker policy, isolation policy, security policy, and session lifecycle placeholders.
- Fingerprint policy model with Standard, Safer, and Safest protection levels and per-surface planned controls.
- Tracker-blocking policy model with Standard, Aggressive, and Strict protection levels and built-in content-blocking rules.
- Site-isolation policy model with Standard, Strict, and Maximum isolation levels and session-only storage partition placeholders.
- Unified security-level policy model with Standard, Safer, and Safest levels coordinating the sub-policy layers.
- JSON policy config loader in `ltor-core` that parses and validates `configs/browser/default-policy.json`.
- Native policy bridge placeholder between Rust policy loading and the C++ desktop shell.
- Native Tor status bridge placeholder between Rust Tor runtime state and the C++ desktop shell and React UI.
- New Identity session wipe foundation coordinating storage, site isolation, and Tor circuit reset placeholders.
- Browser navigation policy foundation for allow/block/defer decisions based on Tor readiness, wipe state, and URL safety.
- Download policy foundation for privacy-first download decisions, metadata rules, and resume behavior placeholders.
- CEF policy enforcement plan mapping Rust policies to future CEF/Chromium hooks, with native C++ scaffolding.
- Safe placeholder wipe plans for explicit app storage roots, with dangerous path rejection.
- Documentation for architecture, privacy claims, threat model, planned security tests, and development environment setup.
- GitHub Actions CI workflow validating UI build, Rust formatting/tests, and native placeholder build on pull requests and pushes to `main`.
- Pinned Rust toolchain (`rust-toolchain.toml`) and workspace `rustfmt.toml` for reproducible formatting.
- Rust policy enforcement harness (`ltor-policy-tests`) validating privacy defaults across policy crates.
- Storage wipe verification harness for session wipe planning and scoped temporary test cleanup.
- Native enforcement state machine coordinating policy/Tor/wipe gating before CEF hooks are active.
- Native shell runtime scaffold centralizing startup sequencing, bridge summaries, and future CEF/Tor wiring points.
- Local CEF SDK build documentation and `third_party_local/cef/` convention (SDK not vendored; optional local path only).
- Local-only CEF browser runtime scaffold (`ltor-cef-runtime`) behind `LTOR_ENABLE_LOCAL_CEF` (not built in CI).
- Local CEF first-window attempt path (opt-in via `LTOR_CEF_ATTEMPT_FIRST_WINDOW=1` when libcef is linked).
- Placeholder navigation gate wiring from native shell / CEF runtime scaffold through hook stubs to the action gate adapter.
- CEF navigation action-gate adapter (`CefNavigationGateAdapter`) for future OnBeforeBrowse callbacks (CI-safe dry-run; no CEF headers in normal builds).
- Placeholder download gate wiring from native shell / CEF runtime scaffold through hook stubs to the download policy / action gate adapter.
- CEF download action-gate adapter (`CefDownloadGateAdapter`) for future OnBeforeDownload callbacks (CI-safe dry-run; no CEF headers in normal builds).
- CEF permission/popup action-gate adapter (`CefPermissionGateAdapter`) for future permission and new-window callbacks (CI-safe dry-run; sensitive permissions blocked by default).
- CEF external protocol action-gate adapter (`CefProtocolGateAdapter`) for future OnProtocolExecution callbacks (CI-safe dry-run; external handlers blocked by default).
- CEF Tor SOCKS proxy settings scaffold (`CefTorProxyAdapter`, `apply_cef_tor_proxy_settings_scaffold_defaults`) for future Chromium proxy flags (CI-safe dry-run; `cef_proxy_applied_to_command_line: false`; clearnet fallback disabled by default).
- CEF navigation/policy hooks scaffold (`CefNavigationPolicyHookScaffold`, `cef_navigation_policy_hooks.cpp`) for future handler wiring (CI-safe; `cef_policy_enforcement_mode: locked_scaffold`; external browsing disabled).
- CEF download permission policy scaffold (`CefDownloadPermissionPolicyScaffold`, `cef_download_permission_policy.cpp`) for future OnBeforeDownload permission gating (CI-safe; `cef_download_permission_default: deny`; no save dialog).
- CEF popup/new-window policy scaffold (`CefPopupWindowPolicyScaffold`, `cef_popup_window_policy.cpp`) for future OnBeforePopup permission gating (CI-safe; `cef_popup_window_permission_default: deny`; no secondary windows).
- CEF JavaScript dialog policy scaffold (`CefJavascriptDialogPolicyScaffold`, `cef_javascript_dialog_policy.cpp`) for future OnJSDialog / OnBeforeUnloadDialog gating (CI-safe; `cef_javascript_dialog_permission_default: auto_dismiss`; no native modal UI).
- CEF context menu policy scaffold (`CefContextMenuPolicyScaffold`, `cef_context_menu_policy.cpp`) for future OnBeforeContextMenu / OnContextMenuCommand gating (CI-safe; `cef_context_menu_permission_default: suppress`; no native context menus).
- CEF DevTools/inspection policy scaffold (`CefDevtoolsPolicyScaffold`, `cef_devtools_policy.cpp`) for future ShowDevTools / inspect element / remote debugging gating (CI-safe; `cef_devtools_permission_default: deny`; no remote debugging ports).
- CEF clipboard policy scaffold (`CefClipboardPolicyScaffold`, `cef_clipboard_policy.cpp`) for future clipboard read/write and copy/cut/paste command gating (CI-safe; `cef_clipboard_permission_default: deny`; no native clipboard permission prompts).
- CEF file dialog policy scaffold (`CefFileDialogPolicyScaffold`, `cef_file_dialog_policy.cpp`) for future open/save/upload/directory dialog gating (CI-safe; `cef_file_dialog_permission_default: deny`; no native file chooser prompts).
- CEF permission request policy scaffold (`CefPermissionRequestPolicyScaffold`, `cef_permission_request_policy.cpp`) for future CefPermissionHandler gating (CI-safe; `cef_permission_request_default: deny`; no native permission prompts).
- CEF media device policy scaffold (`CefMediaDevicePolicyScaffold`, `cef_media_device_policy.cpp`) for future getUserMedia / enumerateDevices / screen capture gating (CI-safe; `cef_media_device_permission_default: deny`; no native prompts; no macOS privacy permissions).
- CEF printing policy scaffold (`CefPrintingPolicyScaffold`, `cef_printing_policy.cpp`) for future print dialog / print-to-PDF / system printer gating (CI-safe; `cef_printing_permission_default: deny`; no local file/PDF output paths).
- CEF SSL/certificate policy scaffold (`CefSslCertificatePolicyScaffold`, `cef_ssl_certificate_policy.cpp`) for future certificate error / mixed content / HSTS / client cert gating (CI-safe; `cef_ssl_certificate_permission_default: fail_closed`; no Keychain/trust-store access).
- CEF request/resource policy scaffold (`CefRequestResourcePolicyScaffold`, `cef_request_resource_policy.cpp`) for future main-frame / subresource / XHR / WebSocket request gating (CI-safe; `cef_request_resource_permission_default: deny`; packaged local start-page only; no resource fetching).
- CEF cookie policy scaffold (`CefCookiePolicyScaffold`, `cef_cookie_policy.cpp`) for future cookie read/write/persistence/manager gating (CI-safe; `cef_cookie_permission_default: deny`; no cookie allowlists; no cookie persistence paths).
- CEF cache/storage policy scaffold (`CefCacheStoragePolicyScaffold`, `cef_cache_storage_policy.cpp`) for future cache/localStorage/IndexedDB/Cache Storage API gating (CI-safe; `cef_cache_storage_permission_default: deny`; no storage allowlists; no storage persistence paths).
- CEF service-worker policy scaffold (`CefServiceWorkerPolicyScaffold`, `cef_service_worker_policy.cpp`) for future service-worker registration/fetch/background-sync gating (CI-safe; `cef_service_worker_permission_default: deny`; no service-worker allowlists; no service-worker persistence paths).
- CEF extension policy scaffold (`CefExtensionPolicyScaffold`, `cef_extension_policy.cpp`) for future extension load/install/content-script/native-messaging gating (CI-safe; `cef_extension_permission_default: deny`; no extension allowlists; no extension persistence paths).
- CEF Tor proxy settings policy scaffold (`CefTorProxySettingsScaffold`, `cef_tor_proxy_settings.cpp`) for future CefInitialize Tor SOCKS proxy gating when Tor ready (CI-safe; `cef_tor_proxy_live_apply_enabled: false`; no clearnet fallback; no proxy bypass; Tor not launched).
- Tor-readiness gated runtime scaffold (`CefTorReadinessGateScaffold`, `cef_tor_readiness_gate.cpp`, `ltor_tor::plan_tor_readiness_gated_runtime()`) for future CEF proxy apply and external browsing unlock when Tor ready (CI-safe; `cef_proxy_apply_blocked_until_tor_ready: true`; no network validation).
- Opt-in local Tor launch scaffold (`CefTorOptInLaunchScaffold`, `cef_tor_opt_in_launch.cpp`, `ltor_tor::plan_tor_opt_in_local_launch()`) for future explicit private-alpha local Tor launch (CI-safe; `tor_local_launch_enabled_by_default: false`; no Tor spawn; no bundled Tor binary).
- Opt-in Tor launch command scaffold (`CefTorOptInLaunchCommandScaffold`, `cef_tor_opt_in_launch_command.cpp`, `ltor_tor::plan_tor_opt_in_launch_command()`) for explicit private-alpha command/planning path (CI-safe; `tor_opt_in_launch_command_enabled_by_default: false`; diagnostics/check only; no Tor spawn in CI/default runtime).
- Tor runtime manual validation plan (`ltor_tor::plan_tor_runtime_manual_validation()`, [docs/tor-runtime-manual-validation-plan.md](docs/tor-runtime-manual-validation-plan.md)) for conservative local-only validation checklist (CI-safe; docs/diagnostics/check-only; no Tor spawn; no network tests).
- Tor runtime readiness status command (`ltor_tor::plan_tor_runtime_readiness_status()`, [docs/tor-runtime-readiness-status.md](docs/tor-runtime-readiness-status.md)) for diagnostics-only readiness/gating report (CI-safe; no Tor spawn; no network/DNS/leak tests).
- Tor runtime local binary detection (`ltor_tor::plan_tor_runtime_local_binary_detection()`, [docs/tor-runtime-local-binary-detection.md](docs/tor-runtime-local-binary-detection.md)) for diagnostics-only optional `LTOR_TOR_BINARY` path labeling (CI-safe; no Tor execution; no spawn; external browsing not unlocked).
- Tor runtime opt-in process supervision (`ltor_tor::plan_tor_runtime_opt_in_process_supervision()`, [docs/tor-runtime-opt-in-process-supervision.md](docs/tor-runtime-opt-in-process-supervision.md)) for diagnostics-only future supervised Tor lifecycle labels (CI-safe; disabled by default; no spawn; no PID; external browsing not unlocked).
- Tor runtime readiness from local process (`ltor_tor::plan_tor_runtime_readiness_from_local_process()`, [docs/tor-runtime-readiness-from-local-process.md](docs/tor-runtime-readiness-from-local-process.md)) for diagnostics-only readiness labels from a future supervised process (CI-safe; disabled by default; no live process observation; CEF proxy apply and external browsing not unlocked).
- Tor runtime opt-in launch execution gate (`ltor_tor::plan_tor_runtime_opt_in_launch_execution_gate()`, [docs/tor-runtime-opt-in-launch-execution-gate.md](docs/tor-runtime-opt-in-launch-execution-gate.md)) for diagnostics-only final execution gate before future local/manual Tor launch (CI-safe; disabled by default; execution blocked; no Tor spawn; external browsing not unlocked).
- Tor runtime manual launch dry-run report (`ltor_tor::plan_tor_runtime_manual_launch_dry_run_report()`, [docs/tor-runtime-manual-launch-dry-run-report.md](docs/tor-runtime-manual-launch-dry-run-report.md)) for diagnostics-only consolidated launch planning report (CI-safe; disabled by default; dry-run labels only; no Tor execution; CEF proxy apply and external browsing remain locked).
- Tor runtime manual launch opt-in wire-up (`ltor_tor::plan_tor_runtime_manual_launch_opt_in_wire_up()`, [docs/tor-runtime-manual-launch-opt-in-wire-up.md](docs/tor-runtime-manual-launch-opt-in-wire-up.md)) for diagnostics-only structural wire-up of launch planning gates (CI-safe; disabled by default; gates connected as labels; no Tor execution; not the live launch branch).
- Tor runtime private-alpha launch plan review (`ltor_tor::plan_tor_runtime_private_alpha_launch_plan_review()`, [docs/tor-runtime-private-alpha-launch-plan-review.md](docs/tor-runtime-private-alpha-launch-plan-review.md)) for diagnostics-only review checkpoint before any live Tor launch work (CI-safe; all gates reviewed; conservative next-step recommendation; no live execution).
- Tor runtime private-alpha local execution design (`ltor_tor::plan_tor_runtime_private_alpha_local_execution_design()`, [docs/tor-runtime-private-alpha-local-execution-design.md](docs/tor-runtime-private-alpha-local-execution-design.md)) for diagnostics-only design checkpoint before carefully gated local Tor execution (CI-safe; prerequisites/env gates/failure modes/rollback documented; no live execution).
- Tor runtime private-alpha local execution gate (`ltor_tor::plan_tor_runtime_private_alpha_local_execution_gate()`, [docs/tor-runtime-private-alpha-local-execution-gate.md](docs/tor-runtime-private-alpha-local-execution-gate.md)) for diagnostics-only final gate before any live local Tor execution (CI-safe; disabled by default; design review required; execution blocked; no live execution).
- Tor runtime private-alpha local spawn dry-run (`ltor_tor::plan_tor_runtime_private_alpha_local_spawn_dry_run()`, [docs/tor-runtime-private-alpha-local-spawn-dry-run.md](docs/tor-runtime-private-alpha-local-spawn-dry-run.md)) for diagnostics-only spawn planning report (CI-safe; label-only executable/args; no spawn; no raw paths exposed).
- Tor runtime private-alpha local spawn opt-in implementation (`ltor_tor::plan_tor_runtime_private_alpha_local_spawn_opt_in_implementation()`, [docs/tor-runtime-private-alpha-local-spawn-opt-in-implementation.md](docs/tor-runtime-private-alpha-local-spawn-opt-in-implementation.md)) for diagnostics-only implementation boundary before any live spawn (CI-safe; inert by default; live capability unreachable by default; no spawn in CI).
- Tor runtime private-alpha local spawn manual command (`ltor_tor::plan_tor_runtime_private_alpha_local_spawn_manual_command()`, [docs/tor-runtime-private-alpha-local-spawn-manual-command.md](docs/tor-runtime-private-alpha-local-spawn-manual-command.md)) for diagnostics-only manual command/planning labels (CI-safe; blocked by default; no spawn in CI).
- Tor runtime private-alpha local spawn manual command review (`ltor_tor::plan_tor_runtime_private_alpha_local_spawn_manual_command_review()`, [docs/tor-runtime-private-alpha-local-spawn-manual-command-review.md](docs/tor-runtime-private-alpha-local-spawn-manual-command-review.md)) for diagnostics-only review of the manual command layer and upstream prerequisites (CI-safe; not ready for live spawn; no spawn in CI).
- Tor runtime private-alpha local spawn preflight checks (`ltor_tor::plan_tor_runtime_private_alpha_local_spawn_preflight_checks()`, [docs/tor-runtime-private-alpha-local-spawn-preflight-checks.md](docs/tor-runtime-private-alpha-local-spawn-preflight-checks.md)) for diagnostics-only preflight review before any future gated manual spawn path (CI-safe; blocked by default; no spawn in CI).
- Tor runtime private-alpha local spawn live-guard review (`ltor_tor::plan_tor_runtime_private_alpha_local_spawn_live_guard_review()`, [docs/tor-runtime-private-alpha-local-spawn-live-guard-review.md](docs/tor-runtime-private-alpha-local-spawn-live-guard-review.md)) for diagnostics-only live-guard review before any future gated manual spawn path (CI-safe; spawn blocked by live guard; no spawn in CI).
- Tor runtime private-alpha local spawn final manual review (`ltor_tor::plan_tor_runtime_private_alpha_local_spawn_final_manual_review()`, [docs/tor-runtime-private-alpha-local-spawn-final-manual-review.md](docs/tor-runtime-private-alpha-local-spawn-final-manual-review.md)) for diagnostics-only final manual review consolidating all upstream prerequisites (CI-safe; does not authorize live spawn; no spawn in CI).
- Tor runtime private-alpha local spawn actual opt-in scaffold (`ltor_tor::plan_tor_runtime_private_alpha_local_spawn_actual_opt_in_scaffold()`, [docs/tor-runtime-private-alpha-local-spawn-actual-opt-in-scaffold.md](docs/tor-runtime-private-alpha-local-spawn-actual-opt-in-scaffold.md)) for first actual opt-in spawn boundary scaffold (CI-safe; inert by default; live path not exercised in CI; no spawn in CI).
- Tor runtime private-alpha local spawn live code review (`ltor_tor::plan_tor_runtime_private_alpha_local_spawn_live_code_review()`, [docs/tor-runtime-private-alpha-local-spawn-live-code-review.md](docs/tor-runtime-private-alpha-local-spawn-live-code-review.md)) for diagnostics-only live code review before any future live spawn code branch (CI-safe; does not authorize live spawn; no live code added).
- Tor runtime private-alpha live spawn planning (`ltor_tor::plan_tor_runtime_private_alpha_live_spawn_planning()`, [docs/tor-runtime-private-alpha-live-spawn-planning.md](docs/tor-runtime-private-alpha-live-spawn-planning.md)) for diagnostics-only live spawn planning before any future live spawn implementation branch (CI-safe; plans only; does not authorize live spawn; no live code added).
- Tor runtime private-alpha live spawn implementation gate (`ltor_tor::plan_tor_runtime_private_alpha_live_spawn_implementation_gate()`, [docs/tor-runtime-private-alpha-live-spawn-implementation-gate.md](docs/tor-runtime-private-alpha-live-spawn-implementation-gate.md)) for final diagnostics-only gate before any future live Tor process spawn branch (CI-safe; blocks spawn by default; does not authorize live spawn; no live code added).
- Tor runtime private-alpha local process spawn opt-in (`ltor_tor::plan_tor_runtime_private_alpha_local_process_spawn_opt_in()`, [docs/tor-runtime-private-alpha-local-process-spawn-opt-in.md](docs/tor-runtime-private-alpha-local-process-spawn-opt-in.md)) for first guarded local Tor process spawn opt-in scaffold (CI-safe; spawn blocked by default; structural boundary only; does not authorize browsing).
- Tor runtime private-alpha process handle lifecycle (`ltor_tor::plan_tor_runtime_private_alpha_process_handle_lifecycle()`, [docs/tor-runtime-private-alpha-process-handle-lifecycle.md](docs/tor-runtime-private-alpha-process-handle-lifecycle.md)) for process handle lifecycle scaffold modeling future ownership/cleanup (CI-safe; no real handle; ownership blocked by default; does not authorize browsing).
- Tor runtime private-alpha stdout/stderr capture (`ltor_tor::plan_tor_runtime_private_alpha_stdout_stderr_capture()`, [docs/tor-runtime-private-alpha-stdout-stderr-capture.md](docs/tor-runtime-private-alpha-stdout-stderr-capture.md)) for stdout/stderr capture and redaction scaffold (CI-safe; capture inactive by default; sanitized summaries only; does not authorize browsing or readiness from live output).
- Tor runtime private-alpha bootstrap progress parser (`ltor_tor::plan_tor_runtime_private_alpha_bootstrap_progress_parser()`, [docs/tor-runtime-private-alpha-bootstrap-progress-parser.md](docs/tor-runtime-private-alpha-bootstrap-progress-parser.md)) for bootstrap progress parser scaffold (CI-safe; fake non-live samples only; progress informational only; does not authorize browsing or readiness from live output).
- Tor runtime private-alpha readiness from bootstrap (`ltor_tor::plan_tor_runtime_private_alpha_readiness_from_bootstrap()`, [docs/tor-runtime-private-alpha-readiness-from-bootstrap.md](docs/tor-runtime-private-alpha-readiness-from-bootstrap.md)) for readiness-from-bootstrap scaffold (CI-safe; fake non-live samples only; fake readiness informational only; does not authorize browsing, live readiness, or CEF proxy apply).
- Tor runtime private-alpha shutdown cleanup (`ltor_tor::plan_tor_runtime_private_alpha_shutdown_cleanup()`, [docs/tor-runtime-private-alpha-shutdown-cleanup.md](docs/tor-runtime-private-alpha-shutdown-cleanup.md)) for shutdown cleanup scaffold (CI-safe; cleanup planned only; shutdown/kill paths inactive; does not authorize browsing or CEF proxy apply).
- Tor runtime private-alpha live launch manual validation (`ltor_tor::plan_tor_runtime_private_alpha_live_launch_manual_validation()`, [docs/tor-runtime-private-alpha-live-launch-manual-validation.md](docs/tor-runtime-private-alpha-live-launch-manual-validation.md)) for live launch manual validation checkpoint (CI-safe; diagnostics/check-only; does not authorize live spawn, readiness, browsing, or CEF proxy apply).
- Tor runtime private-alpha live spawn execution opt-in (`ltor_tor::plan_tor_runtime_private_alpha_live_spawn_execution_opt_in()`, [docs/tor-runtime-private-alpha-live-spawn-execution-opt-in.md](docs/tor-runtime-private-alpha-live-spawn-execution-opt-in.md)) for live spawn execution opt-in gate (CI-safe; execution boundary blocked by default; does not authorize browsing or CEF proxy apply).
- Tor runtime private-alpha live spawn execution implementation (`ltor_tor::plan_tor_runtime_private_alpha_live_spawn_execution_implementation()`, [docs/tor-runtime-private-alpha-live-spawn-execution-implementation.md](docs/tor-runtime-private-alpha-live-spawn-execution-implementation.md)) for the first narrowly gated local Tor spawn path (CI-safe; planner diagnostics/check-only; gated `Command::spawn` compiled out of test builds and blocked without explicit private-alpha opt-in; does not connect, apply CEF proxy, or unlock browsing).
- Tor runtime private-alpha live process handle capture (`ltor_tor::plan_tor_runtime_private_alpha_live_process_handle_capture()`, [docs/tor-runtime-private-alpha-live-process-handle-capture.md](docs/tor-runtime-private-alpha-live-process-handle-capture.md)) for safe modeling of the process handle after gated live spawn (CI-safe; planner diagnostics/check-only; gated capture compiled out of test builds and blocked without live spawn; sanitized metadata only; no raw PID/path exposure).
- Tor runtime private-alpha live output capture (`ltor_tor::plan_tor_runtime_private_alpha_live_output_capture()`, [docs/tor-runtime-private-alpha-live-output-capture.md](docs/tor-runtime-private-alpha-live-output-capture.md)) for sanitized bounded stdout/stderr summaries after captured handle (CI-safe; planner diagnostics/check-only; gated capture compiled out of test builds; no bootstrap readiness parse; no raw output in diagnostics).
- Tor runtime private-alpha live bootstrap readiness (`ltor_tor::plan_tor_runtime_private_alpha_live_bootstrap_readiness()`, [docs/tor-runtime-private-alpha-live-bootstrap-readiness.md](docs/tor-runtime-private-alpha-live-bootstrap-readiness.md)) for diagnostic bootstrap readiness from sanitized output capture only (CI-safe; planner diagnostics/check-only; gated readiness compiled out of test builds; does not authorize CEF proxy, browsing, or anonymity).
- Tor runtime private-alpha live shutdown cleanup (`ltor_tor::plan_tor_runtime_private_alpha_live_shutdown_cleanup()`, [docs/tor-runtime-private-alpha-live-shutdown-cleanup.md](docs/tor-runtime-private-alpha-live-shutdown-cleanup.md)) for placeholder shutdown cleanup after captured handle (CI-safe; planner diagnostics/check-only; gated cleanup compiled out of test builds; no signal/kill/wait/delete on this branch; does not authorize CEF proxy, browsing, or anonymity).
- CEF proxy-apply readiness guard (`CefProxyApplyReadinessGuardScaffold`, `cef_proxy_apply_readiness_guard.cpp`, `ltor_tor::plan_cef_proxy_apply_readiness_guard()`) for guarded future CEF proxy apply after Tor readiness (CI-safe; `cef_proxy_apply_live_enabled_by_default: false`; no live apply; external browsing not unlocked).
- CEF proxy-apply dry-run report (`CefProxyApplyDryRunReportScaffold`, `cef_proxy_apply_dry_run_report.cpp`, `ltor_tor::plan_cef_proxy_apply_dry_run_report()`) for diagnostics-only reporting of planned future CEF Tor proxy settings (CI-safe; `cef_proxy_apply_dry_run_only: true`; no live apply; external browsing not unlocked).
- CEF proxy-apply opt-in/manual path (`CefProxyApplyOptInManualPathScaffold`, `cef_proxy_apply_opt_in_manual_path.cpp`, `ltor_tor::plan_cef_proxy_apply_opt_in_manual_path()`) for future guarded CEF proxy apply after explicit private-alpha opt-in and Tor readiness (CI-safe; `cef_proxy_apply_opt_in_manual_path_enabled_by_default: false`; no live apply; external browsing not unlocked).
- CEF Tor proxy-apply gated live readiness (`ltor_tor::plan_cef_tor_proxy_apply_gated_live_readiness()`, [docs/cef-tor-proxy-apply-gated-live-readiness.md](docs/cef-tor-proxy-apply-gated-live-readiness.md)) for proxy-apply gate after private-alpha live Tor readiness (CI-safe; planner diagnostics/check-only; gated function compiled out of test builds; no live CEF proxy apply or browsing unlock).
- CEF external browsing Tor-gated unlock (`ltor_tor::plan_cef_external_browsing_tor_gated_unlock()`, [docs/cef-external-browsing-tor-gated-unlock.md](docs/cef-external-browsing-tor-gated-unlock.md)) for external browsing unlock eligibility gated behind both private-alpha live Tor readiness and the CEF proxy-apply gate (CI-safe; planner diagnostics/check-only; gated function compiled out of test builds; fails closed without prerequisites; no browsing unlock, CEF proxy apply, or mutation APIs).
- Private-alpha Tor browsing smoke test (`ltor_tor::plan_private_alpha_tor_browsing_smoke_test()`, [docs/private-alpha-tor-browsing-smoke-test.md](docs/private-alpha-tor-browsing-smoke-test.md)) for a manual/private-alpha smoke validation readiness path after live Tor readiness, the CEF proxy-apply gate, and external browsing Tor-gated unlock eligibility (CI-safe; planner diagnostics/check-only; manual function compiled out of test builds; fails closed without prerequisites; network-free; no automated network/DNS/leak/SOCKS/control-port tests).
- Private-alpha network leak manual validation (`ltor_tor::plan_private_alpha_network_leak_manual_validation()`, [docs/private-alpha-network-leak-manual-validation.md](docs/private-alpha-network-leak-manual-validation.md)) for a manual/private-alpha leak-risk validation checklist readiness path after Tor browsing smoke-test readiness (CI-safe; planner diagnostics/check-only; manual function compiled out of test builds; fails closed without smoke-test readiness; network-free; no automated network/DNS/IP/WebRTC/leak/SOCKS/control-port tests).
- Private-alpha Tor runtime safety review (`ltor_tor::plan_private_alpha_tor_runtime_safety_review()`, [docs/private-alpha-tor-runtime-safety-review.md](docs/private-alpha-tor-runtime-safety-review.md)) for a diagnostics/check-only safety checkpoint reviewing the full private-alpha Tor runtime chain before packaging (CI-safe; summarizes upstream manual/fail-closed state; no live execution, proxy apply, browsing unlock, network/leak automation, signing, or release automation; public release not ready).
- macOS private-alpha Tor-enabled package planning (`ltor_tor::plan_macos_private_alpha_tor_enabled_package()`, [docs/macos-private-alpha-tor-enabled-package.md](docs/macos-private-alpha-tor-enabled-package.md)) for a diagnostics/check-only packaging readiness checkpoint after the Tor runtime safety review (CI-safe; private-alpha only; no signing, notarization, release automation, Tor/CEF bundling, or live execution; public release not ready).
- Private-alpha local package manual validation (`ltor_tor::plan_private_alpha_local_package_manual_validation()`, [docs/private-alpha-local-package-manual-validation.md](docs/private-alpha-local-package-manual-validation.md)) for a diagnostics/check-only manual validation checkpoint after macOS package planning (CI-safe; private-alpha only; no signing, notarization, release automation, Tor/CEF bundling, or live execution; public release not ready).
- Private-alpha usage guide ([docs/private-alpha-usage.md](docs/private-alpha-usage.md)) for conservative developer/tester usage documentation after safety review, package planning, and local package manual validation (doc-check only; not a public release; manual validation required).
- Private-alpha release-readiness review ([docs/private-alpha-release-readiness-review.md](docs/private-alpha-release-readiness-review.md)) for a conservative release-readiness checkpoint after the private-alpha documentation chain (doc-check only; public release not ready by default).
- Private-alpha distribution blockers ([docs/private-alpha-distribution-blockers.md](docs/private-alpha-distribution-blockers.md)) for a checklist of what still blocks wider distribution after the release-readiness review (doc-check only; public release blocked).
- Private-alpha final review notes ([docs/private-alpha-final-review-notes.md](docs/private-alpha-final-review-notes.md)) for a conservative summary before local package/runbook validation (doc-check only; ready for local runbook planning; public release not ready).
- Private-alpha local package runbook ([docs/private-alpha-local-package-runbook.md](docs/private-alpha-local-package-runbook.md)) for a practical local package validation checklist after the review/checkpoint chain (doc-check only; manual validation required; public release not ready).
- Private-alpha local package validation-results scaffold ([docs/private-alpha-local-package-validation-results.md](docs/private-alpha-local-package-validation-results.md)) for recording honest first local package validation results (doc-check only; defaults NOT RUN/PENDING; public release not ready).
- Private-alpha local package first-run notes scaffold ([docs/private-alpha-local-package-first-run-notes.md](docs/private-alpha-local-package-first-run-notes.md)) for recording honest first real local package run notes (doc-check only; first run default NOT RUN/PENDING; public release not ready).
- Private-alpha local app confirmation checkpoint ([docs/private-alpha-local-app-confirmation.md](docs/private-alpha-local-app-confirmation.md)) for stating whether a usable local private-alpha app exists for developer testing (doc-check only; default NOT CONFIRMED; public release not ready).
- Private-alpha manual run attempt checkpoint ([docs/private-alpha-manual-run-attempt.md](docs/private-alpha-manual-run-attempt.md)) for preparing the first conservative real local app run attempt (doc-check only; run default NOT RUN/PENDING; public release not ready).
- Private-alpha manual run results ([docs/private-alpha-manual-run-results.md](docs/private-alpha-manual-run-results.md)) for honest recording of first manual run observations (app NOT CONFIRMED; Tor/CEF BLOCKED without local prerequisites; public release not ready).
- Private-alpha local environment setup guide ([docs/private-alpha-local-env-setup-guide.md](docs/private-alpha-local-env-setup-guide.md)) for documenting developer-supplied Tor and external CEF SDK prerequisites before the next manual validation attempt (doc-check only; setup default NOT RUN/PENDING; public release not ready).
- Private-alpha local environment validation results ([docs/private-alpha-local-env-validation-results.md](docs/private-alpha-local-env-validation-results.md)) for honest recording of whether Tor/CEF prerequisites are present on the developer machine (Tor/CEF BLOCKED; app NOT CONFIRMED; public release not ready).
- Private-alpha local CEF environment wire-up ([docs/private-alpha-local-cef-env-wire-up.md](docs/private-alpha-local-cef-env-wire-up.md)) for documenting and CI-safe-checking `LTOR_CEF_ROOT` wiring for developer-supplied external CEF SDK (`LTOR_CEF_ROOT` default BLOCKED; app NOT CONFIRMED; public release not ready).
- Private-alpha local Tor environment wire-up ([docs/private-alpha-local-tor-env-wire-up.md](docs/private-alpha-local-tor-env-wire-up.md)) for documenting and CI-safe-checking Tor `PATH` / `LTOR_TOR_BINARY` wiring for developer-supplied Tor (`tor`/`LTOR_TOR_BINARY` default BLOCKED; app NOT CONFIRMED; public release not ready).
- Private-alpha local environment recheck ([docs/private-alpha-local-env-recheck.md](docs/private-alpha-local-env-recheck.md)) for honest combined local Tor/CEF/environment recheck after wire-up checkpoints (Tor/CEF BLOCKED; env NOT READY; app NOT CONFIRMED; public release not ready).
- Private-alpha local environment blocker-resolution plan ([docs/private-alpha-local-env-blocker-resolution-plan.md](docs/private-alpha-local-env-blocker-resolution-plan.md)) for ordered developer checklist to resolve Tor/CEF prerequisites before app-run retry (doc-check only; public release not ready).
- Private-alpha local environment blocker follow-up ([docs/private-alpha-local-env-blocker-follow-up.md](docs/private-alpha-local-env-blocker-follow-up.md)) for honest recording of whether blockers changed after the resolution plan (no blockers resolved; app-run retry blocked; public release not ready).
- Private-alpha local prerequisite install notes ([docs/private-alpha-local-prereq-install-notes.md](docs/private-alpha-local-prereq-install-notes.md)) for developer-supplied Tor and external CEF SDK install/configuration guidance outside the repo (doc-check only; public release not ready).
- Private-alpha local prerequisite blocked record ([docs/private-alpha-local-prereq-blocked-record.md](docs/private-alpha-local-prereq-blocked-record.md)) for honest recording that Tor/CEF prerequisites remain BLOCKED after install notes (doc-check only; app-run retry blocked; public release not ready).
- Private-alpha local prerequisite local setup guide ([docs/private-alpha-local-prereq-local-setup-guide.md](docs/private-alpha-local-prereq-local-setup-guide.md)) for clearer manual Tor/CEF configuration steps outside the repo (doc-check only; public release not ready).
- Private-alpha local prerequisite setup status record ([docs/private-alpha-local-prereq-setup-status-record.md](docs/private-alpha-local-prereq-setup-status-record.md)) for honest recording of whether prerequisites changed after the setup guide (doc-check only; app-run retry blocked; public release not ready).
- Private-alpha local prerequisite manual action checklist ([docs/private-alpha-local-prereq-manual-action-checklist.md](docs/private-alpha-local-prereq-manual-action-checklist.md)) for ordered manual Tor/CEF actions outside the repo before prerequisite recheck (doc-check only; app-run retry blocked; public release not ready).
- Private-alpha local prerequisite action status record ([docs/private-alpha-local-prereq-action-status-record.md](docs/private-alpha-local-prereq-action-status-record.md)) for honest recording of whether manual prerequisite actions changed status (doc-check only; app-run retry blocked; public release not ready).
- Private-alpha local prerequisite final blocked summary ([docs/private-alpha-local-prereq-final-blocked-summary.md](docs/private-alpha-local-prereq-final-blocked-summary.md)) for consolidated prerequisite blocker checkpoint and pause-app-run decision (doc-check only; public release not ready).
- Private-alpha local prerequisite recheck ([docs/private-alpha-local-prereq-recheck.md](docs/private-alpha-local-prereq-recheck.md)) for recording Tor/CEF prerequisite PASS after manual local diagnostics (doc-check only; app NOT CONFIRMED; public release not ready).
- Private-alpha local app-run retry record ([docs/private-alpha-local-app-run-retry.md](docs/private-alpha-local-app-run-retry.md)) for recording the first conservative CEF dev-scaffold window attempt and manual keychain-denied first-open result (doc-check only; app NOT CONFIRMED; public release not ready).
- Private-alpha app-run retry keychain failure record ([docs/private-alpha-app-run-retry-keychain-failure-record.md](docs/private-alpha-app-run-retry-keychain-failure-record.md)) for recording the macOS Keychain / Chromium Safe Storage first-open blocker (`userCanceledErr (-128)`; app closed on its own; docs/check-only; fix deferred; app NOT CONFIRMED; public release BLOCKED).
- CEF Keychain / Chromium Safe Storage avoidance scaffold (`CefKeychainSafeStorageAvoidanceScaffold`, [docs/cef-keychain-safe-storage-avoidance.md](docs/cef-keychain-safe-storage-avoidance.md)) applying conservative Chromium switches (`--password-store=basic`, `--use-mock-keychain`) via `OnBeforeCommandLineProcessing` so private-alpha runs do not request macOS Keychain access (no secrets stored; default-deny hardening intact; app NOT CONFIRMED pending manual retry; public release BLOCKED).
- Private-alpha app-run retry after keychain avoidance ([docs/private-alpha-app-run-retry-after-keychain-avoidance.md](docs/private-alpha-app-run-retry-after-keychain-avoidance.md)) recording a single sanctioned local retry where the Keychain / Safe Storage prompt did not appear (per log evidence), the window was created and message loop entered, and the app stayed open for the attempt window — a limited local first-window run only (doc-check only; app NOT CONFIRMED; public release BLOCKED).
- Private-alpha local first-window confirmation status ([docs/private-alpha-local-first-window-confirmation.md](docs/private-alpha-local-first-window-confirmation.md)) recording that an attended clean-close confirmation is PENDING (not performed in the automated session; the unattended `--attempt-window` path exits via SIGTERM timeout, so `shutdown_clean: true` requires an attended human close) — doc-check only; app NOT CONFIRMED; public release BLOCKED.
- Private-alpha manual-close path plan ([docs/private-alpha-manual-close-path-plan.md](docs/private-alpha-manual-close-path-plan.md)) plus a local-only opt-in `run-local-cef-demo.sh --attempt-window-manual-close` mode (also `--timeout 0`) that waits for a manual window close so an attended developer run can record `shutdown_clean: true`; the default timeout/SIGTERM path remains; no GUI automation; not in CI; app NOT CONFIRMED; public release BLOCKED.
- Private-alpha attended manual-close run status ([docs/private-alpha-attended-manual-close-run.md](docs/private-alpha-attended-manual-close-run.md)) recording that the attended manual-close run was PENDING in the automated session (superseded when the developer performed the run recorded in the summary) — doc-check only; public release BLOCKED.
- Private-alpha local first-window confirmation summary ([docs/private-alpha-local-first-window-confirmation-summary.md](docs/private-alpha-local-first-window-confirmation-summary.md)) recording a successful attended manual-close run: LIMITED CONFIRMED for this developer machine (locked packaged start page loaded; `shutdown_clean: true`; Keychain prompt NOT OBSERVED; browsing/Tor/proxy/leak NOT CONFIRMED; not production ready; public release BLOCKED).
- Private-alpha Tor launch readiness review ([docs/private-alpha-tor-launch-readiness-review.md](docs/private-alpha-tor-launch-readiness-review.md)) assessing gated Tor runtime + CEF proxy scaffolds without launching Tor: READY FOR EXPLICIT OPT-IN PLANNING; live spawn BLOCKED; Tor NOT ATTEMPTED; CEF proxy apply NOT PERFORMED; external browsing GATED; public release BLOCKED.
- Private-alpha Tor launch manual opt-in plan ([docs/private-alpha-tor-launch-manual-opt-in-plan.md](docs/private-alpha-tor-launch-manual-opt-in-plan.md)) documenting the future human-attended manual opt-in Tor launch sequence, preflight checks, pass/fail criteria, and evidence template — planning only; does not launch Tor; Tor NOT ATTEMPTED; public release BLOCKED.
- Private-alpha Tor launch manual opt-in attempt ([docs/private-alpha-tor-launch-manual-opt-in-attempt.md](docs/private-alpha-tor-launch-manual-opt-in-attempt.md)) recording BLOCKED BY EXECUTION BOUNDARY (no repo live command; `tor_spawn_enabled: false`; execution boundary blocked) — Tor NOT ATTEMPTED; CEF app NOT LAUNCHED; public release BLOCKED.
- Private-alpha Tor launch opt-in gate hardening ([docs/private-alpha-tor-launch-opt-in-gate-hardening.md](docs/private-alpha-tor-launch-opt-in-gate-hardening.md)) consolidating the explicit env gate contract (`LTOR_RUN_TOR_RUNTIME_TESTS=1` + `LTOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTE=1` + binary/data/SOCKS env) and documenting the existing gated `#[cfg(not(test))]` spawn plus the remaining blocker — docs/check-only; default remains BLOCKED; Tor NOT ATTEMPTED; public release BLOCKED.
- Private-alpha Tor launch gated live attempt harness ([docs/private-alpha-tor-launch-gated-live-attempt.md](docs/private-alpha-tor-launch-gated-live-attempt.md)) adding the local-only `ltor-tor-manual-live-spawn` bin and `run-local-tor-demo.sh --manual-live-spawn[-plan]` modes that only delegate to the existing gated spawn implementation (fixed `tor --version`) — refuses without all gates, refuses in CI, live attempt NOT PERFORMED; default remains BLOCKED; CEF app NOT LAUNCHED; CEF proxy apply NOT PERFORMED; public release BLOCKED.
- Private-alpha Tor launch live attempt record ([docs/private-alpha-tor-launch-live-attempt-record.md](docs/private-alpha-tor-launch-live-attempt-record.md)) recording one human-attended gated `--manual-live-spawn` run — minimal `tor --version` SUCCESS; Tor bootstrap NOT CONFIRMED; CEF app NOT LAUNCHED; CEF proxy apply NOT PERFORMED; external browsing GATED; public release BLOCKED.
- Private-alpha Tor launch minimal success record ([docs/private-alpha-tor-launch-minimal-success-record.md](docs/private-alpha-tor-launch-minimal-success-record.md)) summarizing LIMITED CONFIRMED gated `tor --version` spawn only — Tor bootstrap NOT CONFIRMED; SOCKS readiness NOT CONFIRMED; control port NOT USED; SOCKS NOT PROBED; CEF app NOT LAUNCHED; CEF proxy apply NOT PERFORMED; public release BLOCKED; next step is Tor bootstrap readiness planning.
- Private-alpha Tor bootstrap readiness plan ([docs/private-alpha-tor-bootstrap-readiness-plan.md](docs/private-alpha-tor-bootstrap-readiness-plan.md)) defining private-alpha bootstrap evidence (sanitized process output primary; control port disabled by default; SOCKS probe deferred), gates including `LTOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_ATTEMPT`, stop conditions, and cleanup — docs/check-only; Tor bootstrap NOT CONFIRMED; public release BLOCKED; next: daemon lifecycle scaffold.
- Private-alpha Tor daemon lifecycle scaffold ([docs/private-alpha-tor-daemon-lifecycle-scaffold.md](docs/private-alpha-tor-daemon-lifecycle-scaffold.md)) adding Rust planning-only stages and a fixed future daemon command shape (`--DataDirectory`, `--SocksPort 127.0.0.1:9050`, no control port) — daemon start blocked by default/CI; Tor bootstrap NOT CONFIRMED; CEF app NOT LAUNCHED; public release BLOCKED.
- Private-alpha Tor bootstrap manual attempt plan ([docs/private-alpha-tor-bootstrap-manual-attempt-plan.md](docs/private-alpha-tor-bootstrap-manual-attempt-plan.md)) defining the first human-attended gated bootstrap attempt runbook (env gates, fixed command shape, bounded output, shutdown/cleanup, pass/fail/stop criteria) — docs/check-only; attempt PLANNED / NOT PERFORMED; Tor bootstrap NOT CONFIRMED; public release BLOCKED.
- Private-alpha Tor bootstrap output-capture scaffold ([docs/private-alpha-tor-bootstrap-output-capture-scaffold.md](docs/private-alpha-tor-bootstrap-output-capture-scaffold.md)) adding bounded sanitized capture states and a synthetic-line sanitizer — live capture inactive by default/CI; Tor bootstrap NOT CONFIRMED; public release BLOCKED.
- Private-alpha Tor daemon shutdown/cleanup scaffold ([docs/private-alpha-tor-daemon-shutdown-cleanup-scaffold.md](docs/private-alpha-tor-daemon-shutdown-cleanup-scaffold.md)) adding owned-child shutdown and approved-temp cleanup planning — live shutdown/cleanup inactive by default/CI; Tor bootstrap NOT CONFIRMED; public release BLOCKED.
- Private-alpha Tor bootstrap attempt harness scaffold ([docs/private-alpha-tor-bootstrap-attempt-harness-scaffold.md](docs/private-alpha-tor-bootstrap-attempt-harness-scaffold.md)) composing lifecycle, output-capture, and shutdown/cleanup plans — live attempt blocked by default/CI; Tor bootstrap NOT CONFIRMED; public release BLOCKED.
- Private-alpha Tor bootstrap harness manual run plan ([docs/private-alpha-tor-bootstrap-harness-manual-run-plan.md](docs/private-alpha-tor-bootstrap-harness-manual-run-plan.md)) defining the first human-attended gated harness runbook (env gates, command shape, evidence, pass/fail/stop criteria) — docs/check-only; run PLANNED / NOT PERFORMED; Tor bootstrap NOT CONFIRMED; public release BLOCKED.
- Private-alpha Tor bootstrap live-enable scaffold ([docs/private-alpha-tor-bootstrap-live-enable-scaffold.md](docs/private-alpha-tor-bootstrap-live-enable-scaffold.md)) evaluating future manual-run live-enable gates (including `LTOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_ENABLE`) — ready-for-manual-run does not auto-run; live-enable NOT EXECUTED; Tor bootstrap NOT CONFIRMED; public release BLOCKED.
- Private-alpha Tor bootstrap manual run record ([docs/private-alpha-tor-bootstrap-manual-run-record.md](docs/private-alpha-tor-bootstrap-manual-run-record.md)) honest human-attended attempt path — **FAIL BLOCKED** by missing live bootstrap run implementation; raw Tor refused; Tor bootstrap NOT CONFIRMED; public release BLOCKED.
- Private-alpha Tor bootstrap manual run record 2 ([docs/private-alpha-tor-bootstrap-manual-run-record-2.md](docs/private-alpha-tor-bootstrap-manual-run-record-2.md)) one gated human-attended execute via `--manual-bootstrap-run` — result **`inconclusive`** (`inconclusive_no_output`); Tor bootstrap NOT CONFIRMED; control/SOCKS/CEF/browsing untouched; public release BLOCKED.
- Private-alpha Tor bootstrap live-run command scaffold ([docs/private-alpha-tor-bootstrap-live-run-command-scaffold.md](docs/private-alpha-tor-bootstrap-live-run-command-scaffold.md)) adding the repo-supported `ltor-tor-bootstrap-manual-run` binary plus `run-local-tor-demo.sh --manual-bootstrap-plan|--manual-bootstrap-run` wrappers — fixed daemon command shape only; execute delegates to gated execution scaffold; CI/default runtime no-spawn; Tor bootstrap NOT CONFIRMED; public release BLOCKED.
- Private-alpha Tor bootstrap live-run execution scaffold ([docs/private-alpha-tor-bootstrap-live-run-execution-scaffold.md](docs/private-alpha-tor-bootstrap-live-run-execution-scaffold.md)) adding the gated bounded daemon execution path behind the repo-supported command — fixed argv, bounded observation/sanitization/shutdown/cleanup; live path compiled out of tests; Tor bootstrap NOT CONFIRMED; public release BLOCKED.
- Private-alpha Tor bootstrap observe failure record ([docs/private-alpha-tor-bootstrap-observe-failure-record.md](docs/private-alpha-tor-bootstrap-observe-failure-record.md)) diagnosing why the bounded gated live run produced `inconclusive_no_output` (no PID/no sanitized lines/no markers) and defining evidence/next branch without touching CEF/proxy/browsing — docs/check-only; Tor bootstrap NOT CONFIRMED; SOCKS NOT PROBED; control port NOT USED; CEF app NOT LAUNCHED; CEF proxy NOT PERFORMED; browsing/leak NOT RUN; external browsing GATED; public release BLOCKED; repo remains private.
- Private-alpha Tor bootstrap observation batch ([docs/private-alpha-tor-bootstrap-observation-batch.md](docs/private-alpha-tor-bootstrap-observation-batch.md)) fixing observation/reporting only — `Stdio::piped()` + `BufReader` before observation, PID/line count/marker count/highest percent/timeout surfaced sanitized/bounded; no explicit Log args added (documented why + next-run proof); prepares `private-alpha-tor-bootstrap-manual-run-record-3-template.md`; no live run; Tor bootstrap NOT CONFIRMED; control NOT USED; SOCKS NOT PROBED; CEF NOT LAUNCHED; proxy NOT PERFORMED; browsing/leak NOT RUN; external browsing GATED; public release BLOCKED; repo private; downloadable release still blocked.
- Private-alpha Tor bootstrap manual run record 3 template ([docs/private-alpha-tor-bootstrap-manual-run-record-3-template.md](docs/private-alpha-tor-bootstrap-manual-run-record-3-template.md)) — template with `TBD` fields for PID, stdout/stderr attached, line/marker counts, highest percent, timeout, shutdown/cleanup, final category `pass_limited_bootstrap_observed`/`inconclusive_no_bootstrap_marker`/`inconclusive_no_output`/`fail_start`/`fail_shutdown`/`fail_safety`; does not fill fake live results; no live run; Tor bootstrap NOT CONFIRMED; SOCKS NOT PROBED; control NOT USED; CEF NOT LAUNCHED; proxy NOT PERFORMED; browsing/leak NOT RUN; external browsing GATED; public release BLOCKED; repo private.
- Private-alpha Tor bootstrap manual run record 3 ([docs/private-alpha-tor-bootstrap-manual-run-record-3.md](docs/private-alpha-tor-bootstrap-manual-run-record-3.md)) — one human-attended gated `--manual-bootstrap-run` with observation-batch fixes; result `pass_limited_bootstrap_observed` (LIMITED OBSERVED) — PID/attached/line/marker/percent surfaced; SOCKS NOT PROBED; control NOT USED; CEF NOT LAUNCHED; proxy NOT PERFORMED; browsing/leak NOT RUN; external browsing GATED; public release BLOCKED; repo private; downloadable release still blocked.
- Private-alpha Tor SOCKS readiness batch ([docs/private-alpha-tor-socks-readiness-batch.md](docs/private-alpha-tor-socks-readiness-batch.md)) — conservative SOCKS readiness planning after `pass_limited_bootstrap_observed`; `127.0.0.1:9050` planned, no live probe, no network, no DNS/HTTP/WebRTC/CEF/control-port/browsing; scaffold `private_alpha_tor_socks_readiness_scaffold` with `bootstrap_precondition_missing` guard; synthetic tests only; prepares `private-alpha-tor-socks-readiness-record-template.md`; SOCKS NOT PROBED; control NOT USED; CEF NOT LAUNCHED; proxy NOT PERFORMED; browsing/leak NOT RUN; external browsing GATED; public release BLOCKED; repo private; downloadable release still blocked.
- Private-alpha Tor SOCKS readiness record template ([docs/private-alpha-tor-socks-readiness-record-template.md](docs/private-alpha-tor-socks-readiness-record-template.md)) — template with `TBD` fields for command/gates/bootstrap precondition/SOCKS probe/local-only/network avoided/control/CEF/browsing/shutdown/final category `pass_socks_ready`/`fail_socks_unreachable`/etc.; no fake live results; SOCKS NOT PROBED; control NOT USED; CEF NOT LAUNCHED; proxy NOT PERFORMED; browsing/leak NOT RUN; external browsing GATED; public release BLOCKED; repo private.
- Private-alpha Tor SOCKS readiness record ([docs/private-alpha-tor-socks-readiness-record.md](docs/private-alpha-tor-socks-readiness-record.md)) — one human-attended gated local-only SOCKS probe after `pass_limited_bootstrap_observed`; `127.0.0.1:9050` reachable local-only, no external network, control NOT USED, CEF NOT LAUNCHED, proxy NOT PERFORMED, browsing/leak NOT RUN, external browsing GATED; result `pass_socks_ready`; public release BLOCKED; repo private
- Lethe Browser Private-Alpha CEF Tor-Proxy Gated Readiness Batch ([docs/private-alpha-cef-tor-proxy-gated-readiness-batch.md](docs/private-alpha-cef-tor-proxy-gated-readiness-batch.md)) — conservative CEF proxy readiness planning after `pass_socks_ready`; `127.0.0.1:9050` planned, no CEF launch, no proxy apply, no network, `socks_precondition_missing`/`bootstrap_precondition_missing` guards; scaffold `private_alpha_cef_tor_proxy_gated_readiness_batch_scaffold` with `does_not_apply_cef_proxy`; synthetic tests only; prepares `private-alpha-cef-tor-proxy-record-template.md`; CEF NOT LAUNCHED, proxy NOT PERFORMED, browsing/leak NOT RUN, external browsing GATED, direct fallback DISABLED, bypass DISABLED, control NOT USED, public release BLOCKED, repo private
- Private-alpha CEF Tor-Proxy Record Template ([docs/private-alpha-cef-tor-proxy-record-template.md](docs/private-alpha-cef-tor-proxy-record-template.md)) — template with `TBD` for command/gates/bootstrap/SOCKS/CEF proxy apply/CEF launch/browsing/gated/fallback/bypass/control/SOCKS local-only/shutdown/final category `pass_cef_proxy_ready`/etc.; no fake live results; CEF NOT PERFORMED, NOT LAUNCHED, browsing NOT RUN, GATED, DISABLED, control NOT USED, public release BLOCKED, repo private
- Lethe Browser Private-Alpha CEF Tor-Proxy Readiness Record ([docs/private-alpha-cef-tor-proxy-readiness-record.md](docs/private-alpha-cef-tor-proxy-readiness-record.md)) — one human-attended gated CEF proxy readiness attempt after `pass_limited_bootstrap_observed` + `pass_socks_ready`; `LTOR_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS=1`, `127.0.0.1:9050`, `CI` unset, `control_port` unset; result `pass_cef_proxy_ready` (`cef_proxy_apply_attempted: true`, `cef_proxy_configuration_applied: true`, `cef_proxy_mutation_api_called: true`, `cef_app_launched: false`, `browsing BLOCKED`, `external_browsing GATED`, `direct fallback DISABLED`, `proxy bypass DISABLED`, `control NOT USED`, `SOCKS local-only`); no browsing/leak, public release BLOCKED, repo private
- Lethe Browser Private-Alpha Local App Tor-Proxy Smoke Batch ([docs/private-alpha-local-app-tor-proxy-smoke-batch.md](docs/private-alpha-local-app-tor-proxy-smoke-batch.md)) — first local app smoke stage after `pass_cef_proxy_ready`; `LTOR_PRIVATE_ALPHA_LOCAL_APP_TOR_PROXY_SMOKE=1`, `127.0.0.1:9050`, `CI` unset, `control_port` unset; `run-local-cef-demo.sh --tor-proxy-smoke-plan` (CI-safe) / `--tor-proxy-smoke-run` (human-attended gated, local start page only, no external browsing/leak); scaffold `private_alpha_local_app_tor_proxy_smoke_scaffold` with `does_not_launch_or_browse`; synthetic tests only; prepares `private-alpha-local-app-tor-proxy-smoke-record-template.md`; CEF NOT LAUNCHED yet on this batch, browsing/leak NOT RUN, external browsing GATED, fallback DISABLED, bypass DISABLED, control NOT USED, public release BLOCKED, repo private
- Private-alpha Local App Tor-Proxy Smoke Record Template ([docs/private-alpha-local-app-tor-proxy-smoke-record-template.md](docs/private-alpha-local-app-tor-proxy-smoke-record-template.md)) — template with `TBD` for `command_used`/`gates_used`/`cef_app_launched`/`local_start_page_loaded`/`cef_proxy_readiness_applied`/`external_navigation_attempted`/`browsing_remained_blocked`/`control_port_remained_unused`/`fallback/bypass_disabled`/`final_category` (`pass_local_app_tor_proxy_smoke` etc.); no fake live results; CEF NOT LAUNCHED yet, browsing NOT RUN, GATED, DISABLED, control NOT USED, public release BLOCKED, repo private
- Lethe Browser Private-Alpha Local App Tor-Proxy Smoke Record ([docs/private-alpha-local-app-tor-proxy-smoke-record.md](docs/private-alpha-local-app-tor-proxy-smoke-record.md)) — one human-attended gated local app smoke after `pass_cef_proxy_ready`; `LTOR_PRIVATE_ALPHA_LOCAL_APP_TOR_PROXY_SMOKE=1` + `LTOR_CEF_ATTEMPT_FIRST_WINDOW=1` + `LTOR_CEF_ROOT` + `127.0.0.1:9050`, `CI` unset, `control_port` unset; result `pass_local_app_tor_proxy_smoke` (`cef_app_launched: true`, `local_start_page_loaded: true`, `cef_proxy_readiness_applied: true`, `external_navigation_attempted: false`, `browsing BLOCKED`, `GATED`, `fallback DISABLED`, `bypass DISABLED`, `control NOT USED`, `SOCKS local-only`); no browsing/leak, public release BLOCKED, repo private
- Lethe Browser Private-Alpha Standalone Packaging Warning Batch ([docs/private-alpha-standalone-packaging-warning-batch.md](docs/private-alpha-standalone-packaging-warning-batch.md)) — packaging-warning batch after `pass_local_app_tor_proxy_smoke`; warning text `private-alpha prototype, local testing only, not production-ready, does not guarantee anonymity, not leak-proof, not for high-risk, external browsing/leak NOT RUN, public release BLOCKED, downloadable BLOCKED until RC + audit`; no packaging artifact, no signing/notarization, no GitHub release, no public visibility, no `osascript`/AppleScript/Accessibility/Keychain/CyberHealthScore, `GATED`/`DISABLED`/`BLOCKED`/`private`
- Lethe Browser Private-Alpha Local Release-Candidate Build Batch ([docs/private-alpha-local-release-candidate-build-batch.md](docs/private-alpha-local-release-candidate-build-batch.md)) — local unsigned/unnotarized RC plan + checks + optional `build-private-alpha-local-rc.sh`; output `build/private-alpha-release-candidate/` gitignored; record template; no artifact committed; no sign/notarize/upload/GitHub release; `PREPARED`; public release BLOCKED until release safety audit
- Lethe Browser Private-Alpha Local Release-Candidate Build Record ([docs/private-alpha-local-release-candidate-build-record.md](docs/private-alpha-local-release-candidate-build-record.md)) — maintainer-local unsigned RC artifact recorded as `local_rc_build_created_blocked`; artifact local-only/gitignored/not committed; no sign/notarize/upload/GitHub release; final release branding still pending; public/downloadable release BLOCKED; repo private
- Lethe Browser Private-Alpha Release Safety Audit Batch ([docs/private-alpha-release-safety-audit-batch.md](docs/private-alpha-release-safety-audit-batch.md)) — audits private-alpha release path; safety gate + artifact boundaries checks; no artifact committed; no sign/notarize/upload/GitHub release; `PREPARED`; public/downloadable release BLOCKED; repo private
- Lethe Browser Release Branding Final Pass ([docs/lethe-browser-release-branding-final-pass.md](docs/lethe-browser-release-branding-final-pass.md)) — final app name/icon/logo + release wording audit; LetheSec/CyberHealthScore excluded; no overclaims; `PREPARED`; local RC artifact not committed; final release readiness pending; public/downloadable release BLOCKED; repo private
- Lethe Browser Open-Source/Public-Release Readiness Final Pass ([docs/open-source-public-release-readiness-final-pass.md](docs/open-source-public-release-readiness-final-pass.md)) — final readiness checklist/guardrails before any future public/release decision; `PREPARED`; repo private; public/downloadable release BLOCKED until explicit human action; no GitHub release/upload/sign/notarize
- Lethe Browser Private-Alpha GitHub Release Draft Checklist ([docs/private-alpha-github-release-draft-checklist.md](docs/private-alpha-github-release-draft-checklist.md)) — release draft checklist/body/artifact instructions/human approval gates; `PREPARED`; no GitHub release/upload; repo private; public/downloadable BLOCKED until explicit human action
- Lethe Browser Repo-Public Visibility Preflight ([docs/repo-public-visibility-preflight.md](docs/repo-public-visibility-preflight.md)) — repo-public visibility preflight checklist/source-artifact safety review; `PREPARED`; no visibility change; no GitHub release/upload; repo private; public/downloadable BLOCKED until explicit human action; external browsing/leak NOT RUN
- Lethe Browser Private-Alpha Morning Release Readiness Review ([docs/private-alpha-morning-release-readiness-review.md](docs/private-alpha-morning-release-readiness-review.md)) — full readiness-chain morning review; private testing plan; release/public decision matrix; `PREPARED`; default continue private testing; no GitHub release/upload; repo private; public/downloadable BLOCKED until explicit human action; external browsing/leak NOT RUN
- Private-Alpha Packaging Checklist ([docs/private-alpha-packaging-checklist.md](docs/private-alpha-packaging-checklist.md)) — requires `pass_limited_bootstrap_observed` + `pass_socks_ready` + `pass_cef_proxy_ready` + `pass_local_app_tor_proxy_smoke`, Lethe Browser branding assets, warning text, no external browsing/anonymity/leak claims, no `LTOR_TOR_CONTROL_PORT`, no Keychain, no bundled Tor/CEF beyond local build, no signing/notarization/release/visibility yet
- Private-Alpha Release Notes Template ([docs/private-alpha-release-notes-template.md](docs/private-alpha-release-notes-template.md)) — sections `Private-alpha warning`/`What works`/`What is not validated`/`Known limitations`/`Safety boundaries`/`How to run locally`/`What not to use it for`/`Current status`/`Next validation steps`, `LIMITED OBSERVED`/`pass_*` + `NOT RUN`/`BLOCKED`/`PRIVATE`
- Storage isolation runtime scaffold (`StorageIsolationAdapter`) for ephemeral session profile/cache paths and New Identity best-effort cleanup planning (CI-safe dry-run).
- Fingerprint runtime preferences scaffold (`FingerprintRuntimePreferencesAdapter`) for planned CEF/Chromium privacy settings (CI-safe dry-run; not complete protection).
- Optional Tor connectivity test fixtures (disabled by default; explicit opt-in for local SOCKS reachability checks).
- Optional Tor runtime launch scaffold (disabled by default; explicit opt-in for local binary detection and launch planning).
- Tor-gated start page scaffold (`start_page_summary.json`) explaining locked browsing, pending Tor runtime, and safe next actions.
- Local Tor readiness wiring (`TorReadinessResolver`) feeding start page, integration, and action-gate summaries without spawning Tor by default.
- Private alpha artifact staging with optional standalone bundled CEF `Lethe Browser.app` (legacy `L.T.O.R.app`) validation when local CEF SDK output is present.

Still placeholder:

- Real CEF initialization and Chromium browser window creation.
- Real navigation and page rendering.
- Real Tor process startup, bootstrap monitoring, and Tor control port integration.
- Live Tor status updates from the process manager to the native shell and UI.
- Real filesystem deletion, CEF storage clearing, or Tor control port circuit rotation for New Identity.
- Real CEF navigation request interception (OnBeforeBrowse placeholder wired; runtime enforcement still incomplete).
- Real CEF download request interception (OnBeforeDownload placeholder wired; runtime enforcement still incomplete).
- Real CEF download handler and file writing.
- Chromium proxy enforcement and no-clear-net-fallback enforcement.
- CEF/Chromium request interception for tracker blocking.
- CEF/Chromium storage partitions and site isolation enforcement.
- Real CEF storage integration and filesystem deletion.
- CEF/Chromium enforcement of fingerprint controls.
- Runtime security-level switching and coordinated CEF enforcement.
- Applying loaded policy JSON to CEF/Chromium runtime settings.
- CEF policy enforcement wiring (handlers, settings, storage clearing flows).
- Automated leak tests.

## Repository Structure

```text
apps/
  desktop/
    native/  C++ desktop host and browser shell placeholder
    ui/      TypeScript + React browser chrome placeholder
    cef/     CEF SDK detection and future integration hooks
crates/
  ltor-core/
  ltor-tor/
  ltor-network-policy/
  ltor-navigation-policy/
  ltor-download-policy/
  ltor-storage-policy/
  ltor-fingerprint-policy/
  ltor-tracker-policy/
  ltor-isolation-policy/
  ltor-security-policy/
  ltor-native-bridge/
  ltor-session/
  ltor-policy-tests/
configs/
  browser/default-policy.json
  tor/torrc
rust-toolchain.toml
rustfmt.toml
LICENSE
docs/
  alpha-hardening-checklist.md
  local-alpha-runtime-validation.md
  local-macos-alpha-package.md
  private-alpha-release-prep.md
  templates/local-alpha-runtime-validation-results.md
  templates/private-alpha-release-notes.md
  templates/private-alpha-artifact-checklist.md
  templates/private-alpha-validation-report.md
  cef-enforcement-plan.md
  cef-local-build.md
  dev-environment.md
  local-demo.md
  macos-packaging-scaffold.md
  open-source-governance.md
  open-source-readiness-security-review.md
  open-source-readiness-docs-cleanup.md
  open-source-disclaimer.md
  open-source-license-and-disclaimer.md
  open-source-ci-safety-audit.md
  open-source-public-repo-final-review.md
  prototype-roadmap.md
  releases.md
  runtime-integration.md
  visible-prototype.md
scripts/
  ltor-prototype.sh
  check-ui.sh
  check-rust.sh
  check-native-placeholder.sh
  run-visible-shell-demo.sh
  run-local-demo.sh
  run-local-cef-demo.sh
  run-local-tor-demo.sh
  run-local-runtime-integration.sh
  lib/demo-common.sh
  lib/cef-common.sh
  lib/prototype-common.sh
  lib/tor-common.sh
  check-all.sh
tests/
```

## Development Environment

See `docs/dev-environment.md` for tool requirements, macOS/Linux notes, and optional CEF/Tor setup.

Quick validation from the repository root:

```sh
chmod +x scripts/*.sh   # first time only
./scripts/check-all.sh
```

**Primary prototype command** (dashboards and local dry-runs):

```sh
./scripts/ltor-prototype.sh status   # capability summary
./scripts/ltor-prototype.sh check    # CI-safe dry-runs (no UI dev server)
./scripts/ltor-prototype.sh integration  # cross-component integration report
./scripts/ltor-prototype.sh all        # native dashboard + React UI dev server
```

See `docs/local-demo.md` for all modes (`native`, `ui`, `help`).

Individual checks:

```sh
./scripts/check-ui.sh                  # Node.js + npm required
./scripts/check-rust.sh                # cargo required (uses rust-toolchain.toml)
./scripts/check-native-placeholder.sh  # CMake or C++ compiler required
./scripts/run-visible-shell-demo.sh    # optional: prints native status dashboard
./scripts/run-local-demo.sh            # optional: local prototype runner (see docs/local-demo.md)
./scripts/run-local-cef-demo.sh --check-only  # optional: CEF runtime demo scaffold (CI-safe)
./scripts/run-local-tor-demo.sh --check-only  # optional: Tor runtime demo (CI-safe)
./scripts/run-local-storage-demo.sh --check-only  # optional: storage isolation demo (CI-safe)
./scripts/run-local-fingerprint-demo.sh --check-only  # optional: fingerprint preferences demo (CI-safe)
./scripts/run-runtime-leak-validation.sh --check-only  # optional: runtime leak validation plan (CI-safe)
./scripts/check-security-threat-model.sh              # optional: alpha threat model validator (CI-safe)
./scripts/check-prototype-release-prep.sh             # optional: prototype release prep validator (CI-safe)
./scripts/check-macos-packaging-scaffold.sh           # optional: macOS packaging scaffold validator (CI-safe)
./scripts/check-open-source-governance.sh           # optional: open-source governance validator (CI-safe)
./scripts/check-open-source-readiness-security-review.sh  # optional: open-source readiness security review (CI-safe)
./scripts/check-open-source-readiness-docs-cleanup.sh  # optional: open-source readiness docs cleanup (CI-safe)
./scripts/check-open-source-license-and-disclaimer.sh  # optional: open-source license/disclaimer readiness (CI-safe)
./scripts/check-open-source-ci-safety-audit.sh  # optional: open-source CI safety audit (CI-safe)
./scripts/check-open-source-public-repo-final-review.sh  # optional: final open-source public repo readiness (CI-safe)
./scripts/check-alpha-hardening-checklist.sh        # optional: alpha hardening checklist validator (CI-safe)
./scripts/check-local-alpha-runtime-validation.sh # optional: local alpha runtime validation validator (CI-safe)
./scripts/run-local-alpha-runtime-validation.sh --manual-plan  # local manual validation plan (no live tests)
./scripts/check-local-macos-alpha-package.sh        # optional: local macOS alpha package validator (CI-safe)
./scripts/check-macos-private-alpha-tor-enabled-package.sh  # optional: macOS private-alpha Tor-enabled package planning validator (CI-safe)
./scripts/check-private-alpha-local-package-manual-validation.sh  # optional: private-alpha local package manual validation validator (CI-safe)
./scripts/check-private-alpha-usage-docs.sh  # optional: private-alpha usage documentation validator (CI-safe)
./scripts/check-private-alpha-release-readiness-review.sh  # optional: private-alpha release-readiness review validator (CI-safe)
./scripts/check-private-alpha-distribution-blockers.sh  # optional: private-alpha distribution blockers validator (CI-safe)
./scripts/check-private-alpha-final-review-notes.sh  # optional: private-alpha final review notes validator (CI-safe)
./scripts/check-private-alpha-local-package-runbook.sh  # optional: private-alpha local package runbook validator (CI-safe)
./scripts/check-private-alpha-local-package-validation-results.sh  # optional: private-alpha local package validation-results validator (CI-safe)
./scripts/check-private-alpha-local-package-first-run-notes.sh  # optional: private-alpha local package first-run notes validator (CI-safe)
./scripts/check-private-alpha-local-app-confirmation.sh  # optional: private-alpha local app confirmation validator (CI-safe)
./scripts/check-private-alpha-manual-run-attempt.sh  # optional: private-alpha manual run attempt validator (CI-safe)
./scripts/check-private-alpha-manual-run-results.sh  # optional: private-alpha manual run results validator (CI-safe)
./scripts/check-private-alpha-local-env-setup-guide.sh  # optional: private-alpha local env setup guide validator (CI-safe)
./scripts/check-private-alpha-local-env-validation-results.sh  # optional: private-alpha local env validation results validator (CI-safe)
./scripts/check-private-alpha-local-cef-env-wire-up.sh  # optional: private-alpha local CEF env wire-up validator (CI-safe)
./scripts/check-private-alpha-local-tor-env-wire-up.sh  # optional: private-alpha local Tor env wire-up validator (CI-safe)
./scripts/check-private-alpha-local-env-recheck.sh  # optional: private-alpha local env recheck validator (CI-safe)
./scripts/check-private-alpha-local-env-blocker-resolution-plan.sh  # optional: private-alpha local env blocker-resolution plan validator (CI-safe)
./scripts/check-private-alpha-local-env-blocker-follow-up.sh  # optional: private-alpha local env blocker follow-up validator (CI-safe)
./scripts/check-private-alpha-local-prereq-install-notes.sh  # optional: private-alpha local prereq install notes validator (CI-safe)
./scripts/check-private-alpha-local-prereq-blocked-record.sh  # optional: private-alpha local prereq blocked record validator (CI-safe)
./scripts/check-private-alpha-local-prereq-local-setup-guide.sh  # optional: private-alpha local prereq local setup guide validator (CI-safe)
./scripts/check-private-alpha-local-prereq-setup-status-record.sh  # optional: private-alpha local prereq setup status record validator (CI-safe)
./scripts/check-private-alpha-local-prereq-manual-action-checklist.sh  # optional: private-alpha local prereq manual action checklist validator (CI-safe)
./scripts/check-private-alpha-local-prereq-action-status-record.sh  # optional: private-alpha local prereq action status record validator (CI-safe)
./scripts/check-private-alpha-local-prereq-final-blocked-summary.sh  # optional: private-alpha local prereq final blocked summary validator (CI-safe)
./scripts/check-private-alpha-local-prereq-recheck.sh  # optional: private-alpha local prereq recheck validator (CI-safe)
./scripts/check-private-alpha-local-app-run-retry.sh  # optional: private-alpha local app-run retry validator (CI-safe)
./scripts/check-private-alpha-app-run-retry-keychain-failure-record.sh  # optional: private-alpha app-run retry keychain failure record validator (CI-safe)
./scripts/check-cef-keychain-safe-storage-avoidance.sh  # optional: CEF Keychain / Chromium Safe Storage avoidance scaffold validator (CI-safe)
./scripts/check-private-alpha-app-run-retry-after-keychain-avoidance.sh  # optional: private-alpha app-run retry after keychain avoidance validator (CI-safe)
./scripts/check-private-alpha-local-first-window-confirmation.sh  # optional: private-alpha local first-window confirmation status validator (CI-safe)
./scripts/check-private-alpha-manual-close-path-plan.sh  # optional: private-alpha manual-close path plan + local script mode validator (CI-safe)
./scripts/check-private-alpha-attended-manual-close-run.sh  # optional: private-alpha attended manual-close run status validator (CI-safe)
./scripts/check-private-alpha-local-first-window-confirmation-summary.sh  # optional: private-alpha local first-window confirmation summary validator (CI-safe)
./scripts/check-private-alpha-tor-launch-readiness-review.sh  # optional: private-alpha Tor launch readiness review validator (CI-safe)
./scripts/check-private-alpha-tor-launch-manual-opt-in-plan.sh  # optional: private-alpha Tor launch manual opt-in plan validator (CI-safe)
./scripts/check-private-alpha-tor-launch-manual-opt-in-attempt.sh  # optional: private-alpha Tor launch manual opt-in attempt record validator (CI-safe)
./scripts/check-private-alpha-tor-launch-opt-in-gate-hardening.sh  # optional: private-alpha Tor launch opt-in gate hardening validator (CI-safe)
./scripts/check-private-alpha-tor-launch-gated-live-attempt.sh  # optional: private-alpha Tor launch gated live attempt harness validator (CI-safe)
./scripts/check-private-alpha-tor-launch-live-attempt-record.sh  # optional: private-alpha Tor launch live attempt record validator (CI-safe)
./scripts/check-private-alpha-tor-launch-minimal-success-record.sh  # optional: private-alpha Tor launch minimal success record validator (CI-safe)
./scripts/check-private-alpha-tor-bootstrap-readiness-plan.sh  # optional: private-alpha Tor bootstrap readiness plan validator (CI-safe)
./scripts/check-private-alpha-tor-daemon-lifecycle-scaffold.sh  # optional: private-alpha Tor daemon lifecycle scaffold validator (CI-safe)
./scripts/check-private-alpha-tor-bootstrap-manual-attempt-plan.sh  # optional: private-alpha Tor bootstrap manual attempt plan validator (CI-safe)
./scripts/check-private-alpha-tor-bootstrap-output-capture-scaffold.sh  # optional: private-alpha Tor bootstrap output-capture scaffold validator (CI-safe)
./scripts/check-private-alpha-tor-daemon-shutdown-cleanup-scaffold.sh  # optional: private-alpha Tor daemon shutdown/cleanup scaffold validator (CI-safe)
./scripts/check-private-alpha-tor-bootstrap-attempt-harness-scaffold.sh  # optional: private-alpha Tor bootstrap attempt harness scaffold validator (CI-safe)
./scripts/check-private-alpha-tor-bootstrap-harness-manual-run-plan.sh  # optional: private-alpha Tor bootstrap harness manual run plan validator (CI-safe)
./scripts/check-private-alpha-tor-bootstrap-live-enable-scaffold.sh  # optional: private-alpha Tor bootstrap live-enable scaffold validator (CI-safe)
./scripts/check-private-alpha-tor-bootstrap-manual-run-record.sh  # optional: private-alpha Tor bootstrap manual run record validator (CI-safe)
./scripts/check-private-alpha-tor-bootstrap-manual-run-record-2.sh  # optional: private-alpha Tor bootstrap manual run record 2 validator (CI-safe)
./scripts/check-private-alpha-tor-bootstrap-live-run-command-scaffold.sh  # optional: private-alpha Tor bootstrap live-run command scaffold validator (CI-safe)
./scripts/check-private-alpha-tor-bootstrap-live-run-execution-scaffold.sh  # optional: private-alpha Tor bootstrap live-run execution scaffold validator (CI-safe)
./scripts/check-private-alpha-tor-bootstrap-observe-failure-record.sh  # optional: private-alpha Tor bootstrap observe failure record validator (CI-safe)
./scripts/check-private-alpha-tor-bootstrap-observation-batch.sh  # optional: private-alpha Tor bootstrap observation batch validator (CI-safe)
./scripts/check-private-alpha-tor-bootstrap-manual-run-record-3-template.sh  # optional: private-alpha Tor bootstrap manual run record 3 template validator (CI-safe)
./scripts/check-private-alpha-tor-bootstrap-manual-run-record-3.sh  # optional: private-alpha Tor bootstrap manual run record 3 validator (CI-safe)
./scripts/check-private-alpha-tor-socks-readiness-batch.sh  # optional: private-alpha Tor SOCKS readiness batch validator (CI-safe)
./scripts/check-private-alpha-tor-socks-readiness-record-template.sh  # optional: private-alpha Tor SOCKS readiness record template validator (CI-safe)
./scripts/check-private-alpha-tor-socks-readiness-record.sh  # optional: private-alpha Tor SOCKS readiness record validator (CI-safe)
./scripts/check-private-alpha-cef-tor-proxy-gated-readiness-batch.sh  # optional: private-alpha CEF Tor-proxy gated readiness batch validator (CI-safe)
./scripts/check-private-alpha-cef-tor-proxy-record-template.sh  # optional: private-alpha CEF Tor-proxy record template validator (CI-safe)
./scripts/check-private-alpha-cef-tor-proxy-readiness-record.sh  # optional: private-alpha CEF Tor-proxy readiness record validator (CI-safe)
./scripts/check-private-alpha-local-app-tor-proxy-smoke-batch.sh  # optional: private-alpha local app Tor-proxy smoke batch validator (CI-safe)
./scripts/check-private-alpha-local-app-tor-proxy-smoke-record-template.sh  # optional: private-alpha local app Tor-proxy smoke record template validator (CI-safe)
./scripts/check-private-alpha-local-app-tor-proxy-smoke-record.sh  # optional: private-alpha local app Tor-proxy smoke record validator (CI-safe)
./scripts/check-private-alpha-standalone-packaging-warning-batch.sh  # optional: private-alpha standalone packaging warning batch validator (CI-safe)
./scripts/check-private-alpha-local-release-candidate-build-batch.sh  # optional: private-alpha local RC build batch validator (CI-safe)
./scripts/check-private-alpha-local-release-candidate-build-record-template.sh  # optional: private-alpha local RC build record template validator (CI-safe)
./scripts/check-private-alpha-local-release-candidate-build-record.sh  # optional: private-alpha local RC build record validator (CI-safe; local_rc_build_created_blocked)
./scripts/build-private-alpha-local-rc.sh --check-only  # optional: local RC precondition checks (CI-safe; --build is maintainer opt-in only)
./scripts/check-private-alpha-release-safety-audit-batch.sh  # optional: private-alpha release safety audit validator (CI-safe)
./scripts/check-private-alpha-release-artifact-boundaries.sh  # optional: private-alpha release artifact boundaries validator (CI-safe)
./scripts/check-lethe-browser-public-identity.sh  # optional: Lethe Browser public identity validator (CI-safe)
./scripts/check-lethe-browser-brand-assets.sh   # optional: Lethe Browser Figma brand assets validator (CI-safe)
./scripts/check-lethe-browser-release-branding-final-pass.sh  # optional: Lethe Browser release branding final pass validator (CI-safe)
./scripts/check-open-source-public-release-readiness-final-pass.sh  # optional: open-source/public-release readiness final pass validator (CI-safe)
./scripts/check-private-alpha-github-release-draft-checklist.sh  # optional: private-alpha GitHub release draft checklist validator (CI-safe)
./scripts/check-repo-public-visibility-preflight.sh  # optional: repo-public visibility preflight validator (CI-safe)
./scripts/check-private-alpha-morning-release-readiness-review.sh  # optional: morning release readiness review validator (CI-safe)
./scripts/check-local-cef-app-launcher-package.sh   # optional: local CEF app launcher package validator (CI-safe)
./scripts/check-brand-icon-assets.sh                # optional: brand icon assets validator (CI-safe)
./scripts/generate-brand-icon-assets.sh               # optional: regenerate PNG/.icns variants (local macOS sips)
./scripts/ltor-prototype.sh brand-icons-check
./scripts/build-local-macos-alpha-package.sh --plan # optional: local unsigned macOS package build plan
./scripts/build-local-macos-alpha-package.sh --build-app  # optional: build local unsigned .app targeting CEF path (opt-in)
./scripts/check-private-alpha-release-prep.sh      # optional: private alpha release prep validator (CI-safe)
./scripts/package-macos-scaffold.sh                   # optional: local unsigned scaffold generator (not CI)
```

**Local Tor runtime demo** (developer check; does not spawn Tor):

```sh
./scripts/run-local-tor-demo.sh --check-only
./scripts/run-local-tor-demo.sh --plan
./scripts/run-local-tor-demo.sh --readiness   # local readiness demo (no spawn)
# LTOR_TOR_BINARY=/path/to/tor ./scripts/run-local-tor-demo.sh --with-binary
```

**Local Tor readiness** (explicit opt-in status file; does not spawn Tor):

```sh
export LTOR_TOR_READINESS_FROM_STATUS=1
export LTOR_TOR_STATUS_PATH=build/local-tor-demo/tor_status_ready.json
./scripts/run-local-tor-demo.sh --readiness
```

**Local CEF runtime demo** (requires local SDK for `--build` / `--run`; not CI):

```sh
./scripts/run-local-cef-demo.sh --check-only
./scripts/run-local-cef-demo.sh --navigation-check   # CI-safe CEF navigation gate dry-run
./scripts/run-local-cef-demo.sh --download-check     # CI-safe CEF download gate dry-run
./scripts/run-local-cef-demo.sh --permission-check   # CI-safe CEF permission gate dry-run
./scripts/run-local-cef-demo.sh --protocol-check     # CI-safe CEF protocol gate dry-run
./scripts/run-local-cef-demo.sh --proxy-check        # CI-safe CEF Tor proxy settings dry-run
./scripts/run-local-cef-demo.sh --prepare-start-page   # CI-safe Tor-gated HTML
./scripts/run-local-cef-demo.sh --start-page           # generated static start page + run
./scripts/run-local-cef-demo.sh --run    # after SDK install — see docs/cef-local-build.md
./scripts/run-local-cef-demo.sh --attempt-window  # opt-in first window (libcef link + env)
```

The React UI and native placeholder shell both expose a **prototype status dashboard** (Tor lifecycle, runtime planning, browsing lock, policy defaults, action gate samples, CEF runtime inactive, readiness checklist). See `docs/visible-prototype.md` and `docs/local-demo.md`.

Scripts do not install system packages, do not require CEF, and do not require Tor. A healthy full checkout should pass all three checks when Rust, Node.js, and CMake (or a C++ compiler) are installed.

The same checks run in GitHub Actions (`.github/workflows/ci.yml`) on pull requests and pushes to `main`. See `docs/dev-environment.md` for how local scripts map to CI jobs and what CI does not cover yet.

## Build The UI

```sh
cd apps/desktop/ui
npm install
npm run build
```

The UI build writes `apps/desktop/ui/dist/`, which is intentionally ignored by Git.

## Build The Native Placeholder

Without CEF, the native shell builds as a runnable placeholder:

```sh
cmake -S . -B build
cmake --build build
./build/apps/desktop/native/ltor-desktop
```

The placeholder executable prints the configured privacy defaults and walks through the intended lifecycle: initialize, create browser window, navigation placeholder, and shutdown.

## Tor Process Placeholder

`crates/ltor-tor` now models the Tor process lifecycle without starting Tor:

- `TorProcessConfig` stores system-daemon or app-managed launch mode, optional Tor binary path, optional torrc path, and SOCKS proxy config.
- `TorProcessManager` exposes `new(config)`, `start()`, `stop()`, `status()`, `socks_proxy_addr()`, and `tor_status()`.
- `TorStatus`, `TorStatusKind`, `TorBootstrapProgress`, `TorStatusMessage`, and `TorStatusError` model native-safe Tor runtime state.
- Tor lifecycle states: `NotConfigured`, `Stopped`, `Starting`, `Bootstrapping`, `Ready`, `Failed`, and `Stopping`.
- Default SOCKS proxy is `127.0.0.1:9050`.
- App-managed startup without a Tor binary path returns a clear error.
- Startup does not pretend Tor is running; real process spawning is still placeholder work.
- `can_browse()` is false until Tor reaches `Ready` under the default Tor-required policy.

The default network policy keeps `tor_required = true` and `clearnet_fallback_allowed = false`.

## Ephemeral Storage Policy Placeholder

`crates/ltor-storage-policy` models what Lethe Browser should wipe without deleting files yet:

- browsing history
- cookies
- HTTP cache
- localStorage
- IndexedDB
- service workers
- saved passwords
- autofill data
- site permissions
- downloads metadata
- partial-download tracking
- download source metadata
- download resume tokens
- crash reports
- telemetry data

The default policy disables persistence for personal browsing data and enables wipe-on-close. `WipePlan` requires an explicit app storage root and profile directory, rejects dangerous paths such as `/`, the home directory, the repository root, empty paths, and profiles outside the configured app storage root.

Paused downloads may only resume within the same active browser session by default. Downloads must not resume after browser close unless a future user-facing opt-in resumable-download policy is enabled. That opt-in is modeled as disabled by default because persistent download metadata can reveal browsing history through local records such as original URLs, referrers, cookies, headers, or resume tokens.

Future CEF work must map these categories to Chromium storage locations and execute deletion only inside the validated app storage root.

## Fingerprint Policy Placeholder

`crates/ltor-fingerprint-policy` models browser fingerprint resistance without configuring CEF yet:

- protection levels: `Standard`, `Safer`, and `Safest`
- surfaces: WebRTC, WebGL, canvas, audio, timezone, language, user agent, fonts, screen size, window size, hardware concurrency, device memory, media devices, permissions API, battery status, and navigator properties
- controls: `Disabled`, `Restricted`, `Normalized`, and `Allowed`

Default Standard policy is privacy-preserving:

- WebRTC disabled
- WebGL, canvas, audio, and fonts restricted
- timezone normalized to `UTC`
- language normalized to `en-US`
- media devices blocked
- screen and window metrics bucketed with planned letterboxing
- hardware concurrency and device memory normalized where exposed

The policy aims to keep users in a common cohort instead of exposing bespoke settings that could themselves become identifiers. Fingerprint resistance reduces risk but does not guarantee anonymity.

`planned_controls()`, `controls_for_level(level)`, and `surfaces_requiring_cef_integration()` provide the future CEF integration summary. Real Chromium flag and API enforcement remains placeholder work.

## Tracker Blocking Policy Placeholder

`crates/ltor-tracker-policy` models tracker and content blocking without intercepting CEF requests yet:

- protection levels: `Standard`, `Aggressive`, and `Strict`
- categories: third-party trackers, third-party cookies, ads, analytics scripts, fingerprinting scripts, social widgets, cryptominers, tracking pixels, redirect trackers, and future malware/phishing, bounce-tracking, and CNAME-cloaking placeholders
- rule sources: built-in rules, external filter lists, user rules, and temporary session rules

Default Standard policy is privacy-preserving but site-tolerant:

- tracker blocking enabled
- known third-party trackers blocked
- third-party cookies blocked
- tracking pixels blocked
- cryptominers blocked
- external filter lists disabled
- user rules disabled

Aggressive additionally blocks more ads, analytics scripts, social widgets, and redirect trackers. Strict blocks more aggressively and may break more sites. The policy aims to use common cohort blocking behavior instead of per-user custom defaults. Tracker blocking reduces tracking but does not guarantee anonymity.

`default_standard()`, `rules_for_level(level)`, `evaluate_request_placeholder(request)`, `planned_request_controls()`, and `surfaces_requiring_cef_integration()` provide the future CEF integration summary. Real request interception remains placeholder work.

## Site Isolation Policy Placeholder

`crates/ltor-isolation-policy` models site and session isolation without creating real CEF storage partitions yet:

- isolation levels: `Standard`, `Strict`, and `Maximum`
- scopes: first-party site isolation, third-party storage isolation, per-site cookie jar, localStorage, IndexedDB, cache, permissions, per-tab temporary identity, session-only isolation, New Identity reset, cross-site tracking prevention, and future Tor circuit isolation
- types: `SiteIdentity`, `FirstPartyContext`, `StoragePartitionPolicy`, and `NetworkIsolationPolicy`

Default Standard policy is privacy-preserving:

- site isolation enabled
- first-party isolation enabled
- third-party storage isolated
- cross-site cookies blocked
- site permissions session-only
- storage partitions session-only
- no persistent site identity
- New Identity clears site contexts
- Tor circuit isolation disabled and represented as future placeholder only

Strict and Maximum apply stricter third-party storage blocking and per-tab temporary identity behavior. The policy aims to use common cohort isolation defaults instead of per-user custom partitions. Site isolation reduces cross-site tracking but does not guarantee anonymity.

`default_standard()`, `isolation_for_level(level)`, `context_for_url_placeholder(url)`, `planned_storage_partitions()`, `planned_network_isolation()`, and `surfaces_requiring_cef_integration()` provide the future CEF integration summary. Real storage partitioning remains placeholder work.

## Security Level Policy Placeholder

`crates/ltor-security-policy` coordinates Lethe Browser privacy policies behind a unified security slider:

- security levels: `Standard`, `Safer`, and `Safest`
- coordinated sub-policies: fingerprint, tracker-blocking, site isolation, storage, and network
- features: Tor required, no clear-net fallback, ephemeral storage, wipe-on-close, New Identity wipe, WebRTC disabled, tracker blocking, third-party cookie blocking, site isolation, media-device defaults, JavaScript restrictions, downloads metadata controls, extensions disabled, and telemetry disabled

Default Standard level is privacy-preserving but not maximally restrictive:

- Tor required with no clear-net fallback
- ephemeral storage and wipe-on-close
- WebRTC disabled
- tracker blocking and third-party cookie blocking enabled
- site isolation enabled
- media devices blocked by default
- extensions, telemetry, and cross-session resumable downloads disabled

Safer and Safest coordinate stricter sub-policy levels and may break more sites. Security levels reduce risk but do not guarantee anonymity.

`default_standard()`, `profile_for_level(level)`, `controls_for_level(level)`, `planned_policy_bundle()`, and `surfaces_requiring_cef_integration()` provide the future CEF integration summary. The React UI shows Standard as active and Safer/Safest as disabled placeholder controls until runtime switching exists.

## Policy Config Loader

`ltor-core` now loads `configs/browser/default-policy.json` into typed config structures:

- `PolicyConfig` for parsed JSON, including nested fingerprint, tracker-blocking, site-isolation, and security metadata sections
- `PolicyConfigLoader` with `load_default()`, `load_from_path(path)`, and `parse_json()`
- `PolicyConfigError` for malformed JSON, missing fields, unsafe values, and validation failures
- `load_default_policy()` and `load_policy_from_path(path)` returning a validated `PolicyDocument`

The loader enforces Lethe Browser's default privacy baseline:

- Tor required with no clear-net fallback
- no personal browsing data persistence
- tracker blocking and site isolation enabled
- extensions and telemetry disabled
- wipe-on-close enabled
- default security level `standard`

Runtime policy overrides and CEF/Chromium enforcement remain placeholder work. Future startup should load and validate policy before browsing begins.

## Native Policy Bridge Placeholder

`crates/ltor-native-bridge` exposes stable JSON summaries for the C++ desktop shell:

- `NativePolicySummary` / `ltor-policy-summary` → `policy_summary.json`
- `NativeTorStatusSummary` / `ltor-tor-status` → `tor_status.json`
- `NativeTorRuntimeSummary` / `ltor-tor-runtime-summary` → `tor_runtime_summary.json`
- `NativeStartPageSummary` / `ltor-start-page-summary` → `start_page_summary.json`
- `NativeEnforcementStateSummary` / `ltor-enforcement-state` → `enforcement_state.json`
- `NativeActionGateAdapter` / `ltor-action-gate-summary` → `action_gate_summary.json`
- C++ `cef_hook_interfaces` stubs map planned CEF callbacks to action gate decisions (no CEF SDK required)
- `NativeEnforcementStateMachine` coordinates startup, policy load, Tor readiness, session wipe, and action eligibility (placeholder; CEF not active)
- C++ `policy_bridge.cpp` loads that JSON at startup and prints the summary before placeholder CEF initialization

Direct Rust/C++ FFI and CEF runtime enforcement remain placeholder work.

## Native Tor Status Bridge Placeholder

`crates/ltor-native-bridge` exposes a stable Tor status summary for the C++ desktop shell and React UI:

- `NativeTorStatusSummary` with `tor_required`, `tor_status`, bootstrap percent/phase, SOCKS host/port, error message, user-safe message, and `can_browse`
- `ltor-tor-status` binary writes `apps/desktop/native/generated/tor_status.json`
- C++ `tor_status_bridge.cpp` loads that JSON at startup and prints Tor state before placeholder CEF initialization
- `NativeTorRuntimeSummary` / `ltor-tor-runtime-summary` → `tor_runtime_summary.json` for Tor runtime planning state (disabled by default; no spawn)
- C++ `tor_runtime_bridge.cpp` loads planning summary and prints `Tor runtime planning:` in the native startup report
- `NativeStartPageSummary` / `ltor-start-page-summary` → `start_page_summary.json` for Tor-gated start page status (locked by default)
- C++ `start_page_bridge.cpp` and React UI placeholder show why browsing is locked and what actions are available
- React UI shows a Tor status panel with structured badge text and a browsing lock message when `can_browse` is false
- `can_browse` is false until Tor is `Ready` under the default Tor-required policy

Live Tor process supervision, control-port bootstrap parsing, CEF proxy enforcement, and runtime status streaming remain placeholder work.

## New Identity Session Wipe Placeholder

`crates/ltor-session` coordinates the New Identity action across storage, site isolation, and Tor circuit placeholders:

- `NewIdentityRequest`, `NewIdentityPlan`, `NewIdentityResult`, `NewIdentityStep`, `NewIdentityError`, and `NewIdentityState`
- planned steps: stop navigation, close tabs, clear cookies/cache/localStorage/IndexedDB/service workers/permissions, clear download metadata and partial-download tracking, clear site isolation contexts, reset in-memory permissions, request new Tor circuit, reopen clean start page
- `NewIdentityPlanner` connects `WipePlan` from `ltor-storage-policy` and `NewIdentityIsolationPlan` from `ltor-isolation-policy`
- `ltor-tor` exposes `NewCircuitRequest` and `NewCircuitResult` placeholders without control port integration
- `ltor-new-identity-summary` writes `apps/desktop/native/generated/new_identity_summary.json`
- C++ `request_new_identity_placeholder()` prints the plan and blocks navigation while wipe is in progress
- React UI shows confirmation text, planned actions, and status states (Idle, Planning, Wiping, Complete, Failed)

New Identity clears local/session state in the plan model only. It does not guarantee anonymity and does not pretend real wiping occurred in placeholder builds.

## Browser Navigation Policy Placeholder

`crates/ltor-navigation-policy` models whether navigation should be allowed, blocked, or deferred:

- `NavigationPolicy`, `NavigationDecision`, `NavigationDecisionKind`, `NavigationRequest`, `NavigationBlockReason`, `NavigationContext`, and `NavigationPolicyError`
- blocks navigation when Tor is required and not Ready, New Identity wipe is in progress, URLs are empty/malformed, `file://` or extension URLs are requested, external app schemes are used, or telemetry-like endpoints are requested
- allows `https://`, `.onion`, and internal start pages when Tor is ready; uses `WarnThenAllow` for `http://` as a placeholder
- defers downloads to future download policy and defers permitted web navigation until CEF enforcement exists
- `ltor-navigation-summary` writes `apps/desktop/native/generated/navigation_policy_summary.json`
- C++ `evaluate_navigation_policy()` routes native navigation attempts through the placeholder policy handler
- React UI previews navigation decisions from the address bar without loading real pages

Navigation policy reduces risk from unsafe URLs and premature browsing, but does not guarantee anonymity.

## Download Policy Placeholder

`crates/ltor-download-policy` models privacy-first download handling without a real download manager:

- `DownloadPolicy`, `DownloadDecision`, `DownloadDecisionKind`, `DownloadRequest`, `DownloadRisk`, `DownloadMetadataPolicy`, `DownloadResumePolicy`, `DownloadStoragePolicy`, and `DownloadPolicyError`
- decisions: Allow, Block, DeferUntilTorReady, WarnThenAllow, and RequireUserConfirmation placeholders
- default behavior: downloads only when Tor is Ready; no persistent metadata; same-session-only resume; partial-download tracking wiped on New Identity and close
- metadata categories modeled for original/final URL, referrer, headers, cookies, ETag, byte-range state, paths, MIME type, timestamps, source site context, and malware scan placeholder
- blocks `file://`, external schemes, and executable downloads by default; warns on HTTP, archives, and documents
- integrates with storage wipe categories, New Identity plans, Tor status, and navigation handoff
- `ltor-download-summary` writes `apps/desktop/native/generated/download_policy_summary.json`
- C++ `request_download_placeholder()` logs planned decisions without writing files
- React UI shows download policy defaults and preview decisions

Resumable downloads across sessions remain an explicit opt-in because persistent download metadata can reveal browsing history.

## CEF Policy Enforcement Plan Placeholder

`docs/cef-enforcement-plan.md` maps each L.T.O.R policy area to future CEF/Chromium enforcement points:

- Tor/network: proxy, SOCKS, no clearnet fallback, DNS leak prevention, WebRTC leak prevention, background service blocking
- Storage: ephemeral profile, session-only cache, cookie/localStorage/IndexedDB/service worker/permissions clearing, download metadata wipe
- Fingerprinting: WebRTC, WebGL, canvas, audio, timezone/language, user agent, fonts, window letterboxing, media devices
- Tracker blocking: request interception, third-party classification, cookie policy, filter lists, redirect trackers, social widgets
- Site isolation: storage partitions, first-party context, per-site cookie jar, New Identity context clearing, Tor circuit placeholder
- Navigation: before-browse handler, scheme validation, Tor readiness lock, New Identity wipe lock, external scheme blocking
- Downloads: download handler, metadata rules, same-session resume, dangerous file warning, partial-download wipe

Native C++ scaffolding in `cef_policy_enforcement.hpp` / `cef_policy_enforcement.cpp` defines `CefPolicyEnforcementPlan`, `CefPolicyArea`, `CefEnforcementStatus`, `CefEnforcementPoint`, and `PlannedCefHook`. The desktop shell prints a startup summary listing planned hooks per area. **Enforcement is not active** — the summary explicitly reports placeholder status.

## Future CEF SDK Integration

CEF binaries are **not vendored** in this repository. CI does **not** require the CEF SDK. The native placeholder builds and runs without it.

For **local-only** preparation, download a Linux CEF standard binary distribution on your machine and unpack it under:

```text
third_party_local/cef/
```

See `docs/cef-local-build.md` for the full setup path.

Optional verification (not part of CI or `check-all.sh`):

```sh
./scripts/check-cef-local.sh
./scripts/check-cef-runtime-scaffold.sh          # dry-run, CI-safe
./scripts/run-local-cef-demo.sh --check-only   # dry-run + setup guidance
./scripts/check-cef-runtime-scaffold.sh --build    # requires local SDK
./scripts/run-local-cef-demo.sh --run            # requires local SDK
./scripts/run-local-cef-demo.sh --attempt-window # opt-in first window attempt
```

Local CEF runtime demo (developer machine only — first browser-window path, not fully functional):

```sh
./scripts/run-local-cef-demo.sh --build
./scripts/run-local-cef-demo.sh --run
```

Manual CMake equivalent:

```sh
cmake -S . -B build-local-cef \
  -DLTOR_ENABLE_LOCAL_CEF=ON \
  -DLTOR_CEF_ROOT=/path/to/cef_binary
# Optional libcef link for first window attempt:
#   -DLTOR_CEF_LINK_LIBCEF=ON
cmake --build build-local-cef --target ltor-cef-runtime
LTOR_CEF_ATTEMPT_FIRST_WINDOW=1 ./build-local-cef/apps/desktop/cef/ltor-cef-runtime
```

Placeholder native shell (default — no CEF required):

```sh
cmake -S . -B build -DLTOR_ENABLE_LOCAL_CEF=OFF
cmake --build build
```

If `LTOR_CEF_ROOT` is missing or `LTOR_ENABLE_LOCAL_CEF` is `OFF`, the placeholder shell still builds. Real CEF wiring (linking libcef with `-DLTOR_CEF_LINK_LIBCEF=ON`, opt-in `CefInitialize`, browser window, policy handler registration) is partially scaffolded — runtime privacy enforcement is not complete.

## v0.1 Roadmap

v0.1: Tor-only ephemeral browser.

Definition of done:

- App launches on Linux.
- App starts Tor automatically or connects to system Tor.
- Tor runtime status is visible to the native and UI shell.
- Browser waits for Tor bootstrap before browsing.
- All browsing traffic is configured to use the Tor SOCKS proxy.
- No browsing history is saved.
- Cookies and cache are wiped on close.
- localStorage, IndexedDB, service workers, permissions, downloads metadata, partial-download tracking, download resume tokens, crash reports, and telemetry data are covered by the wipe policy.
- WebRTC is disabled.
- New Identity clears active session state.
- Privacy leak test fixtures model planned runtime leak validation (policy/static tests in CI).

## Validation

### Continuous integration

GitHub Actions workflow `ci.yml` runs three parallel jobs on Ubuntu:

| CI job | Local script |
|--------|--------------|
| UI build | `scripts/check-ui.sh` |
| Rust fmt and tests | `scripts/check-rust.sh` |

CI installs the pinned stable toolchain from `rust-toolchain.toml` (includes `rustfmt`). Clippy is available locally via `LTOR_CLIPPY_CHECK=1` but is not part of CI yet.

| Native placeholder build | `scripts/check-native-placeholder.sh` |

CI does **not** yet validate CEF SDK integration, Tor runtime behavior, live browser leak validation, or live browser enforcement. Policy/static leak-test fixtures run in CI via `ltor-policy-tests`.

### Local validation

Preferred: run the validation scripts (see `docs/dev-environment.md`):

```sh
./scripts/check-all.sh
```

Manual equivalents:

```sh
./scripts/check-ui.sh
./scripts/check-rust.sh
./scripts/check-native-placeholder.sh
./scripts/ltor-prototype.sh check        # optional prototype dry-runs
./scripts/ltor-prototype.sh integration  # optional integration report
./scripts/ltor-prototype.sh all          # optional full visible prototype
```

Or run commands directly:

```sh
npm run build --prefix apps/desktop/ui
cargo test --workspace          # includes ltor-policy-tests harness
cargo test -p ltor-policy-tests # policy enforcement + storage wipe + leak-test fixtures
# Optional Tor SOCKS reachability (requires local Tor; not run in CI):
# LTOR_RUN_TOR_CONNECTIVITY_TESTS=1 ./scripts/check-tor-connectivity.sh
# Optional Tor runtime launch scaffold (requires local Tor binary; not run in CI):
# LTOR_TOR_BINARY=/path/to/tor LTOR_RUN_TOR_RUNTIME_TESTS=1 ./scripts/check-tor-runtime.sh
cargo run -p ltor-native-bridge --bin ltor-tor-runtime-summary
cargo run -p ltor-native-bridge --bin ltor-start-page-summary
cargo run -p ltor-native-bridge --bin ltor-policy-summary
cargo run -p ltor-native-bridge --bin ltor-enforcement-state
cargo run -p ltor-native-bridge --bin ltor-action-gate-summary
cmake -S . -B build
cmake --build build
./build/apps/desktop/native/ltor-desktop
```

If a tool is not installed locally, the matching script exits with a clear error instead of pretending the check passed.

> **Superseded artifact note:** Previous validated Path A artifact `a7067bdb83c15c8d0c6e04f4be453f1cb2fe32c85023e97ef4db0f7041736690` superseded by `9d73902d801759568e60c9ae02e0104915854543b86bfda17f4bde5dc7c746fd` (status recovery fix, see `docs/v0.1.1-path-b-status-recovery-blocker.md: FIXED`) — do not upload `a7067bdb83c15c8d0c6e04f4be453f1cb2fe32c85023e97ef4db0f7041736690` as final release candidate. Current Path B candidate is `9d73902d801759568e60c9ae02e0104915854543b86bfda17f4bde5dc7c746fd`.

> **Release remains blocked until manual leak-test record is completed/reviewed, unless maintainer explicitly chooses a private-alpha upload with “leak tests not run” warning. No ad-blocking claim. No VPN integration.**

> **Update (2026-09-01):** Manual leak sanity for `9d73902d801759568e60c9ae02e0104915854543b86bfda17f4bde5dc7c746fd` completed — Tor identity/IP/DNS/WebRTC PASS (limited, no obvious local IP/DNS/WebRTC leak, redacted), fail-closed INCONCLUSIVE, final category `path_b_v0_1_1_manual_leak_sanity_completed_no_obvious_local_ip_dns_webrtc_leak_observed_fail_closed_inconclusive` — Limited manual leak sanity checks did not show an obvious local IP, DNS, or WebRTC leak, but this does not guarantee anonymity or leak-proof browsing. Fail-closed behaviour was not manually forced in this run and remains inconclusive.

> **Update (post-upload verification, 2026-09-01):** GitHub Release upload completed/replaced old June release assets (`LETOR-...`, `CHECKSUMS.txt` etc.) — uploaded asset `Lethe-Browser-v0.1.1-private-alpha-macos-unsigned.zip` SHA `9d73902d801759568e60c9ae02e0104915854543b86bfda17f4bde5dc7c746fd` verified (manifest `09476f73b7cbbbabbd32e701ff6bc0180dcb3dd5eaa21054b78ada71df785000`), old `a7067b...`/`85cc46fc...` superseded, release notes consistency fixed (limited manual leak sanity completed: Tor identity/IP/DNS/WebRTC PASS, no obvious leak, redacted; fail-closed remains INCONCLUSIVE), private alpha limitation remains (visible local file path `file:///.../ltor-start-page.html`).
