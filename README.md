# L.T.O.R

L.T.O.R is an experimental Tor-first privacy browser project for cybersecurity research. The v0.1 direction is a Linux desktop browser shell that uses CEF / Chromium Embedded Framework for rendering, C++ for native integration, Rust for policy modules, and TypeScript + React for browser chrome.

L.T.O.R is designed to route browsing through Tor by default and avoid storing personal browsing data locally. It is not a replacement for Tor Browser, and it does not guarantee total anonymity against all adversaries.

## Current Status

Implemented now:

- Standalone repository structure for the L.T.O.R browser.
- Native C++ desktop shell placeholder with an application entry point, config object, and browser shell lifecycle abstraction.
- CMake support for building without CEF and for accepting a user-provided CEF SDK path.
- React/Vite browser chrome placeholder with title, tab strip, address bar, navigation buttons, New Identity button, Tor status, and Security Level status.
- Rust policy crates for core config, Tor process state, network policy, storage policy, fingerprint policy, and session lifecycle placeholders.
- Documentation for architecture, privacy claims, threat model, and planned security tests.

Still placeholder:

- Real CEF initialization and Chromium browser window creation.
- Real navigation and page rendering.
- Real Tor process startup, bootstrap monitoring, and Tor control port integration.
- Chromium proxy enforcement and no-clear-net-fallback enforcement.
- Tracker blocking.
- Storage wipe implementation.
- Fingerprint reduction controls.
- Automated leak tests.

## Repository Structure

```text
apps/
  desktop/
    native/  C++ desktop host and browser shell placeholder
    ui/      TypeScript + React browser chrome placeholder
    cef/     CEF SDK detection and future integration hooks
crates/
  ltor-core/
  ltor-tor/
  ltor-network-policy/
  ltor-storage-policy/
  ltor-fingerprint-policy/
  ltor-session/
configs/
  browser/default-policy.json
  tor/torrc
docs/
tests/
```

## Build The UI

```sh
cd apps/desktop/ui
npm install
npm run build
```

The UI build writes `apps/desktop/ui/dist/`, which is intentionally ignored by Git.

## Build The Native Placeholder

Without CEF, the native shell builds as a runnable placeholder:

```sh
cmake -S . -B build
cmake --build build
./build/apps/desktop/native/ltor-desktop
```

The placeholder executable prints the configured privacy defaults and walks through the intended lifecycle: initialize, create browser window, navigation placeholder, and shutdown.

## Tor Process Placeholder

`crates/ltor-tor` now models the Tor process lifecycle without starting Tor:

- `TorProcessConfig` stores system-daemon or app-managed launch mode, optional Tor binary path, optional torrc path, and SOCKS proxy config.
- `TorProcessManager` exposes `new(config)`, `start()`, `stop()`, `status()`, and `socks_proxy_addr()`.
- Default SOCKS proxy is `127.0.0.1:9050`.
- App-managed startup without a Tor binary path returns a clear error.
- Startup does not pretend Tor is running; real process spawning is still placeholder work.

The default network policy keeps `tor_required = true` and `clearnet_fallback_allowed = false`.

## Future CEF SDK Integration

CEF binaries are not vendored in this repository. Download the Linux CEF binary distribution manually and keep it outside Git, for example:

```text
/opt/cef_binary_*/
```

Then configure CMake with:

```sh
cmake -S . -B build -DLTOR_CEF_ROOT=/path/to/cef_binary
```

If `LTOR_CEF_ROOT` is missing or invalid, the placeholder shell still builds. Real CEF wiring will later link the CEF libraries, copy runtime resources, initialize CEF, create a browser view, and load the React UI.

## v0.1 Roadmap

v0.1: Tor-only ephemeral browser.

Definition of done:

- App launches on Linux.
- App starts Tor automatically or connects to system Tor.
- Tor runtime status is visible to the native and UI shell.
- Browser waits for Tor bootstrap before browsing.
- All browsing traffic is configured to use the Tor SOCKS proxy.
- No browsing history is saved.
- Cookies and cache are wiped on close.
- WebRTC is disabled.
- New Identity clears active session state.
- Basic leak-test documentation exists.

## Validation

Run what is available locally:

```sh
npm run build --prefix apps/desktop/ui
cargo test --workspace
cmake -S . -B build
cmake --build build
```

If a tool is not installed locally, treat that validation as not run.
