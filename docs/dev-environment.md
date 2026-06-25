# Development Environment

This document describes how to set up a local L.T.O.R checkout for development and how to run repeatable validation.

L.T.O.R v0.1 targets **Linux desktop** as the primary runtime. **macOS** is supported for scaffolding work: UI builds, Rust policy crates, documentation, and native placeholder compilation. Full Tor/CEF integration and leak testing remain Linux-focused future work.

## Required Tools

| Tool | Required for | Notes |
|------|--------------|-------|
| Git | all contributors | Clone and branch workflow |
| Node.js + npm | UI validation | Node.js 18+ recommended |
| Rust toolchain (`cargo`, `rustfmt`) | Rust validation | Pinned in `rust-toolchain.toml` via [rustup](https://rustup.rs/) |
| CMake 3.20+ | native placeholder (preferred) | Optional if a C++ compiler is available |
| C++17 compiler | native placeholder fallback | `c++`, `clang++`, or `g++` |

## Optional / Future Tools

| Tool | Purpose | Required now? |
|------|---------|---------------|
| CEF SDK | real Chromium embedding | No — do not vendor into the repo |
| Tor binary or system Tor | live Tor process management | No — policy placeholders only |
| Linux desktop libraries | future windowing / CEF runtime | No for current scaffolding |

## Platform Notes

### Linux (primary v0.1 target)

Linux is the intended runtime for the first usable browser build. Use Linux when validating:

- native placeholder builds with CMake
- future CEF runtime integration
- Tor process supervision
- planned leak and persistence tests

Typical packages on Debian/Ubuntu:

```sh
sudo apt update
sudo apt install git curl build-essential cmake nodejs npm
```

Install Rust separately with rustup (see below).

### macOS (scaffolding / UI / docs)

macOS is useful for:

- React UI development and `npm run build`
- Rust policy crate work and unit tests
- documentation and architecture planning
- compiling the native placeholder without CEF

macOS is **not** the v0.1 shipping target. CEF/Tor runtime behavior may differ until Linux integration is complete.

Install Xcode Command Line Tools for a C++ compiler:

```sh
xcode-select --install
```

Install other tools with Homebrew if desired:

```sh
brew install cmake node rustup-init
rustup-init
```

## Installing Rust

L.T.O.R pins the Rust toolchain in `rust-toolchain.toml`:

- channel: `stable`
- components: `rustfmt`, `clippy`

Workspace formatting defaults live in `rustfmt.toml` (edition 2021, max width 100).

### macOS / Linux (recommended)

```sh
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"
rustup show
cargo --version
```

The first `cargo` command in the repository installs the pinned toolchain automatically.

The validation script runs:

```sh
cargo fmt --all --check
cargo test --workspace
```

### Optional: Clippy

Clippy is installed as a toolchain component but is **not** run by default in CI or `scripts/check-rust.sh`. Enable it locally when you want stricter lint checks:

```sh
LTOR_CLIPPY_CHECK=1 ./scripts/check-rust.sh
```

This runs:

```sh
cargo clippy --workspace --all-targets -- -D warnings
```

Clippy may be promoted to required CI once the workspace is verified clean under `-D warnings`.

## Installing CMake

### macOS

```sh
brew install cmake
```

Or download installers from [cmake.org](https://cmake.org/download/).

### Linux

```sh
sudo apt install cmake        # Debian/Ubuntu
sudo dnf install cmake        # Fedora
```

Verify:

```sh
cmake --version
```

CMake 3.20 or newer is required by the root `CMakeLists.txt`.

## Installing Node.js

Use Node.js 18 or newer.

- macOS: `brew install node`
- Linux: distribution packages or [nodejs.org](https://nodejs.org/)

Verify:

```sh
node --version
npm --version
```

## Repository Layout

```text
apps/desktop/ui/          React browser chrome
apps/desktop/native/      C++ desktop host placeholder
apps/desktop/cef/         CEF SDK detection (optional)
crates/                   Rust policy modules
configs/                  default policy and torrc
docs/                     architecture and dev docs
scripts/                  validation scripts
```

Checked-in generated bridge JSON files live under `apps/desktop/native/generated/`. Regenerate them with Rust bridge binaries when policy output changes.

## Validation Scripts

All scripts are POSIX `sh` compatible and live in `scripts/`.

| Script | What it checks | Required tools |
|--------|----------------|----------------|
| `scripts/ltor-prototype.sh` | unified prototype launcher (`status`, `check`, `integration`, `native`, `ui`, `all`) | see `docs/local-demo.md` |
| `scripts/run-local-runtime-integration.sh` | runtime integration report (`--check-only`, `--summary`, `--json`) | cargo |
| `scripts/check-ui.sh` | `npm ci`/`npm install` if needed, then `npm run build` | Node.js, npm |
| `scripts/check-rust.sh` | `cargo fmt --all --check`, `cargo test --workspace`; optional Clippy with `LTOR_CLIPPY_CHECK=1` | cargo, rustfmt (from `rust-toolchain.toml`) |
| `scripts/check-native-placeholder.sh` | CMake build or direct C++ compile, smoke-run, prototype status dashboard | CMake **or** C++ compiler |
| `scripts/check-all.sh` | runs all three checks above | union of the above |
| `scripts/run-local-demo.sh` | local prototype runner (`--all`, `--native`, `--ui`, `--check-only`) | see `docs/local-demo.md` |
| `scripts/run-local-cef-demo.sh` | local CEF runtime demo (`--check-only`, `--navigation-check`, `--download-check`, `--permission-check`, `--protocol-check`, `--proxy-check`, `--prepare-start-page`, `--start-page`, `--build`, `--run`, `--attempt-window`) | see `docs/cef-local-build.md` |
| `scripts/run-local-tor-demo.sh` | local Tor runtime demo (`--check-only`, `--plan`, `--with-binary`, `--readiness`) | see `docs/tor-runtime.md` |
| `scripts/run-local-storage-demo.sh` | storage isolation demo (`--check-only`, `--summary`) | see `docs/storage-isolation.md` |
| `scripts/run-local-fingerprint-demo.sh` | fingerprint runtime preferences demo (`--check-only`, `--summary`) | see `docs/fingerprint-runtime-preferences.md` |
| `scripts/run-runtime-leak-validation.sh` | runtime leak validation plan (`--check-only`, `--summary`, `--manual-plan`) | see `docs/runtime-leak-validation.md` |
| `scripts/check-security-threat-model.sh` | alpha security threat model validator | see `docs/security-threat-model-alpha.md` |
| `scripts/check-prototype-release-prep.sh` | prototype release prep validator | see `docs/prototype-release-prep.md` |
| `scripts/check-macos-packaging-scaffold.sh` | macOS packaging scaffold validator | see `docs/macos-packaging-scaffold.md` |
| `scripts/check-open-source-governance.sh` | open-source governance validator | see `docs/open-source-governance.md` |
| `scripts/check-alpha-hardening-checklist.sh` | alpha hardening checklist validator | see `docs/alpha-hardening-checklist.md` |
| `scripts/check-local-alpha-runtime-validation.sh` | local alpha runtime validation validator | see `docs/local-alpha-runtime-validation.md` |
| `scripts/run-local-alpha-runtime-validation.sh` | local alpha validation runner (`--check-only`, `--manual-plan`, `--detect`) | see `docs/local-alpha-runtime-validation.md` |
| `scripts/check-local-macos-alpha-package.sh` | local macOS alpha package validator | see `docs/local-macos-alpha-package.md` |
| `scripts/build-local-macos-alpha-package.sh` | local unsigned macOS package builder (`--plan`, `--build-app`, `--zip`) | see `docs/local-macos-alpha-package.md` |
| `scripts/check-private-alpha-release-prep.sh` | private alpha release prep validator | see `docs/private-alpha-release-prep.md` |
| `scripts/package-macos-scaffold.sh` | local unsigned macOS scaffold generator | see `docs/macos-packaging-scaffold.md` |
| `scripts/check-tor-runtime.sh` | optional Tor launch planning tests (opt-in only) | cargo; Tor binary when enabled |
| `scripts/check-cef-runtime-scaffold.sh` | CEF runtime scaffold dry-run (default) or `--build` with SDK | cmake for configure checks |
| `scripts/run-visible-shell-demo.sh` | native dashboard excerpt only | CMake **or** C++ compiler |

Scripts:

- fail clearly when a required tool is missing
- do **not** install system packages
- do **not** download CEF or Tor automatically
- do **not** require CEF SDK or Tor

### Quick start

From the repository root:

```sh
./scripts/check-all.sh
```

Run individual checks:

```sh
./scripts/check-ui.sh
./scripts/check-rust.sh
./scripts/check-native-placeholder.sh
```

### Local prototype launcher

Primary command for visible prototype development:

```sh
./scripts/ltor-prototype.sh status
./scripts/ltor-prototype.sh check
./scripts/ltor-prototype.sh all
```

`check` runs CI-safe dry-runs via `run-local-demo.sh --check-only`, `run-local-cef-demo.sh --check-only`, and `run-local-tor-demo.sh --check-only`. It does not start the UI dev server.

Lower-level scripts remain available — see `docs/local-demo.md`.

### Local prototype demo

Launcher modes:

| Command | What it does |
|---------|----------------|
| `ltor-prototype.sh status` | Print capability summary (default) |
| `ltor-prototype.sh integration` | Cross-component runtime integration report |
| `ltor-prototype.sh check` | CI-safe dry-runs (demo + CEF + Tor + integration; no UI dev server) |
| `ltor-prototype.sh native` | Native placeholder dashboard excerpt |
| `ltor-prototype.sh ui` | Build UI and start Vite on `http://127.0.0.1:5173` |
| `ltor-prototype.sh all` | Native excerpt, then UI dev server |

Lower-level `run-local-demo.sh` flags (`--check-only`, `--native`, `--ui`, `--all`) remain available.

See `docs/local-demo.md`, `docs/visible-prototype.md`, `docs/prototype-roadmap.md`, and `docs/cef-local-build.md`.

### Local CEF runtime demo (optional)

Requires a local CEF SDK for `--build` and `--run`. `--check-only` is CI-safe:

```sh
./scripts/run-local-cef-demo.sh --check-only
./scripts/run-local-cef-demo.sh --navigation-check
./scripts/run-local-cef-demo.sh --download-check
./scripts/run-local-cef-demo.sh --permission-check
./scripts/run-local-cef-demo.sh --protocol-check
./scripts/run-local-cef-demo.sh --proxy-check
./scripts/run-local-cef-demo.sh --prepare-start-page
./scripts/run-local-cef-demo.sh --start-page
```

Make scripts executable if needed:

```sh
chmod +x scripts/*.sh
```

## Continuous Integration (GitHub Actions)

Workflow file: `.github/workflows/ci.yml`

Triggers:

- `pull_request` to any branch
- `push` to `main`

Jobs (Ubuntu latest, run in parallel):

| CI job | Local equivalent | What it checks |
|--------|------------------|----------------|
| `ui` | `scripts/check-ui.sh` | Node.js 20, `npm ci`/`npm install`, `npm run build` |
| `rust` | `scripts/check-rust.sh` | pinned stable Rust + rustfmt from `rust-toolchain.toml`, `cargo fmt --all --check`, `cargo test --workspace` |
| `native-placeholder` | `scripts/check-native-placeholder.sh` | CMake + build-essential, placeholder build and smoke run |

CI constraints:

- no secrets, deploy keys, or repository pushes from the workflow
- no CEF SDK download or vendoring
- no Tor binary or Tor network access
- no sensitive artifact uploads

What CI checks today:

- UI TypeScript/Vite production build
- Rust formatting and workspace unit tests
- native placeholder compile and honest placeholder smoke output

What CI does **not** check yet:

- real CEF/Chromium initialization or enforcement
- Tor process startup, bootstrap, or SOCKS proxy routing
- DNS/WebRTC/proxy leak tests
- storage persistence or New Identity filesystem wipes
- security-level runtime switching
- filter-list loading or live tracker interception

Run the same checks locally before opening a pull request when possible:

```sh
./scripts/check-all.sh
```

## Healthy Checkout Expectations

A healthy checkout should satisfy:

| Check | Expected result |
|-------|-----------------|
| `scripts/check-ui.sh` | `apps/desktop/ui/dist/` is produced |
| `scripts/check-rust.sh` | formatting clean; workspace tests pass |
| `scripts/check-native-placeholder.sh` | `ltor-desktop` builds and prints runtime scaffold + placeholder lifecycle output (exit `0` or `5` without Tor is OK) |
| `scripts/check-all.sh` | all of the above when tools are installed |

If a tool is missing, the corresponding script exits non-zero with an install hint. That is expected on partial environments (for example, UI-only work on a machine without Rust).

Minimum validation without Rust or CMake:

```sh
./scripts/check-ui.sh
```

## Optional: CEF SDK Path (local-only, future integration)

CEF binaries must **not** be committed to this repository. CI and `check-all.sh` do **not** require the CEF SDK.

Suggested local unpack location:

```text
third_party_local/cef/cef_binary_VERSION_linux64/
```

Full instructions: `docs/cef-local-build.md`

Optional verification (never downloads; not part of CI):

```sh
./scripts/check-cef-local.sh
```

When you have a local CEF binary distribution:

```sh
cmake -S . -B build -DLTOR_CEF_ROOT=/path/to/cef_binary
cmake --build build
```

Or point at the repo-local convention:

```sh
cmake -S . -B build \
  -DLTOR_CEF_ROOT="$PWD/third_party_local/cef/cef_binary_VERSION_linux64"
```

Expected layout:

```text
/path/to/cef_binary/
  include/
  libcef_dll/
  Resources/
  Release/
  cmake/
```

Current builds remain placeholders when `LTOR_ENABLE_LOCAL_CEF=OFF` (default). The separate `ltor-cef-runtime` target is a local-only browser window scaffold — not fully functional. See `docs/cef-local-build.md` and `docs/cef-enforcement-plan.md`.

Optional runtime scaffold check (CI-safe dry-run by default):

```sh
./scripts/check-cef-runtime-scaffold.sh
```

## Optional: Tor Binary Path (future integration)

Tor is not required for current validation scripts.

Future app-managed Tor startup will use configuration such as:

- `TorProcessConfig::with_binary_path("/path/to/tor")`
- optional torrc from `configs/tor/torrc`

System Tor on `127.0.0.1:9050` is the default integration assumption. Placeholder code does not start Tor yet.

## Optional: Tor Connectivity Validation (explicit opt-in)

Tor is **not** required for `check-all.sh`, CI, or normal `cargo test --workspace`.

For manual validation when a local Tor SOCKS proxy is available:

```sh
LTOR_RUN_TOR_CONNECTIVITY_TESTS=1 ./scripts/check-tor-connectivity.sh
```

Optional overrides:

- `LTOR_TOR_SOCKS_HOST` (default `127.0.0.1`)
- `LTOR_TOR_SOCKS_PORT` (default `9050`)

The script performs a TCP reachability probe only — no HTTP(S) clearnet requests. `.onion` browsing remains planned manual validation. See `docs/security-tests.md` for fixture details.

## Optional: Tor Runtime Launch Scaffold (explicit opt-in)

Tor process launch is **not** required for `check-all.sh`, CI, or normal `cargo test --workspace`.

For manual validation of Tor binary detection and launch planning (no spawn):

```sh
./scripts/run-local-tor-demo.sh --check-only   # CI-safe developer demo
./scripts/run-local-tor-demo.sh --plan
./scripts/run-local-tor-demo.sh --readiness   # local readiness wiring demo (no spawn)
LTOR_TOR_BINARY=/path/to/tor ./scripts/run-local-tor-demo.sh --with-binary
./scripts/check-tor-runtime.sh
# Enabled integration tests:
LTOR_TOR_BINARY=/path/to/tor LTOR_RUN_TOR_RUNTIME_TESTS=1 ./scripts/check-tor-runtime.sh
```

Optional overrides:

- `LTOR_TOR_SOCKS_HOST` (default `127.0.0.1`)
- `LTOR_TOR_SOCKS_PORT` (default `9050`)
- `LTOR_TOR_DATA_DIR` (approved temp/local dev path only; see `docs/tor-runtime.md`)

The scaffold validates configuration and produces placeholder launch plans only — it does not download Tor or spawn processes. Native startup still reports Tor runtime as pending.

Regenerate the native planning snapshot (reads current env; default is `runtime_disabled`):

```sh
cargo run -p ltor-native-bridge --bin ltor-tor-runtime-summary
```

The native placeholder shell loads `apps/desktop/native/generated/tor_runtime_summary.json` and prints Tor runtime planning in the **prototype status dashboard** startup report.

Regenerate the Tor-gated start page snapshot:

```sh
cargo run -p ltor-native-bridge --bin ltor-start-page-summary
```

The native shell and React UI placeholder read `start_page_summary.json` and related static snapshots to render locked browsing, Tor status, policy defaults, action gate samples, and readiness checklist panels. See `docs/visible-prototype.md`.

Local prototype runner (no CEF/Tor/backend):

```sh
./scripts/run-local-demo.sh --check-only
./scripts/run-local-demo.sh --all
```

Lower-level native excerpt only:

```sh
./scripts/run-visible-shell-demo.sh
```

## Manual Commands (without scripts)

```sh
# UI
cd apps/desktop/ui && npm ci && npm run build

# Rust
cargo fmt --all --check
cargo test --workspace
# Optional:
# LTOR_CLIPPY_CHECK=1 ./scripts/check-rust.sh
cargo run -p ltor-native-bridge --bin ltor-policy-summary

# Native placeholder
cmake -S . -B build
cmake --build build
./build/apps/desktop/native/ltor-desktop
```

## Build Artifacts (ignored by Git)

Local outputs should not be committed:

- `target/` — Rust build output
- `build/` — CMake and manual native compile output
- `apps/desktop/ui/dist/` — Vite production build
- `node_modules/` — npm dependencies

## Related Documents

- `README.md` — project overview
- `docs/architecture.md` — component architecture
- `docs/security-tests.md` — planned security verification, including script-based smoke checks
- `docs/cef-enforcement-plan.md` — future CEF hook mapping
