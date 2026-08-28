# L.T.O.R Private-Alpha Tor Bootstrap Manual Run Record 2

L.T.O.R is an **experimental Tor-first privacy browser prototype** in **private alpha**. This document honestly records one human-attended private-alpha Tor **bootstrap** manual run using the repo-supported bounded execution scaffold on branch `feature/private-alpha-tor-bootstrap-manual-run-record-2`. It is **docs/check-only** after the live attempt. It does **not** invent raw Tor commands, launch the CEF app, apply CEF proxy settings, unlock browsing, probe SOCKS, query the control port, or run network/leak tests.

**This is not a public release.** **Public release remains not ready.** The app remains **experimental**. **Manual validation required**. It does not guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

**Passing this document's check does not mean Tor bootstrap works, browsing works, or traffic is routed through Tor.**

## Status: Manual Run EXECUTED — Result INCONCLUSIVE; Tor Bootstrap NOT CONFIRMED

| Aspect | Finding |
|--------|---------|
| Document type | Bootstrap manual run record 2 — **not public release** |
| Recording date | 2026-07-14 |
| Branch | `feature/private-alpha-tor-bootstrap-manual-run-record-2` |
| Commit SHA (at recording) | `033015a` (from latest `main` / merge of execution scaffold) |
| Change type | **docs/check-only** — live human-attended run performed via existing repo-supported command; no runtime changes on this branch |
| Outcome category | **`inconclusive`** (`inconclusive_no_output`) |
| Plan mode | **clean** — all gates OK; `live_run_command_planned` |
| Execute attempted | **yes** — one human-attended run |
| Daemon start attempted | **yes** |
| Bootstrap progress observed | **no** |
| Sanitized output lines captured | **none** within observation bound |
| Tor bootstrap | **NOT CONFIRMED** |
| SOCKS readiness | **NOT CONFIRMED** / **NOT PROBED** |
| Control port | **NOT USED** |
| CEF app | **NOT LAUNCHED** |
| CEF proxy apply | **NOT PERFORMED** |
| External browsing | **GATED** / fail-closed |
| Network/leak/browser tests | **NOT RUN** |
| Raw Tor direct / ad-hoc daemon command | **NOT USED** (avoided) |
| Public release | **BLOCKED** |

**One gated execute was performed through the repo-supported command. The daemon start path reported success flags, but no sanitized stdout/stderr lines were captured within the 30s observation bound, so bootstrap markers were not observed. Tor bootstrap remains NOT CONFIRMED. Public release remains BLOCKED.**

## Operator Preflight (Performed)

Working tree was clean on branch from latest `main` (`033015a`). Env gates set as required:

| Gate | Value used (paths sanitized) |
|------|-------------------------------|
| `LTOR_RUN_TOR_RUNTIME_TESTS` | `1` |
| `LTOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTE` | `1` |
| `LTOR_PRIVATE_ALPHA_MANUAL_VALIDATION_ACKNOWLEDGED` | `1` |
| `LTOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_ATTEMPT` | `1` |
| `LTOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_ENABLE` | `1` |
| `LTOR_TOR_BINARY` | developer path under `ltor-local-prereqs/tor/tor/tor` — **executable confirmed** |
| `LTOR_TOR_DATA_DIR` | approved temp basename `ltor-tor-runtime.4ARzBR` — **directory existed** |
| `LTOR_TOR_SOCKS_HOST` | `127.0.0.1` |
| `LTOR_TOR_SOCKS_PORT` | `9050` |
| `LTOR_TOR_CONTROL_PORT` | **unset** |
| `LTOR_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS` | **unset** |
| `CI` | **unset** |
| CEF app | **not launched** |
| External browsing | **locked / fail-closed** |

Scaffold validation before live attempt (all passed):

- `./scripts/check-private-alpha-tor-bootstrap-live-run-execution-scaffold.sh`
- `./scripts/check-private-alpha-tor-bootstrap-live-run-command-scaffold.sh`
- `./scripts/check-private-alpha-tor-bootstrap-manual-run-record.sh`
- `./scripts/check-private-alpha-tor-bootstrap-live-enable-scaffold.sh`
- `./scripts/check-private-alpha-tor-bootstrap-harness-manual-run-plan.sh`
- `./scripts/check-private-alpha-tor-bootstrap-attempt-harness-scaffold.sh`

## Exact Commands Used

Plan (CI-safe dry-run; performed first):

```sh
./scripts/run-local-tor-demo.sh --manual-bootstrap-plan
```

Execute (exactly one human-attended run after clean plan):

```sh
./scripts/run-local-tor-demo.sh --manual-bootstrap-run
```

Underlying binary (delegated by the script):

```sh
cargo run -p ltor-native-bridge --bin ltor-tor-bootstrap-manual-run -- --execute
```

Fixed argv shape only (no shell, no arbitrary args, no control-port arg):

```sh
$LTOR_TOR_BINARY --DataDirectory "$LTOR_TOR_DATA_DIR" --SocksPort "127.0.0.1:9050"
```

**Raw Tor direct / ad-hoc shell daemon start: avoided.**

## Plan Result

| Field | Result |
|-------|--------|
| All gate preflight rows | **OK** |
| `command_state` | `live_run_command_planned` |
| `scaffold_state` | `live_command_planned_execution_scaffolded` |
| `live_command_planned` | `true` |
| `live_enable_ready` | `true` |
| `execute_attempted` | `false` |
| `daemon_start_attempted` | `false` |
| Control / SOCKS / CEF / browsing flags | all **false** |

Plan was clean. Execute was therefore allowed.

## Execute Result

| Field | Result |
|-------|--------|
| UTC window | started `2026-07-14T06:34:05Z`; ended `2026-07-14T06:34:36Z` (~31s; matches 30s observation + shutdown) |
| `command_state` | `live_run_execute_delegated_to_execution_scaffold` |
| `reason_code` | `inconclusive_no_output` |
| `execution_result_category` | **`inconclusive`** |
| Message | Tor daemon ran but no sanitized output lines were captured within the observation bound |
| `live_daemon_execution_implemented` | `true` |
| `execute_attempted` | `true` |
| `daemon_start_attempted` | `true` |
| `live_bootstrap_started` | `true` |
| `live_bootstrap_executed` | `true` |
| `bootstrap_progress_observed` | `false` |
| PID reported by harness | **not reported** / **n/a** |
| Sanitized bootstrap markers | **none** |
| Timeout / observation | observation bound elapsed **without** sanitized lines or bootstrap markers |
| macOS Gatekeeper / password / Keychain prompts | **none observed**; no bypass performed |
| `control_port_used` | `false` / **NOT USED** |
| `socks_port_probed` | `false` / **NOT PROBED** |
| `cef_proxy_apply_performed` | `false` / **NOT PERFORMED** |
| `external_browsing_unlocked` | `false` / **GATED** |
| CEF app launched | **false** / **NOT LAUNCHED** |
| Browser / leak / IP / DNS / WebRTC tests | **NOT RUN** |
| Public release | **BLOCKED** |

## Shutdown / Cleanup Result

| Field | Result |
|-------|--------|
| Owned-child shutdown | scaffold completed within bound (harness returned after ~31s without reporting `fail_shutdown`) |
| Stranded developer Tor process | **none observed** after run (`ps` showed no `ltor-local-prereqs/tor/tor/tor` child) |
| Data-dir listing after harness return | empty / already cleaned by scaffold cleanup path |
| Operator cleanup | approved temp `LTOR_TOR_DATA_DIR` basename `ltor-tor-runtime.4ARzBR` **removed** (marker-gated `rm -rf`) |
| Arbitrary path deletion | **not performed** |

## Evidence Summary

| Topic | Status |
|-------|--------|
| Repo-supported command used | **yes** (`--manual-bootstrap-plan` then `--manual-bootstrap-run`) |
| Gates complete | **yes** |
| Plan clean | **yes** |
| Execute attempted | **yes** (one run) |
| Outcome category | **`inconclusive`** |
| Tor bootstrap | **NOT CONFIRMED** |
| Limited bootstrap observed | **no** |
| Raw Tor avoided | **yes** |
| Control port | **NOT USED** |
| SOCKS | **NOT PROBED** |
| CEF app | **NOT LAUNCHED** |
| CEF proxy apply | **NOT PERFORMED** |
| Browsing / leak tests | **NOT RUN** |
| External browsing | **GATED** |
| Public release | **BLOCKED** |

## What Remains Unconfirmed / Blocked

| Topic | Status |
|-------|--------|
| Tor bootstrap | **NOT CONFIRMED** |
| SOCKS readiness | **NOT CONFIRMED** |
| Bootstrap marker evidence | **not observed** (inconclusive / no sanitized output) |
| Output-capture during live daemon run | needs follow-up investigation / hardening |
| Control port | **NOT USED** |
| CEF app | **NOT LAUNCHED** |
| CEF proxy apply | **NOT PERFORMED** |
| External browsing | **GATED** |
| Public release | **BLOCKED** |

## Follow-Up Branch

Recommended next branch: `feature/private-alpha-tor-bootstrap-observe-failure-record`

Investigate why the gated live spawn produced `inconclusive_no_output` (daemon start flags true, but no captured sanitized lines within 30s) without opening SOCKS/control/CEF/browsing.

**Downstream:** Observe-failure diagnosis recorded in [private-alpha-tor-bootstrap-observe-failure-record.md](private-alpha-tor-bootstrap-observe-failure-record.md) (`inconclusive_no_output` — no PID/no sanitized lines/no markers; Tor bootstrap NOT CONFIRMED; control port NOT USED; SOCKS NOT PROBED; CEF app NOT LAUNCHED; CEF proxy NOT PERFORMED; browsing/leak NOT RUN; external browsing GATED; public release BLOCKED). Observation batch and record-3 template are in [private-alpha-tor-bootstrap-observation-batch.md](private-alpha-tor-bootstrap-observation-batch.md) and [private-alpha-tor-bootstrap-manual-run-record-3-template.md](private-alpha-tor-bootstrap-manual-run-record-3-template.md) (no live run on template branch).

Alternatives:

- `feature/private-alpha-tor-bootstrap-output-capture-live-hardening` if capture plumbing is the primary suspect
- `feature/private-alpha-tor-bootstrap-limited-observation-record` only after a later run actually observes sanitized bootstrap markers

Do **not** jump from this inconclusive record to browsing, proxy apply, SOCKS probe, or leak validation.

## Public Release Remains Blocked

Public release remains **BLOCKED** / **NOT READY FOR PUBLIC RELEASE**. This document does **not** change the public release decision.

Upstream: [private-alpha-tor-bootstrap-live-run-execution-scaffold.md](private-alpha-tor-bootstrap-live-run-execution-scaffold.md), [private-alpha-tor-bootstrap-live-run-command-scaffold.md](private-alpha-tor-bootstrap-live-run-command-scaffold.md), [private-alpha-tor-bootstrap-manual-run-record.md](private-alpha-tor-bootstrap-manual-run-record.md), and [tor-runtime.md](tor-runtime.md).

## CI-Safe Doc Check

```sh
./scripts/ltor-prototype.sh private-alpha-tor-bootstrap-manual-run-record-2-check
./scripts/check-private-alpha-tor-bootstrap-manual-run-record-2.sh
```

Validated by `./scripts/check-private-alpha-tor-bootstrap-manual-run-record-2.sh` (doc/check only; no Tor launch, connect, control port, SOCKS probe, CEF launch, app open, network, signing, notarization, packaging, publishing, downloading, or release actions).
