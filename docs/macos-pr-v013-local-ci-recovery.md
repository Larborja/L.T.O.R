# PR (v0.1.3 lethe://home) — Local CI Recovery Evidence

**Lethe Browser** — cross the river of forgetfulness. Leave no digital tracks behind.

| Field | Value |
|-------|-------|
| **Recorded (UTC)** | `2026-09-17T10:07:18Z` (validation run) |
| **Branch** | `feature/v0.1.3-lethe-home-internal-url` |
| **Validated tip before this docs commit** | `5e861ce1213eb770509c06349205444dffc1f05d` |
| **Checkout** | `PRIMARY` (`ltor-browser-code`; clean after record commit) |
| **Base** | `main` |
| **Overall result** | **`LOCAL_EQUIVALENT_PASS`** |

> This record documents **local equivalents** of required GitHub Actions jobs and related CI-safe scripts. It is **not** a claim of “GitHub CI PASS”.  
> **`LOCAL_EQUIVALENT_PASS` — GitHub Actions execution unavailable due to billing/minutes exhaustion.**

---

## Required CI job names (`.github/workflows/ci.yml`)

| Required job name | Local equivalent script |
|-------------------|-------------------------|
| UI build | `./scripts/check-ui.sh` |
| Rust fmt and tests | `./scripts/check-rust.sh` |
| Native placeholder build | `./scripts/check-native-placeholder.sh` |

---

## Local CI equivalents (must pass)

| Check | Exact command | Result |
|-------|---------------|--------|
| Rust fmt and tests (CI job equivalent) | `./scripts/check-rust.sh` | **PASS** (exit 0) |
| UI build (CI job equivalent) | `./scripts/check-ui.sh` | **PASS** (exit 0) |
| Native placeholder build (CI job equivalent) | `./scripts/check-native-placeholder.sh` | **PASS** (exit 0) |
| v0.1.3 lethe home internal URL | `./scripts/check-v0.1.3-lethe-home-internal-url.sh` | **PASS** (exit 0) |
| Cargo fmt (explicit) | `cargo fmt --all --check` | **PASS** (exit 0) |
| Cargo test workspace (explicit, sanitized env) | See command block below | **PASS** (exit 0) |
| Private-alpha release artifact boundaries | `./scripts/check-private-alpha-release-artifact-boundaries.sh` | **PASS** (exit 0) |
| macOS public-release signing scaffolding | `./scripts/check-macos-public-release-signing.sh` | **PASS** (exit 0) |
| Security threat model | `./scripts/check-security-threat-model.sh` | **PASS** (exit 0) |

### Explicit workspace test command

```bash
env -u LTOR_TOR_BINARY -u LTOR_CEF_ROOT -u LTOR_RUN_TOR_RUNTIME_TESTS \
  -u LTOR_TOR_DATA_DIR -u LTOR_TOR_SOCKS_HOST -u LTOR_TOR_SOCKS_PORT \
  -u LTOR_TOR_CONTROL_PORT \
  -u LTOR_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS \
  -u LTOR_PRIVATE_ALPHA_LOCAL_APP_TOR_PROXY_SMOKE \
  -u LTOR_CEF_ATTEMPT_FIRST_WINDOW \
  -u LTOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTE \
  -u LTOR_PRIVATE_ALPHA_MANUAL_VALIDATION_ACKNOWLEDGED \
  -u LTOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_ATTEMPT \
  -u LTOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_ENABLE \
  cargo test --workspace -- --test-threads=1
```

**Result:** **PASS** (exit 0).

No live Tor spawn, Apple credential use, notarisation submit, codesign execute, or GitHub Release upload was performed by these checks.

---

## Verdict

**`LOCAL_EQUIVALENT_PASS`** for `feature/v0.1.3-lethe-home-internal-url` at tip `5e861ce` (plus this validation/docs commit).

- Required local CI job equivalents: all **PASS**
- Explicit `cargo fmt` + sanitized `cargo test --workspace`: **PASS**
- v0.1.3 / signing / boundary / threat-model CI-safe scripts: **PASS**
- GitHub Actions: expected **unavailable / billing-minutes limited** — do not claim remote green checks
- Product Owner manual validation: **PASS** (see `docs/v0.1.3-lethe-home-internal-url.md`)

Do not merge until Product Owner authorises. No release/tag/signing/notarisation.
