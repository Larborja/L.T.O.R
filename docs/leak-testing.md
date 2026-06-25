# Leak Testing

L.T.O.R uses **leak-test fixtures** to model how future runtime enforcement will verify DNS, network, storage, and fingerprint leak resistance. This document describes what runs in normal CI versus what still requires CEF/Tor integration.

## Scope and limits

- Leak-test fixtures validate **policy defaults** and **planned expectations**.
- They do **not** claim L.T.O.R currently prevents all leaks.
- They do **not** claim full anonymity.
- Runtime leak validation still requires future CEF/Tor integration.

Normal CI (`cargo test --workspace`, `./scripts/check-rust.sh`) runs **policy/static tests** only. No CEF SDK, Tor binary, live network, external websites, packet capture, or elevated privileges are required.

## Crate and modules

| Module | Path |
|--------|------|
| Fixtures | `crates/ltor-policy-tests/src/leak_tests.rs` |
| Integration tests | `crates/ltor-policy-tests/tests/leak_tests.rs` |

## Validation modes

| Mode | When used |
|------|-----------|
| **Policy/static test** | Default CI — Rust policy crates, navigation gate, wipe planning |
| **Runtime validation** | Future CEF/Tor/manual work — DNS prefetch, live WebRTC pages, proxy routing |

## Leak categories

| `LeakCategory` | Planned check | Default expectation |
|----------------|---------------|---------------------|
| `DirectClearnetNetwork` | No direct HTTP(S)/socket bypass of Tor SOCKS | Defer until runtime enforcement |
| `DnsOutsideTor` | No OS/Chromium DNS outside Tor | Runtime validation (CEF) |
| `WebrtcLocalIpExposure` | WebRTC peer APIs disabled by default | Disabled by policy |
| `ExternalProtocolLaunch` | `mailto:`, `magnet:`, etc. blocked at navigation gate | Block |
| `PersistentStorageAfterWipe` | New Identity wipe plan + scoped test cleanup | Best-effort scoped wipe |
| `CrossSiteStorageReuse` | Cross-site cookies/storage partitioned | Restricted by policy |
| `UniqueFingerprintSurface` | High-entropy surfaces restricted | Restricted by policy |
| `TelemetryCrashReportEmission` | Telemetry/crash pipelines off | Disabled by policy |
| `DownloadMetadataPersistence` | Download metadata in wipe plan | Best-effort scoped wipe |
| `UnsafeFileUrlAccess` | Sensitive `file://` URLs blocked | Block |

## Runtime requirements

| `LeakTestRuntimeRequirement` | Meaning |
|-------------------------------|---------|
| `SimulatedStaticOnly` | Safe for normal CI |
| `RequiresCefIntegration` | Needs CEF handler wiring |
| `RequiresTorRuntime` | Needs Tor daemon / SOCKS |
| `RequiresOptionalTorConnectivity` | Opt-in TCP probe (`LTOR_RUN_TOR_CONNECTIVITY_TESTS=1`) |
| `RequiresManualValidation` | Human-driven validation outside CI |

## Related harnesses

- **Navigation/action gate** — `file://`, external protocols, Tor-not-ready blocking
- **Storage wipe verification** — best-effort scoped cleanup (not secure deletion)
- **Fingerprint policy** — WebRTC and media device controls
- **Security policy** — telemetry disabled
- **Download policy** — metadata wipe categories
- **Network policy** — Tor-only routing placeholder
- **Optional Tor connectivity** — separate opt-in TCP SOCKS probe

## Running tests

```sh
cargo test -p ltor-policy-tests --test leak_tests
cargo test -p ltor-policy-tests leak_tests::
```

Optional Tor connectivity (not part of leak fixtures):

```sh
LTOR_RUN_TOR_CONNECTIVITY_TESTS=1 cargo test -p ltor-policy-tests --test tor_connectivity
```

## Related documents

- `docs/security-tests.md` — full security test matrix
- `docs/runtime-leak-validation.md` — manual/runtime leak validation plan (native bridge)
- `docs/security-threat-model-alpha.md` — alpha security threat model and claim boundaries
- `docs/cef-enforcement-plan.md` — future CEF hook mapping
