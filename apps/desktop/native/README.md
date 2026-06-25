# Native Desktop Host

This directory contains the Linux desktop C++ host placeholder.

Current status:

- builds a small `ltor-desktop` executable
- `NativeRuntimeShell` centralizes startup sequencing and prints a concise runtime scaffold report
- loads policy, Tor status, enforcement state, and action gate summaries from `generated/*.json`
- prints a CEF policy enforcement plan summary (planned hooks only — **not active**)
- has a native application entry point, app config object, policy bridge placeholder, and browser shell abstraction
- does not create a real browser window
- does not initialize CEF
- does not perform real navigation
- does not link Rust crates directly yet

Runtime scaffold:

- `runtime_shell.hpp` / `runtime_shell.cpp` — `NativeRuntimeShell`, `RuntimeShellStatus`, startup phases, launch modes
- `BrowserShell::run()` bootstraps the runtime scaffold before placeholder lifecycle steps
- startup report states `cef_runtime_active: false` and that L.T.O.R is not fully enforcing browser privacy yet
- launch modes are documentation/runtime-state values only (`placeholder_only`, `cef_runtime_required`, `tor_runtime_required`, `future_full_runtime`)

## Transition path toward CEF

| Stage | What exists | CEF SDK required? |
|-------|-------------|-------------------|
| **Today — placeholder shell** | Policy bridges, runtime scaffold, hook stubs, action gate adapter | No |
| **Local SDK detection** | `LTOR_CEF_ROOT` / `third_party_local/cef/`; CMake sets `LTOR_CEF_SDK_CONFIGURED` | Optional (local only) |
| **Future — basic browser window** | `CefInitialize`, resources copy, minimal browser view, React UI load | Yes (local) |
| **Future — enforcement** | Real CEF callbacks wired to `CefActionGateHookAdapter` | Yes (local) |

Local CEF setup is documented in `docs/cef-local-build.md`. CI does not download or use the SDK.

Policy bridge placeholder:

- Rust crate `ltor-native-bridge` generates `generated/policy_summary.json`
- C++ reads that JSON at startup through `policy_bridge.cpp`
- future work should replace the JSON file bridge with a minimal Rust/C++ FFI boundary

CEF policy enforcement scaffolding:

- `cef_policy_enforcement.hpp` / `cef_policy_enforcement.cpp` define compile-safe placeholder types
- `CefPolicyEnforcementPlan` maps Rust policy modules to future CEF/Chromium hooks
- runtime scaffold reports planned hook count and `enforcement_active: false`
- no real CEF headers are required when the SDK is missing

Planned CEF handlers and hooks (documented, not wired):

| Area | Planned hooks |
|------|---------------|
| Tor/network | SOCKS proxy, host/port, no clearnet fallback, DNS leak prevention, WebRTC IP leak prevention, background service blocking |
| Storage | Ephemeral profile, session-only cache, cookies, localStorage, IndexedDB, service workers, permissions, download metadata |
| Fingerprint | WebRTC disabled, WebGL restricted, canvas gate, audio restrictions, timezone/language, user agent, fonts, window letterboxing, media devices |
| Tracker blocking | Request interception, third-party classification, cookie policy, filter lists, redirect trackers, social widgets |
| Site isolation | Storage partitions, first-party context, per-site cookie jar, New Identity clearing, Tor circuit placeholder |
| Navigation | Before-browse handler, scheme validation, Tor readiness lock, New Identity wipe lock, external scheme blocking |
| Downloads | Download handler, metadata rules, same-session resume, dangerous file warning, partial-download wipe |

See `docs/cef-enforcement-plan.md` for the full hook-to-CEF integration mapping and `docs/cef-local-build.md` for local SDK placement.

Future work should add CEF startup, Linux window integration, Rust FFI boundaries, Tor readiness gating, handler registration, and session cleanup calls.
