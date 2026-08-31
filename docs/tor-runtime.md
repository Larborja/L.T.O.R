# Tor Runtime Launch Scaffold

Lethe Browser (formerly L.T.O.R) models Tor process lifecycle in `crates/ltor-tor` without starting Tor in normal CI or placeholder builds. This document describes the **optional** local-only Tor runtime launch scaffold for developer validation.

## Scope

The scaffold supports:

- Tor binary path detection via `LTOR_TOR_BINARY`
- explicit opt-in launch planning via `LTOR_RUN_TOR_RUNTIME_TESTS=1`
- SOCKS host/port configuration
- bootstrap status placeholders
- process ID placeholder (always `None` until real supervision exists)
- safe user-facing status messages
- safe errors that do not leak sensitive local paths

The scaffold does **not**:

- spawn Tor processes (even when opted in)
- download Tor binaries
- implement Tor protocol or control-port parsing
- claim anonymity, untraceability, or guaranteed protection

## Environment Variables

| Variable | Required | Default | Purpose |
|----------|----------|---------|---------|
| `LTOR_RUN_TOR_RUNTIME_TESTS` | yes (for launch tests) | unset | Opt in to local runtime validation (`1`, `true`, `yes`) |
| `LTOR_TOR_BINARY` | yes (when opted in) | unset | Path to a developer-installed Tor binary |
| `LTOR_TOR_SOCKS_HOST` | no | `127.0.0.1` | Expected SOCKS host for runtime planning |
| `LTOR_TOR_SOCKS_PORT` | no | `9050` | Expected SOCKS port for runtime planning |
| `LTOR_TOR_CONTROL_PORT` | no | unset | Optional control port for passive config detection (no connection) |
| `LTOR_TOR_DATA_DIR` | no | unset | Optional data directory under an approved temp/local dev path |

The same SOCKS defaults feed the CEF Tor proxy settings scaffold (`CefTorProxyAdapter`). See `docs/tor-proxy-settings.md`.

### Approved data directories

`LTOR_TOR_DATA_DIR` is accepted only when:

- the path is under the system temp directory, and
- a path component contains the `ltor-tor-runtime` prefix

Example (macOS/Linux):

```sh
export LTOR_TOR_DATA_DIR="$(mktemp -d /tmp/ltor-tor-runtime-dev.XXXXXX)"
```

System roots (`/`, `/etc`, home roots) and paths outside temp are rejected.

## Rust API

Primary types in `ltor_tor::runtime`:

- `TorRuntimeEnvConfig::from_env()` — parse environment configuration
- `build_launch_plan(&config)` — deterministic launch plan (no spawn)
- `attempt_runtime_launch_scaffold()` — convenience wrapper using current env
- `TorRuntimeLaunchPlan` — phase, SOCKS endpoint, bootstrap placeholder, safe message
- `TorRuntimeError` — opt-in, missing binary, unsafe data dir, etc.

User-facing messages use placeholder wording such as:

- "Tor runtime available placeholder"
- "Tor runtime starting placeholder"

## Optional Validation Script

Not part of `check-all.sh` or GitHub Actions.

```sh
# Default: explains opt-in requirement and exits 0
./scripts/check-tor-runtime.sh

# Local developer demo (CI-safe — no Tor binary required)
./scripts/run-local-tor-demo.sh --check-only

# Regenerate planning JSON + print demo report
./scripts/run-local-tor-demo.sh --plan

# Binary-aware report (does not spawn Tor)
LTOR_TOR_BINARY=/path/to/tor ./scripts/run-local-tor-demo.sh --with-binary

# Enabled integration tests: requires local Tor binary
LTOR_TOR_BINARY=/path/to/tor LTOR_RUN_TOR_RUNTIME_TESTS=1 ./scripts/check-tor-runtime.sh
```

### Local Tor runtime demo report

`cargo run -p ltor-native-bridge --bin ltor-tor-runtime-demo` prints a developer-facing report:

- whether `LTOR_RUN_TOR_RUNTIME_TESTS` opt-in is enabled
- whether a Tor binary path is configured (`tor_binary_path_label`: `not_configured`, `configured_missing`, or `detected`)
- SOCKS endpoint (`127.0.0.1:9050` by default)
- runtime planning phase and `internal_reason_code`
- `tor_spawn_enabled: false` (scaffold never spawns Tor)
- browsing readiness wiring (`TorReadinessResolver`, default `not_configured`, `can_browse: false`)
- safe next steps without anonymity claims

### Local Tor readiness wiring

`ltor-native-bridge` exposes `TorReadinessResolver` and `wire_local_tor_readiness()` for **local** readiness state without spawning Tor:

| State | Meaning |
|-------|---------|
| `not_configured` | Default — no explicit ready signal |
| `binary_configured` | `LTOR_TOR_BINARY` set but not ready |
| `runtime_planned` | `LTOR_RUN_TOR_RUNTIME_TESTS=1` launch planning only |
| `ready_from_status_file` | Status JSON reports `tor_status: ready` and `can_browse: true` |
| `ready_from_opt_in_check` | Same as above with `LTOR_TOR_READINESS_FROM_STATUS=1` |
| `unavailable` | Missing or malformed status file when opt-in is enabled |

Opt-in (local demos only; not CI):

```sh
export LTOR_TOR_READINESS_FROM_STATUS=1
export LTOR_TOR_STATUS_PATH=build/local-tor-demo/tor_status_ready.json
./scripts/run-local-tor-demo.sh --readiness   # prepare demo status + report
cargo run -p ltor-native-bridge --bin ltor-tor-readiness-demo
```

`can_browse` stays **false** unless an explicit local status file says ready. The scaffold does not fake readiness and does not spawn Tor.

JSON summary fields are written by `ltor-tor-runtime-summary` to `apps/desktop/native/generated/tor_runtime_summary.json`.

## Relationship to Other Tor Fixtures

| Fixture | Purpose |
|---------|---------|
| `ltor-tor::runtime` | Launch planning scaffold (this document) |
| `ltor-policy-tests::tor_connectivity` | Optional TCP SOCKS reachability probe |
| `TorProcessManager` | Future app-managed/system Tor supervision |

Connectivity tests (`LTOR_RUN_TOR_CONNECTIVITY_TESTS=1`) and runtime launch tests (`LTOR_RUN_TOR_RUNTIME_TESTS=1`) are separate opt-in paths.

### Private-alpha Tor bootstrap live-run command + execution scaffolds

See [private-alpha-tor-bootstrap-live-run-command-scaffold.md](private-alpha-tor-bootstrap-live-run-command-scaffold.md) for the repo-supported fixed command planning surface, and [private-alpha-tor-bootstrap-live-run-execution-scaffold.md](private-alpha-tor-bootstrap-live-run-execution-scaffold.md) for the gated bounded execution path behind `--execute`.

Command surfaces:

- `cargo run -p ltor-native-bridge --bin ltor-tor-bootstrap-manual-run -- --plan`
- `cargo run -p ltor-native-bridge --bin ltor-tor-bootstrap-manual-run -- --execute`
- `./scripts/run-local-tor-demo.sh --manual-bootstrap-plan`
- `./scripts/run-local-tor-demo.sh --manual-bootstrap-run`

The scaffolds use only this fixed shape:

```sh
$LTOR_TOR_BINARY --DataDirectory "$LTOR_TOR_DATA_DIR" --SocksPort "127.0.0.1:9050"
```

Live Tor is not run in CI/tests/default runtime; the live path remains gated and is compiled out of test builds. A human-attended local execute was recorded in [private-alpha-tor-bootstrap-manual-run-record-2.md](private-alpha-tor-bootstrap-manual-run-record-2.md) with outcome **`inconclusive`** (`inconclusive_no_output`). Tor bootstrap and SOCKS readiness remain NOT CONFIRMED. Control port remains NOT USED, CEF app remains NOT LAUNCHED, CEF proxy apply remains NOT PERFORMED, external browsing remains gated/fail-closed, and public release remains BLOCKED. Observe-failure diagnosis is recorded in [private-alpha-tor-bootstrap-observe-failure-record.md](private-alpha-tor-bootstrap-observe-failure-record.md) (`inconclusive_no_output` — no PID/no sanitized lines/no markers; Tor bootstrap NOT CONFIRMED; SOCKS NOT PROBED; control port NOT USED; CEF app NOT LAUNCHED; CEF proxy NOT PERFORMED; browsing/leak NOT RUN; external browsing GATED; public release BLOCKED; repo remains private). Observation batch fixes are in [private-alpha-tor-bootstrap-observation-batch.md](private-alpha-tor-bootstrap-observation-batch.md) (fixes observation/reporting only — `Stdio::piped()`/`BufReader` before observation, PID/line/marker/percent/timeout surfaced sanitized/bounded; no explicit Log args added — documented why + next-run proof; prepares [private-alpha-tor-bootstrap-manual-run-record-3-template.md](private-alpha-tor-bootstrap-manual-run-record-3-template.md); no live run; Tor bootstrap still NOT CONFIRMED). Manual run 3 recorded `pass_limited_bootstrap_observed` (LIMITED OBSERVED) in [private-alpha-tor-bootstrap-manual-run-record-3.md](private-alpha-tor-bootstrap-manual-run-record-3.md) (PID/attached/line/marker/percent surfaced; SOCKS still NOT PROBED). SOCKS readiness batch is in [private-alpha-tor-socks-readiness-batch.md](private-alpha-tor-socks-readiness-batch.md) (plans `127.0.0.1:9050` after `pass_limited_bootstrap_observed`, no live probe, no network, `bootstrap_precondition_missing` guard; prepares [private-alpha-tor-socks-readiness-record-template.md](private-alpha-tor-socks-readiness-record-template.md)).

CI-safe checks:

```sh
./scripts/ltor-prototype.sh private-alpha-tor-bootstrap-live-run-command-scaffold-check
./scripts/ltor-prototype.sh private-alpha-tor-bootstrap-live-run-execution-scaffold-check
./scripts/ltor-prototype.sh private-alpha-tor-bootstrap-manual-run-record-2-check
./scripts/ltor-prototype.sh private-alpha-tor-bootstrap-observe-failure-record-check
./scripts/ltor-prototype.sh private-alpha-tor-bootstrap-observation-batch-check
./scripts/ltor-prototype.sh private-alpha-tor-bootstrap-manual-run-record-3-template-check
./scripts/ltor-prototype.sh private-alpha-tor-bootstrap-manual-run-record-3-check
./scripts/ltor-prototype.sh private-alpha-tor-socks-readiness-batch-check
./scripts/ltor-prototype.sh private-alpha-tor-socks-readiness-record-template-check
./scripts/ltor-prototype.sh private-alpha-tor-socks-readiness-record-check
./scripts/ltor-prototype.sh private-alpha-cef-tor-proxy-gated-readiness-batch-check
./scripts/ltor-prototype.sh private-alpha-cef-tor-proxy-record-template-check
./scripts/ltor-prototype.sh private-alpha-cef-tor-proxy-readiness-record-check
./scripts/ltor-prototype.sh private-alpha-local-app-tor-proxy-smoke-batch-check
./scripts/ltor-prototype.sh private-alpha-local-app-tor-proxy-smoke-record-template-check
./scripts/ltor-prototype.sh private-alpha-local-app-tor-proxy-smoke-record-check
./scripts/ltor-prototype.sh private-alpha-standalone-packaging-warning-batch-check
./scripts/ltor-prototype.sh private-alpha-local-release-candidate-build-batch-check
./scripts/ltor-prototype.sh private-alpha-local-release-candidate-build-record-template-check
./scripts/ltor-prototype.sh private-alpha-local-release-candidate-build-record-check
./scripts/ltor-prototype.sh lethe-browser-release-branding-final-pass-check
./scripts/ltor-prototype.sh open-source-public-release-readiness-final-pass-check
./scripts/ltor-prototype.sh private-alpha-github-release-draft-checklist-check
./scripts/ltor-prototype.sh repo-public-visibility-preflight-check
./scripts/ltor-prototype.sh private-alpha-morning-release-readiness-review-check
./scripts/ltor-prototype.sh private-alpha-release-safety-audit-batch-check
./scripts/ltor-prototype.sh private-alpha-release-artifact-boundaries-check
./scripts/ltor-prototype.sh lethe-browser-public-identity-check
```

### Opt-in Tor launch command (private alpha)

`ltor_tor::plan_tor_opt_in_launch_command()` documents an explicit command/planning path for future private-alpha manual Tor launch validation. It is **disabled by default** and does not spawn Tor, connect to Tor, or apply CEF proxy settings.

Conservative env gates (documented only; not required by default):

| Variable | Purpose |
|----------|---------|
| `LTOR_RUN_TOR_RUNTIME_TESTS=1` | Future explicit opt-in for runtime launch planning/tests |
| `LTOR_TOR_BINARY=/path/to/tor` | Future explicit Tor binary path when manual validation is enabled |

CI-safe check (no Tor spawn, no network):

```sh
./scripts/ltor-prototype.sh tor-runtime-opt-in-launch-command-check
```

Session diagnostics: `BrowserSession::cef_tor_opt_in_launch_command_diagnostics()`, `BrowserSession::tor_opt_in_launch_command_diagnostics()`.

Does not guarantee anonymity. Manual validation required later. Not production or high-risk browsing ready.

### Tor runtime manual validation plan (private alpha)

See [tor-runtime-manual-validation-plan.md](tor-runtime-manual-validation-plan.md) for the conservative local-only checklist covering env gates, expected diagnostics, CEF summary fields, blocked behaviors, and deferred work.

CI-safe check:

```sh
./scripts/ltor-prototype.sh tor-runtime-manual-validation-plan-check
```

Session diagnostics: `BrowserSession::tor_runtime_manual_validation_plan_diagnostics()`.

### Tor runtime readiness status (private alpha)

See [tor-runtime-readiness-status.md](tor-runtime-readiness-status.md) for the diagnostics-only readiness status command.

CI-safe check:

```sh
./scripts/ltor-prototype.sh tor-runtime-readiness-status-check
```

Session diagnostics: `BrowserSession::tor_runtime_readiness_status_diagnostics()`.

### Tor runtime local binary detection (private alpha)

See [tor-runtime-local-binary-detection.md](tor-runtime-local-binary-detection.md) for diagnostics-only optional `LTOR_TOR_BINARY` path labeling.

CI-safe check:

```sh
./scripts/ltor-prototype.sh tor-runtime-local-binary-detection-check
```

Session diagnostics: `BrowserSession::tor_runtime_local_binary_detection_diagnostics()`.

### Tor runtime opt-in process supervision (private alpha)

See [tor-runtime-opt-in-process-supervision.md](tor-runtime-opt-in-process-supervision.md) for diagnostics-only future supervised Tor process lifecycle labels.

CI-safe check:

```sh
./scripts/ltor-prototype.sh tor-runtime-opt-in-process-supervision-check
```

Session diagnostics: `BrowserSession::tor_runtime_opt_in_process_supervision_diagnostics()`.

### Tor runtime readiness from local process (private alpha)

See [tor-runtime-readiness-from-local-process.md](tor-runtime-readiness-from-local-process.md) for diagnostics-only readiness labels that could later be derived from a supervised local Tor process.

CI-safe check:

```sh
./scripts/ltor-prototype.sh tor-runtime-readiness-from-local-process-check
```

Session diagnostics: `BrowserSession::tor_runtime_readiness_from_local_process_diagnostics()`.

### Tor runtime opt-in launch execution gate (private alpha)

See [tor-runtime-opt-in-launch-execution-gate.md](tor-runtime-opt-in-launch-execution-gate.md) for diagnostics-only final execution gate labels before any future local/manual Tor launch.

CI-safe check:

```sh
./scripts/ltor-prototype.sh tor-runtime-opt-in-launch-execution-gate-check
```

Session diagnostics: `BrowserSession::tor_runtime_opt_in_launch_execution_gate_diagnostics()`.

### Tor runtime manual launch dry-run report (private alpha)

See [tor-runtime-manual-launch-dry-run-report.md](tor-runtime-manual-launch-dry-run-report.md) for diagnostics-only consolidated dry-run report of future manual Tor launch planning.

CI-safe check:

```sh
./scripts/ltor-prototype.sh tor-runtime-manual-launch-dry-run-report-check
```

Session diagnostics: `BrowserSession::tor_runtime_manual_launch_dry_run_report_diagnostics()`.

### Tor runtime manual launch opt-in wire-up (private alpha)

See [tor-runtime-manual-launch-opt-in-wire-up.md](tor-runtime-manual-launch-opt-in-wire-up.md) for diagnostics-only structural wire-up connecting launch planning gates behind explicit private-alpha opt-in.

CI-safe check:

```sh
./scripts/ltor-prototype.sh tor-runtime-manual-launch-opt-in-wire-up-check
```

Session diagnostics: `BrowserSession::tor_runtime_manual_launch_opt_in_wire_up_diagnostics()`.

### Tor runtime private-alpha launch plan review (private alpha)

See [tor-runtime-private-alpha-launch-plan-review.md](tor-runtime-private-alpha-launch-plan-review.md) for diagnostics-only review checkpoint verifying all Tor launch gates before any live launch work.

CI-safe check:

```sh
./scripts/ltor-prototype.sh tor-runtime-private-alpha-launch-plan-review-check
```

Session diagnostics: `BrowserSession::tor_runtime_private_alpha_launch_plan_review_diagnostics()`.

### Tor runtime private-alpha local execution design (private alpha)

See [tor-runtime-private-alpha-local-execution-design.md](tor-runtime-private-alpha-local-execution-design.md) for diagnostics-only design checkpoint documenting prerequisites, env gates, supervision, shutdown, failure modes, rollback, and validation before any live local Tor execution.

CI-safe check:

```sh
./scripts/ltor-prototype.sh tor-runtime-private-alpha-local-execution-design-check
```

Session diagnostics: `BrowserSession::tor_runtime_private_alpha_local_execution_design_diagnostics()`.

### Tor runtime private-alpha local execution gate (private alpha)

See [tor-runtime-private-alpha-local-execution-gate.md](tor-runtime-private-alpha-local-execution-gate.md) for diagnostics-only final gate before any live local Tor execution.

CI-safe check:

```sh
./scripts/ltor-prototype.sh tor-runtime-private-alpha-local-execution-gate-check
```

Session diagnostics: `BrowserSession::tor_runtime_private_alpha_local_execution_gate_diagnostics()`.

### Tor runtime private-alpha local spawn dry-run (private alpha)

See [tor-runtime-private-alpha-local-spawn-dry-run.md](tor-runtime-private-alpha-local-spawn-dry-run.md) for diagnostics-only spawn planning report (label-only executable/args; no spawn; no raw paths).

CI-safe check:

```sh
./scripts/ltor-prototype.sh tor-runtime-private-alpha-local-spawn-dry-run-check
```

Session diagnostics: `BrowserSession::tor_runtime_private_alpha_local_spawn_dry_run_diagnostics()`.

### Tor runtime private-alpha local spawn opt-in implementation (private alpha)

See [tor-runtime-private-alpha-local-spawn-opt-in-implementation.md](tor-runtime-private-alpha-local-spawn-opt-in-implementation.md) for diagnostics-only implementation boundary (inert in CI/default; live capability unreachable by default).

CI-safe check:

```sh
./scripts/ltor-prototype.sh tor-runtime-private-alpha-local-spawn-opt-in-implementation-check
```

Session diagnostics: `BrowserSession::tor_runtime_private_alpha_local_spawn_opt_in_implementation_diagnostics()`.

### Tor runtime private-alpha local spawn manual command (private alpha)

See [tor-runtime-private-alpha-local-spawn-manual-command.md](tor-runtime-private-alpha-local-spawn-manual-command.md) for diagnostics-only manual command/planning scaffold (inert in CI/default; blocked by default; live capability unreachable by default).

CI-safe check:

```sh
./scripts/ltor-prototype.sh tor-runtime-private-alpha-local-spawn-manual-command-check
```

Session diagnostics: `BrowserSession::tor_runtime_private_alpha_local_spawn_manual_command_diagnostics()`.

### Tor runtime private-alpha local spawn manual command review (private alpha)

See [tor-runtime-private-alpha-local-spawn-manual-command-review.md](tor-runtime-private-alpha-local-spawn-manual-command-review.md) for diagnostics-only review of the manual command layer and upstream prerequisites (inert in CI/default; not ready for live spawn; command remains blocked by default).

CI-safe check:

```sh
./scripts/ltor-prototype.sh tor-runtime-private-alpha-local-spawn-manual-command-review-check
```

Session diagnostics: `BrowserSession::tor_runtime_private_alpha_local_spawn_manual_command_review_diagnostics()`.

### Tor runtime private-alpha local spawn preflight checks (private alpha)

See [tor-runtime-private-alpha-local-spawn-preflight-checks.md](tor-runtime-private-alpha-local-spawn-preflight-checks.md) for diagnostics-only preflight review before any future gated manual spawn path (inert in CI/default; not ready for live spawn; command remains blocked by default).

CI-safe check:

```sh
./scripts/ltor-prototype.sh tor-runtime-private-alpha-local-spawn-preflight-checks-check
```

Session diagnostics: `BrowserSession::tor_runtime_private_alpha_local_spawn_preflight_checks_diagnostics()`.

### Tor runtime private-alpha local spawn live-guard review (private alpha)

See [tor-runtime-private-alpha-local-spawn-live-guard-review.md](tor-runtime-private-alpha-local-spawn-live-guard-review.md) for diagnostics-only live-guard review before any future gated manual spawn path (inert in CI/default; spawn blocked by live guard; not ready for live spawn; command remains blocked by default).

CI-safe check:

```sh
./scripts/ltor-prototype.sh tor-runtime-private-alpha-local-spawn-live-guard-review-check
```

Session diagnostics: `BrowserSession::tor_runtime_private_alpha_local_spawn_live_guard_review_diagnostics()`.

### Tor runtime private-alpha local spawn final manual review (private alpha)

See [tor-runtime-private-alpha-local-spawn-final-manual-review.md](tor-runtime-private-alpha-local-spawn-final-manual-review.md) for diagnostics-only final manual review consolidating live-guard review and all upstream prerequisites (inert in CI/default; does not authorize live spawn; spawn blocked by live guard; command remains blocked by default).

CI-safe check:

```sh
./scripts/ltor-prototype.sh tor-runtime-private-alpha-local-spawn-final-manual-review-check
```

Session diagnostics: `BrowserSession::tor_runtime_private_alpha_local_spawn_final_manual_review_diagnostics()`.

### Tor runtime private-alpha local spawn actual opt-in scaffold (private alpha)

See [tor-runtime-private-alpha-local-spawn-actual-opt-in-scaffold.md](tor-runtime-private-alpha-local-spawn-actual-opt-in-scaffold.md) for first actual opt-in spawn boundary scaffold (inert in CI/default; does not authorize live spawn; live path not exercised in CI; spawn blocked by default).

CI-safe check:

```sh
./scripts/ltor-prototype.sh tor-runtime-private-alpha-local-spawn-actual-opt-in-scaffold-check
```

Session diagnostics: `BrowserSession::tor_runtime_private_alpha_local_spawn_actual_opt_in_scaffold_diagnostics()`.

### Tor runtime private-alpha local spawn live code review (private alpha)

See [tor-runtime-private-alpha-local-spawn-live-code-review.md](tor-runtime-private-alpha-local-spawn-live-code-review.md) for diagnostics-only live code review before any future live spawn code branch (inert in CI/default; does not authorize live spawn; no live code added; spawn blocked by default).

CI-safe check:

```sh
./scripts/ltor-prototype.sh tor-runtime-private-alpha-local-spawn-live-code-review-check
```

Session diagnostics: `BrowserSession::tor_runtime_private_alpha_local_spawn_live_code_review_diagnostics()`.

### Tor runtime private-alpha live spawn planning (private alpha)

See [tor-runtime-private-alpha-live-spawn-planning.md](tor-runtime-private-alpha-live-spawn-planning.md) for diagnostics-only live spawn planning before any future live spawn implementation branch (inert in CI/default; plans requirements/failure/rollback only; does not authorize live spawn; no live code added).

CI-safe check:

```sh
./scripts/ltor-prototype.sh tor-runtime-private-alpha-live-spawn-planning-check
```

Session diagnostics: `BrowserSession::tor_runtime_private_alpha_live_spawn_planning_diagnostics()`.

### Tor runtime private-alpha live spawn implementation gate (private alpha)

See [tor-runtime-private-alpha-live-spawn-implementation-gate.md](tor-runtime-private-alpha-live-spawn-implementation-gate.md) for final diagnostics-only implementation gate before any future live Tor process spawn branch (inert in CI/default; blocks spawn by default; does not authorize live spawn; no live code added).

CI-safe check:

```sh
./scripts/ltor-prototype.sh tor-runtime-private-alpha-live-spawn-implementation-gate-check
```

Session diagnostics: `BrowserSession::tor_runtime_private_alpha_live_spawn_implementation_gate_diagnostics()`.

### Tor runtime private-alpha local process spawn opt-in (private alpha)

See [tor-runtime-private-alpha-local-process-spawn-opt-in.md](tor-runtime-private-alpha-local-process-spawn-opt-in.md) for first guarded local Tor process spawn opt-in scaffold (inert in CI/default; spawn blocked by default; structural boundary only; does not authorize browsing).

CI-safe check:

```sh
./scripts/ltor-prototype.sh tor-runtime-private-alpha-local-process-spawn-opt-in-check
```

Session diagnostics: `BrowserSession::tor_runtime_private_alpha_local_process_spawn_opt_in_diagnostics()`.

### Tor runtime private-alpha process handle lifecycle (private alpha)

See [tor-runtime-private-alpha-process-handle-lifecycle.md](tor-runtime-private-alpha-process-handle-lifecycle.md) for process handle lifecycle scaffold (inert in CI/default; no real handle; ownership blocked by default; does not authorize browsing).

CI-safe check:

```sh
./scripts/ltor-prototype.sh tor-runtime-private-alpha-process-handle-lifecycle-check
```

Session diagnostics: `BrowserSession::tor_runtime_private_alpha_process_handle_lifecycle_diagnostics()`.

### Tor runtime private-alpha stdout/stderr capture (private alpha)

See [tor-runtime-private-alpha-stdout-stderr-capture.md](tor-runtime-private-alpha-stdout-stderr-capture.md) for stdout/stderr capture and redaction scaffold (inert in CI/default; capture inactive; sanitized summaries only; does not authorize browsing or readiness from live output).

CI-safe check:

```sh
./scripts/ltor-prototype.sh tor-runtime-private-alpha-stdout-stderr-capture-check
```

Session diagnostics: `BrowserSession::tor_runtime_private_alpha_stdout_stderr_capture_diagnostics()`.

### Tor runtime private-alpha bootstrap progress parser (private alpha)

See [tor-runtime-private-alpha-bootstrap-progress-parser.md](tor-runtime-private-alpha-bootstrap-progress-parser.md) for bootstrap progress parser scaffold (inert in CI/default; fake non-live samples only; progress informational only; does not authorize browsing or readiness from live output).

CI-safe check:

```sh
./scripts/ltor-prototype.sh tor-runtime-private-alpha-bootstrap-progress-parser-check
```

Session diagnostics: `BrowserSession::tor_runtime_private_alpha_bootstrap_progress_parser_diagnostics()`.

### Tor runtime private-alpha readiness from bootstrap (private alpha)

See [tor-runtime-private-alpha-readiness-from-bootstrap.md](tor-runtime-private-alpha-readiness-from-bootstrap.md) for readiness-from-bootstrap scaffold (inert in CI/default; fake non-live samples only; fake readiness informational only; does not authorize browsing, live readiness, or CEF proxy apply).

CI-safe check:

```sh
./scripts/ltor-prototype.sh tor-runtime-private-alpha-readiness-from-bootstrap-check
```

Session diagnostics: `BrowserSession::tor_runtime_private_alpha_readiness_from_bootstrap_diagnostics()`.

### Tor runtime private-alpha shutdown cleanup (private alpha)

See [tor-runtime-private-alpha-shutdown-cleanup.md](tor-runtime-private-alpha-shutdown-cleanup.md) for shutdown cleanup scaffold (inert in CI/default; cleanup planned only; shutdown/kill paths inactive; does not authorize browsing or CEF proxy apply).

CI-safe check:

```sh
./scripts/ltor-prototype.sh tor-runtime-private-alpha-shutdown-cleanup-check
```

Session diagnostics: `BrowserSession::tor_runtime_private_alpha_shutdown_cleanup_diagnostics()`.

### Tor runtime private-alpha live launch manual validation (private alpha)

See [tor-runtime-private-alpha-live-launch-manual-validation.md](tor-runtime-private-alpha-live-launch-manual-validation.md) for live launch manual validation checkpoint (inert in CI/default; diagnostics/check-only; consolidates live-spawn chain; does not authorize live spawn, readiness, browsing, or CEF proxy apply).

CI-safe check:

```sh
./scripts/ltor-prototype.sh tor-runtime-private-alpha-live-launch-manual-validation-check
```

Session diagnostics: `BrowserSession::tor_runtime_private_alpha_live_launch_manual_validation_diagnostics()`.

### Tor runtime private-alpha live spawn execution opt-in (private alpha)

See [tor-runtime-private-alpha-live-spawn-execution-opt-in.md](tor-runtime-private-alpha-live-spawn-execution-opt-in.md) for live spawn execution opt-in gate (inert in CI/default; execution boundary blocked by default; does not authorize browsing or CEF proxy apply).

See [tor-runtime-private-alpha-live-spawn-execution-implementation.md](tor-runtime-private-alpha-live-spawn-execution-implementation.md) for the first narrowly gated local Tor spawn implementation (planner diagnostics/check-only; gated `Command::spawn` compiled out of test builds and blocked without explicit private-alpha opt-in; does not connect, apply CEF proxy, or unlock browsing). CI-safe check: `./scripts/ltor-prototype.sh tor-runtime-private-alpha-live-spawn-execution-implementation-check`. Session diagnostics: `BrowserSession::tor_runtime_private_alpha_live_spawn_execution_implementation_diagnostics()`.

See [tor-runtime-private-alpha-live-process-handle-capture.md](tor-runtime-private-alpha-live-process-handle-capture.md) for safe modeling of the process handle after gated live spawn (planner diagnostics/check-only; gated capture compiled out of test builds and blocked without live spawn; sanitized metadata only). CI-safe check: `./scripts/ltor-prototype.sh tor-runtime-private-alpha-live-process-handle-capture-check`. Session diagnostics: `BrowserSession::tor_runtime_private_alpha_live_process_handle_capture_diagnostics()`.

See [tor-runtime-private-alpha-live-output-capture.md](tor-runtime-private-alpha-live-output-capture.md) for sanitized bounded stdout/stderr summaries after captured handle (planner diagnostics/check-only; gated capture compiled out of test builds; no bootstrap readiness parse; no raw output in diagnostics). CI-safe check: `./scripts/ltor-prototype.sh tor-runtime-private-alpha-live-output-capture-check`. Session diagnostics: `BrowserSession::tor_runtime_private_alpha_live_output_capture_diagnostics()`.

See [tor-runtime-private-alpha-live-bootstrap-readiness.md](tor-runtime-private-alpha-live-bootstrap-readiness.md) for diagnostic bootstrap readiness from sanitized output capture only (planner diagnostics/check-only; gated readiness compiled out of test builds; requires `Bootstrapped 100%` in sanitized lines; does not authorize CEF proxy or browsing). CI-safe check: `./scripts/ltor-prototype.sh tor-runtime-private-alpha-live-bootstrap-readiness-check`. Session diagnostics: `BrowserSession::tor_runtime_private_alpha_live_bootstrap_readiness_diagnostics()`.

See [tor-runtime-private-alpha-live-shutdown-cleanup.md](tor-runtime-private-alpha-live-shutdown-cleanup.md) for placeholder shutdown cleanup after captured handle (planner diagnostics/check-only; gated cleanup compiled out of test builds; no signal/kill/wait/delete on this branch; captured handle required; arbitrary PID denied). CI-safe check: `./scripts/ltor-prototype.sh tor-runtime-private-alpha-live-shutdown-cleanup-check`. Session diagnostics: `BrowserSession::tor_runtime_private_alpha_live_shutdown_cleanup_diagnostics()`.

See [cef-tor-proxy-apply-gated-live-readiness.md](cef-tor-proxy-apply-gated-live-readiness.md) for CEF proxy-apply gate after private-alpha live Tor readiness (planner diagnostics/check-only; gated function compiled out of test builds; no live CEF proxy apply or browsing unlock). CI-safe check: `./scripts/ltor-prototype.sh cef-tor-proxy-apply-gated-live-readiness-check`. Session diagnostics: `BrowserSession::cef_tor_proxy_apply_gated_live_readiness_diagnostics()`.

See [cef-external-browsing-tor-gated-unlock.md](cef-external-browsing-tor-gated-unlock.md) for external browsing unlock eligibility gated on both private-alpha live Tor readiness and the CEF proxy-apply gate (planner diagnostics/check-only; gated function compiled out of test builds; fails closed without prerequisites; no browsing unlock, CEF proxy apply, or mutation APIs). CI-safe check: `./scripts/ltor-prototype.sh cef-external-browsing-tor-gated-unlock-check`. Session diagnostics: `BrowserSession::cef_external_browsing_tor_gated_unlock_diagnostics()`.

See [private-alpha-tor-browsing-smoke-test.md](private-alpha-tor-browsing-smoke-test.md) for the manual/private-alpha Tor browsing smoke-test readiness path after live Tor readiness, the CEF proxy-apply gate, and external browsing Tor-gated unlock eligibility (planner diagnostics/check-only; manual function compiled out of test builds; fails closed without prerequisites; CI network-free; no automated network/DNS/leak/SOCKS/control-port tests). CI-safe check: `./scripts/ltor-prototype.sh private-alpha-tor-browsing-smoke-test-check`. Session diagnostics: `BrowserSession::private_alpha_tor_browsing_smoke_test_diagnostics()`.

See [private-alpha-network-leak-manual-validation.md](private-alpha-network-leak-manual-validation.md) for the manual/private-alpha network leak validation checklist readiness path after Tor browsing smoke-test readiness (planner diagnostics/check-only; manual function compiled out of test builds; fails closed without smoke-test readiness; CI network-free; no automated network/DNS/IP/WebRTC/leak/SOCKS/control-port tests; DNS/proxy/WebRTC warnings preserved). CI-safe check: `./scripts/ltor-prototype.sh private-alpha-network-leak-manual-validation-check`. Session diagnostics: `BrowserSession::private_alpha_network_leak_manual_validation_diagnostics()`.

See [private-alpha-tor-runtime-safety-review.md](private-alpha-tor-runtime-safety-review.md) for the diagnostics/check-only safety review of the full private-alpha Tor runtime chain before packaging (summarizes upstream manual/fail-closed state; CI network-free; no live Tor launch, proxy apply, browsing unlock, network/leak automation, signing, or release automation; DNS/proxy/WebRTC warnings preserved). CI-safe check: `./scripts/ltor-prototype.sh private-alpha-tor-runtime-safety-review-check`. Session diagnostics: `BrowserSession::private_alpha_tor_runtime_safety_review_diagnostics()`.

See [macos-private-alpha-tor-enabled-package.md](macos-private-alpha-tor-enabled-package.md) for macOS private-alpha Tor-enabled package planning after the safety review (diagnostics/check-only; private-alpha packaging planning only; no signing, notarization, release automation, Tor/CEF bundling, or live execution; public release not ready). CI-safe check: `./scripts/ltor-prototype.sh macos-private-alpha-tor-enabled-package-check`. Session diagnostics: `BrowserSession::macos_private_alpha_tor_enabled_package_diagnostics()`.

See [private-alpha-local-package-manual-validation.md](private-alpha-local-package-manual-validation.md) for private-alpha local package manual validation after macOS package planning (diagnostics/check-only; private-alpha local package manual validation only; no signing, notarization, release automation, Tor/CEF bundling, or live execution; public release not ready). CI-safe check: `./scripts/ltor-prototype.sh private-alpha-local-package-manual-validation-check`. Session diagnostics: `BrowserSession::private_alpha_local_package_manual_validation_diagnostics()`.

See [private-alpha-usage.md](private-alpha-usage.md) for private-alpha usage guidance for developers and testers (doc-check only; experimental prototype; manual validation required; developer-supplied Tor and external CEF SDK; not a public release). CI-safe check: `./scripts/ltor-prototype.sh private-alpha-usage-docs-check`.

See [private-alpha-release-readiness-review.md](private-alpha-release-readiness-review.md) for the private-alpha release-readiness review after the documentation chain (doc-check only; public release not ready by default; release blockers documented). CI-safe check: `./scripts/ltor-prototype.sh private-alpha-release-readiness-review-check`.

See [private-alpha-distribution-blockers.md](private-alpha-distribution-blockers.md) for the private-alpha distribution blockers checklist after the release-readiness review (doc-check only; public release blocked). CI-safe check: `./scripts/ltor-prototype.sh private-alpha-distribution-blockers-check`.

See [private-alpha-final-review-notes.md](private-alpha-final-review-notes.md) for final private-alpha review notes before local package/runbook validation (doc-check only; ready for local runbook planning; public release not ready). CI-safe check: `./scripts/ltor-prototype.sh private-alpha-final-review-notes-check`.

See [private-alpha-local-package-runbook.md](private-alpha-local-package-runbook.md) for the practical local private-alpha package validation runbook (doc-check only; manual validation required; public release not ready). CI-safe check: `./scripts/ltor-prototype.sh private-alpha-local-package-runbook-check`.

See [private-alpha-local-package-validation-results.md](private-alpha-local-package-validation-results.md) for the local package validation-results scaffold (doc-check only; results default NOT RUN; public release not ready). CI-safe check: `./scripts/ltor-prototype.sh private-alpha-local-package-validation-results-check`.

See [private-alpha-local-package-first-run-notes.md](private-alpha-local-package-first-run-notes.md) for the local package first-run notes scaffold (doc-check only; first run default NOT RUN; public release not ready). CI-safe check: `./scripts/ltor-prototype.sh private-alpha-local-package-first-run-notes-check`.

See [private-alpha-local-app-confirmation.md](private-alpha-local-app-confirmation.md) for the local app confirmation checkpoint (doc-check only; default NOT CONFIRMED; public release not ready). CI-safe check: `./scripts/ltor-prototype.sh private-alpha-local-app-confirmation-check`.

See [private-alpha-manual-run-attempt.md](private-alpha-manual-run-attempt.md) for the manual run attempt checkpoint (doc-check only; run default NOT RUN; public release not ready). CI-safe check: `./scripts/ltor-prototype.sh private-alpha-manual-run-attempt-check`.

See [private-alpha-manual-run-results.md](private-alpha-manual-run-results.md) for honest manual run results (app NOT CONFIRMED; Tor/CEF BLOCKED without local prerequisites; public release not ready). CI-safe check: `./scripts/ltor-prototype.sh private-alpha-manual-run-results-check`.

See [private-alpha-local-env-setup-guide.md](private-alpha-local-env-setup-guide.md) for the local environment setup guide (doc-check only; setup default NOT RUN/PENDING; public release not ready). CI-safe check: `./scripts/ltor-prototype.sh private-alpha-local-env-setup-guide-check`.

See [private-alpha-local-env-validation-results.md](private-alpha-local-env-validation-results.md) for honest local environment validation results (Tor/CEF BLOCKED without prerequisites; app NOT CONFIRMED; public release not ready). CI-safe check: `./scripts/ltor-prototype.sh private-alpha-local-env-validation-results-check`.

See [private-alpha-local-cef-env-wire-up.md](private-alpha-local-cef-env-wire-up.md) for local CEF environment wire-up (doc-check only; `LTOR_CEF_ROOT` default BLOCKED; public release not ready). CI-safe check: `./scripts/ltor-prototype.sh private-alpha-local-cef-env-wire-up-check`.

See [private-alpha-local-tor-env-wire-up.md](private-alpha-local-tor-env-wire-up.md) for local Tor environment wire-up (doc-check only; `tor`/`LTOR_TOR_BINARY` default BLOCKED; public release not ready). CI-safe check: `./scripts/ltor-prototype.sh private-alpha-local-tor-env-wire-up-check`.

See [private-alpha-local-env-recheck.md](private-alpha-local-env-recheck.md) for combined local environment recheck (honest recording; Tor/CEF BLOCKED; env NOT READY; app NOT CONFIRMED; public release not ready). CI-safe check: `./scripts/ltor-prototype.sh private-alpha-local-env-recheck-check`.

See [private-alpha-local-env-blocker-resolution-plan.md](private-alpha-local-env-blocker-resolution-plan.md) for local environment blocker-resolution plan (ordered CEF/Tor prerequisite resolution; public release not ready). CI-safe check: `./scripts/ltor-prototype.sh private-alpha-local-env-blocker-resolution-plan-check`.

See [private-alpha-local-env-blocker-follow-up.md](private-alpha-local-env-blocker-follow-up.md) for local environment blocker follow-up (honest recording; no blockers resolved; app-run retry blocked; public release not ready). CI-safe check: `./scripts/ltor-prototype.sh private-alpha-local-env-blocker-follow-up-check`.

See [private-alpha-local-prereq-install-notes.md](private-alpha-local-prereq-install-notes.md) for local prerequisite install notes (developer-supplied Tor/CEF setup outside repo; public release not ready). See [private-alpha-local-prereq-blocked-record.md](private-alpha-local-prereq-blocked-record.md) for prerequisite blocked record (prerequisites still BLOCKED; app-run retry blocked). See [private-alpha-local-prereq-local-setup-guide.md](private-alpha-local-prereq-local-setup-guide.md) for local prerequisite setup guide (manual Tor/CEF configuration outside repo). See [private-alpha-local-prereq-setup-status-record.md](private-alpha-local-prereq-setup-status-record.md) for prerequisite setup status record (prerequisites still BLOCKED; app-run retry blocked). See [private-alpha-local-prereq-manual-action-checklist.md](private-alpha-local-prereq-manual-action-checklist.md) for prerequisite manual action checklist (doc-check only; manual Tor/CEF actions outside repo; public release not ready). See [private-alpha-local-prereq-action-status-record.md](private-alpha-local-prereq-action-status-record.md) for prerequisite action status record (prerequisites still BLOCKED; app-run retry blocked). See [private-alpha-local-prereq-final-blocked-summary.md](private-alpha-local-prereq-final-blocked-summary.md) for prerequisite final blocked summary (pause app-run work; prerequisites still BLOCKED). See [private-alpha-local-prereq-recheck.md](private-alpha-local-prereq-recheck.md) for prerequisite recheck (Tor/CEF PASS; app NOT CONFIRMED; public release not ready). See [private-alpha-local-app-run-retry.md](private-alpha-local-app-run-retry.md) for the app-run retry record (app run ATTEMPTED; Keychain prompt DENIED; app closed on its own; Tor not launched; app NOT CONFIRMED; public release not ready). CI-safe checks: `./scripts/ltor-prototype.sh private-alpha-local-prereq-install-notes-check`, `./scripts/ltor-prototype.sh private-alpha-local-prereq-blocked-record-check`, `./scripts/ltor-prototype.sh private-alpha-local-prereq-local-setup-guide-check`, `./scripts/ltor-prototype.sh private-alpha-local-prereq-setup-status-record-check`, `./scripts/ltor-prototype.sh private-alpha-local-prereq-manual-action-checklist-check`, `./scripts/ltor-prototype.sh private-alpha-local-prereq-action-status-record-check`, `./scripts/ltor-prototype.sh private-alpha-local-prereq-final-blocked-summary-check`, `./scripts/ltor-prototype.sh private-alpha-local-prereq-recheck-check`, `./scripts/ltor-prototype.sh private-alpha-local-app-run-retry-check`.

CI-safe check:

```sh
./scripts/ltor-prototype.sh tor-runtime-private-alpha-live-spawn-execution-opt-in-check
```

Session diagnostics: `BrowserSession::tor_runtime_private_alpha_live_spawn_execution_opt_in_diagnostics()`.

## Native Shell

The native runtime scaffold (`NativeRuntimeShell`) prints a **prototype status dashboard** at startup. Tor lifecycle remains locked by default (`can_browse: false`). Local readiness wiring can advance action-gate and start-page reporting when an explicit status file opt-in reports ready — still without spawning Tor or enabling unrestricted browsing.

### Native runtime planning summary

`ltor-native-bridge` exposes `NativeTorRuntimeSummary` for Tor runtime **planning** state (distinct from live Tor lifecycle status in `tor_status.json`):

- Generator: `cargo run -p ltor-native-bridge --bin ltor-tor-runtime-summary`
- JSON output: `apps/desktop/native/generated/tor_runtime_summary.json`
- C++ bridge: `tor_runtime_bridge.cpp` loads the summary at startup
- Startup report includes Tor runtime planning with `internal_reason_code` and a safe user message (inside the prototype status dashboard)

Default CI/checkout values:

- `runtime_enabled_by_env: false`
- `tor_binary_configured: false`
- `tor_binary_detected: false`
- `tor_binary_path_label: not_configured`
- `socks_endpoint: 127.0.0.1:9050`
- `tor_spawn_enabled: false`
- `launch_phase: disabled`
- `internal_reason_code: runtime_disabled`
- `process_id_present: false`

The shell does **not** mark Tor ready from runtime planning alone. Browsing lock remains the default; explicit local readiness (`LTOR_TOR_READINESS_FROM_STATUS=1`) or future live supervision may report ready.

### Tor-gated start page

When browsing is locked, `start_page_summary.json` provides:

- page state (`locked_waiting_for_tor` by default in CI)
- embedded Tor status, runtime planning, and enforcement summaries
- sample navigation gate decision (`tor_not_ready`)
- safe title/message and placeholder action labels
- experimental disclaimer without guaranteed-anonymity claims

Generator: `cargo run -p ltor-native-bridge --bin ltor-start-page-summary`

The React UI renders the same summaries in `StatusDashboard.tsx` (static snapshots; no runtime bridge). See `docs/visible-prototype.md`.

## Future Work

- Passive Tor binary/config detection scaffold (`feature/tor-binary-detection-scaffold` — see `docs/tor-runtime-supervision-plan.md`)
- Tor bootstrap readiness scaffold (`feature/tor-bootstrap-readiness-scaffold` — planning labels only; no control-port connection in normal validation)
- CEF Tor proxy settings scaffold (`feature/cef-tor-proxy-settings-scaffold` — planned SOCKS5 flags only; not applied to command line)
- Tor-readiness gated runtime scaffold (`feature/tor-readiness-gated-runtime-scaffold` — CEF proxy apply and external browsing blocked until Tor readiness; Tor not launched)
- Opt-in local Tor launch scaffold (`feature/tor-runtime-opt-in-local-launch-scaffold` — local Tor launch blocked by default; explicit opt-in required; no bundled Tor binary)
- Opt-in Tor launch command scaffold (`feature/tor-runtime-opt-in-launch-command` — explicit command/planning path for private-alpha manual validation; disabled by default; no Tor spawn in CI/default runtime)
- Tor runtime manual validation plan (`feature/tor-runtime-manual-validation-plan` — docs/diagnostics/check-only local validation checklist; no Tor spawn; no network tests)
- Tor runtime readiness status command (`feature/tor-runtime-readiness-status-command` — diagnostics-only readiness/gating report; no Tor spawn; no network/DNS/leak tests)
- CEF navigation/policy hooks scaffold (`feature/cef-navigation-policy-hooks` — locked scaffold; external browsing disabled)
- CEF download permission policy scaffold (`feature/cef-download-permission-policy` — default-deny; downloads blocked by policy)
- CEF popup/new-window policy scaffold (`feature/cef-popup-window-policy` — default-deny; popups/new windows blocked by policy)
- CEF JavaScript dialog policy scaffold (`feature/cef-javascript-dialog-policy` — default auto-dismiss; dialogs blocked by policy)
- CEF context menu policy scaffold (`feature/cef-context-menu-policy` — default suppress; context menus blocked by policy)
- CEF DevTools/inspection policy scaffold (`feature/cef-devtools-policy` — default deny; DevTools/inspect/remote debugging blocked by policy)
- CEF clipboard policy scaffold (`feature/cef-clipboard-policy` — default deny; clipboard read/write/copy/cut/paste blocked by policy)
- CEF file dialog policy scaffold (`feature/cef-file-dialog-policy` — default deny; open/save/upload/directory dialogs blocked by policy)
- CEF permission request policy scaffold (`feature/cef-permission-request-policy` — default deny; geolocation/media/device/notification permissions blocked by policy)
- CEF media device policy scaffold (`feature/cef-media-device-policy` — default deny; camera/microphone/capture/enumeration/getUserMedia blocked by policy)
- CEF printing policy scaffold (`feature/cef-printing-policy` — default deny; print dialog/preview/print-to-PDF/system printer blocked by policy)
- CEF SSL/certificate policy scaffold (`feature/cef-ssl-certificate-policy-scaffold` — default fail-closed; certificate bypass/exceptions/TLS fallback blocked by policy)
- CEF request/resource policy scaffold (`feature/cef-request-resource-policy-scaffold` — default deny; external/clearnet/WebSocket/WebRTC/subresource requests blocked by policy)
- CEF cookie policy scaffold (`feature/cef-cookie-policy-scaffold` — default deny; cookie reads/writes/persistence/third-party/manager access blocked by policy)
- CEF cache/storage policy scaffold (`feature/cef-cache-storage-policy-scaffold` — default deny; persistent disk cache/localStorage/IndexedDB/Cache Storage API/third-party storage blocked by policy)
- CEF service-worker policy scaffold (`feature/cef-service-worker-policy-scaffold` — default deny; service-worker registration/fetch interception/background sync/push notifications blocked by policy)
- CEF extension policy scaffold (`feature/cef-extension-policy-scaffold` — default deny; extension loading/install/permissions/content scripts/native messaging blocked by policy)
- Implement Tor runtime supervision per `docs/tor-runtime-supervision-plan.md`
- spawn and supervise Tor when app-managed launch mode is implemented
- parse bootstrap progress from Tor control port
- connect `TorProcessManager::start()` to validated launch plans
- stream live status to `tor_status.json` and the React UI
- regenerate `tor_runtime_summary.json` during app startup when env-based planning is enabled

## Private-Alpha Tor Launch Manual Opt-In Plan

Downstream planning (does not launch Tor): [private-alpha-tor-launch-manual-opt-in-plan.md](private-alpha-tor-launch-manual-opt-in-plan.md) documents the future human-attended manual opt-in Tor launch sequence, preflight checks, pass/fail criteria, and evidence template. Tor launch remains **NOT ATTEMPTED** on planning branches. See also [private-alpha-tor-launch-readiness-review.md](private-alpha-tor-launch-readiness-review.md). A later human-attended gated live attempt recorded minimal `tor --version` SUCCESS only — see [private-alpha-tor-launch-live-attempt-record.md](private-alpha-tor-launch-live-attempt-record.md) and [private-alpha-tor-launch-minimal-success-record.md](private-alpha-tor-launch-minimal-success-record.md). Tor bootstrap remains **NOT CONFIRMED**; public release remains **BLOCKED**. Bootstrap readiness planning: [private-alpha-tor-bootstrap-readiness-plan.md](private-alpha-tor-bootstrap-readiness-plan.md). Daemon lifecycle scaffold (planning-only): [private-alpha-tor-daemon-lifecycle-scaffold.md](private-alpha-tor-daemon-lifecycle-scaffold.md). Bootstrap manual attempt plan: [private-alpha-tor-bootstrap-manual-attempt-plan.md](private-alpha-tor-bootstrap-manual-attempt-plan.md) (PLANNED / NOT PERFORMED). Output-capture scaffold: [private-alpha-tor-bootstrap-output-capture-scaffold.md](private-alpha-tor-bootstrap-output-capture-scaffold.md) (SCAFFOLDED / NOT LIVE ACTIVE). Shutdown/cleanup scaffold: [private-alpha-tor-daemon-shutdown-cleanup-scaffold.md](private-alpha-tor-daemon-shutdown-cleanup-scaffold.md) (SCAFFOLDED / NOT LIVE ACTIVE). Bootstrap attempt harness scaffold: [private-alpha-tor-bootstrap-attempt-harness-scaffold.md](private-alpha-tor-bootstrap-attempt-harness-scaffold.md) (SCAFFOLDED / LIVE BLOCKED). Harness manual run plan: [private-alpha-tor-bootstrap-harness-manual-run-plan.md](private-alpha-tor-bootstrap-harness-manual-run-plan.md) (PLANNED / NOT PERFORMED). Live-enable scaffold: [private-alpha-tor-bootstrap-live-enable-scaffold.md](private-alpha-tor-bootstrap-live-enable-scaffold.md) (SCAFFOLDED / NOT EXECUTED). Manual run record: [private-alpha-tor-bootstrap-manual-run-record.md](private-alpha-tor-bootstrap-manual-run-record.md) (**FAIL BLOCKED** — missing live bootstrap run implementation; next: live-run-command-scaffold).


## Path A Validated Private-Alpha App Note

Path A v0.1.1 private-alpha validated app: `docs/v0.1.1-path-a-release-upload-preflight.md` (`PREPARED`, `9d73902d801759568e60c9ae02e0104915854543b86bfda17f4bde5dc7c746fd`, `path_a_v0_1_1_tor_proxy_ready_browsing_enabled_private_alpha`, no upload/GitHub Release yet, no signing/notarization, `socks5://127.0.0.1:9050` + `MAP * ~NOTFOUND , EXCLUDE localhost,EXCLUDE 127.0.0.1`, no fallback/bypass/control port, Google CAPTCHA expected, external leak tests NOT RUN, final human approval required).

Path B controlled leak/release validation required before upload decision: `docs/v0.1.1-path-b-controlled-leak-and-release-validation.md` (`PREPARED`, `path_b_v0_1_1_controlled_leak_tests_not_run`, manual tests NOT RUN by default, no upload/GitHub Release yet, release remains blocked until human review). Path C signing/notarization is optional later if Apple Developer account is available (`docs/v0.1.1-path-c-apple-developer-signing-notarization-plan.md`).

> **Superseded artifact note:** Previous validated Path A artifact `a7067bdb83c15c8d0c6e04f4be453f1cb2fe32c85023e97ef4db0f7041736690` superseded by `9d73902d801759568e60c9ae02e0104915854543b86bfda17f4bde5dc7c746fd` (status recovery fix, see `docs/v0.1.1-path-b-status-recovery-blocker.md: FIXED`) — do not upload `a7067bdb83c15c8d0c6e04f4be453f1cb2fe32c85023e97ef4db0f7041736690` as final release candidate. Current Path B candidate is `9d73902d801759568e60c9ae02e0104915854543b86bfda17f4bde5dc7c746fd`.

> **v0.1.2 readiness:** See `docs/v0.1.2-private-alpha-readiness-batch.md` (`PREPARED`, no upload/release/visibility/signing, `lethe://home` plan, fail-closed plan, tester handoff `9d739...`, Apple signing readiness planning only, no credentials) — current v0.1.1 release artifact SHA remains `9d73902d801759568e60c9ae02e0104915854543b86bfda17f4bde5dc7c746fd`, v0.1.1 remains private alpha, no new release in this branch.
