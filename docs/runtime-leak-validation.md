# Runtime leak validation

This document describes the **manual/runtime leak validation framework** for L.T.O.R. It documents how developers will validate privacy behavior once local CEF and Tor are installed, while keeping normal CI safe and offline.

## Scope and limits

- Leak validation reports **policy defaults**, **planned runtime checks**, and a **manual validation plan**.
- They do **not** claim anonymity, leak-free operation, or complete fingerprint protection.
- They do **not** perform live network leak tests in normal CI.
- Manual runtime checks require a **local CEF SDK** and **Tor** installation.

Normal CI exercises static (`ci_static`) checks only. No CEF SDK, Tor binary, live network, packet capture, or external websites are required.

## Rust model

| Component | Path |
|-----------|------|
| Adapter | `crates/ltor-native-bridge/src/runtime_leak_validation.rs` |
| Demo binary | `ltor-runtime-leak-validation-demo` |

Summary fields include:

- `anonymity_guaranteed: false`
- `leak_free_claimed: false`
- `complete_protection_claimed: false` (from fingerprint scaffold)
- `secure_deletion_claimed: false` (from storage scaffold)

Each checklist item reports:

| Field | Values |
|-------|--------|
| `category` | e.g. `tor_readiness_proxy`, `dns_host_resolver` |
| `check_type` | `ci_static`, `manual_runtime`, `future_automated` |
| `current_status` | `covered_by_policy`, `manual_required`, `not_yet_tested`, `blocked_by_default`, `planned` |
| `live_network_required` | `true` only for manual/future checks |
| `cef_required` | whether local CEF is needed for full validation |
| `tor_required` | whether local Tor is needed for full validation |
| `limitation_note` | short scope boundary |

## Validation categories

| Category | CI-static coverage | Manual runtime |
|----------|-------------------|----------------|
| Tor readiness and proxy state | Planned proxy summary | Confirm SOCKS endpoint in live CEF |
| DNS / host resolver | Documented only | Confirm no system resolver use |
| Clearnet fallback prevention | Policy + proxy flags | Confirm no clearnet when Tor down |
| WebRTC local IP exposure | `webrtc_policy: disabled` | Confirm WebRTC disabled in CEF |
| External navigation gate | Sample gate decisions | Confirm clearnet navigation gated |
| Download gate and metadata | Planned defer/block | Confirm no auto-open / metadata persistence |
| Permission gate | Sensitive permissions blocked | Confirm geolocation/camera blocked |
| External protocol gate | Protocols blocked | Confirm mailto/magnet blocked |
| Storage profile/cache cleanup | Ephemeral paths planned | Inspect profile after New Identity |
| Cookies/localStorage/session | Documented only | Inspect storage after session reset |
| Fingerprint preferences | Summary matches policy | Confirm CEF flags match security level |
| New Identity cleanup | Wipe plan available | Confirm best-effort cleanup (not secure deletion) |
| Runtime integration consistency | Summary fields stable | Compare live behavior to report |

## Scripts

```bash
./scripts/run-runtime-leak-validation.sh --check-only   # CI-safe static validation
./scripts/run-runtime-leak-validation.sh --summary      # Human-readable report
./scripts/run-runtime-leak-validation.sh --manual-plan  # Manual steps (no live tests)
./scripts/run-runtime-leak-validation.sh --json         # JSON summary
./scripts/ltor-prototype.sh leak-check                  # Launcher alias
```

Default modes make **no network calls** and do **not** run live leak tests.

## Manual runtime plan

When local CEF and Tor are available, developers can follow the manual plan:

1. Confirm CEF/Chromium uses the configured Tor SOCKS endpoint.
2. Confirm DNS does not use the system resolver.
3. Confirm no clearnet fallback when Tor is unavailable.
4. Confirm WebRTC is disabled or restricted.
5. Confirm external navigation stays gated until Tor readiness.
6. Confirm downloads defer or block; metadata is not persisted across New Identity.
7. Confirm sensitive permissions remain blocked by default.
8. Confirm external protocols (`mailto:`, `magnet:`, etc.) are blocked.
9. Confirm ephemeral profile/cache paths are used; best-effort cleanup on New Identity.
10. Confirm cookies/localStorage/session state do not survive New Identity (best-effort only).
11. Confirm fingerprint preference summary matches the selected security level.
12. Compare runtime integration report fields with live CEF behavior.

These checks improve visibility into runtime behavior. They **do not prove anonymity** or leak-free operation.

## Static validations

The CI-safe report validates:

- `anonymity_guaranteed: false` and `leak_free_claimed: false`
- `complete_protection_claimed: false` and `secure_deletion_claimed: false`
- `cef_proxy_clearnet_fallback_allowed: false` (via proxy summary)
- All validation categories present
- CI-static checks do not require live network
- Prohibited claim phrases are absent (or appear only in negated contexts)

Prohibited phrases include: `untraceable`, `guaranteed anonymous`, `leak-free`, `fingerprint-proof`, `complete fingerprint protection`, and unqualified `secure deletion` claims.

## Related docs

- `docs/leak-testing.md` — policy-level leak test fixtures (`ltor-policy-tests`)
- `docs/runtime-integration.md` — cross-component integration summary
- `docs/tor-proxy-settings.md` — Tor SOCKS proxy scaffold
- `docs/fingerprint-runtime-preferences.md` — fingerprint preference scaffold
- `docs/storage-isolation.md` — ephemeral storage and cleanup planning
- `docs/security-threat-model-alpha.md` — alpha threat model and claim boundaries
- `docs/prototype-release-prep.md` — alpha release-readiness checklist
- `docs/open-source-governance.md` — governance and safe wording policy
- `docs/alpha-hardening-checklist.md` — final serious-alpha docs/scaffold checklist
- `docs/local-alpha-runtime-validation.md` — local alpha runtime validation workflow
- `docs/local-macos-alpha-package.md` — local unsigned macOS alpha package
- `docs/private-alpha-release-prep.md` — private alpha GitHub Release prep
