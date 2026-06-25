# Runtime Integration

This document describes the **local runtime integration report** — a CI-safe summary that ties together native policy bridges, Tor/CEF planning state, the Tor-gated start page, and action-gate decisions.

## Purpose

Developers and future release notes need one place to see:

- what prototype components are wired today
- what remains pending before real browsing
- safe defaults (`tor_spawned: false`, `cef_runtime_active: false`, browsing locked)

The report does **not** start CEF, spawn Tor, run the UI dev server, or make network calls.

## Commands

From the repository root:

```sh
./scripts/run-local-runtime-integration.sh --check-only   # CI-safe validation
./scripts/run-local-runtime-integration.sh --summary     # human-readable report
./scripts/run-local-runtime-integration.sh --json        # JSON summary

# Via prototype launcher:
./scripts/ltor-prototype.sh integration
./scripts/ltor-prototype.sh check   # includes integration --check-only
```

Rust helper:

```sh
cargo run -p ltor-native-bridge --bin ltor-runtime-integration
cargo run -p ltor-native-bridge --bin ltor-runtime-integration -- --json
```

## What the report includes

| Section | Contents |
|---------|----------|
| Component availability | policy bridge, action/navigation/download gates, Tor/CEF plans, start page, storage wipe, fingerprint/tracker/isolation policies |
| Runtime defaults | `tor_spawned: false`, `cef_runtime_active: false`, browsing locked, no backend/database |
| Integrated status | Tor lifecycle, Tor runtime phase, CEF launch mode, start page state, enforcement state, navigation/download samples |
| Before real browsing | Tor supervision, CEF window, hook enforcement, readiness wiring, leak validation |

## Data sources

The Rust `RuntimeIntegrationSummary` composes existing bridge summaries:

- `NativePolicySummary` — default policy JSON bridge
- `NativeTorStatusSummary` — `tor_status.json` placeholder
- `NativeTorRuntimeSummary` — Tor runtime planning
- `NativeActionGateSummary` — navigation/download gate samples
- `NativeStartPageSummary` — Tor-gated start page
- `NativeNewIdentitySummary` — storage wipe planning

CEF runtime state is reported as scaffold-only (`cef_runtime_plan_available: true`, `cef_runtime_active: false`, `cef_runtime_launch: placeholder_only`, `cef_first_window_attempt_available: false`, `cef_action_gate_before_start_page: true`).

## Safe wording

Reports use:

- experimental prototype
- does not guarantee anonymity
- browsing locked until Tor is ready

They do not claim untraceability or guaranteed anonymous protection.

## Related docs

- `docs/local-demo.md` — prototype launcher and dashboards
- `docs/tor-runtime.md` — Tor runtime planning scaffold
- `docs/cef-local-build.md` — local CEF runtime demo
- `docs/visible-prototype.md` — UI/native dashboard panels
- `docs/prototype-roadmap.md` — milestone checklist
