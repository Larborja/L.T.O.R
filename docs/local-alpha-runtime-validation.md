# L.T.O.R Local Alpha Runtime Validation

L.T.O.R is a **Tor-first experimental privacy browser prototype**. This document describes how developers validate runtime behavior on **local machines** with developer-installed CEF SDK and Tor. This is **local/manual validation**, **not normal CI**.

**What this phase is:** a structured workflow to exercise existing CEF/Tor/demo paths, record pass/fail/not-run results, and document failures honestly.

**What this phase is not:** proof of anonymity. It does not claim leak-free behavior. It does not claim fingerprint-proofing. It does not provide secure deletion. It is not production ready.

**Claim boundaries:** Passing local validation **does not guarantee anonymity**. It **does not prove leak-free behavior**. It **does not prove fingerprint-proofing**. Storage cleanup remains **best-effort cleanup**. The browser is **not production ready** and is **not intended for high-risk browsing**.

Normal CI remains **static/dry-run only** — no CEF SDK, Tor runtime, **Tor not launched**, live DNS checks, live external network calls, or browser runtime execution in default checks.

Validated by `./scripts/check-local-alpha-runtime-validation.sh` (CI-safe).  
Run locally via `./scripts/run-local-alpha-runtime-validation.sh` (default: `--check-only`).

See also [private-alpha-usage.md](private-alpha-usage.md) for consolidated private-alpha usage guidance (doc-check only; not a public release).

See [private-alpha-release-readiness-review.md](private-alpha-release-readiness-review.md) for the private-alpha release-readiness review checkpoint (doc-check only; public release not ready by default).

See [private-alpha-distribution-blockers.md](private-alpha-distribution-blockers.md) for the private-alpha distribution blockers checklist (doc-check only; public release blocked).

See [private-alpha-local-release-candidate-build-batch.md](private-alpha-local-release-candidate-build-batch.md) for the local private-alpha RC build batch (doc/check-only; `PREPARED`; Tor bootstrap LIMITED OBSERVED `pass_limited_bootstrap_observed`, SOCKS `pass_socks_ready`, CEF proxy `pass_cef_proxy_ready`, local app smoke `pass_local_app_tor_proxy_smoke`, packaging warnings PREPARED; local RC template; no artifact committed; public release BLOCKED until release safety audit; repo private).

See [private-alpha-local-release-candidate-build-record.md](private-alpha-local-release-candidate-build-record.md) for the local private-alpha RC build record (maintainer-local unsigned RC artifact `local_rc_build_created_blocked`; artifact local-only/gitignored/not committed/not uploaded/not GitHub release; release safety audit PREPARED; final release branding pending; external browsing/leak NOT RUN; public/downloadable release BLOCKED; repo private).

See [private-alpha-release-safety-audit-batch.md](private-alpha-release-safety-audit-batch.md) for the private-alpha release safety audit batch (doc/check-only; `PREPARED`; release path safety gates verified; artifact boundaries checked; no artifact committed; no signing/notarization/GitHub release/upload; external browsing/leak NOT RUN; public release BLOCKED; downloadable BLOCKED; repo private).

See [lethe-browser-release-branding-final-pass.md](lethe-browser-release-branding-final-pass.md) for the Lethe Browser release branding final pass (doc/check-only; `PREPARED`; app identity/icon/release wording; LetheSec/CyberHealthScore excluded; local RC artifact not committed; external browsing/leak NOT RUN; public/downloadable release BLOCKED; repo private).

See [open-source-public-release-readiness-final-pass.md](open-source-public-release-readiness-final-pass.md) for the open-source/public-release readiness final pass (doc/check-only; `PREPARED`; repo private; public/downloadable BLOCKED until explicit human action; no GitHub release/upload/sign/notarize; local RC artifact gitignored/not committed).

See [private-alpha-github-release-draft-checklist.md](private-alpha-github-release-draft-checklist.md) for the private-alpha GitHub release draft checklist (doc/check-only; `PREPARED`; no GitHub release/upload; repo private; public/downloadable BLOCKED until explicit human action).

See [repo-public-visibility-preflight.md](repo-public-visibility-preflight.md) for the repo-public visibility preflight (doc/check-only; `PREPARED`; no visibility change; no GitHub release/upload; repo private; public/downloadable BLOCKED until explicit human action; external browsing/leak NOT RUN).

See [v0.1.1-path-a-release-upload-preflight.md](v0.1.1-path-a-release-upload-preflight.md) for Path A v0.1.1 release-upload preflight (`PREPARED`, validated private-alpha app `9d73902d801759568e60c9ae02e0104915854543b86bfda17f4bde5dc7c746fd`, no upload/GitHub Release yet, no signing/notarization, external leak tests NOT RUN, final human approval required).

See [v0.1.1-path-b-controlled-leak-and-release-validation.md](v0.1.1-path-b-controlled-leak-and-release-validation.md) for Path B controlled leak/release validation (`PREPARED`, `path_b_v0_1_1_controlled_leak_tests_not_run`, manual tests NOT RUN by default, no upload/GitHub Release yet, Path C signing optional later, release remains blocked until human review).

See [private-alpha-morning-release-readiness-review.md](private-alpha-morning-release-readiness-review.md) for the morning release readiness review (doc/check-only; `PREPARED`; default continue private testing; no GitHub release/upload; repo private; public/downloadable BLOCKED until explicit human action; external browsing/leak NOT RUN).

See [private-alpha-final-review-notes.md](private-alpha-final-review-notes.md) for final private-alpha review notes before local package/runbook validation (doc-check only; ready for local runbook planning; public release not ready).

See [private-alpha-local-package-runbook.md](private-alpha-local-package-runbook.md) for the practical local private-alpha package validation runbook (doc-check only; manual validation required; public release not ready).

See [private-alpha-local-package-validation-results.md](private-alpha-local-package-validation-results.md) for the local package validation-results scaffold (doc-check only; results default NOT RUN; public release not ready).

See [private-alpha-local-package-first-run-notes.md](private-alpha-local-package-first-run-notes.md) for the local package first-run notes scaffold (doc-check only; first run default NOT RUN; public release not ready).

See [private-alpha-local-app-confirmation.md](private-alpha-local-app-confirmation.md) for the local app confirmation checkpoint (doc-check only; default NOT CONFIRMED; public release not ready).

See [private-alpha-manual-run-attempt.md](private-alpha-manual-run-attempt.md) for the manual run attempt checkpoint (doc-check only; run default NOT RUN; public release not ready).

See [private-alpha-manual-run-results.md](private-alpha-manual-run-results.md) for honest manual run results (app NOT CONFIRMED; public release not ready).

See [private-alpha-local-env-setup-guide.md](private-alpha-local-env-setup-guide.md) for the local environment setup guide (doc-check only; setup default NOT RUN/PENDING; public release not ready).

See [private-alpha-local-env-validation-results.md](private-alpha-local-env-validation-results.md) for honest local environment validation results (Tor/CEF BLOCKED; app NOT CONFIRMED; public release not ready).

See [private-alpha-local-cef-env-wire-up.md](private-alpha-local-cef-env-wire-up.md) for local CEF environment wire-up (doc-check only; `LTOR_CEF_ROOT` default BLOCKED; public release not ready).

See [private-alpha-local-tor-env-wire-up.md](private-alpha-local-tor-env-wire-up.md) for local Tor environment wire-up (doc-check only; `tor`/`LTOR_TOR_BINARY` default BLOCKED; public release not ready).

See [private-alpha-local-env-recheck.md](private-alpha-local-env-recheck.md) for combined local environment recheck (honest recording; Tor/CEF BLOCKED; env NOT READY; app NOT CONFIRMED; public release not ready).

See [private-alpha-local-env-blocker-resolution-plan.md](private-alpha-local-env-blocker-resolution-plan.md) for local environment blocker-resolution plan (ordered CEF/Tor prerequisite resolution; public release not ready).

See [private-alpha-local-env-blocker-follow-up.md](private-alpha-local-env-blocker-follow-up.md) for local environment blocker follow-up (no blockers resolved; app-run retry blocked; public release not ready).

See [private-alpha-local-prereq-install-notes.md](private-alpha-local-prereq-install-notes.md) for local prerequisite install notes (developer-supplied Tor/CEF setup outside repo; public release not ready). See [private-alpha-local-prereq-blocked-record.md](private-alpha-local-prereq-blocked-record.md) for prerequisite blocked record (prerequisites still BLOCKED; app-run retry blocked). See [private-alpha-local-prereq-local-setup-guide.md](private-alpha-local-prereq-local-setup-guide.md) for local prerequisite setup guide. See [private-alpha-local-prereq-setup-status-record.md](private-alpha-local-prereq-setup-status-record.md) for prerequisite setup status record. See [private-alpha-local-prereq-manual-action-checklist.md](private-alpha-local-prereq-manual-action-checklist.md) for prerequisite manual action checklist (doc-check only; manual Tor/CEF actions outside repo; public release not ready). See [private-alpha-local-prereq-action-status-record.md](private-alpha-local-prereq-action-status-record.md) for prerequisite action status record (prerequisites still BLOCKED; app-run retry blocked). See [private-alpha-local-prereq-final-blocked-summary.md](private-alpha-local-prereq-final-blocked-summary.md) for prerequisite final blocked summary (pause app-run work; prerequisites still BLOCKED). See [private-alpha-local-prereq-recheck.md](private-alpha-local-prereq-recheck.md) for prerequisite recheck (Tor/CEF PASS; app NOT CONFIRMED; public release not ready). See [private-alpha-local-app-run-retry.md](private-alpha-local-app-run-retry.md) for the app-run retry record (app run ATTEMPTED; Keychain prompt DENIED; app closed on its own; app NOT CONFIRMED; public release not ready).

## Purpose

After the serious-alpha docs/scaffold roadmap (`docs/alpha-hardening-checklist.md`), developers need a concrete **local alpha runtime validation** workflow to:

- Confirm local prerequisites (CEF SDK, Tor) without vendoring binaries.
- Run existing CEF/Tor/demo/integration scripts where available.
- Follow the manual runtime leak validation plan.
- Record results using `docs/templates/local-alpha-runtime-validation-results.md`.
- Handle failures without overclaiming protection.

This phase prepares for `feature/local-macos-alpha-package` — packaging only after local runtime validation.

## What This Phase Proves and Does Not Prove

| May help demonstrate (locally) | Does not prove |
|--------------------------------|----------------|
| CEF SDK layout and demo scaffold run | Does not claim to be untraceable |
| Tor readiness wiring and proxy settings intent | Does not claim leak-free behavior |
| Gate dry-runs and placeholder enforcement | Does not claim fingerprint-proofing |
| Storage/fingerprint preference scaffolds | Does not provide secure deletion |
| Manual observation of DNS/WebRTC/proxy behavior | Not production ready |
| Recorded pass/fail/not-run checklist | High-risk browsing safety |

**Manual validation required.** Local results are developer observations on a specific machine — not audited or formally verified.

## Local Prerequisites

Developers performing full validation need:

| Prerequisite | Expectation |
|--------------|-------------|
| **Local CEF SDK** | Installed **outside the repo** or configured via `LTOR_CEF_ROOT` / `third_party_local/cef/` convention — see `apps/desktop/cef/README.md`, `docs/cef-local-build.md` |
| **Local Tor** | Installed **outside the repo** or available on `PATH` — see `docs/tor-runtime.md` |
| **No vendored CEF SDK** | CEF binaries are never committed to this repository |
| **No vendored Tor binaries** | Tor is never committed to this repository |
| **Local developer machine only** | Validation runs on your machine; not CI |
| **No secrets/tokens required** | Do not commit credentials, signing keys, or Tor control passwords |

Missing CEF or Tor on a machine is **not a normal CI failure**. CI-safe modes skip live runtime steps.

## CI-Safe Checks

These run without CEF, Tor, network, or signing:

- `./scripts/check-local-alpha-runtime-validation.sh`
- `./scripts/ltor-prototype.sh local-alpha-check`
- `./scripts/ltor-prototype.sh check`

Default runner mode: `./scripts/run-local-alpha-runtime-validation.sh --check-only`

## Manual Runtime Validation Flow

Perform on a machine with local CEF and Tor when exercising runtime behavior:

1. **Check local dependency presence** — `./scripts/run-local-alpha-runtime-validation.sh --detect`
2. **Run local CEF demo/status path** if available — `scripts/run-local-cef-demo.sh` (`--check-only`, `--prepare-start-page`, `--proxy-check`, `--run` with SDK)
3. **Run local Tor readiness path** if available — `scripts/run-local-tor-demo.sh` (`--check-only`, `--readiness`)
4. **Run runtime integration report** — `./scripts/run-local-runtime-integration.sh --summary`
5. **Run runtime leak validation manual plan** — `./scripts/run-runtime-leak-validation.sh --manual-plan`
6. **Record pass/fail/not-run** for each category in the results template
7. **Document local environment and limitations** — OS, commit, SDK/Tor paths, failures observed

Optional opt-in live orchestration: `./scripts/run-local-alpha-runtime-validation.sh --run-local` (writes summary under `build/local-alpha-validation/`; gitignored).

## CEF Runtime Validation

Reference docs and scripts:

- `apps/desktop/cef/README.md` — local CEF SDK convention
- `docs/local-demo.md` — prototype launcher and CEF demo commands
- `docs/runtime-integration.md` — cross-component integration summary
- `docs/cef-local-build.md` — SDK layout and build flags

Suggested local steps:

```sh
./scripts/run-local-cef-demo.sh --check-only          # CI-safe scaffold check
./scripts/run-local-cef-demo.sh --prepare-start-page  # generate Tor-gated start page HTML
./scripts/run-local-cef-demo.sh --proxy-check         # Tor SOCKS proxy settings dry-run
# With LTOR_CEF_ROOT set and SDK complete:
./scripts/run-local-cef-demo.sh --run                 # local CEF runtime scaffold
./scripts/run-local-cef-demo.sh --attempt-window      # opt-in first-window attempt
```

Record: CEF SDK detected/not detected, window/start page result, limitations.

## Tor Runtime Validation

Reference docs and scripts:

- `docs/tor-runtime.md` — Tor runtime scaffold
- `docs/tor-runtime-supervision-plan.md` — Tor supervision lifecycle and browsing gate plan
- `docs/tor-proxy-settings.md` — Tor SOCKS proxy settings
- `docs/runtime-leak-validation.md` — manual leak categories
- `scripts/run-local-tor-demo.sh` — local Tor demo (`--check-only`, `--readiness`, `--plan`)

Suggested local steps:

```sh
./scripts/run-local-tor-demo.sh --check-only
./scripts/run-local-tor-demo.sh --readiness
```

Record: Tor detected/not detected, readiness result, SOCKS endpoint observed.

## Proxy and Clearnet Fallback Validation

Align with `docs/runtime-leak-validation.md` and `docs/tor-proxy-settings.md`:

- Confirm intended Tor SOCKS proxy settings via `./scripts/run-local-cef-demo.sh --proxy-check`
- Confirm locked policy diagnostics via `BrowserSession::cef_tor_proxy_settings_policy_diagnostics()` (`cef_tor_proxy_live_apply_enabled: false`; Tor not launched)
- Confirm Tor-readiness gate via `BrowserSession::cef_tor_readiness_gate_diagnostics()` (`cef_proxy_apply_blocked_until_tor_ready: true`; external navigation blocked until Tor ready)
- Confirm opt-in local Tor launch via `BrowserSession::cef_tor_opt_in_launch_diagnostics()` (`tor_local_launch_enabled_by_default: false`; no Tor spawn)
- Confirm opt-in Tor launch command via `BrowserSession::cef_tor_opt_in_launch_command_diagnostics()` (`tor_opt_in_launch_command_enabled_by_default: false`; command planning/check only; no Tor spawn)
- Confirm Tor runtime manual validation plan via `BrowserSession::tor_runtime_manual_validation_plan_diagnostics()` and [tor-runtime-manual-validation-plan.md](tor-runtime-manual-validation-plan.md) (`tor_manual_validation_required: true`; docs/diagnostics only)
- Confirm Tor runtime readiness status via `BrowserSession::tor_runtime_readiness_status_diagnostics()` and [tor-runtime-readiness-status.md](tor-runtime-readiness-status.md) (`tor_readiness_status_command_diagnostics_only: true`; no Tor spawn)
- Confirm local Tor binary detection via `BrowserSession::tor_runtime_local_binary_detection_diagnostics()` and [tor-runtime-local-binary-detection.md](tor-runtime-local-binary-detection.md) (`tor_binary_path_required_by_default: false`; `tor_binary_executed: false`; no Tor spawn)
- Confirm opt-in Tor process supervision via `BrowserSession::tor_runtime_opt_in_process_supervision_diagnostics()` and [tor-runtime-opt-in-process-supervision.md](tor-runtime-opt-in-process-supervision.md) (`tor_opt_in_process_supervision_enabled_by_default: false`; `tor_process_spawned: false`; no live supervision)
- Confirm Tor readiness-from-local-process via `BrowserSession::tor_runtime_readiness_from_local_process_diagnostics()` and [tor-runtime-readiness-from-local-process.md](tor-runtime-readiness-from-local-process.md) (`tor_readiness_from_local_process_enabled_by_default: false`; `tor_readiness_label: not_ready`; no live process observation)
- Confirm opt-in Tor launch execution gate via `BrowserSession::tor_runtime_opt_in_launch_execution_gate_diagnostics()` and [tor-runtime-opt-in-launch-execution-gate.md](tor-runtime-opt-in-launch-execution-gate.md) (`tor_opt_in_launch_execution_gate_enabled_by_default: false`; `tor_launch_execution_allowed_by_default: false`; no Tor execution)
- Confirm Tor manual launch dry-run report via `BrowserSession::tor_runtime_manual_launch_dry_run_report_diagnostics()` and [tor-runtime-manual-launch-dry-run-report.md](tor-runtime-manual-launch-dry-run-report.md) (`tor_manual_launch_dry_run_report_enabled_by_default: false`; `tor_manual_launch_execution_performed: false`; consolidated planning labels only)
- Confirm Tor manual launch opt-in wire-up via `BrowserSession::tor_runtime_manual_launch_opt_in_wire_up_diagnostics()` and [tor-runtime-manual-launch-opt-in-wire-up.md](tor-runtime-manual-launch-opt-in-wire-up.md) (`tor_manual_launch_opt_in_wire_up_enabled_by_default: false`; all gates connected as labels; no Tor execution)
- Confirm private-alpha Tor launch plan review via `BrowserSession::tor_runtime_private_alpha_launch_plan_review_diagnostics()` and [tor-runtime-private-alpha-launch-plan-review.md](tor-runtime-private-alpha-launch-plan-review.md) (`tor_private_alpha_all_launch_gates_present: true`; `tor_private_alpha_next_step_recommendation: manual_validation_review_required`; no live Tor launch)
- Confirm private-alpha Tor local execution design via `BrowserSession::tor_runtime_private_alpha_local_execution_design_diagnostics()` and [tor-runtime-private-alpha-local-execution-design.md](tor-runtime-private-alpha-local-execution-design.md) (`tor_private_alpha_local_execution_design_diagnostics_only: true`; `next_step_recommendation: manual_validation_review_required`; no live Tor execution)
- Confirm private-alpha Tor local execution gate via `BrowserSession::tor_runtime_private_alpha_local_execution_gate_diagnostics()` and [tor-runtime-private-alpha-local-execution-gate.md](tor-runtime-private-alpha-local-execution-gate.md) (`tor_private_alpha_local_execution_gate_enabled_by_default: false`; `tor_private_alpha_local_execution_performed: false`; execution blocked)
- Confirm private-alpha Tor local spawn dry-run via `BrowserSession::tor_runtime_private_alpha_local_spawn_dry_run_diagnostics()` and [tor-runtime-private-alpha-local-spawn-dry-run.md](tor-runtime-private-alpha-local-spawn-dry-run.md) (`tor_private_alpha_local_spawn_dry_run_enabled_by_default: false`; `tor_private_alpha_local_spawn_raw_path_exposed: false`; `tor_process_spawned: false`)
- Confirm private-alpha Tor local spawn opt-in implementation via `BrowserSession::tor_runtime_private_alpha_local_spawn_opt_in_implementation_diagnostics()` and [tor-runtime-private-alpha-local-spawn-opt-in-implementation.md](tor-runtime-private-alpha-local-spawn-opt-in-implementation.md) (`tor_private_alpha_local_spawn_opt_in_inert_by_default: true`; `tor_private_alpha_local_spawn_live_capability_reachable_by_default: false`; `tor_process_spawned: false`)
- Confirm private-alpha Tor local spawn manual command via `BrowserSession::tor_runtime_private_alpha_local_spawn_manual_command_diagnostics()` and [tor-runtime-private-alpha-local-spawn-manual-command.md](tor-runtime-private-alpha-local-spawn-manual-command.md) (`tor_private_alpha_local_spawn_manual_command_blocked_by_default: true`; `tor_private_alpha_local_spawn_live_capability_reachable_by_default: false`; `tor_process_spawned: false`)
- Confirm private-alpha Tor local spawn manual command review via `BrowserSession::tor_runtime_private_alpha_local_spawn_manual_command_review_diagnostics()` and [tor-runtime-private-alpha-local-spawn-manual-command-review.md](tor-runtime-private-alpha-local-spawn-manual-command-review.md) (`tor_private_alpha_local_spawn_manual_command_review_decision: not_ready_for_live_spawn`; `tor_private_alpha_local_spawn_manual_command_blocked_by_default: true`; `tor_process_spawned: false`)
- Confirm private-alpha Tor local spawn preflight checks via `BrowserSession::tor_runtime_private_alpha_local_spawn_preflight_checks_diagnostics()` and [tor-runtime-private-alpha-local-spawn-preflight-checks.md](tor-runtime-private-alpha-local-spawn-preflight-checks.md) (`tor_private_alpha_local_spawn_preflight_checks_decision: not_ready_for_live_spawn`; `tor_private_alpha_local_spawn_future_branch_recommendation: manual_validation_required`; `tor_process_spawned: false`)
- Confirm private-alpha Tor local spawn live-guard review via `BrowserSession::tor_runtime_private_alpha_local_spawn_live_guard_review_diagnostics()` and [tor-runtime-private-alpha-local-spawn-live-guard-review.md](tor-runtime-private-alpha-local-spawn-live-guard-review.md) (`tor_private_alpha_local_spawn_live_guard_review_decision: not_ready_for_live_spawn`; `tor_private_alpha_local_spawn_live_guard_blocks_spawn_by_default: true`; `tor_process_spawned: false`)
- Confirm private-alpha Tor local spawn final manual review via `BrowserSession::tor_runtime_private_alpha_local_spawn_final_manual_review_diagnostics()` and [tor-runtime-private-alpha-local-spawn-final-manual-review.md](tor-runtime-private-alpha-local-spawn-final-manual-review.md) (`tor_private_alpha_local_spawn_final_manual_review_decision: not_ready_for_live_spawn`; `tor_private_alpha_local_spawn_live_guard_blocks_spawn_by_default: true`; `tor_process_spawned: false`)
- Confirm private-alpha Tor local spawn actual opt-in scaffold via `BrowserSession::tor_runtime_private_alpha_local_spawn_actual_opt_in_scaffold_diagnostics()` and [tor-runtime-private-alpha-local-spawn-actual-opt-in-scaffold.md](tor-runtime-private-alpha-local-spawn-actual-opt-in-scaffold.md) (`tor_private_alpha_local_spawn_actual_opt_in_scaffold_decision: not_ready_for_live_spawn`; `tor_private_alpha_local_spawn_actual_opt_in_live_path_reachable_by_default: false`; `tor_process_spawned: false`)
- Confirm private-alpha Tor local spawn live code review via `BrowserSession::tor_runtime_private_alpha_local_spawn_live_code_review_diagnostics()` and [tor-runtime-private-alpha-local-spawn-live-code-review.md](tor-runtime-private-alpha-local-spawn-live-code-review.md) (`tor_private_alpha_local_spawn_live_code_review_decision: not_ready_for_live_spawn`; `tor_private_alpha_local_spawn_live_code_review_authorizes_live_spawn: false`; `tor_process_spawned: false`)
- Confirm private-alpha live Tor spawn planning via `BrowserSession::tor_runtime_private_alpha_live_spawn_planning_diagnostics()` and [tor-runtime-private-alpha-live-spawn-planning.md](tor-runtime-private-alpha-live-spawn-planning.md) (`tor_private_alpha_live_spawn_planning_decision: live_spawn_planning_only`; `tor_private_alpha_live_spawn_planning_authorizes_live_spawn: false`; `tor_process_spawned: false`)
- Confirm private-alpha live Tor spawn implementation gate via `BrowserSession::tor_runtime_private_alpha_live_spawn_implementation_gate_diagnostics()` and [tor-runtime-private-alpha-live-spawn-implementation-gate.md](tor-runtime-private-alpha-live-spawn-implementation-gate.md) (`tor_private_alpha_live_spawn_implementation_gate_decision: implementation_gate_only`; `tor_private_alpha_live_spawn_implementation_gate_authorizes_live_spawn: false`; `tor_private_alpha_live_spawn_implementation_gate_blocks_spawn_by_default: true`; `tor_process_spawned: false`)
- Confirm private-alpha local Tor process spawn opt-in via `BrowserSession::tor_runtime_private_alpha_local_process_spawn_opt_in_diagnostics()` and [tor-runtime-private-alpha-local-process-spawn-opt-in.md](tor-runtime-private-alpha-local-process-spawn-opt-in.md) (`tor_private_alpha_local_process_spawn_opt_in_decision: local_process_spawn_opt_in_scaffold_only`; `tor_private_alpha_local_process_spawn_opt_in_authorizes_browsing: false`; `tor_private_alpha_local_process_spawn_opt_in_blocked_by_default: true`; `tor_process_spawned: false`)
- Confirm private-alpha Tor process handle lifecycle via `BrowserSession::tor_runtime_private_alpha_process_handle_lifecycle_diagnostics()` and [tor-runtime-private-alpha-process-handle-lifecycle.md](tor-runtime-private-alpha-process-handle-lifecycle.md) (`tor_private_alpha_process_handle_lifecycle_decision: process_handle_lifecycle_scaffold_only`; `tor_private_alpha_process_handle_lifecycle_real_handle_created: false`; `tor_private_alpha_process_handle_lifecycle_blocks_process_ownership_by_default: true`; `tor_process_spawned: false`)
- Confirm private-alpha Tor stdout/stderr capture via `BrowserSession::tor_runtime_private_alpha_stdout_stderr_capture_diagnostics()` and [tor-runtime-private-alpha-stdout-stderr-capture.md](tor-runtime-private-alpha-stdout-stderr-capture.md) (`tor_private_alpha_stdout_stderr_capture_decision: stdout_stderr_capture_scaffold_only`; `tor_private_alpha_stdout_capture_active_by_default: false`; `tor_private_alpha_output_capture_raw_output_exposed: false`; `tor_readiness_derived_from_live_output: false`; `tor_process_spawned: false`)
- Confirm private-alpha Tor bootstrap progress parser via `BrowserSession::tor_runtime_private_alpha_bootstrap_progress_parser_diagnostics()` and [tor-runtime-private-alpha-bootstrap-progress-parser.md](tor-runtime-private-alpha-bootstrap-progress-parser.md) (`tor_private_alpha_bootstrap_progress_parser_decision: bootstrap_progress_parser_scaffold_only`; `tor_private_alpha_bootstrap_progress_parser_uses_fake_non_live_samples_only: true`; `tor_bootstrap_progress_parsed_from_live_output: false`; `tor_readiness_derived_from_live_output: false`; `tor_process_spawned: false`)
- Confirm private-alpha Tor readiness from bootstrap via `BrowserSession::tor_runtime_private_alpha_readiness_from_bootstrap_diagnostics()` and [tor-runtime-private-alpha-readiness-from-bootstrap.md](tor-runtime-private-alpha-readiness-from-bootstrap.md) (`tor_private_alpha_readiness_from_bootstrap_decision: readiness_from_bootstrap_scaffold_only`; `tor_private_alpha_readiness_from_bootstrap_uses_fake_non_live_samples_only: true`; `tor_private_alpha_readiness_from_bootstrap_live_readiness_available: false`; `tor_readiness_derived_from_live_output: false`; `tor_process_spawned: false`)
- Confirm private-alpha Tor shutdown cleanup via `BrowserSession::tor_runtime_private_alpha_shutdown_cleanup_diagnostics()` and [tor-runtime-private-alpha-shutdown-cleanup.md](tor-runtime-private-alpha-shutdown-cleanup.md) (`tor_private_alpha_shutdown_cleanup_decision: shutdown_cleanup_scaffold_only`; `tor_private_alpha_shutdown_cleanup_planned_only: true`; `tor_private_alpha_shutdown_cleanup_signal_sent: false`; `tor_private_alpha_shutdown_cleanup_kill_attempted: false`; `tor_process_spawned: false`)
- Confirm private-alpha Tor live launch manual validation via `BrowserSession::tor_runtime_private_alpha_live_launch_manual_validation_diagnostics()` and [tor-runtime-private-alpha-live-launch-manual-validation.md](tor-runtime-private-alpha-live-launch-manual-validation.md) (`tor_private_alpha_live_launch_manual_validation_decision: live_launch_manual_validation_checkpoint_only`; `tor_private_alpha_live_launch_manual_validation_manual_validation_required_before_live_spawn: true`; `tor_private_alpha_live_launch_manual_validation_authorizes_live_spawn: false`; `tor_process_spawned: false`)
- Confirm private-alpha Tor live spawn execution opt-in via `BrowserSession::tor_runtime_private_alpha_live_spawn_execution_opt_in_diagnostics()` and [tor-runtime-private-alpha-live-spawn-execution-opt-in.md](tor-runtime-private-alpha-live-spawn-execution-opt-in.md) (`tor_private_alpha_live_spawn_execution_opt_in_decision: live_spawn_execution_opt_in_scaffold_only`; `tor_private_alpha_live_spawn_execution_opt_in_blocked_by_default: true`; `tor_private_alpha_live_spawn_execution_opt_in_boundary_called_by_default: false`; `tor_process_spawned: false`)
- Confirm private-alpha Tor live spawn execution implementation via `BrowserSession::tor_runtime_private_alpha_live_spawn_execution_implementation_diagnostics()` and [tor-runtime-private-alpha-live-spawn-execution-implementation.md](tor-runtime-private-alpha-live-spawn-execution-implementation.md) (`tor_private_alpha_live_spawn_execution_implementation_planner_diagnostics_only: true`; `tor_private_alpha_live_spawn_execution_implementation_spawn_function_called_by_default: false`; `tor_private_alpha_live_spawn_execution_implementation_spawn_blocked_without_opt_in: true`; `tor_process_spawned_in_ci_or_default: false`)
- Confirm private-alpha Tor live process handle capture via `BrowserSession::tor_runtime_private_alpha_live_process_handle_capture_diagnostics()` and [tor-runtime-private-alpha-live-process-handle-capture.md](tor-runtime-private-alpha-live-process-handle-capture.md) (`tor_private_alpha_live_process_handle_capture_planner_diagnostics_only: true`; `tor_private_alpha_live_process_handle_capture_blocked_without_live_spawn: true`; `tor_private_alpha_live_process_handle_capture_raw_pid_exposed: false`; `tor_private_alpha_live_process_handle_capture_real_handle_captured_in_ci_or_default: false`)
- Confirm private-alpha Tor live output capture via `BrowserSession::tor_runtime_private_alpha_live_output_capture_diagnostics()` and [tor-runtime-private-alpha-live-output-capture.md](tor-runtime-private-alpha-live-output-capture.md) (`tor_private_alpha_live_output_capture_planner_diagnostics_only: true`; `tor_private_alpha_live_output_capture_blocked_without_captured_handle: true`; `tor_private_alpha_live_output_capture_raw_output_exposed: false`; `tor_private_alpha_live_output_capture_authorizes_readiness: false`; `tor_process_output_parsed_in_ci_or_default: false`)
- Confirm private-alpha Tor live bootstrap readiness via `BrowserSession::tor_runtime_private_alpha_live_bootstrap_readiness_diagnostics()` and [tor-runtime-private-alpha-live-bootstrap-readiness.md](tor-runtime-private-alpha-live-bootstrap-readiness.md) (`tor_private_alpha_live_bootstrap_readiness_planner_diagnostics_only: true`; `tor_private_alpha_live_bootstrap_readiness_blocked_without_live_output_capture: true`; `tor_private_alpha_live_bootstrap_readiness_from_sanitized_output_only: true`; `tor_bootstrap_progress_parsed_from_live_output_in_ci_or_default: false`; `tor_readiness_derived_from_live_output_in_ci_or_default: false`)
- Confirm private-alpha Tor live shutdown cleanup via `BrowserSession::tor_runtime_private_alpha_live_shutdown_cleanup_diagnostics()` and [tor-runtime-private-alpha-live-shutdown-cleanup.md](tor-runtime-private-alpha-live-shutdown-cleanup.md) (`tor_private_alpha_live_shutdown_cleanup_diagnostics_only: true`; `tor_private_alpha_captured_process_handle_required: true`; `tor_private_alpha_arbitrary_pid_shutdown_allowed: false`; `tor_private_alpha_shutdown_signal_sent: false`; `tor_private_alpha_process_kill_attempted: false`; `tor_private_alpha_live_shutdown_cleanup_performed: false`)
- Confirm CEF Tor proxy-apply gated live readiness via `BrowserSession::cef_tor_proxy_apply_gated_live_readiness_diagnostics()` and [cef-tor-proxy-apply-gated-live-readiness.md](cef-tor-proxy-apply-gated-live-readiness.md) (`cef_tor_proxy_apply_gated_live_readiness_diagnostics_only: true`; `private_alpha_live_tor_readiness_required: true`; `cef_proxy_apply_performed: false`; `cef_proxy_mutation_api_called: false`; `external_browsing_unlocked: false`; `external_browsing_locked_until_proxy_ready: true`)
- Confirm CEF external browsing Tor-gated unlock via `BrowserSession::cef_external_browsing_tor_gated_unlock_diagnostics()` and [cef-external-browsing-tor-gated-unlock.md](cef-external-browsing-tor-gated-unlock.md) (`cef_external_browsing_tor_gated_unlock_diagnostics_only: true`; `external_browsing_unlocked_by_default: false`; `external_browsing_unlock_performed_in_ci_or_default: false`; `cef_proxy_apply_performed: false`; `cef_proxy_mutation_api_called: false`; `direct_clearnet_fallback_allowed: false`; `proxy_bypass_allowed: false`)
- Confirm private-alpha Tor browsing smoke test via `BrowserSession::private_alpha_tor_browsing_smoke_test_diagnostics()` and [private-alpha-tor-browsing-smoke-test.md](private-alpha-tor-browsing-smoke-test.md) (`private_alpha_tor_browsing_smoke_test_diagnostics_only: true`; `manual_private_alpha_only: true`; `smoke_test_performed: false`; `network_request_performed: false`; `resource_fetch_performed: false`; `dns_leak_test_performed: false`; `automated_network_validation_performed: false`; `tor_socks_port_probed: false`; `tor_control_port_queried: false`; `does_not_prove_anonymity: true`)
- Confirm private-alpha network leak manual validation via `BrowserSession::private_alpha_network_leak_manual_validation_diagnostics()` and [private-alpha-network-leak-manual-validation.md](private-alpha-network-leak-manual-validation.md) (`private_alpha_network_leak_manual_validation_diagnostics_only: true`; `manual_private_alpha_only: true`; `manual_validation_performed: false`; `network_request_performed: false`; `resource_fetch_performed: false`; `dns_leak_test_performed: false`; `ip_leak_test_performed: false`; `webrtc_leak_test_performed: false`; `automated_network_validation_performed: false`; `dns_leak_warning_present: true`; `proxy_failure_warning_present: true`; `webrtc_warning_present: true`; `does_not_prove_anonymity: true`)
- Confirm private-alpha Tor runtime safety review via `BrowserSession::private_alpha_tor_runtime_safety_review_diagnostics()` and [private-alpha-tor-runtime-safety-review.md](private-alpha-tor-runtime-safety-review.md) (`private_alpha_tor_runtime_safety_review_diagnostics_only: true`; `ci_default_runtime_inert: true`; `ci_network_free: true`; `external_browsing_blocked_by_default: true`; `direct_clearnet_fallback_allowed: false`; `proxy_bypass_allowed: false`; `signing_or_notarization_added: false`; `release_automation_added: false`; `tor_binary_bundled: false`; `cef_sdk_bundled: false`; `not_production_ready: true`; `not_for_high_risk_browsing: true`; `does_not_prove_anonymity: true`)
- Confirm macOS private-alpha Tor-enabled package planning via `BrowserSession::macos_private_alpha_tor_enabled_package_diagnostics()` and [macos-private-alpha-tor-enabled-package.md](macos-private-alpha-tor-enabled-package.md) (`macos_private_alpha_tor_enabled_package_diagnostics_only: true`; `private_alpha_package_only: true`; `safety_review_green: true`; `public_release_ready: false`; `signing_added: false`; `notarization_added: false`; `github_release_automation_added: false`; `tor_binary_bundled: false`; `cef_sdk_bundled: false`; `ci_network_free: true`; `ci_signing_free: true`; `external_browsing_blocked_by_default: true`; `direct_clearnet_fallback_allowed: false`; `proxy_bypass_allowed: false`; `not_production_ready: true`; `not_for_high_risk_browsing: true`; `does_not_prove_anonymity: true`)
- Confirm private-alpha local package manual validation via `BrowserSession::private_alpha_local_package_manual_validation_diagnostics()` and [private-alpha-local-package-manual-validation.md](private-alpha-local-package-manual-validation.md) (`private_alpha_local_package_manual_validation_diagnostics_only: true`; `manual_private_alpha_only: true`; `macos_package_planning_present: true`; `safety_review_green: true`; `public_release_ready: false`; `signing_added: false`; `notarization_added: false`; `github_release_automation_added: false`; `tor_binary_bundled: false`; `cef_sdk_bundled: false`; `ci_network_free: true`; `ci_signing_free: true`; `external_browsing_blocked_by_default: true`; `direct_clearnet_fallback_allowed: false`; `proxy_bypass_allowed: false`; `not_production_ready: true`; `not_for_high_risk_browsing: true`; `does_not_prove_anonymity: true`)
- Confirm CEF proxy-apply readiness guard via `BrowserSession::cef_proxy_apply_readiness_guard_diagnostics()` and [cef-proxy-apply-readiness-guard.md](cef-proxy-apply-readiness-guard.md) (`cef_proxy_apply_live_enabled_by_default: false`; no live CEF proxy apply)
- Confirm CEF proxy-apply dry-run report via `BrowserSession::cef_proxy_apply_dry_run_report_diagnostics()` and [cef-proxy-apply-dry-run-report.md](cef-proxy-apply-dry-run-report.md) (`cef_proxy_apply_dry_run_only: true`; planned settings reported only; no live CEF proxy apply)
- Confirm CEF proxy-apply opt-in/manual path via `BrowserSession::cef_proxy_apply_opt_in_manual_path_diagnostics()` and [cef-proxy-apply-opt-in-manual-path.md](cef-proxy-apply-opt-in-manual-path.md) (`cef_proxy_apply_opt_in_manual_path_enabled_by_default: false`; explicit opt-in required; no live CEF proxy apply)
- Manually observe whether clearnet fallback is disabled in configuration summaries
- Record pass/fail/not-run — does not prove leak-free behavior

## DNS and Host Resolver Validation

Align with `docs/runtime-leak-validation.md` and `docs/security-threat-model-alpha.md`:

- Manually observe DNS/host resolver behavior when CEF/Chromium runs locally
- Confirm whether system resolver paths are avoided (observation only)
- Record results and limitations — **manual validation required**

## WebRTC Exposure Validation

Align with `docs/runtime-leak-validation.md`:

- Manually check WebRTC/local IP exposure when running local CEF
- Record pass/fail/not-run — reduces fingerprinting surface intent only; does not prove fingerprint-proofing

## Gate Behavior Validation

Align with `docs/runtime-integration.md` and `docs/runtime-leak-validation.md`:

```sh
./scripts/run-local-cef-demo.sh --navigation-check
./scripts/run-local-cef-demo.sh --download-check
./scripts/run-local-cef-demo.sh --permission-check
./scripts/run-local-cef-demo.sh --protocol-check
```

Record navigation, download, permission, and protocol gate results. Dry-runs validate policy wiring; live runtime enforcement may still be incomplete.

## Storage and New Identity Validation

Align with `docs/storage-isolation.md` and `docs/runtime-leak-validation.md`:

```sh
./scripts/run-local-storage-demo.sh --check-only
./scripts/run-local-storage-demo.sh --summary
```

- Observe storage/cookie/session cleanup behavior locally
- Test New Identity cleanup planning — **best-effort cleanup** only; does not provide secure deletion
- Record failures and scoped paths only; do not run destructive cleanup outside project/profile paths

## Fingerprint Preference Validation

Align with `docs/fingerprint-runtime-preferences.md`:

```sh
./scripts/run-local-fingerprint-demo.sh --check-only
./scripts/run-local-fingerprint-demo.sh --summary
```

Record fingerprint preference scaffold results. Reduces fingerprinting surface — not fingerprint-proof.

## Recording Results

Copy `docs/templates/local-alpha-runtime-validation-results.md` and fill in:

- Date, machine/OS, git commit
- CEF SDK and Tor detection status
- Per-category pass/fail/not-run
- Failures observed and follow-up issues
- Claim boundary reminder

Store completed results locally or in issue notes — **do not commit** generated validation output under `build/local-alpha-validation/`.

Print template path: `./scripts/run-local-alpha-runtime-validation.sh --results-template`

## Manual Private Alpha Bundled CEF Validation Pass

This section documents a **repeatable manual validation pass** for the standalone bundled CEF macOS private-alpha app path. It is **not** part of normal CI. **Manual GUI launch is not required in CI.** It does **not** require GUI automation, AppleScript, System Events, Accessibility, Keychain access, or lldb.

**What this pass may help demonstrate locally:**

- Standalone bundled CEF artifact builds and checksum validation
- Manual terminal launch of `L.T.O.R.app`
- Ephemeral CEF profile/cache path diagnostics in stdout
- Manual window close and clean-shutdown field observation

**What this pass does not prove:** anonymity, leak-free behavior, fingerprint-proofing, production readiness, or signed/notarized release quality.

### Manual test sequence (maintainer / private-alpha tester)

1. **Build standalone bundled CEF app** (local SDK required; output under `build/` only):

   ```sh
   export LTOR_CEF_ROOT="$PWD/third_party_local/cef/cef_binary_VERSION_platform"
   ./scripts/build-local-macos-alpha-package.sh --build-standalone-cef
   ```

2. **Build private-alpha artifact with bundled CEF** (opt-in):

   ```sh
   LTOR_INCLUDE_LOCAL_CEF_BUNDLE=1 ./scripts/build-private-alpha-artifact.sh --build
   ```

3. **Verify artifact structure and checksums** (CI-safe when zip exists):

   ```sh
   ./scripts/check-private-alpha-artifact.sh
   ```

4. **Launch app manually from terminal** (no automation):

   ```sh
   xattr -dr com.apple.quarantine build/local-macos-alpha-package/L.T.O.R.app 2>/dev/null || true
   build/local-macos-alpha-package/L.T.O.R.app/Contents/MacOS/ltor
   ```

5. **If Chromium Safe Storage appears, choose Deny.** Do not grant System Events, Accessibility, Keychain, or automation permissions.

6. **Close the app window manually** (or Cmd+Q). Capture stdout diagnostics.

7. **Confirm generated outputs remain ignored** — do not commit `build/`, zips, checksums, or validation notes.

### Record results

Copy `docs/templates/private-alpha-validation-report.md` and fill in branch/commit, paths, ephemeral storage labels, shutdown fields, and Safe Storage prompt result.

Print template path: `./scripts/ltor-prototype.sh private-alpha-validation-report`

See also: `docs/private-alpha-artifact-build.md`, `docs/local-macos-alpha-package.md`, `docs/cef-local-build.md`.

## Known Limitations

- CEF enforcement remains scaffolded/incomplete unless proven on your machine.
- Tor and CEF SDK are not bundled; local install required for full validation.
- Normal CI does not perform live network leak tests.
- **Manual validation required** for DNS, WebRTC, proxy, and live gate behavior.
- Storage cleanup is **best-effort cleanup** — not secure deletion.
- Fingerprint protections **reduce fingerprinting surface** — not fingerprint-proof.
- Local OS compromise, malware, and global passive adversaries are out of scope.
- **Not intended for high-risk browsing.**
- **Not production ready.** Not audited. Not formally verified.

## Failure Handling

When local validation fails or is blocked:

1. **Record honestly** — pass/fail/not-run; do not rewrite as success.
2. **Capture environment** — OS, commit, CEF/Tor paths, script commands run.
3. **File follow-up issues** — link to category (proxy, DNS, gate, storage, etc.).
4. **Do not overclaim** — a failure does not mean the prototype is useless; a pass does not guarantee anonymity.
5. **Prefer existing scripts** — fix runtime issues in code, then re-run the same validation step.
6. **Skip unavailable pieces** — missing CEF/Tor should be `not-run`, not a CI failure.

## Recommended Next Phase

After local alpha runtime validation is recorded on at least one developer machine:

1. Package an **unsigned local macOS build** with the **local CEF launcher path** (`feature/local-cef-app-launcher-package` — see `docs/local-macos-alpha-package.md#local-cef-launcher-path`).
2. Complete manual bundled CEF validation using `docs/templates/private-alpha-validation-report.md`.
3. Prepare v0.1.1 private alpha release (`feature/v0.1.1-private-alpha-release-prep` — `v0.1.1-private-alpha` / `L.T.O.R v0.1.1 Private Alpha`; manual GitHub pre-release upload only).
4. Plan Tor runtime supervision (`feature/tor-runtime-supervision-plan` — see `docs/tor-runtime-supervision-plan.md`; Tor not launched in normal CI).
5. Passive Tor binary/config detection (`feature/tor-binary-detection-scaffold` — no spawn, no network; browsing remains locked).
6. Tor bootstrap readiness scaffold (`feature/tor-bootstrap-readiness-scaffold` — no control port connection; bootstrap not verified; browsing remains locked).
7. CEF Tor proxy settings scaffold (`feature/cef-tor-proxy-settings-scaffold` — `CefTorProxySettingsScaffold`; planned SOCKS5 flags only; `cef_tor_proxy_live_apply_enabled: false`; not applied to command line; no clearnet fallback; no proxy bypass; Tor not launched; browsing remains locked).
7b. Tor-readiness gated runtime scaffold (`feature/tor-readiness-gated-runtime-scaffold` — `CefTorReadinessGateScaffold`; `tor_readiness_current_state: not_ready`; CEF proxy apply and external browsing blocked until Tor readiness; no network validation; Tor not launched).
7c. Opt-in local Tor launch scaffold (`feature/tor-runtime-opt-in-local-launch-scaffold` — `CefTorOptInLaunchScaffold`; `tor_local_launch_state: launch_blocked_by_default`; explicit opt-in required; no bundled Tor binary; no Tor spawn in CI).
8. CEF navigation/policy hooks scaffold (`feature/cef-navigation-policy-hooks` — locked scaffold; external browsing disabled; packaged start page only).
9. CEF download permission policy scaffold (`feature/cef-download-permission-policy` — default-deny; no save dialog; downloads blocked by policy).
10. CEF popup/new-window policy scaffold (`feature/cef-popup-window-policy` — default-deny; popups/new tabs/target=_blank blocked by policy).
11. CEF JavaScript dialog policy scaffold (`feature/cef-javascript-dialog-policy` — default auto-dismiss; alert/confirm/prompt/beforeunload blocked by policy).
12. CEF context menu policy scaffold (`feature/cef-context-menu-policy` — default suppress; right-click menus and commands blocked by policy).
13. CEF DevTools/inspection policy scaffold (`feature/cef-devtools-policy` — default deny; DevTools, inspect element, and remote debugging blocked by policy; no remote debugging ports exposed).
14. CEF clipboard policy scaffold (`feature/cef-clipboard-policy` — default deny; clipboard read/write/copy/cut/paste blocked by policy; no native clipboard permission prompts).
15. CEF file dialog policy scaffold (`feature/cef-file-dialog-policy` — default deny; open/save/upload/directory file dialogs blocked by policy; no native file chooser prompts).
16. CEF permission request policy scaffold (`feature/cef-permission-request-policy` — default deny; geolocation/notifications/media/device permissions blocked by policy; no native permission prompts).
17. CEF media device policy scaffold (`feature/cef-media-device-policy` — default deny; camera/microphone/capture/enumeration/getUserMedia blocked by policy; no native prompts; no macOS privacy permissions requested).
18. CEF printing policy scaffold (`feature/cef-printing-policy` — default deny; print dialog/preview/print-to-PDF/system printer blocked by policy; no local file/PDF output paths).
19. CEF SSL/certificate policy scaffold (`feature/cef-ssl-certificate-policy-scaffold` — default fail-closed; certificate bypass/exceptions/TLS fallback blocked by policy; no Keychain/trust-store automation).
20. CEF request/resource policy scaffold (`feature/cef-request-resource-policy-scaffold` — default deny; external/clearnet/WebSocket/WebRTC/subresource requests blocked by policy; no resource fetching).
21. CEF cookie policy scaffold (`feature/cef-cookie-policy-scaffold` — default deny; cookie reads/writes/persistence/third-party/manager access blocked by policy; no cookie allowlists).
22. CEF cache/storage policy scaffold (`feature/cef-cache-storage-policy-scaffold` — default deny; persistent disk cache/localStorage/IndexedDB/Cache Storage API/third-party storage blocked by policy; no storage allowlists).
23. CEF service-worker policy scaffold (`feature/cef-service-worker-policy-scaffold` — default deny; service-worker registration/fetch interception/background sync/push notifications blocked by policy; no service-worker allowlists).
24. CEF extension policy scaffold (`feature/cef-extension-policy-scaffold` — default deny; extension loading/install/permissions/content scripts/native messaging blocked by policy; no extension allowlists).

The `.app` does **not** open Safari/default browser as primary behavior. Do not create signed, notarized, or DMG release artifacts in this phase.

See also: `docs/alpha-hardening-checklist.md`, `docs/macos-packaging-scaffold.md`, `docs/local-macos-alpha-package.md`, `docs/prototype-roadmap.md`.

## Related Documents

- `docs/alpha-hardening-checklist.md` — docs/scaffold roadmap completion
- `docs/runtime-leak-validation.md` — leak validation categories and manual plan
- `docs/security-threat-model-alpha.md` — threat model and claim boundaries
- `docs/prototype-release-prep.md` — release prep boundaries
- `docs/macos-packaging-scaffold.md` — unsigned packaging scaffold
- `docs/local-macos-alpha-package.md` — local unsigned macOS alpha package
- `docs/private-alpha-artifact-build.md` — private alpha artifact staging
- `docs/private-alpha-release-prep.md` — private alpha GitHub Release prep
- `docs/templates/private-alpha-validation-report.md` — manual bundled CEF validation report template
- `docs/open-source-governance.md` — governance and safe wording
- `docs/open-source-readiness-security-review.md` — open-source readiness security review (does not make repo public)
- `docs/open-source-readiness-docs-cleanup.md` — open-source readiness docs cleanup (does not make repo public)
- `docs/open-source-disclaimer.md` — open-source disclaimer
- `docs/open-source-license-and-disclaimer.md` — license/disclaimer readiness (does not make repo public)
- `docs/open-source-ci-safety-audit.md` — CI safety audit (does not make repo public)
- `docs/open-source-public-repo-final-review.md` — final open-source public repo readiness review (does not make repo public)
- `docs/local-demo.md` — prototype launcher commands
- `docs/dev-environment.md` — developer setup and script index

## Checker

CI-safe validation: `./scripts/check-local-alpha-runtime-validation.sh`

> **Superseded artifact note:** Previous validated Path A artifact `a7067bdb83c15c8d0c6e04f4be453f1cb2fe32c85023e97ef4db0f7041736690` superseded by `9d73902d801759568e60c9ae02e0104915854543b86bfda17f4bde5dc7c746fd` (status recovery fix, see `docs/v0.1.1-path-b-status-recovery-blocker.md: FIXED`) — do not upload `a7067bdb83c15c8d0c6e04f4be453f1cb2fe32c85023e97ef4db0f7041736690` as final release candidate. Current Path B candidate is `9d73902d801759568e60c9ae02e0104915854543b86bfda17f4bde5dc7c746fd`.
