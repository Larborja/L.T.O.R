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
| Integrated status | Tor lifecycle, **tor readiness state**, Tor runtime phase, CEF launch mode, start page state, enforcement state, navigation/download samples |
| Before real browsing | Tor supervision, CEF window, hook enforcement, unrestricted external browsing, leak validation |

## Data sources

The Rust `RuntimeIntegrationSummary` composes existing bridge summaries:

- `NativePolicySummary` — default policy JSON bridge
- `NativeTorStatusSummary` — `tor_status.json` placeholder (includes `readiness_state`)
- `TorReadinessSummary` — local readiness resolver (`wire_local_tor_readiness`)
- `NativeTorRuntimeSummary` — Tor runtime planning
- `NativeActionGateSummary` — navigation/download gate samples
- `NativeStartPageSummary` — Tor-gated start page
- `CefNavigationGateSummary` — CEF OnBeforeBrowse placeholder decisions (`ltor-cef-navigation-demo`)
- `CefDownloadGateSummary` — CEF OnBeforeDownload placeholder decisions (`ltor-cef-download-demo`)
- `CefPermissionGateSummary` — CEF permission/popup placeholder decisions (`ltor-cef-permission-demo`)
- `CefProtocolGateSummary` — CEF external protocol placeholder decisions (`ltor-cef-protocol-demo`)
- `CefTorProxySummary` — CEF Tor SOCKS proxy settings scaffold (`ltor-cef-proxy-demo`)
- `StorageIsolationSummary` — ephemeral session storage and cleanup planning (`ltor-storage-isolation-demo`)
- `FingerprintRuntimePreferencesSummary` — planned CEF fingerprint preferences (`ltor-fingerprint-runtime-demo`)
- `RuntimeLeakValidationSummary` — CI-safe leak validation checklist (`ltor-runtime-leak-validation-demo`)
- `NativeNewIdentitySummary` — storage wipe planning

CEF runtime state is reported as scaffold-only (`cef_runtime_active: false`, `cef_start_page_source: about_blank`, `cef_start_page_load_mode: placeholder_only`, `cef_action_gate_before_start_page: true`, `cef_navigation_gate_available: true`, `cef_download_gate_available: true`, `cef_permission_gate_available: true`, `cef_protocol_gate_available: true`, `cef_proxy_settings_available: true`, `cef_proxy_mode: tor_socks_planned`, `cef_proxy_clearnet_fallback_allowed: false`, `storage_isolation_available: true`, `storage_mode: ephemeral_session`, `storage_secure_deletion_claimed: false`, `fingerprint_runtime_preferences_available: true`, `fingerprint_mode: standard`, `fingerprint_complete_protection_claimed: false`, `fingerprint_runtime_enforcement_active: false`, `runtime_leak_validation_available: true`, `leak_validation_anonymity_guaranteed: false`, `leak_validation_leak_free_claimed: false`).

## Safe wording

Reports use:

- experimental prototype
- does not guarantee anonymity
- browsing locked until explicit local Tor readiness (`can_browse: false` by default)

They do not claim untraceability or guaranteed anonymous protection.

## Related docs

- `docs/local-demo.md` — prototype launcher and dashboards
- `docs/tor-runtime.md` — Tor runtime planning scaffold
- `docs/tor-proxy-settings.md` — CEF Tor SOCKS proxy settings scaffold
- `docs/storage-isolation.md` — ephemeral session storage and cleanup planning
- `docs/fingerprint-runtime-preferences.md` — planned CEF fingerprint preferences
- `docs/runtime-leak-validation.md` — manual/runtime leak validation plan
- `docs/security-threat-model-alpha.md` — alpha security goals, claim boundaries, and mitigation map
- `docs/prototype-release-prep.md` — alpha release-readiness checklist and safe release wording
- `docs/macos-packaging-scaffold.md` — unsigned macOS packaging placeholder
- `docs/local-macos-alpha-package.md` — local unsigned macOS alpha package (local CEF launcher path)
- `docs/cef-local-build.md` — local CEF runtime demo
- `docs/visible-prototype.md` — UI/native dashboard panels
- `docs/prototype-roadmap.md` — milestone checklist
