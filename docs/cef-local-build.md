# Local CEF SDK Build Path

L.T.O.R uses Chromium Embedded Framework (CEF) for future browser rendering. **CEF binaries are not vendored in this repository.** Developers who want to prepare for local CEF integration must download and unpack the SDK on their own machine.

This document describes the **local-only** setup path. It does not change CI behavior and does not activate real CEF runtime in current builds.

## What is true today

| Topic | Status |
|-------|--------|
| CEF binaries in Git | **Never** — do not commit SDK files |
| CI requirement | **No** — GitHub Actions does not download or use CEF |
| Native placeholder without CEF | **Yes** — `scripts/check-native-placeholder.sh` passes without `LTOR_CEF_ROOT` |
| Local CEF runtime demo | **Scaffold only** — `ltor-cef-runtime` with `LTOR_ENABLE_LOCAL_CEF=ON` (local builds; not CI) |
| Real browser window | **Opt-in attempt** — `LTOR_CEF_ATTEMPT_FIRST_WINDOW=1` with `-DLTOR_CEF_LINK_LIBCEF=ON` (local only) |
| Privacy enforcement in browser | **Placeholder** — policy models and hook stubs exist; runtime enforcement is not complete |

L.T.O.R reduces fingerprinting and tracking risk through policy design but **does not guarantee anonymity** against all adversaries. A local CEF SDK path alone does not make the browser privacy-enforcing.

## Local demo runner

From the repository root:

```sh
./scripts/run-local-cef-demo.sh --check-only   # CI-safe (no SDK required)
./scripts/run-local-cef-demo.sh --prepare-start-page  # CI-safe Tor-gated HTML generation
./scripts/run-local-cef-demo.sh --start-page          # prepare + run with generated_static
./scripts/run-local-cef-demo.sh --build        # requires local SDK
./scripts/run-local-cef-demo.sh --link-check   # local libcef link validation (requires SDK)
./scripts/run-local-cef-demo.sh --run          # build + run scaffold output
./scripts/run-local-cef-demo.sh --attempt-window  # opt-in first window (libcef link)
```

`--check-only` validates scaffold files and CMake guardrails. `--build` / `--run` require a local SDK at `LTOR_CEF_ROOT` or under `third_party_local/cef/`.

## Suggested local directory convention

Keep unpacked CEF distributions outside Git under:

```text
third_party_local/cef/
```

Example layout after a developer unpacks a Linux CEF binary distribution:

```text
third_party_local/cef/
  cef_binary_131.2.1+g1234567+linux64/
    include/
    libcef_dll/
    Resources/
    Release/
    cmake/
    ...
```

macOS standard distributions may omit a top-level `Resources/` directory. Framework
resources are often under `Release/Chromium Embedded Framework.framework/Resources`
(or `Versions/A/Resources` inside the framework bundle). L.T.O.R layout detection
accepts this **macOS framework layout** when `include/`, `libcef_dll/`, `cmake/`,
`Release/Chromium Embedded Framework.framework`, and framework resources are present.

```text
third_party_local/cef/
  cef_binary_149.0.5+..._macosarm64/
    include/
    libcef_dll/
    cmake/
    Release/
      Chromium Embedded Framework.framework/
        Resources/
        ...
    Debug/
      Chromium Embedded Framework.framework/
        ...
```

The `third_party_local/cef/` tree is listed in `.gitignore`. Only `third_party_local/README.md` (this convention doc) is tracked.

Alternative locations (for example `/opt/cef_binary_*`) are fine as long as they stay outside the repository.

## Downloading the SDK (developer machine only)

1. Choose a **Linux** CEF **standard binary distribution** that matches your target platform and Chromium branch goals.
2. Download the archive from the official CEF builds site on your machine:
   - [CEF Automated Builds](https://cef-builds.spotifycdn.com/index.html)
3. Verify the archive checksum if the distribution provides one.
4. Unpack into `third_party_local/cef/`:

```sh
mkdir -p third_party_local/cef
cd third_party_local/cef
tar -xf /path/to/downloaded/cef_binary_*.tar.bz2
```

**Do not** add download steps to CI or validation scripts. `scripts/check-cef-local.sh` only checks for an existing local path — it never downloads anything.

## CMake configuration

The root `CMakeLists.txt` exposes optional cache variables:

| Variable | Purpose | Required for CI / placeholder |
|----------|---------|------------------------------|
| `LTOR_CEF_ROOT` | Path to unpacked CEF binary distribution root | **No** |
| `LTOR_ENABLE_LOCAL_CEF` | Build `ltor-cef-runtime` local-only browser window scaffold | **No** (default `OFF`) |
| `LTOR_CEF_LINK_LIBCEF` | Link `libcef` + `libcef_dll_wrapper` for opt-in first window attempt | **No** (default `OFF`) |

### Placeholder shell (default — CI-safe)

```sh
cmake -S . -B build
cmake --build build
```

`LTOR_ENABLE_LOCAL_CEF` defaults to `OFF`. The native placeholder `ltor-desktop` builds without CEF headers or libraries. The `ltor-cef-runtime` target is **not** built.

### Local CEF runtime demo (developer machine only)

Requires both `LTOR_ENABLE_LOCAL_CEF=ON` and a valid `LTOR_CEF_ROOT`:

```sh
export LTOR_CEF_ROOT="$PWD/third_party_local/cef/cef_binary_VERSION_linux64"
./scripts/run-local-cef-demo.sh --build
./scripts/run-local-cef-demo.sh --run
```

Or configure manually:

```sh
cmake -S . -B build-local-cef \
  -DLTOR_ENABLE_LOCAL_CEF=ON \
  -DLTOR_CEF_ROOT="$LTOR_CEF_ROOT"
cmake --build build-local-cef --target ltor-cef-runtime
./build-local-cef/apps/desktop/cef/ltor-cef-runtime
```

This builds `ltor-cef-runtime`, a **local-only CEF runtime demo scaffold**. It is not a fully functional browser. CEF headers may compile when the SDK is present, but `CefInitialize`, real browser windows, and policy enforcement callbacks are not wired yet.

### Local libcef link validation (developer machine only)

After a valid CEF SDK is detected (generic or macOS framework layout), developers can opt in to **link validation** without opening a browser window:

```sh
export LTOR_CEF_ROOT="$PWD/third_party_local/cef/cef_binary_VERSION_platform"
./scripts/run-local-cef-demo.sh --link-check
```

This command:

- requires `LTOR_CEF_ROOT` and a complete SDK layout (`libcef_dll/`, `cmake/`, `Release/` libcef or macOS framework)
- configures with `-DLTOR_ENABLE_LOCAL_CEF=ON` and `-DLTOR_CEF_LINK_LIBCEF=ON`
- builds `ltor-cef-runtime` into `build/local-cef-link-check/`
- runs the scaffold **without** `LTOR_CEF_ATTEMPT_FIRST_WINDOW`
- expects runtime summary output including `libcef_linked: true`

Expected success lines:

```text
libcef_linked: true
sdk_layout_valid: true
CEF init placeholder: CefInitialize is not called in this scaffold.
```

**Intentionally skipped during `--link-check`:** real `CefInitialize`, browser window creation, and runtime privacy enforcement.

**Possible failure modes:**

| Symptom | Likely cause |
|---------|----------------|
| `Must specify a CEF_ROOT value` | CMake could not map `LTOR_CEF_ROOT` to CEF's upstream `CEF_ROOT` |
| `libcef linking prerequisites are not met` | Missing `libcef_dll/`, `cmake/`, or libcef binary under `Release/` |
| Linker errors for `Chromium Embedded Framework.framework` | Incomplete macOS CEF unpack or wrong architecture |
| C++20 / `std::derived_from` compile errors in CEF headers | Rebuild with `-DLTOR_CEF_LINK_LIBCEF=ON` (uses C++20 for linked target) |
| `libcef_linked: false` in output | Build did not pass `-DLTOR_CEF_LINK_LIBCEF=ON` |

This path is **not** part of CI or `./scripts/ltor-prototype.sh check` default validation.

### Local first CEF window attempt (developer machine only)

After `--link-check` succeeds, developers can opt in to a **first local CEF window** that loads only the generated Tor-gated static start page:

```sh
export LTOR_CEF_ROOT="$PWD/third_party_local/cef/cef_binary_VERSION_platform"
./scripts/run-local-cef-demo.sh --attempt-window
```

This command:

- requires `LTOR_CEF_ROOT` and a complete SDK layout (generic or macOS framework)
- prepares `build/local-cef-demo/generated/ltor-start-page.html` (CI-safe Rust generator)
- builds linked `ltor-cef-runtime` and `ltor-cef-helper` into `build/local-cef-attempt-window/`
- on macOS, stages an unsigned local dev `.app` at `build/local-cef-attempt-window/L.T.O.R CEF Dev.app/` with:
  - `Contents/MacOS/ltor-cef-runtime`
  - `Contents/Frameworks/Chromium Embedded Framework.framework`
  - `Contents/Frameworks/ltor-cef-runtime Helper*.app` (Alerts, GPU, Plugin, Renderer)
  - `Contents/Resources/ltor-start-page.html`
- sets `LTOR_CEF_ATTEMPT_FIRST_WINDOW=1`, `LTOR_CEF_MACOS_APP_BUNDLE=1`, and `LTOR_CEF_START_PAGE_MODE=generated_static`
- attempts `CefInitialize` and a minimal local browser window
- does **not** launch Tor or enable external browsing

**macOS Helper app bundle staging (local unsigned dev validation only):**

```text
build/local-cef-attempt-window/L.T.O.R CEF Dev.app/
  Contents/
    Info.plist
    MacOS/ltor-cef-runtime
    Frameworks/
      Chromium Embedded Framework.framework
      ltor-cef-runtime Helper.app
      ltor-cef-runtime Helper (Alerts).app
      ltor-cef-runtime Helper (GPU).app
      ltor-cef-runtime Helper (Plugin).app
      ltor-cef-runtime Helper (Renderer).app
    Resources/ltor-start-page.html
```

Helper naming follows CEF macOS expectations: `<main-executable> Helper*.app` under `Contents/Frameworks/`.

Environment variables used during `--attempt-window` on macOS:

| Variable | Purpose |
|----------|---------|
| `LTOR_CEF_MACOS_APP_BUNDLE` | `1` when running from staged `.app` |
| `LTOR_CEF_MAIN_BUNDLE_PATH` | Absolute path to staged `.app` |
| `LTOR_CEF_FRAMEWORK_DIR_PATH` | Absolute path to staged CEF framework |
| `LTOR_CEF_RESOURCES_PATH` | Framework Resources directory (absolute) |
| `LTOR_CEF_ATTEMPT_FIRST_WINDOW` | Opt-in first window attempt |
| `LTOR_CEF_ATTEMPT_WINDOW_TIMEOUT` | Seconds before script sends SIGTERM (also `LTOR_CEF_ATTEMPT_TIMEOUT_SECONDS`; `--timeout N`) |
| `LTOR_CEF_GENERATED_START_PAGE_PATH` | Staged local start page inside `.app` Resources |

Expected diagnostic lines (success or partial success):

```text
macOS staged .app bundle mode: Helper apps expected under Contents/Frameworks/.
first_window_attempt_requested: true
libcef_linked: true
cef_initialize_called: true|false
browser_window_created: true|false
cef_message_loop_entered: true|false
close_requested: true|false
cef_shutdown_called: true|false
shutdown_clean: true|false
start_page_source: generated_static
browser_window_launch: local_launch_attempted|local_launch_unavailable
runtime_privacy_enforcement: not_complete
```

**Clean shutdown (local validation only):**

- **Manual only:** close the CEF window yourself or use Cmd+Q. No AppleScript, System Events, Accessibility, or Keychain automation is used or required.
- Successful manual close should report `cef_shutdown_called: true` and `shutdown_clean: true`.
- If macOS prompts for **Chromium Safe Storage** or Keychain access, **deny it** for private-alpha testing. L.T.O.R does not ask for, store, log, or handle passwords in this prototype path.
- Local ephemeral CEF profile/cache paths default to ignored `build/local-cef-demo/profile` and `build/local-cef-demo/cache` (or `build/local-cef-attempt-window/ephemeral/*` during `--attempt-window`). This reduces reliance on persistent Chromium profile storage but **does not guarantee** Keychain prompts will never appear.
- `./scripts/run-local-cef-demo.sh --attempt-window --timeout 25` waits up to 25 seconds, then sends **SIGTERM** via the shell (grace period) before SIGKILL if needed — this is not clean shutdown unless you closed the window first.
- Script timeout is **not** clean shutdown: expect `shutdown_clean: false` and `shutdown_outcome: script_timeout` unless you closed the window manually.
- On macOS, run only from a **staged `.app` bundle** or standalone `L.T.O.R.app` — never bare `ltor-cef-runtime` outside an app bundle.
- `CefShutdown` cleanly called is a **local developer validation result**, not production hardening. The app remains unsigned, not notarized; Tor is not bundled; runtime privacy enforcement remains incomplete.

**Safe boundaries:** this is not a fully functional browser, not standalone release packaging, and does not guarantee anonymity. Runtime privacy enforcement remains incomplete. The staged `.app` is for local unsigned developer validation only — not signed, not notarized.

**Likely macOS failure modes:**

| Symptom | Likely cause |
|---------|----------------|
| `helper binary missing` | Build did not produce `ltor-cef-helper` (requires macOS + `-DLTOR_CEF_LINK_LIBCEF=ON`) |
| `Failed to load CEF framework from staged macOS .app bundle` | Framework symlink broken or wrong path relative to MacOS executable |
| `CefInitialize failed.` | Framework/resources path incorrect; Helper apps missing or misnamed |
| `CefBrowserHost::CreateBrowser failed.` | NSWindow/view wiring incomplete; may need CEF Views or native parent view |
| Window opens blank or exits immediately | Generated `file://` start page path or CEF resource staging incomplete |
| Exit code `139` (SIGSEGV) | Next blocker after bundle staging — often window/view creation or runtime style |

**Not in scope for this branch:** signed/notarized `.app` bundles or external HTTPS navigation.

### Standalone local macOS CEF bundle (unsigned private alpha)

After `--attempt-window` helper staging works, build a **standalone unsigned `L.T.O.R.app`** that carries CEF inside the app bundle (under `build/` only — not committed):

```sh
export LTOR_CEF_ROOT="$PWD/third_party_local/cef/cef_binary_VERSION_platform"
./scripts/build-local-macos-alpha-package.sh --build-standalone-cef
./build/local-macos-alpha-package/L.T.O.R.app/Contents/MacOS/ltor
```

The launcher prefers bundled `ltor-cef-runtime` + framework + helpers when present. No `LTOR_CEF_ROOT` or repo checkout is required at **runtime**. Tor is **not** bundled. External browsing remains disabled/deferred. Runtime privacy enforcement remains incomplete.

Private alpha artifact with bundled CEF (opt-in):

```sh
LTOR_INCLUDE_LOCAL_CEF_BUNDLE=1 ./scripts/build-private-alpha-artifact.sh --build
./scripts/check-private-alpha-artifact.sh
```

The generated private-alpha zip remains unsigned and local/private. The checker validates the artifact structure when `build/private-alpha-release/LTOR-macOS-private-alpha-unsigned.zip` is present, including `L.T.O.R.app/Contents/MacOS/ltor-cef-runtime`, `Chromium Embedded Framework.framework`, helper app bundles, `Contents/Resources/ltor-start-page.html`, `BUILD-NOTES.txt`, `BUILD-MANIFEST.txt`, and `CHECKSUMS.txt`.

See `docs/local-macos-alpha-package.md`, `docs/private-alpha-artifact-build.md`, `docs/private-alpha-release-prep.md` (`v0.1.1-private-alpha`), `docs/tor-runtime-supervision-plan.md`, and `docs/templates/private-alpha-validation-report.md` (manual bundled CEF private-alpha validation report).

### Runtime configuration (local demo)

When `ltor-cef-runtime` runs, it reports a **CEF runtime config summary**:

| Field | Default / source |
|-------|------------------|
| `cef_root` | `LTOR_CEF_ROOT` at configure time |
| `resources_path` | `{cef_root}/Resources` or macOS framework resources path |
| `subprocess_path_placeholder` | `{cef_root}/Release/ltor-cef-subprocess` (future helper binary) |
| `app_name` | `L.T.O.R` |
| `app_version` | CMake project version (`0.1.0`) |
| `start_page_url` | `about:blank` (default) or resolved local target |
| `configured_start_page` | Requested start page mode/path |
| `resolved_start_page_target` | Safe local URL after resolution (`about:blank`, `file://.../ltor-start-page.html`, etc.) |
| `start_page_source` | `about_blank`, `generated_static`, `local_file`, or `local_ui_dev_server` |
| `start_page_load_mode` | `placeholder_only`, `local_static_ready`, `local_load_attempted`, or `local_load_unavailable` |
| `start_page_gate_decision` | Action gate decision before load (`allow` for safe local pages) |
| `action_gate_before_start_page` | always `true` |
| `runtime_privacy_enforcement` | `not_complete` |
| `cef_profile_path_label` | `build/local-cef-demo/profile` (or env override) |
| `cef_cache_path_label` | `build/local-cef-demo/cache` (or env override) |
| `ephemeral_profile_enabled` | `true` on opt-in window attempts |
| `keychain_integration_used_by_ltor` | always `false` |

Optional environment overrides at run time:

- `LTOR_CEF_START_PAGE`
- `LTOR_CEF_RESOURCES_PATH`
- `LTOR_CEF_SUBPROCESS_PATH`
- `LTOR_CEF_APP_NAME`
- `LTOR_CEF_APP_VERSION`
- `LTOR_CEF_TOR_CAN_BROWSE` (`1` to simulate Tor-ready placeholder state)
- `LTOR_CEF_ATTEMPT_FIRST_WINDOW` (`1` to opt in to a minimal local window attempt; requires `-DLTOR_CEF_LINK_LIBCEF=ON`)
- `LTOR_CEF_START_PAGE_MODE` (`about_blank` default, `generated_static`, `local_file`, `local_ui_dev_server`)
- `LTOR_CEF_GENERATED_START_PAGE_PATH` (path to generated Tor-gated HTML)
- `LTOR_CEF_UI_DEV_SERVER_URL` (explicit localhost URL for developer mode only)
- `LTOR_CEF_EPHEMERAL_ROOT_CACHE_PATH` / `LTOR_CEF_EPHEMERAL_PROFILE_PATH` / `LTOR_CEF_EPHEMERAL_CACHE_PATH` (ignored `build/` ephemeral test paths; set by demo scripts)
- `LTOR_CEF_STORAGE_CWD` (repo root for resolving relative ephemeral path labels)

Tor is **not** launched by the demo. General HTTPS navigation remains deferred until Tor is ready; internal start pages such as `about:blank` pass the action gate.

### CEF navigation action-gate dry-run (CI-safe)

Rust `CefNavigationGateAdapter` (`crates/ltor-native-bridge/src/cef_navigation_gate.rs`) simulates future `OnBeforeBrowse` decisions without CEF headers:

```sh
./scripts/run-local-cef-demo.sh --navigation-check
cargo run -p ltor-native-bridge --bin ltor-cef-navigation-demo
```

C++ `NavigationGate::on_before_browse_navigation_placeholder()` mirrors the same policy path for local `ltor-cef-runtime` builds (`LTOR_CEF_NAVIGATION_GATE_WIRED`).

### CEF download action-gate dry-run (CI-safe)

Rust `CefDownloadGateAdapter` (`crates/ltor-native-bridge/src/cef_download_gate.rs`) simulates future `OnBeforeDownload` decisions without CEF headers:

```sh
./scripts/run-local-cef-demo.sh --download-check
cargo run -p ltor-native-bridge --bin ltor-cef-download-demo
```

C++ `DownloadGate::on_before_download_placeholder()` mirrors the same policy path for local `ltor-cef-runtime` builds (`LTOR_CEF_DOWNLOAD_GATE_WIRED`). Auto-open after download and persistent metadata remain disabled by default.

### CEF permission action-gate dry-run (CI-safe)

Rust `CefPermissionGateAdapter` (`crates/ltor-native-bridge/src/cef_permission_gate.rs`) simulates future permission and popup decisions without CEF headers:

```sh
./scripts/run-local-cef-demo.sh --permission-check
cargo run -p ltor-native-bridge --bin ltor-cef-permission-demo
```

C++ `PermissionGate::on_before_permission_placeholder()` and `on_before_popup_placeholder()` mirror the same policy path for local `ltor-cef-runtime` builds (`LTOR_CEF_PERMISSION_GATE_WIRED`). Sensitive permissions remain blocked by default even when Tor is ready.

### CEF external protocol action-gate dry-run (CI-safe)

Rust `CefProtocolGateAdapter` (`crates/ltor-native-bridge/src/cef_protocol_gate.rs`) simulates future `OnProtocolExecution` decisions without CEF headers:

```sh
./scripts/run-local-cef-demo.sh --protocol-check
cargo run -p ltor-native-bridge --bin ltor-cef-protocol-demo
```

C++ `ProtocolGate::on_before_external_protocol_placeholder()` mirrors the same policy path for local `ltor-cef-runtime` builds (`LTOR_CEF_PROTOCOL_GATE_WIRED`). External application handlers are not launched.

### CEF Tor proxy settings dry-run (CI-safe)

Rust `CefTorProxyAdapter` (`crates/ltor-native-bridge/src/cef_tor_proxy.rs`) reports intended Chromium SOCKS proxy settings without CEF headers:

```sh
./scripts/run-local-cef-demo.sh --proxy-check
cargo run -p ltor-native-bridge --bin ltor-cef-proxy-demo
```

C++ `build_tor_proxy_settings_summary()` mirrors the same fields for local `ltor-cef-runtime` builds (`LTOR_CEF_PROXY_SETTINGS_WIRED`). Proxy command-line flags are not applied until `CefInitialize` wiring exists. See `docs/tor-proxy-settings.md`.

Optional path checks:

```sh
export LTOR_CEF_ROOT="$PWD/third_party_local/cef/cef_binary_VERSION_linux64"
./scripts/check-cef-local.sh
./scripts/check-cef-runtime-scaffold.sh          # CI-safe dry-run
./scripts/run-local-cef-demo.sh --check-only
./scripts/check-cef-runtime-scaffold.sh --build  # requires local SDK
```

### What `LTOR_CEF_ROOT` does when `LTOR_ENABLE_LOCAL_CEF=OFF`

When set to an existing directory, `apps/desktop/cef/CMakeLists.txt`:

- defines `LTOR_CEF_SDK_CONFIGURED` for the native target
- records `LTOR_CEF_ROOT_PATH` for startup reporting
- adds CEF `include/` to compile include paths **when present**

When unset or invalid:

- CMake still configures the **placeholder shell**
- no CEF libraries are linked
- no CEF headers are required for `scripts/check-native-placeholder.sh` manual compile path
- `ltor-cef-runtime` is not built

**Important:** The native placeholder `ltor-desktop` remains a placeholder even with `LTOR_CEF_ROOT`. The separate `ltor-cef-runtime` target is the local-only first browser-window path and is also not fully functional yet.

## Verifying local setup

Optional diagnostics (not part of `check-all.sh` or CI):

```sh
./scripts/check-cef-local.sh
./scripts/check-cef-runtime-scaffold.sh
./scripts/run-local-cef-demo.sh --check-only
```

`check-cef-runtime-scaffold.sh` defaults to **dry-run** mode (no CEF SDK required). Use `--build` only on a machine with a local SDK unpacked.

## Transition path

```text
Today (placeholder shell)
  -> NativeRuntimeShell + JSON policy bridges
  -> no CefInitialize, no real browser window

Current (local CEF runtime demo scaffold)
  -> LTOR_ENABLE_LOCAL_CEF=ON + LTOR_CEF_ROOT
  -> builds ltor-cef-runtime with lifecycle placeholders + config summary
  -> SDK layout validated (generic or macOS framework layout)
  -> action gate checks start page (about:blank) before load placeholder
  -> browser_window_launch: local_build_ready when layout valid

Current (opt-in first window attempt — local developer only)
  -> ./scripts/run-local-cef-demo.sh --attempt-window
  -> linked build in build/local-cef-attempt-window/
  -> generated_static Tor-gated local start page only
  -> CefInitialize + minimal window attempt when macOS runtime layout permits
  -> runtime privacy enforcement still not complete

Future (basic CEF browser window)
  -> dedicated subprocess binary + resource copy helpers
  -> load React UI from apps/desktop/ui/dist

Future (runtime privacy enforcement)
  -> wire CefActionGateHookAdapter into real CEF callbacks
  -> placeholder navigation gate already routes shell requests through hook stubs
  -> Tor SOCKS proxy, storage partitions, fingerprint switches
  -> see docs/cef-enforcement-plan.md
```

## Related documents

- `apps/desktop/cef/README.md` — CEF integration placeholder overview
- `docs/local-demo.md` — general prototype demo (native + React UI)
- `apps/desktop/native/README.md` — native host and runtime scaffold
- `docs/cef-enforcement-plan.md` — policy-to-CEF hook mapping
- `docs/dev-environment.md` — validation scripts and optional tooling
