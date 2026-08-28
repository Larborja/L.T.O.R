# L.T.O.R Private-Alpha Tor Bootstrap Observation Batch

L.T.O.R is an **experimental Tor-first privacy browser prototype** in **private alpha**. This document describes a **safe batch of Tor-bootstrap observation improvements** that fix reporting without performing a live Tor run. Default runtime, CI, session diagnostics, and tests never spawn Tor. The live path remains gated and compiled out of test builds.

**This is not a public release.** **Public release remains not ready.** The app remains **experimental**. **Manual validation required**. It does not guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

**Passing this document's check does not mean Tor bootstrap works, SOCKS readiness is confirmed, browsing works, or traffic is routed through Tor. Repo remains private. Downloadable app/release remains blocked until Tor bootstrap, SOCKS readiness, CEF proxy, app smoke test, and packaging warnings are validated later.**

## Status: Observation Batch COMPLETED — No Live Run; Tor Bootstrap NOT CONFIRMED

| Aspect | Finding |
|--------|---------|
| Document type | Tor bootstrap observation batch — **not public release** |
| Recording date | 2026-07-14 |
| Branch | `feature/private-alpha-tor-bootstrap-observation-batch` |
| Commit SHA (at recording) | `18efb6e` (from latest `main` — merge of observe-failure-record) |
| Change type | **Runtime/bin scaffold + docs/check** — observation fix/reporting; no live run |
| Previous manual run branch | `feature/private-alpha-tor-bootstrap-manual-run-record-2` |
| Previous run outcome | **`inconclusive_no_output`** (`inconclusive`) — no PID/no sanitized lines/no markers in ~30s |
| This branch live run performed | **NO** — **no live run was performed on this branch** |
| This branch fixes observation/reporting only | **YES** — **this branch fixes observation/reporting only** |
| This branch prepares next human-attended manual run record | **YES** — **this branch prepares the next human-attended manual run record** |
| Tor bootstrap | **NOT CONFIRMED** — **Tor bootstrap remains NOT CONFIRMED until a later human-attended record branch** |
| SOCKS readiness | **NOT CONFIRMED** / **NOT PROBED** — **no SOCKS readiness was checked** |
| Control port | **NOT USED** |
| CEF app | **NOT LAUNCHED** |
| CEF proxy apply | **NOT PERFORMED** |
| Browsing / leak tests | **NOT RUN** |
| External browsing | **GATED** / fail-closed |
| Public release | **BLOCKED** — **downloadable app/release remains blocked until Tor bootstrap, SOCKS readiness, CEF proxy, app smoke test, and packaging warnings are validated later** |
| Repo visibility | **private** — repo remains **private** |

**Previous run outcome was `inconclusive_no_output`. This branch fixes observation/reporting only. This branch prepares the next human-attended manual run record. No live run was performed on this branch. Tor bootstrap remains NOT CONFIRMED until a later human-attended record branch. No SOCKS readiness was checked. Control port was not used. CEF app was not launched. CEF proxy was not applied. Browsing/leak tests were not run. External browsing remains gated/fail-closed. Public release remains blocked. Repo remains private.**

## Batches Included

This branch combines several related Tor-bootstrap observation tasks into one reviewable batch without jumping to SOCKS readiness, CEF proxy apply, browsing, packaging, GitHub release, public visibility, or rename work.

### Batch 1 — Output Observation Fix

- Ensure future live execution uses `Stdio::piped()` for stdout and stderr.
- Ensure stdout/stderr pipes are taken before any observation wait (`child.stdout.take()` / `child.stderr.take()`).
- Attach bounded reader threads before waiting for bootstrap markers (`thread::spawn` + `BufReader`).
- Use `BufReader` or equivalent bounded line reading (`BufReader::new(stdout)` / `stderr` + `lines().flatten()`).
- Preserve sanitizer behavior (`classify_and_sanitize_private_alpha_tor_bootstrap_output_lines`).
- Preserve max 64 lines and max 240 chars per line (`DEFAULT_TOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_RUN_EXECUTION_SCAFFOLD_MAX_LINES == 64`, `MAX_LINE_LEN == 240`).
- Preserve 30-second observation bound (`MAX_OBSERVATION_SECS == 30`) unless docs/checks justify a tiny change — no change in this batch.
- Surface timeout/inconclusive state clearly (`observation_timed_out`, `inconclusive_no_output`).

Implementation: `crates/ltor-tor/src/private_alpha_tor_bootstrap_live_run_execution_scaffold.rs:838-865` uses `Stdio::piped()` for both streams, takes pipes before `deadline` loop, spawns `BufReader` threads with `max_lines` guard, and preserves sanitizer.

### Batch 2 — PID/Output-Count Surfacing

Surface (sanitized/bounded, no raw dumps):

- PID if assigned (`pid: Option<u32>`, `pid_reported: bool` via `child.id()`).
- Sanitized output line count (`sanitized_line_count: usize`).
- Whether stdout/stderr were attached (`stdout_attached: bool`, `stderr_attached: bool` via `child.stdout.is_some()` / `is_some()` before `take()`).
- Whether bootstrap marker detection ran (`bootstrap_marker_detection_ran: bool` — true after `classify_and_sanitize`).
- Whether observation timed out (`observation_timed_out: bool` — `!bootstrap_progress_observed`).
- Whether shutdown/cleanup ran (`live_shutdown_active`, `live_cleanup_active`, `data_dir_removal_attempted`, `process_signal_sent`).
- Bootstrap marker count (`bootstrap_marker_count: usize` via `count_bootstrap_markers`).
- Highest bootstrap percent observed (`highest_bootstrap_percent: Option<u8>` via `extract_highest_bootstrap_percent` + `parse_bootstrap_percent`).

All output remains sanitized and bounded (max 64 lines, max 240 chars, `inconclusive_no_output` path preserved).

### Batch 3 — Explicit Tor Logging Decision

Fixed argv remains:

```sh
$LTOR_TOR_BINARY --DataDirectory "$LTOR_TOR_DATA_DIR" --SocksPort "127.0.0.1:9050"
```

**Decision: No explicit Tor logging args added on this branch.**

Why:

- Current bounded execution already uses `Stdio::piped()` + `BufReader` + sanitizer that preserves `Bootstrapped N%`; the previous `inconclusive_no_output` is most likely explained by pipes/attachment timing rather than missing log level.
- Adding `--Log notice stdout` would be the smallest safe addition if future evidence shows bootstrap lines never reach stdout/stderr without it, but it would enlarge the fixed argv (5 → 7 elements) and require doc/check updates.
- To keep the argv minimal and to prove the current pipe/sanitizer path first, this batch does **not** add arbitrary user-provided args, does **not** add control port, does **not** add SOCKS probe, and does **not** add CEF/proxy/browser/network/leak testing.

What the next human-attended run will prove:

- Whether `inconclusive_no_output` disappears with the Batch 1/2 pipe + surfacing fixes alone.
- If the next run still shows `inconclusive_no_output` with attached pipes and zero sanitized lines, the following branch should add the smallest safe hardcoded logging addition (`--Log notice stdout`) bounded, documented, and checked — without touching SOCKS/CEF/browsing.

Code comment documents this at `crates/ltor-tor/src/private_alpha_tor_bootstrap_live_run_execution_scaffold.rs:60-68`.

### Batch 4 — Manual-Run Record-3 Template

Added `docs/private-alpha-tor-bootstrap-manual-run-record-3-template.md` — docs/check template for the next human-attended run record. Ready to record:

- command used (`./scripts/run-local-tor-demo.sh --manual-bootstrap-run`)
- gates used (all 8 gates + approved temp)
- PID assigned or not (`pid_reported`, `pid`)
- stdout/stderr attached or not (`stdout_attached`, `stderr_attached`)
- sanitized line count (`sanitized_line_count`)
- bootstrap marker count (`bootstrap_marker_count`)
- highest bootstrap percent observed (`highest_bootstrap_percent`)
- timeout or success (`observation_timed_out`, `bootstrap_progress_observed`)
- shutdown/cleanup result (`live_shutdown_active`, `live_cleanup_active`, `process_signal_sent`, `data_dir_removal_attempted`)
- final category: `pass_limited_bootstrap_observed` / `inconclusive_no_bootstrap_marker` (maps to `fail_observe`) / `inconclusive_no_output` / `fail_start` / `fail_shutdown` / `fail_safety`

Template does **not** fill in fake live results. This branch must not run live Tor.

Validated by `./scripts/check-private-alpha-tor-bootstrap-manual-run-record-3-template.sh` (doc/check only).

### Batch 5 — Next-Run Checklist

Added `scripts/check-private-alpha-tor-bootstrap-observation-batch.sh` and `scripts/check-private-alpha-tor-bootstrap-manual-run-record-3-template.sh` plus prototype commands:

- `./scripts/ltor-prototype.sh private-alpha-tor-bootstrap-observation-batch-check`
- `./scripts/ltor-prototype.sh private-alpha-tor-bootstrap-manual-run-record-3-template-check`

The observation-batch check verifies docs/checks, command availability (`ltor-tor-bootstrap-manual-run --plan`), safety wording, fixed argv shape, `Stdio::piped()` + `BufReader` + `take()` ordering, sanitizer preserves `Bootstrapped`, and that the next run is still gated (no Tor launch, no SOCKS probe, no CEF launch, no browsing, no network calls).

This branch must not perform the live run (`./scripts/run-local-tor-demo.sh --manual-bootstrap-run` is **not** run). Safe smoke only: `./scripts/run-local-tor-demo.sh --manual-bootstrap-plan` (CI-safe).

## What Remains NOT CONFIRMED / Blocked

| Topic | Status |
|-------|--------|
| Tor bootstrap | **NOT CONFIRMED** |
| SOCKS readiness | **NOT CONFIRMED** / **NOT PROBED** |
| Control port | **NOT USED** |
| CEF app | **NOT LAUNCHED** |
| CEF proxy apply | **NOT PERFORMED** |
| Browsing / leak tests | **NOT RUN** |
| External browsing | **GATED** / fail-closed |
| Public release | **BLOCKED** |
| Repo visibility | **private** |
| Downloadable app/release | **BLOCKED** until Tor bootstrap, SOCKS readiness, CEF proxy, app smoke test, and packaging warnings are validated later |

## Strict Safety

- Do not launch live Tor in CI/tests/default runtime.
- Do not enable external browsing.
- Do not add direct clearnet fallback.
- Do not add proxy bypass.
- Do not weaken CEF default-deny policies.
- Do not use/read/write Keychain.
- Do not store secrets/passwords/tokens.
- Do not add custom crypto.
- Do not bundle Tor or CEF.
- Do not add Tor/CEF downloads/installers.
- Do not package, sign, notarize, publish, release, or change GitHub visibility.
- Keep public release blocked.
- Keep repo private.
- Do not rename L.T.O.R to Nox yet.
- Do not run live Tor.
- Do not launch CEF.
- Do not apply CEF proxy.
- Do not browse.
- Do not run IP/DNS/WebRTC/leak tests.
- Do not query Tor control port.
- Do not probe SOCKS.
- Do not bypass macOS protections.
- Do not claim Tor bootstrap, SOCKS readiness, browsing, leak safety, anonymity, production readiness, or public release readiness.

## Follow-Up Branch

Likely next branch: `feature/private-alpha-tor-bootstrap-manual-run-record-3` — human-attended gated `--manual-bootstrap-run` record using the fixed argv and surfaced fields (PID, line count, marker count, highest percent, timeout, shutdown).

After that, if bootstrap becomes LIMITED OBSERVED (`pass_limited_bootstrap_observed`), continue toward:

- `feature/private-alpha-tor-socks-readiness-batch`
- `feature/cef-tor-proxy-gated-readiness-batch`
- `feature/private-alpha-local-app-tor-proxy-smoke-batch`
- `feature/private-alpha-standalone-packaging-warning-batch`

The goal is to reach a downloadable private-alpha browser with clear warnings, then later make the repo open source. Do not skip the staged safety gates.

## CI-Safe Doc Checks

```sh
./scripts/ltor-prototype.sh private-alpha-tor-bootstrap-observation-batch-check
./scripts/ltor-prototype.sh private-alpha-tor-bootstrap-manual-run-record-3-template-check
./scripts/check-private-alpha-tor-bootstrap-observation-batch.sh
./scripts/check-private-alpha-tor-bootstrap-manual-run-record-3-template.sh
./scripts/run-local-tor-demo.sh --manual-bootstrap-plan
```

Validated by `./scripts/check-private-alpha-tor-bootstrap-observation-batch.sh` (doc/check only; no Tor launch, no SOCKS probe, no CEF launch, no browsing, no network, no signing, no release).

Downstream: [private-alpha-tor-bootstrap-manual-run-record-3.md](private-alpha-tor-bootstrap-manual-run-record-3.md) (`pass_limited_bootstrap_observed`), [private-alpha-tor-socks-readiness-batch.md](private-alpha-tor-socks-readiness-batch.md) (SOCKS readiness planned after `pass_limited_bootstrap_observed`, no probe), and [private-alpha-tor-socks-readiness-record-template.md](private-alpha-tor-socks-readiness-record-template.md).

Upstream: [private-alpha-tor-bootstrap-observe-failure-record.md](private-alpha-tor-bootstrap-observe-failure-record.md), [private-alpha-tor-bootstrap-manual-run-record-2.md](private-alpha-tor-bootstrap-manual-run-record-2.md), [private-alpha-tor-bootstrap-live-run-execution-scaffold.md](private-alpha-tor-bootstrap-live-run-execution-scaffold.md), [private-alpha-tor-bootstrap-live-run-command-scaffold.md](private-alpha-tor-bootstrap-live-run-command-scaffold.md), and [tor-runtime.md](tor-runtime.md).
