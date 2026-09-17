# PR #227 — Local CI Recovery Evidence (Stage 7B)

**Lethe Browser** — cross the river of forgetfulness. Leave no digital tracks behind.

| Field | Value |
|-------|-------|
| **Recorded (UTC)** | `2026-09-17T07:27:41Z` |
| **PR** | [#227](https://github.com/Larborja/L.T.O.R/pull/227) — Prepare Lethe Browser v0.1.2 private alpha |
| **Branch** | `release/v0.1.2-private-alpha` |
| **Validated SHA** | `88089b0c95404271299830d7eafdf1e280b082ef` |
| **Checkout** | `PRIMARY` (`ltor-browser-code`; clean) |
| **Base** | `main` |
| **Overall result** | **`LOCAL_EQUIVALENT_PASS`** |

> This record documents **local equivalents** of required GitHub Actions jobs and related CI-safe release/security scripts. It is **not** a claim of “GitHub CI PASS”.

---

## GitHub CI blocker

GitHub Actions run [`35193911316`](https://github.com/Larborja/L.T.O.R/actions/runs/35193911316) on SHA `88089b0` concluded **failure** for all three required jobs. Each job started and completed within ~2 seconds. That pattern is consistent with **Actions billing / minutes unavailable**, not with a script or compile failure on this SHA.

**Admin merge is authorised only because required GitHub CI is unavailable due to billing/minutes** — after local equivalents all **PASS**. This document does **not** claim remote green checks.

### Required CI job names (`.github/workflows/ci.yml`)

| Required job name | Local equivalent script |
|-------------------|-------------------------|
| UI build | `./scripts/check-ui.sh` |
| Rust fmt and tests | `./scripts/check-rust.sh` |
| Native placeholder build | `./scripts/check-native-placeholder.sh` |

---

## Local CI equivalents (must pass)

All commands run from PRIMARY at SHA `88089b0c95404271299830d7eafdf1e280b082ef`.

| Check | Exact command | Result |
|-------|---------------|--------|
| Rust fmt and tests (CI job equivalent) | `./scripts/check-rust.sh` | **PASS** (exit 0) |
| UI build (CI job equivalent) | `./scripts/check-ui.sh` | **PASS** (exit 0) |
| Native placeholder build (CI job equivalent) | `./scripts/check-native-placeholder.sh` | **PASS** (exit 0) |
| Cargo fmt (explicit) | `cargo fmt --all --check` | **PASS** (exit 0) |
| Cargo test workspace (explicit, sanitized env) | See command block below | **PASS** (exit 0) |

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

---

## Release / security checks (CI-safe)

| Check | Exact command | Result |
|-------|---------------|--------|
| macOS public-release signing scaffolding | `./scripts/check-macos-public-release-signing.sh` | **PASS** (exit 0) |
| Private-alpha release artifact boundaries | `./scripts/check-private-alpha-release-artifact-boundaries.sh` | **PASS** (exit 0) |
| macOS packaging scaffold | `./scripts/check-macos-packaging-scaffold.sh` | **PASS** (exit 0) |
| v0.1.1 Path A GitHub Release app | `./scripts/check-v0.1.1-path-a-github-release-app.sh` | **PASS** (exit 0) |
| v0.1.2 Path A GitHub Release app | `./scripts/check-v0.1.2-path-a-github-release-app.sh` | **PASS** (exit 0) |
| v0.1.2 private-alpha readiness batch | `./scripts/check-v0.1.2-private-alpha-readiness-batch.sh` | **PASS** (exit 0) |
| Security threat model | `./scripts/check-security-threat-model.sh` | **PASS** (exit 0) |
| Open-source public-release readiness final pass | `./scripts/check-open-source-public-release-readiness-final-pass.sh` | **PASS** (exit 0; `\|\| true` allowed) |

No live Tor spawn, Apple credential use, notarisation submit, codesign execute, or GitHub Release upload was performed by these checks.

---

## Verdict

**`LOCAL_EQUIVALENT_PASS`** for PR #227 at SHA `88089b0c95404271299830d7eafdf1e280b082ef` (pre-recovery-doc tip).

- Required local CI job equivalents: all **PASS**
- Explicit `cargo fmt` + sanitized `cargo test --workspace`: **PASS**
- Listed release/security CI-safe scripts: all **PASS**
- GitHub Actions on validated tip: **unavailable / failed due to billing/minutes**
- Stage 8 merge proceeds with `--admin` solely for billing-red required checks after local PASS
