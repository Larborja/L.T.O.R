# Architecture

L.T.O.R is split into a small native desktop host, a Chromium/CEF browser engine layer, a React browser chrome, and Rust policy modules. The first target is Linux desktop only.

## High-level Component Diagram

```text
+--------------------------------------------------------------+
| Linux desktop app                                             |
|                                                              |
|  +------------------+      +-------------------------------+ |
|  | React UI shell   |      | Native C++ host               | |
|  | address bar      |<---->| window lifecycle              | |
|  | Tor status       |      | CEF bootstrap                 | |
|  | New Identity     |      | policy bridge placeholders    | |
|  +------------------+      +---------------+---------------+ |
|                                             |                 |
|                                             v                 |
|                              +-----------------------------+  |
|                              | CEF / Chromium engine       |  |
|                              | renderer, network service   |  |
|                              | profile, storage surfaces   |  |
|                              +--------------+--------------+  |
|                                             |                 |
+---------------------------------------------|-----------------+
                                              |
                                              v
                               +-----------------------------+
                               | Tor SOCKS proxy             |
                               | system daemon or managed    |
                               | app process                 |
                               +-----------------------------+

Rust crates:
ltor-core -> shared config, policy, and errors
ltor-tor -> Tor lifecycle and SOCKS proxy model
ltor-network-policy -> Tor-only routing policy
ltor-navigation-policy -> navigation allow/block/defer decisions
ltor-download-policy -> download allow/block/defer decisions and metadata rules
ltor-storage-policy -> ephemeral profile and wipe model
ltor-fingerprint-policy -> planned fingerprint controls
ltor-tracker-policy -> planned tracker and content blocking controls
ltor-isolation-policy -> planned site and session isolation controls
ltor-security-policy -> unified security level coordination
ltor-session -> browser session lifecycle and New Identity model
```

## Role of CEF / Chromium

CEF provides the embedded Chromium browser engine for page rendering, navigation, process isolation, and browser APIs. L.T.O.R will use CEF rather than implementing browser engine logic directly.

CEF integration is currently a placeholder. The native build accepts `-DLTOR_CEF_ROOT=/path/to/cef_binary` so a developer can point CMake at a manually downloaded CEF binary distribution. CEF binaries must not be vendored into this repository.

If `LTOR_CEF_ROOT` is unset or invalid, the native target still builds a placeholder executable. Future work must configure Chromium so browsing traffic uses the Tor SOCKS proxy, direct clear-net fallback is disabled, WebRTC is disabled, and persistent profile paths are either ephemeral or wiped.

## CEF Policy Enforcement Scaffolding

`docs/cef-enforcement-plan.md` is the authoritative mapping from Rust policy modules to future CEF/Chromium hooks. Native scaffolding lives in:

- `apps/desktop/native/include/ltor_desktop/cef_policy_enforcement.hpp`
- `apps/desktop/native/src/cef_policy_enforcement.cpp`

Key types:

- `CefPolicyArea` — tor/network, storage, fingerprint, tracker blocking, site isolation, navigation, downloads
- `CefEnforcementStatus` — `planned`, `not_implemented`, or `sdk_present_not_wired`
- `PlannedCefHook` / `CefEnforcementPoint` — one future hook with CEF integration point and Rust policy source
- `CefPolicyEnforcementPlan` — compile-safe plan built at startup from `AppConfig`

The plan never sets `enforcement_active` to true in placeholder builds. `BrowserShell` prints a summary before placeholder CEF initialization. When `LTOR_CEF_ROOT` is configured, hooks report `sdk_present_not_wired` instead of `not_implemented`, but no handlers are registered yet.

Planned handler wiring order:

1. Load and validate Rust policy bundle.
2. Start or connect to Tor; wait for `Ready`.
3. Build `CefPolicyEnforcementPlan`.
4. Apply `CefSettings`, command-line switches, and request context defaults.
5. Register `CefRequestHandler`, `CefDownloadHandler`, and permission handlers.
6. Create ephemeral profile and browser contexts.
7. Unlock navigation when Tor is Ready and handlers are registered.
8. On New Identity / close, run storage and download wipe hooks.

## Native Browser Shell

The native shell is split into:

- `main.cpp`: thin process entry point.
- `DesktopApplication`: application-level runner.
- `AppConfig`: explicit privacy and CEF configuration defaults.
- `BrowserShell`: lifecycle abstraction for initialization, browser window creation, navigation, and shutdown.

Current behavior:

```text
main
  -> load default app config
  -> run DesktopApplication
  -> BrowserShell prints policy summary
  -> BrowserShell prints Tor status summary
  -> BrowserShell prints CEF policy enforcement plan summary (planned hooks only)
  -> BrowserShell validates safe placeholder defaults
  -> BrowserShell initializes placeholder CEF lifecycle
  -> BrowserShell creates placeholder browser window
  -> BrowserShell records placeholder navigation
  -> BrowserShell runs placeholder shutdown
```

The lifecycle shape exists so later CEF and Tor work has a clear place to attach without hiding security-sensitive behavior.

## Role of Rust Crates

Rust modules hold policy and lifecycle logic that should remain testable outside the UI and native host.

- `ltor-core`: shared types, application configuration, JSON policy loading and validation, and error types.
- `ltor-tor`: Tor process configuration, runtime state, bootstrap status, clear Tor startup errors, and SOCKS proxy configuration placeholders.
- `ltor-network-policy`: rules for requiring Tor, forbidding clear-net fallback, SOCKS proxy models, and planned DNS/WebRTC leak controls.
- `ltor-storage-policy`: ephemeral profile policy, storage categories, safe app-root wipe planning, and session wipe interface placeholder.
- `ltor-fingerprint-policy`: planned controls for WebRTC, WebGL, canvas, audio, fonts, timezone, language, user agent, screen/window size, hardware concurrency, device memory, media devices, permissions API, battery status, and navigator properties.
- `ltor-tracker-policy`: planned controls for third-party trackers, cookies, ads, analytics, fingerprinting scripts, social widgets, cryptominers, tracking pixels, redirect trackers, and future malware, bounce-tracking, and CNAME-cloaking placeholders.
- `ltor-isolation-policy`: planned controls for first-party site isolation, third-party storage isolation, per-site storage partitions, session-only permissions, New Identity reset behavior, and future Tor circuit isolation placeholders.
- `ltor-security-policy`: unified `Standard`, `Safer`, and `Safest` security levels that coordinate Tor, storage, fingerprint, tracker-blocking, and site-isolation policy layers.
- `ltor-native-bridge`: stable native policy summary generation for the C++ desktop shell.
- `ltor-session`: session lifecycle, New Identity action placeholder, and wipe-on-close behavior placeholder.

## Policy Configuration Loading

```text
Startup
  -> PolicyConfigLoader::load_default()
  -> read configs/browser/default-policy.json
  -> parse JSON into PolicyConfig
  -> validate privacy/security baseline
  -> convert to AppConfig inside PolicyDocument
  -> pass typed config to policy crates and future native bridge
```

Policy loading is implemented in `ltor-core` using `serde` and `serde_json`.

Current loader behavior:

- `load_default_policy()` reads `configs/browser/default-policy.json` from the repository root.
- `load_policy_from_path(path)` reads a caller-supplied JSON policy file.
- `PolicyConfigLoader::parse_json()` supports tests and future inline loading.
- `PolicyConfigError` reports malformed JSON, missing fields, unsafe values, and validation failures using file basenames instead of absolute paths where possible.
- `PolicyOverridePlaceholder` documents that runtime override support is not implemented yet.

Validated privacy baseline includes:

- Tor required and no clear-net fallback
- no persistent history, cookies, cache, localStorage, IndexedDB, or service workers
- no saved passwords, autofill, or telemetry
- extensions disabled and wipe-on-close enabled
- fingerprint protection configured, tracker blocking enabled, and site isolation enabled
- default security level set to `standard`

Still placeholder:

- applying loaded policy to CEF/Chromium runtime settings
- runtime policy overrides or per-user custom policy files outside validated research defaults
- hot-reloading policy while the browser is running

Future runtime enforcement path:

```text
PolicyDocument
  -> SecurityPolicy::from_app_config()
  -> FingerprintPolicy / TrackerPolicy / IsolationPolicy / StoragePolicy / NetworkPolicy
  -> native policy bridge
  -> CEF/Chromium flags, request interception, storage partitions, and proxy settings
```

## Native Policy Bridge

```text
Build or dev workflow
  -> ltor-policy-summary generates apps/desktop/native/generated/policy_summary.json
  -> native shell reads JSON through policy_bridge.cpp
  -> AppConfig merges bridge summary into startup output
  -> browser shell prints policy summary before placeholder CEF lifecycle
```

Native bridging is implemented as a file-based placeholder in this branch.

Current bridge behavior:

- `ltor-native-bridge` loads validated policy from `ltor-core` and writes `NativePolicySummary` JSON.
- `ltor-policy-summary` generates `apps/desktop/native/generated/policy_summary.json`.
- C++ `load_policy_summary()` parses the JSON with a minimal field extractor and falls back to safe defaults if the file is missing.
- `BrowserShell::print_policy_summary()` prints security level, Tor routing, tracker blocking, site isolation, fingerprint level, SOCKS proxy, and the no-guaranteed-anonymity disclaimer.
- `NativePolicyFfiPlaceholder` documents the future C ABI without implementing it yet.

Still placeholder:

- direct Rust/C++ linking at runtime
- passing Rust-owned structs across FFI
- applying bridge values to CEF/Chromium settings

Future Rust/C++ FFI integration:

```text
ltor_native_policy_summary_json()
  -> C++ copies JSON into owned std::string
  -> ltor_native_policy_summary_free()
  -> parse into PolicySummary
  -> native host configures Tor gating and future CEF policy hooks
```

## Native Tor Status Bridge

```text
Build or dev workflow
  -> ltor-tor-status generates apps/desktop/native/generated/tor_status.json
  -> native shell reads JSON through tor_status_bridge.cpp
  -> AppConfig merges Tor status summary into startup output
  -> browser shell prints Tor status and blocks navigation when can_browse is false
  -> React UI reads a static snapshot aligned with the generated JSON shape
```

Tor status lifecycle modeled in `ltor-tor`:

```text
NotConfigured -> Stopped -> Starting -> Bootstrapping -> Ready
                     \-> Failed
                     \-> Stopping -> Stopped
```

Current bridge behavior:

- `ltor-tor` defines `TorStatus`, `TorStatusKind`, `TorBootstrapProgress`, `TorStatusMessage`, and `TorStatusError`.
- `TorStatus::can_browse()` is false unless Tor is required and status is `Ready`, or future policy explicitly allows non-Tor mode.
- `ltor-native-bridge` writes `NativeTorStatusSummary` JSON from the default process manager placeholder state.
- `ltor-tor-status` generates `apps/desktop/native/generated/tor_status.json`.
- C++ `load_tor_status_summary()` parses the JSON with a minimal field extractor and falls back to safe defaults if the file is missing.
- `BrowserShell::print_tor_status_summary()` prints Tor state, bootstrap progress, SOCKS proxy, and browsing lock messaging.
- `BrowserShell::navigate()` refuses navigation when `can_browse` is false.
- User-facing messages are sanitized to avoid absolute paths and secrets.

Still placeholder:

- real Tor process spawning and bootstrap event parsing
- Tor control port integration
- live status updates during startup
- direct Rust/C++ FFI for Tor status
- CEF/Chromium SOCKS proxy enforcement tied to Tor readiness

Future Tor process manager integration:

```text
TorProcessManager::start()
  -> spawn or connect to Tor
  -> parse bootstrap progress from control port
  -> update TorStatus in memory
  -> regenerate or stream NativeTorStatusSummary to native shell and UI
  -> unlock browsing only when TorStatusKind::Ready and CEF proxy is configured
```

## Role of Tor Daemon

The initial Tor integration should support either:

- connecting to a system Tor daemon; or
- launching an app-managed Tor process using a controlled torrc and an ephemeral data directory.

The browser must treat Tor readiness as a prerequisite for browsing. The native Tor status bridge observes bootstrap status and prevents navigation until Tor is ready.

Current Rust behavior:

```text
TorProcessConfig
  -> launch_mode: SystemDaemon or AppManaged
  -> optional tor_binary_path
  -> optional torrc_path
  -> SOCKS proxy default: 127.0.0.1:9050

TorProcessManager::start()
  -> validates loopback SOCKS proxy
  -> rejects app-managed startup without a Tor binary path
  -> returns a not-implemented startup error instead of faking success
  -> records Failed runtime state until real startup is implemented
```

`TorRuntimeState` is separate from `TorBootstrapStatus` so the app can later distinguish process lifecycle from Tor bootstrap progress.

`TorStatus` unifies runtime state, bootstrap progress, SOCKS proxy settings, and browsing lock policy for native and UI consumers.

## Browser Session Lifecycle

```text
Launch app
  -> load default browser policy
  -> create ephemeral session state
  -> start or connect to Tor
  -> wait for Tor bootstrap readiness
  -> create CEF browser with Tor-only proxy policy
  -> allow navigation
  -> New Identity requested
       -> clear active browser state
       -> request new Tor identity when control integration exists
       -> recreate or refresh isolated session
  -> close app
       -> stop navigation
       -> wipe session storage
       -> remove ephemeral profile directory
       -> stop app-managed Tor if this app started it
```

Current native implementation only models this lifecycle. It does not yet start Tor, initialize CEF, browse, or wipe a real browser profile.

Current Rust session states are:

```text
Created -> WaitingForTor -> Ready -> Wiping -> Closed
```

New Identity uses a parallel `NewIdentityState` lifecycle:

```text
Idle -> Planning -> Wiping -> Complete
                  \-> Failed
```

`NewIdentityPlanner` builds a coordinated plan that includes:

- `WipePlan` from `ltor-storage-policy` with path-safety checks and ephemeral categories including download metadata
- `NewIdentityIsolationPlan` from `ltor-isolation-policy` for first-party contexts, site identities, storage partitions, and network isolation placeholders
- `NewCircuitRequest` / `NewCircuitResult` placeholder from `ltor-tor`

`BrowserSession::plan_new_identity()` and `execute_new_identity_placeholder()` transition through wiping and return to `Ready` without closing the session. `begin_wipe()` for close still moves the session to `Closed` after a successful placeholder result. Future work must clear CEF storage, execute validated filesystem deletion, and request a new Tor circuit through the control port.

## New Identity Bridge

```text
Build or dev workflow
  -> ltor-new-identity-summary generates apps/desktop/native/generated/new_identity_summary.json
  -> native shell loads summary through new_identity_bridge.cpp
  -> request_new_identity_placeholder() prints planned steps and blocks navigation during wipe placeholder
  -> React UI plans and displays the same step model without claiming real deletion
```

Still placeholder:

- real CEF/Chromium storage clearing
- real filesystem deletion under validated app storage roots
- Tor control port `SIGNAL NEWNYM` or equivalent circuit rotation
- live UI/native bridge updates during wipe execution

## Navigation Policy

```text
NavigationRequest + NavigationContext
  -> NavigationPolicy::evaluate()
  -> NavigationDecision (Allow | Block | Defer | WarnThenAllow)
  -> native shell / UI placeholder handler
  -> future CEF navigation and request interception
```

Navigation is blocked when:

- Tor is required and Tor is not Ready
- New Identity wipe is in progress
- clear-net fallback would be required
- the URL is empty, malformed, `file://`, an extension URL, an external app scheme, or a telemetry-like endpoint

Navigation may be allowed for `https://`, `.onion`, and internal browser pages when Tor is ready. `http://` uses a `WarnThenAllow` placeholder. Downloads defer to future download policy. Permitted web navigation defers until CEF enforcement is implemented.

Current bridge behavior:

- `ltor-navigation-policy` evaluates requests using `url` crate parsing without network access or DNS resolution.
- `ltor-navigation-summary` generates `apps/desktop/native/generated/navigation_policy_summary.json`.
- C++ `evaluate_navigation_policy()` mirrors the core placeholder rules for native `navigate()`.
- React UI evaluates the same policy shape locally for address bar previews.

Still placeholder:

- real CEF navigation and request interception
- tracker-policy request controls at navigation time
- site-isolation context binding during navigation
- download manager handoff
- external scheme user-confirmation UI

## Download Policy

```text
DownloadRequest + DownloadContext
  -> DownloadPolicy::evaluate()
  -> DownloadDecision (Allow | Block | DeferUntilTorReady | WarnThenAllow | RequireUserConfirmation)
  -> future CEF download handler
  -> user-chosen destination may retain completed file
  -> partial metadata and partial files wiped on New Identity / close
```

Default privacy behavior:

- downloads deferred until Tor is Ready
- no persistent download metadata, referrers, cookies, headers, or resume tokens
- resume mode `SameSessionOnly` by default; `CrossSessionOptIn` is explicit opt-in only
- partial-download tracking included in New Identity and close wipe plans
- navigation policy hands off `is_download_placeholder` requests to download policy evaluation

Still placeholder:

- real CEF download handler and filesystem writes
- malware/phishing scanning integration
- download history UI
- cross-session resume UX

## Storage Lifecycle

L.T.O.R should avoid persistent personal browsing data by design. The intended default storage lifecycle is:

```text
Create per-session profile directory
  -> store runtime-only browser data there
  -> do not save history, cookies, cache, passwords, or autofill
  -> wipe cookies, cache, history, IndexedDB, service workers, and local storage on New Identity
  -> delete the session profile directory on close
```

Security-sensitive cleanup must be tested. A successful UI action is not enough evidence that storage was removed.

Current Rust storage behavior:

```text
StoragePolicy::ephemeral_default()
  -> persistence disabled for history, cookies, cache, localStorage,
     IndexedDB, service workers, passwords, autofill, site permissions,
     downloads metadata, partial-download tracking, download source
     metadata, download resume tokens, crash reports, and telemetry data
  -> wipe_on_close = true
  -> paused downloads resume only in the same active browser session
  -> cross-session resumable downloads opt-in = false

StorageScope::new(app_storage_root, profile_directory)
  -> requires absolute paths
  -> rejects empty paths, /, home directory, and repository root
  -> requires profile_directory to live inside app_storage_root

WipePlan
  -> describes categories to wipe
  -> does not delete files
  -> only references validated app storage scope
```

Future CEF integration points:

- map `StorageCategory::Cookies` to Chromium cookie storage
- map `StorageCategory::HttpCache` to Chromium HTTP and media cache paths
- map `StorageCategory::LocalStorage` and `StorageCategory::IndexedDb` to origin storage directories
- map `StorageCategory::ServiceWorkers` to service worker registrations and cache storage
- map `StorageCategory::SitePermissions` to Chromium content settings
- map downloads metadata, partial-download tracking, download source metadata, and resume tokens to app-owned metadata paths
- keep original URLs, referrers, cookies, headers, and resume tokens out of persistent storage by default
- execute deletion only under the validated `app_storage_root`

Cross-session resumable downloads are a future opt-in placeholder, not default behavior. Enabling that mode would be a privacy tradeoff because local resume metadata can reveal browsing history even after browser content storage has been cleared.

## Network Routing Lifecycle

```text
Load policy: tor_required = true, clearnet_fallback_allowed = false
  -> configure Tor SOCKS proxy address
  -> block browsing until Tor is ready
  -> configure Chromium/CEF proxy settings
  -> disable direct DNS and proxy-bypass paths
  -> disable WebRTC unless a future policy explicitly enables it
  -> run DNS, WebRTC, and proxy-bypass leak tests
```

Network routing enforcement is not implemented yet. The current repository contains only the policy model and build skeleton.

Current network policy model includes:

- Tor required by default.
- Clear-net fallback forbidden by default.
- SOCKS proxy endpoint configuration.
- Planned DNS leak prevention control.
- Planned WebRTC blocking control.

## Fingerprint Resistance Lifecycle

```text
Load policy: fingerprint_protection_level = standard
  -> derive per-surface controls from ltor-fingerprint-policy
  -> disable WebRTC by default
  -> restrict WebGL, canvas, audio, and fonts by default
  -> normalize timezone to UTC and language to en-US
  -> block media devices unless a future explicit policy enables them
  -> bucket screen and window metrics with planned letterboxing
  -> normalize hardware concurrency and device memory where exposed
  -> restrict permissions API and navigator properties
  -> disable battery status APIs where applicable
  -> apply stricter controls when the user selects Safer or Safest
  -> run fingerprint surface tests after CEF integration exists
```

Fingerprint resistance is policy-only today. The Rust model can produce `planned_controls()`, `controls_for_level(level)`, and `surfaces_requiring_cef_integration()`, but CEF/Chromium is not configured from these values yet.

Current fingerprint policy model includes:

- `FingerprintProtectionLevel`: `Standard`, `Safer`, and `Safest`.
- `FingerprintSurface`: WebRTC, WebGL, canvas, audio, timezone, language, user agent, fonts, screen size, window size, hardware concurrency, device memory, media devices, permissions API, battery status, and navigator properties.
- `FingerprintControl`: `Disabled`, `Restricted`, `Normalized`, and `Allowed`.
- Privacy-preserving Standard defaults that aim to keep users in a common low-entropy cohort rather than bespoke per-user settings.
- Validation that rejects WebRTC allow-lists and media-device allow-lists in the default policy.
- An explicit disclaimer that fingerprint resistance reduces risk but does not guarantee anonymity.

Future CEF integration points:

- map `FingerprintSurface::WebRtc` to Chromium WebRTC and ICE disable flags
- map `FingerprintSurface::WebGl` to WebGL vendor/renderer reporting constraints
- map `FingerprintSurface::Canvas` to canvas readback noise or permission gating
- map `FingerprintSurface::Audio` to AudioContext processing constraints
- map `FingerprintSurface::Timezone` and `FingerprintSurface::Language` to JavaScript and Intl overrides
- map `FingerprintSurface::UserAgent` to a cohort-stable user agent string
- map `FingerprintSurface::Fonts` to font enumeration limits
- map `FingerprintSurface::ScreenSize` and `FingerprintSurface::WindowSize` to letterboxing and viewport buckets
- map `FingerprintSurface::HardwareConcurrency` and `FingerprintSurface::DeviceMemory` to normalized navigator values
- map `FingerprintSurface::MediaDevices` to `enumerateDevices` blocking
- map `FingerprintSurface::PermissionsApi` to coarse permission reporting
- map `FingerprintSurface::BatteryStatus` to API disablement
- map `FingerprintSurface::NavigatorProperties` to platform, plugin, and related property normalization

## Tracker Blocking Lifecycle

```text
Load policy: tracker_blocking_enabled = true, tracker_protection_level = standard
  -> derive built-in blocking rules from ltor-tracker-policy
  -> block known third-party trackers by default
  -> block third-party cookies by default
  -> block known tracking pixels by default
  -> block cryptominers by default
  -> keep external filter lists disabled by default
  -> keep user rules disabled by default
  -> apply Aggressive rules for ads, analytics, social widgets, and redirect trackers
  -> apply Strict rules for fingerprinting scripts and future list-based protections
  -> evaluate requests through placeholder policy logic until CEF interception exists
  -> run tracker-blocking tests after CEF integration exists
```

Tracker blocking is policy-only today. The Rust model can produce `default_standard()`, `rules_for_level(level)`, `evaluate_request_placeholder(request)`, `planned_request_controls()`, and `surfaces_requiring_cef_integration()`, but CEF/Chromium does not intercept requests from these values yet.

Current tracker policy model includes:

- `TrackerProtectionLevel`: `Standard`, `Aggressive`, and `Strict`.
- `TrackerCategory`: third-party trackers, third-party cookies, ads, analytics scripts, fingerprinting scripts, social widgets, cryptominers, malware/phishing lists, tracking pixels, redirect trackers, bounce tracking, and CNAME cloaking.
- `ContentBlockingRule`, `RuleAction`, `RuleSource`, and `RuleEvaluation` for built-in, external-list, user-rule, and temporary-session rule sources.
- Privacy-preserving Standard defaults that use common cohort blocking behavior instead of per-user custom defaults.
- Validation that rejects enabled external filter lists and user rules in the default policy.
- An explicit disclaimer that blocking reduces tracking but does not guarantee anonymity.

Future CEF integration points:

- map `TrackerIntegrationSurface::NetworkRequestInterception` to CEF request handlers and Chromium network service hooks
- map `TrackerIntegrationSurface::SubresourceFilter` to subresource blocking and declarative rule application
- map `TrackerIntegrationSurface::CookieBlocking` to third-party cookie controls
- map `TrackerIntegrationSurface::RedirectChainInspection` to redirect-tracker mitigation
- map `TrackerIntegrationSurface::DnsCnameInspection` to future CNAME-cloaking detection

## Site Isolation Lifecycle

```text
Load policy: site_isolation_enabled = true, isolation_level = standard
  -> derive isolation settings from ltor-isolation-policy
  -> enable first-party site isolation
  -> isolate third-party storage by default
  -> block cross-site cookies by default
  -> keep site permissions session-only
  -> keep storage partitions session-only
  -> avoid persistent site identity by default
  -> clear all site contexts on New Identity
  -> represent Tor circuit isolation as a future placeholder only
  -> apply stricter isolation when the user selects Strict or Maximum
  -> run isolation tests after CEF storage partition integration exists
```

Site isolation is policy-only today. The Rust model can produce `default_standard()`, `isolation_for_level(level)`, `context_for_url_placeholder(url)`, `planned_storage_partitions()`, `planned_network_isolation()`, and `surfaces_requiring_cef_integration()`, but CEF/Chromium does not create real storage partitions from these values yet.

Current isolation policy model includes:

- `IsolationLevel`: `Standard`, `Strict`, and `Maximum`.
- `IsolationScope`: first-party site, third-party storage, per-site cookie jar, localStorage, IndexedDB, cache, permissions, per-tab temporary identity, session-only isolation, New Identity reset, cross-site tracking prevention, and future Tor circuit isolation.
- `SiteIdentity`, `FirstPartyContext`, `StoragePartitionPolicy`, and `NetworkIsolationPolicy`.
- Privacy-preserving Standard defaults that use common cohort isolation behavior instead of per-user custom partitions.
- Validation that rejects persistent site identity, cross-site cookies, and enabled Tor circuit isolation in the default policy.
- An explicit disclaimer that isolation reduces cross-site tracking but does not guarantee anonymity.

Future CEF integration points:

- map `IsolationIntegrationSurface::StoragePartition` to Chromium storage partitions and profile scoping
- map `IsolationIntegrationSurface::CookieJar` to per-site cookie jar behavior
- map `IsolationIntegrationSurface::SiteInstance` to site-instance and process isolation hooks
- map `IsolationIntegrationSurface::PermissionStore` to session-only permission storage
- map `IsolationIntegrationSurface::HttpCachePartition` to per-site cache partitions
- map `IsolationIntegrationSurface::NetworkContext` to network isolation and cross-site tracking prevention
- map `IsolationIntegrationSurface::TorCircuitMapping` to future per-context Tor circuit isolation

## Security Level Lifecycle

```text
Load policy: security_level = standard
  -> derive unified profile from ltor-security-policy
  -> coordinate fingerprint, tracker-blocking, and site-isolation sub-policy levels
  -> enforce Tor required and no clear-net fallback
  -> enforce ephemeral storage, wipe-on-close, and New Identity wipe
  -> disable WebRTC, extensions, telemetry, and cross-session resumable downloads
  -> apply Standard browser API restrictions for WebGL, canvas, audio, and media devices
  -> apply Safer or Safest restrictions when selected in future runtime switching
  -> run coordinated policy tests after CEF integration exists
```

Security levels are policy-only today. The Rust model can produce `default_standard()`, `profile_for_level(level)`, `controls_for_level(level)`, `planned_policy_bundle()`, and `surfaces_requiring_cef_integration()`, but CEF/Chromium does not enforce the coordinated bundle yet.

Current security policy model includes:

- `SecurityLevel`: `Standard`, `Safer`, and `Safest`.
- `SecurityFeature` and `SecurityControl` for Tor routing, storage, fingerprint surfaces, tracker blocking, site isolation, media devices, JavaScript restrictions, downloads metadata, extensions, and telemetry.
- `SecurityPolicyProfile` mapping each security level to fingerprint, tracker, and isolation sub-policy levels.
- `PlannedPolicyBundle` referencing the existing policy crates without overcoupling runtime enforcement.
- Validation that rejects clear-net fallback, extensions, telemetry, and cross-session resumable downloads in the default policy.
- An explicit disclaimer that security levels reduce risk but do not guarantee anonymity.

Security level coordination:

- `Standard` -> fingerprint `Standard`, tracker `Standard`, isolation `Standard`
- `Safer` -> fingerprint `Safer`, tracker `Aggressive`, isolation `Strict`
- `Safest` -> fingerprint `Safest`, tracker `Strict`, isolation `Maximum`

Future CEF integration points:

- map `SecurityIntegrationSurface::TorProxyRouting` to Tor-only network enforcement
- map `SecurityIntegrationSurface::EphemeralProfile` to ephemeral profile and wipe behavior
- map `SecurityIntegrationSurface::FingerprintControls` to fingerprint policy enforcement
- map `SecurityIntegrationSurface::RequestBlocking` to tracker-blocking enforcement
- map `SecurityIntegrationSurface::StoragePartitions` to site-isolation enforcement
- map `SecurityIntegrationSurface::PermissionStore` to session-only permission behavior
- map `SecurityIntegrationSurface::MediaDeviceAccess` to media-device blocking or permission gating
- map `SecurityIntegrationSurface::JavaScriptPolicy` to future JavaScript restriction modes
- map `SecurityIntegrationSurface::ExtensionHost` to extension disablement
- map `SecurityIntegrationSurface::TelemetryPipeline` to telemetry disablement

## CEF SDK Layout

Expected local developer layout:

```text
/path/to/cef_binary/
  include/
  libcef_dll/
  Resources/
  Release/
  cmake/
```

Configure with:

```sh
cmake -S . -B build -DLTOR_CEF_ROOT=/path/to/cef_binary
```

Future CMake work should include CEF's CMake files, build or link `libcef_dll_wrapper`, link `libcef`, and copy platform runtime files into the executable output directory. Until that work exists, L.T.O.R builds the placeholder shell. See `docs/cef-enforcement-plan.md` for the hook-by-hook enforcement roadmap.
