# Local CEF SDK Build Path

L.T.O.R uses Chromium Embedded Framework (CEF) for future browser rendering. **CEF binaries are not vendored in this repository.** Developers who want to prepare for local CEF integration must download and unpack the SDK on their own machine.

This document describes the **local-only** setup path. It does not change CI behavior and does not activate real CEF runtime in current builds.

## What is true today

| Topic | Status |
|-------|--------|
| CEF binaries in Git | **Never** — do not commit SDK files |
| CI requirement | **No** — GitHub Actions does not download or use CEF |
| Native placeholder without CEF | **Yes** — `scripts/check-native-placeholder.sh` passes without `LTOR_CEF_ROOT` |
| Real CEF runtime (`CefInitialize`, browser window) | **Scaffold only** — `ltor-cef-runtime` with `LTOR_ENABLE_LOCAL_CEF=ON` (local builds; not CI) |
| Privacy enforcement in browser | **Placeholder** — policy models and hook stubs exist; enforcement is not active |

L.T.O.R reduces fingerprinting and tracking risk through policy design but **does not guarantee anonymity** against all adversaries. A local CEF SDK path alone does not make the browser privacy-enforcing.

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

### Placeholder shell (default — CI-safe)

```sh
cmake -S . -B build
cmake --build build
```

`LTOR_ENABLE_LOCAL_CEF` defaults to `OFF`. The native placeholder `ltor-desktop` builds without CEF headers or libraries.

### Local CEF runtime scaffold (developer machine only)

Requires both `LTOR_ENABLE_LOCAL_CEF=ON` and a valid `LTOR_CEF_ROOT`:

```sh
cmake -S . -B build-local-cef \
  -DLTOR_ENABLE_LOCAL_CEF=ON \
  -DLTOR_CEF_ROOT="$PWD/third_party_local/cef/cef_binary_VERSION_linux64"
cmake --build build-local-cef --target ltor-cef-runtime
```

This builds `ltor-cef-runtime`, a **local-only CEF browser runtime scaffold**. It is not a fully functional browser. CEF headers may compile when the SDK is present, but `CefInitialize`, real browser windows, and policy enforcement callbacks are not wired yet.

Optional path check:

```sh
export LTOR_CEF_ROOT="$PWD/third_party_local/cef/cef_binary_VERSION_linux64"
./scripts/check-cef-local.sh
./scripts/check-cef-runtime-scaffold.sh          # CI-safe dry-run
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

**Important:** The native placeholder `ltor-desktop` remains a placeholder even with `LTOR_CEF_ROOT`. The separate `ltor-cef-runtime` target is the local-only browser window scaffold and is also not fully functional yet.

## Verifying local setup

Optional diagnostics (not part of `check-all.sh` or CI):

```sh
./scripts/check-cef-local.sh
./scripts/check-cef-runtime-scaffold.sh
```

`check-cef-runtime-scaffold.sh` defaults to **dry-run** mode (no CEF SDK required). Use `--build` only on a machine with a local SDK unpacked.

## Transition path

```text
Today (placeholder shell)
  -> NativeRuntimeShell + JSON policy bridges
  -> no CefInitialize, no real browser window

Next (local CEF runtime scaffold)
  -> LTOR_ENABLE_LOCAL_CEF=ON + LTOR_CEF_ROOT
  -> builds ltor-cef-runtime with lifecycle placeholders
  -> CEF headers may compile; no CefInitialize / real window yet

Future (basic CEF browser window)
  -> link libcef + libcef_dll_wrapper
  -> copy Resources/ and Release/ artifacts
  -> CefInitialize + minimal browser view
  -> load React UI from apps/desktop/ui/dist

Future (policy enforcement)
  -> wire CefActionGateHookAdapter into real CEF callbacks
  -> placeholder navigation gate already routes shell requests through hook stubs
  -> Tor SOCKS proxy, storage partitions, fingerprint switches
  -> see docs/cef-enforcement-plan.md
```

## Related documents

- `apps/desktop/cef/README.md` — CEF integration placeholder overview
- `apps/desktop/native/README.md` — native host and runtime scaffold
- `docs/cef-enforcement-plan.md` — policy-to-CEF hook mapping
- `docs/dev-environment.md` — validation scripts and optional tooling
