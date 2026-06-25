# Security Tests

This file describes planned and implemented test coverage.

For repeatable local validation of the current scaffolding, use the scripts in `scripts/` (see `docs/dev-environment.md`):

- `scripts/check-ui.sh` — UI build smoke check
- `scripts/check-rust.sh` — `cargo fmt --all --check` and `cargo test --workspace` (pinned `rust-toolchain.toml`; optional Clippy with `LTOR_CLIPPY_CHECK=1`)
- `scripts/check-native-placeholder.sh` — native placeholder build and smoke run
- `scripts/check-all.sh` — runs all of the above
- `scripts/check-tor-connectivity.sh` — **optional**, explicit opt-in Tor SOCKS reachability (not part of `check-all.sh` or CI)

These scripts verify formatting, unit tests, and placeholder honesty. They do not replace future leak tests, CEF enforcement verification, or Tor runtime checks.

## Policy Enforcement Harness (`ltor-policy-tests`)

Crate: `crates/ltor-policy-tests`

Runs with `cargo test --workspace` and `./scripts/check-rust.sh`. Does **not** require CEF, Tor runtime, live network, or browser processes.

Shared fixtures in `ltor_policy_tests::fixtures` provide:

- Tor ready / not ready navigation and download contexts
- default safe `AppConfig` and loaded `configs/browser/default-policy.json`
- unsafe config examples (clearnet fallback, persistence, telemetry)
- representative URLs (`https://`, `.onion`, `file://`, `mailto:`, `magnet:`, tracker/cryptominer scripts)

Implemented harness expectations:

| Area | Expectation |
|------|-------------|
| Baseline | default config passes `validate_privacy_baseline`; clearnet fallback and telemetry disabled |
| Navigation | Tor-not-ready blocks; HTTPS/onion defer until CEF; `file://`/`mailto:` blocked |
| Downloads | Tor deferral; metadata non-persistence; same-session-only resume; external schemes blocked |
| Tracker blocking | enabled by default; cryptominer/tracker scripts blocked; external lists disabled |
| Fingerprint | WebRTC disabled; media devices blocked; high-entropy surfaces restricted |
| Storage | no persistent history/cookies/cache/localStorage/IndexedDB/service workers by default |
| Site isolation | first-party isolation enabled; third-party storage isolated; Tor circuit placeholder planned |
| New Identity | storage, site-context, and Tor circuit reset placeholders in plan |

Still not covered by this harness:

- real CEF/Chromium handler enforcement
- Tor process bootstrap and SOCKS routing (optional TCP probe available; see below)
- live DNS/WebRTC/proxy leak validation (leak-test fixtures model expectations; see below)
- live filter-list loading

## Storage Wipe Verification Harness

Crate: `crates/ltor-policy-tests` (`ltor_policy_tests::storage_wipe_verification`)

Runs with `cargo test --workspace`. Does **not** require CEF, Tor, network, or a real browser profile.

This harness exercises **session wipe planning** and **best-effort removal of scoped temporary test profile data**. It does not claim secure deletion. Full runtime storage wiping still requires CEF integration.

Fixtures:

- `TestTempRoot` — creates `temp_dir/ltor-wipe-test-<n>/` only
- `FakeProfileFixture` — fake history, cookies, cache, localStorage, IndexedDB, service workers, site permissions, download metadata, partial download tracking, and session state files
- markers outside the fake profile to confirm non-target files remain untouched

Guardrails:

- reuses `StorageScope` path-safety checks (`/`, empty paths, home directory, repository root, profile outside app root)
- `refuse_unsafe_wipe_scope()` rejects paths outside test-owned temp roots (`ltor-wipe-test-*` prefix)
- `format_storage_policy_error_safe()` omits raw local paths from error text

Verified expectations:

| Area | Expectation |
|------|-------------|
| Default policy | history/cookies/cache/localStorage/IndexedDB/service workers not persisted |
| New Identity plan | includes cookies, cache, localStorage, IndexedDB, service workers, permissions, download metadata, partial-download tracking |
| Scoped wipe | removes fake profile artifacts; leaves non-profile markers untouched |
| Idempotence | repeated wipe on already-clean scoped profile succeeds |
| Unsafe roots | dangerous paths rejected; non-test-owned roots refused by harness |

Integration tests: `crates/ltor-policy-tests/tests/storage_wipe.rs`

## Privacy Leak Test Fixtures

Crate: `crates/ltor-policy-tests` (`ltor_policy_tests::leak_tests`)

Runs with `cargo test --workspace`. Does **not** require CEF SDK, Tor binary, live network, external websites, OS packet capture, or elevated privileges.

These are **leak-test fixtures** that model planned runtime leak validation. They validate default policy expectations and static checks only. They do **not** claim L.T.O.R currently prevents all leaks or provides full anonymity. Runtime leak testing still requires future CEF/Tor integration.

### Validation modes

| Mode | Meaning |
|------|---------|
| `policy/static test` | Safe for normal CI — simulated fixtures against Rust policy crates |
| `runtime validation` | Requires CEF/Tor/manual validation — not run as live network tests in CI |

### Modeled leak categories

| Category | Default expectation | CI mode |
|----------|---------------------|---------|
| Direct clearnet network | defer until runtime enforcement | policy/static |
| DNS outside Tor | defer until runtime enforcement | runtime (CEF) |
| WebRTC local IP exposure | disabled by policy | policy/static |
| External protocol launch | block | policy/static |
| Persistent storage after wipe | best-effort scoped wipe verification | policy/static |
| Cross-site cookie/storage reuse | restricted by policy | policy/static |
| Unique fingerprint surface | restricted by policy | policy/static |
| Telemetry/crash-report emission | disabled by policy | policy/static |
| Download metadata persistence | best-effort scoped wipe verification | policy/static |
| Unsafe file URL access | block | policy/static |

Key types: `LeakCategory`, `LeakExpectation`, `LeakTestScenario`, `LeakTestDecision`, `LeakTestPlan`, `LeakTestRuntimeRequirement`.

Integration with existing harness:

- navigation/action gate decisions (`file://`, `mailto:`, `magnet:`, Tor-not-ready)
- storage wipe verification (`NEW_IDENTITY_REQUIRED_CATEGORIES`, best-effort scoped cleanup note)
- fingerprint policy (WebRTC disabled, media devices blocked)
- security policy (telemetry disabled)
- download policy (`new_identity_wipe_categories`)
- network policy (no clearnet fallback, Tor-only routing placeholder)
- optional Tor connectivity fixtures (separate opt-in; TCP probe only)

Integration tests: `crates/ltor-policy-tests/tests/leak_tests.rs`

See also: `docs/leak-testing.md`

## Optional Tor Connectivity Fixtures

Crate: `crates/ltor-policy-tests` (`ltor_policy_tests::tor_connectivity`)

**Disabled by default.** These fixtures document how future runtime Tor validation will work without requiring a Tor daemon in CI or normal `cargo test --workspace` runs.

| Environment variable | Purpose | Default |
|---------------------|---------|---------|
| `LTOR_RUN_TOR_CONNECTIVITY_TESTS` | Set to `1` to enable optional tests | unset (disabled) |
| `LTOR_TOR_SOCKS_HOST` | SOCKS host for TCP reachability probe | `127.0.0.1` |
| `LTOR_TOR_SOCKS_PORT` | SOCKS port for TCP reachability probe | `9050` |

Helpers:

- `tor_connectivity_tests_enabled()`
- `tor_socks_host_from_env()` / `tor_socks_port_from_env()`
- `skip_reason_for_disabled_tor_tests()`
- `format_connect_error()` — safe errors (error kind only, no filesystem paths)
- `probe_tor_socks_endpoint()` — TCP socket connect only (`CONNECTIVITY_PROBE_METHOD = tcp_socket_connect_only`)

When disabled, integration tests in `tests/tor_connectivity.rs` skip with a clear message. When enabled:

- Verifies the configured Tor SOCKS endpoint is TCP-reachable.
- Confirms the harness does not perform direct HTTP(S) clearnet requests.
- Documents `.onion` validation as planned manual work (`onion_manual_validation_note()`), not a live dependency.

Enable locally:

```sh
LTOR_RUN_TOR_CONNECTIVITY_TESTS=1 ./scripts/check-tor-connectivity.sh
```

## Optional Tor Runtime Launch Scaffold

Crate: `crates/ltor-tor` (`ltor_tor::runtime`)

**Disabled by default.** This scaffold models optional local Tor binary detection and launch planning without spawning Tor in CI or normal `cargo test --workspace` runs.

| Environment variable | Purpose | Default |
|---------------------|---------|---------|
| `LTOR_RUN_TOR_RUNTIME_TESTS` | Set to `1` to enable optional runtime tests | unset (disabled) |
| `LTOR_TOR_BINARY` | Path to a developer-installed Tor binary | unset |
| `LTOR_TOR_SOCKS_HOST` | SOCKS host for runtime planning | `127.0.0.1` |
| `LTOR_TOR_SOCKS_PORT` | SOCKS port for runtime planning | `9050` |
| `LTOR_TOR_DATA_DIR` | Optional data dir under approved temp/local dev path | unset |

Helpers:

- `tor_runtime_tests_enabled()`
- `TorRuntimeEnvConfig::from_env()`
- `build_launch_plan()` / `attempt_runtime_launch_scaffold()` — deterministic planning only
- `validate_data_directory()` — rejects unsafe system/home roots
- `TorRuntimeError::user_safe_message()` — no filesystem path leaks

When disabled, integration tests in `crates/ltor-tor/tests/tor_runtime.rs` skip with a clear message. When enabled:

- Validates configured Tor binary path exists on disk.
- Produces a placeholder launch plan (`process_id: None`; no spawn).
- Confirms user-facing messages avoid guaranteed-anonymity claims.

Enable locally:

```sh
LTOR_TOR_BINARY=/path/to/tor LTOR_RUN_TOR_RUNTIME_TESTS=1 ./scripts/check-tor-runtime.sh
```

See `docs/tor-runtime.md` for approved data-directory rules and API details.

GitHub Actions CI does **not** set `LTOR_RUN_TOR_RUNTIME_TESTS` and does not start a Tor daemon.

## Native Tor Runtime Planning Summary

Crate: `crates/ltor-native-bridge` (`NativeTorRuntimeSummary`)

**Always generated for placeholder builds.** Reflects optional Tor runtime launch planning from `ltor_tor::runtime` without spawning Tor or requiring a Tor binary in CI.

| JSON field | Purpose |
|------------|---------|
| `runtime_enabled_by_env` | `LTOR_RUN_TOR_RUNTIME_TESTS` opt-in |
| `tor_binary_configured` | `LTOR_TOR_BINARY` set (path never included in JSON) |
| `socks_host` / `socks_port` | Planned SOCKS endpoint |
| `launch_phase` | `disabled`, `available`, `starting`, `ready_placeholder` |
| `bootstrap_status` | Bootstrap placeholder label |
| `process_id_present` | Always `false` until real supervision exists |
| `user_safe_message` | Safe planning message (no path leaks) |
| `internal_reason_code` | `runtime_disabled`, `runtime_missing_binary`, `runtime_planned`, etc. |
| `no_guaranteed_anonymity_claim` | Wording check flag |

Generator: `ltor-tor-runtime-summary` → `apps/desktop/native/generated/tor_runtime_summary.json`

C++ bridge: `tor_runtime_bridge.cpp` — loaded by `load_default_app_config()` and printed in `NativeRuntimeShell::print_startup_report()`.

Normal CI/checkout defaults: `runtime_disabled`, `can_browse` remains false via `tor_status.json`.

## Tor-Gated Start Page Summary

Crate: `crates/ltor-native-bridge` (`NativeStartPageSummary`)

**Always generated for placeholder builds.** Composes Tor status, Tor runtime planning, enforcement state, and a sample navigation decision into a start page / status view shown when browsing is locked.

| JSON field | Purpose |
|------------|---------|
| `page_state` | `locked_waiting_for_tor`, `ready_placeholder`, `failed`, `wiping_session`, `shutdown` |
| `browsing_locked` | Whether the start page blocks browsing |
| `tor_status` | Embedded `NativeTorStatusSummary` |
| `tor_runtime` | Embedded `NativeTorRuntimeSummary` |
| `enforcement_state` | Embedded `NativeEnforcementStateSummary` |
| `navigation_sample` | Sample HTTPS navigation gate decision |
| `user_facing_title` / `user_facing_message` | Safe start page copy |
| `primary_action_label` / `secondary_action_label` | Placeholder action buttons |
| `warning_disclaimer` | Experimental disclaimer (no guaranteed anonymity) |
| `internal_reason_code` | e.g. `start_page_locked_waiting_for_tor` |

Generator: `ltor-start-page-summary` → `apps/desktop/native/generated/start_page_summary.json`

C++ bridge: `start_page_bridge.cpp` — printed in `NativeRuntimeShell` and `BrowserShell::initialize()`.

React UI: `apps/desktop/ui/src/startPage.ts` static snapshot aligned with generated JSON.

## Continuous Integration Smoke Checks

GitHub Actions workflow `.github/workflows/ci.yml` runs on pull requests and pushes to `main`.

| CI job | Local script | Current coverage |
|--------|--------------|------------------|
| `ui` | `scripts/check-ui.sh` | UI production build succeeds |
| `rust` | `scripts/check-rust.sh` | pinned stable toolchain, `cargo fmt --all --check`, `cargo test --workspace` |
| `native-placeholder` | `scripts/check-native-placeholder.sh` | CMake placeholder build and smoke run without CEF or Tor |

CI does **not** yet run:

- `cargo clippy --workspace --all-targets -- -D warnings` (available locally with `LTOR_CLIPPY_CHECK=1`)
- leak tests (DNS, WebRTC, proxy bypass)
- CEF SDK builds or handler enforcement verification
- Tor daemon or app-managed Tor startup tests (optional local fixtures exist; see `docs/security-tests.md`)
- storage persistence or wipe filesystem checks
- browser integration or end-to-end UI tests

Future CI work should add gated jobs only when real CEF/Tor integration exists locally in CI (without vendoring CEF binaries into the repository).

## Optional Local CEF SDK Check

Goal: help developers verify a local-only CEF unpack path without affecting CI.

Script: `scripts/check-cef-local.sh` (not part of `check-all.sh` or GitHub Actions)

- Does **not** download CEF binaries
- Checks `LTOR_CEF_ROOT` and `third_party_local/cef/cef_binary_*` for expected layout (`include/`, `Resources/`, `Release/`)
- Prints setup instructions from `docs/cef-local-build.md` when the SDK is missing
- Native placeholder validation (`check-native-placeholder.sh`) remains independent and does not require CEF

## Optional Local CEF Runtime Scaffold Check

Goal: validate the local-only `ltor-cef-runtime` scaffold structure without requiring CEF in CI.

Script: `scripts/check-cef-runtime-scaffold.sh` (not part of `check-all.sh` or GitHub Actions)

- Default **dry-run** mode is CI-safe (validates source files and `LTOR_ENABLE_LOCAL_CEF=OFF` CMake configure)
- `--build` mode requires a local `LTOR_CEF_ROOT` and builds `ltor-cef-runtime`
- Does **not** download CEF binaries
- Confirms CI workflow does not enable `LTOR_ENABLE_LOCAL_CEF`

## Placeholder Navigation Gate Wiring

Goal: provide a CI-safe pre-navigation decision path from the native shell / CEF runtime scaffold into hook stubs and the action gate adapter.

Implemented now:

- `apps/desktop/native/include/ltor_desktop/navigation_gate.hpp`
- `apps/desktop/native/src/navigation_gate.cpp`
- `NavigationGate` routes requests through `CefPlaceholderHookHandler` (`before_navigation`)
- Startup summary prints sample decisions via `print_sample_navigation_gate_decisions()`
- `BrowserShell::navigate()` uses the navigation gate instead of direct navigation bridge evaluation

Verified expectations (placeholder state):

| URL | Expected |
|-----|----------|
| `https://example.com` | defer (`tor_not_ready` when Tor not ready) |
| `https://example.onion` | defer when Tor not ready |
| `file:///etc/passwd` | defer when Tor not ready; block when Tor ready |
| `mailto:` / `magnet:` | defer when Tor not ready; block external protocol when Tor ready |
| `about:blank` | allow for startup/internal pages |

Smoke checks (`check-native-placeholder.sh`):

- output includes `prototype status dashboard` header
- includes navigation gating summary
- includes unsafe file URL sample and `tor_not_ready` note
- states CEF runtime enforcement is not active (`cef_runtime_active: false`)

Optional local demo: `./scripts/run-visible-shell-demo.sh` prints the native dashboard excerpt without CEF or Tor. See `docs/visible-prototype.md`.

Still placeholder:

- real CEF `OnBeforeBrowse` callback wiring
- Rust FFI action gate instead of JSON bridge summaries

## Native Shell Smoke Tests

Goal: verify the placeholder shell stays honest and fails closed when unsafe defaults are introduced.

Planned checks:

- Build without `LTOR_CEF_ROOT` and confirm the placeholder executable runs.
- Confirm output states that CEF initialization, window creation, navigation, and shutdown are placeholders.
- Confirm the executable refuses unsafe defaults such as clear-net fallback.
- Configure with a fake `LTOR_CEF_ROOT` and confirm CMake warns but still builds the placeholder.
- Configure with a real CEF SDK path and confirm future CEF wiring is selected only when implemented.

## CEF Policy Enforcement Plan Smoke Tests

Goal: verify the native CEF enforcement scaffolding stays honest and documents planned hooks without claiming active protection.

Planned and current checks:

- Build without `LTOR_CEF_ROOT` and confirm `ltor-desktop` prints `CEF policy enforcement: placeholder only (not active)`.
- Confirm output reports `Enforcement active: false`.
- Confirm output lists planned hook counts per policy area (tor/network, storage, fingerprint, tracker blocking, site isolation, navigation, downloads).
- Confirm sample hooks reference CEF integration points and Rust policy sources.
- Confirm privacy disclaimer does not claim guaranteed anonymity.
- Configure with `LTOR_CEF_ROOT` and confirm hooks report `sdk_present_not_wired` while enforcement remains inactive.
- Cross-check hook inventory against `docs/cef-enforcement-plan.md`.

Still placeholder:

- Real handler registration and runtime enforcement verification.
- Leak tests that depend on live CEF proxy, storage, or request interception.

## Tor Process Manager Unit Tests

Goal: verify the Tor runtime model does not claim startup success before real Tor supervision exists.

Planned and current checks:

- Default SOCKS proxy is `127.0.0.1:9050`.
- Non-loopback SOCKS proxy config is rejected.
- App-managed startup without a binary path returns a missing-binary error.
- `start()` returns a not-implemented error instead of marking Tor ready.
- `socks_proxy_addr()` reports the configured SOCKS endpoint.
- Future test: app-managed startup spawns Tor only when a binary path and torrc are configured.
- Future test: bootstrap parsing updates `TorBootstrapStatus` from progress events.

## DNS Leaks

Goal: verify that page loads do not trigger direct DNS resolution outside Tor.

**Leak-test fixtures** (`ltor_policy_tests::leak_tests`) mark DNS leak prevention as `runtime validation` requiring CEF integration. Normal CI exercises policy/static checks only.

Planned runtime checks:

- Run only after real CEF navigation and Tor proxy enforcement exist.
- Browse to controlled hostnames while packet capture or a DNS test harness observes the host.
- Verify that the OS resolver does not receive destination lookups for browsed sites.
- Verify that Chromium host resolver rules or proxy settings do not allow direct resolution.
- Fail closed if Tor is unavailable.

## WebRTC Leaks

Goal: verify that WebRTC does not expose local, public, or non-Tor IP addresses.

**Leak-test fixtures** verify WebRTC is disabled by default policy in CI (`policy/static test`). Live page-load validation remains planned runtime work.

Planned runtime checks:

- Run only after real CEF navigation exists.
- Load a WebRTC leak-test page with default policy.
- Confirm that peer connection APIs are disabled or constrained.
- Confirm that local network addresses are not exposed.
- Confirm that enabling WebRTC requires an explicit non-default policy change.

## Proxy Bypass

Goal: verify that CEF/Chromium cannot bypass the Tor SOCKS proxy for ordinary browsing traffic.

Planned checks:

- Run only after real CEF proxy configuration exists.
- Attempt HTTP and HTTPS navigation with Tor stopped and confirm browsing fails.
- Attempt direct IP navigation and confirm traffic still uses Tor or is blocked.
- Attempt proxy-bypass patterns and confirm policy rejects them.
- Inspect CEF command-line and runtime proxy settings.

## Storage Persistence

Goal: verify that personal browsing data does not survive New Identity or browser close.

Implemented now in `ltor-policy-tests` storage wipe verification harness:

- default policy disables history, cookies, cache, localStorage, IndexedDB, service workers, site permissions, downloads metadata, and partial-download tracking persistence
- New Identity wipe plan category coverage verified against `StoragePolicy::plan_new_identity_wipe()`
- best-effort removal of fake artifacts in test-owned temporary profile directories only
- non-target files outside the fake profile remain untouched
- unsafe wipe roots rejected; harness refuses paths outside `ltor-wipe-test-*` temp roots
- safe error formatting without raw sensitive paths

Still requires CEF integration:

- real cookie/cache/localStorage/IndexedDB/service worker clearing in Chromium
- filesystem wipe verification against live CEF profile directories
- close/reopen browser persistence checks

Planned checks (runtime):

- Verify default policy disables history, cookies, cache, localStorage, IndexedDB, service workers, saved passwords, autofill, site permissions, downloads metadata, partial-download tracking, download source metadata, download resume tokens, crash reports, and telemetry data persistence.
- Verify wipe plans reject dangerous roots such as `/`, home directory, repository root, empty paths, and profile directories outside the app storage root.
- Create history entries, cookies, local storage, session storage, IndexedDB, cache entries, and service workers.
- Trigger New Identity and verify active session data is cleared.
- Close the app and verify the profile directory is removed or contains no personal browsing state.
- Reopen the app and verify prior state is unavailable.

## Cookie Persistence

Goal: verify cookies are not persisted by default.

Planned checks:

- Set first-party and third-party cookies.
- Close and reopen the browser.
- Confirm cookies are gone.
- Confirm cookie stores are scoped to the ephemeral session.

## localStorage Persistence

Goal: verify localStorage data is wiped on New Identity and close.

Planned checks:

- Write localStorage records for a controlled origin.
- Trigger New Identity and confirm records are gone.
- Close and reopen the browser and confirm records are gone.

## IndexedDB Persistence

Goal: verify IndexedDB data is removed by New Identity and close.

Planned checks:

- Create a database, object store, and record.
- Trigger New Identity and verify the data is gone.
- Close and reopen the browser and verify the data is gone.

## Service Worker Persistence

Goal: verify service workers do not survive session wipe.

Planned checks:

- Register a service worker.
- Confirm it is active during the test session.
- Trigger New Identity and close flows.
- Confirm registrations and cache storage are removed.

## Site Permission Persistence

Goal: verify per-site permissions do not survive session wipe.

Planned checks:

- Set a controlled site permission when CEF integration exposes a safe test hook.
- Trigger New Identity and close flows.
- Confirm the permission is reset.

## Downloads Metadata Persistence

Goal: verify downloads metadata does not survive session wipe.

Planned checks:

- Create a download metadata record without retaining downloaded personal files.
- Create partial-download tracking metadata for a paused download.
- Trigger New Identity and close flows.
- Confirm downloads metadata is removed from the app-owned profile root.
- Confirm partial-download tracking is removed from the app-owned profile root.
- Confirm original URLs, referrers, cookies, headers, and resume tokens are not stored persistently by default.
- Confirm paused downloads can resume only within the same active browser session by default.
- Confirm paused downloads do not resume after browser close by default.
- Confirm any future cross-session resumable-download mode is explicit opt-in and documented as a privacy tradeoff.

## Fingerprinting

Goal: track fingerprinting surface changes and verify planned controls after CEF integration exists.

Implemented now in `ltor-fingerprint-policy`:

- Policy model for `Standard`, `Safer`, and `Safest` protection levels.
- Per-surface controls for WebRTC, WebGL, canvas, audio, timezone, language, user agent, fonts, screen size, window size, hardware concurrency, device memory, media devices, permissions API, battery status, and navigator properties.
- Default Standard policy disables WebRTC, restricts WebGL/canvas/audio/fonts, normalizes timezone to UTC and language to en-US, blocks media devices, and plans window letterboxing buckets.
- `planned_controls()` summaries for future CEF wiring.
- Unit tests for privacy-preserving defaults, level ordering, and the no-guaranteed-anonymity disclaimer.

Still placeholder:

- Real CEF/Chromium flag and API enforcement.
- Automated browser-based fingerprint collection.
- Cross-session stability comparisons against a live renderer.

Planned checks:

- WebRTC: confirm peer connection APIs stay disabled with default policy and that no local or public IP addresses leak when a leak-test page is loaded.
- WebGL: confirm vendor/renderer strings and shader probes are constrained at Standard and blocked at Safer/Safest where policy requires it.
- Canvas: confirm readback values are restricted or permission-gated and do not expose stable per-user noise patterns outside the intended cohort.
- Audio: confirm AudioContext fingerprinting is restricted or blocked according to the active protection level.
- Fonts: confirm font enumeration is limited to the common cohort set for the platform.
- Timezone: confirm JavaScript and Intl APIs report the normalized UTC value by default.
- Language: confirm `navigator.language`, `navigator.languages`, and `Accept-Language` align with the stable `en-US` default unless policy changes.
- Screen and window size: confirm outer/inner window metrics and screen dimensions are bucketed or letterboxed instead of exposing exact monitor geometry.
- Navigator properties: confirm high-entropy properties such as platform, plugins, and hardware values are normalized or restricted.
- Media devices: confirm `enumerateDevices` is blocked unless an explicit future policy enables it.
- Permissions API: confirm permission states are coarse and cohort-consistent.
- Battery status: confirm Battery Status API exposure is disabled where Chromium still allows it.
- Protection levels: confirm Safer and Safest never relax controls below Standard for any modeled surface.
- Documentation: confirm the policy and docs state clearly that fingerprint resistance reduces risk but does not guarantee anonymity.
- Capture baseline values for WebRTC, WebGL, canvas, audio, fonts, timezone, language, user agent, viewport, and screen metrics.
- Compare repeated sessions for unwanted stable identifiers.
- Document any remaining high-entropy surfaces rather than hiding them.

## Tracker Blocking

Goal: verify tracker and content-blocking policy behavior after CEF request interception exists.

Implemented now in `ltor-tracker-policy`:

- Policy model for `Standard`, `Aggressive`, and `Strict` protection levels.
- Built-in rule modeling for third-party trackers, third-party cookies, tracking pixels, cryptominers, ads, analytics scripts, social widgets, redirect trackers, and fingerprinting scripts.
- Future placeholders for malware/phishing lists, bounce tracking, and CNAME cloaking at Strict level.
- Rule source placeholders for built-in rules, external filter lists, user rules, and temporary session rules.
- `evaluate_request_placeholder()` for model-only request evaluation without real network blocking.
- Unit tests for default-enabled blocking, Standard category coverage, level ordering, disabled external lists, disabled user rules, and the no-guaranteed-anonymity disclaimer.

Still placeholder:

- Real CEF/Chromium request interception and subresource filtering.
- Downloading or vendoring third-party filter lists.
- Live redirect-chain and DNS CNAME inspection.
- Automated browser tests against real tracker pages.

Planned checks:

- Third-party trackers: confirm third-party script and XHR requests to known tracker hosts are blocked at Standard.
- Third-party cookies: confirm third-party cookie writes are blocked by default.
- Tracking pixels: confirm one-pixel and beacon image requests are blocked at Standard.
- Cryptominers: confirm known in-browser mining scripts are blocked at Standard.
- Ads: confirm additional ad resources are blocked at Aggressive and remain allowed at Standard where policy permits site compatibility.
- Analytics scripts: confirm common third-party analytics scripts are blocked at Aggressive.
- Social widgets: confirm third-party social embeds are blocked at Aggressive.
- Redirect trackers: confirm known redirect-hop tracking URLs are blocked at Aggressive.
- Fingerprinting scripts: confirm additional fingerprinting-oriented scripts are blocked at Strict.
- Filter-list behavior: confirm external filter lists stay disabled by default and require explicit future opt-in.
- User rules: confirm custom user rules stay disabled by default to avoid uniquely identifying blocking behavior.
- Protection levels: confirm Aggressive and Strict never relax blocking below Standard for modeled categories.
- Documentation: confirm the policy and docs state clearly that blocking reduces tracking but does not guarantee anonymity.

## Site Isolation

Goal: verify site isolation and session identity separation after CEF storage partition integration exists.

Implemented now in `ltor-isolation-policy`:

- Policy model for `Standard`, `Strict`, and `Maximum` isolation levels.
- First-party site isolation, third-party storage isolation, per-site cookie jar, localStorage, IndexedDB, cache, and permissions partition placeholders.
- Session-only permissions and storage partitions by default.
- New Identity reset scope modeling.
- Future Tor circuit isolation placeholder represented but disabled by default.
- `context_for_url_placeholder()`, `planned_storage_partitions()`, and `planned_network_isolation()` summaries for future CEF wiring.
- Unit tests for default-enabled isolation, session-only defaults, New Identity clearing, level ordering, and the no-guaranteed-anonymity disclaimer.

Still placeholder:

- Real CEF/Chromium storage partitions and profile scoping.
- Real per-site cookie jar enforcement.
- Real Tor circuit isolation.
- Public suffix list based site-key extraction.
- Automated browser tests against live partitioned storage.

Planned checks:

- First-party isolation: confirm each first-party origin receives an isolated site context under default policy.
- Third-party storage: confirm third-party storage is isolated at Standard and blocked at Strict/Maximum where policy requires it.
- Cookies: confirm cross-site cookies are blocked by default and per-site cookie jars do not leak across sites.
- localStorage: confirm per-site localStorage partitions are session-only by default and are cleared on New Identity.
- IndexedDB: confirm per-site IndexedDB partitions are session-only by default and are cleared on New Identity.
- Cache: confirm per-site HTTP cache partitions are session-only by default and are cleared on New Identity.
- Permissions: confirm site permissions are session-only by default and reset on New Identity.
- New Identity: confirm New Identity clears all modeled site contexts, partitions, and temporary tab identities.
- Cross-site tracking prevention: confirm cross-site state cannot be reused across unrelated first-party sites within a session.
- Tor circuit isolation: confirm the placeholder remains disabled by default and is not treated as implemented protection.
- Protection levels: confirm Strict and Maximum never relax isolation below Standard for modeled scopes.
- Documentation: confirm the policy and docs state clearly that isolation reduces cross-site tracking but does not guarantee anonymity.

## Security Levels

Goal: verify unified security-level coordination after CEF policy enforcement exists.

Implemented now in `ltor-security-policy`:

- Policy model for `Standard`, `Safer`, and `Safest` security levels.
- Coordinated profiles for fingerprint, tracker-blocking, and site-isolation sub-policies.
- `SecurityFeature` and `SecurityControl` modeling for Tor routing, storage, fingerprint surfaces, tracker blocking, site isolation, media devices, JavaScript restrictions, downloads metadata, extensions, and telemetry.
- `planned_policy_bundle()` summaries referencing existing policy crates.
- Unit tests for default Standard level, Tor/no-persistence basics, level ordering, disabled extensions/telemetry/resumable downloads, and the no-guaranteed-anonymity disclaimer.

Still placeholder:

- Real CEF/Chromium runtime security-level switching.
- JavaScript restriction enforcement.
- UI runtime switching beyond placeholder controls.
- Automated browser tests verifying coordinated enforcement.

Planned checks:

- Standard: confirm Tor required, no clear-net fallback, ephemeral storage, wipe-on-close, WebRTC disabled, tracker blocking enabled, third-party cookie blocking, site isolation enabled, extensions disabled, and telemetry disabled.
- Safer: confirm stricter WebGL, canvas, audio, tracker-blocking, and site-isolation settings than Standard.
- Safest: confirm the strictest coordinated profile and that it may break more sites.
- Fingerprint coordination: confirm each security level maps to the intended fingerprint sub-policy level.
- Tracker coordination: confirm each security level maps to the intended tracker sub-policy level.
- Isolation coordination: confirm each security level maps to the intended isolation sub-policy level.
- Media devices: confirm default policy blocks or permission-gates media devices according to the active level.
- Downloads metadata: confirm downloads metadata persistence remains disabled across all levels by default.
- Resumable downloads: confirm cross-session resumable downloads remain disabled by default.
- New Identity: confirm all levels keep New Identity wipe behavior enabled in the coordinated bundle.
- UI placeholder: confirm the shell shows Standard as active and Safer/Safest as disabled placeholder options until runtime switching exists.
- Documentation: confirm the policy and docs state clearly that security levels reduce risk but do not guarantee anonymity.

## Policy Configuration Loading

Goal: verify browser policy JSON is loaded, parsed, and validated before runtime enforcement exists.

Implemented now in `ltor-core`:

- `PolicyConfig`, `PolicyConfigLoader`, and `PolicyConfigError`.
- `load_default_policy()` and `load_policy_from_path(path)`.
- Parsing of `configs/browser/default-policy.json` into typed `AppConfig`.
- Validation of Tor-required, no-persistence, tracker-blocking, site-isolation, and Standard security-level defaults.
- Rejection of unsafe values such as disabled Tor, enabled clear-net fallback, persistence flags, telemetry, extensions, and disabled wipe-on-close.
- Unit tests for successful default load, malformed JSON, missing fields, unsafe values, and non-leaking error messages.

Still placeholder:

- runtime policy override support
- CEF/Chromium application of loaded policy values
- live reload while the browser is running

Planned checks:

- Default load: confirm `configs/browser/default-policy.json` loads and validates successfully.
- Malformed JSON: confirm invalid JSON returns a parse error without crashing.
- Missing fields: confirm incomplete policy files are rejected.
- Unsafe values: confirm dangerous persistence, telemetry, extension, and routing values are rejected.
- Typed conversion: confirm loaded `PolicyConfig` maps cleanly to `AppConfig` and coordinated policy crates.
- Error hygiene: confirm loader errors do not expose absolute user paths or secrets.
- Runtime path: confirm future native startup loads policy before CEF initialization and refuses to browse when validation fails.

## Native Policy Bridge

Goal: verify the native desktop shell can consume a stable Rust-generated policy summary before CEF enforcement exists.

Implemented now:

- `ltor-native-bridge` summary generation from validated `ltor-core` policy loading.
- `ltor-policy-summary` output at `apps/desktop/native/generated/policy_summary.json`.
- C++ `policy_bridge.cpp` JSON loader with safe fallback defaults.
- Startup printing of security level, Tor routing, tracker blocking, site isolation, fingerprint level, SOCKS proxy, and privacy disclaimer.
- Unit tests for privacy-preserving summary defaults, unsafe value rejection, and non-misleading disclaimer text.

Still placeholder:

- direct Rust/C++ FFI
- runtime regeneration of policy summary during app startup
- applying bridge values to CEF/Chromium

Planned checks:

- Generate summary: confirm `ltor-policy-summary` writes valid JSON from the default policy file.
- Native load: confirm `ltor-desktop` prints the bridge summary at startup.
- Fallback: confirm missing JSON falls back to safe C++ defaults without crashing.
- Unsafe rejection: confirm Rust bridge validation rejects unsafe summary values.
- Disclaimer: confirm generated and printed summaries do not claim guaranteed anonymity.
- No CEF required: confirm native placeholder runs without `LTOR_CEF_ROOT`.
- Future FFI: confirm a copied JSON string can replace the file-based bridge without changing `PolicySummary` fields.

## Native Enforcement State Machine

Goal: coordinate browser readiness, Tor readiness, policy loading, wipe state, and navigation/download eligibility before CEF hooks are wired in.

Implemented now in `ltor-native-bridge`:

- `NativeEnforcementStateMachine` with states: `Starting`, `LoadingPolicy`, `WaitingForTor`, `Ready`, `WipingSession`, `ShuttingDown`, `Failed`.
- Action decisions for navigation, downloads, New Identity, shutdown, and policy reload placeholder.
- Decision kinds: `Allow`, `Block`, `Defer`, `RequireUserConfirmation` with internal reason enums and user-safe messages.
- Integration with policy loader, Tor status, navigation policy, download policy, and New Identity state.
- `ltor-enforcement-state` output at `apps/desktop/native/generated/enforcement_state.json`.
- C++ `enforcement_state_bridge.cpp` JSON loader and startup printing in `ltor-desktop`.
- Unit tests for non-browsable startup, Tor gating, wipe blocking, failed policy, duplicate New Identity, shutdown suppression, and safe messaging.

Verified expectations:

| Area | Expectation |
|------|-------------|
| Startup | begins non-browsable (`Starting` / `LoadingPolicy`) |
| Policy without Tor | navigation/downloads deferred until Tor ready |
| Ready + Tor | eligible actions evaluated via policy crates |
| Wipe | navigation/downloads blocked during `WipingSession` |
| Failed policy | browsing and downloads blocked |
| New Identity | cannot start while wipe already in progress |
| Shutdown | suppresses new navigation/downloads; shutdown itself allowed |
| Messaging | no guaranteed-anonymity or untraceable claims |

Still placeholder:

- live CEF handler enforcement tied to state machine transitions
- runtime policy reload
- direct Rust/C++ FFI for enforcement state streaming

## Native Action Gate Adapter

Goal: expose a stable C++/JSON-friendly API for checking whether navigation, downloads, New Identity, shutdown, and policy reload should be allowed, blocked, deferred, or require confirmation.

Implemented now in `ltor-native-bridge`:

- `NativeActionGateAdapter` wrapping `NativeEnforcementStateMachine`.
- Request/response structs: `NavigationGateRequest`/`Response`, `DownloadGateRequest`/`Response`, `NewIdentityGateRequest`/`Response`, `ShutdownGateRequest`/`Response`, `PolicyReloadGateRequest`/`Response`.
- Shared `ActionGateContext` (enforcement state, policy/Tor/wipe flags only — no browsing history).
- Shared `ActionGateResponse` with decision, internal reason code, user-safe message, retry/Tor/wipe flags.
- `ltor-action-gate-summary` output at `apps/desktop/native/generated/action_gate_summary.json`.
- C++ `action_gate_bridge.cpp` loader and startup sample decision printing in `ltor-desktop`.

Verified expectations:

| Area | Expectation |
|------|-------------|
| Pre-ready | navigation/downloads deferred until policy and Tor ready |
| Ready + HTTPS | policy-permitted navigation deferred until CEF (`cef_enforcement_placeholder`) |
| Unsafe schemes | `file://` blocked with stable reason when policy evaluated |
| Downloads | deferred when Tor not ready; blocked during session wipe |
| New Identity | blocked when wipe already in progress |
| Shutdown | allowed from non-failed states |
| Messaging | no guaranteed-anonymity or untraceable claims |

Still placeholder:

- CEF hooks calling the adapter at runtime
- direct FFI instead of JSON file bridge

## Native Shell Runtime Scaffold

Goal: centralize native startup sequencing and future CEF/Tor wiring points without requiring CEF SDK or Tor in CI.

Implemented now in native placeholder:

- `apps/desktop/native/include/ltor_desktop/runtime_shell.hpp`
- `apps/desktop/native/src/runtime_shell.cpp`
- `NativeRuntimeShell` composes `RuntimeShellStatus` from bridge summaries in `AppConfig`.
- Startup phases: process started → config loaded → policy/enforcement/action-gate/CEF hook stubs → Tor runtime pending → browser window placeholder → ready for future CEF integration (or failed).
- Launch modes are runtime-state values only: `placeholder_only`, `cef_runtime_required`, `tor_runtime_required`, `future_full_runtime`.
- `BrowserShell::run()` bootstraps the runtime scaffold and prints one concise startup report.

Verified expectations:

- `scripts/check-native-placeholder.sh` compiles runtime scaffold without CEF SDK or Tor
- smoke output includes `native runtime scaffold` and `cef_runtime_active: false`
- messaging states real CEF runtime is not active and avoids guaranteed-anonymity claims

Still placeholder:

- real CEF initialization and browser window creation
- Tor process startup and bootstrap gating
- replacing JSON bridge files with Rust/C++ FFI

## CEF Hook Interface Stubs

Goal: define where future CEF callbacks will call the native action gate without requiring CEF headers in CI.

Implemented now in native placeholder:

- `apps/desktop/native/include/ltor_desktop/cef_hook_interfaces.hpp`
- `apps/desktop/native/src/cef_hook_interfaces.cpp`
- Plain C++ enums/structs for hook kinds, decisions, requests, and results (no CEF includes).
- `CefActionGateHookAdapter` maps hook requests to `action_gate_summary.json` decisions.
- `CefPlaceholderHookHandler` compile-safe dispatch stubs for each hook boundary.
- Startup printing of planned hook boundaries and sample decisions in `ltor-desktop`.

Hook boundaries:

| Hook | Future CEF callback (planned) |
|------|-------------------------------|
| before_navigation | `CefRequestHandler::OnBeforeBrowse` |
| before_resource_request | `CefRequestHandler::OnBeforeResourceLoad` |
| before_download | `CefDownloadHandler::OnBeforeDownload` |
| before_popup | `CefLifeSpanHandler::OnBeforePopup` |
| before_permission_request | `CefPermissionHandler` permission callbacks |
| before_external_protocol | `CefRequestHandler::OnProtocolExecution` |
| on_browser_shutdown | browser process shutdown hooks |
| on_new_identity_request | native shell New Identity action |

Verified expectations:

- native placeholder build compiles stubs without CEF SDK
- decisions use allow/block/defer/require_user_confirmation with stable reason codes
- user-facing messages avoid guaranteed-anonymity claims
- no Tor runtime or Rust FFI required for placeholder adapter

Still placeholder:

- real CEF handler registration
- live callback wiring into Chromium

## Native Tor Status Bridge

Goal: verify the native desktop shell and UI can represent Tor runtime state consistently before real Tor process supervision and CEF proxy enforcement exist.

Implemented now:

- `ltor-tor` status types: `TorStatus`, `TorStatusKind`, `TorBootstrapProgress`, `TorStatusMessage`, and `TorStatusError`.
- Tor lifecycle states: `NotConfigured`, `Stopped`, `Starting`, `Bootstrapping`, `Ready`, `Failed`, and `Stopping`.
- `TorStatus::can_browse()` blocks browsing until Tor is `Ready` under the default Tor-required policy.
- `ltor-native-bridge` `NativeTorStatusSummary` generation from the default process manager placeholder.
- `ltor-tor-status` output at `apps/desktop/native/generated/tor_status.json`.
- C++ `tor_status_bridge.cpp` JSON loader with safe fallback defaults.
- Startup printing of Tor status, bootstrap progress, SOCKS proxy, browsing lock, and safe user messages.
- Navigation refusal in the native shell when `can_browse` is false.
- React UI Tor status panel with structured badge text and browsing lock messaging.
- Unit tests for default stopped/not-configured state, browsing lock before `Ready`, safe failed-state messages, and non-misleading status text.

Still placeholder:

- real Tor process spawning and control-port bootstrap parsing
- live status updates during startup
- direct Rust/C++ FFI for Tor status
- CEF/Chromium SOCKS proxy enforcement tied to Tor readiness

Planned checks:

- Generate summary: confirm `ltor-tor-status` writes valid JSON from the default Tor status model.
- Native load: confirm `ltor-desktop` prints Tor status at startup.
- Browsing lock: confirm navigation is refused when `can_browse` is false.
- Bootstrap state: confirm bootstrapping status exposes percent and phase without secrets or absolute paths.
- Failure state: confirm failed Tor startup exposes sanitized error messages only.
- Ready state: confirm `can_browse` becomes true only when Tor status is `Ready` under default policy.
- Fallback: confirm missing JSON falls back to safe C++ defaults without crashing.
- Disclaimer: confirm Tor status messages do not claim guaranteed anonymity.
- Future integration: confirm live process manager updates can replace the static JSON bridge without changing summary fields.

## New Identity Session Wipe

Goal: verify the New Identity action coordinates session wipe planning across storage, site isolation, and Tor circuit placeholders before real CEF clearing exists.

Implemented now:

- `ltor-session` types: `NewIdentityRequest`, `NewIdentityPlan`, `NewIdentityResult`, `NewIdentityStep`, `NewIdentityError`, and `NewIdentityState`.
- Coordinated plan including storage wipe, site context wipe, download metadata clearing, and Tor circuit reset placeholder.
- `StoragePolicy::plan_new_identity_wipe()` with path-safety protections and ephemeral category coverage.
- `IsolationPolicy::plan_new_identity_context_wipe()` for first-party contexts, site identities, and partition placeholders.
- `ltor-tor` `NewCircuitRequest` / `NewCircuitResult` placeholder without control port integration.
- `ltor-new-identity-summary` output at `apps/desktop/native/generated/new_identity_summary.json`.
- C++ `request_new_identity_placeholder()` plan logging and navigation block during wipe placeholder.
- React UI confirmation text, planned action list, and Idle/Planning/Wiping/Complete/Failed status states.
- Unit tests for plan contents, session transitions, path safety, and non-misleading disclaimer text.

Still placeholder:

- real CEF/Chromium cookie, cache, localStorage, IndexedDB, and service worker clearing
- real filesystem deletion
- Tor control port circuit reset
- automated browser verification that storage was actually removed

Planned checks:

- Cookies: confirm New Identity plan includes session cookie clearing placeholder.
- Cache: confirm HTTP cache clearing is planned.
- Storage: confirm localStorage and IndexedDB clearing are planned.
- Service workers: confirm service worker clearing is planned.
- Permissions: confirm site permissions and in-memory permissions reset are planned.
- Downloads metadata: confirm download metadata and partial-download tracking clearing are planned.
- Site contexts: confirm isolation plan clears first-party contexts and site identities.
- Tor circuit reset: confirm plan includes future circuit reset placeholder and does not claim success.
- Navigation lock: confirm navigation is blocked during wipe placeholder in native shell and UI.
- Disclaimer: confirm user-facing text does not claim guaranteed anonymity.
- Path safety: confirm dangerous wipe roots remain rejected during New Identity planning.

## Browser Navigation Policy

Goal: verify navigation is gated consistently by Tor readiness, New Identity wipe state, and URL safety before CEF enforcement exists.

Implemented now:

- `ltor-navigation-policy` decision model with Allow, Block, Defer, and WarnThenAllow.
- Tor lock, New Identity lock, URL validation, scheme checks, onion host support, and telemetry endpoint blocking placeholders.
- `ltor-navigation-summary` example output at `apps/desktop/native/generated/navigation_policy_summary.json`.
- C++ `evaluate_navigation_policy()` integrated into native `navigate()`.
- React UI address bar preview with user-safe navigation decision messaging.
- Unit tests for Tor lock, onion/HTTPS handling, file/extension/external scheme blocks, New Identity lock, and non-misleading messages.

Still placeholder:

- real CEF navigation interception
- download policy handoff execution
- external scheme confirmation UI
- tracker-policy and site-isolation enforcement at navigation time

Planned checks:

- Tor lock: confirm HTTPS is blocked when Tor is required and not Ready.
- New Identity lock: confirm navigation is blocked during wipe placeholder state.
- URL validation: confirm empty and malformed URLs are blocked.
- Schemes: confirm `file://`, extension URLs, and `mailto:` are blocked by default.
- Onion URLs: confirm `.onion` hosts are accepted when Tor is ready.
- HTTPS: confirm HTTPS is permitted by policy when Tor is ready and deferred until CEF exists.
- HTTP warnings: confirm `http://` uses WarnThenAllow placeholder messaging.
- Local file URLs: confirm `file://` remains blocked by default.
- Disclaimer: confirm navigation messages do not claim guaranteed anonymity.

## Download Policy

Goal: verify download requests follow privacy-first metadata and resume rules before a real download manager exists.

Implemented now:

- `ltor-download-policy` decision model with Allow, Block, DeferUntilTorReady, WarnThenAllow, and RequireUserConfirmation placeholders.
- Tor readiness gating, metadata non-persistence defaults, same-session-only resume, and partial-download wipe integration.
- `ltor-download-summary` example output at `apps/desktop/native/generated/download_policy_summary.json`.
- C++ `request_download_placeholder()` logging without file writes.
- React UI download policy panel and preview decisions.
- Unit tests for Tor deferral, HTTPS/onion allow paths, file/external blocks, executable warnings, and New Identity wipe categories.

Still placeholder:

- real CEF download interception and file writing
- malware/phishing scanning
- download manager UI
- cross-session resume opt-in UX

Planned checks:

- Tor lock: confirm downloads defer when Tor is not Ready.
- Metadata: confirm original URLs, referrers, cookies, headers, and resume tokens are not persisted by default.
- Partial files: confirm partial-download tracking is wiped on New Identity and close.
- Resume: confirm cross-session resume stays disabled by default.
- Schemes: confirm `file://` and external schemes are blocked by default.
- Risk warnings: confirm executable, archive, and document downloads use warning/confirmation placeholders.
- Onion/HTTPS: confirm allowed paths when Tor is Ready.
- Disclaimer: confirm user-facing messages do not claim guaranteed anonymity.

## Local Cache And History Cleanup

Goal: verify local history and cache are not saved by default.

Planned checks:

- Visit pages with cacheable resources.
- Confirm history is unavailable after session wipe and close.
- Confirm HTTP cache and media cache directories are removed or empty.
- Confirm crash recovery does not restore prior pages by default.
