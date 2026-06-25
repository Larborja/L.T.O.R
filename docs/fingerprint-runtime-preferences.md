# Fingerprint runtime preferences scaffold

This document describes the **CI-safe fingerprint runtime preferences scaffold** for future local CEF/Chromium builds. It plans privacy-related browser settings without claiming complete fingerprint protection.

## Goals

- Map `ltor-fingerprint-policy` and `ltor-security-policy` into planned CEF/Chromium preferences
- Report WebRTC, media devices, canvas/WebGL, locale, timezone, and permission-related policies
- Keep `complete_protection_claimed: false` and `runtime_enforcement_active: false` in the scaffold
- Do not grant sensitive capabilities when Tor readiness is ready

## Protection profile

| Field | Default (Standard) |
|-------|-------------------|
| `fingerprint_mode` | `standard` (maps to `safer` / `safest` via security level) |
| `webrtc_policy` | `disabled` |
| `media_devices_policy` | `disabled` |
| `geolocation_policy` | `blocked_by_default` |
| `notifications_policy` | `blocked_by_default` |
| `clipboard_policy` | `deferred_placeholder` |
| `canvas_policy` / `webgl_policy` | `restricted` (stricter at Safer/Safest) |
| `fingerprint_surface_reduction_enabled` | `true` |

## Enforcement phases

Reports distinguish:

- `policy_planned` — fingerprint policy foundation loaded
- `preference_scaffold_present` — runtime preference summary available
- `runtime_enforcement_active` — false until CEF hooks apply settings
- `not_complete_protection` — default enforcement phase wording

## Rust model

`FingerprintRuntimePreferencesAdapter` in `crates/ltor-native-bridge/src/fingerprint_runtime_preferences.rs` builds `FingerprintRuntimePreferencesSummary` from default app policy and Tor readiness wiring.

Dry-run report:

```bash
./scripts/run-local-fingerprint-demo.sh --check-only
./scripts/ltor-prototype.sh fingerprint
cargo run -p ltor-native-bridge --bin ltor-fingerprint-runtime-demo
```

## CEF local scaffold

`apps/desktop/cef/include/ltor_cef/cef_fingerprint_preferences.hpp` mirrors Rust summaries for local `ltor-cef-runtime` builds when `LTOR_CEF_FINGERPRINT_PREFERENCES_WIRED=1`.

Intended Chromium flags (not applied yet):

- `--disable-webrtc`
- `webgl_policy=restricted` (or `disabled` at Safer/Safest)

## Security level mapping

`SecurityLevel::Safer` and `Safest` tighten fingerprint sub-policy controls (for example WebGL disabled at Safer). Tor readiness does not relax WebRTC or sensitive permission defaults.

## Related docs

- `docs/cef-enforcement-plan.md` — planned CEF hook mapping
- `docs/security-tests.md` — fingerprint policy tests
- `docs/runtime-integration.md` — cross-component summary fields
- `docs/runtime-leak-validation.md` — manual/runtime leak validation plan

## Privacy note

Fingerprint preference scaffolding **reduces fingerprinting surface** but does **not** prevent all fingerprinting or guarantee anonymity.
