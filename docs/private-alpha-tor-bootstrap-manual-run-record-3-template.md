# L.T.O.R Private-Alpha Tor Bootstrap Manual Run Record 3 — Template

L.T.O.R is an **experimental Tor-first privacy browser prototype** in **private alpha**. This document is a **template** for the next human-attended gated Tor bootstrap run. It is **docs/check-only** until the run is performed on branch `feature/private-alpha-tor-bootstrap-manual-run-record-3`. It does **not** run live Tor itself, launch the CEF app, apply CEF proxy settings, unlock browsing, probe SOCKS, query the control port, or run network/leak tests.

**This is not a public release.** **Public release remains not ready.** The app remains **experimental**. **Manual validation required**. It does not guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

**Passing this document's check does not mean Tor bootstrap works, SOCKS readiness is confirmed, browsing works, or traffic is routed through Tor. Repo remains private.**

## Status: Manual Run Record 3 TEMPLATE — NOT YET RUN; Tor Bootstrap NOT CONFIRMED

| Aspect | Finding |
|--------|---------|
| Document type | Bootstrap manual run record 3 — **template only** — **not public release** |
| Branch | `feature/private-alpha-tor-bootstrap-manual-run-record-3` (future) |
| Template branch | `feature/private-alpha-tor-bootstrap-observation-batch` |
| Commit SHA | `TBD` (to be filled when run branch executes) |
| Change type | **docs/check-only** — template; no live Tor |
| Previous run outcome | **`inconclusive_no_output`** (`inconclusive`) — see [private-alpha-tor-bootstrap-observe-failure-record.md](private-alpha-tor-bootstrap-observe-failure-record.md) |
| Observation batch | [private-alpha-tor-bootstrap-observation-batch.md](private-alpha-tor-bootstrap-observation-batch.md) — pipes attached before observation, PID/line count surfaced |
| Live run on this template branch | **NOT RUN** — **no live run was performed on this branch** |
| Tor bootstrap | **NOT CONFIRMED** — **Tor bootstrap remains NOT CONFIRMED until a later human-attended record branch** |
| SOCKS readiness | **NOT CONFIRMED** / **NOT PROBED** — **no SOCKS readiness was checked** |
| Control port | **NOT USED** |
| CEF app | **NOT LAUNCHED** |
| CEF proxy apply | **NOT PERFORMED** |
| Browsing / leak tests | **NOT RUN** |
| External browsing | **GATED** / fail-closed |
| Public release | **BLOCKED** |
| Repo visibility | **private** — repo remains **private** |

**Previous run outcome was `inconclusive_no_output`. This template branch fixes observation/reporting only and prepares the next human-attended manual run record. No live run was performed on this template branch. Tor bootstrap remains NOT CONFIRMED until a later human-attended record branch.**

## Commands To Be Used (When Run)

Plan (CI-safe dry-run; perform first):

```sh
./scripts/run-local-tor-demo.sh --manual-bootstrap-plan
```

Execute (exactly one human-attended run after clean plan):

```sh
./scripts/run-local-tor-demo.sh --manual-bootstrap-run
```

Underlying binary (delegated by script):

```sh
cargo run -p ltor-native-bridge --bin ltor-tor-bootstrap-manual-run -- --execute
```

Fixed argv shape only (no shell, no arbitrary args, no control-port arg):

```sh
$LTOR_TOR_BINARY --DataDirectory "$LTOR_TOR_DATA_DIR" --SocksPort "127.0.0.1:9050"
```

**No explicit Tor logging args are added in the observation batch.** See [private-alpha-tor-bootstrap-observation-batch.md](private-alpha-tor-bootstrap-observation-batch.md) Batch 3 for the decision and what the next run will prove.

**Raw Tor direct / ad-hoc shell daemon start: must be avoided.**

## Gates To Be Used (All Must Be Satisfied)

| Gate | Required state |
|------|----------------|
| `LTOR_RUN_TOR_RUNTIME_TESTS` | `1` |
| `LTOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTE` | `1` |
| `LTOR_PRIVATE_ALPHA_MANUAL_VALIDATION_ACKNOWLEDGED` | `1` |
| `LTOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_ATTEMPT` | `1` |
| `LTOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_ENABLE` | `1` |
| `LTOR_TOR_BINARY` | developer path; executable; non-bundled |
| `LTOR_TOR_DATA_DIR` | fresh approved temp containing `ltor-tor-runtime` |
| `LTOR_TOR_SOCKS_HOST` | `127.0.0.1` |
| `LTOR_TOR_SOCKS_PORT` | `9050` |
| `LTOR_TOR_CONTROL_PORT` | **unset** |
| `LTOR_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS` | **unset** |
| `CI` | **unset** |
| CEF app | **not launched** |
| External browsing | **locked / fail-closed** |

## Evidence Fields To Record (Fill When Run Branch Executes)

| Field | Value To Record (TBD) | Example / Allowed Values |
|-------|------------------------|--------------------------|
| UTC window | `TBD` | `2026-07-14T06:34:05Z — 06:34:36Z` |
| `command_state` | `TBD` | `live_run_execute_delegated_to_execution_scaffold` |
| `reason_code` | `TBD` | `pass_limited_bootstrap_observed` / `inconclusive_no_bootstrap_marker` / `inconclusive_no_output` / `fail_start` / `fail_shutdown` / `fail_safety` |
| `execution_result_category` | `TBD` | `pass_limited_bootstrap_observed` / `inconclusive` / `fail_observe` / `fail_start` / `fail_shutdown` / `fail_safety` |
| `pid` | `TBD` | `Option<u32>` — PID assigned or `None` |
| `pid_reported` | `TBD` | `true` / `false` |
| `stdout_attached` | `TBD` | `true` / `false` — whether stdout pipe was `Stdio::piped()` + `take()` |
| `stderr_attached` | `TBD` | `true` / `false` — whether stderr pipe was `Stdio::piped()` + `take()` |
| `bootstrap_marker_detection_ran` | `TBD` | `true` / `false` |
| `sanitized_line_count` | `TBD` | `usize` — 0..64 |
| `bootstrap_marker_count` | `TBD` | `usize` |
| `highest_bootstrap_percent` | `TBD` | `Option<u8>` — e.g., `42`, `100`, or `None` |
| `observation_timed_out` | `TBD` | `true` / `false` |
| `bootstrap_progress_observed` | `TBD` | `true` / `false` |
| `observation_bound_secs` | `TBD` | `30` |
| `max_captured_lines` | `TBD` | `64` |
| `max_line_len` | `TBD` | `240` |
| `control_port_used` | `TBD` | `false` (must remain `false`) |
| `socks_port_probed` | `TBD` | `false` (must remain `false`) |
| `cef_proxy_apply_performed` | `TBD` | `false` (must remain `false`) |
| `external_browsing_unlocked` | `TBD` | `false` (must remain `false`) |
| `live_capture_active` | `TBD` | `true` / `false` |
| `live_shutdown_active` | `TBD` | `true` / `false` |
| `live_cleanup_active` | `TBD` | `true` / `false` |
| `process_signal_sent` | `TBD` | `true` / `false` |
| `data_dir_removal_attempted` | `TBD` | `true` / `false` |
| `sanitized_lines` (bounded excerpt) | `TBD` | up to 64 lines, max 240 chars each, redacted |
| `final_category` | `TBD` | `pass_limited_bootstrap_observed` / `inconclusive_no_bootstrap_marker` / `inconclusive_no_output` / `fail_start` / `fail_shutdown` / `fail_safety` |

**Do not fill in fake live results on the template branch.** Leave as `TBD` until the human-attended run branch executes one gated run.

## Strict Safety (Template Must Preserve)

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
- Do not claim Tor bootstrap, SOCKS readiness, browsing, leak safety, anonymity, production readiness, or public release readiness.

## Next-Run Checklist

Before executing the next human-attended run, the operator must confirm:

```sh
./scripts/check-private-alpha-tor-bootstrap-observation-batch.sh
./scripts/check-private-alpha-tor-bootstrap-manual-run-record-3-template.sh
./scripts/run-local-tor-demo.sh --manual-bootstrap-plan
```

All must be `OK`/`CI-safe` and show gates ready. Do **not** run `./scripts/run-local-tor-demo.sh --manual-bootstrap-run` on the template branch.

## Follow-Up Branches

- `feature/private-alpha-tor-bootstrap-manual-run-record-3` — perform one human-attended gated `--manual-bootstrap-run` and record evidence using this template
- If `pass_limited_bootstrap_observed`, then `feature/private-alpha-tor-socks-readiness-batch` (still no CEF/browsing)

## Public Release Remains Blocked

Public release remains **BLOCKED** / **NOT READY FOR PUBLIC RELEASE**. Downloadable app/release remains blocked until Tor bootstrap, SOCKS readiness, CEF proxy, app smoke test, and packaging warnings are validated later.

Upstream: [private-alpha-tor-bootstrap-observation-batch.md](private-alpha-tor-bootstrap-observation-batch.md), [private-alpha-tor-bootstrap-observe-failure-record.md](private-alpha-tor-bootstrap-observe-failure-record.md), [private-alpha-tor-bootstrap-live-run-execution-scaffold.md](private-alpha-tor-bootstrap-live-run-execution-scaffold.md), and [tor-runtime.md](tor-runtime.md).

## CI-Safe Doc Check

```sh
./scripts/ltor-prototype.sh private-alpha-tor-bootstrap-manual-run-record-3-template-check
./scripts/check-private-alpha-tor-bootstrap-manual-run-record-3-template.sh
```

Validated by `./scripts/check-private-alpha-tor-bootstrap-manual-run-record-3-template.sh` (doc/check only; no Tor launch, no SOCKS probe, no CEF launch, no browsing, no network, no signing, no release).
