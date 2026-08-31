# Lethe Browser Alpha Hardening Checklist

Lethe Browser: Cross the river of forgetfulness. Leave no digital tracks behind.

Lethe Browser is a **Tor-first experimental privacy browser prototype** (formerly L.T.O.R). This checklist is the **final listed milestone** in the current serious-alpha **docs/scaffold roadmap**. Completing this checklist means the **docs/scaffold roadmap is complete** — it consolidates runtime scaffolds, documentation, governance, CI-safe validation, claim boundaries, known limitations, and next-phase guidance.

**This checklist does not mean the browser is production ready.** Completing this checklist **does not prove anonymity**. It **does not prove leak-free behavior**. It **does not prove fingerprint-proofing**. It **does not provide secure deletion**. The next practical phase is **local runtime validation** with real local CEF and Tor installations.

**Claim boundaries:** L.T.O.R does not guarantee anonymity. It does not claim leak-free behavior. It does not claim fingerprint-proofing. It does not provide secure deletion. It does not claim to be untraceable. It is not production ready. It is not intended for high-risk browsing. It is not audited. It is not formally verified. It does not include signed or notarized release artifacts.

## Purpose

This document:

- Consolidates what the serious-alpha docs/scaffold roadmap has delivered so far.
- Lists CI-safe validation commands maintainers and contributors should run before merging docs/scaffold changes.
- Lists **manual/local next-phase tasks** that require real CEF SDK and Tor — explicitly **not** normal CI tasks.
- Defines packaging readiness boundaries (scaffold only; no signed/notarized/DMG release).
- Records known limitations honestly and identifies the recommended next branch sequence.

Validated by `./scripts/check-alpha-hardening-checklist.sh` (CI-safe; no CEF, Tor, network, or signing required).

## Roadmap Completion Status

The following roadmap branches are **complete** for the current docs/scaffold phase:

| Branch | Deliverable |
|--------|-------------|
| `feature/runtime-leak-validation-manual` | Runtime leak validation plan and CI-safe adapter |
| `feature/security-threat-model-alpha` | Alpha security threat model and checker |
| `feature/prototype-release-prep` | Prototype release prep checklist and checker |
| `feature/macos-packaging-scaffold` | macOS packaging scaffold doc, checker, local placeholder generator |
| `feature/open-source-governance-docs` | CONTRIBUTING, conduct, security policy, governance overview |
| `feature/open-source-readiness-security-review` | Open-source readiness security review checkpoint (does not make repo public) |
| `feature/open-source-readiness-docs-cleanup` | Open-source readiness docs cleanup checkpoint (does not make repo public) |
| `feature/open-source-license-and-disclaimer` | Open-source license and disclaimer readiness (does not make repo public) |
| `feature/open-source-ci-safety-audit` | Open-source CI safety audit checkpoint (does not make repo public) |
| `feature/open-source-public-repo-final-review` | Final open-source public repo readiness review (does not make repo public) |
| `feature/tor-runtime-private-alpha-live-spawn-planning` | Private-alpha live Tor spawn planning checkpoint (diagnostics only) |
| `feature/tor-runtime-private-alpha-live-spawn-implementation-gate` | Private-alpha live Tor spawn implementation gate (diagnostics only; blocks spawn by default) |
| `feature/tor-runtime-private-alpha-local-process-spawn-opt-in` | Private-alpha local Tor process spawn opt-in scaffold (spawn blocked by default) |
| `feature/tor-runtime-private-alpha-process-handle-lifecycle` | Private-alpha Tor process handle lifecycle scaffold (no real handle; ownership blocked) |
| `feature/tor-runtime-private-alpha-stdout-stderr-capture` | Private-alpha Tor stdout/stderr capture scaffold (capture inactive; redaction modeled) |
| `feature/tor-runtime-private-alpha-bootstrap-progress-parser` | Private-alpha Tor bootstrap progress parser scaffold (fake samples only; informational) |
| `feature/tor-runtime-private-alpha-readiness-from-bootstrap` | Private-alpha Tor readiness-from-bootstrap scaffold (fake readiness only; no live readiness) |
| `feature/tor-runtime-private-alpha-shutdown-cleanup` | Private-alpha Tor shutdown cleanup scaffold (planned only; shutdown/kill inactive) |
| `feature/tor-runtime-private-alpha-live-launch-manual-validation` | Private-alpha Tor live launch manual validation checkpoint (diagnostics/check-only; no live spawn) |
| `feature/tor-runtime-private-alpha-live-spawn-execution-opt-in` | Private-alpha Tor live spawn execution opt-in gate (execution boundary blocked by default) |
| `feature/tor-runtime-private-alpha-live-spawn-execution-implementation` | Private-alpha Tor live spawn execution implementation (gated spawn; planner diagnostics-only; blocked in CI/default) |
| `feature/tor-runtime-private-alpha-live-process-handle-capture` | Private-alpha Tor live process handle capture (gated capture; sanitized metadata only; blocked in CI/default) |
| `feature/tor-runtime-private-alpha-live-output-capture` | Private-alpha Tor live output capture (gated sanitized summaries; blocked in CI/default; no readiness parse) |
| `feature/tor-runtime-private-alpha-live-bootstrap-readiness` | Private-alpha Tor live bootstrap readiness (diagnostic readiness from sanitized output only; blocked in CI/default) |
| `feature/tor-runtime-private-alpha-live-shutdown-cleanup` | Private-alpha Tor live shutdown cleanup (placeholder cleanup after captured handle; blocked in CI/default; no signal/kill/wait/delete) |
| `feature/cef-tor-proxy-apply-gated-live-readiness` | CEF Tor proxy-apply gated live readiness (proxy apply gated behind live Tor readiness; no browsing unlock) |
| `feature/cef-external-browsing-tor-gated-unlock` | CEF external browsing Tor-gated unlock (unlock eligibility gated behind live Tor readiness + CEF proxy-apply gate; fails closed; no browsing unlock) |
| `feature/private-alpha-tor-browsing-smoke-test` | Private-alpha Tor browsing smoke test (manual/private-alpha smoke validation readiness scaffold; fails closed without upstream gates; CI network-free; no automated network/DNS/leak/SOCKS/control-port tests) |
| `feature/private-alpha-network-leak-manual-validation` | Private-alpha network leak manual validation (manual/private-alpha leak-risk checklist scaffold; fails closed without smoke-test readiness; CI network-free; no automated network/DNS/IP/WebRTC/leak/SOCKS/control-port tests) |
| `feature/private-alpha-tor-runtime-safety-review` | Private-alpha Tor runtime safety review (diagnostics/check-only chain review before packaging; CI network-free; no live execution, signing, or release automation) |
| `feature/macos-private-alpha-tor-enabled-package` | macOS private-alpha Tor-enabled package planning (diagnostics/check-only packaging readiness after safety review; CI network-free and signing-free; no signing, notarization, release automation, or Tor/CEF bundling) |
| `feature/private-alpha-local-package-manual-validation` | Private-alpha local package manual validation (diagnostics/check-only manual validation after package planning; CI network-free and signing-free; no signing, notarization, release automation, or Tor/CEF bundling) |
| `feature/private-alpha-usage-docs` | Private-alpha usage documentation (doc-check only; conservative developer/tester guidance; no signing, notarization, release automation, Tor/CEF bundling, or public release claims) |
| `feature/private-alpha-release-readiness-review` | Private-alpha release-readiness review (doc-check only; public release not ready by default; release blockers documented; no signing, notarization, release automation, or Tor/CEF bundling) |
| `feature/private-alpha-distribution-blockers` | Private-alpha distribution blockers checklist (doc-check only; public release blocked; no signing, notarization, release automation, or Tor/CEF bundling) |
| `feature/private-alpha-final-review-notes` | Private-alpha final review notes (doc-check only; ready for local runbook planning; public release not ready) |
| `feature/private-alpha-local-package-runbook` | Private-alpha local package runbook (doc-check only; manual local validation; public release not ready) |
| `feature/private-alpha-local-package-validation-results` | Private-alpha local package validation-results scaffold (doc-check only; results default NOT RUN; public release not ready) |
| `feature/private-alpha-local-package-first-run-notes` | Private-alpha local package first-run notes scaffold (doc-check only; first run default NOT RUN; public release not ready) |
| `feature/private-alpha-local-app-confirmation` | Private-alpha local app confirmation checkpoint (doc-check only; default NOT CONFIRMED; public release not ready) |
| `feature/private-alpha-manual-run-attempt` | Private-alpha manual run attempt checkpoint (doc-check only; run default NOT RUN; public release not ready) |
| `feature/private-alpha-manual-run-results` | Private-alpha manual run results (honest recording; app NOT CONFIRMED; public release not ready) |
| `feature/private-alpha-local-env-setup-guide` | Private-alpha local environment setup guide (doc-check only; setup default NOT RUN/PENDING; public release not ready) |
| `feature/private-alpha-local-env-validation-results` | Private-alpha local environment validation results (honest recording; Tor/CEF BLOCKED; public release not ready) |
| `feature/private-alpha-local-cef-env-wire-up` | Private-alpha local CEF environment wire-up (doc-check only; `LTOR_CEF_ROOT` default BLOCKED; public release not ready) |
| `feature/private-alpha-local-tor-env-wire-up` | Private-alpha local Tor environment wire-up (doc-check only; `tor`/`LTOR_TOR_BINARY` default BLOCKED; public release not ready) |
| `feature/private-alpha-local-env-recheck` | Private-alpha local environment recheck (honest combined Tor/CEF/env recording; env NOT READY; app NOT CONFIRMED; public release not ready) |
| `feature/private-alpha-local-env-blocker-resolution-plan` | Private-alpha local environment blocker-resolution plan (ordered CEF/Tor prerequisite resolution; public release not ready) |
| `feature/private-alpha-local-env-blocker-follow-up` | Private-alpha local environment blocker follow-up (honest recording; no blockers resolved; app-run retry blocked; public release not ready) |
| `feature/private-alpha-local-prereq-install-notes` | Private-alpha local prerequisite install notes (developer-supplied Tor/CEF setup outside repo; public release not ready) |
| `feature/private-alpha-local-prereq-blocked-record` | Private-alpha local prerequisite blocked record (prerequisites still BLOCKED; app-run retry blocked; public release not ready) |
| `feature/private-alpha-local-prereq-local-setup-guide` | Private-alpha local prerequisite local setup guide (manual Tor/CEF configuration outside repo; public release not ready) |
| `feature/private-alpha-local-prereq-setup-status-record` | Private-alpha local prerequisite setup status record (prerequisites still BLOCKED; app-run retry blocked; public release not ready) |
| `feature/private-alpha-local-prereq-manual-action-checklist` | Private-alpha local prerequisite manual action checklist (manual Tor/CEF actions outside repo; app-run retry blocked; public release not ready) |
| `feature/private-alpha-local-prereq-action-status-record` | Private-alpha local prerequisite action status record (prerequisites still BLOCKED; app-run retry blocked; public release not ready) |
| `feature/private-alpha-local-prereq-final-blocked-summary` | Private-alpha local prerequisite final blocked summary (pause app-run work; prerequisites still BLOCKED; public release not ready) |
| `feature/private-alpha-local-prereq-recheck` | Private-alpha local prerequisite recheck (Tor/CEF PASS; env READY for retry planning; app NOT CONFIRMED; public release not ready) |
| `feature/private-alpha-app-run-retry` | Private-alpha local app-run retry (CEF dev first-window ATTEMPTED; manual Keychain prompt DENIED; app closed on its own; Tor not launched; app NOT CONFIRMED; public release not ready) |
| `feature/private-alpha-app-run-retry-keychain-failure-record` | Private-alpha app-run retry keychain failure record (macOS Keychain / Chromium Safe Storage prompt DENIED; `userCanceledErr (-128)`; app closed on its own; docs/check-only; fix deferred to `feature/cef-keychain-safe-storage-avoidance`; app NOT CONFIRMED; public release BLOCKED) |
| `feature/cef-keychain-safe-storage-avoidance` | CEF Keychain / Chromium Safe Storage avoidance scaffold (conservative `--password-store=basic` / `--use-mock-keychain` switches via `OnBeforeCommandLineProcessing`; no Keychain access requested; no secrets stored; default-deny hardening intact; app NOT CONFIRMED pending manual retry; public release BLOCKED) |
| `feature/private-alpha-app-run-retry-after-keychain-avoidance` | Private-alpha app-run retry after keychain avoidance (single sanctioned local retry; Keychain/Safe Storage prompt did not appear per log evidence; `browser_window_created: true`, `cef_message_loop_entered: true`; app stayed open for the attempt window; limited local first-window run only; app NOT CONFIRMED; public release BLOCKED) |
| `feature/private-alpha-local-first-window-confirmation` | Private-alpha local first-window confirmation status (attended clean-close confirmation PENDING; not performed in automated session; unattended `--attempt-window` exits via SIGTERM timeout so `shutdown_clean: true` needs an attended human close; app NOT CONFIRMED; public release BLOCKED) |
| `feature/private-alpha-manual-close-path-plan` | Private-alpha manual-close path plan + local-only opt-in `--attempt-window-manual-close` mode (waits for a manual window close so an attended run can record `shutdown_clean: true`; default timeout/SIGTERM path retained; no GUI automation; not in CI; app NOT CONFIRMED; public release BLOCKED) |
| `feature/private-alpha-attended-manual-close-run` | Private-alpha attended manual-close run status (attended run PENDING in automated session; superseded by summary when developer run completes; sanctioned `--attempt-window-manual-close` developer runbook; no GUI automation; public release BLOCKED) |
| `feature/private-alpha-local-first-window-confirmation-summary` | Private-alpha local first-window confirmation summary (LIMITED CONFIRMED for this developer machine: locked start page + clean manual close; Keychain prompt NOT OBSERVED; browsing/Tor/proxy/leak NOT CONFIRMED; not production ready; public release BLOCKED) |
| `feature/private-alpha-tor-launch-readiness-review` | Private-alpha Tor launch readiness review (scaffold READY FOR REVIEW / READY FOR EXPLICIT OPT-IN PLANNING; live spawn BLOCKED; Tor NOT ATTEMPTED; CEF proxy apply NOT PERFORMED; external browsing GATED; public release BLOCKED) |
| `feature/private-alpha-tor-launch-manual-opt-in-plan` | Private-alpha Tor launch manual opt-in plan (future attended launch sequence, preflight, pass/fail, evidence template; does not launch Tor; Tor NOT ATTEMPTED; public release BLOCKED) |
| `feature/private-alpha-tor-launch-manual-opt-in-attempt` | Private-alpha Tor launch manual opt-in attempt record (BLOCKED BY EXECUTION BOUNDARY; no live command; Tor NOT ATTEMPTED; CEF app NOT LAUNCHED; public release BLOCKED) |
| `feature/private-alpha-tor-launch-opt-in-gate-hardening` | Private-alpha Tor launch opt-in gate hardening (docs/check-only; consolidates explicit env gate contract; gated `#[cfg(not(test))]` spawn exists; default remains BLOCKED; Tor NOT ATTEMPTED; public release BLOCKED) |
| `feature/private-alpha-tor-launch-gated-live-attempt` | Private-alpha Tor launch gated live attempt harness (local-only `ltor-tor-manual-live-spawn` bin + `run-local-tor-demo.sh --manual-live-spawn[-plan]`; delegates only to existing gated spawn; live attempt NOT PERFORMED; default BLOCKED; CI no-spawn; CEF app NOT LAUNCHED; public release BLOCKED) |
| `feature/private-alpha-tor-launch-live-attempt-record` | Private-alpha Tor launch live attempt record (one human-attended gated `--manual-live-spawn`; minimal `tor --version` SUCCESS; Tor bootstrap NOT CONFIRMED; CEF app NOT LAUNCHED; CEF proxy apply NOT PERFORMED; public release BLOCKED) |
| `feature/private-alpha-tor-launch-minimal-success-record` | Private-alpha Tor launch minimal success record (LIMITED CONFIRMED for gated `tor --version` spawn only; Tor bootstrap NOT CONFIRMED; SOCKS readiness NOT CONFIRMED; CEF app NOT LAUNCHED; CEF proxy apply NOT PERFORMED; public release BLOCKED) |
| `feature/private-alpha-tor-bootstrap-readiness-plan` | Private-alpha Tor bootstrap readiness plan (docs/check-only; defines bootstrap evidence/gates/stop conditions; control port disabled by default; SOCKS probe deferred; Tor bootstrap NOT CONFIRMED; public release BLOCKED) |
| `feature/private-alpha-tor-daemon-lifecycle-scaffold` | Private-alpha Tor daemon lifecycle scaffold (Rust planning-only; fixed `--DataDirectory`/`--SocksPort` shape; daemon start blocked; Tor bootstrap NOT CONFIRMED; public release BLOCKED) |
| `feature/private-alpha-tor-bootstrap-manual-attempt-plan` | Private-alpha Tor bootstrap manual attempt plan (docs/check-only; gates/command/output/shutdown/pass-fail/stop criteria; attempt PLANNED / NOT PERFORMED; Tor bootstrap NOT CONFIRMED; public release BLOCKED) |
| `feature/private-alpha-tor-bootstrap-output-capture-scaffold` | Private-alpha Tor bootstrap output-capture scaffold (Rust planning + synthetic sanitizer; live capture inactive; Tor bootstrap NOT CONFIRMED; public release BLOCKED) |
| `feature/private-alpha-tor-daemon-shutdown-cleanup-scaffold` | Private-alpha Tor daemon shutdown/cleanup scaffold (Rust planning + synthetic path policy; live shutdown/cleanup inactive; Tor bootstrap NOT CONFIRMED; public release BLOCKED) |
| `feature/private-alpha-tor-bootstrap-attempt-harness-scaffold` | Private-alpha Tor bootstrap attempt harness scaffold (composes lifecycle/output/shutdown plans; live attempt blocked; Tor bootstrap NOT CONFIRMED; public release BLOCKED) |
| `feature/private-alpha-tor-bootstrap-harness-manual-run-plan` | Private-alpha Tor bootstrap harness manual run plan (docs/check-only; gates/command/evidence/pass-fail/stop criteria; run PLANNED / NOT PERFORMED; Tor bootstrap NOT CONFIRMED; public release BLOCKED) |
| `feature/private-alpha-tor-bootstrap-live-enable-scaffold` | Private-alpha Tor bootstrap live-enable scaffold (gate evaluation for future manual run; live-enable NOT EXECUTED; Tor bootstrap NOT CONFIRMED; public release BLOCKED) |
| `feature/private-alpha-tor-bootstrap-manual-run-record` | Private-alpha Tor bootstrap manual run record (docs/check-only; FAIL BLOCKED — missing live bootstrap run command; Tor bootstrap NOT CONFIRMED; public release BLOCKED) |
| `feature/private-alpha-tor-bootstrap-live-run-command-scaffold` | Private-alpha Tor bootstrap live-run command scaffold (repo-supported fixed daemon command planning; execute delegates to gated execution scaffold; CI/default runtime no-spawn; Tor bootstrap NOT CONFIRMED; public release BLOCKED) |
| `feature/private-alpha-tor-bootstrap-live-run-execution-scaffold` | Private-alpha Tor bootstrap live-run execution scaffold (gated bounded daemon start/observe/shutdown/cleanup; compiled out of tests; Tor bootstrap NOT CONFIRMED; public release BLOCKED) |
| `feature/private-alpha-tor-bootstrap-manual-run-record-2` | Private-alpha Tor bootstrap manual run record 2 (docs/check-only; one gated execute via `--manual-bootstrap-run`; result **inconclusive** / no sanitized output; Tor bootstrap NOT CONFIRMED; public release BLOCKED) |
| `feature/private-alpha-tor-bootstrap-observe-failure-record` | Private-alpha Tor bootstrap observe failure record (docs/check-only; diagnoses `inconclusive_no_output` — no PID/no sanitized lines/no markers — and defines evidence/next branch without touching CEF/proxy/browsing; Tor bootstrap NOT CONFIRMED; public release BLOCKED; repo private) |
| `feature/private-alpha-tor-bootstrap-observation-batch` | Private-alpha Tor bootstrap observation batch (runtime fix + docs; `Stdio::piped()`/`BufReader` before observation, PID/line/marker/percent/timeout surfaced sanitized/bounded, no Log args added — documented why + next-run proof; no live run; Tor bootstrap NOT CONFIRMED; public release BLOCKED; repo private; template added) |
| `feature/private-alpha-tor-bootstrap-manual-run-record-3-template` | Private-alpha Tor bootstrap manual run record 3 template (docs/check-only `TBD` fields for PID/attached/line/marker/percent/timeout/shutdown; no fake live results; no live run; Tor bootstrap NOT CONFIRMED; public release BLOCKED) |
| `feature/private-alpha-tor-bootstrap-manual-run-record-3` | Private-alpha Tor bootstrap manual run record 3 (docs/check-only; one gated execute with observation-batch fixes; result `pass_limited_bootstrap_observed` — LIMITED OBSERVED; PID/attached/line/marker/percent surfaced; SOCKS NOT PROBED; public release BLOCKED; repo private) |
| `feature/private-alpha-tor-socks-readiness-batch` | Private-alpha Tor SOCKS readiness batch (scaffold + docs; `127.0.0.1:9050` planned, no probe, no network, `bootstrap_precondition_missing` guard; synthetic tests only; prepares record template; SOCKS NOT PROBED; public release BLOCKED) |
| `feature/private-alpha-tor-socks-readiness-record-template` | Private-alpha Tor SOCKS readiness record template (docs/check-only `TBD` for SOCKS probe/local-only/network avoided/control/CEF/browsing/shutdown; no fake results; SOCKS NOT PROBED; public release BLOCKED) |
| `feature/private-alpha-tor-socks-readiness-record` | Private-alpha Tor SOCKS readiness record (docs/check-only; one gated local-only SOCKS probe after `pass_limited_bootstrap_observed`; `127.0.0.1:9050` reachable local-only, no external network, control NOT USED, CEF NOT LAUNCHED, proxy NOT PERFORMED, browsing/leak NOT RUN, GATED; result `pass_socks_ready`; public release BLOCKED) |
| `feature/rename-public-identity-to-lethe-browser` | Rename public identity to Lethe Browser (public-facing README/docs/app strings to `Lethe Browser` + tagline `Cross the river of forgetfulness...`; internal `ltor` crate/module/script/env kept; historical L.T.O.R refs kept; no runtime/behavior change; SOCKS `pass_socks_ready` preserved, CEF NOT LAUNCHED, public release BLOCKED) |
| `feature/private-alpha-cef-tor-proxy-gated-readiness-batch` | Lethe Browser Private-Alpha CEF Tor-Proxy Gated Readiness Batch (scaffold `private_alpha_cef_tor_proxy_gated_readiness_batch_scaffold` with `socks_precondition_missing`/`bootstrap_precondition_missing` guards, `127.0.0.1:9050` planned, no CEF launch/apply, no network, synthetic tests only; prepares `private-alpha-cef-tor-proxy-record-template.md`; CEF NOT PERFORMED, direct fallback DISABLED, bypass DISABLED, control NOT USED, public release BLOCKED) |
| `feature/lethe-browser-brand-assets` | Lethe Browser Figma brand assets (Direction A Fading Strata symbol + Lethe Browser lockup SVG/PNG; UI favicon/header; LetheSec/CyberHealthScore excluded; no Tor/SOCKS/CEF/proxy change; public release BLOCKED) |
| `feature/private-alpha-cef-tor-proxy-record-template` | Private-alpha CEF Tor-Proxy Record Template (docs/check-only `TBD` for CEF proxy apply/CEF launch/browsing/gated/fallback/bypass/control/SOCKS local-only/shutdown; no fake results; CEF NOT PERFORMED) |
| `feature/private-alpha-cef-tor-proxy-readiness-record` | Lethe Browser Private-Alpha CEF Tor-Proxy Readiness Record (one human-attended gated `127.0.0.1:9050` CEF proxy readiness attempt after `pass_limited_bootstrap_observed` + `pass_socks_ready`; `LTOR_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS=1`, `127.0.0.1:9050`, `CI` unset, `control_port` unset; result `pass_cef_proxy_ready` (`cef_proxy_apply_attempted:true`, `cef_proxy_configuration_applied:true`, `cef_proxy_mutation_api_called:true`, `cef_app_launched:false`, `browsing BLOCKED`, `GATED`, `fallback DISABLED`, `bypass DISABLED`, `control NOT USED`, `SOCKS local-only`); no browsing/leak, public release BLOCKED) |
| `feature/private-alpha-local-app-tor-proxy-smoke-batch` | Lethe Browser Private-Alpha Local App Tor-Proxy Smoke Batch (first smoke stage after `pass_cef_proxy_ready`; `LTOR_PRIVATE_ALPHA_LOCAL_APP_TOR_PROXY_SMOKE=1`, `127.0.0.1:9050`, `CI` unset, `control_port` unset; `run-local-cef-demo.sh --tor-proxy-smoke-plan` CI-safe / `--tor-proxy-smoke-run` gated local start page only, no external browsing/leak; scaffold `private_alpha_local_app_tor_proxy_smoke_scaffold` with `does_not_launch_or_browse`, synthetic tests only; prepares `private-alpha-local-app-tor-proxy-smoke-record-template.md`; CEF NOT LAUNCHED yet on batch, browsing/leak NOT RUN, GATED, DISABLED, control NOT USED, public release BLOCKED) |
| `feature/private-alpha-local-app-tor-proxy-smoke-record-template` | Private-alpha Local App Tor-Proxy Smoke Record Template (docs/check-only `TBD` for `cef_app_launched`/`local_start_page_loaded`/`cef_proxy_readiness_applied`/`external_navigation_attempted`/`browsing_remained_blocked`/`fallback/bypass_disabled`/`final_category` (`pass_local_app_tor_proxy_smoke` etc.); no fake live results; CEF NOT LAUNCHED yet) |
| `feature/private-alpha-local-app-tor-proxy-smoke-fix` | Fix private alpha local app Tor-proxy smoke (wired `run_tor_proxy_smoke_run` to gated CEF window launch requiring `LTOR_PRIVATE_ALPHA_LOCAL_APP_TOR_PROXY_SMOKE=1` + `LTOR_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS=1` + `LTOR_PRIVATE_ALPHA_MANUAL_VALIDATION_ACKNOWLEDGED=1` + `LTOR_CEF_ATTEMPT_FIRST_WINDOW=1` + `127.0.0.1:9050` + `CI`/`control_port` unset + `bootstrap`/`socks`/`cef_proxy` preconditions; delegates to `run_attempt_window` with `LTOR_CEF_ROOT` + generated `ltor-start-page.html`; `inconclusive_app_not_launched` → `pass_local_app_tor_proxy_smoke`) |
| `feature/private-alpha-local-app-tor-proxy-smoke-record` | Lethe Browser Private-Alpha Local App Tor-Proxy Smoke Record (one human-attended gated `LTOR_PRIVATE_ALPHA_LOCAL_APP_TOR_PROXY_SMOKE=1` + `LTOR_CEF_ATTEMPT_FIRST_WINDOW=1` + `LTOR_CEF_ROOT` + `127.0.0.1:9050`; result `pass_local_app_tor_proxy_smoke` (`cef_app_launched:true`, `local_start_page_loaded:true`, `cef_proxy_readiness_applied:true`, `external_navigation_attempted:false`, `browsing BLOCKED`, `GATED`, `fallback DISABLED`, `bypass DISABLED`, `control NOT USED`, `SOCKS local-only`); no browsing/leak, public release BLOCKED) |
| `feature/private-alpha-standalone-packaging-warning-batch` | Lethe Browser Private-Alpha Standalone Packaging Warning Batch (warning `private-alpha prototype, local testing only, not production-ready, does not guarantee anonymity, not leak-proof, not for high-risk, external browsing/leak NOT RUN, public release BLOCKED, downloadable BLOCKED until RC + audit`; no artifact, no signing/notarization, no GitHub release, no public visibility, no `osascript`/AppleScript/Accessibility/Keychain/CyberHealthScore, `GATED`/`DISABLED`/`BLOCKED`/`private`; checklist `private-alpha-packaging-checklist.md` + template `private-alpha-release-notes-template.md`) |
| `feature/private-alpha-local-release-candidate-build-batch` | Lethe Browser Private-Alpha Local RC Build Batch (local unsigned/unnotarized RC plan + check script + optional `build-private-alpha-local-rc.sh`; output `build/private-alpha-release-candidate/` gitignored; record template; no artifact committed; no sign/notarize/upload/GitHub release; `PREPARED`; public release BLOCKED until release safety audit) |
| `feature/private-alpha-release-safety-audit-batch` | Lethe Browser Private-Alpha Release Safety Audit Batch (audits release path; safety gate + artifact boundaries checks; no artifact committed; no sign/notarize/upload/GitHub release; `PREPARED`; public/downloadable release BLOCKED; repo private) |
| `feature/private-alpha-local-release-candidate-build-record` | Lethe Browser Private-Alpha Local RC Build Record (maintainer-local unsigned RC artifact `local_rc_build_created_blocked`; artifact gitignored/not committed; release safety audit PREPARED; final release branding pending; public/downloadable release BLOCKED; repo private) |
| `feature/lethe-browser-release-branding-final-pass` | Lethe Browser Release Branding Final Pass (app identity/icon/release wording audit; LetheSec/CyberHealthScore excluded; no overclaims; `PREPARED`; final release readiness pending; public/downloadable release BLOCKED; repo private) |
| `feature/open-source-public-release-readiness-final-pass` | Lethe Browser Open-Source/Public-Release Readiness Final Pass (final checklist/guardrails; `PREPARED`; repo private; public/downloadable BLOCKED until explicit human action; no GitHub release/upload/sign/notarize) |
| `feature/private-alpha-github-release-draft-checklist` | Lethe Browser Private-Alpha GitHub Release Draft Checklist (draft checklist/body/artifact instructions/approval gates; `PREPARED`; no release/upload; repo private) |
| `feature/repo-public-visibility-preflight` | Lethe Browser Repo-Public Visibility Preflight (visibility preflight checklist/source-artifact safety review; `PREPARED`; no visibility change; no release/upload; repo private; public/downloadable BLOCKED) |
| `feature/private-alpha-morning-release-readiness-review` | Lethe Browser Private-Alpha Morning Release Readiness Review (full chain review; private testing plan; decision matrix; `PREPARED`; default continue private testing; no release/upload; repo private) |
| `feature/alpha-hardening-checklist` | This final alpha hardening checklist and checker |

When this branch merges, the **current serious-alpha docs/scaffold roadmap is complete**. That is **not** the same as a production browser release or a proven serious-alpha runtime product.

## Existing Runtime Scaffolds

The following runtime scaffolds exist today (policy/planning/placeholder unless proven locally):

| Area | Reference |
|------|-----------|
| Runtime integration report/scaffold | `docs/runtime-integration.md`, `./scripts/run-local-runtime-integration.sh` |
| CEF start-page/window path | `scripts/run-local-cef-demo.sh`, local CEF first-window attempt |
| Tor readiness/proxy settings scaffold | `scripts/run-local-tor-demo.sh`, CEF Tor proxy adapter (`--proxy-check`) |
| CEF navigation gate | `CefNavigationGateAdapter`, `--navigation-check` |
| CEF download gate | `CefDownloadGateAdapter`, `--download-check` |
| CEF permission gate | `CefPermissionGateAdapter`, `--permission-check` |
| CEF protocol gate | `CefProtocolGateAdapter`, `--protocol-check` |
| Storage isolation scaffold | `StorageIsolationAdapter`, `scripts/run-local-storage-demo.sh` |
| Fingerprint runtime preferences scaffold | `FingerprintRuntimePreferencesAdapter`, `scripts/run-local-fingerprint-demo.sh` |
| New Identity cleanup behavior | Session wipe foundation; **best-effort cleanup** planning only |
| Runtime leak validation adapter/plan | `docs/runtime-leak-validation.md`, `scripts/run-runtime-leak-validation.sh` |

CEF enforcement remains scaffolded/incomplete unless validated on a developer machine with a local CEF SDK.

## Documentation and Governance Coverage

| Document | Role |
|----------|------|
| [README.md](../README.md) | Project overview and validation entry points |
| [docs/runtime-integration.md](runtime-integration.md) | Cross-component runtime integration report |
| [docs/runtime-leak-validation.md](runtime-leak-validation.md) | Manual runtime leak validation plan |
| [docs/security-threat-model-alpha.md](security-threat-model-alpha.md) | Alpha threat model and claim boundaries |
| [docs/prototype-release-prep.md](prototype-release-prep.md) | Prototype release prep and safe release wording |
| [docs/macos-packaging-scaffold.md](macos-packaging-scaffold.md) | Unsigned macOS packaging scaffold only |
| [docs/open-source-governance.md](open-source-governance.md) | Governance overview and safe wording policy |
| [CONTRIBUTING.md](../CONTRIBUTING.md) | Contribution workflow and repository boundaries |
| [CODE_OF_CONDUCT.md](../CODE_OF_CONDUCT.md) | Collaboration conduct expectations |
| [SECURITY.md](../SECURITY.md) | Responsible disclosure guidance |

## CI-Safe Validation Checklist

Run these in normal CI and before merging docs/scaffold changes:

- [ ] `cargo fmt --all --check`
- [ ] `cargo test --workspace`
- [ ] `./scripts/ltor-prototype.sh check`
- [ ] `./scripts/check-security-threat-model.sh`
- [ ] `./scripts/check-prototype-release-prep.sh`
- [ ] `./scripts/check-macos-packaging-scaffold.sh`
- [ ] `./scripts/check-open-source-governance.sh`
- [ ] `./scripts/run-runtime-leak-validation.sh --check-only`
- [ ] `./scripts/check-alpha-hardening-checklist.sh`

These checks are **CI-safe** — they do not require CEF SDK, Tor runtime, macOS packaging tools, signing identities, notarization credentials, or live external network calls.

## Manual Runtime Validation Checklist

The following are **manual/local next-phase tasks**. They are **not** normal CI tasks and require explicit local CEF SDK and Tor setup:

- [ ] Install/configure local CEF SDK (see `docs/cef-local-build.md`, `apps/desktop/cef/README.md`)
- [ ] Install/configure local Tor (system or local binary path)
- [ ] Verify local CEF window/start page path (`run-local-cef-demo.sh` with SDK)
- [ ] Verify Tor readiness/proxy path (`run-local-tor-demo.sh`, CEF `--proxy-check`)
- [ ] Run manual leak validation per `docs/runtime-leak-validation.md`
- [ ] Check DNS/host resolver behavior (manual observation; record results)
- [ ] Check clearnet fallback behavior (manual observation; record results)
- [ ] Check WebRTC exposure behavior (manual observation; record results)
- [ ] Check navigation/download/permission/protocol gates at runtime
- [ ] Check storage/cookie cleanup behavior (**best-effort cleanup** only)
- [ ] Check New Identity cleanup behavior (**best-effort cleanup** only)
- [ ] Record limitations and failures honestly (issues, notes, or validation log)

**Manual validation required** — passing CI-safe checks does not prove anonymity or leak-free behavior.

## Packaging Readiness Checklist

Packaging for this roadmap phase is **scaffold only**:

- [x] macOS packaging scaffold exists (`docs/macos-packaging-scaffold.md`)
- [x] Generated scaffold output is gitignored (`build/macos-scaffold/`)
- [x] No generated build artifacts are committed
- [ ] No signed app (not in scope for this phase)
- [ ] No notarized app (not in scope for this phase)
- [ ] No DMG release (not in scope for this phase)
- [ ] No Windows installer (not in scope for this phase)
- [ ] No Linux package (not in scope for this phase)
- [ ] No App Store-ready claim (not App Store ready)
- [ ] Local packaging comes **after** runtime validation

Local unsigned macOS scaffold generation: `./scripts/package-macos-scaffold.sh` (developer machine only; not CI default).

## Security and Privacy Claim Boundaries

L.T.O.R documentation and UI must preserve these boundaries:

- does not guarantee anonymity
- does not claim leak-free behavior
- does not claim fingerprint-proofing
- does not provide secure deletion
- does not claim to be untraceable
- is not production ready
- is not intended for high-risk browsing
- is not audited
- is not formally verified
- does not include signed or notarized release artifacts

**Approved safe wording** includes: experimental prototype, Tor-first privacy browser prototype, reduces traceability, reduces accidental clearnet exposure, reduces fingerprinting surface, best-effort cleanup, manual validation required, CI-safe checks, responsible disclosure.

**Rejected standalone claims** (do not use these phrases as positive product claims):

- untraceable
- guaranteed anonymous
- leak-free
- fingerprint-proof
- secure deletion
- production ready
- battle-tested
- military-grade
- audited
- formally verified
- signed release
- notarized release
- App Store ready

## Known Limitations

- CEF enforcement remains scaffolded/incomplete unless proven locally with a real CEF SDK.
- Tor runtime is not bundled; developers install Tor separately.
- CEF SDK is not bundled; developers install the SDK locally.
- Normal CI does not perform live network leak tests.
- **Manual runtime validation is required** for privacy/leak behavior.
- Storage cleanup is **best-effort cleanup** — not secure deletion.
- Fingerprinting protections **reduce fingerprinting surface** but do not prove fingerprint-proofing.
- Local OS compromise, malware, and global passive adversaries are out of scope.
- High-risk browsing is out of scope — not intended for high-risk browsing.
- Packaging is scaffolded, not a release package — no signed/notarized/DMG artifacts.

## Exit Criteria for This Roadmap Phase

This docs/scaffold roadmap phase is **done** when:

- [x] All listed governance, threat-model, leak-validation, release-prep, packaging, and governance docs exist
- [x] All listed CI-safe checkers exist
- [x] All checkers are wired into `./scripts/ltor-prototype.sh check`
- [x] Safe wording boundaries are present in docs and validated by checkers
- [x] Known limitations are documented
- [x] No vendored CEF SDK, no vendored Tor binaries, no secrets, no release artifacts in the repository
- [x] Validation commands pass or failures are clearly documented
- [x] Next phase is identified as **local alpha runtime validation** (`feature/local-alpha-runtime-validation`)

## Recommended Next Phase

**Recommended next branch:** `feature/local-alpha-runtime-validation` (see `docs/local-alpha-runtime-validation.md`)

This branch should come **before** `feature/local-macos-alpha-package`. Runtime behavior must be exercised locally before packaging an unsigned macOS build.

**Safe local validation sequence:**

1. Install/configure local CEF SDK
2. Install/configure local Tor
3. Run local CEF window/start page path
4. Run Tor readiness/proxy path
5. Run manual leak validation per `docs/runtime-leak-validation.md`
6. Fix real runtime issues found during manual validation
7. Then package local unsigned macOS build with local CEF launcher path (`feature/local-cef-app-launcher-package` — see `docs/local-macos-alpha-package.md`)
8. Add brand icon assets for README/docs/package (`feature/brand-icon-assets` — see `assets/brand/README.md`)
9. Stage private alpha release artifacts (`feature/private-alpha-release-artifact` — see `docs/private-alpha-artifact-build.md`)
10. Record manual bundled CEF private-alpha validation using `docs/templates/private-alpha-validation-report.md`
11. Prepare v0.1.1 private alpha release docs/templates (`feature/v0.1.1-private-alpha-release-prep` — see `docs/private-alpha-release-prep.md`)
12. Plan Tor runtime supervision (`feature/tor-runtime-supervision-plan` — see `docs/tor-runtime-supervision-plan.md`; Tor not launched in normal CI)
13. Add passive Tor binary/config detection (`feature/tor-binary-detection-scaffold` — no spawn, no network, browsing remains locked)
14. Add Tor bootstrap readiness scaffold (`feature/tor-bootstrap-readiness-scaffold` — no control port connection, bootstrap not verified, browsing remains locked)
15. Add CEF Tor proxy settings scaffold (`feature/cef-tor-proxy-settings-scaffold` — `CefTorProxySettingsScaffold`; planned SOCKS5 flags only; `cef_tor_proxy_live_apply_enabled: false`; not applied to command line; Tor not launched)
15b. Add Tor-readiness gated runtime scaffold (`feature/tor-readiness-gated-runtime-scaffold` — `CefTorReadinessGateScaffold`; CEF proxy apply and external browsing blocked until Tor readiness; no network validation)
15c. Add opt-in local Tor launch scaffold (`feature/tor-runtime-opt-in-local-launch-scaffold` — `CefTorOptInLaunchScaffold`; local Tor launch blocked by default; no bundled Tor binary)
16. Add CEF navigation/policy hooks scaffold (`feature/cef-navigation-policy-hooks` — locked scaffold; external browsing disabled)
17. Add CEF download permission policy scaffold (`feature/cef-download-permission-policy` — default-deny; no save dialog)
18. Add CEF popup/new-window policy scaffold (`feature/cef-popup-window-policy` — default-deny; no secondary windows)
19. Add CEF JavaScript dialog policy scaffold (`feature/cef-javascript-dialog-policy` — default auto-dismiss; no native modal UI)
20. Add CEF context menu policy scaffold (`feature/cef-context-menu-policy` — default suppress; no native context menus)
21. Add CEF DevTools/inspection policy scaffold (`feature/cef-devtools-policy` — default deny; no remote debugging ports)
22. Add CEF clipboard policy scaffold (`feature/cef-clipboard-policy` — default deny; no native clipboard prompts)
23. Add CEF file dialog policy scaffold (`feature/cef-file-dialog-policy` — default deny; no native file chooser/save/upload prompts)
24. Add CEF permission request policy scaffold (`feature/cef-permission-request-policy` — default deny; no native permission prompts)
25. Add CEF media device policy scaffold (`feature/cef-media-device-policy` — default deny; no camera/mic/screen prompts; no macOS privacy permissions)
26. Add CEF printing policy scaffold (`feature/cef-printing-policy` — default deny; no print dialog/preview/print-to-PDF; no system printer access)
27. Add CEF SSL/certificate policy scaffold (`feature/cef-ssl-certificate-policy-scaffold` — default fail-closed; no certificate bypass; no Keychain/trust-store automation)
28. Add CEF request/resource policy scaffold (`feature/cef-request-resource-policy-scaffold` — default deny; no external resource loading; no resource fetching)
29. Add CEF cookie policy scaffold (`feature/cef-cookie-policy-scaffold` — default deny; no cookie reads/writes/persistence; no cookie manager access/enumeration/import/export)
30. Add CEF cache/storage policy scaffold (`feature/cef-cache-storage-policy-scaffold` — default deny; no persistent disk cache/localStorage/IndexedDB; no storage allowlists or persistence paths)
31. Add CEF service-worker policy scaffold (`feature/cef-service-worker-policy-scaffold` — default deny; no service-worker registration/fetch interception/background sync/push notifications)
32. Add CEF extension policy scaffold (`feature/cef-extension-policy-scaffold` — default deny; no extension loading/install/permissions/content scripts/native messaging)
17. Then consider private/test GitHub release as manual pre-release `v0.1.1-private-alpha` / `L.T.O.R v0.1.1 Private Alpha` with clear experimental warnings (not a signed release; upload via GitHub UI only)

## Future Hardening Work

The following may follow in later branches — **none are complete today**:

- Deeper CEF enforcement implementation (live callbacks, not dry-run only)
- Proxy verification automation (local/opt-in; not normal CI network tests)
- Real local runtime leak testing with recorded results
- macOS unsigned local package with CEF launcher path and brand icons (after runtime validation — see `docs/local-macos-alpha-package.md`, `assets/brand/README.md`)
- Later signing/notarization research (not signed; not notarized today)
- Linux package research (no Linux package today)
- Windows portable package research (no Windows installer today)
- Issue tracker cleanup and contributor onboarding polish
- Tor runtime supervision planning (`feature/tor-runtime-supervision-plan` — see `docs/tor-runtime-supervision-plan.md`)
- Passive Tor binary/config detection (`feature/tor-binary-detection-scaffold` — see `docs/tor-runtime-supervision-plan.md`)
- Tor bootstrap readiness scaffold (`feature/tor-bootstrap-readiness-scaffold` — see `docs/tor-runtime-supervision-plan.md`)
- CEF Tor proxy settings scaffold (`feature/cef-tor-proxy-settings-scaffold` — `CefTorProxySettingsScaffold`; see `docs/tor-proxy-settings.md`; Tor not launched; not live-applied)
- Tor-readiness gated runtime scaffold (`feature/tor-readiness-gated-runtime-scaffold` — `CefTorReadinessGateScaffold`; see `docs/tor-proxy-settings.md`; CEF proxy apply blocked until Tor ready; no network validation)
- Opt-in local Tor launch scaffold (`feature/tor-runtime-opt-in-local-launch-scaffold` — `CefTorOptInLaunchScaffold`; see `docs/tor-runtime.md`; blocked by default; no bundled Tor binary)
- CEF navigation/policy hooks scaffold (`feature/cef-navigation-policy-hooks` — see `docs/cef-enforcement-plan.md`)
- CEF download permission policy scaffold (`feature/cef-download-permission-policy` — default-deny; see `docs/cef-enforcement-plan.md`)
- CEF popup/new-window policy scaffold (`feature/cef-popup-window-policy` — default-deny; see `docs/cef-enforcement-plan.md`)
- CEF JavaScript dialog policy scaffold (`feature/cef-javascript-dialog-policy` — default auto-dismiss; see `docs/cef-enforcement-plan.md`)
- CEF context menu policy scaffold (`feature/cef-context-menu-policy` — default suppress; see `docs/cef-enforcement-plan.md`)
- CEF DevTools/inspection policy scaffold (`feature/cef-devtools-policy` — default deny; see `docs/cef-enforcement-plan.md`)
- CEF clipboard policy scaffold (`feature/cef-clipboard-policy` — default deny; see `docs/cef-enforcement-plan.md`)
- CEF file dialog policy scaffold (`feature/cef-file-dialog-policy` — default deny; see `docs/cef-enforcement-plan.md`)
- CEF permission request policy scaffold (`feature/cef-permission-request-policy` — default deny; see `docs/cef-enforcement-plan.md`)
- CEF media device policy scaffold (`feature/cef-media-device-policy` — default deny; see `docs/cef-enforcement-plan.md`)
- CEF printing policy scaffold (`feature/cef-printing-policy` — default deny; see `docs/cef-enforcement-plan.md`)
- CEF SSL/certificate policy scaffold (`feature/cef-ssl-certificate-policy-scaffold` — default fail-closed; see `docs/cef-enforcement-plan.md`)
- CEF request/resource policy scaffold (`feature/cef-request-resource-policy-scaffold` — default deny; see `docs/cef-enforcement-plan.md`)

See also: `docs/prototype-roadmap.md`, `docs/open-source-governance.md`, `docs/local-alpha-runtime-validation.md`, `docs/local-macos-alpha-package.md`, `assets/brand/README.md`, `docs/private-alpha-release-prep.md`, `docs/private-alpha-artifact-build.md`.

Path A v0.1.1 private-alpha validated app: `docs/v0.1.1-path-a-release-upload-preflight.md` (`PREPARED`, `9d73902d801759568e60c9ae02e0104915854543b86bfda17f4bde5dc7c746fd`, no upload/GitHub Release yet, no signing/notarization, external leak tests NOT RUN, final human approval required).

Path B controlled leak/release validation required before upload decision: `docs/v0.1.1-path-b-controlled-leak-and-release-validation.md` (`PREPARED`, `path_b_v0_1_1_controlled_leak_tests_not_run`, no upload/GitHub Release yet, external leak tests NOT RUN, Path C signing optional later).

> **Superseded artifact note:** Previous validated Path A artifact `a7067bdb83c15c8d0c6e04f4be453f1cb2fe32c85023e97ef4db0f7041736690` superseded by `9d73902d801759568e60c9ae02e0104915854543b86bfda17f4bde5dc7c746fd` (status recovery fix, see `docs/v0.1.1-path-b-status-recovery-blocker.md: FIXED`) — do not upload `a7067bdb83c15c8d0c6e04f4be453f1cb2fe32c85023e97ef4db0f7041736690` as final release candidate. Current Path B candidate is `9d73902d801759568e60c9ae02e0104915854543b86bfda17f4bde5dc7c746fd`.

> **Release remains blocked until manual leak-test record is completed/reviewed, unless maintainer explicitly chooses a private-alpha upload with “leak tests not run” warning. No ad-blocking claim. No VPN integration.**

> **Update (2026-09-01):** Manual leak sanity for `9d73902d801759568e60c9ae02e0104915854543b86bfda17f4bde5dc7c746fd` completed — Tor identity/IP/DNS/WebRTC PASS (limited, no obvious local IP/DNS/WebRTC leak, redacted), fail-closed INCONCLUSIVE, final category `path_b_v0_1_1_manual_leak_sanity_completed_no_obvious_local_ip_dns_webrtc_leak_observed_fail_closed_inconclusive` — Limited manual leak sanity checks did not show an obvious local IP, DNS, or WebRTC leak, but this does not guarantee anonymity or leak-proof browsing. Fail-closed behaviour was not manually forced in this run and remains inconclusive.

> **Update (post-upload verification, 2026-09-01):** GitHub Release upload completed/replaced old June release assets (`LETOR-...`, `CHECKSUMS.txt` etc.) — uploaded asset `Lethe-Browser-v0.1.1-private-alpha-macos-unsigned.zip` SHA `9d73902d801759568e60c9ae02e0104915854543b86bfda17f4bde5dc7c746fd` verified (manifest `09476f73b7cbbbabbd32e701ff6bc0180dcb3dd5eaa21054b78ada71df785000`), old `a7067b...`/`85cc46fc...` superseded, release notes consistency fixed (limited manual leak sanity completed: Tor identity/IP/DNS/WebRTC PASS, no obvious leak, redacted; fail-closed remains INCONCLUSIVE), private alpha limitation remains (visible local file path `file:///.../ltor-start-page.html`).

> **v0.1.2 readiness:** See `docs/v0.1.2-private-alpha-readiness-batch.md` (`PREPARED`, no upload/release/visibility/signing, `lethe://home` plan, fail-closed plan, tester handoff `9d739...`, Apple signing readiness planning only, no credentials) — current v0.1.1 release artifact SHA remains `9d73902d801759568e60c9ae02e0104915854543b86bfda17f4bde5dc7c746fd`, v0.1.1 remains private alpha, no new release in this branch.
