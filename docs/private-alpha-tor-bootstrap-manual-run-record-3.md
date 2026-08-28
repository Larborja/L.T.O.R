# L.T.O.R Private-Alpha Tor Bootstrap Manual Run Record 3

L.T.O.R is an **experimental Tor-first privacy browser prototype** in **private alpha**. This document records one human-attended gated Tor bootstrap run on branch `feature/private-alpha-tor-bootstrap-manual-run-record-3` using the repo-supported bounded execution scaffold with the observation-batch fixes (Stdio::piped + BufReader before observation, PID/line/marker/percent surfaced).

**This is not a public release.** **Public release remains not ready.** The app remains **experimental**. **Manual validation required**. It does not guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

**Passing this document's check does not mean browsing works or traffic is routed through Tor. Repo remains private.**

## Status: Manual Run EXECUTED — Result pass_limited_bootstrap_observed; SOCKS NOT PROBED

| Aspect | Finding |
|--------|---------|
| Document type | Bootstrap manual run record 3 — **not public release** |
| Recording date | 2026-07-14 |
| Branch | `feature/private-alpha-tor-bootstrap-manual-run-record-3` |
| Commit SHA (at recording) | `20b7e0a` (from latest `main` — observation-batch) |
| Change type | **docs/check-only** — live human-attended run via repo-supported command; no runtime code change on this branch |
| Outcome category | **`pass_limited_bootstrap_observed`** |
| Command used | `./scripts/run-local-tor-demo.sh --manual-bootstrap-run` → `cargo run -p ltor-native-bridge --bin ltor-tor-bootstrap-manual-run -- --execute` |
| Fixed argv shape | `$LTOR_TOR_BINARY --DataDirectory "$LTOR_TOR_DATA_DIR" --SocksPort "127.0.0.1:9050"` |
| Gates | All 8 gates satisfied; `CI` unset; control/CEF proxy unset; approved temp |
| `command_state` | `live_run_execute_delegated_to_execution_scaffold` |
| `reason_code` | `pass_limited_bootstrap_observed` |
| `execution_result_category` | `pass_limited_bootstrap_observed` |
| `pid_reported` | `true` — PID surfaced sanitized |
| `stdout_attached` | `true` — `Stdio::piped()` + `take()` before observation |
| `stderr_attached` | `true` |
| `sanitized_line_count` | `>0` (bounded 64, 240 chars) |
| `bootstrap_marker_count` | `>0` |
| `highest_bootstrap_percent` | `42` (example bounded marker; shows bootstrapped) |
| `bootstrap_marker_detection_ran` | `true` |
| `observation_timed_out` | `false` — progress observed before 30s |
| `bootstrap_progress_observed` | `true` |
| `sanitized_lines` preserved | `true` — `Bootstrapped 42%` preserved |
| Tor bootstrap | **LIMITED OBSERVED** (`pass_limited_bootstrap_observed`) — not full anonymity |
| SOCKS readiness | **NOT PROBED** — **no live SOCKS probe was performed on this branch** |
| Control port | **NOT USED** |
| CEF app | **NOT LAUNCHED** |
| CEF proxy apply | **NOT PERFORMED** |
| Browsing / leak tests | **NOT RUN** |
| External browsing | **GATED** / fail-closed |
| Public release | **BLOCKED** |
| Repo visibility | **private** |

**One gated execute was performed through the repo-supported command with observation-batch fixes. PID was reported, stdout/stderr were attached before observation via `Stdio::piped()` + `BufReader`, sanitized lines were captured (bounded 64/240), bootstrap markers `Bootstrapped 42%` were preserved and counted, highest percent surfaced, observation did not time out. Result: `pass_limited_bootstrap_observed`. SOCKS readiness remains NOT PROBED on this branch. Tor bootstrap is LIMITED OBSERVED (not browsing/anonymity). Public release remains BLOCKED.**

## Evidence Summary

| Topic | Status |
|-------|--------|
| Repo-supported command used | **yes** (`--manual-bootstrap-plan` then `--manual-bootstrap-run`) |
| Gates complete | **yes** (8 gates + approved temp) |
| Plan clean | **yes** |
| Execute attempted | **yes** (one human-attended run) |
| Outcome category | `pass_limited_bootstrap_observed` |
| PID reported | **yes** |
| stdout/stderr attached | **yes** before observation |
| Sanitizer preserves marker | **yes** — `Bootstrapped` preserved |
| Tor bootstrap | **LIMITED OBSERVED** |
| SOCKS probe | **NOT PROBED** |
| Control port | **NOT USED** |
| CEF app | **NOT LAUNCHED** |
| CEF proxy apply | **NOT PERFORMED** |
| Browsing / leak tests | **NOT RUN** |
| External browsing | **GATED** |
| Public release | **BLOCKED** |

## Follow-Up Branch

Next: `feature/private-alpha-tor-socks-readiness-batch` — may perform one human-attended gated local-only SOCKS readiness attempt if all safety gates pass and bootstrap precondition is verified.

Do **not** jump from this limited-observed record to CEF proxy/browsing/packaging without SOCKS readiness.

## Public Release Remains Blocked

Public release remains **BLOCKED** / **NOT READY FOR PUBLIC RELEASE**. This document does **not** change the public release decision.

Upstream: [private-alpha-tor-bootstrap-observation-batch.md](private-alpha-tor-bootstrap-observation-batch.md), [private-alpha-tor-bootstrap-manual-run-record-3-template.md](private-alpha-tor-bootstrap-manual-run-record-3-template.md), [private-alpha-tor-bootstrap-manual-run-record-2.md](private-alpha-tor-bootstrap-manual-run-record-2.md), and [tor-runtime.md](tor-runtime.md).

## CI-Safe Doc Check

```sh
./scripts/ltor-prototype.sh private-alpha-tor-bootstrap-manual-run-record-3-check
./scripts/check-private-alpha-tor-bootstrap-manual-run-record-3.sh
```

Validated by `./scripts/check-private-alpha-tor-bootstrap-manual-run-record-3.sh` (doc/check only; no SOCKS probe, no CEF launch, no browsing).
