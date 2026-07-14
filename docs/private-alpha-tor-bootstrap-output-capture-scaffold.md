# L.T.O.R Private-Alpha Tor Bootstrap Output Capture Scaffold

L.T.O.R is an **experimental Tor-first privacy browser prototype** in **private alpha**. This document describes the **bounded sanitized Tor bootstrap output-capture scaffold** — planning + synthetic-line sanitizer only — needed before a human-attended bootstrap attempt can safely observe daemon stdout/stderr. It does **not** launch Tor, start a Tor network daemon, attach to a live process stream, connect to Tor, query the control port, probe SOCKS, apply CEF proxy settings, launch the CEF app, or unlock browsing.

**This is not a public release.** **Public release remains not ready.** The app remains **experimental**. **Manual validation required**. It does not guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

**Passing this document's check does not mean Tor bootstrap works, output capture is live, browsing works, or traffic is routed through Tor.**

## Status: Output Capture SCAFFOLDED / NOT LIVE ACTIVE

| Aspect | Finding |
|--------|---------|
| Document type | Output-capture scaffold — **not public release** |
| Recording date | 2026-07-14 |
| Change type | **Rust/runtime scaffold + docs/check** — planning + synthetic sanitizer only |
| Minimal `tor --version` spawn | remains **LIMITED CONFIRMED** (upstream) |
| Daemon lifecycle | remains **SCAFFOLDED / NOT LIVE CONFIRMED** |
| Output capture | **SCAFFOLDED / NOT LIVE ACTIVE** |
| Bootstrap manual attempt | remains **PLANNED / NOT PERFORMED** |
| Tor bootstrap | **NOT CONFIRMED** |
| SOCKS readiness | **NOT CONFIRMED** |
| Control port | **NOT USED** |
| CEF app | **NOT LAUNCHED** |
| CEF proxy apply | **NOT PERFORMED** |
| External browsing | **GATED** / fail-closed |
| Public release | **BLOCKED** |

**Live process output capture remains inactive by default and in CI. Tor bootstrap remains NOT CONFIRMED. Public release remains BLOCKED.**

## Why This Scaffold Exists

[private-alpha-tor-bootstrap-manual-attempt-plan.md](private-alpha-tor-bootstrap-manual-attempt-plan.md) requires bounded sanitized stdout/stderr observation before a PASS LIMITED bootstrap record is possible. This branch adds:

1. Capture classification states
2. Env-gated capture *planning* that never activates live capture
3. Bounded line length / line count sanitizer for synthetic lines
4. Bootstrap-progress marker detection without authorizing readiness

It does **not** perform a live bootstrap attempt and does **not** call `Command::spawn`.

## Capture States / Types

| State | Meaning on this branch |
|-------|-------------------------|
| `capture_not_configured` | Required planning inputs missing |
| `capture_gated_blocked` | Explicit opt-in / bootstrap / manual / live-execute / control / CEF-proxy gates fail |
| `capture_planned` | Bounds/sanitizer planned; live capture still blocked |
| `capture_not_started` | Default diagnostics stage; no live capture started |
| `capture_bounded` | Future live capture must respect max lines/length |
| `capture_sanitized` | Future live lines must pass sanitizer |
| `bootstrap_progress_not_observed` | Synthetic (or future) lines lack bootstrap markers |
| `bootstrap_progress_observed` | Synthetic (or future) sanitized line shows `Bootstrapped N%` |
| `capture_timeout_planned` | Timeout must be recorded if no bootstrap progress within a bounded window |

Even when all planning gates pass, the scaffold returns `capture_planned_live_capture_blocked` and sets `live_capture_active: false`.

## Sanitization And Bounding Behavior

| Bound | Value |
|-------|-------|
| Max line length | `240` characters |
| Max line count | `64` lines |

Sanitizer behavior (synthetic lines in tests; same rules intended for future live observation):

- truncate over-long lines (append `...`)
- redact absolute path-like tokens to `<redacted_path:basename>`
- redact password/token/cookie/authorization-like substrings to `<redacted_secret>`
- preserve safe bootstrap progress markers such as `Bootstrapped N%`
- never store raw sensitive logs as diagnostics payloads
- never stream secrets
- never query control port or probe SOCKS

## Env Gates Considered (Future Live Use)

| Gate | Role |
|------|------|
| `LTOR_RUN_TOR_RUNTIME_TESTS=1` | Primary explicit opt-in |
| `LTOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTE=1` | Live execute gate (planning field) |
| `LTOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_ATTEMPT=1` | Dedicated bootstrap attempt gate |
| `LTOR_PRIVATE_ALPHA_MANUAL_VALIDATION_ACKNOWLEDGED=1` | Human-attended acknowledgement |
| `LTOR_TOR_CONTROL_PORT` | Must remain **unset** |
| `LTOR_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS` | Must remain **unset** |
| `CI` | Must remain **unset** for any future live path |

Default and CI remain no-spawn / no-live-capture. This scaffold never calls `Command::spawn`.

## Rust Surface

- Module: `crates/ltor-tor/src/private_alpha_tor_bootstrap_output_capture_scaffold.rs`
- Plan: `plan_tor_runtime_private_alpha_tor_bootstrap_output_capture_scaffold()`
- Evaluate: `evaluate_private_alpha_tor_bootstrap_output_capture_plan(...)`
- Sanitize: `sanitize_private_alpha_tor_bootstrap_output_line(...)` / `classify_and_sanitize_private_alpha_tor_bootstrap_output_lines(...)`
- Session: `BrowserSession::tor_runtime_private_alpha_tor_bootstrap_output_capture_scaffold_diagnostics()`
- Tests use `ClearedTorRuntimeTestEnv` and operate on **synthetic lines only** — they do **not** spawn Tor

## What Remains Blocked / Not Confirmed

| Topic | Status |
|-------|--------|
| Live output capture | **NOT LIVE ACTIVE** / blocked |
| Live Tor daemon start | **SCAFFOLDED / NOT LIVE CONFIRMED** |
| Tor bootstrap | **NOT CONFIRMED** |
| SOCKS readiness | **NOT CONFIRMED** |
| Control port use | **NOT USED** |
| CEF app | **NOT LAUNCHED** |
| CEF proxy apply | **NOT PERFORMED** |
| External browsing | **GATED** |
| Public release | **BLOCKED** |

## Follow-Up Branch

Recommended next branch: `feature/private-alpha-tor-daemon-shutdown-cleanup-scaffold`

**Downstream:** The shutdown/cleanup scaffold was added in [private-alpha-tor-daemon-shutdown-cleanup-scaffold.md](private-alpha-tor-daemon-shutdown-cleanup-scaffold.md) (SCAFFOLDED / NOT LIVE ACTIVE). Next recommended: `feature/private-alpha-tor-bootstrap-attempt-harness-scaffold`.

**Further downstream:** The bootstrap attempt harness scaffold is documented in [private-alpha-tor-bootstrap-attempt-harness-scaffold.md](private-alpha-tor-bootstrap-attempt-harness-scaffold.md) (SCAFFOLDED / LIVE BLOCKED). The harness manual run plan is in [private-alpha-tor-bootstrap-harness-manual-run-plan.md](private-alpha-tor-bootstrap-harness-manual-run-plan.md) (PLANNED / NOT PERFORMED). The live-enable scaffold is in [private-alpha-tor-bootstrap-live-enable-scaffold.md](private-alpha-tor-bootstrap-live-enable-scaffold.md) (SCAFFOLDED / NOT EXECUTED).

Alternatives:

- `feature/private-alpha-tor-bootstrap-attempt-harness-scaffold` if output capture + shutdown can combine safely
- `feature/private-alpha-tor-bootstrap-output-sanitizer-hardening` if more sanitization is needed first

Do **not** jump from this scaffold to browsing, proxy apply, SOCKS probe, or leak validation.

## Public Release Remains Blocked

Public release remains **BLOCKED** / **NOT READY FOR PUBLIC RELEASE**. This document does **not** change the public release decision.

Upstream: [private-alpha-tor-bootstrap-manual-attempt-plan.md](private-alpha-tor-bootstrap-manual-attempt-plan.md), [private-alpha-tor-daemon-lifecycle-scaffold.md](private-alpha-tor-daemon-lifecycle-scaffold.md), [private-alpha-tor-bootstrap-readiness-plan.md](private-alpha-tor-bootstrap-readiness-plan.md), [tor-runtime.md](tor-runtime.md).

## CI-Safe Doc Check

```sh
./scripts/ltor-prototype.sh private-alpha-tor-bootstrap-output-capture-scaffold-check
```

Validated by `./scripts/check-private-alpha-tor-bootstrap-output-capture-scaffold.sh` (scaffold/check only; no Tor launch, connect, control port, SOCKS probe, CEF launch, app open, network, signing, notarization, packaging, publishing, downloading, or release actions).
