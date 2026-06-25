# Local Demo

This guide explains how to run the current L.T.O.R **visible prototype** locally. The prototype shows what is wired, what is pending, and what is blocked — without requiring CEF, Tor, a backend, or a database.

## Primary command

Use the unified prototype launcher from the repository root (after `chmod +x scripts/*.sh` if needed):

```sh
./scripts/ltor-prototype.sh status   # capability summary
./scripts/ltor-prototype.sh check    # CI-safe dry-runs (no UI dev server)
./scripts/ltor-prototype.sh all      # native dashboard + React UI dev server
```

Other modes: `native`, `ui`, `integration`, `help`.

## Runtime integration report

Cross-component summary (CI-safe, no CEF/Tor spawn):

```sh
./scripts/ltor-prototype.sh integration
# or:
./scripts/run-local-runtime-integration.sh --check-only
./scripts/run-local-runtime-integration.sh --summary
```

See `docs/runtime-integration.md`.

## Quick start (lower-level scripts)

The launcher reuses these scripts:

```sh
# Verify prerequisites only (CI-safe)
./scripts/run-local-demo.sh --check-only

# Native terminal dashboard + React UI dev server
./scripts/run-local-demo.sh --all
```

Individual modes:

```sh
./scripts/run-local-demo.sh --native      # terminal dashboard only
./scripts/run-local-demo.sh --ui          # React UI on http://127.0.0.1:5173
./scripts/run-visible-shell-demo.sh       # native dashboard only (lower-level)
```

## What you need

| Tool | Native demo | UI demo |
|------|-------------|---------|
| CMake **or** C++17 compiler | yes | no |
| Node.js 18+ and npm | no | yes |
| Rust (`cargo`) | no* | no* |
| CEF SDK | no | no |
| Tor binary | no | no |

\* Rust is not required to **view** the dashboards. Run `./scripts/check-rust.sh` separately for policy crate validation.

If a required tool is missing, the scripts exit with a clear error message.

## Native shell dashboard

The native placeholder (`ltor-desktop`) prints a concise **prototype status dashboard** at startup:

```text
L.T.O.R prototype status dashboard 0.1.0
Experimental prototype — does not guarantee anonymity.

== Tor & browsing ==
== Policy & enforcement ==
== CEF runtime ==
== Readiness ==
Navigation gating (sample decisions)
```

Run it directly:

```sh
./scripts/check-native-placeholder.sh   # build + smoke test
./scripts/run-visible-shell-demo.sh     # build + print dashboard excerpt
```

Key lines to look for:

- `Tor lifecycle: Stopped (can_browse=false)`
- `Tor runtime planning: Disabled (runtime_disabled)`
- `Browsing: locked — … Tor-first routing pending`
- `cef_runtime_active: false`
- `CEF enforcement: not active yet`

## React UI dashboard

The React chrome placeholder renders the same categories as static panels in `StatusDashboard.tsx`:

- Tor lifecycle and runtime planning
- CEF runtime inactive
- Tor-gated start page / browsing lock
- Security level and privacy defaults
- Enforcement state and action gate samples
- New Identity planning
- Readiness checklist and roadmap milestones

Run the UI:

```sh
cd apps/desktop/ui
npm install          # or npm ci when package-lock.json exists
npm run dev          # http://127.0.0.1:5173
```

Or use the runner:

```sh
./scripts/run-local-demo.sh --ui
```

The UI uses checked-in TypeScript snapshots (`torStatus.ts`, `startPage.ts`, etc.). No live network calls, backend, or native runtime bridge is required.

Production build only (no dev server):

```sh
./scripts/check-ui.sh
npm run preview --prefix apps/desktop/ui
```

## Local CEF runtime demo (optional, SDK required)

Separate from the general prototype demo above. Requires a **local CEF SDK** unpacked on your machine (not vendored in Git):

```sh
./scripts/run-local-cef-demo.sh --check-only   # CI-safe scaffold validation
./scripts/run-local-cef-demo.sh --navigation-check  # CI-safe CEF navigation gate dry-run
./scripts/run-local-cef-demo.sh --download-check    # CI-safe CEF download gate dry-run
./scripts/run-local-cef-demo.sh --permission-check  # CI-safe CEF permission gate dry-run
./scripts/run-local-cef-demo.sh --protocol-check    # CI-safe CEF protocol gate dry-run
./scripts/run-local-cef-demo.sh --proxy-check       # CI-safe CEF Tor proxy settings dry-run
./scripts/run-local-storage-demo.sh --check-only    # CI-safe storage isolation dry-run
./scripts/run-local-fingerprint-demo.sh --check-only  # CI-safe fingerprint preferences dry-run
./scripts/run-runtime-leak-validation.sh --check-only  # CI-safe leak validation dry-run
./scripts/check-security-threat-model.sh              # CI-safe alpha threat model check
./scripts/check-prototype-release-prep.sh             # CI-safe prototype release prep check
./scripts/check-macos-packaging-scaffold.sh           # CI-safe macOS packaging scaffold check
./scripts/check-open-source-governance.sh           # CI-safe open-source governance check
./scripts/check-alpha-hardening-checklist.sh      # CI-safe alpha hardening checklist check
./scripts/check-local-alpha-runtime-validation.sh # CI-safe local alpha runtime validation check
./scripts/run-local-alpha-runtime-validation.sh --manual-plan  # local manual validation plan
./scripts/run-local-alpha-runtime-validation.sh --detect       # detect local CEF/Tor (informational)
./scripts/check-local-macos-alpha-package.sh      # CI-safe local macOS alpha package check
./scripts/check-local-cef-app-launcher-package.sh # CI-safe local CEF app launcher check
./scripts/ltor-prototype.sh local-cef-app-launcher-check
./scripts/build-local-macos-alpha-package.sh --plan   # local unsigned macOS package build plan
./scripts/build-local-macos-alpha-package.sh --build-app  # build .app targeting local CEF path (opt-in)
./scripts/check-private-alpha-release-prep.sh      # CI-safe private alpha release prep check
./scripts/ltor-prototype.sh private-alpha-release-notes  # release notes template path
./scripts/package-macos-scaffold.sh                   # local unsigned scaffold generator (optional)
./scripts/run-local-cef-demo.sh --build        # build ltor-cef-runtime (SDK required)
./scripts/run-local-cef-demo.sh --run          # run local-only CEF runtime demo output
```

This is the **first browser-window path** scaffold. It is **not** a fully functional browser:

- `start_page_source` — `about_blank` by default; `generated_static` when `--start-page` prepares local HTML
- `start_page_load_mode` — `placeholder_only` in CI; `local_static_ready` when generated page is resolved
- `action_gate_before_start_page: true` — gate runs before start page load; external URLs remain deferred until Tor is ready
- `libcef_linked: false` — no Chromium view yet
- `runtime_privacy_enforcement: not_complete`
- Tor is not launched
- `about:blank` passes the action gate; general HTTPS navigation remains deferred

See `docs/cef-local-build.md` for SDK setup.

## Local Tor runtime demo (optional, no spawn)

Separate from the general prototype demo. **Does not spawn Tor** and does not download binaries:

```sh
./scripts/run-local-tor-demo.sh --check-only   # CI-safe
./scripts/run-local-tor-demo.sh --plan         # regenerate tor_runtime_summary.json
./scripts/run-local-tor-demo.sh --readiness    # prepare demo ready status + wiring report
LTOR_TOR_BINARY=/path/to/tor ./scripts/run-local-tor-demo.sh --with-binary
```

For launch planning validation with opt-in:

```sh
export LTOR_RUN_TOR_RUNTIME_TESTS=1
export LTOR_TOR_BINARY=/path/to/tor
./scripts/run-local-tor-demo.sh --plan
./scripts/check-tor-runtime.sh
```

This is a **developer check** for binary configuration, SOCKS planning, and local Tor readiness wiring. It does not guarantee anonymity. Browsing stays locked by default (`can_browse: false`). Opt-in status files can report ready for integration demos without spawning Tor.

See `docs/tor-runtime.md`.

## What the prototype shows (real today)

- Privacy policy defaults loaded from `configs/browser/default-policy.json`
- Tor lifecycle model with browsing locked until Tor is ready
- Tor runtime **planning** scaffold (`runtime_disabled` by default)
- Tor-gated start page copy and safe next actions
- Enforcement state machine and action gate sample decisions
- CEF hook interface stubs counted but not active
- Navigation gate sample output (`tor_not_ready`, file URL defer samples)
- React browser chrome with tabs, address bar, New Identity button, and status panels

## What is NOT active yet

| Area | Current state |
|------|---------------|
| CEF/Chromium | `cef_runtime_active: false` — no real browser window or page rendering |
| Tor process | Not launched by default — planning scaffold only |
| Runtime leak protection | Policy/static fixtures in CI; no live DNS/WebRTC/proxy tests |
| New Identity wipe | Planning placeholder — no filesystem deletion or circuit reset |
| Packaged installer | None — run from source or validation scripts only |
| GitHub Releases | No binaries published yet — see `docs/releases.md` |

Safe wording is used throughout: *experimental prototype*, *Tor-first routing pending*, *browsing locked until Tor is ready*, *does not guarantee anonymity*. The project does not claim untraceability or guaranteed anonymous protection.

## Future path

1. **Local CEF SDK** — optional `LTOR_ENABLE_LOCAL_CEF` scaffold; see `docs/cef-local-build.md`
2. **Local Tor runtime** — opt-in launch tests via `LTOR_RUN_TOR_RUNTIME_TESTS=1`; see `docs/tor-runtime.md`
3. **Packaging** — Linux desktop bundles after real CEF window + Tor supervision exist
4. **GitHub Releases** — versioned artifacts once reproducible builds are ready; see `docs/releases.md`

Track milestones in `docs/prototype-roadmap.md`.

## Related docs

- `docs/visible-prototype.md` — dashboard panel reference
- `docs/cef-local-build.md` — local CEF SDK and runtime demo path
- `docs/tor-runtime.md` — local Tor runtime demo and opt-in launch planning
- `docs/dev-environment.md` — tool setup and validation scripts
- `docs/local-macos-alpha-package.md` — local unsigned macOS alpha package (local CEF launcher path)
- `docs/prototype-roadmap.md` — honest milestone checklist
- `docs/releases.md` — future GitHub Releases plan
- `docs/security-tests.md` — what CI validates vs future runtime tests
